//! Rogue fused sigils' rules beyond their pieces' (ygo-rogue-duelist's
//! fused relics): monsters that survive destruction once per turn
//! (`survive_destruction_once`), attacks the turn they are summoned
//! (`summon_turn_attack`) and immunity to monster effects
//! (`unaffected_by_monster_effects`), the battle damage dealt this turn
//! (`battle_damage_this_turn`) and Equip Spells that lost their monster
//! (`equip_lost_monster`), kept apart from the rest of the engine, which
//! calls these hooks.

use super::*;
use super::ops::OpFlow;

/// What these sigils keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilFusionState {
    /// The turn each player's `survive_destruction_once` was last used.
    survived: [Option<u32>; 2],
    /// The battle damage each player's monsters dealt, and the turn.
    dealt: [(u32, i32); 2],
    /// What sigils declared as the Duel started (Unstable DNA's Type and
    /// Attribute): (the sigil, its declarations).
    pub(super) declared: Vec<(CardRef, Vec<u32>)>,
    /// Set while every-Type statics are being checked, so their own filter
    /// (a Reptile) reads a monster's Type without them.
    traits_guard: std::cell::Cell<bool>,
    /// Face-up monsters destroyed in this Duel, as they were on the field
    /// (`monster_destroyed_face_up`).
    left: Vec<Left>,
    /// The zones each player's `each_zone_once` Fusion Summons used.
    fusion_zones: [Vec<Zone>; 2],
    /// The turn each player's Spell Ambush last returned a Spell to the
    /// hand.
    ambush_returned: [Option<u32>; 2],
    /// Doomsday Clock: each player's strikes that took LP, the damage
    /// stopped since their last strike, and the turn they last stopped
    /// damage.
    clock_strikes: [u32; 2],
    clock_stored: [i32; 2],
    absorbed_turn: [Option<u32>; 2],
    /// Divine Gambler: the player being asked chooses a die's number (true)
    /// or a coin's face (`gambling` holds who and for which card).
    pub(super) choosing_die: Option<bool>,
    /// The face that wins the toss being chosen, where known.
    toss_default: u8,
    /// An Archfiend's die chosen before its link resolves (the link waits
    /// on the chain while it is asked).
    pub(super) archfiend_die: Option<u8>,
}

/// A face-up monster as it was on the field before it was destroyed.
#[derive(Debug, Clone)]
pub(super) struct Left {
    card: CardId,
    controller: PlayerId,
    atk: i32,
    level: u8,
    races: Vec<String>,
    attributes: Vec<String>,
    /// A Fusion Summoned monster's Fusion Materials.
    materials: Vec<CardId>,
}

/// `monster_destroyed_face_up` happenings stand for the monster as it was by
/// a GY reference this high (and up), which holds no card: the index of its
/// snapshot is the difference.
const LEFT_BASE: usize = usize::MAX / 2;

