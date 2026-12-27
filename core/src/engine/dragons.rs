//! The Dragon groups of Spirit Mode (`docs/spirit/sigils/12_dragons.md`):
//! Breath, Backdraft, and the zones they close (rules `breath-...`,
//! `backdraft-...`, CARD_INTERPRETATIONS.md section 14).

use super::ctx::Ctx;
use super::types::Picking;
use super::*;
use crate::script::op::{event, players_rule};

/// A zone no card can be placed in until some turns end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ClosedZone {
    player: PlayerId,
    /// Main Monster Zone or Spell & Trap Zone.
    monster: bool,
    zone: usize,
    /// Whose turns are counted, and how many of them must still end.
    turns_of: PlayerId,
    left: u8,
}

/// What a monster did in its controller's last turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OwnTurn {
    pub player: PlayerId,
    pub attacked: bool,
    pub breathed: bool,
}

/// A Main Monster Zone in the number `burnt` has for the zones of monsters
/// destroyed together (`News::amount`).
fn zone_bit(r: CardRef) -> i32 {
    1 << (r.player * MONSTER_ZONES + r.idx)
}

impl Duel {
    fn faces_up(&self, p: PlayerId) -> impl Iterator<Item = CardRef> + '_ {
        (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
    }

    pub(super) fn is_dragon(&self, r: CardRef) -> bool {
        self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("dragon"))
    }

    /// A Dragon or focus monster of `p`'s, face-up on their field.
    pub(super) fn dragon_or_focus(&self, r: CardRef, p: PlayerId) -> bool {
        r.loc == Location::Monster && r.player == p && self.field_card(r).is_some_and(|m| m.position.is_face_up()) && (self.is_dragon(r) || self.is_focus(r, p))
    }

    // ---- Breath ----

    /// The ATK the monster at `r` breathes with: doubled if it rested in
    /// its controller's last turn (Held Breath).
    fn breath_atk(&self, r: CardRef) -> i32 {
        if r.loc == Location::Hand {
            return self.base_atk(r).max(0);
        }
        let rested = self.field_card(r).and_then(|m| m.last_turn).is_some_and(|l| l.player == r.player && !l.attacked && !l.breathed);
        let held = rested && self.is_dragon(r) && self.has_players_rule(r.player, players_rule::RESTED_BREATHE_DOUBLE);
        self.atk(r) * if held { 2 } else { 1 }
    }

    /// Second Wind's one monster this turn can still be `r`.
    fn second_wind(&self, r: CardRef) -> bool {
        self.is_dragon(r)
            && self.has_players_rule(r.player, players_rule::ONE_BREATHER_ATTACKS)
            && self.lasting.sigils.second_wind[r.player].is_none_or(|(turn, uid)| turn != self.turn || self.field_card(r).is_some_and(|m| m.uid == uid))
    }

    /// The monster at `r` breathed this turn and attacks (or the other way
    /// round): Second Wind's for the turn.
    pub(super) fn use_second_wind(&mut self, r: CardRef) {
        let (turn, uid) = (self.turn, self.field_card(r).map(|m| m.uid));
        if let Some(uid) = uid {
            self.lasting.sigils.second_wind[r.player] = Some((turn, uid));
        }
    }

    /// The monster at `r` breathed this turn, and nothing lets it attack.
    pub(super) fn out_of_breath(&self, r: CardRef) -> bool {
        self.breathed(r) && !self.second_wind(r)
    }

    pub(super) fn breathed(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| m.breathed_turn == Some(self.turn))
    }

    /// Whether the monster at `r` can breathe now: not after an attack or
    /// Spelleater's effect this turn, unless a sigil says so.
    fn can_breathe(&self, r: CardRef, p: PlayerId) -> bool {
        let Some(m) = self.field_card(r) else { return false };
        self.dragon_or_focus(r, p)
            && m.breathed_turn != Some(self.turn)
            && (!m.attacked_this_turn || self.second_wind(r))
            && (m.spell_breathed_turn != Some(self.turn) || self.has_players_rule(p, players_rule::BREATHES_AFTER_SPELL))
    }

    /// The monsters of `p` that could be (one of) those breathing at
    /// `targets`, at the group's `rank`: none if they can't be burnt.
    pub(super) fn breathers(&self, targets: &[CardRef], p: PlayerId, rank: u32) -> Vec<CardRef> {
        if targets.is_empty() || targets.len() > 1 && rank < 3 {
            return Vec::new();
        }
        self.breathers_left(targets, p, rank, &[])
    }

    /// ... once those of `with` breathe too.
    fn breathers_left(&self, targets: &[CardRef], p: PlayerId, rank: u32, with: &[CardRef]) -> Vec<CardRef> {
        let need: i32 = targets.iter().map(|&t| self.def(t)).sum::<i32>() - with.iter().map(|&r| self.breath_atk(r)).sum::<i32>();
        // Second Wind is one monster's: one that attacked is enough.
        let attacked = |r: &CardRef| self.field_card(*r).is_some_and(|m| m.attacked_this_turn);
        let winded = with.iter().any(attacked);
        let all: Vec<CardRef> = self.faces_up(p).filter(|&r| self.can_breathe(r, p)).chain(self.hand_breathers(p)).filter(|r| !with.contains(r) && !(winded && attacked(r))).collect();
        if rank < 2 {
            return all.into_iter().filter(|&r| self.breath_atk(r) >= need).collect();
        }
        // The most the others can add, with one that attacked at most.
        let most = |but: CardRef| -> i32 {
            let others = || all.iter().filter(move |&&r| r != but);
            let fresh: i32 = others().filter(|r| !attacked(r)).map(|&r| self.breath_atk(r)).sum();
            let tired = if attacked(&but) { 0 } else { others().filter(|r| attacked(r)).map(|&r| self.breath_atk(r)).max().unwrap_or(0) };
            fresh + tired
        };
        all.iter().copied().filter(|&r| self.breath_atk(r) + most(r) >= need).collect()
    }

    /// Breath: the monsters that breathe at `targets`, picked one by one
    /// till their ATK is enough. `None`: it waits for a pick.
    pub(super) fn breathe(&mut self, targets: &[CardRef], rank: u32, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<CardRef>> {
        let p = ctx.me;
        let still: Vec<CardRef> = targets.iter().copied().filter(|&t| t.loc == Location::Monster && t.player != p && self.field_card(t).is_some_and(|m| m.position.is_face_up())).collect();
        if still.is_empty() || still.len() > 1 && rank < 3 {
            return Some(Vec::new());
        }
        let need: i32 = still.iter().map(|&t| self.def(t)).sum();
        let have: i32 = ctx.picked.iter().map(|&r| self.breath_atk(r)).sum();
        if ctx.picked.is_empty() || have < need {
            let options = self.breathers_left(&still, p, rank, &ctx.picked);
            if options.is_empty() {
                return Some(Vec::new());
            }
            let prompt = if rank < 2 { "Choose the monster that breathes".to_string() } else { format!("Choose the monsters that breathe (ATK {have} of {need})") };
            self.picking = Some(Picking { good: true, ..Picking::new(p, ctx.card, prompt, options, 1, 1) });
            return None;
        }
        let turn = self.turn;
        for r in std::mem::take(&mut ctx.picked) {
            if r.loc == Location::Hand {
                self.cage(r, ev);
                continue;
            }
            if self.field_card(r).is_some_and(|m| m.attacked_this_turn) {
                self.use_second_wind(r);
            }
            if let Some(m) = self.field_card_mut(r) {
                m.breathed_turn = Some(turn);
            }
        }
        Some(still)
    }

    // ---- What a group's effect or a Dragon destroyed, and what was behind ----

    /// The monsters at `at` were just destroyed together by an effect of a
    /// group of `p`'s (Backdraft, Scorch Mark).
    pub(super) fn group_burnt(&mut self, p: PlayerId, at: &[CardRef]) {
        let zones = at.iter().filter(|r| r.loc == Location::Monster).fold(0, |n, &r| n | zone_bit(r));
        if zones != 0 {
            self.sigils_hear(event::MONSTER_BURNT, p, 1, None, News::amount(zones));
        }
    }

    /// What answers the monster at `killer` destroying the one at `r` by
    /// battle, if it is a Dragon or focus monster.
    pub(super) fn battle_burnt(&self, killer: CardRef, r: CardRef) -> Vec<Todo> {
        if !self.dragon_or_focus(killer, killer.player) {
            return Vec::new();
        }
        self.sigils_answering(event::MONSTER_BURNT, killer.player, 0, None, News::amount(zone_bit(r)))
    }

    /// For each Main Monster Zone of `zones`, the Spell & Trap Cards behind
    /// it, and at Rank II beside those.
    fn behind(&self, zones: i32, rank: u32) -> Vec<(CardRef, Vec<CardRef>)> {
        let reach = usize::from(rank >= 2);
        (0..2 * MONSTER_ZONES)
            .filter(|k| zones & (1 << k) != 0)
            .map(|k| CardRef::monster(k / MONSTER_ZONES, k % MONSTER_ZONES))
            .map(|m| {
                let near = (m.idx.saturating_sub(reach)..=(m.idx + reach).min(SPELL_TRAP_ZONES - 1)).map(|z| CardRef::spell_trap(m.player, z));
                (m, near.filter(|&r| self.field_card(r).is_some()).collect::<Vec<_>>())
            })
            .filter(|(_, cards)| !cards.is_empty())
            .collect()
    }

    pub(super) fn all_behind(&self, zones: i32, rank: u32) -> Vec<CardRef> {
        self.behind(zones, rank).into_iter().flat_map(|(_, c)| c).collect()
    }

    /// Backdraft: the cards behind one of the monsters destroyed, whichever
    /// its player says. `None`: it waits for the answer.
    pub(super) fn burnt_column(&mut self, rank: u32, ctx: &mut Ctx) -> Option<Vec<CardRef>> {
        let mut all = self.behind(ctx.news.amount, rank);
        if all.len() <= 1 {
            return Some(all.pop().map(|(_, c)| c).unwrap_or_default());
        }
        let value = |m: CardRef| (m.player * MONSTER_ZONES + m.idx) as u16;
        if let Some(chosen) = ctx.declared.pop() {
            return Some(all.into_iter().find(|&(m, _)| value(m) == chosen).map(|(_, c)| c).unwrap_or_default());
        }
        let labels = all.iter().map(|&(m, _)| format!("Behind {} Monster Zone {}", if m.player == ctx.me { "your" } else { "your opponent's" }, m.idx + 1)).collect();
        let values = all.iter().map(|&(m, _)| value(m)).collect();
        self.declaring = Some((ctx.me, ctx.card, DeclareKind::Option, labels, values));
        None
    }

    // ---- Zones that can't be used for a while ----

    /// Close these zones till the end of the next turn of `by`'s opponent:
    /// the one after this if it is that player's now.
    pub(super) fn close_zones(&mut self, zones: &[CardRef], by: PlayerId) {
        let turns_of = opponent(by);
        let left = if self.turn_player == turns_of { 2 } else { 1 };
        for r in zones.iter().filter(|r| matches!(r.loc, Location::Monster | Location::SpellTrap)) {
            self.lasting.sigils.closed.push(ClosedZone { player: r.player, monster: r.loc == Location::Monster, zone: r.idx, turns_of, left });
        }
        self.sync_locks();
    }

    /// The Main Monster Zones of [`Self::burnt_column`]'s number.
    pub(super) fn zones_of(zones: i32) -> Vec<CardRef> {
        (0..2 * MONSTER_ZONES).filter(|k| zones & (1 << k) != 0).map(|k| CardRef::monster(k / MONSTER_ZONES, k % MONSTER_ZONES)).collect()
    }

    /// The zones of `p`'s closed that way: Main Monster Zones, then Spell &
    /// Trap Zones, a bit each.
    pub fn closed_zones(&self, p: PlayerId) -> [u8; 2] {
        let of = |monster: bool| self.lasting.sigils.closed.iter().filter(|c| c.player == p && c.monster == monster).fold(0, |n, c| n | 1 << c.zone);
        [of(true), of(false)]
    }

    /// Every zone of `p`'s that is closed and shown so: Main Monster Zones,
    /// then Spell & Trap Zones, a bit each (Narrow Gate, and the groups').
    pub fn shut_zones(&self, p: PlayerId) -> [u8; 2] {
        let closed = self.closed_zones(p);
        let gate = self.lasting.sigils.gate;
        closed.map(|z| z | gate)
    }

    /// Narrow Gate has closed both players' outer zones.
    pub fn narrow_gate(&self) -> bool {
        self.lasting.sigils.gate != 0
    }

    /// The turn of `tp` ends: what it did, and the zones closed till then.
    pub(super) fn dragons_end_turn(&mut self, tp: PlayerId) {
        let turn = self.turn;
        for m in self.players[tp].monsters.iter_mut().flatten() {
            m.last_turn = Some(OwnTurn { player: tp, attacked: m.attacked_this_turn, breathed: m.breathed_turn == Some(turn) });
        }
        let closed = &mut self.lasting.sigils.closed;
        for c in closed.iter_mut().filter(|c| c.turns_of == tp) {
            c.left -= 1;
        }
        closed.retain(|c| c.left > 0);
        self.sync_locks();
    }

    // ---- Crosswind ----

    /// The card at `r` goes to another free Spell & Trap Zone of its
    /// controller's, the one `me` says. `false`: it waits for the answer.
    pub(super) fn move_to_zone(&mut self, r: CardRef, ctx: &mut Ctx) -> bool {
        if r.loc != Location::SpellTrap || self.field_card(r).is_none() {
            return true;
        }
        let pl = &self.players[r.player];
        let free: Vec<u16> = (0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_none() && pl.spell_traps_locked & (1 << z) == 0).map(|z| z as u16).collect();
        if free.is_empty() {
            return true;
        }
        let Some(to) = ctx.declared.pop().filter(|z| free.contains(z)) else {
            let labels = free.iter().map(|z| format!("Spell & Trap Zone {}", z + 1)).collect();
            self.declaring = Some((ctx.me, ctx.card, DeclareKind::Option, labels, free));
            return false;
        };
        let card = self.players[r.player].spell_traps[r.idx].take();
        self.players[r.player].spell_traps[to as usize] = card;
        true
    }
}
