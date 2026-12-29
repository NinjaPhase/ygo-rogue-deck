//! What sigils you activate do that no card does: Fusion and Ritual Summons
//! with no Spell Card, Tribute Summons paid from the GY, monsters treated as
//! others, and a monster unaffected by other cards' effects.
//!
//! The summons ask for their cards one step at a time, as they are carried
//! out; their `can_...` queries say first that there is a way to finish.

use super::*;
use crate::card::Subtype;
use crate::script::op::{rule, summon, summon_rule};
use crate::state::Copied;

impl Duel {
    /// The names of the card at `r`, as alternate arts are one card: its
    /// own, or the one it copied (Mimicry, Perfect Adaptation), and those
    /// it is treated as too this turn (Tainted Goddess' Blessing).
    pub fn names_of(&self, r: CardRef) -> Vec<CardId> {
        // Tiki Peace's name, or the one its own effect gives it.
        let Some(id) = self.name_on_field(r).or_else(|| self.card_seen(r).map(|id| self.db.alt_art(id))) else { return Vec::new() };
        let mut out = vec![id];
        if let Some(f) = self.field_card(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up()) {
            if let Some(n) = f.name_turn.filter(|&(_, t)| t == self.turn).map(|(n, _)| n).or(f.copied.map(|c| c.name)) {
                out[0] = self.db.alt_art(n);
            }
            out.extend(f.treated_as.iter().filter(|&&(_, t)| t == self.turn).map(|&(n, _)| self.db.alt_art(n)));
        }
        out
    }

    /// The face-up monster at `r` is unaffected by the effects of the card
    /// at `by` (Blue-Eyes Radiance): of any card but itself, and never of a
    /// sigil's (rule `sigils-are-not-cards`).
    pub(super) fn unaffected_by(&self, r: CardRef, by: CardRef) -> bool {
        r != by && !self.is_sigil(by) && (self.unaffected(r) || self.card_at(by).is_some_and(|id| self.spell_trap_immune(r, by.player, id)))
    }

