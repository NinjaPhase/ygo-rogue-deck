//! What the AI may look at while it decides.
//!
//! A [`View`] is the duel as one player sees it: their own cards, and the
//! public ones. The [`Duel`] itself is private to this module, so neither
//! general play nor a card's behaviour can peek at a face-down card, a
//! hidden hand or a Deck by accident.
//!
//! - this file: the facts
//! - [`value`]: what cards are worth (WindBot's `AIUtil` and Classic2004's
//!   scores)
//! - [`battle`]: attacks, and the damage still to come this turn
//! - [`ahead`]: what the board would be after an activation

mod ahead;
mod battle;
mod value;

pub use ahead::DUEL;
pub use battle::{Battle, Hit};

use std::cell::RefCell;
use std::collections::HashMap;

use crate::CardId;
use crate::action::Action;
use crate::card::{CardData, CardKind};
use crate::engine::{Duel, PromptKind, opponent};
use crate::phase::Phase;
use crate::state::{CardRef, Location, PlayerId, Position};

use super::rules::equips;
use super::tables::AiTables;

/// One decision's view: who is deciding, and their numbers.
pub struct View<'a> {
    duel: &'a Duel,
    pub me: PlayerId,
    pub op: PlayerId,
    pub t: &'a AiTables,
    /// What monsters would have on our field, once asked.
    played: RefCell<HashMap<CardId, (i32, i32)>>,
    /// The ATK our equips would give them, once asked.
    equipped: RefCell<HashMap<CardId, i32>>,
}

/// An activation on the chain, as both players see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub player: PlayerId,
    pub card: CardId,
    pub source: CardRef,
    pub targets: Vec<CardRef>,
    pub negated: bool,
}

impl<'a> View<'a> {
    pub fn new(duel: &'a Duel, t: &'a AiTables) -> Self {
        Self::of(duel, duel.prompt().player, t)
    }

    /// The duel as `me` sees it, whoever is to act.
    fn of(duel: &'a Duel, me: PlayerId, t: &'a AiTables) -> Self {
        Self { duel, me, op: opponent(me), t, played: RefCell::default(), equipped: RefCell::default() }
    }

    // -------------------------------------------------------- the duel

    pub fn prompt(&self) -> PromptKind {
        self.duel.prompt().kind
    }

    pub fn phase(&self) -> Phase {
        self.duel.phase
    }

    pub fn our_turn(&self) -> bool {
        self.duel.turn_player == self.me
    }

    pub fn lp(&self, p: PlayerId) -> i32 {
        self.duel.players[p].lp
    }

    pub fn my_lp(&self) -> i32 {
        self.lp(self.me)
    }

    pub fn their_lp(&self) -> i32 {
        self.lp(self.op)
    }

    /// The chain, first link first.
    pub fn chain(&self) -> Vec<Link> {
        let link = |l: &crate::engine::Link| Link {
            player: l.player,
            card: l.card,
            source: l.source,
            targets: l.targets.iter().map(|(r, ..)| *r).collect(),
            negated: l.negated,
        };
        self.duel.chain().iter().map(link).collect()
    }

    /// The last link of the chain, if it is the opponent's.
    pub fn their_last_link(&self) -> Option<Link> {
        self.chain().pop().filter(|l| l.player == self.op)
    }

    /// The monster whose summon the open window (or its chain) answers.
    pub fn answering_summon(&self) -> Option<CardRef> {
        self.duel.answering_summon()
    }

    /// The Spell/Trap at `r` goes to the GY once its link resolves.
    pub fn leaves_after_resolving(&self, r: CardRef) -> bool {
        self.duel.leaves_after_resolving(r)
    }

    /// Whether the pick waiting is good for us (a summon, not a discard).
    pub fn pick_is_good(&self) -> bool {
        self.duel.pick_prompt().is_some_and(|(_, good)| good)
    }

    // ------------------------------------------------------- the cards

