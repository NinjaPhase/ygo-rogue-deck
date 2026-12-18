//! Continuous effects: what they allow, forbid or negate, and enforcing them.

use super::*;

type Lasting = Vec<(PlayerId, CardRef, Static)>;

/// `raw_statics` and `statics`, kept while the duel can't change: inside
/// [`Duel::steady`], whose `&self` borrow stops anything but the guards
/// (`checking_while` ...) from changing. Emptied when the outermost one
/// ends; a copy of the duel starts with none.
#[derive(Default)]
pub(crate) struct StaticsCache {
    depth: std::cell::Cell<u32>,
    raw: std::cell::RefCell<Option<Lasting>>,
    live: std::cell::RefCell<Option<Lasting>>,
}

impl Clone for StaticsCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for StaticsCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StaticsCache")
    }
}

/// Leaves a [`Duel::steady`] scope, even on a panic.
struct Steady<'a>(&'a StaticsCache);

impl Drop for Steady<'_> {
    fn drop(&mut self) {
        let depth = self.0.depth.get() - 1;
        self.0.depth.set(depth);
        if depth == 0 {
            self.0.raw.replace(None);
            self.0.live.replace(None);
        }
    }
}

impl Duel {
    /// Run `f`, which only reads the duel, keeping the lasting effects it
    /// looks up (they are asked for hundreds of times in one choice).
    pub(crate) fn steady<R>(&self, f: impl FnOnce() -> R) -> R {
        let c = &self.statics_cache;
        c.depth.set(c.depth.get() + 1);
        let _leave = Steady(c);
        f()
    }

    /// Whether lookups may use the cache now: in a `steady` scope, with no
    /// guard up that changes what they find.
    fn statics_cacheable(&self) -> bool {
        self.statics_cache.depth.get() > 0
            && !self.checking_while.get()
            && !self.finding_stand_ins.get()
            && !self.sigf_traits_guarded()
    }

    /// `compute`, or the copy `slot` keeps of it.
    fn cached(&self, slot: &std::cell::RefCell<Option<Lasting>>, compute: impl FnOnce() -> Lasting) -> Lasting {
        if !self.statics_cacheable() {
            return compute();
        }
        if let Some(v) = slot.borrow().as_ref() {
            return v.clone();
        }
        let v = compute();
        slot.replace(Some(v.clone()));
        v
    }

    /// A resolving link waits for a player: a pick, or an extra summon.
    pub(super) fn link_waiting(&self) -> bool {
        self.picking.is_some() || self.extra_summon.is_some() || self.gambling.is_some()
    }

    /// Whether `p` can't conduct a Battle Phase this turn (Soul Exchange).
    pub(super) fn no_battle_phase(&self, p: PlayerId) -> bool {
        self.no_bp_turn[p] == Some(self.turn) || self.ioc_no_battle_phase()
    }

    /// Whether the monster at `r` can't be destroyed by battle now (Waboku).
    pub(super) fn battle_safe(&self, r: CardRef) -> bool {
        self.battle_safe_turn[r.player] == Some(self.turn)
            || self.own_statics(r).contains(&Static::BattleIndestructible)
            || self.battle_safe_filters.iter().any(|(p, f, t)| *t == self.turn && self.matches(f, *p, r, None))
            || self.equip_protected(r, true)
    }

    /// Whether an equip with `EquippedIndestructible` protects the monster
    /// at `r` from battle (`battle`) or from targeting effects.
    pub(super) fn equip_protected(&self, r: CardRef, battle: bool) -> bool {
        self.equips_of(r).into_iter().any(|(_, er)| {
            !self.negated_at(er)
                && self.own_statics(er).iter().any(|s| match s {
                    Static::EquippedIndestructible { battle: b, targeting } => if battle { *b } else { *targeting },
                    _ => false,
                })
        })
    }

    /// Lasting effects in force: (the card's controller, where it is, the
    /// static). From face-up monsters, Spells/Traps and Field Spells.
    pub(super) fn statics(&self) -> Vec<(PlayerId, CardRef, Static)> {
        self.cached(&self.statics_cache.live, || self.statics_uncached())
    }