    /// A sigil keeps the face-up monster at `r` unaffected by `p`'s card
    /// `id`: a Spell or Trap (Blessing of Mars, Agents of Heaven), or their
    /// opponent's monster (Level Up Chain).
    pub(super) fn spell_trap_immune(&self, r: CardRef, p: PlayerId, id: CardId) -> bool {
        let asked = r.loc == Location::Monster
            && !self.lasting.asking_immune.get()
            && self.players.iter().any(|p| !p.sigils.is_empty())
            && self.field_card(r).is_some_and(|f| f.position.is_face_up())
            && self.card(id).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap | CardKind::Monster));
        if !asked {
            return false;
        }
        // Level Up Chain.
        if self.card(id).is_some_and(|c| c.is_monster()) {
            self.lasting.asking_immune.set(true);
            let yes = p != r.player && self.opponents_sigil_rule(rule::OPPONENT_MONSTER_IMMUNE, r, p);
            self.lasting.asking_immune.set(false);
            return yes;
        }
        self.lasting.asking_immune.set(true);
        let yes = self.card(id).is_some_and(|c| c.name != "The Sanctuary in the Sky") && self.sigil_rule(rule::SPELL_TRAP_IMMUNE, r) || self.opponents_sigil_rule(rule::OPPONENT_SPELL_TRAP_IMMUNE, r, p);
        self.lasting.asking_immune.set(false);
        yes
    }

    /// A rule of `kind` holds for the card at `r`, of a sigil of `p`'s
    /// opponent.
    pub(super) fn opponents_sigil_rule(&self, kind: u16, r: CardRef, p: PlayerId) -> bool {
        self.players.iter().any(|p| !p.sigils.is_empty()) && self.rules(kind).into_iter().any(|(at, pred)| at.player != p && self.script_pred_on(at, pred, r))
    }

    /// The face-up monster `p` controls with the lowest ATK (or the highest),
    /// the leftmost of those tied: always one, so equal ATK never guards a
    /// whole field (as upstream).
    pub(super) fn weakest_of(&self, p: PlayerId, highest: bool) -> Option<CardRef> {
        let up = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some_and(|f| f.position.is_face_up()));
        up.min_by_key(|&r| if highest { -self.atk(r) } else { self.atk(r) })
    }

    /// The Tributes sigils take off for the monster in the hand at `r`
    /// (Tribute Free, each copy).
    pub(super) fn tributes_off(&self, r: CardRef) -> usize {
        if r.loc != Location::Hand || self.players[r.player].sigils.is_empty() {
            return 0;
        }
        self.rules(rule::ONE_LESS_TRIBUTE).into_iter().filter(|&(at, pred)| at.player == r.player && self.script_pred_on(at, pred, r)).count()
    }

    /// A sigil of the player whose hand `hand` is in lets the monster at `r`
    /// be 2 Tributes for that one (Baby Dragon).
    pub(super) fn sigil_doubles_tribute(&self, r: CardRef, hand: CardRef) -> bool {
        (0..self.players[hand.player].sigils.len()).map(|i| CardRef::sigil(hand.player, i)).any(|at| {
            self.card_at(at).and_then(|id| self.card(id)).into_iter().flat_map(|c| &c.effects).any(|e| {
                let holds = |rule: u16, to: CardRef| e.continuous.iter().any(|c| matches!(*c, Continuous::Rule { kind, pred } if kind == rule && self.script_pred_on(at, pred, to)));
                holds(rule::TWO_TRIBUTES, r) && holds(rule::DOUBLE_TRIBUTE, hand)
            })
        })
    }

    /// The monster at `r` was the last to attack this Battle Phase, and a
    /// sigil lets it attack again in a row (Baby Dragon): once its own
    /// attacks are used up, the next uses the sigil's.
    pub(super) fn attacks_again(&self, r: CardRef) -> bool {
        self.attacks_twice(r) || self.field_card(r).is_some_and(|m| m.attacks_this_turn > 0 && self.bp_attacker == Some(m.uid)) && self.sigil_rule(rule::ATTACKS_AGAIN, r)
    }

    /// The monster at `r` attacked once, the last to attack, and a sigil lets
    /// it attack twice in a row (Overwhelming Numbers): that uses nothing.
    pub(super) fn attacks_twice(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| m.attacks_this_turn == 1 && self.bp_attacker == Some(m.uid)) && self.sigil_rule(rule::ATTACKS_TWICE, r)
    }

    /// A sigil negates every Spell effect, or every Trap effect, that was
    /// activated, or its player's monster effects (Spells No More, Traps No
    /// More, Iron Silence): that of the link `l`.
    pub(super) fn activations_negated(&self, l: &Link, ev: &mut Vec<Event>) -> bool {
        use crate::script::op::players_rule as pr;
        let kind = match self.card(l.card).map(|c| c.kind) {
            Some(CardKind::Monster) if l.source.loc == Location::SpellTrap => return false,
            Some(CardKind::Monster) => pr::NEGATES_OWN_MONSTERS,
            Some(CardKind::Spell) => pr::NEGATES_SPELLS,
            Some(CardKind::Trap) => pr::NEGATES_TRAPS,
            _ => return false,
        };
        let whose = if kind == pr::NEGATES_OWN_MONSTERS { l.player..l.player + 1 } else { 0..2 };
        let Some(p) = whose.into_iter().find(|&p| self.has_players_rule(p, kind)) else { return false };
        let by = self.sigil_effects(p).find(|(_, c)| matches!(c, Continuous::PlayersRule { kind: k, .. } if *k == kind)).and_then(|(at, _)| self.card_at(at));
        ev.push(Event::Negated { player: l.player, card: l.card, by });
        true
    }

    /// `p` used one of the turn's Normal Summons or Sets: the only one, but
    /// for a sigil's (Conscription Drum's 2, not more with another copy).
    pub(super) fn use_normal_summon(&mut self, p: PlayerId) {
        let turn = self.turn;
        let most = self.players_rules(p, crate::script::op::players_rule::NORMAL_SUMMONS).into_iter().max().unwrap_or(1);
        let used = &mut self.lasting.sigils.normal_uses[p];
        *used = if used.0 == turn { (turn, used.1 + 1) } else { (turn, 1) };
        if used.1 >= most {
            self.players[p].normal_summoned_this_turn = true;
        }
    }

    /// The turn of `p`'s next Standby Phase to end after now, or the one
    /// after it if theirs is going on (Seal of the Sun).
    pub(super) fn standby_after(&self, p: PlayerId) -> u32 {
        match (self.turn_player == p, self.phase) {
            (true, Phase::Draw) => self.turn,
            (true, _) => self.turn + 2,
            _ => self.turn + 1,
        }
    }

    /// The monster at `r` isn't destroyed by card effects till a Standby
    /// Phase ends (Seal of the Sun).
    pub(super) fn sealed(&self, r: CardRef) -> bool {
        let until = self.field_card(r).filter(|_| r.loc == Location::Monster).and_then(|f| f.effect_proof_until);
        until.is_some_and(|t| self.turn < t || self.turn == t && matches!(self.phase, Phase::Draw | Phase::Standby))
    }

    /// The sigil it is by.
    pub(super) fn sealed_by(&self, r: CardRef) -> Option<CardRef> {
        self.sealed(r).then(|| self.noted_sigil(r, self.field_card(r)?.effect_proof_until?)).flatten()
    }

    /// The monster at `r` attacks with its DEF: from face-up Defense
    /// Position, by a sigil (Shield Bash).
    pub(super) fn attacks_with_def(&self, r: CardRef) -> bool {
        self.players.iter().any(|p| !p.sigils.is_empty())
            && self.field_card(r).is_some_and(|f| f.position == Position::FaceUpDefense)
            && self.sigil_rule(rule::ATTACKS_WITH_DEF, r)
    }

    /// What the attacker at `r` battles with: its ATK, or its DEF.
    pub(super) fn attack_value(&self, r: CardRef) -> i32 {
        if self.attacks_with_def(r) { self.def(r) } else { self.atk(r) }
    }

    pub(super) fn unaffected(&self, r: CardRef) -> bool {
        r.loc == Location::Monster && self.field_card(r).is_some_and(|f| f.position.is_face_up() && f.unaffected_until.is_some_and(|t| self.turn <= t))
    }

    /// What sigils make `p`'s monsters in `loc`, wherever they are: their
    /// Types, Attributes or archetypes (`kind`: `op::everywhere`), `None`
    /// when no sigil does. What was declared last as the Duel started; else
    /// what was chosen for the run; else all that the Transplants give; else
    /// every one, if a sigil gives them (rule
    /// `sigils-that-change-what-monsters-are`).
    pub(super) fn made(&self, p: PlayerId, loc: Location, kind: i32) -> Option<Vec<String>> {
        use crate::script::op::everywhere as ev;
        if self.players.iter().all(|p| p.sigils.is_empty()) {
            return None;
        }
        let index: &[&str] = if kind == ev::RACE { &crate::effects::ALL_RACES } else { &crate::effects::ALL_ATTRIBUTES };
        let mut declared: Option<(usize, u16)> = None;
        let mut chosen = Vec::new();
        let mut given = Vec::new();
        let mut every = Vec::new();
        for q in 0..2 {
            for (at, c) in self.sigil_effects(q) {
                let Continuous::Everywhere { whose, kind: k, what, main_only } = *c else { continue };
                if k != kind || !super::util::players_for(whose, q).contains(&p) || main_only && matches!(loc, Location::Extra | Location::Banished) {
                    continue;
                }
                match what {
                    ev::EVERY => every = index.iter().map(|x| x.to_string()).collect(),
                    ev::DECLARED | ev::DECLARED_SECOND => {
                        declared = declared.max(self.sigil_declared(at, what == ev::DECLARED_SECOND));
                    }
                    ev::CHOSEN => chosen.extend(self.sigil_choice(at)),
                    i => {
                        let x = index[i as usize].to_string();
                        if !given.contains(&x) {
                            given.push(x);
                        }
                    }
                }
            }
        }
        if let Some((_, d)) = declared {
            return index.get(d as usize).map(|x| vec![x.to_string()]);
        }
        [chosen, given, every].into_iter().find(|x| !x.is_empty())
    }

    /// [`Self::made`], for the card at `r`: only monsters, and not the
    /// face-down ones on the field.
    pub(super) fn made_at(&self, r: CardRef, kind: i32) -> Option<Vec<String>> {
        let monster = r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up())
            || matches!(r.loc, Location::Hand | Location::Deck | Location::Extra | Location::Grave | Location::Banished)
                && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster());
        if monster { self.made(r.player, r.loc, kind) } else { None }
    }

    /// The Types the monster `id` has face-up on `p`'s field (or in their
    /// `loc`), as sigils make it.
    pub(super) fn races_in(&self, p: PlayerId, loc: Location, id: CardId) -> Vec<String> {
        self.made(p, loc, crate::script::op::everywhere::RACE).unwrap_or_else(|| self.card(id).and_then(|c| c.race.clone()).into_iter().collect())
    }

    /// What the player of the sigil at `at` chose as they gained it.
    pub(super) fn sigil_choice(&self, at: CardRef) -> Option<String> {
        self.sigil_card(at)?.choice.clone()
    }

    /// The sigil at `at` as its player brought it into the Duel.
    pub(super) fn sigil_card(&self, at: CardRef) -> Option<&SigilCard> {
        let n = self.card_at(at)?.checked_sub(super::SIGIL_ID_BASE)? as usize;
        self.cfg.sigils.iter().flatten().nth(n)
    }

    /// The card at `r` is an "`archetype`" card: by its name, or its text,
    /// or a sigil's (Name Changer: one treated as a "Harpie Lady" card is a
    /// "Harpie" card too).
    pub(super) fn in_archetype(&self, r: CardRef, archetype: &str) -> bool {
        self.names_of(r).into_iter().any(|id| self.db.is_archetype(id, archetype))
            || self.made_at(r, crate::script::op::everywhere::ARCHETYPE).is_some_and(|all| all.iter().any(|a| a.contains(archetype)))
    }

    /// The Types face-up Field Spells give ATK or DEF to, for a monster a
    /// sigil makes those too (Cold Blood). Its filter reads the Types the
    /// monster has without them.
    pub(super) fn field_spell_types(&self, r: CardRef) -> Vec<String> {
        if self.reading_types.get() || self.players.iter().all(|p| p.sigils.is_empty()) {
            return Vec::new();
        }
        self.reading_types.set(true);
        let yes = self.sigil_rule(rule::FIELD_SPELL_TYPES, r);
        self.reading_types.set(false);
        if !yes {
            return Vec::new();
        }
        let up = self.players.iter().filter_map(|p| p.field_zone.as_ref()).filter(|f| f.position.is_face_up());
        up.filter_map(|f| self.card(f.card))
            .flat_map(|c| c.continuous())
            .filter_map(|c| match c {
                Continuous::Boost { races, atk, def } if *atk > 0 || *def > 0 => Some(races.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// A sigil of either player makes the face-up monster at `r` every Type
    /// and Attribute (Perfect Adaptation). Its filter reads the Types the
    /// monster has without it.
    pub(super) fn every_type(&self, r: CardRef) -> bool {
        if self.reading_types.get() || self.players.iter().all(|p| p.sigils.is_empty()) {
            return false;
        }
        self.reading_types.set(true);
        let yes = self.sigil_rule(rule::EVERY_TYPE_AND_ATTRIBUTE, r);
        self.reading_types.set(false);
        yes
    }

    /// A sigil's rule of `kind` holds for the card at `r`: one with a
    /// `limit:`, only while it has a use left.
    pub(super) fn sigil_rule(&self, kind: u16, r: CardRef) -> bool {
        self.sigil_rule_at(kind, r).is_some()
    }

    /// The sigil (and which effect of it) whose rule of `kind` holds for the
    /// card at `r`: one with no limit, if there is one.
    pub(super) fn sigil_rule_at(&self, kind: u16, r: CardRef) -> Option<(CardRef, usize)> {
        let mut limited = None;
        for p in 0..2 {
            for (i, s) in self.players[p].sigils.iter().enumerate() {
                let at = CardRef::sigil(p, i);
                for (k, e) in self.card(s.id).into_iter().flat_map(|c| c.effects.iter().enumerate()) {
                    let holds = |c: &Continuous| matches!(*c, Continuous::Rule { kind: x, pred } if x == kind && self.script_pred_on(at, pred, r));
                    if !e.continuous.iter().any(holds) {
                        continue;
                    }
                    if !e.limited() {
                        return Some((at, k));
                    }
                    if limited.is_none() && !self.sigil_used(at, k) {
                        limited = Some((at, k));
                    }
                }
            }
        }
        limited
    }

    /// The monster in `p`'s `zone` changes its position, or is Flip
    /// Summoned: in the turn it came, a sigil lets it (Restless Stone).
    pub(super) fn moves_at_once(&mut self, p: PlayerId, zone: usize) {
        let r = CardRef::monster(p, zone);
        if self.field_card(r).is_some_and(|m| m.placed_turn >= self.turn) {
            self.use_sigil_rule(rule::CHANGES_POSITION_AT_ONCE, r);
        }
    }

    /// A sigil's rule of `kind` was used for the card at `r`: it counts, if
    /// the rule has a `limit:`. Whether there was one to use.
    pub(super) fn use_sigil_rule(&mut self, kind: u16, r: CardRef) -> bool {
        let Some((at, effect)) = self.sigil_rule_at(kind, r) else { return false };
        if let Some(id) = self.card_at(at) {
            self.count_use(at.player, at, id, effect);
        }
        true
    }

    /// The Spirit's effect that returns it to the hand may be passed on:
    /// its controller's sigil lets it stay (Spirit Sanctuary).
    pub(super) fn may_stay(&self, c: &Pending) -> bool {
        c.trigger == Trigger::EndPhase
            && c.source.loc == Location::Monster
            && self.card(c.card).is_some_and(|d| d.subtypes.contains(&Subtype::Spirit))
            && self.sigil_rule(rule::MAY_STAY_ON_FIELD, c.source)
    }

    /// The effect asked about now returns a Spirit monster that may stay on
    /// the field instead (Spirit Sanctuary, Good Spirits).
    pub fn choosing_to_stay(&self) -> bool {
        self.choosing.is_some_and(|c| self.may_stay(&c))
    }

    /// The monster in the Damage Step's battle loses its ATK to its attacker
    /// (Jin Trio), till the End Phase. No chain.
    pub(super) fn attacked_loses_atk(&mut self, attacker: CardRef, defender: CardRef) {
        // Almighty keeps its ATK.
        if attacker.player == defender.player || !self.sigil_rule(rule::ATTACKED_LOSES_ATK, attacker) || self.sigil_rule(rule::NO_STAT_LOSS, defender) {
            return;
        }
        let turn = self.turn;
        if let Some(id) = self.sigil_rule_at(rule::ATTACKED_LOSES_ATK, attacker).and_then(|(at, _)| self.card_at(at)) {
            self.note_by_sigil(id, defender, turn);
        }
        if let Some(m) = self.field_card_mut(defender).filter(|m| m.position.is_face_up()) {
            m.turn_atk = Some((0, turn));
        }
    }

    /// `p` can't banish cards from their GY now (Kycoo, Necrovalley).
    fn grave_shut(&self, p: PlayerId) -> bool {
        self.grave_banish_banned(p) || self.grave_locked(p)
    }

    /// `p` can't Special Summon by a sigil now.
    pub(super) fn summons_shut(&self, p: PlayerId) -> bool {
        self.special_locked(p, 0) || self.summons_only(p).is_some()
    }

    // ------------------------------------------------------------- Spells

    /// The Set Spell Card at `r` can be activated as a Quick-Play one could:
    /// in the opponent's turn (Spell Ambush), or in either from the turn
    /// after it was Set (Spell Sanctuary).
    pub(super) fn quick_spell(&self, p: PlayerId, r: CardRef) -> bool {
        use crate::script::op::players_rule as pr;
        r.player == p
            && matches!(r.loc, Location::SpellTrap | Location::FieldZone)
            && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell)
            && self.field_card(r).is_some_and(|f| {
                !f.position.is_face_up() && (self.turn_player != p && self.has_players_rule(p, pr::SETS_ACT_IN_THEIR_TURN) || f.placed_turn < self.turn && self.has_players_rule(p, pr::SETS_ARE_QUICK))
            })
    }

    /// The Spell Card at `r`, resolved, that `p` activated goes to its
    /// owner's hand, not to the GY, by `p`'s sigil (Spell Ambush).
    pub(super) fn back_after_resolving(&mut self, p: PlayerId, r: CardRef, ev: &mut Vec<Event>) -> bool {
        if self.turn_player == p || r.player != p || self.card_at(r).and_then(|id| self.card(id)).is_none_or(|c| c.kind != CardKind::Spell) || !self.use_sigil_rule(rule::BACK_AFTER_RESOLVING, r) {
            return false;
        }
        let owner = self.owner_of(r);
        if let Some((moved, _)) = self.take(r, ev) {
            let card = moved.id;
            if self.put_in_hand(owner, moved, ev) {
                ev.push(Event::ReturnedToHand { player: p, card });
            }
        }
        true
    }

    /// The effect of a "Gadget" monster would add `cards` to the hand, one
    /// of them alone another "Gadget" monster a sigil Special Summons
    /// instead (Gadget Call): where it was and where it is now. `Err`: its
    /// position is being asked.
    pub(super) fn summoned_not_added(&mut self, cards: &[CardRef], ctx: &mut Ctx, ev: &mut Vec<Event>) -> Result<Option<(CardRef, CardRef)>, ()> {
        if !self.card(ctx.card).is_some_and(|c| c.is_monster()) || !self.db.is_archetype(ctx.card, "Gadget") {
            return Ok(None);
        }
        let itself = ctx.this.and_then(|t| self.tracked(t)).map(|t| t.uid);
        let which: Vec<CardRef> = cards.iter().copied().filter(|&r| self.tracked(r).map(|t| t.uid) != itself && self.sigil_rule(rule::SUMMONED_NOT_ADDED, r)).collect();
        let &[r] = which.as_slice() else { return Ok(None) };
        let p = r.player;
        if self.special_locked(p, ctx.card) || self.summons_only(p).is_some() || !self.has_room(p, 0) || self.placing_banned_for(p, r) {
            return Ok(None);
        }
        if ctx.positions.is_empty() {
            self.choosing_position = Some((p, ctx.card, self.card_at(r).unwrap_or_default()));
            return Err(());
        }
        let position = if ctx.positions.remove(0) { Position::FaceUpDefense } else { Position::FaceUpAttack };
        self.use_sigil_rule(rule::SUMMONED_NOT_ADDED, r);
        let zone = self.vm_special_summon(p, r, position, false, ctx.card, false, ev);
        Ok(zone.map(|z| (r, CardRef::monster(p, z))))
    }

    fn placing_banned_for(&self, p: PlayerId, r: CardRef) -> bool {
        self.card_at(r).is_none_or(|id| self.cannot_place(p, id, true, &[]) || self.summon_banned(p, id))
    }

    // ------------------------------------------------------------- Fusion

    /// Whether `picked` and others of `pool` can be the Fusion Materials of
    /// the Fusion Monster `fusion` for `p` (every one of `picked` used).
    pub(super) fn fusion_completes(&self, p: PlayerId, fusion: CardId, pool: &[CardRef], picked: &[CardRef]) -> bool {
        let n = self.fusion_material_count(fusion);
        if n == 0 || picked.len() > n {
            return false;
        }
        // Only a material on the field makes room, so without one in the
        // pool this is settled first.
        let on_field = |r: &CardRef| r.loc == Location::Monster;
        let fits = |set: &[CardRef]| self.takes(p, fusion, set);
        let settled = !pool.iter().chain(picked).any(on_field);
        if settled && !fits(&[]) {
            return false;
        }
        let rest: Vec<CardRef> = pool.iter().copied().filter(|r| !picked.contains(r)).collect();
        if self.any_material(p) {
            // Any monsters, as many as it takes.
            return picked.len() + rest.len() >= n && (settled || combinations(&rest, n - picked.len()).into_iter().any(|more| fits(&[picked, &more].concat())));
        }
        if let Some(k) = self.summon_rule(fusion, summon_rule::MATERIAL_TYPE) {
            let race = crate::effects::RACES.get((k & 0xFF) as usize).copied().unwrap_or_default();
            let of = |r: &CardRef| self.races_of(*r).iter().any(|x| x.eq_ignore_ascii_case(race));
            let rest: Vec<CardRef> = rest.into_iter().filter(of).collect();
            if !picked.iter().all(of) || picked.len() + rest.len() < n {
                return false;
            }
            return settled || combinations(&rest, n - picked.len()).into_iter().any(|more| fits(&[picked, &more].concat()));
        }
        let Some(wants) = self.db.script(fusion).map(|s| s.materials.clone()) else { return false };
        let own_only = self.summon_rule(fusion, summon_rule::MATERIALS_ONLY).is_some();
        let mut set = Vec::new();
        self.match_materials(&wants, picked, &rest, own_only, &mut set, &|set| settled || fits(set))
    }

    /// Any monster is any Fusion Material for `p`'s Fusion Summons (Fusion
    /// Gate).
    pub(super) fn any_material(&self, p: PlayerId) -> bool {
        self.has_players_rule(p, crate::script::op::players_rule::ANY_MATERIAL)
    }

    /// Match the materials `wants` from the `set`'s length on, each with a
    /// card of `picked` (all of them used in the end) or of `rest`; one may
    /// be a substitute, unless `own_only`.
    fn match_materials(&self, wants: &[CardId], picked: &[CardRef], rest: &[CardRef], own_only: bool, set: &mut Vec<CardRef>, fits: &dyn Fn(&[CardRef]) -> bool) -> bool {
        let Some(&want) = wants.get(set.len()) else { return fits(set) };
        let left = picked.iter().filter(|r| !set.contains(r)).count();
        let from_rest: &[CardRef] = if wants.len() - set.len() > left { rest } else { &[] };
        // Copies off the field are alike.
        let mut seen: Vec<CardId> = Vec::new();
        for (k, &r) in picked.iter().chain(from_rest).enumerate() {
            if set.contains(&r) {
                continue;
            }
            let Some(id) = self.card_at(r) else { continue };
            if k >= picked.len() && r.loc != Location::Monster {
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
            }
            let own = self.names_of(r).contains(&self.db.alt_art(want));
            let stand_in = !own && !own_only && self.db.script(id).is_some_and(|s| s.substitute);
            if !own && !stand_in {
                continue;
            }
            set.push(r);
            if self.match_materials(wants, picked, rest, own_only || stand_in, set, fits) {
                return true;
            }
            set.pop();
        }
        false
    }

    /// The Fusion Monsters `p` can Fusion Summon with cards of `pool`.
    fn fusions_from(&self, p: PlayerId, pool: &[CardRef]) -> (Vec<CardRef>, Vec<CardRef>) {
        let banned = self.prohibitions();
        let shut = self.grave_shut(p);
        let pool: Vec<CardRef> = pool
            .iter()
            .copied()
            .filter(|&r| !(r.loc == Location::Grave && shut) && !(banned && self.prohibited_at(r)) && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()))
            .collect();
        if self.summons_shut(p) || self.extra_locked(p) {
            return (pool, Vec::new());
        }
        let extra = (0..self.players[p].extra.len()).map(|i| CardRef::extra(p, i));
        let fusions = extra
            .filter(|&r| {
                self.card_at(r).is_some_and(|id| !(banned && self.prohibited_name(id)) && !self.special_only(id) && self.fusion_completes(p, id, &pool, &[]))
            })
            .collect();
        (pool, fusions)
    }

    /// `can_fusion_summon(<cards>)`.
    pub(super) fn can_fusion_summon(&self, p: PlayerId, pool: &[CardRef]) -> bool {
        !self.fusions_from(p, pool).1.is_empty()
    }

    /// `fusion_summon_with(<cards>)` and `fusion_summon_banishing(<cards>)`:
    /// the player picks a Fusion Monster, then its Fusion Materials among
    /// the cards. The monster, or `None` while they are asked.
    pub(super) fn fuse_from(&mut self, pool: &[CardRef], banish: bool, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<CardRef>> {
        let me = ctx.me;
        let (pool, fusions) = self.fusions_from(me, pool);
        let Some(&fusion) = ctx.picked.first() else {
            if fusions.is_empty() {
                return Some(Vec::new());
            }
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, "Choose a Fusion Monster to Fusion Summon".into(), fusions, 1, 1) });
            return None;
        };
        let id = self.card_at(fusion).unwrap_or_default();
        let n = self.fusion_material_count(id);
        if ctx.picked.len() < 1 + n {
            let name = self.card(id).map(|c| c.name.clone()).unwrap_or_default();
            let what = if banish { " to banish" } else { "" };
            let prompt = format!("Choose the {n} Fusion Materials for \"{name}\"{what}");
            let usable = pool.iter().copied().filter(|&r| self.fusion_completes(me, id, &pool, &[r])).collect();
            self.picking = Some(Picking { good: true, fusion: Some(id), ..Picking::new(me, ctx.card, prompt, usable, n, n) });
            return None;
        }
        let materials: Vec<CardRef> = ctx.picked[1..].to_vec();
        if !self.fusion_fine(me, id, &materials) {
            ctx.picked.clear();
            return Some(Vec::new());
        }
        if !self.take_seat(id, &materials, ctx) {
            return None;
        }
        let defense = self.fusion_position(id, ctx)?;
        ctx.picked.clear();
        Some(self.fuse(me, fusion, &materials, banish, defense, ctx.card, ctx.procedure, ev).into_iter().collect())
    }

    /// `set` is all of the Fusion Materials of `fusion`.
    pub(super) fn fusion_fine(&self, p: PlayerId, fusion: CardId, set: &[CardRef]) -> bool {
        set.len() == self.fusion_material_count(fusion) && self.fusion_completes(p, fusion, &[], set)
    }

    /// The battle position the user picked for the Fusion Monster `card`
    /// (`true`: Defense), about to be Summoned: rule
    /// `fusion-position-is-chosen`. `None`: they are asked. A monster that
    /// rides a Dragon instead needs none.
    pub(super) fn fusion_position(&mut self, card: CardId, ctx: &mut Ctx) -> Option<bool> {
        if self.only_rides(ctx.me, card) {
            return Some(false);
        }
        if ctx.positions.is_empty() {
            self.choosing_position = Some((ctx.me, ctx.card, card));
            return None;
        }
        Some(ctx.positions.remove(0))
    }

    /// Fusion Summon the monster at `fusion`, in the Extra Deck, in face-up
    /// Attack or (`defense`) Defense Position, with these materials: sent to the GY, or banished (Fusion Gate).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fuse(&mut self, me: PlayerId, fusion: CardRef, materials: &[CardRef], banish: bool, defense: bool, by: CardId, procedure: bool, ev: &mut Vec<Event>) -> Option<CardRef> {
        let fusion_card = self.card_at(fusion);
        // It rides a Dragon instead.
        let seat = self.lasting.sigils.seat.take();
        let rides = fusion_card.is_some_and(|id| self.only_rides(me, id));
        if rides && seat.is_none() {
            return None;
        }
        let mut mats = Vec::new();
        for (r, moved, _, owner) in self.take_all(materials, ev) {
            let card = moved.id;
            if banish {
                self.put_in_banished(owner, moved, r, me, ev);
            } else {
                self.put_in_grave(owner, moved, false);
            }
            // The card as it is there (a pile renews what it takes):
            // De-Fusion, Supply and Oblivion Fusion Destruction find it.
            let pile = if banish { &self.players[owner].banished } else { &self.players[owner].graveyard };
            if let Some(c) = pile.cards().last().filter(|c| c.uid == moved.uid) {
                mats.push(c.tracked());
            }
            if !banish {
                ev.push(Event::SentToGrave { player: r.player, card });
            }
        }
        // The Extra Deck's indices hold (nothing else moved there).
        if self.card_at(fusion) != fusion_card {
            return None;
        }
        if let Some(dragon) = seat.filter(|_| rides) {
            self.ride_instead(fusion, dragon, me, ev);
            return None;
        }
        let position = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
        let z = self.vm_special_summon(me, fusion, position, true, by, procedure, ev)?;
        let at = CardRef::monster(me, z);
        self.fusion_mats.push((self.tracked(at)?, mats));
        self.note_fused(me, at, by);
        Some(at)
    }

    /// `summon_fusion_materials()`: the materials of the Fusion Summoned
    /// monster that left the field, from `p`'s GY or banishment, those that
    /// can be: which of them, when there is no room for all, is the
    /// player's pick.
    pub(super) fn left_materials(&self, p: PlayerId, fusion: Option<Tracked>) -> Vec<CardRef> {
        let Some((_, mats)) = fusion.and_then(|t| self.fusion_mats.iter().rev().find(|(f, _)| *f == t)) else { return Vec::new() };
        mats.iter().filter_map(|&m| self.find(m)).filter(|r| r.player == p && matches!(r.loc, Location::Grave | Location::Banished)).collect()
    }

    /// The monster at `r` was Fusion Summoned and its materials are known.
    pub(super) fn fusion_summoned(&self, r: CardRef) -> bool {
        r.loc == Location::Monster && self.tracked(r).is_some_and(|t| self.fusion_mats.iter().any(|(f, _)| *f == t))
    }

    /// The Ritual Monster at `at` is Ritual Summoned, its Tributes gone.
    pub(super) fn ritual_out(&mut self, me: PlayerId, at: CardRef, defense: bool, by: CardId, procedure: bool, ev: &mut Vec<Event>) -> Option<CardRef> {
        let id = self.card_at(at)?;
        let seat = self.lasting.sigils.seat.take();
        if self.only_rides(me, id) {
            self.ride_instead(at, seat?, me, ev);
            if at.loc == Location::Deck {
                self.shuffle_deck(me);
                ev.push(Event::DeckShuffled { player: me });
            }
            return None;
        }
        let position = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
        let zone = self.vm_special_summon(me, at, position, false, by, procedure, ev)?;
        // Shown as a Ritual Summon, not a plain Special Summon.
        if let Some(e) = ev.iter_mut().rev().find(|e| matches!(e, Event::SpecialSummon { card, zone: z, .. } if *card == id && *z == zone)) {
            *e = Event::RitualSummon { player: me, card: id, zone };
            self.lasting.sigils.rituals[me] += 1;
        }
        // By a card its text doesn't name: a Ritual Summon all the same.
        if let Some(m) = self.players[me].monsters[zone].as_mut() {
            m.proper = true;
            self.lasting.sigils.how.push((m.uid, summon::RITUAL));
        }
        if at.loc == Location::Deck {
            self.shuffle_deck(me);
            ev.push(Event::DeckShuffled { player: me });
        }
        Some(CardRef::monster(me, zone))
    }

    /// The Ritual Monsters a Ritual Spell Card `p` activates can Ritual
    /// Summon with no Tributes (Unbound Rite); none without that sigil.
    pub(super) fn free_rituals(&self, p: PlayerId) -> Vec<CardRef> {
        let free = self.sigil_effects(p).any(|(_, c)| matches!(c, Continuous::Rule { kind: rule::FREE_RITUAL_SPELLS, .. }));
        if !free || self.summons_shut(p) {
            return Vec::new();
        }
        let pl = &self.players[p];
        [(Location::Hand, pl.hand.len()), (Location::Deck, pl.deck.len()), (Location::Extra, pl.extra.len())]
            .into_iter()
            .flat_map(|(loc, n)| (0..n).map(move |i| CardRef::new(p, loc, i)))
            .filter(|&r| self.ritual_monster(p, r) && self.card_at(r).is_some_and(|id| self.takes(p, id, &[])))
            .collect()
    }

    /// The card `id` is a Ritual Spell Card and `p` can Ritual Summon with
    /// it for no Tributes.
    pub(super) fn ritual_spell_free(&self, p: PlayerId, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&Subtype::Ritual)) && !self.free_rituals(p).is_empty()
    }

    /// A Ritual Spell's Ritual Summon with no Tributes, `tributes`: it could
    /// Tribute too, so its player says which. `Err(true)`: they Tribute;
    /// `Err(false)`: they are being asked.
    pub(super) fn free_ritual(&mut self, tributes: bool, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Result<Vec<CardRef>, bool> {
        let me = ctx.me;
        if !self.ritual_spell_free(me, ctx.card) {
            return Err(true);
        }
        let options = self.free_rituals(me);
        if tributes {
            match ctx.answers.first() {
                None => {
                    self.asking = Some((me, ctx.card, "Ritual Summon any Ritual Monster without Tributing?".into()));
                    return Err(false);
                }
                Some(false) => return Err(true),
                Some(true) => {}
            }
        }
        let Some(&monster) = ctx.picked.first() else {
            ctx.positions.clear();
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, "Choose a Ritual Monster to Ritual Summon".into(), options, 1, 1) });
            return Err(false);
        };
        let id = self.card_at(monster).unwrap_or_default();
        if !self.take_seat(id, &[], ctx) {
            return Err(false);
        }
        let rides = self.only_rides(me, id);
        if !rides && ctx.positions.is_empty() {
            self.choosing_position = Some((me, ctx.card, id));
            return Err(false);
        }
        let defense = !rides && ctx.positions.remove(0);
        ctx.picked.clear();
        ctx.pick_done = false;
        ctx.answers.clear();
        Ok(self.ritual_out(me, monster, defense, ctx.card, false, ev).into_iter().collect())
    }

    // ------------------------------------------------- Fusion, no materials

    /// The Fusion Monsters in `p`'s Extra Deck they could Fusion Summon now
    /// with no materials (Fusion Gate): none that is only Summoned its own
    /// way (XYZ-Dragon Cannon).
    pub(super) fn bare_fusions(&self, p: PlayerId) -> Vec<CardRef> {
        if self.summons_shut(p) || self.extra_locked(p) {
            return Vec::new();
        }
        let banned = self.prohibitions();
        (0..self.players[p].extra.len())
            .map(|i| CardRef::extra(p, i))
            .filter(|&r| {
                self.card_at(r).is_some_and(|id| self.card(id).is_some_and(|c| c.is_extra_deck()) && !(banned && self.prohibited_name(id)) && !self.special_only(id) && !self.summon_barred(p, id) && self.takes(p, id, &[]))
            })
            .collect()
    }

    /// `fusion_summon_without_materials()`. `false` while they are asked.
    pub(super) fn fuse_bare(&mut self, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let options = self.bare_fusions(ctx.me);
        if options.is_empty() {
            return true;
        }
        let Some(&fusion) = ctx.picked.first() else {
            self.picking = Some(Picking { good: true, ..Picking::new(ctx.me, ctx.card, "Choose a Fusion Monster to Fusion Summon".into(), options, 1, 1) });
            return false;
        };
        let id = self.card_at(fusion).unwrap_or_default();
        if !self.take_seat(id, &[], ctx) {
            return false;
        }
        let Some(defense) = self.fusion_position(id, ctx) else { return false };
        ctx.picked.clear();
        ctx.pick_done = false;
        self.fuse(ctx.me, fusion, &[], false, defense, ctx.card, ctx.procedure, ev);
        true
    }

    // ------------------------------------------------------------- Spirits

    /// The Spirit monsters in `p`'s hand they can Tribute Summon now by
    /// banishing monsters from their GY, and those monsters.
    fn spirits_for_grave(&self, p: PlayerId) -> (Vec<CardRef>, Vec<CardRef>) {
        let pl = &self.players[p];
        let grave: Vec<CardRef> = (0..pl.graveyard.len()).map(|i| CardRef::grave(p, i)).filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster())).collect();
        if pl.normal_summoned_this_turn || self.normal_summons_banned(p) || self.no_tributing(p) || self.summon_locked(p, 0) || self.grave_shut(p) || pl.free_monster_zone().is_none() {
            return (Vec::new(), grave);
        }
        let mut acts = Vec::new();
        for i in 0..pl.hand.len() {
            let r = CardRef::hand(p, i);
            let Some(card) = self.card_at(r).and_then(|id| self.card(id)) else { continue };
            let n = self.tributes_for(r);
            if card.subtypes.contains(&Subtype::Spirit)
                && card.can_normal_summon()
                && !self.special_only(card.id)
                && !(self.prohibitions() && self.prohibited_at(r))
                && !self.summon_banned(p, card.id)
                && !self.cannot_place(p, card.id, true, &[])
                && n > 0
                && grave.len() >= n
            {
                acts.push(r);
            }
        }
        (acts, grave)
    }

    /// `can_summon_spirit()`.
    pub(super) fn can_summon_spirit(&self, p: PlayerId) -> bool {
        !self.spirits_for_grave(p).0.is_empty()
    }

    /// `tribute_summon_spirit()`: the player picks a Spirit monster in their
    /// hand, then the monsters in their GY banished as its Tributes: their
    /// Normal Summon for the turn. Whether it is done.
    pub(super) fn spirit_from_hand(&mut self, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let me = ctx.me;
        let (spirits, grave) = self.spirits_for_grave(me);
        let Some(&spirit) = ctx.picked.first() else {
            if spirits.is_empty() {
                return true;
            }
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, "Choose a Spirit monster to Tribute Summon".into(), spirits, 1, 1) });
            return false;
        };
        let n = self.tributes_for(spirit);
        if ctx.picked.len() < 1 + n {
            let name = self.card_at(spirit).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
            let prompt = format!("Choose {n} to banish as Tributes for \"{name}\"");
            let left: Vec<CardRef> = grave.into_iter().filter(|r| !ctx.picked.contains(r)).collect();
            let more = 1 + n - ctx.picked.len();
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, prompt, left, more, more) });
            return false;
        }
        let tributes = ctx.picked[1..].to_vec();
        ctx.picked.clear();
        ctx.pick_done = false;
        let printed: Vec<i32> = tributes.iter().map(|&r| self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| c.atk.max(0))).collect();
        self.lasting.batch += 1;
        let before = self.spawned.len();
        for (r, moved, _, owner) in self.take_all(&tributes, ev) {
            self.put_in_banished(owner, moved, r, me, ev);
        }
        let waiting: Vec<Todo> = self.spawned.drain(before..).collect();
        self.summon_triggers.extend(waiting);
        let paid = TributesPaid { by_spirit: None, count: n, onto: None, own: Vec::new(), mats: printed.iter().map(|&a| (None, a)).collect(), atks: printed };
        self.normal_summon_paid(me, spirit.idx, paid, false, true, ev);
        true
    }

    // ------------------------------------------------------------- Copies

    /// `treat_as_materials(<Fusion Monster>, <monster>, <monster>)`: this
    /// turn the monsters are also treated as the Fusion Materials it lists,
    /// the first as the first.
    pub(super) fn treat_as_materials(&mut self, fusion: CardRef, monsters: [Option<CardRef>; 2]) {
        let wants = self.card_at(fusion).and_then(|id| self.db.script(id)).map(|s| s.materials.clone()).unwrap_or_default();
        let turn = self.turn;
        for (want, r) in wants.into_iter().zip(monsters) {
            if let Some(m) = r.and_then(|r| self.field_card_mut(r)).filter(|m| m.position.is_face_up()) {
                m.treated_as.retain(|&(_, t)| t == turn);
                m.treated_as.push((want, turn));
            }
        }
    }

    /// `copy_monster_this_turn(<monsters>, <card>)` (name and original
    /// ATK/DEF, this turn) and `copy_monster(...)` (its Level too, while they
    /// stay face-up).
    pub(super) fn copy_monster(&mut self, onto: &[CardRef], of: CardRef, this_turn: bool) {
        let Some(data) = self.card_at(of).and_then(|id| self.card(id)).filter(|c| c.is_monster()) else { return };
        let copied = Copied { name: data.id, level: data.level };
        let (atk, def) = (data.atk.max(0), data.def.max(0));
        let turn = self.turn;
        for &r in onto {
            let Some(t) = self.tracked(r) else { continue };
            let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) else { continue };
            if this_turn {
                m.name_turn = Some((copied.name, turn));
                self.lasting.turn_base_atk.push((t, turn, atk));
                self.lasting.turn_base_def.push((t, turn, def));
            } else {
                m.copied = Some(copied);
                // The Level it copied replaces one it was given.
                m.traits.iter_mut().for_each(|t| t.level = None);
                // What it copied this turn is over.
                m.name_turn = None;
                m.base_stats = Some([atk, def]);
                self.lasting.turn_base_atk.retain(|&(u, _, _)| u != t);
                self.lasting.turn_base_def.retain(|&(u, _, _)| u != t);
            }
        }
    }

    /// `become_monster_this_turn(<monsters>, <face-up monster>)`: this turn
    /// they have its name, Types, Attributes and Level, and its original ATK
    /// and DEF, all as they are now (Scapegoat Pasture).
    pub(super) fn become_monster_this_turn(&mut self, onto: &[CardRef], of: CardRef) {
        if of.loc != Location::Monster || !self.field_card(of).is_some_and(|m| m.position.is_face_up()) {
            return;
        }
        let Some(&name) = self.names_of(of).first() else { return };
        let turn = self.turn;
        self.lasting.declares += 1;
        let traits = crate::state::Traits {
            level: Some(self.level_of(of)).filter(|&n| n > 0),
            races: Some(super::stats::bits_of(&crate::effects::ALL_RACES, &self.races_of(of))),
            attributes: Some(super::stats::bits_of(&crate::effects::ALL_ATTRIBUTES, &self.attributes_of(of)) as u8),
            until: Some(turn),
            at: self.lasting.declares,
        };
        let (atk, def) = (self.original_atk_now(of).max(0), self.original_def_now(of).max(0));
        for &r in onto {
            let Some(t) = self.tracked(r) else { continue };
            let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) else { continue };
            m.name_turn = Some((name, turn));
            m.traits.push(traits);
            self.lasting.turn_base_atk.push((t, turn, atk));
            self.lasting.turn_base_def.push((t, turn, def));
        }
    }

    /// The card at `r` is a Fusion Monster that lists exactly 2 Fusion
    /// Materials by name (Tainted Goddess' Blessing).
    pub(super) fn two_named_materials(&self, r: CardRef) -> bool {
        self.card_at(r).and_then(|id| self.db.script(id)).is_some_and(|s| s.materials.len() == 2)
    }

    /// The Fusion Monster at `fusion` lists the card at `r`, by the
    /// name printed on it, as a Fusion Material.
    pub(super) fn lists_as_material(&self, fusion: CardRef, r: CardRef) -> bool {
        let Some(name) = self.card_seen(r).map(|id| self.db.alt_art(id)) else { return false };
        self.card_at(fusion).and_then(|id| self.db.script(id)).is_some_and(|s| s.materials.iter().any(|&m| self.db.alt_art(m) == name))
    }
}
