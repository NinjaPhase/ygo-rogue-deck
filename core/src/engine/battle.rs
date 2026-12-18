//! The damage step: damage calculation, battle destruction and battle damage.

use super::*;

impl Duel {
    /// Whether `p` would take battle damage if the attack in progress went
    /// to damage calculation now (false with no attack in progress).
    pub fn would_take_battle_damage(&self, p: PlayerId) -> bool {
        self.battle_outcome().is_some_and(|o| o.damage[p].is_some())
    }

    /// Whether the declared attack still stands: the attacker is still
    /// there in Attack Position and its target hasn't changed.
    pub(super) fn attack_stands(&self, attacker: usize, card: CardId, target: AttackTarget, defender: Option<CardId>) -> bool {
        let tp = self.turn_player;
        let still = self.field_card(CardRef::monster(tp, attacker)).is_some_and(|m| m.card == card) && self.attack_position(CardRef::monster(tp, attacker));
        still
            && match target {
                AttackTarget::Direct => true,
                AttackTarget::Monster(z) => self.players[opponent(tp)].monsters[z].as_ref().map(|m| m.card) == defender,
            }
    }

    /// Start of the damage step: a face-down target is flipped face-up,
    /// then a window opens at damage calculation, turn player first.
    pub(super) fn start_damage_step(
        &mut self,
        attacker: usize,
        card: CardId,
        target: AttackTarget,
        defender: Option<CardId>,
        ev: &mut Vec<Event>,
    ) {
        let tp = self.turn_player;
        let op = opponent(tp);
        let still = self.field_card(CardRef::monster(tp, attacker)).is_some_and(|m| m.card == card) && self.attack_position(CardRef::monster(tp, attacker));
        // The opponent's monsters changed (or the target left): a replay.
        if still && (self.opponent_monsters() != self.attack_field || !self.attack_stands(attacker, card, target, defender)) {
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
        let mut flipped = None;
        // Sasuke Samurai: a face-down target is destroyed first.
        if let AttackTarget::Monster(zone) = target
            && self.players[op].monsters[zone].as_ref().is_some_and(|m| m.position == Position::FaceDownDefense)
            && self.own_statics(CardRef::monster(tp, attacker)).contains(&Static::DestroysFaceDownTarget)
        {
            self.destroy_monster(op, zone, ev);
            self.end_battle_step();
            return;
        }
        let turn = self.turn;
        // Paladin of White Dragon: it destroys the face-down monster it
        // attacks before it is flipped.
        let a_ref = CardRef::monster(tp, attacker);
        let mut hunted = false;
        if let AttackTarget::Monster(zone) = target
            && self.players[op].monsters[zone].as_ref().is_some_and(|m| m.position == Position::FaceDownDefense)
            && self.effect(card, Trigger::AttacksFaceDown).is_some()
            && !self.effects_negated(a_ref)
        {
            self.spawn_trigger(a_ref, card, Trigger::AttacksFaceDown, Some(CardRef::monster(op, zone)));
            hunted = self.spawned.iter().any(|t| matches!(t, Todo::Effect(p) if p.trigger == Trigger::AttacksFaceDown));
        }
        if let AttackTarget::Monster(zone) = target
            && !hunted
        {
            let def = self.players[op].monsters[zone].as_mut().expect("checked");
            if def.position == Position::FaceDownDefense {
                def.position = Position::FaceUpDefense;
                def.flipped = true;
                def.flipped_turn = Some(turn);
                self.attack_flipped = true;
                flipped = Some(def.card);
                ev.push(Event::Flip { player: op, zone, card: def.card });
            }
        }
        // Jin Trio: the attacked monster's ATK becomes 0.
        if let AttackTarget::Monster(zone) = target {
            self.arc_damage_step(a_ref, CardRef::monster(op, zone));
        }
        self.ast.face_down_target = Some((CardRef::monster(tp, attacker), flipped.is_some()));
        self.in_damage_calc = true;
        let cause = WindowCause::DamageCalc { attacker: CardRef::monster(tp, attacker), target };
        self.spawned.push(Todo::Window { responder: tp, cause });
        self.spawned.push(Todo::Window { responder: op, cause });
        self.spawned.push(Todo::DamageCalc { attacker, card, target, defender, flipped });
    }

    /// Damage calculation (if both monsters are still there), then the
    /// battle's lasting effects end.
    pub(super) fn calculate_damage(
        &mut self,
        attacker: usize,
        card: CardId,
        target: AttackTarget,
        defender: Option<CardId>,
        flipped: Option<CardId>,
        ev: &mut Vec<Event>,
    ) {
        let tp = self.turn_player;
        let op = opponent(tp);
        if self.attack_stands(attacker, card, target, defender) {
            self.ast_before_damage(CardRef::monster(tp, attacker), target, ev);
        }
        if self.attack_stands(attacker, card, target, defender)
            && let Some(mut outcome) = self.battle_outcome()
        {
            // Rogue sigils Gaia Plate, Harpie Lady Sisters' Nest.
            let d_ref = match target {
                AttackTarget::Monster(z) => Some(CardRef::monster(op, z)),
                AttackTarget::Direct => None,
            };
            self.sigf_survive_battle(&mut outcome, CardRef::monster(tp, attacker), d_ref);
            // "When this card is attacked" effects resolve after the battle.
            if let (AttackTarget::Monster(z), Some(d_card)) = (target, defender) {
                self.spawn_trigger(CardRef::monster(op, z), d_card, Trigger::Attacked, Some(CardRef::monster(tp, attacker)));
                self.spawn_battled(CardRef::monster(tp, attacker), card, CardRef::monster(op, z), d_card);
                if let Some(m) = self.players[op].monsters[z].as_mut() {
                    m.battled_turn = Some(self.turn);
                }
            }
            if let Some(m) = self.players[tp].monsters[attacker].as_mut() {
                m.battled_turn = Some(self.turn);
            }
            self.battle(outcome, ev);
            self.ioc_battled(attacker, card, target, defender);
            self.tlm_battled(attacker, target, ev);
        }
        self.destroy_after_battle(ev);
        // Destruction Punch: the attacker is destroyed at the end of the
        // Damage Step.
        if self.punch
            && self.field_card(CardRef::monster(tp, attacker)).is_some_and(|m| m.card == card)
        {
            self.destroy_monster(tp, attacker, ev);
        }
        // Continuous Destruction Punch (EVENT_DAMAGE_STEP_END, no chain):
        // an attacker weaker than the Defense Position monster it battled,
        // both still there, is destroyed.
        if let (AttackTarget::Monster(z), Some(d_card)) = (target, defender) {
            let (a, t) = (CardRef::monster(tp, attacker), CardRef::monster(op, z));
            let punched = self.field_card(a).is_some_and(|m| m.card == card)
                && self.field_card(t).is_some_and(|m| m.card == d_card && !m.position.is_attack())
                && self.atk(a) < self.def(t)
                && self.any_static(|owner, _, s| *s == Static::DestroyWeakerAttackers && owner == op);
            if punched {
                self.destroy_monster(tp, attacker, ev);
            }
        }
        // Flip effects resolve after damage, even if the monster was destroyed.
        if let (Some(card), AttackTarget::Monster(z)) = (flipped, target) {
            self.spawn_flip(CardRef::monster(op, z), card);
        }
        self.end_battle_step();
    }

    pub(super) fn end_battle_step(&mut self) {
        // "After this card attacks" (Spear Dragon).
        if let Some((a, _)) = self.attack
            && let Some(card) = self.card_at(a)
        {
            self.spawn_trigger(a, card, Trigger::AttackEnded, None);
        }
        // Boosts for this battle only (Injection Fairy Lily).
        for m in self.players.iter_mut().flat_map(|p| p.monsters.iter_mut().flatten()) {
            m.boosts.retain(|b| !b.battle);
        }
        self.attack = None;
        self.punch = false;
        self.replayed = false;
        self.zero_atk.clear();
        self.no_damage = [false; 2];
        self.in_damage_calc = false;
        self.attack_flipped = false;
    }

    /// What damage calculation of the current attack would do now (`None`
    /// with no attack, or its monsters gone).
    pub(super) fn battle_outcome(&self) -> Option<BattleOutcome> {
        let (a_ref, target) = self.attack?;
        let (tp, op) = (a_ref.player, opponent(a_ref.player));
        if !self.attack_position(a_ref) {
            return None;
        }
        // Shield Bash: a Defense Position attacker uses its DEF (Total
        // Defense Shogun: its ATK).
        let by_def = self.field_card(a_ref).is_some_and(|m| !m.position.is_attack())
            && !self.own_statics(a_ref).contains(&Static::DefenseAttack { use_atk: true });
        let mut atk = if self.zero_atk.contains(&a_ref) {
            0
        } else if by_def {
            self.def(a_ref)
        } else {
            self.atk(a_ref)
        };
        let mut out = BattleOutcome::default();
        // Tornado Wall: no battle damage from the opponent's attacks.
        let shielded = self.any_static(|owner, _, s| *s == Static::NoBattleDamage && owner == op);
        let deal = |out: &mut BattleOutcome, by: CardRef, to: PlayerId, amount: i32| {
            let amount = self.ast_battle_damage(a_ref, target, to, amount);
            if amount > 0 && !self.no_damage[to] && self.no_damage_turn[to] != Some(self.turn) && !(to == op && shielded) {
                out.damage[to] = Some((by, amount));
            }
        };
        let zone = match target {
            AttackTarget::Direct => {
                // Super Robolady: more ATK attacking directly.
                if atk > 0 {
                    for s in self.own_statics(a_ref) {
                        if let Static::DirectAttackBoost { atk: plus } = s {
                            atk += plus;
                        }
                    }
                }
                deal(&mut out, a_ref, op, atk);
                self.sigb_scale_battle(&mut out, a_ref, None);
                return Some(out);
            }
            AttackTarget::Monster(z) => z,
        };
        let d_ref = CardRef::monster(op, zone);
        let def_pos = self.field_card(d_ref)?.position;
        if atk > 0 {
            for s in self.own_statics(a_ref) {
                if let Static::BattleBoost { vs, atk: plus, equipped: false, .. } = s
                    && self.matches(&vs, tp, d_ref, Some(a_ref))
                {
                    atk += plus;
                }
            }
        }
        // 8-Claws Scorpion: against a monster that was face-down.
        if self.attack_flipped && !self.zero_atk.contains(&a_ref) {
            for s in self.own_statics(a_ref) {
                if let Static::AtkVsFaceDown { atk: v } = s {
                    atk = v;
                }
            }
            // Ballista of Rampart Smashing.
            atk += self.rds_vs_face_down(a_ref);
        }
        if !self.zero_atk.contains(&a_ref) {
            atk += self.equip_battle_boost(a_ref, d_ref, true);
            // Mirage Knight: the other monster's original ATK, for this battle.
            atk += self.battle_gain(a_ref, d_ref);
        }
        let mut d_atk = if self.zero_atk.contains(&d_ref) { 0 } else { self.atk(d_ref) };
        if !self.zero_atk.contains(&d_ref) {
            d_atk += self.equip_battle_boost(d_ref, a_ref, false);
            d_atk += self.battle_gain(d_ref, a_ref);
        }
        // Hunter with 7 Weapons: its boost applies while attacked too.
        if d_atk > 0 && def_pos.is_attack() {
            for s in self.own_statics(d_ref) {
                if let Static::BattleBoost { vs, atk: plus, defending: true, equipped: false, .. } = s
                    && self.matches(&vs, op, a_ref, Some(d_ref))
                {
                    d_atk += plus;
                }
            }
        }
        let mut d_def = self.def(d_ref);
        // Cipher Soldier: its DEF boost while attacked in Defense Position.
        if !def_pos.is_attack() {
            for s in self.own_statics(d_ref) {
                if let Static::BattleBoost { vs, def: plus, defending: true, equipped: false, halve_def, .. } = s
                    && self.matches(&vs, op, a_ref, Some(d_ref))
                {
                    d_def += plus;
                    if halve_def {
                        d_def /= 2;
                    }
                }
            }
        }
        if def_pos.is_attack() {
            match atk.cmp(&d_atk) {
                Ordering::Greater => {
                    out.destroy_defender = true;
                    deal(&mut out, a_ref, op, atk - d_atk);
                }
                Ordering::Less => {
                    out.destroy_attacker = true;
                    deal(&mut out, d_ref, tp, d_atk - atk);
                }
                Ordering::Equal => {
                    // Kishido Spirit: not destroyed by a monster of equal ATK.
                    let survives = |p: PlayerId| self.any_static(|owner, _, s| *s == Static::SurviveTies && owner == p);
                    out.destroy_attacker = !survives(tp);
                    out.destroy_defender = !survives(op);
                }
            }
        } else {
            // Piercing: the attacker's controller deals the difference.
            match atk.cmp(&d_def) {
                Ordering::Greater => {
                    out.destroy_defender = true;
                    if self.piercing(a_ref) || self.piercing_turn[tp] == Some(self.turn) {
                        deal(&mut out, a_ref, op, atk - d_def);
                    }
                }
                Ordering::Less => deal(&mut out, d_ref, tp, d_def - atk),
                Ordering::Equal => {}
            }
        }
        // Waboku: they can't be destroyed by battle this turn.
        out.destroy_attacker &= !self.battle_safe(a_ref);
        out.destroy_defender &= !self.battle_safe(d_ref);
        // Exodia Necross, Different Dimension Dragon, Kaiser Glider.
        out.destroy_attacker &= !self.battle_proof(a_ref, d_ref);
        out.destroy_defender &= !self.battle_proof(d_ref, a_ref);
        // Amazoness Fighter / Swords Woman: its controller takes none of
        // the battle damage (Swords Woman: the opponent takes it).
        for m in [a_ref, d_ref] {
            for st in self.own_statics(m) {
                if let Static::NoOwnBattleDamage { redirect } = st
                    && let Some((_, n)) = out.damage[m.player].take()
                    && redirect
                {
                    deal(&mut out, m, opponent(m.player), n);
                }
            }
        }
        // Rogue sigils: Battle Proficiency, Bedrock.
        self.sigb_scale_battle(&mut out, a_ref, Some(d_ref));
        Some(out)
    }

    /// What the equips of the monster at `r` add to its ATK for damage
    /// calculation against the monster at `foe` (Buster Rancher; attacking,
    /// Metalmorph).
    pub(super) fn equip_battle_boost(&self, r: CardRef, foe: CardRef, attacking: bool) -> i32 {
        self.statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::BattleBoost { half_foe_atk: true, equipped: true, .. } if !attacking => None,
                Static::BattleBoost { vs, atk, equipped: true, half_foe_atk, .. } if self.field_card(src).and_then(|f| f.equipped_to) == Some(r) => {
                    let half = if half_foe_atk { self.atk(foe) / 2 } else { 0 };
                    self.matches(&CardFilter { include_self: true, ..*vs }, owner, foe, Some(src)).then_some(atk + half)
                }
                _ => None,
            })
            .sum()
    }

    /// Whether the monster at `r` inflicts piercing battle damage.
    pub(super) fn piercing(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(_, src, s)| match s {
            Static::Piercing { equipped: false } => src == r,
            Static::Piercing { equipped: true } => self.field_card(src).and_then(|f| f.equipped_to) == Some(r),
            Static::PiercingFor { filter } => {
                let owner = src.player;
                self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        }) || self.ioc_piercing(r)
            || self.field_card(r).is_some_and(|m| m.granted_piercing || m.piercing_turn == Some(self.turn))
    }

    /// A monster equipped to `r` that is destroyed in its place by battle
    /// (Thousand-Eyes Restrict).
    pub(super) fn battle_substitute(&self, r: CardRef) -> Option<CardRef> {
        if let Some(u) = self.union_substitute(r, false) {
            return Some(u);
        }
        if !self.own_statics(r).contains(&Static::EquipSubstitute) {
            return None;
        }
        self.equips_of(r).into_iter().find(|&(id, _)| self.card(id).is_some_and(|c| c.is_monster())).map(|(_, er)| er)
    }

    /// Carry out damage calculation: monsters destroyed by battle, then the
    /// battle damage.
    pub(super) fn battle(&mut self, outcome: BattleOutcome, ev: &mut Vec<Event>) {
        let Some((a_ref, target)) = self.attack else { return };
        self.ast_on_battle(a_ref, target);
        // Who deals the damage, before anything leaves the field.
        let damage = outcome.damage.map(|d| d.map(|(by, n)| (by, self.card_at(by).unwrap_or_default(), n)));
        let d_ref = match target {
            AttackTarget::Monster(z) => Some(CardRef::monster(opponent(a_ref.player), z)),
            AttackTarget::Direct => None,
        };
        let a_card = self.card_at(a_ref);
        let d_card = d_ref.and_then(|d| self.card_at(d));
        // Who destroys whom (for Vampire Baby and Sword Hunter).
        let victim = |d: &Self, r: CardRef| d.field_card(r).map(|m| (m.owner.unwrap_or(r.player), m.card));
        let mut kills: Vec<(CardRef, (PlayerId, CardId))> = Vec::new();
        // The sigil marks of each monster destroyed, for its destroyer
        // (Apex Predator).
        let mut kill_marks: Vec<(CardRef, Vec<CardId>)> = Vec::new();
        let mut battle_dead: Vec<(PlayerId, i32)> = Vec::new();
        // Kills of monsters in face-up Attack Position (Winged Sage Falcos).
        let mut attack_kills: Vec<(CardRef, (PlayerId, CardId))> = Vec::new();
        // Relinquished: while a monster is equipped to it, the battle damage
        // its controller takes from its battles is dealt to the opponent too.
        let reflect: Vec<PlayerId> = [Some(a_ref), d_ref]
            .into_iter()
            .flatten()
            .filter(|&r| {
                self.own_statics(r).contains(&Static::ReflectBattleDamage)
                    && self.equips_of(r).iter().any(|&(id, _)| self.card(id).is_some_and(|c| c.is_monster()))
            })
            .map(|r| r.player)
            .collect();
        self.by_battle = true;
        // Banisher of the Light: fixed for both monsters before either moves.
        let banishing = self.banishing.replace(self.banisher_active());
        // Lesser Fiend, D.D. Crazy Beast: what they destroy by battle is
        // banished (EFFECT_BATTLE_DESTROY_REDIRECT), fixed before either
        // monster moves, so also when both are destroyed.
        let banisher = |d: &Self, r: CardRef| d.own_statics(r).contains(&Static::BanishBattleKills);
        let a_banish = banisher(self, a_ref);
        let d_banish = d_ref.is_some_and(|d| banisher(self, d));
        // Amazoness Trainee: what it destroys by battle goes under the Deck,
        // fixed the same way.
        let bottomer = |d: &Self, r: CardRef| d.own_statics(r).contains(&Static::BattleKillsToDeckBottom);
        let a_bottom = bottomer(self, a_ref);
        let d_bottom = d_ref.is_some_and(|d| bottomer(self, d));
        let mut destroy = |d: &mut Self, r: CardRef, by: Option<CardRef>, foe: Option<CardRef>, ev: &mut Vec<Event>| {
            if let Some(sub) = d.battle_substitute(r) {
                d.destroy(sub, ev);
                return;
            }
            if let (Some(by), Some(v)) = (by, victim(d, r)) {
                kills.push((by, v));
                kill_marks.push((by, d.field_card(r).map(|m| m.sigil_marks.clone()).unwrap_or_default()));
                if d.field_card(r).is_some_and(|m| m.position == Position::FaceUpAttack) {
                    attack_kills.push((by, v));
                }
            }
            let banish = if r == a_ref { d_banish } else { a_banish };
            d.deck_bottoming = if r == a_ref { d_bottom } else { a_bottom };
            // Dark Ruler Ha Des, Ultimate Obedient Fiend: the effects of the
            // monster destroyed are negated.
            if let Some(by) = by
                && d.kill_negated(by, r)
                && let Some(v) = victim(d, r)
            {
                d.battle_negated.push((v.0, v.1, d.turn));
            }
            let before = d.banishing;
            if banish {
                d.banishing = Some(true);
            }
            // Vampiric Contact: its controller and ATK as it leaves.
            let gone = d.field_card(r).map(|m| (r.player, m.card, d.atk(r).max(0)));
            d.battle_foe = foe;
            d.destroy_monster(r.player, r.idx, ev);
            d.battle_foe = None;
            d.deck_bottoming = false;
            if let Some((p, _, atk)) = gone.filter(|g| d.card_at(r) != Some(g.1)) {
                battle_dead.push((p, atk));
            }
            if banish {
                d.banishing = before;
            }
        };
        self.dcr.killed_defender = outcome.destroy_defender && d_ref.is_some_and(|d| self.field_card(d).is_some_and(|m| !m.position.is_attack()));
        if outcome.destroy_attacker {
            self.dcr.silencing = d_ref.is_some_and(|d| self.silences(d));
            destroy(self, a_ref, d_ref.filter(|_| !outcome.destroy_defender), d_ref, ev);
        }
        if outcome.destroy_defender
            && let Some(d) = d_ref
        {
            self.dcr.silencing = self.field_card(a_ref).is_some_and(|m| Some(m.card) == a_card) && self.silences(a_ref);
            destroy(self, d, (!outcome.destroy_attacker).then_some(a_ref), Some(a_ref), ev);
        }
        self.dcr.silencing = false;
        self.by_battle = false;
        self.banishing = banishing;
        for (by, v) in kills {
            if let Some(m) = self.field_card_mut(by) {
                m.battle_kills.push(v);
                m.total_kills += 1;
            }
        }
        for (by, marks) in kill_marks {
            if let Some(m) = self.field_card_mut(by) {
                m.last_kill_marks = marks;
            }
        }
        for (by, v) in attack_kills {
            if let Some(m) = self.field_card_mut(by) {
                m.attack_kills.push(v);
            }
        }
        // "If this card destroys a monster by battle" (it is still there).
        if outcome.destroy_defender
            && let Some(card) = a_card.filter(|&c| self.card_at(a_ref) == Some(c))
        {
            self.spawn_trigger(a_ref, card, Trigger::DestroysByBattle, None);
            self.spawn_union_trigger(a_ref, Trigger::EquippedDestroysByBattle);
            self.spawn_watchers(Trigger::MonsterDestroysByBattle, a_ref);
        }
        if outcome.destroy_attacker
            && let (Some(d), Some(card)) = (d_ref, d_card)
            && self.card_at(d) == Some(card)
        {
            self.spawn_trigger(d, card, Trigger::DestroysByBattle, None);
            self.spawn_union_trigger(d, Trigger::EquippedDestroysByBattle);
            self.spawn_watchers(Trigger::MonsterDestroysByBattle, d);
        }
        for (to, d) in damage.into_iter().enumerate() {
            if let Some((by, card, mut n)) = d {
                // Susa Soldier: its battle damage is halved.
                if by.player != to
                    && self.card_at(by) == Some(card)
                    && self.own_statics(by).contains(&Static::HalveBattleDamage)
                {
                    n /= 2;
                }
                let before = self.players[to].lp;
                self.battle_damage(by, card, to, n, ev);
                let taken = before - self.players[to].lp;
                if taken > 0 && reflect.contains(&to) {
                    self.change_lp(opponent(to), -taken, ev);
                }
            }
        }
        self.vampiric_contact(&battle_dead, ev);
    }

    /// Vampiric Contact, after the monsters `dead` (controller, ATK) were
    /// destroyed by battle: 500 LP for each of the opponent's, and LP lost
    /// equal to each of its holder's own.
    fn vampiric_contact(&mut self, dead: &[(PlayerId, i32)], ev: &mut Vec<Event>) {
        if dead.is_empty() || self.result.is_some() {
            return;
        }
        for p in 0..2 {
            if !self.statics().iter().any(|(o, _, s)| *o == p && *s == Static::VampiricContact) {
                continue;
            }
            let won = dead.iter().filter(|(c, _)| *c != p).count() as i32;
            let lost: i32 = dead.iter().filter(|(c, _)| *c == p).map(|(_, a)| a).sum();
            if won > 0 {
                self.recover_lp(p, 500 * won, ev);
            }
            if lost > 0 {
                self.lose_lp(p, lost, ev);
            }
        }
    }

    /// The Union equipping the monster at `r` starts its effect for what the
    /// monster did (`trigger_card` is the monster).
    pub(super) fn spawn_union_trigger(&mut self, r: CardRef, trigger: Trigger) {
        if let Some(u) = self.union_of(r)
            && let Some(card) = self.card_at(u)
        {
            self.spawn_trigger(u, card, trigger, Some(r));
        }
    }

    /// Battle damage `by`'s card deals to `to`: its battle-damage effects
    /// (and those of its controller's face-up Spells/Traps) wait to start.
    /// A defending monster in Defense Position deals no battle damage of
    /// its own, but the attacking player still takes it.
    pub(super) fn battle_damage(&mut self, by: CardRef, card: CardId, to: PlayerId, amount: i32, ev: &mut Vec<Event>) {
        let amount = self.adjust_battle_damage(by, to, amount);
        if amount <= 0 || self.no_damage[to] || self.no_damage_turn[to] == Some(self.turn) || self.tlm_no_damage_from(by, card, to) {
            return;
        }
        // Scorching Strikes: half, as effect damage, before any battle
        // damage change (Reversed Remedy leaves it alone).
        if self.statics().iter().any(|(o, _, s)| *o != to && *s == Static::BattleDamageToBurn) {
            self.effect_damage(to, amount / 2, true, false, ev);
            return;
        }
        let amount = self.damage_taken(to, amount, true);
        // Rogue sigil Straw Doll.
        let amount = self.sigb_battle_damage(to, amount);
        // The Dulled Edge and Open Wound curses, after the sigils.
        let amount = self.curse_damage(to, amount, true);
        if amount <= 0 {
            return;
        }
        // Gravekeeper's Vassal: effect damage instead.
        if self.card_at(by) == Some(card) && self.own_statics(by).contains(&Static::BattleDamageAsEffect) {
            self.change_lp(to, -amount, ev);
            return;
        }
        self.change_lp_by(to, -amount, true, ev);
        self.tlm_battle_damage(to, amount);
        self.drain_battle_damage(by, to, amount, ev);
        self.ioc_battle_damage(by, card);
        self.fet_battle_damage(by, card, to);
        let dealer = opponent(to);
        self.last_battle_damage[dealer] = amount;
        self.sigf_note_battle_damage(dealer, amount);
        // The Secret of the Bandit.
        let turn = self.turn;
        let due: Vec<_> = self
            .battle_watches
            .iter()
            .filter(|w| w.0 == turn && w.1 == dealer && w.2 == by && w.3 == card)
            .cloned()
            .collect();
        for (_, user, _, _, source, then) in due {
            let mut ctx = Ctx::new(user, source, None);
            self.run_ops(&then, &mut ctx, ev);
        }
        if by.player != dealer {
            return;
        }
        if self.attack_position(by) {
            self.spawn_trigger(by, card, Trigger::BattleDamage, None);
            if self.attack == Some((by, AttackTarget::Direct)) {
                self.spawn_trigger(by, card, Trigger::DirectDamage, None);
                self.happen(EventKind::DirectBattleDamage, dealer, Some(by));
            }
            self.spawn_union_trigger(by, Trigger::EquippedBattleDamage);
        }
        for z in 0..SPELL_TRAP_ZONES {
            let r = CardRef::spell_trap(dealer, z);
            if let Some(st) = self.field_card(r).filter(|s| s.position.is_face_up()) {
                let c = st.card;
                // Poison Fangs, Spiral Spear Strike: the monster is the
                // trigger card.
                self.spawn_trigger(r, c, Trigger::BattleDamage, Some(by));
            }
        }
    }
}
