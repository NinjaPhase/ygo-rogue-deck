//! Last Turn: what it sets up after its resolution (rule `last-turn`).
//! Once its chain and what that set off are done, the turn player Special
//! Summons 1 monster from their Deck in face-up Attack Position; then a
//! Battle Phase of its own, in the middle of the phase the duel is in,
//! where that monster attacks the monster the card's player kept (and only
//! those two battle, for no battle damage); then the duel goes on where
//! it was. At the End Phase of the turn, once the duel is open there, the
//! player who alone controls a monster wins; otherwise it is a draw.

use super::*;

impl Duel {
    /// The next step of Last Turn, at a moment the duel is open (no chain,
    /// no attack, nothing to answer): whether something happened.
    pub(super) fn last_turn_step(&mut self, ev: &mut Vec<Event>) -> bool {
        let Some(lt) = self.last_turn.as_ref() else { return false };
        if lt.turn != self.turn {
            self.last_turn = None;
            return false;
        }
        match lt.stage {
            LastTurnStage::Summon => self.last_turn_summon(),
            LastTurnStage::Picking => false,
            LastTurnStage::Battle => self.last_turn_battle_start(ev),
            LastTurnStage::InBattle => {
                // The turn player attacks again if they can (a monster that
                // attacks twice), or ends it.
                if !self.last_turn_attacks().is_empty() {
                    return false;
                }
                self.last_turn_battle_end(ev);
                true
            }
            LastTurnStage::Check => {
                if self.phase != Phase::End {
                    return false;
                }
                let alone: Vec<PlayerId> = (0..2).filter(|&p| self.players[p].monsters.iter().any(Option::is_some)).collect();
                self.last_turn = None;
                let result = match alone.as_slice() {
                    [p] => DuelResult::Win { winner: *p, reason: WinReason::CardEffect },
                    _ => DuelResult::Draw,
                };
                self.finish(result, ev);
                true
            }
        }
    }