    fn statics_uncached(&self) -> Lasting {
        let raw = self.raw_statics();
        // Each source's negation check reads the same statics: gathered
        // once here, not again per source (five Sheep Tokens made every
        // call gather them eleven times).
        let negated = |src: CardRef| self.effects_negated_in(src, &raw) || self.negated_depth(src, 1);
        let kept: Vec<bool> = raw.iter().map(|(_, src, _)| !negated(*src) && self.declarations_made(*src)).collect();
        // In place: a `Static` is big to copy.
        let mut raw = raw;
        let mut keep = kept.into_iter();
        raw.retain(|_| keep.next().unwrap_or(false));
        for (_, src, s) in &mut raw {
            if let Some(d) = self.declared_at(*src) {
                *s = bind(s, d);
            }
        }
        raw
    }

    /// What the card at `r` declared for its lasting effect: a field card's,
    /// or a sigil's (Unstable DNA).
    fn declared_at(&self, r: CardRef) -> Option<&Vec<u32>> {
        if r.loc == Location::Sigil {
            return self.sigf_declared(r).filter(|d| !d.is_empty());
        }
        self.field_card(r).map(|f| &f.declared).filter(|d| !d.is_empty())
    }

    /// Whether the card at `r` has made the declarations its lasting effect
    /// needs (DNA Surgery's Type): until then it does nothing.
    pub(super) fn declarations_made(&self, r: CardRef) -> bool {
        let (card, made) = if r.loc == Location::Sigil {
            let Some(id) = self.card_at(r) else { return true };
            (id, self.sigf_declared(r).map_or(0, Vec::len))
        } else {
            let Some(f) = self.field_card(r) else { return true };
            (f.card, f.declared.len())
        };
        let need = self
            .card(card)
            .and_then(|c| c.effects.iter().find(|e| !e.statics.is_empty() && !e.declare.is_empty()))
            .map_or(0, |e| e.declare.len());
        made >= need
    }

    /// Spell/Trap negations in force: (the negating card, or none for a
    /// negation until the end of the turn; which cards; whether they can't
    /// be activated either).
    pub(super) fn negators(&self) -> Vec<(Option<CardRef>, CardFilter, bool)> {
        let mut out: Vec<_> =
            self.negations.iter().filter(|(_, t)| *t >= self.turn).map(|(f, _)| (None, f.clone(), false)).collect();
        for (_, src, s) in self.raw_statics() {
            if let Static::Negate { filter, no_activate } = s {
                out.push((Some(src), *filter, no_activate));
            }
        }
        out
    }

    /// Whether the Spell/Trap Card face-up at `r` has its effects negated
    /// (Jinzo, Imperial Order, Armored Glass ...). A negating Spell/Trap
    /// that is negated itself (Imperial Order under Jinzo) negates nothing.
    /// Also a Flip monster or Equip Card while their effects are negated
    /// (Royal Command, The Emperor's Holiday).
    pub fn negated_at(&self, r: CardRef) -> bool {
        self.effects_negated(r) || self.negated_depth(r, 1)
    }

    pub(super) fn negated_depth(&self, r: CardRef, depth: u32) -> bool {
        if !matches!(r.loc, Location::SpellTrap | Location::FieldZone) {
            return false;
        }
        let Some(id) = self.card_at(r) else { return false };
        if self.card(id).is_none_or(|c| c.is_monster()) {
            return false;
        }
        if self.rds_trap_negated(r) {
            return true;
        }
        self.negators().into_iter().any(|(src, f, _)| {
            src != Some(r)
                && self.card_matches(&f, id)
                && !self.ast_exempt(src, r.player)
                && match src {
                    Some(s) if matches!(s.loc, Location::SpellTrap | Location::FieldZone) => {
                        depth > 0 && !self.negated_depth(s, depth - 1)
                    }
                    _ => true,
                }
        })
    }

    /// Whether `id` can't be activated now (Jinzo's Traps; Prohibition).
    pub(super) fn activation_blocked(&self, id: CardId) -> bool {
        let Some(c) = self.card(id) else { return true };
        if !c.is_monster() && self.spell_trap_lock.is_some_and(|t| self.turn < t) {
            return true;
        }
        self.prohibited(id)
            || (!c.is_monster()
                && self.negators().into_iter().any(|(src, f, no_activate)| {
                    no_activate && self.card_matches(&f, id) && src.is_none_or(|s| !self.negated_at(s))
                }))
    }

    /// Whether cards named `id` can't be used from the hand (Prohibition).
    pub(super) fn prohibited(&self, id: CardId) -> bool {
        self.statics().into_iter().any(|(_, _, s)| matches!(s, Static::Prohibit { ids, .. } if ids.contains(&id)))
    }

