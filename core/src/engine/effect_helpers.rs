//! Helpers the operations share: special summons, control, equips, LP costs.

use super::*;

impl Duel {
    /// Put `card` on `p`'s field in zone `zone`, Special Summoned.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_special(
        &mut self,
        p: PlayerId,
        zone: usize,
        card: CardId,
        proper: bool,
        owner: PlayerId,
        pos: Position,
        ev: &mut Vec<Event>,
    ) -> CardRef {
        // Berserker's Pact: never in Defense Position.
        let pos = if !pos.is_attack() && self.holds(p, |s| *s == Static::AttackSummonsOnly) { Position::FaceUpAttack } else { pos };
        let mut fc = FieldCard::new(card, pos, self.turn);
        fc.proper = proper;
        fc.owner = (owner != p).then_some(owner);
        fc.special = true;
        self.players[p].monsters[zone] = Some(fc);
        ev.push(Event::SpecialSummon { player: p, card, zone });
        CardRef::monster(p, zone)
    }

    /// A monster left `p`'s GY for the field: `p`'s face-up cards that
    /// watch for that (Card of Safe Return).
    pub(super) fn spawn_revived(&mut self, p: PlayerId) {
        for z in 0..SPELL_TRAP_ZONES {
            let r = CardRef::spell_trap(p, z);
            if let Some(st) = self.field_card(r).filter(|s| s.position.is_face_up()) {
                let card = st.card;
                self.spawn_trigger(r, card, Trigger::GraveRevived, None);
            }
        }
    }

    /// LP paid as a cost (not damage).
    pub(super) fn pay_lp(&mut self, player: PlayerId, n: i32, ev: &mut Vec<Event>) {
        // Reversed Remedy: the cost gives LP instead.
        if n > 0 && self.remedy() {
            self.change_lp(player, n, ev);
            return;
        }
        if player == self.turn_player && n > 0 {
            self.players[player].lp_paid.push(n);
        }
        self.paying = true;
        self.change_lp(player, -n, ev);
        self.paying = false;
        if n > 0 {
            self.players[player].lp_payments += 1;
            self.happened.push(Happening { kind: EventKind::LpPaid, player, count: n as usize, card: None });
            // Rogue sigil Demonic Pact.
            self.sigb_refund_lp(player, n, ev);
        }
    }

    /// Effect damage `n` to `p` from a card, less what Rogue sigils take
    /// off (Life Shield, then Fire Extinguisher; `from_sigil`: a sigil's
    /// own damage, which Fire Extinguisher leaves alone).
    pub(super) fn shielded_effect_damage(&mut self, p: PlayerId, n: i32, from_sigil: bool) -> i32 {
        if n <= 0 {
            return n;
        }
        let n = self.damage_taken(p, n, false);
        let statics = self.statics();
        let mut n = n;
        for (o, _, s) in &statics {
            if let (true, Static::ReduceEffectDamage { amount, reflect }) = (*o == p, s) {
                let off = (*amount).min(n).max(0);
                n -= off;
                // Retribution Ward: the opponent takes what it took off
                // (not for a sigil's own damage, so two Wards don't loop).
                if *reflect && !from_sigil && off > 0 {
                    self.sigb.reflect.push((opponent(p), off));
                }
            }
        }
        let turn = self.turn;
        if n > 0
            && !from_sigil
            && self.players[p].damage_negated_turn != Some(turn)
            && statics.iter().any(|(o, _, s)| *o == p && *s == Static::NegateFirstEffectDamage)
        {
            self.players[p].damage_negated_turn = Some(turn);
            return 0;
        }
        // Rogue sigil Doomsday Clock.
        self.sigf_absorb_damage(p, n)
    }

    /// Damage `n` to `p` as `p`'s Hollow Chalices make it (each copy
    /// x1.5, rounded down).
    /// Whether nothing may go from `p`'s Deck to their hand but by drawing
    /// (Mulligan's Offer).
    pub(super) fn deck_to_hand_blocked(&self, p: PlayerId) -> bool {
        self.statics().iter().any(|(o, _, s)| *o == p && *s == Static::NoDeckToHand)
    }

    /// Shield Breaker, amplified: whether `p`'s Special Summons in Defense
    /// Position don't happen.
    pub(super) fn defense_summons_barred(&self, p: PlayerId) -> bool {
        self.holds(p, |s| matches!(s, Static::DefenseSummonBan { .. }))
    }

    /// Shield Breaker, amplified: whether `p` can't activate `eff` of `id`,
    /// one of the listed cards' effects that Special Summon (upstream's
    /// `DEFENSE_SUMMON_EFFECTS` with `CATEGORY_SPECIAL_SUMMON`).
    pub(super) fn defense_summon_effect_barred(&self, p: PlayerId, id: CardId, eff: &EffectDecl) -> bool {
        let listed = self.holds(p, |s| matches!(s, Static::DefenseSummonBan { ids } if ids.contains(&id)));
        listed && {
            let ops = serde_json::to_string(&eff.operation).unwrap_or_default();
            ["special_summon", "token", "trap_monster", "summon_equip", "reshuffle_monsters", "magical_hats"]
                .iter()
                .any(|op| ops.contains(&format!("\"op\":\"{op}\"")))
        }
    }

    /// Whether nothing may be added to `p`'s hand by an effect but from
    /// the field (Ashen Droll, amplified).
    pub(super) fn hand_add_blocked(&self, p: PlayerId) -> bool {
        self.statics().iter().any(|(o, _, s)| *o == p && *s == Static::NoAddToHand)
    }

    /// Damage `n` that `p` takes (`battle`: battle damage), as the Rogue
    /// sigils scale it: every percentage multiplied, rounded down once
    /// (upstream's battle_rules).
    pub(super) fn damage_taken(&self, p: PlayerId, n: i32, battle: bool) -> i32 {
        let (mut num, mut den) = (n as i128, 1i128);
        for (o, _, s) in self.statics() {
            let (n, d) = match s {
                Static::DamageTakenPct { pct } if o == p => (pct, 100),
                Static::BattleDamagePct { pct, of } if battle && players_for(of, o).contains(&p) => (pct, 100),
                Static::EffectDamageTakenPct { pct } if !battle && o == p => (pct, 100),
                _ => continue,
            };
            num *= n as i128;
            den *= d as i128;
        }
        (num / den) as i32
    }

    /// Damage `n` that `p` takes as the Shadow Duel curses scale it
    /// (Dulled Edge, Open Wound: `battle`; Fireproof Vest): every copy
    /// multiplied, rounded down once. Upstream applies them after the
    /// sigils' changes, each curse on its own.
    pub(super) fn curse_damage(&self, p: PlayerId, n: i32, battle: bool) -> i32 {
        let (mut num, mut den) = (n as i128, 1i128);
        for (o, _, s) in self.statics() {
            if let Static::DamageScale { num: a, den: b, of, battle: on_battle, effect } = s
                && (if battle { on_battle } else { effect })
                && players_for(of, o).contains(&p)
            {
                num *= a as i128;
                den *= b.max(1) as i128;
            }
        }
        (num / den) as i32
    }

    /// LP `n` that `p` gains by an effect, as Withered Hope scales them
    /// (rounded down once).
    pub(super) fn scaled_recover(&self, p: PlayerId, n: i32) -> i32 {
        let (mut num, mut den) = (n as i128, 1i128);
        for (o, _, s) in self.statics() {
            if let Static::RecoverScale { num: a, den: b } = s
                && o == p
            {
                num *= a as i128;
                den *= b.max(1) as i128;
            }
        }
        (num / den) as i32
    }

    /// `p` gains `n` LP by a rule (a sigil's), turned into damage as an
    /// effect's would be (Reversed Remedy, Bad Reaction to Simochi).
    pub(super) fn recover_lp(&mut self, p: PlayerId, n: i32, ev: &mut Vec<Event>) {
        let reversed = self.recover_reversed(p);
        self.change_lp(p, if reversed { -n } else { self.scaled_recover(p, n) }, ev);
    }

    /// Whether LP `p` would gain by an effect now are taken as damage
    /// instead: Bad Reaction to Simochi, or Reversed Remedy and Effect
    /// Reverser (which cancel each other out).
    pub(super) fn recover_reversed(&self, p: PlayerId) -> bool {
        (self.remedy() ^ self.effects_reversed(p))
            || self.any_static(|owner, _, s| match s {
                Static::ReverseRecover { controller } => players_for(*controller, owner).contains(&p),
                _ => false,
            })
    }

    /// Effect Reverser: whether effect damage to `p` and LP gains of `p`'s
    /// are turned around now, by whose doing it is (the player whose effect
    /// is resolving).
    pub(super) fn effects_reversed(&self, p: PlayerId) -> bool {
        let by = self.acting.or(self.effect_player);
        self.any_static(|owner, _, s| match s {
            Static::ReverseEffects { to, by: who } => {
                players_for(*to, owner).contains(&p) && (*who == Controller::Any || by.is_some_and(|b| players_for(*who, owner).contains(&b)))
            }
            _ => false,
        })
    }

    /// LP `p` pays to activate a Spell Card (Trapbound Idol).
    pub(super) fn spell_lp_cost(&self, p: PlayerId) -> i32 {
        self.statics()
            .iter()
            .map(|(o, _, s)| match s {
                Static::SpellLpCost { lp } if *o == p => *lp,
                _ => 0,
            })
            .sum()
    }

    /// LP `p` pays to activate `id` from `source`: a Spell or Trap Card
    /// being activated (from the hand or Set), or a
    /// monster's effect (Trapbound Idol; Spell, Trap and Monster Jammer).
    /// Spell Economics doesn't waive it (upstream's cost belongs to no
    /// Spell).
    pub(super) fn activation_lp_cost(&self, p: PlayerId, id: CardId, source: CardRef) -> i32 {
        let Some(card) = self.card(id) else { return 0 };
        // The card itself is activated: from the hand, or Set on the field.
        let activated = source.loc == Location::Hand
            || (is_field(source.loc) && self.field_card(source).is_some_and(|f| !f.position.is_face_up()));
        let (spell, trap, monster) = (
            card.kind == CardKind::Spell && activated,
            card.kind == CardKind::Trap && activated,
            card.is_monster() && source.loc != Location::Sigil,
        );
        if !(spell || trap || monster) {
            return 0;
        }
        let mut lp = if spell { self.spell_lp_cost(p) } else { 0 };
        for (o, _, s) in self.statics() {
            if let Static::ActivationLpCost { lp: n, spell: s1, trap: t, monster: m } = s
                && o == p
                && ((spell && s1) || (trap && t) || (monster && m))
            {
                lp += n;
            }
        }
        lp
    }

    /// Whether `p` can pay to activate `id` from `source` (LP costs give
    /// LP under Reversed Remedy).
    pub(super) fn activation_affordable(&self, p: PlayerId, id: CardId, source: CardRef) -> bool {
        self.remedy() || self.players[p].lp >= self.activation_lp_cost(p, id, source)
    }

    /// Whether Reversed Remedy is in force (either player's).
    pub(super) fn remedy(&self) -> bool {
        self.any_static(|_, _, s| *s == Static::ReversedRemedy)
    }

    /// Effect damage `n` to `p`: shields and the sigils' scaling, or LP
    /// instead under Reversed Remedy (`reversible: false`: Scorching
    /// Strikes' damage, which it leaves alone).
    pub(super) fn effect_damage(&mut self, p: PlayerId, n: i32, from_sigil: bool, reversible: bool, ev: &mut Vec<Event>) {
        // Below 0 it heals (Ominous Clock run down).
        if n <= 0 {
            self.change_lp(p, -n, ev);
            return;
        }
        // Reversed Remedy, Effect Reverser: LP instead (both: neither).
        if reversible && (self.remedy() ^ self.effects_reversed(p)) {
            self.change_lp(p, n, ev);
            return;
        }
        let n = self.shielded_effect_damage(p, n, from_sigil);
        self.change_lp(p, -n, ev);
        self.sigb_reflect(ev);
    }

    /// LP lost, not damage or a cost (Poison of the Old Man's tails,
    /// Vampiric Contact): nothing answers it as damage.
    pub(super) fn lose_lp(&mut self, p: PlayerId, n: i32, ev: &mut Vec<Event>) {
        let before = std::mem::replace(&mut self.losing, true);
        self.change_lp(p, -n, ev);
        self.losing = before;
    }

    /// Heartstrings: `p`'s LP changed by `delta` (a gain, or a loss by
    /// damage or a cost): their face-up monsters gain or lose half.
    pub(super) fn heartstrings(&mut self, p: PlayerId, delta: i32) {
        let half = delta / 2;
        if half == 0 || self.losing || !self.statics().iter().any(|(o, _, s)| *o == p && *s == Static::Heartstrings) {
            return;
        }
        for z in 0..MONSTER_ZONES {
            if let Some(m) = self.field_card_mut(CardRef::monster(p, z)).filter(|m| m.position.is_face_up()) {
                m.boosts.push(crate::state::TempBoost { atk: half, def: half, until: None, battle: false, battle_phase: false, face_up: false });
            }
        }
    }

    /// The card at `eq` was just equipped to the monster at `to`.
    pub(super) fn equipped(&mut self, eq: CardRef, to: CardRef, ev: &mut Vec<Event>) {
        self.happen(EventKind::Equipped, to.player, Some(to));
        // Gearfried the Iron Knight destroys Equip Cards equipped to it.
        let is_equip_card =
            self.card_at(eq).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() || c.subtypes.contains(&Subtype::Equip));
        if is_equip_card && self.own_statics(to).contains(&Static::DestroyEquips) {
            self.destroy(eq, ev);
        }
    }

    /// Morphing Jar #2 (see `Operation::ReshuffleMonsters`).
    pub(super) fn reshuffle_monsters(&mut self, ev: &mut Vec<Event>) {
        let refs: Vec<CardRef> =
            (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).filter(|&r| self.card_at(r).is_some()).collect();
        let mut counts = [0usize; 2];
        for (_, card, _, owner) in self.take_all(&refs, ev) {
            if self.card(card).is_some_and(|c| c.is_extra_deck()) {
                self.players[owner].extra.push(card);
                ev.push(Event::ReturnedToExtra { player: owner, card });
            } else {
                self.players[owner].deck.push(card);
                ev.push(Event::ReturnedToDeck { player: owner, card, bottom: false });
            }
            counts[owner] += 1;
        }
        for p in 0..2 {
            self.shuffle_deck(p);
            ev.push(Event::DeckShuffled { player: p });
        }
        let pos = if self.no_set() { Position::FaceUpDefense } else { Position::FaceDownDefense };
        for p in 0..2 {
            let mut found = 0;
            let mut dug = Vec::new();
            while found < counts[p] {
                let Some(card) = self.players[p].deck.pop() else { break };
                if self.card(card).is_some_and(|c| c.is_monster()) {
                    found += 1;
                }
                dug.push(card);
            }
            for card in dug {
                let small = self.card(card).is_some_and(|c| c.is_monster() && c.level <= 4);
                match self.players[p].free_monster_zone().filter(|_| small) {
                    Some(zone) => {
                        self.players[p].monsters[zone] = Some(FieldCard::new(card, pos, self.turn));
                        ev.push(Event::SpecialSummon { player: p, card, zone });
                    }
                    None => {
                        self.put_in_grave(p, card, false, CardRef::new(p, Location::Deck, 0), ev);
                        ev.push(Event::SentToGrave { player: p, card });
                    }
                }
            }
        }
    }

    /// The current attack is now `attacker`'s, against `target`.
    pub(super) fn change_attack(&mut self, attacker: CardRef, target: AttackTarget, ev: &mut Vec<Event>) {
        let card = self.card_at(attacker).unwrap_or_default();
        let defender = match target {
            AttackTarget::Monster(z) => self.card_at(CardRef::monster(opponent(attacker.player), z)),
            AttackTarget::Direct => None,
        };
        self.attack = Some((attacker, target));
        for t in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
            if let Todo::DamageStart { attacker: a, card: c, target: tg, defender: d } = t {
                (*a, *c, *tg, *d) = (attacker.idx, card, target, defender);
            }
        }
        ev.push(Event::AttackChanged { player: attacker.player, attacker: attacker.idx, target });
    }

    /// Whether `card` (an equip card controlled by `p`) could be equipped
    /// to the monster at `t`.
    pub(super) fn can_equip(&self, card: CardId, p: PlayerId, t: CardRef) -> bool {
        let Some(c) = self.card(card) else { return false };
        let Some(eff) = c.effects.iter().find(|e| e.is_equip()) else { return true };
        eff.choose.first().is_none_or(|ch| {
            let f = CardFilter { zone: Vec::new(), ..ch.filter.clone() };
            self.matches(&f, p, t, None)
        })
    }

    /// Magical Hats (see `Operation::MagicalHats`): `chosen` holds the two
    /// Deck cards ("deck") and the monster ("monster").
    pub(super) fn magical_hats(&mut self, me: PlayerId, chosen: &[(String, Vec<CardRef>)], ev: &mut Vec<Event>) {
        let pick = |name: &str| chosen.iter().filter(|(n, _)| n == name).flat_map(|(_, v)| v.iter().copied()).collect::<Vec<_>>();
        let Some(mon) = pick("monster").into_iter().find(|&r| r.loc == Location::Monster && self.card_at(r).is_some()) else {
            return;
        };
        let mut zones = vec![mon.idx];
        if let Some(m) = self.players[me].monsters[mon.idx].as_mut()
            && m.position != Position::FaceDownDefense
        {
            m.position = Position::FaceDownDefense;
            m.boosts.retain(|b| !b.face_up);
            ev.push(Event::PositionChanged { player: me, zone: mon.idx, position: Position::FaceDownDefense });
        }
        let deck: Vec<CardRef> = pick("deck").into_iter().filter(|r| r.loc == Location::Deck).collect();
        for (_, card, _, _) in self.take_all(&deck, ev) {
            let Some(zone) = self.players[me].free_monster_zone() else {
                self.put_in_grave(me, card, false, CardRef::new(me, Location::Deck, 0), ev);
                continue;
            };
            let mut fc = FieldCard::new(card, Position::FaceDownDefense, self.turn);
            fc.doom_battle = true;
            self.players[me].monsters[zone] = Some(fc);
            ev.push(Event::Summon { player: me, card, zone, set: true });
            zones.push(zone);
        }
        self.shuffle_deck(me);
        ev.push(Event::DeckShuffled { player: me });
        // Shuffle the hats among their zones.
        let mut cards: Vec<Option<FieldCard>> = zones.iter().map(|&z| self.players[me].monsters[z].take()).collect();
        cards.shuffle(&mut self.rng);
        for (&z, fc) in zones.iter().zip(cards) {
            self.players[me].monsters[z] = fc;
        }
    }

    /// Move the monster at `r` to `to`'s side of the field (its equips stay
    /// with it). `borrowed`: it goes back to its owner in the End Phase.
    pub(super) fn move_control(&mut self, r: CardRef, to: PlayerId, borrowed: bool, ev: &mut Vec<Event>) -> Option<CardRef> {
        if r.player != to && self.control_fixed(r) {
            return None;
        }
        let zone = self.players[to].free_monster_zone()?;
        let equips = self.equips_of(r);
        let mut m = self.players[r.player].monsters[r.idx].take()?;
        let owner = m.owner.unwrap_or(r.player);
        m.owner = (owner != to).then_some(owner);
        m.borrowed = borrowed && owner != to;
        let card = m.card;
        self.players[to].monsters[zone] = Some(m);
        let new_ref = CardRef::monster(to, zone);
        for (_, eq) in equips {
            if let Some(st) = self.field_card_mut(eq) {
                st.equipped_to = Some(new_ref);
            }
        }
        ev.push(Event::ControlChanged { player: to, card, zone });
        // Cards bound to it follow it.
        for p in 0..2 {
            for st in self.players[p].spell_traps.iter_mut().flatten() {
                if st.target == Some((r, card)) {
                    st.target = Some((new_ref, card));
                }
            }
        }
        self.spawn_control_changed(new_ref, card);
        Some(new_ref)
    }

    /// Switch control of the monsters at `a` and `b` (Invader of the
    /// Throne): each takes the other's zone, with its equips and the cards
    /// bound to it.
    pub(super) fn swap_control(&mut self, a: CardRef, b: CardRef, ev: &mut Vec<Event>) {
        if self.control_fixed(a) || self.control_fixed(b) {
            return;
        }
        let (Some(mut ma), Some(mut mb)) =
            (self.players[a.player].monsters[a.idx].take(), self.players[b.player].monsters[b.idx].take())
        else {
            return;
        };
        let (oa, ob) = (ma.owner.unwrap_or(a.player), mb.owner.unwrap_or(b.player));
        ma.owner = (oa != b.player).then_some(oa);
        ma.borrowed = false;
        mb.owner = (ob != a.player).then_some(ob);
        mb.borrowed = false;
        let (ca, cb) = (ma.card, mb.card);
        self.players[b.player].monsters[b.idx] = Some(ma);
        self.players[a.player].monsters[a.idx] = Some(mb);
        // Equips and bound cards follow the monsters.
        for p in 0..2 {
            for st in self.players[p].spell_traps.iter_mut().flatten() {
                if st.equipped_to == Some(a) {
                    st.equipped_to = Some(b);
                } else if st.equipped_to == Some(b) {
                    st.equipped_to = Some(a);
                }
                match st.target {
                    Some((t, c)) if t == a && c == ca => st.target = Some((b, ca)),
                    Some((t, c)) if t == b && c == cb => st.target = Some((a, cb)),
                    _ => {}
                }
            }
        }
        ev.push(Event::ControlChanged { player: b.player, card: ca, zone: b.idx });
        ev.push(Event::ControlChanged { player: a.player, card: cb, zone: a.idx });
        self.spawn_control_changed(b, ca);
        self.spawn_control_changed(a, cb);
    }

    /// Send the materials to the GY and summon the Fusion Monster.
    pub(super) fn fusion_summon(
        &mut self,
        me: PlayerId,
        chosen: &[(String, Vec<CardRef>)],
        banish: bool,
        ev: &mut Vec<Event>,
    ) -> Option<CardRef> {
        let refs: Vec<CardRef> = chosen.iter().flat_map(|(_, v)| v.iter().copied()).collect();
        let (&fusion, mats) = refs.split_first()?;
        if fusion.loc != Location::Extra {
            return None;
        }
        // Cybernetic Fusion Support: used once, when a material is in the
        // GY; then they are all banished.
        let banish = banish
            || (mats.iter().any(|r| r.loc == Location::Grave)
                && self.fusion_banishes(me, fusion)
                && self.players[me].fusion_banish.take().is_some());
        let mut materials = Vec::new();
        self.fusion_mats = true;
        for (r, card, proper, owner) in self.take_all(mats, ev) {
            materials.push(card);
            if banish {
                self.players[owner].banished.push(card);
                ev.push(Event::Banished { player: r.player, card, by: me });
                self.ioc_banished(owner, card);
            } else {
                self.put_in_grave(owner, card, proper, r, ev);
                ev.push(Event::SentToGrave { player: r.player, card });
            }
        }
        self.fusion_mats = false;
        let zone = self.players[me].free_monster_zone()?;
        let card = self.players[me].extra.remove(fusion.idx);
        let mut fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
        fc.proper = true;
        fc.special = true;
        fc.fusion_summoned = true;
        fc.materials = materials;
        self.players[me].monsters[zone] = Some(fc);
        ev.push(Event::FusionSummon { player: me, card, zone });
        let r = CardRef::monster(me, zone);
        self.spawn_summon_window(r);
        self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
        Some(r)
    }

    /// Win conditions held in hand (Exodia): checked when the hand grows.
    pub(super) fn check_hand_wins(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        if self.is_over() {
            return;
        }
        let hand = self.players[player].hand.clone();
        for (i, id) in hand.into_iter().enumerate() {
            let Some(eff) = self.effect(id, Trigger::InHand).cloned() else { continue };
            let this = CardRef::hand(player, i);
            if self.conditions_hold(&eff, player, Some(this), None) {
                let mut ctx = Ctx::new(player, id, Some(this));
                self.run_ops(&eff.operation, &mut ctx, ev);
                return;
            }
        }
    }
}