impl Duel {
    /// Whether a sigil of either player holds a static like `f` (a quick
    /// check before the costlier ones).
    pub(super) fn sigf_any_sigil(&self, f: impl Fn(&Static) -> bool) -> bool {
        (0..2).any(|p| {
            self.players[p].sigils.iter().any(|&id| {
                self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.statics.iter().any(&f)))
            })
        })
    }

    /// The declarations the sigil at `r` made as the Duel started.
    pub(super) fn sigf_declared(&self, r: CardRef) -> Option<&Vec<u32>> {
        self.sigf.declared.iter().rev().find(|(at, _)| *at == r).map(|(_, d)| d)
    }

    /// The sigil at `r` made `declared` for its lasting effect.
    pub(super) fn sigf_keep_declared(&mut self, r: CardRef, declared: Vec<u32>) {
        self.sigf.declared.retain(|(at, _)| *at != r);
        self.sigf.declared.push((r, declared));
    }

    /// The player who owns the monster at `r` (its controller, unless they
    /// took control of it).
    fn sigf_owner(&self, r: CardRef) -> PlayerId {
        self.field_card(r).and_then(|m| m.owner).unwrap_or(r.player)
    }

    /// Whether the card at `r` is a monster card (or a Token).
    fn sigf_is_monster(&self, r: CardRef) -> bool {
        self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster())
    }

    /// Perfect Adaptation, Genetic Override: whether the monster at `r`
    /// has every Type and every Attribute.
    /// Every-Type statics are being checked (`sigf_all_traits`).
    pub(super) fn sigf_traits_guarded(&self) -> bool {
        self.sigf.traits_guard.get()
    }

    pub(super) fn sigf_all_traits(&self, r: CardRef) -> bool {
        if self.sigf.traits_guard.get() || !self.sigf_any_sigil(|s| matches!(s, Static::AllTypesAndAttributes { .. })) {
            return false;
        }
        if !self.sigf_is_monster(r) {
            return false;
        }
        let owner = self.sigf_owner(r);
        self.sigf.traits_guard.set(true);
        let all = self.statics().into_iter().any(|(p, src, s)| match s {
            Static::AllTypesAndAttributes { filter } => {
                p == owner && self.matches(&CardFilter { include_self: true, ..*filter }, p, r, Some(src))
            }
            _ => false,
        });
        self.sigf.traits_guard.set(false);
        all
    }

    /// Unstable DNA, Genetic Override: the Type and Attribute the monster at
    /// `r` has wherever it is.
    pub(super) fn sigf_set_traits(&self, r: CardRef) -> (Option<String>, Option<String>) {
        if !self.sigf_any_sigil(|s| matches!(s, Static::SetTypesEverywhere { .. })) || !self.sigf_is_monster(r) {
            return (None, None);
        }
        let owner = self.sigf_owner(r);
        let (mut race, mut attribute) = (None, None);
        for (p, _, s) in self.statics() {
            if let Static::SetTypesEverywhere { of, race: rc, attribute: at, .. } = s
                && players_for(of, p).contains(&owner)
            {
                race = rc.or(race);
                attribute = at.or(attribute);
            }
        }
        (race, attribute)
    }

    /// What the monster at `r` copied from another, while that lasts.
    pub(super) fn sigf_copied(&self, r: CardRef) -> Option<&crate::state::Copied> {
        let f = self.field_card(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up())?;
        f.copied.as_ref().filter(|c| c.until.is_none_or(|t| t >= self.turn))
    }

    /// The Types of the monster at `r`: every one (Perfect Adaptation), else
    /// its own, and those Cold Blood adds.
    pub fn races_of(&self, r: CardRef) -> Vec<String> {
        if self.sigf_all_traits(r) {
            return crate::effects::ALL_RACES.iter().map(|s| s.to_string()).collect();
        }
        let mut out: Vec<String> = self.race_of(r).into_iter().collect();
        for t in self.sigf_field_types(r) {
            if !out.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                out.push(t);
            }
        }
        out
    }

    /// Cold Blood: the Types the face-up Field Spells on either side raise
    /// the ATK/DEF of, which the face-up monster at `r` also has, for every
    /// effect (upstream's EFFECT_ADD_RACE).
    pub(super) fn sigf_field_types(&self, r: CardRef) -> Vec<String> {
        if self.sigf.traits_guard.get()
            || r.loc != Location::Monster
            || !self.field_card(r).is_some_and(|m| m.position.is_face_up())
            || !self.sigf_any_sigil(|s| matches!(s, Static::FieldSpellTypes { .. }))
        {
            return Vec::new();
        }
        // Its own filter (a Reptile) reads the Type without these.
        self.sigf.traits_guard.set(true);
        let hit = self.statics().into_iter().any(|(p, src, s)| match s {
            Static::FieldSpellTypes { filter } => self.matches(&filter, p, r, Some(src)),
            _ => false,
        });
        self.sigf.traits_guard.set(false);
        if !hit {
            return Vec::new();
        }
        let mut out: Vec<String> = Vec::new();
        for p in 0..2 {
            let Some(fz) = self.field_card(CardRef::field_zone(p)).filter(|f| f.position.is_face_up()) else { continue };
            for e in self.card(fz.card).map(|c| c.effects.as_slice()).unwrap_or_default() {
                for op in &e.operation {
                    if let Operation::FieldBoost { races, atk, def, .. } = op
                        && (*atk > 0 || *def > 0)
                    {
                        for t in races {
                            if !out.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                                out.push(t.clone());
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// The face-up monster at `r` is about to be destroyed: a
    /// `monster_destroyed_face_up` happening for its controller, with the
    /// monster as it is now.
    pub(super) fn sigf_destroying_face_up(&mut self, r: CardRef) {
        if !self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_face_up()) {
            return;
        }
        let Some(card) = self.card_at(r) else { return };
        let snap = Left {
            card,
            controller: r.player,
            atk: self.atk(r).max(0),
            level: self.level_of(r),
            races: self.races_of(r),
            attributes: self.attributes_of(r),
            materials: Vec::new(),
        };
        let at = CardRef::grave(r.player, LEFT_BASE + self.sigf.left.len());
        self.sigf.left.push(snap);
        self.happen(EventKind::MonsterDestroyedFaceUp, r.player, Some(at));
    }

    /// The monster `m` that `p` controlled left the field: if it was
    /// Fusion Summoned, a `fusion_monster_left` happening with its Fusion
    /// Materials.
    pub(super) fn sigf_monster_left(&mut self, p: PlayerId, m: &FieldCard) {
        if !m.fusion_summoned {
            return;
        }
        let snap = Left {
            card: m.card,
            controller: p,
            atk: 0,
            level: 0,
            races: Vec::new(),
            attributes: Vec::new(),
            materials: m.materials.clone(),
        };
        let at = CardRef::grave(p, LEFT_BASE + self.sigf.left.len());
        self.sigf.left.push(snap);
        self.happen(EventKind::FusionMonsterLeft, p, Some(at));
    }

    /// Fusion Gate: whether `p` can use any monster as any Fusion Material
    /// for their own Fusion Monster `fusion`.
    pub(super) fn sigf_any_material(&self, p: PlayerId, fusion: CardRef) -> bool {
        fusion.player == p && self.any_static(|owner, _, s| owner == p && matches!(s, Static::AnyFusionMaterial))
    }

    /// `fusion_summonable`: the card `id` lists Fusion Materials, and can be
    /// Special Summoned from the Extra Deck by a card effect.
    pub(super) fn sigf_fusion_summonable(&self, id: CardId) -> bool {
        let Some(c) = self.card(id) else { return false };
        c.subtypes.contains(&Subtype::Fusion)
            && self.effect(id, Trigger::Fusion).is_some_and(|e| !e.materials.is_empty())
            && self.can_special_summon_from(id, Location::Extra)
            && !c.effects.iter().flat_map(|e| &e.statics).any(|s| matches!(s, Static::OnlySummonedBy { .. }))
    }

    /// The parts of a filter these sigils added.
    pub(super) fn sigf_matches(&self, f: &CardFilter, r: CardRef) -> bool {
        !f.fusion_summonable || self.card_at(r).is_some_and(|id| self.sigf_fusion_summonable(id))
    }

    /// `each_zone_once` Fusion Summons: the zones in `from` `p` hasn't used.
    pub(super) fn sigf_fusion_zones_left(&self, p: PlayerId, from: &[Zone]) -> Vec<Zone> {
        from.iter().copied().filter(|z| !self.sigf.fusion_zones[p].contains(z)).collect()
    }

    /// `p`'s `each_zone_once` Fusion Summon used materials from `zone`.
    pub(super) fn sigf_fusion_zone_used(&mut self, p: PlayerId, zone: Zone) {
        self.sigf.fusion_zones[p].push(zone);
    }

    /// Union Buster: whether the Union monster card `u` could equip the
    /// monster at `target` by its own Union effect (one Union per monster).
    fn sigf_union_fits(&self, u: CardId, me: PlayerId, target: CardRef) -> bool {
        let Some(c) = self.card(u).filter(|c| c.is_monster() && c.subtypes.contains(&Subtype::Union)) else { return false };
        if target.loc != Location::Monster || self.union_of(target).is_some() {
            return false;
        }
        c.effects.iter().any(|e| {
            e.operation.iter().any(|o| matches!(o, Operation::BecomeEquip { union: true, .. }))
                && e.choose.first().is_some_and(|ch| self.matches(&CardFilter { zone: Vec::new(), ..ch.filter.clone() }, me, target, None))
        })
    }

    /// `trigger_union_equippable` (see `Condition::TriggerUnionEquippable`).
    pub(super) fn sigf_trigger_union_equippable(&self, me: PlayerId, trigger: Option<CardRef>) -> bool {
        let Some(t) = trigger.filter(|t| t.loc == Location::Monster && t.player == me) else { return false };
        if !self.field_card(t).is_some_and(|f| f.position.is_face_up()) || self.players[me].free_spell_trap_zone().is_none() {
            return false;
        }
        let pl = &self.players[me];
        pl.hand.iter().chain(pl.deck.iter()).any(|&u| self.sigf_union_fits(u, me, t))
    }

    /// Spell Ambush: whether `p` can activate their Set Spells now as if
    /// they were Quick effects, the turn they were Set too (in the
    /// opponent's turn).
    pub(super) fn sigf_ambush(&self, p: PlayerId) -> bool {
        self.turn_player != p && self.holds(p, |s| *s == Static::SpellAmbush)
    }

    /// Spell Ambush: the Spell Card `link` activated resolved and would go
    /// to the GY: once per turn, in the opponent's turn, it goes to its
    /// owner's hand instead. Whether it did.
    pub(super) fn sigf_ambush_return(&mut self, link: &Link, ev: &mut Vec<Event>) -> bool {
        let p = link.player;
        if link.negated || !self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell) {
            return false;
        }
        if !self.sigf_ambush(p) || self.sigf.ambush_returned[p] == Some(self.turn) {
            return false;
        }
        let Some(st) = self.players[link.source.player].spell_traps[link.source.idx].take() else { return false };
        self.sigf.ambush_returned[p] = Some(self.turn);
        let owner = st.owner.unwrap_or(link.source.player);
        self.put_in_hand(owner, st.card, false, ev);
        true
    }

    /// Doomsday Clock: `n` effect damage to `p` (any card's, a sigil's
    /// too) is stopped if it is the first this turn; it waits for `p`'s
    /// next strike. What is left of it.
    pub(super) fn sigf_absorb_damage(&mut self, p: PlayerId, n: i32) -> i32 {
        let turn = self.turn;
        if n <= 0 || self.sigf.absorbed_turn[p] == Some(turn) || !self.holds(p, |s| *s == Static::AbsorbFirstEffectDamage) {
            return n;
        }
        self.sigf.absorbed_turn[p] = Some(turn);
        self.sigf.clock_stored[p] += n;
        0
    }

    pub(super) fn sigf_op(&mut self, op: &Operation, ctx: &Ctx, me: PlayerId, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::ClockStrike { base, step } => {
                let foe = opponent(me);
                let amount = base + step * self.sigf.clock_strikes[me] as i32 + std::mem::take(&mut self.sigf.clock_stored[me]);
                let before = self.players[foe].lp;
                self.effect_damage(foe, amount, true, true, ev);
                if self.players[foe].lp < before {
                    self.sigf.clock_strikes[me] += 1;
                }
                OpFlow::Next(1)
            }
            Operation::SummonCopy { what } => {
                // Copying a monster doesn't affect it: no immunity applies.
                let Some(card) = self.select(what, ctx).first().and_then(|&r| self.card_at(r)) else { return OpFlow::Next(0) };
                let Some(zone) = self.players[me].free_monster_zone() else { return OpFlow::Next(0) };
                let r = self.place_special(me, zone, card, false, me, Position::FaceUpAttack, ev);
                self.spawn_summon_window(r);
                self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                OpFlow::Next(1)
            }
            _ => OpFlow::Skip,
        }
    }

    /// Divine Gambler: whether `p` chooses the results of their coin
    /// tosses and dice rolls.
    pub(super) fn sigf_chooses_tosses(&self, p: PlayerId) -> bool {
        self.holds(p, |s| *s == Static::ChooseTosses)
    }

    /// Divine Gambler: the face `p` chose for a coin (`die` false: 1 heads,
    /// 0 tails) or a die they are about to toss for the resolving effect.
    /// `Some(None)`: they don't choose; `None`: they are asked (the
    /// operation stops and runs again with the answer). Outside a chain
    /// link, which can't wait, `default` is taken (the face that wins).
    pub(super) fn sigf_choose_face(&mut self, p: PlayerId, die: bool, default: u8, ctx: &mut Ctx) -> Option<Option<u8>> {
        if !self.sigf_chooses_tosses(p) {
            return Some(None);
        }
        if let Some(i) = ctx.faces.iter().position(|&(q, d, _)| q == p && d == die) {
            return Some(Some(ctx.faces.remove(i).2));
        }
        if ctx.link.is_none() {
            return Some(Some(default));
        }
        self.gambling = Some((p, ctx.card));
        self.sigf.choosing_die = Some(die);
        self.sigf.toss_default = default;
        None
    }

    /// Divine Gambler: the face that wins the toss being chosen (for the
    /// AI): 1 heads / 0 tails, or a die's number.
    pub fn toss_default(&self) -> u8 {
        self.sigf.toss_default
    }

    /// Divine Gambler: what the prompted player is choosing, if a toss's
    /// face: a die's number (true) or a coin's face.
    pub fn choosing_toss(&self) -> Option<bool> {
        self.gambling.and(self.sigf.choosing_die)
    }

    /// Divine Gambler: the prompted player chose `face` for their toss.
    pub(super) fn sigf_chose_face(&mut self, face: u8) {
        let Some((p, _)) = self.gambling.take() else { return };
        let die = self.sigf.choosing_die.take().unwrap_or(false);
        match self.suspended.as_mut() {
            Some((_, ctx)) => ctx.faces.push((p, die, face)),
            // An Archfiend's die, asked before its link resolved.
            None => self.sigf.archfiend_die = Some(face),
        }
    }

    /// Divine Gambler, an Archfiend's die rolled before the link resolves:
    /// `Some(n)` once `p` has chosen `n`; else, if `p` chooses, they are
    /// asked (`gambling` is set: the link waits on the chain) and `None`.
    pub(super) fn sigf_archfiend_die(&mut self, p: PlayerId, src: CardRef, wanted: &[u8]) -> Option<u8> {
        if let Some(n) = self.sigf.archfiend_die.take() {
            return Some(n);
        }
        if self.sigf_chooses_tosses(p) {
            self.gambling = Some((p, self.card_at(src).unwrap_or_default()));
            self.sigf.choosing_die = Some(true);
            self.sigf.toss_default = wanted.first().copied().unwrap_or(6);
        }
        None
    }

    /// The destroyed monster a trigger card stands for, as it was.
    fn sigf_left(&self, trigger: Option<CardRef>) -> Option<&Left> {
        let t = trigger.filter(|t| t.loc == Location::Grave && t.idx >= LEFT_BASE)?;
        self.sigf.left.get(t.idx - LEFT_BASE)
    }

    /// `trigger_left`: the destroyed monster matched `f` (seen from `me`).
    pub(super) fn sigf_trigger_left(&self, f: &CardFilter, me: PlayerId, trigger: Option<CardRef>) -> bool {
        let Some(l) = self.sigf_left(trigger) else { return false };
        if !players_for(f.controller, me).contains(&l.controller) {
            return false;
        }
        if f.level.is_some_and(|x| l.level != x) || f.level_min.is_some_and(|x| l.level < x) || f.level_max.is_some_and(|x| l.level > x) {
            return false;
        }
        let race = match &f.race {
            Some(want) if l.races.iter().any(|r| r.eq_ignore_ascii_case(want)) => Some(want.clone()),
            _ => l.races.first().cloned(),
        };
        let rest = CardFilter { level: None, level_min: None, level_max: None, ..f.clone() };
        self.card_matches_as(&rest, l.card, Some(&race), Some(&l.attributes))
    }

    /// `left_atk`: the ATK the destroyed monster had.
    pub(super) fn sigf_left_atk(&self, trigger: Option<CardRef>) -> i32 {
        self.sigf_left(trigger).map_or(0, |l| l.atk)
    }

    /// The Equip Cards (`equips`: card, zone) of the monster `p` controlled
    /// went to the GY as it left the field: an `equip_lost_monster` event for
    /// each Equip Spell `p` controlled, now in its owner's GY.
    pub(super) fn sigf_equips_lost(&mut self, p: PlayerId, equips: &[(CardId, CardRef)]) {
        for &(card, at) in equips {
            if at.player != p || !self.card(card).is_some_and(|c| c.kind == CardKind::Spell) {
                continue;
            }
            let grave = (0..2).find_map(|q| self.players[q].graveyard.iter().rposition(|&c| c == card).map(|i| CardRef::grave(q, i)));
            if let Some(g) = grave {
                self.happen(EventKind::EquipLostMonster, p, Some(g));
            }
        }
    }

    /// The trigger card (an Equip Card) could equip a card matching `f`.
    pub(super) fn sigf_trigger_can_equip(&self, f: &CardFilter, me: PlayerId, this: Option<CardRef>, trigger: Option<CardRef>) -> bool {
        let Some(card) = trigger.and_then(|t| self.card_at(t)) else { return false };
        self.candidates(f, me, this).into_iter().any(|r| self.can_equip(card, me, r))
    }

    /// The `pick` parts of a filter these sigils added: monsters the trigger
    /// card can equip.
    pub(super) fn sigf_pick(&self, f: &CardFilter, ctx: &Ctx, options: &mut Vec<CardRef>) {
        if f.equippable_by_trigger {
            let card = ctx.trigger_card.and_then(|t| self.card_at(t));
            options.retain(|&r| card.is_some_and(|c| self.can_equip(c, ctx.me, r)));
        }
        // Union Buster: Unions that could equip the trigger monster.
        if f.union_for_trigger {
            match ctx.trigger_card {
                Some(t) => options.retain(|&r| self.card_at(r).is_some_and(|u| self.sigf_union_fits(u, ctx.me, t))),
                None => options.clear(),
            }
        }
        // Oblivion Fusion Destruction: the Fusion Materials of the monster
        // that left (as many copies of each as were used).
        if f.trigger_materials {
            let mut mats = self.sigf_left(ctx.trigger_card).map(|l| l.materials.clone()).unwrap_or_default();
            options.retain(|&r| {
                let Some(id) = self.card_at(r) else { return false };
                match mats.iter().position(|&m| m == id) {
                    Some(i) => {
                        mats.swap_remove(i);
                        true
                    }
                    None => false,
                }
            });
        }
    }

    /// `p`'s monster dealt `amount` battle damage to the opponent.
    pub(super) fn sigf_note_battle_damage(&mut self, p: PlayerId, amount: i32) {
        let turn = self.turn;
        let d = &mut self.sigf.dealt[p];
        *d = if d.0 == turn { (turn, d.1 + amount) } else { (turn, amount) };
    }

    /// The battle damage `p`'s monsters dealt to the opponent this turn.
    pub(super) fn sigf_dealt_this_turn(&self, p: PlayerId) -> i32 {
        let (turn, amount) = self.sigf.dealt[p];
        if turn == self.turn { amount } else { 0 }
    }

    /// The filters of `p`'s unused `survive_destruction_once` statics for
    /// this kind of destruction.
    fn sigf_survivors(&self, p: PlayerId, battle: bool) -> Vec<(CardRef, CardFilter)> {
        if self.sigf.survived[p] == Some(self.turn) {
            return Vec::new();
        }
        self.statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::SurviveDestructionOnce { filter, battle: b, effect } if owner == p && (if battle { b } else { effect }) => {
                    Some((src, CardFilter { include_self: true, ..*filter }))
                }
                _ => None,
            })
            .collect()
    }

    /// Whether the monster at `r` is one its controller's unused
    /// `survive_destruction_once` covers.
    fn sigf_covered(&self, r: CardRef, battle: bool) -> bool {
        r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| m.position.is_face_up() || battle)
            && self.sigf_survivors(r.player, battle).iter().any(|(src, f)| self.matches(f, r.player, r, Some(*src)))
    }

    /// Gaia Plate, Harpie Lady Sisters' Nest: a battle's destruction their
    /// sigil stops (it is used up for the turn).
    pub(super) fn sigf_survive_battle(&mut self, out: &mut BattleOutcome, a: CardRef, d: Option<CardRef>) {
        if out.destroy_attacker && self.sigf_covered(a, true) {
            out.destroy_attacker = false;
            self.sigf.survived[a.player] = Some(self.turn);
        }
        if let Some(d) = d
            && out.destroy_defender
            && self.sigf_covered(d, true)
        {
            out.destroy_defender = false;
            self.sigf.survived[d.player] = Some(self.turn);
        }
    }

    /// Harpie Lady Sisters' Nest: of the cards an effect is about to
    /// destroy, those a sigil saves (every covered monster of the same
    /// player at once; the sigil is used up for the turn).
    pub(super) fn sigf_survive_effect(&mut self, picked: &mut Vec<CardRef>) {
        for p in 0..2 {
            let saved: Vec<CardRef> = picked.iter().copied().filter(|&r| r.player == p && self.sigf_covered(r, false)).collect();
            if !saved.is_empty() {
                self.sigf.survived[p] = Some(self.turn);
                picked.retain(|r| !saved.contains(r));
            }
        }
    }

    /// Toon Kingdom: whether the monster at `r` can attack the turn it was
    /// Special Summoned.
    pub(super) fn sigf_summon_turn_attack(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::SummonTurnAttack { filter } => {
                owner == r.player && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        })
    }

    /// Level Up Chain: whether an effect of `card` (used by `user`) doesn't
    /// reach the face-up monster at `r`.
    pub(super) fn sigf_monster_effect_immune(&self, r: CardRef, card: CardId, user: PlayerId) -> bool {
        if r.loc != Location::Monster
            || card >= SIGIL_ID_BASE
            || !self.field_card(r).is_some_and(|m| m.position.is_face_up())
            || !self.card(card).is_some_and(|c| c.is_monster())
        {
            return false;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::UnaffectedByMonsterEffects { filter, opponent } => {
                owner == r.player
                    && (!opponent || user != owner)
                    && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        })
    }

    /// Agents of Heaven: whether `p` can use a sigil's effect "at
    /// chaining" (`chaining_own` with `no_chain`) on the link just added.
    pub(super) fn sigf_at_chaining(&self, p: PlayerId) -> bool {
        self.responses(p, WindowCause::Chain).iter().any(|a| match a {
            Action::Activate { source, .. } if source.loc == Location::Sigil => self
                .card_at(*source)
                .and_then(|id| self.card(id))
                .is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::ChainingOwn && e.no_chain)),
            _ => false,
        })
    }
}