    /// A card's printed data.
    pub fn card(&self, id: CardId) -> Option<&'a CardData> {
        self.duel.card(id)
    }

    /// The ATK and DEF the monster `id` would have on our field, face-up:
    /// with what sigils and curses (and Field Spells, if there are any) do.
    pub fn played(&self, id: CardId) -> (i32, i32) {
        *self.played.borrow_mut().entry(id).or_insert_with(|| self.duel.stats_if_played(self.me, id))
    }

    /// The monster in our hand at `i` is Normal Summoned with no Tributes.
    pub fn no_tributes(&self, i: usize) -> bool {
        self.duel.needs_no_tributes(crate::action::summon_ref(self.me, i))
    }

    /// The monster a Normal Summon or Set with this `hand_idx` plays: in our
    /// hand, or our GY (Skull Servant).
    pub fn summoned(&self, hand_idx: usize) -> Option<CardId> {
        self.duel.card_at(crate::action::summon_ref(self.me, hand_idx))
    }

    /// Its Level in our hand now.
    pub fn hand_level(&self, i: usize) -> i32 {
        self.duel.level_of(CardRef::hand(self.me, i)).into()
    }

    /// Whether a sigil or curse is in the duel.
    pub fn has_sigils(&self) -> bool {
        self.duel.sigil_list().next().is_some()
    }

    /// The sigil asking for the pick waiting.
    pub fn asking_sigil(&self) -> Option<&'a str> {
        self.duel.sigil_name(self.duel.pick_card()?)
    }

    pub fn is_monster(&self, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.is_monster())
    }

    pub fn is_kind(&self, id: CardId, kind: CardKind) -> bool {
        self.card(id).is_some_and(|c| c.kind == kind)
    }

    /// The card `a` activates.
    pub fn source_id(&self, a: &Action) -> Option<CardId> {
        match a {
            Action::Activate { source, .. } => self.duel.card_at(*source),
            _ => None,
        }
    }

    /// The card whose behaviour decides on `a`. Not a monster activated from
    /// our hand: that Special Summons it (Black Luster Soldier, Chaos
    /// Sorcerer), and a behaviour only knows its effect on the field.
    pub fn plays(&self, a: &Action) -> Option<CardId> {
        let Action::Activate { source, .. } = a else { return None };
        self.source_id(a).filter(|&id| !(source.loc == Location::Hand && self.is_monster(id)))
    }

    pub fn hand(&self) -> &'a [CardId] {
        &self.duel.players[self.me].hand
    }

    pub fn their_hand_len(&self) -> usize {
        self.duel.players[self.op].hand.len()
    }

    pub fn their_hand_shown(&self) -> bool {
        self.duel.players[self.op].hand_shown
    }

    /// The cards left in our Deck (what they are, not their order).
    pub fn my_deck(&self) -> &'a [CardId] {
        &self.duel.players[self.me].deck
    }

    pub fn deck_len(&self, p: PlayerId) -> usize {
        self.duel.players[p].deck.len()
    }

    pub fn grave(&self, p: PlayerId) -> &'a [CardId] {
        &self.duel.players[p].graveyard
    }

    /// The Field Spells face-up on either side.
    pub fn field_spells(&self) -> Vec<&'a CardData> {
        [self.me, self.op]
            .into_iter()
            .filter_map(|p| self.duel.players[p].field_zone.as_ref())
            .filter(|f| f.position.is_face_up())
            .filter_map(|f| self.duel.card(f.card))
            .collect()
    }

    /// The opponent's card at `r` is one we can't see.
    fn hidden(&self, r: CardRef) -> bool {
        if r.player == self.me {
            return false;
        }
        match r.loc {
            Location::Monster | Location::SpellTrap | Location::FieldZone => !self.face_up(r),
            Location::Hand => !self.duel.hand_revealed(r.player),
            // Only while an effect lets us choose from it.
            Location::Deck | Location::Extra => !self.duel.pick_options().contains(&r),
            _ => false,
        }
    }

    /// The card at `r`, if we may know it.
    pub fn known(&self, r: CardRef) -> Option<&'a CardData> {
        if self.hidden(r) {
            return None;
        }
        self.duel.card_at(r).and_then(|id| self.duel.card(id))
    }

    pub fn id_at(&self, r: CardRef) -> Option<CardId> {
        self.known(r).map(|c| c.id)
    }

    pub fn face_up(&self, r: CardRef) -> bool {
        self.duel.field_card(r).is_some_and(|m| m.position.is_face_up())
    }

    pub fn position(&self, r: CardRef) -> Option<Position> {
        self.duel.field_card(r).map(|m| m.position)
    }

    pub fn is_attack(&self, r: CardRef) -> bool {
        self.position(r).is_some_and(|p| p.is_attack())
    }

    /// `p`'s occupied monster zones.
    pub fn monsters(&self, p: PlayerId) -> Vec<CardRef> {
        (0..self.duel.players[p].monsters.len())
            .map(|z| CardRef::monster(p, z))
            .filter(|&r| self.duel.field_card(r).is_some())
            .collect()
    }

    /// `p`'s occupied Spell/Trap Zones and Field Zone.
    pub fn spells(&self, p: PlayerId) -> Vec<CardRef> {
        (0..self.duel.players[p].spell_traps.len())
            .map(|z| CardRef::spell_trap(p, z))
            .chain(std::iter::once(CardRef::field_zone(p)))
            .filter(|&r| self.duel.field_card(r).is_some())
            .collect()
    }

    /// Spell/Trap Zones in use, without the Field Zone.
    pub fn spell_count_without_field(&self, p: PlayerId) -> usize {
        self.spells(p).iter().filter(|r| r.loc == Location::SpellTrap).count()
    }

    pub fn atk(&self, r: CardRef) -> i32 {
        if self.known(r).is_some() { self.duel.atk(r) } else { 0 }
    }

    pub fn def(&self, r: CardRef) -> i32 {
        if self.known(r).is_some() { self.duel.def(r) } else { 0 }
    }

    /// WindBot's `GetDefensePower`: ATK in Attack Position, else DEF. An
    /// unknown face-down monster counts as `face_down_power`.
    pub fn power(&self, r: CardRef) -> i32 {
        if self.known(r).is_none() {
            return self.t.n("face_down_power", 0);
        }
        if self.is_attack(r) { self.duel.atk(r) } else { self.duel.def(r) }
    }

    /// Whether a monster of ours with `atk` in Attack Position would win a
    /// battle against their monster at `r`: destroy it, or do damage. A
    /// face-down one is taken to have `face_down_def` DEF.
    pub fn beats(&self, atk: i32, r: CardRef) -> bool {
        if self.known(r).is_none() {
            return atk > self.t.n("face_down_def", 1400);
        }
        atk > self.power(r) && (self.is_attack(r) || !self.stands(r))
    }

    /// Our monster at `r` goes back to them at the end of the turn (Change of
    /// Heart).
    pub fn borrowed(&self, r: CardRef) -> bool {
        self.duel.field_card(r).is_some_and(|m| m.control_until.is_some())
    }

    /// The most ATK an Equip Card in our hand would give the monster `id` once
    /// it is on our field: only those that can be equipped to it.
    pub fn equip_gain(&self, id: CardId) -> i32 {
        *self.equipped.borrow_mut().entry(id).or_insert_with(|| {
            let fits = self.duel.equips_if_played(self.me, id);
            fits.into_iter().filter_map(|e| self.duel.card(e)).map(|c| equips::atk_gain(self.duel, c)).max().unwrap_or(0)
        })
    }

    /// `GetBestPower`: -1 with no monsters.
    pub fn best_power(&self, p: PlayerId, only_atk: bool) -> i32 {
        self.monsters(p).into_iter().filter(|&r| !only_atk || self.is_attack(r)).map(|r| self.power(r)).max().unwrap_or(-1)
    }

    /// `IsAllEnemyBetterThanValue`: false when they have no monsters.
    pub fn all_enemy_better_than(&self, v: i32, only_atk: bool) -> bool {
        let m = self.monsters(self.op);
        !m.is_empty() && m.iter().all(|&r| self.power(r) > v && (!only_atk || self.is_attack(r)))
    }

    pub fn one_enemy_better_than(&self, v: i32, only_atk: bool) -> bool {
        self.monsters(self.op).iter().any(|&r| self.power(r) > v && (!only_atk || self.is_attack(r)))
    }

    pub fn all_enemy_better(&self, only_atk: bool) -> bool {
        self.all_enemy_better_than(self.best_power(self.me, only_atk), only_atk)
    }

    pub fn one_enemy_better(&self, only_atk: bool) -> bool {
        self.one_enemy_better_than(self.best_power(self.me, only_atk), only_atk)
    }

    /// `GetTotalAttackingMonsterAttack`: the summed ATK of `p`'s monsters
    /// in Attack Position.
    pub fn attack_total(&self, p: PlayerId) -> i32 {
        self.monsters(p).into_iter().filter(|&r| self.is_attack(r)).map(|r| self.atk(r).max(0)).sum()
    }

    /// A face-up card of `p`'s on the field with this id.
    pub fn controls(&self, p: PlayerId, id: CardId) -> bool {
        self.monsters(p).into_iter().chain(self.spells(p)).any(|r| self.face_up(r) && self.id_at(r) == Some(id))
    }

    pub fn name(&self, r: CardRef) -> String {
        self.known(r).map_or_else(|| "a face-down card".into(), |c| c.name.clone())
    }
}
