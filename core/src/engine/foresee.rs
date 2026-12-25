//! What would happen, for the AI: a battle, a monster's stats once it is
//! played, an effect's destruction. Each is worked out by the rules
//! themselves (on a copy where something must change first), so sigils and
//! curses count without the AI knowing any of them.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// The ATK and DEF the monster card `id` would have as `p`'s face-up
    /// Attack Position monster. With no sigils, the printed ones.
    pub(crate) fn stats_if_played(&self, p: PlayerId, id: CardId) -> (i32, i32) {
        let Some(c) = self.card(id).filter(|c| c.is_monster()) else { return (0, 0) };
        if self.no_sigils() {
            return (c.atk, c.def);
        }
        let mut d = self.clone();
        // With no zone free, in place of one it would be Tributed for.
        let zone = d.players[p].monsters.iter().position(Option::is_none).unwrap_or(0);
        d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, d.turn));
        let r = CardRef::monster(p, zone);
        (d.atk(r), d.def(r))
    }

    /// The Equip Cards in `p`'s hand they could equip to the monster card
    /// `id` once it is their face-up monster.
    pub(crate) fn equips_if_played(&self, p: PlayerId, id: CardId) -> Vec<CardId> {
        let is_equip = |c: CardId| self.card(c).is_some_and(|c| c.effects.iter().any(|e| e.is_equip()));
        if !self.players[p].hand.iter().any(|&c| is_equip(c)) {
            return Vec::new();
        }
        let mut d = self.clone();
        let zone = d.players[p].monsters.iter().position(Option::is_none).unwrap_or(0);
        d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, d.turn));
        let to = CardRef::monster(p, zone);
        d.activations(p, None)
            .into_iter()
            .filter_map(|a| match a {
                Action::Activate { source, targets } if source.loc == Location::Hand && targets.contains(&to) => d.card_at(source),
                _ => None,
            })
            .filter(|&c| is_equip(c))
            .collect()
    }

    /// What damage calculation would do if `attacker` attacked `target` now.
    pub(crate) fn attack_outcome(&self, attacker: CardRef, target: AttackTarget) -> Option<BattleOutcome> {
        let mut d = self.clone();
        d.attack = Some((attacker, target, d.tracked(attacker)?));
        d.attack_on_own = false;
        d.in_damage_calc = true;
        if let AttackTarget::Monster(z) = target {
            d.attacked_loses_atk(attacker, CardRef::monster(opponent(attacker.player), z));
        }
        d.battle_outcome()
    }

    /// The battle damage `n` that `p` would take from the monster at `src`,
    /// as sigils and curses change it.
    pub(crate) fn damage_felt(&self, p: PlayerId, src: CardRef, n: i32) -> i32 {
        self.changed_battle_damage(p, src, n, &[src]).0
    }

    /// The face-up monster at `r` isn't destroyed by battle now.
    pub(crate) fn stands_in_battle(&self, r: CardRef) -> bool {
        self.battle_proof(r) || self.battle_proof_turn.contains(&(r.player, self.turn)) || self.sigil_rule(rule::BATTLE_PROOF, r)
    }

    /// The face-up monster at `r` isn't destroyed by the effect of `p`'s
    /// card `id`.
    pub(crate) fn survives_effect(&self, r: CardRef, p: PlayerId, id: CardId) -> bool {
        self.unaffected(r)
            || self.spell_trap_immune(r, p, id)
            || self.sealed(r)
            || self.card(id).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap)) && self.opponents_sigil_rule(rule::OPPONENT_SPELL_TRAP_PROOF, r, p)
            || self.rule_on(rule::EFFECT_DESTROY_PROOF, r)
            || self.sigil_rule(rule::EFFECT_DESTROY_PROOF, r)
            || self.turn_rule(rule::EFFECT_DESTROY_PROOF, r)
            || self.live_rules(rule::OPPONENT_EFFECT_PROOF).iter().any(|&(at, pred)| at.player != p && self.script_pred_on(at, pred, r))
            || self.card(id).is_some_and(|c| c.kind == CardKind::Spell) && self.spell_immune_from(r, p)
    }

    /// The monster in the hand at `r` is Normal Summoned with no Tributes,
    /// as a card or sigil makes it (Shadow of Anubis's Level 4).
    pub(crate) fn needs_no_tributes(&self, r: CardRef) -> bool {
        self.level_of(r) <= 4 || self.usual_tributes(r) == 0 || self.sigil_rule(rule::NO_TRIBUTES_FOR, r)
    }

    /// The id in the sigil list of the sigil or curse whose card is `id`,
    /// less its version (`+`, `@`).
    pub(crate) fn sigil_name(&self, id: CardId) -> Option<&str> {
        let n = id.checked_sub(SIGIL_ID_BASE)? as usize;
        self.cfg.sigils.iter().flatten().nth(n).map(|s| s.id.trim_end_matches(['+', '@']))
    }

    /// The sigils and curses of this Duel, in order.
    pub(crate) fn sigil_list(&self) -> impl Iterator<Item = &str> {
        self.cfg.sigils.iter().flatten().map(|s| s.id.as_str())
    }
}