    /// Whether `p`'s hand is revealed to the opponent (The Eye of Truth,
    /// Respect Play).
    /// LP Chain Energy charges each card played from the hand.
    pub(super) fn hand_cost(&self) -> i32 {
        self.statics()
            .iter()
            .filter_map(|(_, _, s)| match s {
                Static::HandCost { lp } => Some(*lp),
                _ => None,
            })
            .sum()
    }

    /// Whether `p` can pay the hand cost (none: always).
    pub(super) fn hand_cost_payable(&self, p: PlayerId) -> bool {
        let cost = self.hand_cost();
        cost == 0 || self.players[p].lp >= cost
    }

    /// Pay the hand cost for a card played from `p`'s hand.
    pub(super) fn pay_hand_cost(&mut self, p: PlayerId, ev: &mut Vec<Event>) {
        let cost = self.hand_cost();
        if cost > 0 {
            self.pay_lp(p, cost, ev);
        }
    }

    pub fn hand_revealed(&self, p: PlayerId) -> bool {
        self.players[p].hand_shown
            || self.statics().into_iter().any(|(owner, _, s)| match s {
            Static::RevealHand { controller, turn_player_only } => {
                players_for(controller, owner).contains(&p) && (!turn_player_only || p == self.turn_player)
            }
            _ => false,
        })
    }

    /// Whether the effects of the face-up card at `r` are negated by
    /// lasting effects (Royal Command, The Emperor's Holiday).
    pub fn effects_negated(&self, r: CardRef) -> bool {
        if !is_field(r.loc) {
            return false;
        }
        self.effects_negated_in(r, &self.raw_statics())
    }