    /// The monsters of the turn player's Deck they can Special Summon for
    /// Last Turn: ones that could be Normal Summoned or Set (no Ritual or
    /// Special-Summon-only monster, no Spirit), with a free zone.
    fn last_turn_options(&self) -> Vec<CardRef> {
        let tp = self.turn_player;
        let by = self.last_turn.as_ref().map_or(0, |l| l.card);
        if self.players[tp].free_monster_zone().is_none() || self.special_locked(tp, by) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, &id) in self.players[tp].deck.iter().enumerate() {
            let Some(c) = self.card(id) else { continue };
            if !c.is_monster() || c.is_extra_deck() || c.subtypes.contains(&Subtype::Ritual) || self.special_only(id) {
                continue;
            }
            if self.summon_rule(id, crate::script::op::summon_rule::NO_SPECIAL_SUMMON).is_some() || self.summon_banned(tp, id) {
                continue;
            }
            out.push(CardRef::new(tp, Location::Deck, i));
        }
        out
    }

    /// The turn player picks the monster to Special Summon (none to pick:
    /// on to the battle, which won't be).
    fn last_turn_summon(&mut self) -> bool {
        let options = self.last_turn_options();
        let lt = self.last_turn.as_mut().expect("checked");
        if options.is_empty() {
            lt.stage = LastTurnStage::Battle;
            return true;
        }
        lt.stage = LastTurnStage::Picking;
        let card = lt.card;
        self.picking = Some(Picking {
            player: self.turn_player,
            card,
            prompt: "Special Summon 1 monster from your Deck in Attack Position (\"Last Turn\")".into(),
            good: true,
            shown: true,
            options,
            min: 1,
            max: 1,
            hand_limit: false,
            picked: Vec::new(),
            ordered: false,
            ritual: None,
            sum_exact: false,
            attack: None,
        });
        true
    }

    /// Whether the pick under way is Last Turn's.
    pub(super) fn last_turn_picking(&self) -> bool {
        self.picking.is_some() && self.last_turn.as_ref().is_some_and(|l| l.stage == LastTurnStage::Picking)
    }

    /// The monster picked: Special Summoned face-up in Attack Position, the
    /// Deck shuffled.
    pub(super) fn last_turn_picked(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        self.picking = None;
        let tp = self.turn_player;
        let by = self.last_turn.as_ref().map_or(0, |l| l.card);
        let zone = self.vm_special_summon(tp, r, Position::FaceUpAttack, false, by, false, ev);
        self.shuffle_deck(tp);
        let summoned = zone.and_then(|z| self.tracked(CardRef::monster(tp, z)));
        if let Some(lt) = self.last_turn.as_mut() {
            lt.summoned = summoned;
            lt.stage = LastTurnStage::Battle;
        }
    }

    /// The monster summoned for Last Turn and the one its player kept,
    /// where they are now, if both are still there on their sides.
    fn last_turn_pair(&self) -> Option<(CardRef, CardRef)> {
        let lt = self.last_turn.as_ref()?;
        let a = self.find(lt.summoned?).filter(|r| r.loc == Location::Monster && r.player == self.turn_player)?;
        let d = self.find(lt.kept?).filter(|r| r.loc == Location::Monster && r.player == lt.player)?;
        Some((a, d))
    }

    /// The attacks the turn player can declare in Last Turn's Battle Phase:
    /// its monster on the one kept, while it may still attack.
    pub(super) fn last_turn_attacks(&self) -> Vec<Action> {
        let Some((a, d)) = self.last_turn_pair() else { return Vec::new() };
        if !self.may_attack(a) || !self.attack_targets(a.idx).contains(&AttackTarget::Monster(d.idx)) {
            return Vec::new();
        }
        vec![Action::Attack { attacker: a.idx, target: AttackTarget::Monster(d.idx) }]
    }

    /// Whether Last Turn's own Battle Phase is under way.
    pub(super) fn in_last_turn_battle(&self) -> bool {
        self.last_turn.as_ref().is_some_and(|l| l.stage == LastTurnStage::InBattle)
    }

    /// Last Turn's Battle Phase starts, and the monster summoned attacks
    /// the one kept. With either gone, or no Battle Phase allowed this turn,
    /// there is none.
    fn last_turn_battle_start(&mut self, ev: &mut Vec<Event>) -> bool {
        let tp = self.turn_player;
        let pair = self.last_turn_pair().filter(|_| !self.battle_phase_banned(tp));
        let Some((a, d)) = pair else {
            if let Some(lt) = self.last_turn.as_mut() {
                lt.stage = LastTurnStage::Check;
            }
            return true;
        };
        // What the turn's own Battle Phase keeps: the attacks made so far.
        let saved: Vec<(Uid, u8, bool, Vec<Option<u32>>)> = self
            .players
            .iter()
            .flat_map(|p| p.monsters.iter().flatten())
            .map(|m| (m.uid, m.attacks_this_turn, m.attacked_this_turn, m.attacked_targets.clone()))
            .collect();
        let back_to = self.phase;
        let (battle_ended, bp_attacker) = (self.battle_ended, self.bp_attacker);
        if let Some(lt) = self.last_turn.as_mut() {
            lt.stage = LastTurnStage::InBattle;
            lt.saved = saved;
            lt.back_to = back_to;
            lt.battle_ended = battle_ended;
            lt.bp_attacker = bp_attacker;
        }
        self.battle_ended = None;
        self.bp_attacker = None;
        self.phase = Phase::Battle;
        ev.push(Event::PhaseChanged { player: tp, phase: Phase::Battle });
        if !self.last_turn_attacks().is_empty() {
            self.declare_attack_on(a.idx, AttackTarget::Monster(d.idx), ev);
        }
        true
    }

    /// Last Turn's Battle Phase ends: its End Step as any Battle Phase's,
    /// then back to the phase it interrupted, the turn's attacks as they
    /// were (the monster summoned for it, with none).
    pub(super) fn last_turn_battle_end(&mut self, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let Some(lt) = self.last_turn.as_mut() else { return };
        lt.stage = LastTurnStage::Check;
        let saved = std::mem::take(&mut lt.saved);
        let (back_to, battle_ended, bp_attacker) = (lt.back_to, lt.battle_ended, lt.bp_attacker);
        self.leave_battle_phase(tp, ev);
        ev.push(Event::BattlePhaseEnded { player: tp });
        for m in self.players.iter_mut().flat_map(|p| p.monsters.iter_mut().flatten()) {
            match saved.iter().find(|s| s.0 == m.uid) {
                Some((_, n, attacked, targets)) => {
                    m.attacks_this_turn = *n;
                    m.attacked_this_turn = *attacked;
                    m.attacked_targets = targets.clone();
                }
                None => {
                    m.attacks_this_turn = 0;
                    m.attacked_this_turn = false;
                    m.attacked_targets.clear();
                }
            }
        }
        self.battle_ended = battle_ended;
        self.bp_attacker = bp_attacker;
        self.phase = back_to;
        ev.push(Event::PhaseChanged { player: tp, phase: back_to });
    }
}
