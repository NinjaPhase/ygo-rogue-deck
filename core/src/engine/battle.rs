//! Battles: declaring an attack, the damage step, and what damage
//! calculation does.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// Whether the turn player has a monster that could attack now.
    pub fn could_attack(&self) -> bool {
        let tp = self.turn_player;
        (0..MONSTER_ZONES).any(|z| self.may_attack(CardRef::monster(tp, z)) && !self.attack_targets(z).is_empty())
    }

    /// Whether `p`'s monsters may attack at all.
    /// Union Attack: at the start of the Battle Phase each monster picked
    /// adds up the ATK of the other face-up Attack Position monsters.
    pub(super) fn union_attack_totals(&mut self) {
        for k in 0..self.union_attacks.len() {
            let (uid, p, turn, _) = self.union_attacks[k];
            if turn != self.turn {
                continue;
            }
            let total: i32 = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .filter(|&r| self.field_card(r).is_some_and(|f| f.uid != uid && f.position == Position::FaceUpAttack))
                .map(|r| self.atk(r))
                .sum();
            self.union_attacks[k].3 = Some(total);
        }
    }

    /// Union Attack: the ATK its monster has gained this Battle Phase.
    pub(super) fn union_attack_bonus(&self, r: CardRef) -> i32 {
        if self.phase != Phase::Battle {
            return 0;
        }
        let Some(uid) = self.field_card(r).map(|f| f.uid) else { return 0 };
        self.union_attacks.iter().filter(|u| u.0 == uid && u.1 == r.player && u.2 == self.turn).filter_map(|u| u.3).sum()
    }

    /// Union Attack: the monster at `r` can't attack (another face-up
    /// Attack Position monster of the one it was used on).
    fn union_attack_bars(&self, r: CardRef) -> bool {
        let Some(f) = self.field_card(r).filter(|f| f.position == Position::FaceUpAttack) else { return false };
        self.union_attacks.iter().any(|u| u.1 == r.player && u.2 == self.turn && u.0 != f.uid)
    }

    pub fn can_attack(&self, p: PlayerId) -> bool {
        !self.attacks_barred(p)
    }

    /// The monster at `r` has an attack of its own left (`attacks_again`: a
    /// sigil's come after them).
    pub(super) fn has_attacks_left(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| {
            if self.attacks_all(r) {
                // Asura Priest: once at each monster, not after a direct
                // attack (attack_targets leaves out the rest).
                !m.attacked_targets.contains(&None)
            } else {
                i32::from(m.attacks_this_turn) < self.attacks_allowed(r) || self.chain_attack_ready(r)
            }
        })
    }

    /// Whether the monster at `r` may declare an attack now (not counting
    /// whether it has a target).
    pub fn may_attack(&self, r: CardRef) -> bool {
        self.turn > 1
            && self.phase == Phase::Battle
            && r.player == self.turn_player
            && self.in_attacking_position(r)
            && self.field_card(r).is_some_and(|m| m.no_attack_turn != Some(self.turn)
                && !m.no_attack_turns.contains(&self.turn))
            // Breath.
            && !self.out_of_breath(r)
            && (self.has_attacks_left(r) || self.attacks_again(r))
            && self.can_attack(r.player)
            && !self.barred_with_others(r)
            && !self.not_the_only_attacker(r)
            && self.battle_ended != Some(self.turn)
            && !self.attack_barred_by_equip(r)
            && !self.attack_banned(r)
            && !self.union_attack_bars(r)
            // Silent Doom's monster.
            && !self.tracked(r).is_some_and(|t| self.lasting.no_attack.contains(&t))
            // The LP its attack costs (Dark Elf).
            && self.can_pay_lp(r.player, self.attack_cost(r))
            // The cards it sends from the Deck (Gravekeeper's Servant).
            && self.players[r.player].deck.len() as i32 >= self.attack_mill(r)
            // A monster to Tribute (Panther Warrior).
            && self.attack_tributes(r).is_none_or(|t| !t.is_empty())
            // The Dark Door: the one monster that attacked this Battle
            // Phase, if any did.
            && !(self.bp_attacker.is_some_and(|u| self.field_card(r).is_some_and(|m| m.uid != u))
                && self.continuous().iter().any(|(_, _, c)| *c == Continuous::OneAttacker))
    }

    /// The turn player declares an attack with the monster in `attacker`:
    /// one that must Tribute a monster first (Panther Warrior) asks which.
    pub(super) fn declare_attack(&mut self, attacker: usize, target: AttackTarget, ev: &mut Vec<Event>) {
        // Patrician of Darkness: its controller picks the target, among
        // the legal ones (passing is a direct attack, if that is one).
        let r = CardRef::monster(self.turn_player, attacker);
        if let Some(chooser) = self.attack_target_chooser(r) {
            let targets = self.attack_targets(attacker);
            if targets.len() > 1 {
                let op = opponent(self.turn_player);
                let options: Vec<CardRef> = targets.iter().filter_map(|t| match t {
                    AttackTarget::Monster(z) => Some(CardRef::monster(op, *z)),
                    AttackTarget::Direct => None,
                }).collect();
                let direct = targets.contains(&AttackTarget::Direct);
                let card = self.card_at(r).unwrap_or(0);
                let name = self.card(card).map(|c| c.name.clone()).unwrap_or_default();
                self.choosing_attack_target = Some(attacker);
                let pass = if direct { " (Pass: a direct attack)" } else { "" };
                let prompt = format!("Choose the attack target of \"{name}\"{pass}");
                self.picking = Some(Picking::new(chooser, card, prompt, options, usize::from(!direct), 1));
                return;
            }
        }
        self.declare_attack_on(attacker, target, ev);
    }

    /// The attack's target was picked for the player (Patrician of
    /// Darkness): `None`, a direct attack.
    pub(super) fn attack_target_picked(&mut self, attacker: usize, card: Option<CardRef>, ev: &mut Vec<Event>) {
        let target = card.map_or(AttackTarget::Direct, |r| AttackTarget::Monster(r.idx));
        self.declare_attack_on(attacker, target, ev);
    }

    pub(super) fn declare_attack_on(&mut self, attacker: usize, target: AttackTarget, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let r = CardRef::monster(tp, attacker);
        let Some(options) = self.attack_tributes(r) else {
            self.attack_on(attacker, target, ev);
            return;
        };
        let card = self.card_at(r).unwrap_or(0);
        let name = self.card(card).map(|c| c.name.clone()).unwrap_or_default();
        self.picking = Some(Picking { good: true, attack: Some((attacker, target)), ..Picking::new(tp, card, format!("Tribute 1 monster for \"{name}\" to attack"), options, 1, 1) });
    }

    /// The monster to Tribute for the attack was picked: it goes, then the
    /// attack is declared.
    pub(super) fn attack_tribute_pick(&mut self, attacker: usize, target: AttackTarget, card: CardRef, ev: &mut Vec<Event>) {
        self.tribute_cards(&[card], ev);
        self.attack_on(attacker, target, ev);
    }

    /// What the turn player's monster in zone `z` can attack: under
    /// Staunch Defender, its monster only.
    pub(super) fn attack_targets(&self, attacker: usize) -> Vec<AttackTarget> {
        let all = self.attack_targets_any(attacker);
        let all = match self.attack_only_target() {
            Some(z) => all.into_iter().filter(|t| *t == AttackTarget::Monster(z)).collect(),
            None => all,
        };
        // Taunt: one of its monsters, if it can be attacked (a monster
        // with Ring of Magnetism's equip comes first).
        let taunted = self.taunted_targets();
        let kept: Vec<AttackTarget> = all.iter().copied().filter(|t| matches!(t, AttackTarget::Monster(z) if taunted.contains(z))).collect();
        let all = if kept.is_empty() { all } else { kept };
        // Absolute End: whatever it would attack, the attack is direct.
        if self.attacks_direct_now() && !all.is_empty() {
            return vec![AttackTarget::Direct];
        }
        all
    }

    fn attack_targets_any(&self, attacker: usize) -> Vec<AttackTarget> {
        let op = opponent(self.turn_player);
        // The Legendary Fisherman can't be attacked; alone, it lets them
        // attack directly.
        let targets: Vec<usize> =
            (0..MONSTER_ZONES).filter(|&oz| self.players[op].monsters[oz].is_some() && !self.not_attackable(CardRef::monster(op, oz))).collect();
        // Ring of Magnetism: only the monsters their equips are on.
        let magnets: Vec<usize> = self
            .continuous()
            .into_iter()
            .filter(|&(_, at, ref c)| *c == Continuous::OnlyAttackedEquipped && at.player == op)
            .filter_map(|(_, at, _)| self.equipped_monster(at))
            .filter(|m| m.player == op && targets.contains(&m.idx))
            .map(|m| m.idx)
            .collect();
        if !magnets.is_empty() {
            return magnets.into_iter().map(AttackTarget::Monster).collect();
        }
        let mut out = Vec::new();
        let a = CardRef::monster(self.turn_player, attacker);
        // Marshmallon Glasses: no direct attack at all.
        let barred = self.rule_on(rule::NO_DIRECT_ATTACKS, a);
        // Inaba White Rabbit: only directly (unless that is barred: then as
        // any monster).
        if self.rule_on(rule::DIRECT_ATTACK_ONLY, a) && !barred {
            return vec![AttackTarget::Direct];
        }
        // Asura Priest: each monster once; directly only before it attacked
        // a monster (or in the replay of an attack whose target left).
        let asura = self.attacks_all(a) && (self.replaying == Some(attacker) || !self.attacks_again(a));
        let attacked: Vec<u32> = if asura { self.field_card(a).map(|m| m.attacked_targets.iter().flatten().copied().collect()).unwrap_or_default() } else { Vec::new() };
        let open_asura = |z: &usize| !asura || self.players[op].monsters[*z].as_ref().is_none_or(|m| !attacked.contains(&m.uid));
        let direct_ok = !asura || attacked.is_empty() || self.replaying == Some(attacker);
        // Monsters that can't be chosen, though they are there (no direct
        // attack for them): Marauding Captain's Warriors, face-down ones
        // after A Feint Plan.
        let guards = self.live_rules(rule::NO_ATTACK_TARGET);
        let feint = self.face_down_safe.contains(&self.turn);
        let open: Vec<usize> = targets
            .iter()
            .copied()
            .filter(|&z| {
                let r = CardRef::monster(op, z);
                !(feint && self.field_card(r).is_some_and(|f| !f.position.is_face_up()))
                    && !guards.iter().any(|&(at, pred)| at.player == op && self.script_pred_on(at, pred, r))
            })
            .collect();
        // A Toon: only the opponent's Toons if they have any, else it
        // can attack directly too.
        if self.toon_world_of(a).is_some() {
            let toons: Vec<usize> = open.iter().copied().filter(|&z| self.is_toon(CardRef::monster(op, z))).collect();
            if !toons.is_empty() {
                return toons.into_iter().map(AttackTarget::Monster).collect();
            }
            out.push(AttackTarget::Direct);
            out.extend(open.into_iter().map(AttackTarget::Monster));
            return out;
        }
        // Zombyra the Dark can't attack directly.
        let no_direct = barred
            || self.continuous().into_iter().any(|(_, at, c)| at == a && c == Continuous::NoDirectAttack)
            || self.tracked(a).is_some_and(|t| self.lasting.no_direct.contains(&t));
        if (targets.is_empty() || self.attacks_directly(a)) && !no_direct && direct_ok {
            out.push(AttackTarget::Direct);
        }
        out.extend(open.into_iter().filter(open_asura).map(AttackTarget::Monster));
        out
    }

    /// The opponent's monsters, in zone order (to see whether they changed
    /// after an attack was declared: a replay).
    pub(super) fn opponent_monsters(&self) -> Vec<Tracked> {
        self.players[opponent(self.turn_player)].monsters.iter().flatten().map(FieldCard::tracked).collect()
    }

    /// The attack, while its attacker is still the card that declared it
    /// (rule `targets-are-cards`): where it is, and its target.
    /// Whose monster the attack's target is: the opponent's, or the
    /// attacker's controller's own after Ancient Lamp.
    pub(super) fn defender_side(&self, attacker_player: PlayerId) -> PlayerId {
        if self.attack_on_own { attacker_player } else { opponent(attacker_player) }
    }

    /// The monster the current attack targets, if it is a monster.
    pub(super) fn attack_target_ref(&self) -> Option<CardRef> {
        match self.attacking()? {
            (a, AttackTarget::Monster(z)) => Some(CardRef::monster(self.defender_side(a.player), z)),
            _ => None,
        }
    }

    pub(super) fn attacking(&self) -> Option<(CardRef, AttackTarget)> {
        let (r, target, t) = self.attack?;
        self.is(r, t).then_some((r, target))
    }

    /// The turn player's monster in `attacker` declares an attack.
    pub(super) fn attack_on(&mut self, attacker: usize, target: AttackTarget, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let r = CardRef::monster(tp, attacker);
        let cost = self.attack_cost(r);
        let mill = self.attack_mill(r);
        let target_uid = match target {
            AttackTarget::Monster(z) => self.players[opponent(tp)].monsters[z].as_ref().map(|d| d.uid),
            AttackTarget::Direct => None,
        };
        // A replay's new target is still the same attack.
        let replay = self.attack.is_some_and(|(at, _, card)| at == r && self.is(r, card));
        // One more than its own attacks is a sigil's (Baby Dragon).
        let all = self.attacks_all(r);
        let its_own = self.has_attacks_left(r) && !(all && self.field_card(r).is_some_and(|m| m.attacked_targets.contains(&target_uid) || target_uid.is_none() && !m.attacked_targets.is_empty()));
        if !replay && !its_own && !self.attacks_twice(r) && self.attacks_again(r) {
            self.use_sigil_rule(rule::ATTACKS_AGAIN, r);
        }
        // A direct attack past their monsters that only a sigil's counted rule
        // allows (Dojo).
        if !replay {
            self.lasting.direct_by_limit = None;
        }
        let past = target == AttackTarget::Direct && self.players[opponent(tp)].monsters.iter().any(Option::is_some);
        if past && self.lasting.direct_by_limit.is_none() && !self.attacks_directly_unlimited(r) && self.use_sigil_rule(rule::CAN_ATTACK_DIRECTLY, r) {
            self.lasting.direct_by_limit = self.tracked(r);
        }
        if self.breathed(r) {
            self.use_second_wind(r);
        }
        let Some(m) = self.players[tp].monsters[attacker].as_mut() else { return };
        m.attacked_this_turn = true;
        if !replay {
            m.attacks_this_turn = m.attacks_this_turn.saturating_add(1);
        }
        let Some(m) = self.players[tp].monsters[attacker].as_mut() else { return };
        m.attacked_targets.push(target_uid);
        let (card, id) = (m.tracked(), m.card);
        let name = self.name_key(id);
        self.lasting.attacked.push((tp, name));
        self.bp_attacker = Some(card.uid);
        // A new battle (`limit: once_per_battle`).
        self.battles += 1;
        self.used_this_battle.clear();
        // Its cost, paid as it declares the attack (Dark Elf).
        if cost > 0 {
            self.pay_lp_cost(tp, cost, Some(CardRef::monster(tp, attacker)), ev);
        }
        for _ in 0..mill {
            let Some(top) = self.players[tp].deck.len().checked_sub(1) else { break };
            self.send_to_grave(CardRef::new(tp, Location::Deck, top), ev);
        }
        ev.push(Event::Attack { player: tp, attacker, target });
        let defender = match target {
            AttackTarget::Monster(z) => self.players[opponent(tp)].monsters[z].as_ref().map(FieldCard::tracked),
            AttackTarget::Direct => None,
        };
        self.attack = Some((r, target, card));
        // Opti-Camouflage Armor: without it, there would be a replay.
        self.lasting.direct_by_rule = target == AttackTarget::Direct && self.rule_on(rule::CAN_ATTACK_DIRECTLY, r);
        self.mirror_wall_marks();
        self.attack_field = self.opponent_monsters();
        if let Some(id) = self.card_at(r) {
            self.spawn_trigger(r, id, Trigger::Declares, None);
        }
        self.sigils_hear(crate::script::op::event::ATTACK_DECLARED, tp, 0, Some(r), News::by(defender));
        // The defender's face-up Spells and Traps that answer it (Fairy
        // Box, Jam Defender).
        let them = opponent(tp);
        let ups: Vec<CardRef> = (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(them, z)).chain(self.players[them].field_zone.iter().map(|_| CardRef::field_zone(them))).collect();
        for at in ups {
            if let Some(f) = self.field_card(at).filter(|f| f.position.is_face_up()) {
                let card = f.card;
                self.spawn_trigger(at, card, Trigger::OpponentAttackFaceUp, Some(r));
            }
        }
        self.spawned.push(Todo::Window { responder: opponent(tp), cause: WindowCause::Attack { attacker: r, target } });
        // The Battle Step is the turn player's too (Spirit Ryu), if they
        // have something to use in it.
        self.spawned.push(Todo::Window { responder: tp, cause: WindowCause::Attack { attacker: r, target } });
        self.spawned.push(Todo::DamageStart { attacker, card, target, defender });
    }

    /// A face-down `parasite()` monster at `at` attacked by `attacker`: it
    /// goes to its controller's Spell & Trap Zone, equipped to the
    /// attacker. Whether it did.
    fn kiseitai_takes(&mut self, attacker: CardRef, at: CardRef, ev: &mut Vec<Event>) -> bool {
        let Some(m) = self.field_card(at).filter(|m| m.position == Position::FaceDownDefense) else { return false };
        if !self.card(m.card).is_some_and(|c| c.continuous().any(|c| *c == Continuous::Parasite)) {
            return false;
        }
        let Some(zone) = self.players[at.player].free_spell_trap_zone() else { return false };
        let owner = self.owner_of(at);
        let Some((moved, _)) = self.take(at, ev) else { return false };
        let card = moved.id;
        self.leaving_field.retain(|&c| c != card);
        let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
        f.owner = (owner != at.player).then_some(owner);
        f.equipped_to = self.tracked(attacker);
        self.players[at.player].spell_traps[zone] = Some(f);
        ev.push(Event::Equip { player: at.player, card, to: attacker });
        if let Some(a) = self.card_at(attacker) {
            self.happenings.push(Happening::Equipped { at: attacker, card: a });
        }
        self.equip_news(at.player, card, false);
        true
    }

    /// The attacking monster has attacked while the defender's face-up
    /// Mirror Walls were: its ATK is halved while each stays.
    fn mirror_wall_marks(&mut self) {
        let Some((r, _)) = self.attacking() else { return };
        let walls: Vec<Tracked> = self.mirror_walls(opponent(r.player)).into_iter().filter(|&w| !self.unaffected_by(r, w)).filter_map(|w| self.tracked(w)).collect();
        if let Some(m) = self.field_card_mut(r) {
            for w in walls {
                if !m.halved_by.contains(&w) {
                    m.halved_by.push(w);
                }
            }
        }
    }

    /// Whether the attack is still on: its attacker and target where they
    /// were.
    pub(super) fn attack_stands(&self, attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>) -> bool {
        let tp = self.turn_player;
        let a = CardRef::monster(tp, attacker);
        self.field_card(a).is_some_and(|m| m.tracked() == card) && self.in_attacking_position(a)
            && match target {
                AttackTarget::Direct => true,
                AttackTarget::Monster(z) => self.players[self.defender_side(tp)].monsters[z].as_ref().map(FieldCard::tracked) == defender,
            }
    }

    /// The start of the damage step: a replay if the opponent's monsters
    /// changed, else the face-down target is flipped and damage
    /// calculation's window opens.
    pub(super) fn start_damage_step(&mut self, attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>, ev: &mut Vec<Event>) {
        self.lasting.in_damage_step = true;
        let tp = self.turn_player;
        let still = self.field_card(CardRef::monster(tp, attacker)).is_some_and(|m| m.tracked() == card) && self.in_attacking_position(CardRef::monster(tp, attacker));
        let barred = std::mem::take(&mut self.lasting.direct_by_rule) && target == AttackTarget::Direct && !self.attack_targets(attacker).contains(&AttackTarget::Direct);
        if still && (self.opponent_monsters() != self.attack_field || barred || !self.attack_stands(attacker, card, target, defender)) {
            if self.attack_targets(attacker).is_empty() {
                self.end_battle_step();
            } else {
                self.replaying = Some(attacker);
            }
            return;
        }
        if !self.attack_stands(attacker, card, target, defender) {
            self.end_battle_step();
            return;
        }
        // Sasuke Samurai: as the Damage Step starts, before the monster it
        // attacks is flipped.
        let a = CardRef::monster(tp, attacker);
        if let AttackTarget::Monster(zone) = target
            && let d = CardRef::monster(self.defender_side(tp), zone)
            && self.field_card(d).is_some_and(|m| !m.position.is_face_up())
            && let Some(id) = self.card_at(a)
            && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AttacksFaceDown))
        {
            self.spawn_trigger(a, id, Trigger::AttacksFaceDown, Some(d));
            self.spawned.push(Todo::DamageFaceDown { attacker, card, target, defender });
            return;
        }
        // Ninja Grandmaster Sasuke: a face-up Defense Position monster.
        if let AttackTarget::Monster(zone) = target
            && let d = CardRef::monster(self.defender_side(tp), zone)
            && self.field_card(d).is_some_and(|m| m.position == Position::FaceUpDefense)
            && let Some(id) = self.card_at(a)
            && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AttacksFaceUpDefense))
        {
            self.spawn_trigger(a, id, Trigger::AttacksFaceUpDefense, Some(d));
            self.spawned.push(Todo::DamageFaceDown { attacker, card, target, defender });
            return;
        }
        self.flip_attacked(attacker, card, target, defender, ev);
    }

    /// The Damage Step goes on: a face-down target is flipped, and damage
    /// calculation's window opens.
    pub(super) fn flip_attacked(&mut self, attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let op = opponent(tp);
        self.attack_flipped = None;
        // Kiseitai: attacked face-down, it becomes an Equip Card on the
        // attacker; no damage calculation.
        if let AttackTarget::Monster(zone) = target
            && self.kiseitai_takes(CardRef::monster(tp, attacker), CardRef::monster(op, zone), ev)
        {
            self.end_battle_step();
            return;
        }
        let mut flipped = None;
        if let AttackTarget::Monster(zone) = target {
            let def = self.players[op].monsters[zone].as_mut().expect("the attack stands");
            if def.position == Position::FaceDownDefense {
                def.position = Position::FaceUpDefense;
                def.flipped_turn = Some(self.turn);
                flipped = Some(def.tracked());
                self.attack_flipped = flipped;
                ev.push(Event::Flip { player: op, zone, card: def.card });
            }
        }
        // Jin Trio.
        if let AttackTarget::Monster(zone) = target {
            self.attacked_loses_atk(CardRef::monster(tp, attacker), CardRef::monster(op, zone));
        }
        // Disc Fighter attacks a monster in Defense Position: its effect,
        // before damage calculation.
        let a = CardRef::monster(tp, attacker);
        let mut waits = false;
        if let AttackTarget::Monster(zone) = target
            && let d = CardRef::monster(op, zone)
            && self.field_card(d).is_some_and(|m| !m.position.is_attack())
            && let Some(id) = self.card_at(a)
            && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AttacksDefense))
        {
            self.spawn_trigger(a, id, Trigger::AttacksDefense, Some(d));
            waits = true;
        }
        // Flipped by the attack: its `attacked_face_down` effect first
        // (Blast Sphere, Ancient Lamp), before damage calculation; the
        // Damage Step goes on after its chain.
        if let (Some(_), AttackTarget::Monster(zone)) = (flipped, target)
            && let d = CardRef::monster(op, zone)
            && let Some(id) = self.card_at(d)
            && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AttackedFaceDown))
        {
            self.spawn_trigger(d, id, Trigger::AttackedFaceDown, Some(a));
            waits = true;
        }
        if waits {
            self.spawned.push(Todo::DamageFlip { attacker, card, target, defender, flipped });
            return;
        }
        self.open_damage_calc(attacker, card, target, defender, flipped);
    }

    /// Damage calculation's windows open, then it is done.
    pub(super) fn open_damage_calc(&mut self, attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>, flipped: Option<Tracked>) {
        let tp = self.turn_player;
        let op = self.defender_side(tp);
        self.mirror_wall_marks();
        self.in_damage_calc = true;
        // Cipher Soldier: the battling monsters' effects for it, first.
        let mut fighters = vec![CardRef::monster(tp, attacker)];
        if let AttackTarget::Monster(z) = target {
            fighters.push(CardRef::monster(op, z));
        }
        // Buster Rancher: for this damage calculation, by what it battles.
        if let [x, y] = fighters[..] {
            for (r, other) in [(x, y), (y, x)] {
                let boosts: Vec<(CardRef, i32, i32)> = self
                    .equips_of(r)
                    .into_iter()
                    .filter(|&(_, eq)| !self.negated_at(eq) && !self.spell_immune_from(r, eq.player))
                    .flat_map(|(id, eq)| {
                        let effects = self.card(id).map(|c| c.effects.clone()).unwrap_or_default();
                        effects.into_iter().flat_map(|e| e.continuous).map(move |c| (eq, c)).collect::<Vec<_>>()
                    })
                    .filter_map(|(eq, c)| match c {
                        Continuous::CalcBoost { atk, def, pred } if self.script_pred_on(eq, pred, other) => Some((eq, atk, def)),
                        _ => None,
                    })
                    .collect();
                if let Some(m) = self.field_card_mut(r).filter(|m| m.position.is_face_up()) {
                    m.boosts.extend(boosts.iter().map(|&(_, a, d)| (a, d, super::script::DAMAGE_CALC_BOOST)));
                    let given: Vec<(Tracked, i32)> = boosts.iter().filter_map(|&(eq, a, _)| Some((self.tracked(eq)?, a))).collect();
                    self.lasting.calc_boosted.extend(given);
                }
            }
        }
        // Possession: a sigil's `battles(<whose>)`, for each of the two.
        for (k, &r) in fighters.iter().enumerate() {
            if self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                let other = fighters.get(1 - k).and_then(|&o| self.tracked(o));
                self.sigils_hear(crate::script::op::event::BATTLES, r.player, 0, Some(r), News::by(other));
            }
        }
        for r in fighters {
            if let Some(c) = self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| m.card) {
                self.spawn_trigger(r, c, Trigger::DamageCalcStart, None);
            }
        }
        let cause = WindowCause::DamageCalc { attacker: CardRef::monster(tp, attacker), target };
        self.spawned.push(Todo::Window { responder: tp, cause });
        self.spawned.push(Todo::Window { responder: op, cause });
        self.spawned.push(Todo::DamageCalc { attacker, card, target, defender, flipped });
    }

    /// Damage calculation: battle damage, and the monsters it destroys.
    /// These stay on the field till the end of the Damage Step: a monster
    /// flipped face-up by the attack runs its FLIP effect first, and one
    /// attacked its `attacked` effect, then they go to the GY.
    pub(super) fn calculate_damage(
        &mut self,
        attacker: usize,
        a_is: Tracked,
        target: AttackTarget,
        d_is: Option<Tracked>,
        f_is: Option<Tracked>,
        ev: &mut Vec<Event>,
    ) {
        let tp = self.turn_player;
        let op = self.defender_side(tp);
        self.mirror_wall_marks();
        let fought = self.attack_stands(attacker, a_is, target, d_is);
        // The cards themselves (rule `targets-are-cards`), by code for
        // what follows.
        let card = self.card_at(CardRef::monster(tp, attacker)).filter(|_| fought).unwrap_or_default();
        let defender = match target {
            AttackTarget::Monster(z) if fought && d_is.is_some() => self.card_at(CardRef::monster(op, z)),
            _ => None,
        };
        let mut destroyed = [None, None];
        let mut by = [None, None];
        // After the Struggle: the monsters in this battle.
        if fought && self.struggles.iter().any(|&(t, _)| t == self.turn) {
            self.struggle_marks.push(a_is);
            if let Some(d) = d_is.filter(|_| defender.is_some()) {
                self.struggle_marks.push(d);
            }
        }
        // Mirage Knight: both monsters battled this turn.
        if fought {
            let turn = self.turn;
            let d_ref = match target {
                AttackTarget::Monster(z) if defender.is_some() => Some(CardRef::monster(op, z)),
                _ => None,
            };
            for r in std::iter::once(CardRef::monster(tp, attacker)).chain(d_ref) {
                if let Some(f) = self.field_card_mut(r) {
                    f.battled_turn = Some(turn);
                }
            }
        }
        // Continuous Destruction Punch: an attacked Defense Position
        // monster with more DEF than the attacker's ATK has it destroyed at
        // the end of the Damage Step, with no chain.
        if fought
            && let AttackTarget::Monster(z) = target
            && defender.is_some()
        {
            let (a_ref, d_ref) = (CardRef::monster(tp, attacker), CardRef::monster(op, z));
            if self.field_card(d_ref).is_some_and(|f| !f.position.is_attack())
                && self.def(d_ref) > self.attack_value(a_ref)
                && let Some((at, _)) = self.live_rules(rule::DESTROY_WEAKER_ATTACKERS).into_iter().find(|&(at, pred)| self.script_pred_on(at, pred, d_ref))
            {
                // Its card's effect (Malice Doll of Demise).
                if let Some(id) = self.card_at(at) {
                    self.punched.push((a_is, id, at.player));
                }
                self.doomed_at_damage_end.push(a_is);
            }
        }
        if fought
            && let Some(outcome) = self.battle_outcome()
        {
            let a_ref = CardRef::monster(tp, attacker);
            let d_battler = match (target, defender) {
                (AttackTarget::Monster(z), Some(d)) => Some((CardRef::monster(op, z), d)),
                _ => None,
            };
            let defense = d_battler.is_some_and(|(r, _)| self.field_card(r).is_some_and(|f| !f.position.is_attack()));
            ev.push(Event::Battled {
                attacker: a_ref,
                card,
                atk: self.atk(a_ref),
                defender: d_battler,
                against: d_battler.map_or(0, |(r, _)| if defense { self.def(r) } else { self.atk(r) }),
                defense,
            });
            self.lasting.fought = d_battler.and_then(|(d_ref, _)| {
                let f = self.field_card(d_ref)?;
                Some(lasting::Fought { defender: f.uid, in_defense: !f.position.is_attack(), atk: self.atk(a_ref), def: self.def(d_ref) })
            });
            for (k, r) in [Some(a_ref), d_battler.map(|(r, _)| r)].into_iter().enumerate() {
                let Some(r) = r.filter(|_| outcome.doomed[k]) else { continue };
                let other = [d_battler.map(|(r, _)| r), Some(a_ref)][k];
                if let Some(by) = self.battle_saver(r, other, outcome.kept[k]) {
                    self.tell_saved(r, by, true, ev);
                }
                if outcome.kept[k] {
                    self.use_sigil_rule(rule::BATTLE_PROOF, r);
                }
            }
            if outcome.destroy_attacker {
                destroyed[0] = Some((a_ref, card));
                by[0] = d_battler;
            }
            if outcome.destroy_defender
                && let Some(d) = d_battler
            {
                destroyed[1] = Some(d);
                by[1] = Some((a_ref, card));
            }
            // Dark Ruler Ha Des: the monster destroyed by battle with one
            // of its Fiends has its effects negated from now on, on the
            // field (its FLIP effect) and then in the GY.
            let negaters = self.live_rules(rule::NEGATE_BATTLE_DESTROYED);
            let negating = |d: &Self, killer: CardRef| d.tracked(killer).is_some_and(|t| d.lasting.negating_attacker.contains(&(t, d.turn)));
            for k in 0..2 {
                if let (Some((r, _)), Some((killer, _))) = (destroyed[k], by[k])
                    && (negaters.iter().any(|&(src, pred)| self.script_pred_ev(src, pred, killer, r)) || negating(self, killer))
                    && let Some(t) = self.tracked(r)
                {
                    self.battle_negated.push(t);
                }
            }
            self.tell_battle_cuts(&outcome, ev);
            self.use_stoppers(outcome.stopped);
            for (to, d) in outcome.damage.into_iter().enumerate() {
                if let Some((source, n)) = d {
                    let over = self.is_over();
                    // Scorching Strikes' never becomes LP.
                    if outcome.burned[to] {
                        let before = self.effect_player.replace(opponent(to));
                        self.fixed_effect_damage(to, n, true, ev);
                        self.effect_player = before;
                        continue;
                    }
                    // Gravekeeper's Vassal's is effect damage.
                    let as_effect = self.damage_as_effect(source, to);
                    let was = (self.players[to].lp, self.lasting.sigils.saves);
                    self.lasting.damage_by = self.card_at(source).filter(|_| as_effect);
                    if as_effect {
                        self.applied_damage(Some(source), source.player, to, n, ev);
                    } else {
                        let before = self.effect_player.take();
                        self.take_damage(to, n, true, ev);
                        self.effect_player = before;
                    }
                    self.lasting.damage_by = None;
                    if !over && !as_effect {
                        self.note_battle_win(source);
                    }
                    if !over && source == a_ref {
                        self.note_last_attack(source, d_battler.is_none());
                    }
                    if !as_effect && source.player != to && self.lost_since(to, was) {
                        self.sigils_hear(crate::script::op::event::BATTLE_DAMAGE, to, 0, Some(source), News::amount(n));
                        self.sigils_hear(crate::script::op::event::INFLICTED_DAMAGE, source.player, 0, Some(source), News::amount(n));
                    }
                    // Relinquished: its controller's battle damage from its
                    // battles is dealt to the opponent too.
                    let mine = [Some((a_ref, card)), d_battler].into_iter().flatten().find(|(r, _)| r.player == to);
                    if let Some((r, _)) = mine
                        && self.monster_equip(r, |c| matches!(c, Continuous::ReflectBattleDamage)).is_some()
                    {
                        self.applied_damage(Some(r), to, opponent(to), n, ev);
                    }
                }
            }
            // The monster that inflicted it: its `battle_damage` effect
            // (Masked Sorcerer), and its controller's face-up cards' for
            // any of their monsters (Robbin' Goblin).
            for (to, d) in outcome.damage.into_iter().enumerate() {
                if let Some((by, _)) = d
                    && by.player != to
                    && !self.damage_as_effect(by, to)
                    && !outcome.burned[to]
                    && let Some(c) = self.card_at(by)
                {
                    self.lasting.direct_hit = self.tracked(by).filter(|_| self.attack_target_ref().is_none());
                    self.equip_triggers(by, Trigger::EquippedDamage, Some(by));
                    let turn = self.turn;
                    let direct = self.attack_target_ref().is_none();
                    if let Some(f) = self.field_card_mut(by) {
                        f.dealt_damage = Some(turn);
                        if direct {
                            f.dealt_direct_damage = Some(turn);
                        }
                    }
                    self.spawn_trigger(by, c, Trigger::BattleDamage, None);
                    // The Secret of the Bandit's monster.
                    let uid = self.field_card(by).map(|m| m.uid);
                    let regs: Vec<_> = self.registered.iter().copied().filter(|g| Some(g.monster) == uid && g.turn == self.turn && g.player != to).collect();
                    for g in regs {
                        // The card, wherever it went (its effect is its
                        // player's now).
                        let owner_pile = |loc: Location| {
                            let pile = if loc == Location::Grave { &self.players[g.player].graveyard } else { &self.players[g.player].banished };
                            (0..pile.len()).rev().find(|&i| pile.card(i).is_some_and(|c| c.id == g.card)).map(|i| CardRef::new(g.player, loc, i))
                        };
                        let Some(source) = g.is.and_then(|t| self.find(t)).or_else(|| owner_pile(Location::Grave)).or_else(|| owner_pile(Location::Banished)) else { continue };
                        self.spawned.push(Todo::Effect(Pending { player: g.player, source, card: g.card, trigger: Trigger::Registered, trigger_card: Some(by), is: self.tracked(source), trigger_id: self.tracked(by), effect: g.effect, news: News::default(), order: 0 }));
                    }
                    for z in 0..SPELL_TRAP_ZONES {
                        let at = CardRef::spell_trap(by.player, z);
                        if let Some(f) = self.field_card(at).filter(|f| f.position.is_face_up()) {
                            let card = f.card;
                            self.spawn_trigger(at, card, Trigger::AnyBattleDamage, Some(by));
                        }
                    }
                    // Begone, Knave!: either player's.
                    for at in (0..2).flat_map(|p| (0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(p, z))) {
                        if let Some(card) = self.field_card(at).filter(|f| f.position.is_face_up()).map(|f| f.card) {
                            self.spawn_trigger(at, card, Trigger::AnyPlayerBattleDamage, Some(by));
                        }
                    }
                }
            }
            // The monsters that battled: their `battled(this)` effects
            // (D.D. Warrior), each with the other as the event's card.
            if let (AttackTarget::Monster(z), Some(d)) = (target, defender) {
                let d_ref = CardRef::monster(op, z);
                if self.is(a_ref, a_is) && d_is.is_some_and(|t| self.is(d_ref, t)) {
                    // The Unhappy Girl holds what it battled.
                    for (r, other) in [(a_ref, d_ref), (d_ref, a_ref)] {
                        if self.field_card(r).is_some_and(|m| m.position == Position::FaceUpAttack)
                            && self.own_rule(r, rule::PINS_BATTLED)
                            && let Some(t) = self.tracked(other)
                            && let Some(m) = self.field_card_mut(r)
                            && !m.pinned.contains(&t)
                        {
                            m.pinned.push(t);
                        }
                    }
                    self.spawn_trigger(a_ref, card, Trigger::AfterDamageCalc, Some(d_ref));
                    self.spawn_trigger(a_ref, card, Trigger::AfterAttacking, Some(d_ref));
                    self.spawn_trigger(d_ref, d, Trigger::AfterDamageCalc, Some(a_ref));
                    // Their equips' `battled(equipped)` effects (Sword of
                    // Dragon's Soul), with the other monster.
                    for (r, other) in [(a_ref, d_ref), (d_ref, a_ref)] {
                        for (id, at) in self.equips_of(r) {
                            self.spawn_trigger(at, id, Trigger::EquippedBattled, Some(other));
                        }
                    }
                }
            }
        }
        // A monster flipped by the attack uses its FLIP effect after damage
        // calculation, even destroyed by the battle (it is still on the
        // field; from the GY if something else sent it there).
        if let (Some(f), AttackTarget::Monster(z)) = (f_is, target) {
            let r = CardRef::monster(op, z);
            let at = if self.is(r, f) {
                Some(r)
            } else {
                self.players[op].graveyard.find_uid(f.uid).map(|i| CardRef::grave(op, i))
            };
            if let Some(at) = at
                && let Some(card) = self.card_at(at)
            {
                self.spawn_trigger(at, card, Trigger::Flip, None);
                self.spawn_trigger(at, card, Trigger::TurnedFaceUp, None);
                self.mark_flipped(at);
            }
        }
        // The monster attacked: its `when(attacked(this))` effect, from the
        // field or the GY, if the attacker is still there to be its card.
        let a_ref = CardRef::monster(tp, attacker);
        if let (true, Some(d), AttackTarget::Monster(z)) = (fought, d_is, target)
            && self.is(a_ref, a_is)
        {
            let r = CardRef::monster(op, z);
            let at = if self.is(r, d) {
                Some(r)
            } else {
                self.players[op].graveyard.find_uid(d.uid).map(|i| CardRef::grave(op, i))
            };
            if let Some(at) = at
                && let Some(d) = self.card_at(at)
            {
                self.spawn_trigger(at, d, Trigger::Attacked, Some(a_ref));
            }
        }
        // Satellite Cannon: its ATK gained goes once it attacked.
        if fought && self.is(a_ref, a_is) && self.rule_on(rule::COUNTERS_GO_AFTER_ATTACK, a_ref)
            && let Some(f) = self.field_card_mut(a_ref)
        {
            f.counters = 0;
        }
        self.lasting.defended = d_is.filter(|_| fought);
        let attacker = fought.then_some((a_ref, a_is));
        let defender = match target {
            AttackTarget::Monster(z) if fought => d_is.map(|t| (CardRef::monster(op, z), t)),
            _ => None,
        };
        self.lasting.fought_levels = fought.then(|| self.battle_levels());
        self.spawned.push(Todo::DamageEnd { destroyed, by, attacker, defender });
        self.end_battle_step();
    }

    /// The cards equipped to the monster at `r` whose `trigger` effect this
    /// starts; a Union Monster's only if its own effect equipped it.
    pub(super) fn equip_triggers(&mut self, r: CardRef, trigger: Trigger, card: Option<CardRef>) {
        for (id, at) in self.equips_of(r) {
            if self.card(id).is_some_and(|c| !c.is_monster()) || self.field_card(at).is_some_and(|f| f.union == crate::state::UNION_OWN) {
                self.spawn_trigger(at, id, trigger, card);
            }
        }
    }

    /// The Level of each player's monster in the battle being fought, or, once
    /// damage is calculated, in the one whose Damage Step isn't over: 0 with
    /// none, or while it is face-down (Giant Slayers).
    pub(super) fn battle_levels(&self) -> [u8; 2] {
        let Some((a, _)) = self.attacking() else { return self.lasting.fought_levels.unwrap_or_default() };
        let mut levels = [0; 2];
        for r in [Some(a), self.attack_target_ref()].into_iter().flatten() {
            if self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                levels[r.player] = self.level_of(r);
            }
        }
        levels
    }

    /// The attack is over.
    pub(super) fn end_battle_step(&mut self) {
        self.lasting.in_damage_step = false;
        self.attack = None;
        self.attack_on_own = false;
        self.in_damage_calc = false;
        self.no_battle_damage = [false; 2];
        self.double_damage = [false; 2];
        self.lasting.calc_boosted.clear();
        // ATK set for damage calculation only (Sanga of the Thunder).
        for p in &mut self.players {
            for m in p.monsters.iter_mut().flatten() {
                m.calc_atk = None;
                m.boosts.retain(|&(_, _, t)| t != super::script::DAMAGE_CALC_BOOST);
                m.by_sigils.retain(|&(_, t)| t != super::script::DAMAGE_CALC_BOOST);
            }
        }
    }

    /// What damage calculation would do for the current attack.
    pub(crate) fn battle_outcome(&self) -> Option<BattleOutcome> {
        let mut out = self.battle_outcome_unhalved()?;
        // Susa Soldier: the damage it inflicts on the opponent is halved,
        // rounded up.
        let halvers = self.live_rules(rule::HALVE_BATTLE_DAMAGE);
        for p in 0..2 {
            if let Some((src, n)) = out.damage[p]
                && src.player != p
                && halvers.iter().any(|&(at, pred)| self.script_pred_on(at, pred, src))
            {
                out.damage[p] = Some((src, (n + 1) / 2));
            }
            // Dark Scorpion Combination: a direct attack's is that much.
            if let Some((src, _)) = out.damage[p]
                && src.player != p
                && self.attack_target_ref().is_none()
                && let Some(t) = self.tracked(src)
                && let Some(&(_, n, _)) = self.lasting.direct_damage.iter().rev().find(|&&(u, _, turn)| u == t && turn == self.turn)
            {
                out.damage[p] = Some((src, n));
            }
        }
        // Rod of the Mind's Eye: the damage its monster inflicts on the
        // opponent becomes that number.
        for p in 0..2 {
            if let Some((src, _)) = out.damage[p]
                && src.player != p
                && let Some(n) = self.equips_of(src).into_iter().filter(|&(_, at)| !self.negated_at(at)).find_map(|(id, _)| {
                    self.card(id).and_then(|c| c.continuous().find_map(|c| match *c {
                        Continuous::EquippedBattleDamage { n } => Some(n),
                        _ => None,
                    }))
                })
            {
                out.damage[p] = Some((src, n));
            }
        }
        // Union Attack: its monster inflicts no battle damage.
        for p in 0..2 {
            if let Some((src, _)) = out.damage[p]
                && src.player != p
                && self.field_card(src).is_some_and(|f| self.union_attacks.iter().any(|u| u.0 == f.uid && u.1 == src.player && u.2 == self.turn))
            {
                out.damage[p] = None;
            }
        }
        // Stone Statue of the Aztecs, Piranha Army.
        let doublers = self.live_rules(rule::DOUBLE_BATTLE_DAMAGE);
        for p in 0..2 {
            if let Some((src, n)) = out.damage[p]
                && src.player != p
                && (self.double_damage[p] || doublers.iter().any(|&(at, pred)| self.script_pred_on(at, pred, src)))
            {
                out.damage[p] = Some((src, n * 2));
            }
        }
        // Then sigils and curses (rule `order-of-damage-changes`); not a
        // card's battle damage that is effect damage.
        let (a_ref, target) = self.attacking()?;
        let d_ref = match target {
            AttackTarget::Monster(z) => Some(CardRef::monster(self.defender_side(a_ref.player), z)),
            AttackTarget::Direct => None,
        };
        let battlers: Vec<CardRef> = std::iter::once(a_ref).chain(d_ref).collect();
        for p in 0..2 {
            if let Some((src, n)) = out.damage[p]
                && !self.damage_as_effect(src, p)
            {
                let full = n;
                let (n, burned, stopped) = self.changed_battle_damage(p, src, n, &battlers);
                (out.burned[p], out.stopped[p]) = (burned, stopped);
                out.full[p] = if burned { 0 } else { self.uncut_battle_damage(p, src, full, &battlers) };
                out.damage[p] = (n > 0).then_some((src, n));
            }
        }
        Some(out)
    }

    fn battle_outcome_unhalved(&self) -> Option<BattleOutcome> {
        let (a_ref, target) = self.attacking()?;
        let (tp, op) = (a_ref.player, self.defender_side(a_ref.player));
        self.field_card(a_ref)?;
        if !self.in_attacking_position(a_ref) {
            return None;
        }
        let atk = self.attack_value(a_ref);
        let mut out = BattleOutcome::default();
        let zone = match target {
            AttackTarget::Direct => {
                let kept = !self.no_battle_damage[op] && !self.spared_attacks(op) && !self.no_damage_turn.contains(&(op, self.turn)) || self.damage_as_effect(a_ref, op);
                // Spirit Barrier: none while its controller has a monster.
                let kept = kept && (!self.barrier_spares(op) || self.damage_as_effect(a_ref, op));
                if atk > 0 && kept && !self.damage_spared(op) && !self.opponent_damage_spared(op) && !self.in_last_turn_battle() {
                    out.damage[op] = Some((a_ref, atk));
                }
                return Some(out);
            }
            AttackTarget::Monster(z) => z,
        };
        let d_ref = CardRef::monster(op, zone);
        let def_pos = self.field_card(d_ref)?.position;
        if def_pos.is_attack() {
            let d_atk = self.atk(d_ref);
            match atk.cmp(&d_atk) {
                Ordering::Greater => {
                    out.destroy_defender = true;
                    out.damage[op] = Some((a_ref, atk - d_atk));
                }
                Ordering::Less => {
                    out.destroy_attacker = true;
                    out.damage[tp] = Some((d_ref, d_atk - atk));
                }
                Ordering::Equal => {
                    // Both are destroyed (unless both have 0 ATK).
                    // Not Kishido Spirit's side.
                    let spared = self.live_rules(rule::SURVIVES_EQUAL_ATK);
                    let stays = |r: CardRef| spared.iter().any(|&(at, pred)| self.script_pred_on(at, pred, r));
                    out.destroy_attacker = atk > 0 && !stays(a_ref);
                    out.destroy_defender = atk > 0 && !stays(d_ref);
                }
            }
        } else {
            let d_def = self.def(d_ref);
            match atk.cmp(&d_def) {
                Ordering::Greater => {
                    out.destroy_defender = true;
                    // Piercing (Mad Sword Beast, Fairy Meteor Crush).
                    if self.pierces(a_ref) {
                        out.damage[op] = Some((a_ref, atk - d_def));
                    }
                }
                Ordering::Less => out.damage[tp] = Some((d_ref, d_def - atk)),
                Ordering::Equal => {}
            }
        }
        // Amazoness Swords Woman: the damage its controller would take from
        // its battles goes to the opponent instead, before anything that
        // stops it (rule `battle-damage-redirect`).
        let redirect = self.live_rules(rule::BATTLE_DAMAGE_TO_OPPONENT);
        for r in [a_ref, d_ref] {
            let p = r.player;
            if redirect.iter().any(|&(at, pred)| at == r && self.script_pred_on(at, pred, r))
                && let Some(d) = out.damage[p].take()
            {
                let o = opponent(p);
                out.damage[o] = Some(match out.damage[o] {
                    Some((src, n)) => (src, n + d.1),
                    None => d,
                });
            }
        }
        // No battle damage for them from this battle (Kuriboh).
        // Waboku: no battle damage for them this turn.
        // Effect damage (Gravekeeper's Vassal) isn't stopped by them.
        let as_effect: [bool; 2] = std::array::from_fn(|p| out.damage[p].is_some_and(|(by, _)| self.damage_as_effect(by, p)));
        for p in 0..2 {
            // Last Turn's battle: no battle damage.
            if !as_effect[p] && (self.no_battle_damage[p] || self.no_damage_turn.contains(&(p, self.turn)) || self.barrier_spares(p))
                || self.damage_spared(p)
                || self.opponent_damage_spared(p)
                || self.in_last_turn_battle()
            {
                out.damage[p] = None;
            }
        }
        // A monster that can't be destroyed by battle, or that spares its
        // controller the damage (Rocket Warrior in its controller's Battle
        // Phase).
        // Waboku: none of their monsters this turn.
        let shielded = |r: CardRef| self.battle_proof_turn.contains(&(r.player, self.turn));
        // Five-Headed Dragon: by a monster of those Attributes.
        let against = self.live_rules(rule::BATTLE_PROOF_AGAINST);
        let proof = |r: CardRef, other: CardRef| against.iter().any(|&(at, pred)| at == r && self.script_pred_on(at, pred, other));
        out.doomed = [out.destroy_attacker, out.destroy_defender];
        if self.battle_proof(a_ref) || shielded(a_ref) || proof(a_ref, d_ref) {
            out.destroy_attacker = false;
        }
        if self.battle_proof(d_ref) || shielded(d_ref) || proof(d_ref, a_ref) {
            out.destroy_defender = false;
        }
        // Gaia Plate: a use of it, only when nothing else saves it.
        out.kept = [out.destroy_attacker && self.sigil_rule(rule::BATTLE_PROOF, a_ref), out.destroy_defender && self.sigil_rule(rule::BATTLE_PROOF, d_ref)];
        out.destroy_attacker &= !out.kept[0];
        out.destroy_defender &= !out.kept[1];
        for r in [a_ref, d_ref] {
            if (self.no_damage_from_battle(r) || self.rule_holds(rule::NO_DAMAGE_TO_CONTROLLER, r)) && !as_effect[r.player] {
                out.damage[r.player] = None;
            }
        }
        // Emissary of the Oasis: its controller takes none from a battle
        // involving a monster the rule holds for, on either side.
        for (at, pred) in self.live_rules(rule::NO_DAMAGE_INVOLVING) {
            if !as_effect[at.player] && [a_ref, d_ref].into_iter().any(|r| self.script_pred_on(at, pred, r)) {
                out.damage[at.player] = None;
            }
        }
        // Tornado Wall: its controller takes none from the opponent's
        // attacking monsters.
        if op != tp && self.spared_attacks(op) && !as_effect[op] {
            out.damage[op] = None;
        }
        Some(out)
    }

    /// Tornado Wall: `p` takes no battle damage from the opponent's
    /// attacking monsters, direct attacks too.
    fn spared_attacks(&self, p: PlayerId) -> bool {
        self.rules(rule::NO_DAMAGE_FROM_ATTACKS).into_iter().any(|(at, pred)| at.player == p && !self.negated_at(at) && self.script_pred_on(at, pred, at))
    }
}