    /// [`Duel::effects_negated`] with the statics in force as printed
    /// (`raw_statics`) already gathered.
    fn effects_negated_in(&self, r: CardRef, raw: &[(PlayerId, CardRef, Static)]) -> bool {
        if !is_field(r.loc) {
            return false;
        }
        if self.skill_drained_in(r, raw) || self.sod_gorgon_negates(r) {
            return true;
        }
        // Rescue Cat: summoned with its effects negated.
        if r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.negated) {
            return true;
        }
        let flips = raw.iter().any(|(_, _, s)| *s == Static::NegateFlipEffects);
        let equips = raw.iter().any(|(_, _, s)| *s == Static::NegateEquips);
        (flips || equips) && self.negated_by(r, flips, equips)
    }

    pub(super) fn negated_by(&self, r: CardRef, flips: bool, equips: bool) -> bool {
        let Some(fc) = self.field_card(r) else { return false };
        let Some(c) = self.card(fc.card) else { return false };
        (flips && r.loc == Location::Monster && c.subtypes.contains(&Subtype::Flip))
            || (equips
                && r.loc == Location::SpellTrap
                && (fc.equipped_to.is_some() || c.subtypes.contains(&Subtype::Equip)))
    }

    /// Whether any lasting effect in force is `s` (or matches `f`).
    pub(super) fn any_static(&self, f: impl Fn(PlayerId, CardRef, &Static) -> bool) -> bool {
        self.statics().iter().any(|(p, r, s)| f(*p, *r, s))
    }

    /// Whether monsters can be Tributed (Mask of Restrict).
    pub fn can_tribute(&self) -> bool {
        !self.any_static(|_, _, s| *s == Static::NoTribute)
    }

    /// Whether `p` may Summon `id` (`special`: Special Summon; 0: any card).
    pub fn may_summon(&self, p: PlayerId, id: CardId, special: bool) -> bool {
        if self.ioc_no_summon(p) || self.tlm_no_monsters(p) {
            return false;
        }
        // Tour of Doom: no Normal or Flip Summons (Sets are still allowed).
        if !special && self.players[p].no_normal_summon_turn == Some(self.turn) {
            return false;
        }
        if special && self.tlm_no_extra_deck(p, id) {
            return false;
        }
        // Non Aggression Area; Card of Demise.
        if special && (self.players[p].no_summon_turn == Some(self.turn) || self.tlm_no_special(p)) {
            return false;
        }
        // Gravekeeper's Chief, Amazoness Tiger (SetUniqueOnField).
        if self.unique_held(p, id) {
            return false;
        }
        let race = self.card(id).and_then(|c| c.race.clone());
        // Spirit monsters can't be Special Summoned.
        if special && self.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Spirit)) {
            return false;
        }
        self.summon_rules_allow(p, id, special)
            && !self.any_static(|owner, _, s| match s {
            Static::NoSummon { controller, special_only, except } => {
                players_for(*controller, owner).contains(&p) && (special || !special_only) && !except.contains(&id)
            }
            // Kaiser Colosseum: no more monsters than its controller has
            // (EFFECT_MAX_MZONE). A Normal Summon or Set is checked with its
            // Tributes (`monster_capped`), and a Flip Summon adds none.
            Static::MonsterCap => {
                let cap = self.players[owner].monster_count();
                special && owner != p && cap > 0 && self.players[p].monster_count() >= cap
            }
            // Rivalry of Warlords: only the Type already controlled.
            Static::OneRace => {
                id != 0 && self.races_controlled(p).first().is_some_and(|(r, _)| Some(r) != race.as_ref())
            }
            _ => false,
        })
    }

    /// Whether one more monster for `p` (after `freed` Tributes) would be
    /// more than the opponent's Kaiser Colosseum allows.
    pub(super) fn monster_capped(&self, p: PlayerId, freed: usize) -> bool {
        self.any_static(|owner, _, s| {
            *s == Static::MonsterCap && owner != p && {
                let cap = self.players[owner].monster_count();
                cap > 0 && self.players[p].monster_count() + 1 > cap + freed
            }
        })
    }

    /// The Types of `p`'s face-up monsters, with how many of each (the
    /// most first, then the oldest).
    pub(super) fn races_controlled(&self, p: PlayerId) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for z in 0..MONSTER_ZONES {
            let r = CardRef::monster(p, z);
            if !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                continue;
            }
            let Some(race) = self.race_of(r) else { continue };
            match out.iter_mut().find(|(x, _)| *x == race) {
                Some((_, n)) => *n += 1,
                None => out.push((race, 1)),
            }
        }
        out.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        out
    }

    /// Lasting rules for whole fields: Remove Brainwashing, Rivalry of
    /// Warlords, Amazoness Tiger's "only 1".
    pub(super) fn enforce_field_rules(&mut self, ev: &mut Vec<Event>) {
        if self.any_static(|_, _, s| *s == Static::ReturnControl) {
            for p in 0..2 {
                for z in 0..MONSTER_ZONES {
                    let r = CardRef::monster(p, z);
                    let Some(owner) = self.field_card(r).and_then(|m| m.owner) else { continue };
                    if owner != p && self.players[owner].free_monster_zone().is_some() {
                        self.move_control(r, owner, false, ev);
                    }
                }
            }
        }
        if self.any_static(|_, _, s| *s == Static::OneRace) {
            for p in 0..2 {
                let Some((keep, _)) = self.races_controlled(p).into_iter().next() else { continue };
                let others: Vec<CardRef> = (0..MONSTER_ZONES)
                    .map(|z| CardRef::monster(p, z))
                    .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                    .filter(|&r| self.race_of(r).is_some_and(|x| x != keep))
                    .collect();
                for (r, card, proper, owner) in self.take_all(&others, ev) {
                    self.put_in_grave(owner, card, proper, r, ev);
                    ev.push(Event::SentToGrave { player: r.player, card });
                }
            }
        }
        for p in 0..2 {
            let mut seen: Vec<CardId> = Vec::new();
            let mut extra = Vec::new();
            let mut ones: Vec<(u32, usize, CardRef)> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                .filter(|&r| self.own_statics(r).contains(&Static::UniqueOnField))
                // The one face-up longest stays (SetUniqueOnField: the copy
                // that turned face-up last, by a card effect, is destroyed).
                .map(|r| (self.field_card(r).map_or(0, |m| m.placed_turn.max(m.flipped_turn.unwrap_or(0))), r.idx, r))
                .collect();
            ones.sort_unstable_by_key(|&(t, z, _)| (t, z));
            for (_, _, r) in ones {
                let Some(id) = self.card_at(r) else { continue };
                if seen.contains(&id) {
                    extra.push(r);
                } else {
                    seen.push(id);
                }
            }
            for r in extra {
                self.destroy_monster(r.player, r.idx, ev);
            }
        }
    }

    /// Whether the card `id` may be Special Summoned from `loc` (a Spirit
    /// monster: never; Helpoemer: not from the GY).
    pub fn can_special_summon_from(&self, id: CardId, loc: Location) -> bool {
        let Some(c) = self.card(id) else { return true };
        !c.subtypes.contains(&Subtype::Spirit)
            && !c.effects.iter().flat_map(|e| &e.statics).any(|s| match s {
            Static::CannotBeSpecialSummoned { from } => from.is_empty() || from.contains(&zone_of(loc)),
            _ => false,
        })
    }

    /// Whether the card `id` may be Special Summoned by an effect of `by`
    /// (`procedure`: its own summoning procedure; `OnlySummonedBy`).
    pub(super) fn may_be_summoned_by(&self, id: CardId, by: CardId, procedure: bool) -> bool {
        let Some(c) = self.card(id) else { return true };
        c.effects.iter().flat_map(|e| &e.statics).all(|s| match s {
            Static::OnlySummonedBy { ids } => (procedure && by == id) || ids.contains(&by),
            _ => true,
        })
    }

    /// Whether the card at `by` is one `id` names as its only summoner
    /// (`OnlySummonedBy`: Knight's Title for Dark Magician Knight).
    pub(super) fn names_summoner(&self, id: CardId, by: Option<CardRef>) -> bool {
        let Some(by) = by.and_then(|r| self.card_at(r)) else { return false };
        self.card(id).is_some_and(|c| {
            c.effects.iter().flat_map(|e| &e.statics).any(|s| matches!(s, Static::OnlySummonedBy { ids } if ids.contains(&by)))
        })
    }

    /// Whether Necrovalley stops an effect of `card` from moving the card in
    /// a GY at `r` (`ignore`: an effect it doesn't stop).
    pub(super) fn grave_locked(&self, r: CardRef, ignore: bool) -> bool {
        if r.loc != Location::Grave || ignore {
            return false;
        }
        let statics = self.statics();
        statics.iter().any(|(_, _, s)| *s == Static::GraveLock)
            && !statics.iter().any(|(owner, _, s)| *s == Static::IgnoreGraveLock && *owner == r.player)
    }

    /// Whether `card`'s effects pick cards Necrovalley doesn't stop (Rite of
    /// Spirit).
    pub(super) fn ignores_grave_lock(&self, card: CardId) -> bool {
        self.card(card).is_some_and(|c| {
            c.effects.iter().flat_map(|e| &e.choose).any(|ch| ch.filter.ignore_grave_lock)
        })
    }

    /// How the card in the GY at `r` got there.
    pub(super) fn grave_mark(&self, r: CardRef) -> Option<&GraveMark> {
        let pl = &self.players[r.player];
        let card = *pl.graveyard.get(r.idx)?;
        mark_index(&pl.graveyard, &pl.grave_marks, r.idx, card).map(|i| &pl.grave_marks[i])
    }

    /// Bait Doll: the activation of the Set Trap at `r` if it is a
    /// free-chain one (`quick`) its controller could activate right now.
    pub(super) fn forced_effect(&self, r: CardRef) -> Option<EffectDecl> {
        let card = self.card(self.card_at(r)?)?;
        if card.kind != CardKind::Trap {
            return None;
        }
        let eff = card.effects.iter().find(|e| e.trigger == Trigger::Quick && !e.on_field)?;
        let ok = self.conditions_hold(eff, r.player, Some(r), None)
            && self.has_effect(eff, r.player, r, None)
            && (eff.choose.is_empty() || !self.target_options(eff, r.player, r, None).is_empty());
        ok.then(|| eff.clone())
    }

    /// Spirit Elimination is active for `p` this turn.
    pub fn spirit_eliminated(&self, p: PlayerId) -> bool {
        self.players[p].grave_shield_turn == Some(self.turn)
    }

    /// Whether `p` can still activate a Trap Card from their hand this turn
    /// (Makyura the Destructor).
    pub fn hand_trap_allowed(&self, p: PlayerId) -> bool {
        self.players[p].hand_trap_turn == Some(self.turn)
    }

    /// Whether `p` may banish cards from a GY (Kycoo the Ghost Destroyer).
    pub fn can_banish_from_grave(&self, p: PlayerId) -> bool {
        !self.any_static(|owner, _, s| {
            matches!(s, Static::NoBanishFromGrave { controller } if players_for(*controller, owner).contains(&p))
        })
    }

    /// Statics of every face-up card, even negated ones, as printed.
    pub(super) fn raw_statics(&self) -> Vec<(PlayerId, CardRef, Static)> {
        self.cached(&self.statics_cache.raw, || self.raw_statics_uncached())
    }

    fn raw_statics_uncached(&self) -> Lasting {
        let mut out = Vec::new();
        for p in 0..2 {
            let zones = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)));
            for r in zones {
                let Some(fc) = self.field_card(r) else { continue };
                if !fc.position.is_face_up() || fc.plain {
                    continue;
                }
                // A monster card used as an Equip Card has no statics there
                // (but a Union's own as an Equip Card), nor a Spell/Trap
                // hidden among Magical Hats.
                let is_monster = self.card(fc.card).is_some_and(|c| c.is_monster());
                let union = is_monster && r.loc == Location::SpellTrap && fc.union;
                // A Trap Monster's statics hold in its Monster Zone
                // (Stronghold the Moving Fortress).
                let trap_monster = !is_monster && self.trap_monster_at(r);
                if (r.loc == Location::Monster) != is_monster && !union && !trap_monster {
                    continue;
                }
                for e in self.card(fc.card).map(|c| c.effects.as_slice()).unwrap_or_default() {
                    if e.statics.is_empty() || (is_monster && (e.from == Some(Zone::SpellTrap)) != union) {
                        continue;
                    }
                    self.ast_expand_into(p, r, &e.statics, &mut out);
                }
            }
            // Rogue sigils (and Shadow Duel curses) hold their statics for
            // the whole duel.
            for (r, id) in self.sigil_cards(p) {
                for e in self.card(id).map(|c| c.effects.as_slice()).unwrap_or_default() {
                    self.ast_expand_into(p, r, &e.statics, &mut out);
                }
            }
        }
        out
    }

    /// Whether any card's `own_statics` could hold a static matching `f`:
    /// one in force, or one a sigil's `Grant` gives. False: none does, so a
    /// look through every card's own statics for it can be skipped.
    pub(super) fn any_own_static(&self, f: impl Fn(&Static) -> bool) -> bool {
        self.statics().iter().any(|(_, _, s)| f(s) || matches!(s, Static::Grant { statics, .. } if statics.iter().any(&f)))
    }

    /// The statics of the face-up card at `r` itself.
    pub(super) fn own_statics(&self, r: CardRef) -> Vec<Static> {
        let all = self.statics();
        let mut out: Vec<Static> = Vec::new();
        for (owner, src, s) in all {
            match s {
                // A Rogue sigil's statics given to the monsters it names.
                Static::Grant { filter, statics } => {
                    if r.loc == Location::Monster && self.matches(&filter, owner, r, Some(src)) {
                        out.extend(statics);
                    }
                }
                s if src == r => out.push(s),
                _ => {}
            }
        }
        out
    }

    /// Whether `p` holds a Rogue sigil static matching `f`.
    pub(super) fn holds(&self, p: PlayerId, f: impl Fn(&Static) -> bool) -> bool {
        self.statics().iter().any(|(o, _, s)| *o == p && f(s))
    }

    /// Kotodama: face-up monsters with the same name as another face-up
    /// monster are destroyed: the newer ones, or all of them if none was
    /// face-up before (EDOPro's adjust check).
    pub(super) fn enforce_unique_names(&mut self, ev: &mut Vec<Event>) {
        loop {
            let up: Vec<(CardRef, CardId)> = (0..2)
                .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
                .filter_map(|r| self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| (r, m.card)))
                .collect();
            // Only while Kotodama is face-up: when it arrives, every
            // duplicate goes.
            if !self.statics().iter().any(|(_, _, s)| *s == Static::UniqueNames) {
                self.face_up_before.clear();
                return;
            }
            let before = std::mem::take(&mut self.face_up_before);
            let name = |id: CardId| self.card(id).map(|c| c.name.clone()).unwrap_or_default();
            let doomed: Vec<CardRef> = up
                .iter()
                .filter(|&&(r, id)| {
                    !before.contains(&(r, id))
                        && (up.iter().any(|&(o, oid)| o != r && name(oid) == name(id))
                            || before.iter().any(|&(o, oid)| o != r && name(oid) == name(id)))
                })
                .map(|&(r, _)| r)
                .collect();
            if doomed.is_empty() {
                self.face_up_before = up;
                return;
            }
            for r in &doomed {
                self.destroy(*r, ev);
            }
            self.face_up_before = up.into_iter().filter(|(r, _)| !doomed.contains(r)).collect();
            self.flush_spawned();
        }
    }

    /// Move monsters into the positions lasting effects hold them in.
    pub(super) fn enforce_statics(&mut self, ev: &mut Vec<Event>) {
        self.enforce_unique_names(ev);
        self.enforce_field_rules(ev);
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(to) = self.locked(r) else { continue };
                let position = match to {
                    BattlePosition::Attack => Position::FaceUpAttack,
                    BattlePosition::Defense => Position::FaceUpDefense,
                };
                let m = self.players[p].monsters[z].as_mut().expect("locked monsters exist");
                if m.position != position {
                    m.position = position;
                    ev.push(Event::PositionChanged { player: p, zone: z, position });
                }
            }
        }
    }
}
