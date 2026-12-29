//! The YGOScript VM: runs a scripted effect's bytecode (`crate::script`).
//!
//! A stack machine; every card effect runs here. Activation targets are
//! found by running the activation code as a *plan*: each `target` is a
//! choice point, and the choices become `Action::Activate { targets }`. A
//! `select`, a position or a player the player must choose while the effect
//! resolves stops the VM (`Duel::vm_suspended`) until they answer.

use std::sync::Arc;

use super::*;
use crate::effects::{ALL_ATTRIBUTES, RACES};
use crate::script::load::{CardScript, EffectScript, Instr, decode};
use crate::script::op::{Op, TARGET_UP_TO, card_test, rule, who};
use rand::seq::SliceRandom;

mod calls;

/// Zone codes (`op::ZONES`): the GY and the Monster Zone.
const GRAVE_ZONE: u16 = 2;
/// A boost's `until` for one that lasts till the Battle Phase ends (Spirit
/// Ryu): taken off then.
pub(super) const BATTLE_PHASE_BOOST: u32 = u32::MAX - 1;
/// A boost's `until` for one during this damage calculation only (Cipher
/// Soldier): added after anything that sets the ATK, taken off after it.
pub(super) const DAMAGE_CALC_BOOST: u32 = u32::MAX - 2;
/// A boost's `until` for one kept while the card is face-up, and lost for
/// good once the card's effects are negated (The Winged Dragon of Ra).
pub(super) const UNTIL_NEGATED_BOOST: u32 = u32::MAX - 3;
const MONSTER_ZONE_CODE: u16 = 4;

/// A value on the VM's stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Value {
    Int(i32),
    /// Every value a card has of a property it can have several of (a
    /// monster treated as more than one Type): `==` matches any.
    Set(Vec<i32>),
    Cards(Vec<CardRef>),
    Zones(Vec<(PlayerId, u16)>),
    Players(Vec<PlayerId>),
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Set(s) => !s.is_empty(),
            Value::Cards(c) => !c.is_empty(),
            Value::Zones(z) => !z.is_empty(),
            Value::Players(p) => !p.is_empty(),
        }
    }
}

/// Where a scripted effect's code is stopped, and its slots (rule `slots`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct VmState {
    pub(super) pc: usize,
    stack: Vec<Value>,
    targets: Vec<(u16, Vec<CardRef>)>,
    outs: Vec<(u16, Vec<CardRef>)>,
    /// The last `roll_die()`'s result (0: none yet).
    rolled: i32,
    /// What was declared, or the effect chosen, by this effect (else
    /// `declared()` is what the card keeps).
    declared: Option<i32>,
    /// In the `cost:` (`Op::Paying`): a Spell's picks see every monster.
    paying: bool,
}

/// Whether the resolution of `e` banishes the targets in `slot`
/// (`banish($target.1)`).
fn banishes_target(s: &CardScript, e: &EffectScript, slot: u16) -> bool {
    let mut pos = e.resolution as usize;
    let mut loaded = false;
    while let Ok(i) = decode(&s.bytes, &mut pos) {
        match i.op {
            Op::Ret => return false,
            Op::Banish if loaded => return true,
            _ => loaded = i.op == Op::LoadTarget && i.args[0].int() as u16 == slot,
        }
    }
    false
}

/// What the code is run for.
#[derive(Debug, Clone, Copy)]
struct Env {
    me: PlayerId,
    this: Option<CardRef>,
    event: Option<CardRef>,
    /// The card a predicate tests.
    it: Option<CardRef>,
    /// The card the enclosing predicate tests (`outer`: Insect Imitation's
    /// Tribute, in the filter of its Deck's monsters).
    outer: Option<CardRef>,
    /// Working out what a cost would take (`cost_frees_zone`): a monster
    /// with no room yet still counts as `summonable`.
    costing: bool,
    /// What the link declared as it was activated (`choose_effect`).
    declared: Option<u16>,
    /// Planning: a cost's optional pick, not made yet, is left out (Enemy
    /// Controller with nothing Tributed), and its target comes next.
    skipping: bool,
    /// `$event.by`, `$event.amount`.
    news: News,
    /// The card whose effect this is, even once it has left the field (a
    /// level-up that sent itself as its cost: Silent Swordsman LV5).
    source: Option<CardId>,
}

/// How many cards the picks after `pos` (up to its `ret`) take at least.
fn picks_after(code: &[u8], mut pos: usize) -> usize {
    let (mut last, mut total) = (1, 0);
    while let Ok(ins) = decode(code, &mut pos) {
        match ins.op {
            Op::Ret => break,
            Op::PushInt => last = ins.args[0].int().max(0) as usize,
            Op::Target | Op::Select => {
                use crate::script::op::{SELECT_OPTIONAL, TARGET_BY_OPP, TARGET_OPTIONAL};
                let flags = ins.args[if ins.op == Op::Target { 1 } else { 0 }].int() as u16;
                let none = if ins.op == Op::Target { TARGET_OPTIONAL | TARGET_BY_OPP } else { SELECT_OPTIONAL };
                total += if flags & none != 0 { 0 } else if flags & TARGET_UP_TO != 0 { 1 } else { last };
            }
            _ => {}
        }
    }
    total
}

impl Env {
    /// The effect of the card at `this`, for `me`.
    fn of(me: PlayerId, this: Option<CardRef>, event: Option<CardRef>) -> Env {
        Env { me, this, event, it: None, outer: None, costing: false, declared: None, skipping: false, news: News::default(), source: None }
    }

    /// The effect of a link on the chain.
    fn of_link(l: &Link) -> Env {
        Env { declared: l.declared, news: l.news, source: Some(l.card), ..Env::of(l.player, Some(l.source), l.trigger_card) }
    }

    /// The effect that is resolving.
    fn of_ctx(ctx: &Ctx) -> Env {
        Env { news: ctx.news, source: Some(ctx.card), ..Env::of(ctx.me, ctx.this, ctx.trigger_card) }
    }
}

enum Step {
    Next,
    Ret(Option<Value>),
    /// An action, its operands not yet taken off the stack.
    Action(Instr),
}

/// How a plan run ended.
enum Plan {
    Done(VmState),
    /// A `target` with nothing picked for it yet: its candidates, and how
    /// many (at least, at most: `up_to` takes from 1).
    Choice(Vec<CardRef>, usize, usize, Vec<usize>),
    /// It can't be used (too few candidates, bad picks).
    Fail,
}

fn slot_get(slots: &[(u16, Vec<CardRef>)], n: u16) -> Vec<CardRef> {
    slots.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn slot_set(slots: &mut Vec<(u16, Vec<CardRef>)>, n: u16, v: Vec<CardRef>) {
    slots.retain(|(k, _)| *k != n);
    slots.push((n, v));
}

/// Where the field itself is, treated as a card (Maiden of the Aqua's
/// "Umi"): no card is there, only its name.
const TREATED_FIELD: usize = 1;

/// The zone kind (`op::ZONES`) a card is in.
fn zone_kind(loc: Location) -> u16 {
    match loc {
        Location::Hand => 0,
        Location::Deck => 1,
        Location::Grave => 2,
        Location::Banished => 3,
        Location::Monster => 4,
        Location::SpellTrap => 5,
        Location::FieldZone => 6,
        Location::Extra => 7,
        // No zone of cards: no code can ask for it.
        Location::Sigil => u16::MAX,
    }
}

/// What a `select` at `at` picks cards for, as the pick's question: the
/// action its cards go to ("Choose a card to discard").
fn select_prompt(code: &[u8], at: usize, count: usize, up_to: bool) -> String {
    let mut pos = at;
    let _ = decode(code, &mut pos);
    let mut what = "";
    while let Ok(i) = decode(code, &mut pos) {
        what = match i.op {
            Op::StoreOut | Op::LoadOut => continue,
            Op::Discard => "to discard",
            Op::Tribute => "to Tribute",
            Op::SendToGraveyard => "to send to the GY",
            Op::Banish => "to banish",
            Op::Destroy => "to destroy",
            Op::AddToHand => "to add to your hand",
            _ => "",
        };
        break;
    }
    if what.is_empty() {
        return "Choose a card".into();
    }
    match (count, up_to) {
        (1, _) => format!("Choose a card {what}"),
        (n, true) => format!("Choose up to {n} cards {what}"),
        (n, false) => format!("Choose {n} cards {what}"),
    }
}

impl Duel {
    /// The script of the card at `source`, and the effect `eff` runs.
    pub(super) fn script_of(&self, eff: &EffectDecl, id: CardId) -> Option<(Arc<CardScript>, usize)> {
        let sr = eff.script;
        let s = self.db.script_arc(id)?;
        (usize::from(sr.effect) < s.effects.len()).then_some((s, sr.effect as usize))
    }

    fn zone_cards(&self, p: PlayerId, zone: u16) -> Vec<CardRef> {
        let mut out = self.all_zone_cards(p, zone);
        let paid = self.paying_with.borrow();
        if !paid.is_empty() {
            out.retain(|r| !paid.contains(r));
        }
        out
    }

    fn all_zone_cards(&self, p: PlayerId, zone: u16) -> Vec<CardRef> {
        let pl = &self.players[p];
        let pile = |loc, n: usize| (0..n).map(move |i| CardRef::new(p, loc, i));
        match zone {
            0 => pile(Location::Hand, pl.hand.len()).collect(),
            1 => pile(Location::Deck, pl.deck.len()).collect(),
            2 => pile(Location::Grave, pl.graveyard.len()).collect(),
            3 => pile(Location::Banished, pl.banished.len()).collect(),
            4 => (0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)).collect(),
            5 => (0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_some()).map(|z| CardRef::spell_trap(p, z)).collect(),
            6 => pl.field_zone.iter().map(|_| CardRef::field_zone(p)).collect(),
            7 => pile(Location::Extra, pl.extra.len()).collect(),
            // In `tribute(...)`: their monsters, and the opponent's they
            // may Tribute as their own (Soul Exchange).
            crate::script::op::TRIBUTABLE_ZONE => {
                let mut out = self.zone_cards(p, 4);
                out.extend(self.tributable_extras(p));
                out
            }
            _ => Vec::new(),
        }
    }

    /// The card at `r`, or the one this step just took from there (a
    /// destroyed target's name: Nobleman of Crossout).
    pub(super) fn card_seen(&self, r: CardRef) -> Option<CardId> {
        self.card_at(r).or_else(|| is_field(r.loc).then(|| self.left_atk.iter().rev().find(|l| l.at == r).map(|l| l.card)).flatten())
    }

    fn vm_prop(&self, r: CardRef, prop: u16) -> Value {
        if r.loc == Location::FieldZone && r.idx == TREATED_FIELD {
            return Value::Int(if prop == 5 { self.field_treated_as().unwrap_or(0) as i32 } else { 0 });
        }
        let data = self.card_seen(r).and_then(|id| self.card(id));
        let on_field = r.loc == Location::Monster && self.field_card(r).is_some();
        let index = |list: &[&str], names: Vec<String>| {
            Value::Set(names.iter().filter_map(|n| list.iter().position(|x| x.eq_ignore_ascii_case(n))).map(|i| i as i32).collect())
        };
        match prop {
            // A monster this step took off the field: the ATK it had there.
            0 => Value::Int(match self.left_atk.iter().rev().find(|l| l.at == r && self.card_at(r).is_none()) {
                _ if on_field => self.atk(r),
                Some(l) => l.atk,
                None => data.map_or(0, |c| c.atk),
            }),
            1 => Value::Int(match self.left_atk.iter().rev().find(|l| l.at == r && self.card_at(r).is_none()) {
                _ if on_field => self.def(r),
                Some(l) if r.loc == Location::Monster => l.def,
                _ => data.map_or(0, |c| c.def),
            }),
            // A Tribute's, gone (Insect Imitation).
            2 => Value::Int(match self.left_atk.iter().rev().find(|l| l.at == r && self.card_at(r).is_none()) {
                Some(l) if r.loc == Location::Monster => l.level as i32,
                _ if self.card_at(r).is_some() => self.level_of(r) as i32,
                _ => data.map_or(0, |c| c.level as i32),
            }),
            // Divine-Beast too (Abyssal Designator declares it).
            3 => index(&crate::effects::ALL_RACES, self.races_of(r)),
            4 => index(&ALL_ATTRIBUTES, self.attributes_of(r)),
            // Its name: alternate arts are one card (`Idents::name_code`).
            // Several with a sigil that has it treated as another too.
            5 => match self.names_of(r)[..] {
                [] => Value::Int(0),
                [one] => Value::Int(one as i32),
                ref more => Value::Set(more.iter().map(|&n| n as i32).collect()),
            },
            // Equip Cards equipped to it (Maha Vailo).
            6 => Value::Int(if on_field { self.equips_of(r).len() as i32 } else { 0 }),
            // As printed (Karate Man doubles it).
            7 => Value::Int(data.map_or(0, |c| c.atk)),
            8 => Value::Int(data.map_or(0, |c| c.def)),
            // The card whose effect Special Summoned it (Call of Darkness).
            // Destroyed this turn, in the GY: as it was on the field (Dark
            // Mimic LV3).
            9 => {
                let by = if on_field {
                    self.field_card(r).and_then(|f| f.summoned_by)
                } else if r.loc == Location::Grave {
                    self.tracked(r).and_then(|t| self.lasting.fell.iter().rev().find(|f| f.uid == t.uid)).and_then(|f| f.summoned_by)
                } else {
                    None
                };
                Value::Int(by.map_or(0, |id| self.db.alt_art(id)) as i32)
            }
            10 => Value::Int(if on_field { self.field_card(r).map_or(0, |f| f.tributes as i32) } else { 0 }),
            11 => Value::Int(if is_field(r.loc) { r.idx as i32 + 1 } else { 0 }),
            12 => Value::Int(if on_field { self.field_card(r).map_or(0, |f| f.defeated as i32) } else { 0 }),
            13 => Value::Int(if is_field(r.loc) { self.field_card(r).map_or(0, |f| f.spell_counters as i32) } else { 0 }),
            14 => Value::Int(if is_field(r.loc) { self.spell_counter_room(r).min(99) as i32 } else { 0 }),
            15 => Value::Int(if on_field { self.field_card(r).map_or(0, |f| f.tributed.iter().map(|&(_, a)| a).sum()) } else { 0 }),
            _ => Value::Int(0),
        }
    }

    fn vm_is(&self, r: CardRef, test: u16, env: &Env) -> bool {
        if r.loc == Location::FieldZone && r.idx == TREATED_FIELD {
            return test == card_test::FACE_UP;
        }
        let data = self.card_seen(r).and_then(|id| self.card(id));
        let face_up = match self.field_card(r) {
            Some(f) => f.position.is_face_up(),
            None => {
                matches!(r.loc, Location::Grave | Location::Banished)
                    // Drawn face-up (Pharaoh's Treasure).
                    || r.loc == Location::Hand && self.tracked(r).is_some_and(|t| self.drawn_face_up.contains(&t.uid))
            }
        };
        // A Magical Hats Spell/Trap is a monster while it is face-down, and
        // not a Spell or Trap (the user's ruling): "Target 1 Spell/Trap on
        // the field" can't pick it. Another Spell/Trap in a Monster Zone
        // still can be.
        let hat = !face_up && self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.hat);
        let trap_monster = self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.trap_monster.is_some());
        let trap_effect = self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.trap_monster.is_some_and(|t| t.effect));
        match test {
            card_test::FACE_UP => face_up,
            card_test::FACE_DOWN => self.field_card(r).is_some() && !face_up,
            card_test::MONSTER => hat || trap_monster || data.is_some_and(|c| c.is_monster()),
            // A Union Monster equipped as one, or a rider (Dragonriders), is an Equip Spell Card.
            card_test::SPELL => !hat && data.is_some_and(|c| c.kind == CardKind::Spell) || self.field_card(r).is_some_and(|f| r.loc == Location::SpellTrap && (f.union != 0 || f.rider)),
            card_test::TRAP => !hat && data.is_some_and(|c| c.kind == CardKind::Trap) && !self.not_trap_at(r),
            card_test::SUMMONABLE => data.is_some_and(|c| {
                // A Fusion Monster only if it was properly summoned first;
                // one only a card's effect summons, by that card (Wall
                // Shadow by Magical Labyrinth) or once it was.
                let by_this = env.source.or_else(|| env.this.and_then(|t| self.card_at(t))).is_some_and(|t| self.db.script(c.id).is_some_and(|s| s.special_only.contains(&t)));
                let needs_proper = c.needs_proper() || self.special_only(c.id);
                c.is_monster()
                    && !c.is_token()
                    && !self.placing_banned(env, r)
                    && (!needs_proper
                        || by_this
                        || self.players[r.player].grave_proper.contains(&c.id) && r.loc == Location::Grave && self.summon_rule(c.id, crate::script::op::summon_rule::NO_REVIVAL).is_none()
                        || r.loc == Location::Banished && self.tracked(r).is_some_and(|t| self.lasting.banished_proper.contains(&t.uid)))
                    && self.summon_conditions_allow(env.me, r)
            }),
            card_test::ATTACK_POSITION => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_attack()),
            card_test::DEFENSE_POSITION => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && !f.position.is_attack()),
            // A card, or one this step took off the field (`count(card,
            // $out.1)` after a `destroy`: Dragon Piper's "if you destroy any").
            card_test::CARD => data.is_some(),
            // The current attack's target, and its attacker.
            card_test::BEING_ATTACKED => self.attack_target_ref() == Some(r),
            card_test::ATTACKING => self.attacking().is_some_and(|(a, _)| a == r),
            card_test::RITUAL => data.is_some_and(|c| c.subtypes.contains(&crate::card::Subtype::Ritual)),
            // A Gemini monster is an Effect Monster but where it is a Normal
            // Monster (Gigaplant).
            card_test::EFFECT => trap_effect || data.is_some_and(|c| c.is_monster() && (c.subtypes.contains(&crate::card::Subtype::Effect) || self.is_gemini(c.id))) && !self.gemini_normal(r),
            card_test::THIS_CARD => env.this == Some(r),
            card_test::OTHER_NAME_THAN_DESTROYED => self.other_name_than_destroyed(r, env.me, env.news.batch),
            card_test::FLIP => data.is_some_and(|c| c.subtypes.contains(&crate::card::Subtype::Flip)),
            card_test::OWNED => data.is_some() && self.owner_of(r) == env.me,
            // Normal or Flip Summoned this turn (Infinite Dismissal).
            card_test::SUMMONED_THIS_TURN => !self.summon_turn_unseen.get() && self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.summoned_normally == Some(self.turn)),
            card_test::CONTINUOUS => data.is_some_and(|c| !c.is_monster() && c.subtypes.contains(&crate::card::Subtype::Continuous)) && !self.not_trap_at(r),
            card_test::ATTACKED => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.attacked_this_turn),
            card_test::OTHER => env.this != Some(r),
            card_test::SPECIAL_SUMMONED_THIS_TURN => !self.summon_turn_unseen.get() && self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.special && f.summoned_turn == Some(self.turn)),
            card_test::CAN_MOVE_EQUIP => !self.equip_targets(r).is_empty(),
            card_test::FUSION => data.is_some_and(|c| c.is_monster() && c.subtypes.contains(&crate::card::Subtype::Fusion)),
            card_test::ON_FIELD => self.field_card(r).is_some(),
            card_test::DESTROYED_BY_IT => self.field_card(r).is_some_and(|f| f.battle_win_turn == Some(self.turn)),
            // On the field on the effect user's side.
            card_test::CONTROLLED => self.field_card(r).is_some() && r.player == env.me,
            // Its activation on the chain affects 1 player.
            // Special Summoned, face-down too (Jowgen the Spiritualist).
            card_test::SPECIAL_SUMMONED => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.special),
            card_test::TOKEN => data.is_some_and(|c| c.is_token()),
            card_test::COPYABLE => self.copyable(r, env),
            card_test::EQUIPS_THIS => env.this.is_some_and(|t| self.equip_fits(r, t, env.me)),
            card_test::BATTLED_THIS_TURN => r.loc == Location::Monster && self.field_card(r).is_some_and(|f| f.battled_turn == Some(self.turn)),
            card_test::SPIRIT => data.is_some_and(|c| c.is_monster() && c.subtypes.contains(&crate::card::Subtype::Spirit)),
            card_test::EQUIPPED => env.this.is_some_and(|t| self.is_equipped_to(t, r)),
            card_test::SUMMONED_OR_FLIPPED_THIS_TURN => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && (f.summoned_normally == Some(self.turn) || f.flipped_turn == Some(self.turn))),
            card_test::DESTROYED_THIS_TURN => r.loc == Location::Grave
                && self.tracked(r).is_some_and(|t| self.grave_log.iter().rev().find(|l| l.card == t).is_some_and(|l| l.turn == self.turn && l.destroyed_by.is_some() && l.from_monsters_of.is_some())),
            card_test::KEPT_ON_FIELD => self.rule_holds(rule::NO_SPIRIT_RETURN, r),
            card_test::OPTIONAL_RETURN => self.rule_holds(rule::OPTIONAL_SPIRIT_RETURN, r),
            card_test::SUMMONS_MONSTERS => self.card_at(r).is_some_and(|id| {
                self.chain.iter().rev().find(|l| l.source == r && crate::ridden::same(l.card, id)).and_then(|l| self.link_effect(l)).is_some_and(|e| e.script.category & crate::script::op::category::REVIVE != 0)
            }),
            // A Normal Monster, or a Spell/Trap with no other kind.
            card_test::NORMAL => trap_monster && !trap_effect || self.gemini_normal(r) || !trap_monster && data.is_some_and(|c| {
                use crate::card::Subtype as S;
                if c.is_monster() {
                    c.subtypes.contains(&S::Normal)
                } else {
                    !c.subtypes.iter().any(|s| matches!(s, S::Continuous | S::Equip | S::Field | S::QuickPlay | S::Counter | S::Ritual))
                }
            }),
            // Sent to the GY as a Fusion Material (Supply).
            card_test::FUSION_MATERIAL => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.fusion_mats.iter().any(|(_, m)| m.contains(&t))),
            card_test::AFFECTS_ONE_PLAYER => self.card_at(r).is_some_and(|id| {
                self.chain.iter().rev().find(|l| l.source == r && crate::ridden::same(l.card, id) && l.card_activation).and_then(|l| self.link_effect(l)).is_some_and(|e| e.one_player)
            }),
            // Destroyed by the battle just fought: it goes to the GY at the
            // end of the Damage Step (Wall of Illusion's attacker).
            card_test::BATTLE_DESTROYED => self.field_card(r).is_some_and(|f| {
                self.todo.iter().chain(&self.spawned).any(|t| match t {
                    Todo::DamageEnd { destroyed, .. } => destroyed.iter().flatten().any(|&(at, card)| at == r && card == f.card),
                    _ => false,
                }) || self.lasting.dying.contains(&(r, f.card))
            }),
            card_test::FIELD => data.is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Field)),
            // An Equip Spell, or any card equipped to a monster.
            card_test::EQUIP_CARD => {
                data.is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Equip))
                    || self.field_card(r).is_some_and(|f| r.loc == Location::SpellTrap && f.equipped_to.is_some() && !f.tie.link)
            }
            card_test::TOON => self.is_toon(r),
            card_test::FLIPPED_BY_ATTACK => self.attack_flipped.is_some_and(|t| self.is(r, t)),
            card_test::COUNTING_TURNS => match self.field_card(r) {
                Some(f) => f.position.is_face_up() && self.lasting_left(r).is_some(),
                None => self.tracked(r).is_some_and(|t| r.loc == Location::Grave && (self.returns.iter().any(|b| b.counter == Some(t.uid)) || self.lasting.countdowns.iter().any(|c| c.uid == t.uid))),
            },
            card_test::HOLDS_CONDEMNED => self.field_card(r).and_then(|f| f.condemned).is_some_and(|c| c.by == r.player && self.find(c.target).is_some_and(|t| t.loc == Location::Monster)),
            card_test::DEALT_BATTLE_DAMAGE => self.field_card(r).and_then(|f| f.dealt_damage).is_some_and(|t| t < self.turn),
            card_test::AVENGED_THIS_STANDBY => {
                r.loc == Location::Grave
                    && self.phase == Phase::Standby
                    && self.tracked(r).is_some_and(|t| self.avenged.iter().any(|a| a.is == t && a.owner == self.turn_player && a.in_standby != Some(self.turn)))
            }
            card_test::AVENGED_FACE_UP => {
                self.vm_is(r, card_test::AVENGED_THIS_STANDBY, env) && self.tracked(r).is_some_and(|t| self.avenged.iter().any(|a| a.is == t && a.face_up))
            }
            card_test::DESTROYS_ONE_SPELL_TRAP => self.destroys_one_spell_trap(r),
            card_test::CANNOT_ATTACK_DIRECTLY => self.continuous().into_iter().any(|(_, at, c)| at == r && c == Continuous::NoDirectAttack),
            _ => self.vm_is_more(r, test, env),
        }
    }

    /// The Equip Card at `r` lets go of its monster (Snatch Steal gives it
    /// back) and goes on the monster at `m`, tied the same way (Tailor of
    /// the Fickle, Collected Power).
    pub(super) fn regear(&mut self, r: CardRef, m: CardRef, ev: &mut Vec<Event>) -> bool {
        let Some(id) = self.card_at(m) else { return false };
        let tie = self.field_card(r).map(|f| f.tie).unwrap_or_default();
        let card = self.field_card(r).map(|f| f.card).unwrap_or_default();
        self.untie(r, ev);
        let m_is = self.tracked(m);
        if let Some(f) = self.field_card_mut(r) {
            f.equipped_to = m_is;
            f.tie = tie;
        }
        ev.push(Event::Equip { player: r.player, card, to: m });
        self.spawn_trigger(m, id, Trigger::Equipped, Some(r));
        self.happenings.push(Happening::Equipped { at: m, card: id });
        self.equip_news(r.player, card, false);
        if tie.control && m.player != r.player {
            self.move_control(m, r.player, None, ev);
        }
        true
    }

    /// The Levels of the face-up monsters on the field, 1 to `max`, each
    /// once, lowest first (Skull Lair's declaration).
    fn levels_on_field(&self, max: i32) -> Vec<u16> {
        let mut out: Vec<u16> = (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter(|&r| self.field_card(r).is_some_and(|f| f.position.is_face_up()))
            .map(|r| u16::from(self.level_of(r)))
            .filter(|&l| l >= 1 && i32::from(l) <= max)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The card at `r`'s latest link on the chain can't be negated
    /// (`cannot_be_negated: true;`: Spiritualism).
    pub(super) fn unnegatable_at(&self, r: CardRef) -> bool {
        // Nor a sigil's (rule `only-sigils-negate-sigils`).
        if self.is_sigil(r) {
            return true;
        }
        let Some(id) = self.card_at(r) else { return false };
        self.chain.iter().rev().find(|l| l.source == r && crate::ridden::same(l.card, id)).and_then(|l| self.link_effect(l)).is_some_and(|e| e.unnegatable)
    }

    /// The number the code at `addr` of the script of the card at `this`
    /// counts, for `me` (`boost(this, ..., per = <n>)`); 0 if it can't.
    pub(super) fn script_count(&self, me: PlayerId, this: CardRef, addr: u16) -> i32 {
        let Some(s) = self.card_at(this).and_then(|id| self.db.script(id)) else { return 0 };
        let env = Env::of(me, Some(this), None);
        match self.vm_eval(&s.bytes, addr as usize, &env) {
            Ok(Some(Value::Int(n))) => n,
            _ => 0,
        }
    }

    /// [`Self::script_count`] for the monster `it` it boosts, `outer` in it.
    pub(super) fn script_count_for(&self, me: PlayerId, this: CardRef, addr: u16, it: CardRef) -> i32 {
        let Some(s) = self.card_at(this).and_then(|id| self.db.script(id)) else { return 0 };
        let env = Env { it: Some(it), outer: Some(it), ..Env::of(me, Some(this), None) };
        match self.vm_eval(&s.bytes, addr as usize, &env) {
            Ok(Some(Value::Int(n))) => n,
            _ => 0,
        }
    }

    /// The predicate at `addr` of the card at `this` (a continuous
    /// effect's filter), on the card at `it`.
    pub(super) fn script_pred_on(&self, this: CardRef, addr: u16, it: CardRef) -> bool {
        let Some(s) = self.card_at(this).and_then(|id| self.db.script(id)) else { return false };
        let env = Env { it: Some(it), ..Env::of(this.player, Some(this), None) };
        self.vm_pred(&s.bytes, addr as usize, &env).unwrap_or(false)
    }

    /// [`Self::script_pred_on`] with `event` as `$event.card` (Dark Ruler
    /// Ha Des: the killer tested, the monster it destroyed the event).
    pub(super) fn script_pred_ev(&self, this: CardRef, addr: u16, it: CardRef, event: CardRef) -> bool {
        let Some(s) = self.card_at(this).and_then(|id| self.db.script(id)) else { return false };
        let env = Env { it: Some(it), ..Env::of(this.player, Some(this), Some(event)) };
        self.vm_pred(&s.bytes, addr as usize, &env).unwrap_or(false)
    }

    /// Run the predicate at `addr` on `it`.
    fn vm_pred(&self, code: &[u8], addr: usize, env: &Env) -> Result<bool, String> {
        Ok(self.vm_eval(code, addr, env)?.is_some_and(|v| v.truthy()))
    }

    /// Run the code at `addr` (no actions) to its `ret`: what it returns.
    fn vm_eval(&self, code: &[u8], addr: usize, env: &Env) -> Result<Option<Value>, String> {
        self.vm_eval_in(code, addr, env, &VmState::default())
    }

    /// [`Self::vm_eval`] seeing the slots of `outer` (a filter's
    /// `name == $target.1.name`: Chain Destruction).
    fn vm_eval_in(&self, code: &[u8], addr: usize, env: &Env, outer: &VmState) -> Result<Option<Value>, String> {
        let mut st = VmState { pc: addr, stack: Vec::new(), targets: outer.targets.clone(), outs: outer.outs.clone(), rolled: outer.rolled, declared: outer.declared, paying: outer.paying };
        loop {
            match self.vm_step(code, &mut st, env)? {
                Step::Next => {}
                Step::Ret(v) => return Ok(v),
                Step::Action(i) => return Err(format!("`{}` in a predicate", i.op.name())),
            }
        }
    }

    /// The number the code at `addr` works out for the card `it` (a
    /// per-card number: Limiter Removal's `atk`); 0 if it can't.
    fn vm_int_on(&self, code: &[u8], addr: usize, env: &Env, it: CardRef, outer: &VmState) -> i32 {
        match self.vm_eval_in(code, addr, &Env { it: Some(it), ..*env }, outer) {
            Ok(Some(Value::Int(n))) => n,
            _ => 0,
        }
    }

    /// One instruction that changes nothing but the VM.
    fn vm_step(&self, code: &[u8], st: &mut VmState, env: &Env) -> Result<Step, String> {
        let mut pos = st.pc;
        let i = decode(code, &mut pos)?;
        st.pc = pos;
        let arg = |k: usize| i.args[k].int();
        let pop = |st: &mut VmState| st.stack.pop().ok_or_else(|| format!("`{}` with an empty stack", i.op.name()));
        let cards = |v: Value| match v {
            Value::Cards(c) => Ok(c),
            v => Err(format!("expected cards, found {v:?}")),
        };
        let int = |v: Value| match v {
            Value::Int(n) => Ok(n),
            v => Err(format!("expected a number, found {v:?}")),
        };
        match i.op {
            Op::Ret => return Ok(Step::Ret(st.stack.pop())),
            Op::Query => self.vm_query(arg(0) as usize, st, env)?,
            Op::PushInt | Op::PushInt32 => st.stack.push(Value::Int(arg(0) as i32)),
            Op::PushNeg => st.stack.push(Value::Int(-(arg(0) as i32))),
            Op::Player => {
                let mask = arg(0) as u16;
                let ps = [(who::USER, env.me), (who::OPP, opponent(env.me))];
                st.stack.push(Value::Players(ps.into_iter().filter(|(bit, _)| mask & bit != 0).map(|(_, p)| p).collect()));
            }
            Op::Zone => {
                let Value::Players(ps) = pop(st)? else { return Err("`zone` of something not a player".into()) };
                let zone = arg(0) as u16;
                let at = |p| if zone == crate::script::op::SIGIL_GRAVEYARD_ZONE { (self.sigil_graveyard(p), GRAVE_ZONE) } else { (p, zone) };
                st.stack.push(Value::Zones(ps.into_iter().map(at).collect()));
            }
            // Spirit Elimination: a GY becomes the user's Monster Zone.
            Op::SwapGraveField => {
                let Value::Zones(zs) = pop(st)? else { return Err("`banish_source` of something not zones".into()) };
                let mut out: Vec<(PlayerId, u16)> = Vec::new();
                for (p, z) in zs {
                    // Kycoo the Ghost Destroyer: no GY to banish from.
                    // Necrovalley: nor from one it holds for.
                    if z == GRAVE_ZONE && !self.grave_field_locks.contains(&(env.me, self.turn)) && (self.grave_banish_banned(env.me) || self.grave_locked(p)) {
                        continue;
                    }
                    let z = if z == GRAVE_ZONE && self.grave_field_locks.contains(&(env.me, self.turn)) { (env.me, MONSTER_ZONE_CODE) } else { (p, z) };
                    if !out.contains(&z) {
                        out.push(z);
                    }
                }
                st.stack.push(Value::Zones(out));
            }
            Op::Union => {
                let b = pop(st)?;
                let a = pop(st)?;
                st.stack.push(match (a, b) {
                    (Value::Players(mut a), Value::Players(b)) => {
                        a.extend(b.into_iter().filter(|p| !a.contains(p)).collect::<Vec<_>>());
                        Value::Players(a)
                    }
                    (Value::Zones(mut a), Value::Zones(b)) => {
                        a.extend(b.into_iter().filter(|z| !a.contains(z)).collect::<Vec<_>>());
                        Value::Zones(a)
                    }
                    (Value::Cards(mut a), Value::Cards(b)) => {
                        a.extend(b.into_iter().filter(|c| !a.contains(c)).collect::<Vec<_>>());
                        Value::Cards(a)
                    }
                    (a, b) => return Err(format!("can't join {a:?} and {b:?}")),
                });
            }
            Op::This => st.stack.push(Value::Cards(env.this.into_iter().collect())),
            Op::EventCard => st.stack.push(Value::Cards(env.event.into_iter().collect())),
            // A sigil's: the monsters Summoned at the same time, those still
            // there.
            Op::EventCards if env.news.summon > 0 => {
                let group = self.lasting.sigils.summons.get(env.news.summon - 1);
                st.stack.push(Value::Cards(group.into_iter().flatten().filter_map(|&t| self.find(t)).collect()));
            }
            Op::EventCards => st.stack.push(Value::Cards(env.event.map(|r| self.happened_with(r)).unwrap_or_default())),
            Op::EventBy => st.stack.push(Value::Cards(env.news.by.and_then(|t| self.find(t)).into_iter().collect())),
            Op::EventAmount => st.stack.push(Value::Int(env.news.amount)),
            Op::AtMost => {
                let (max, n) = (int(pop(st)?)?, int(pop(st)?)?);
                st.stack.push(Value::Int(n.min(max)));
            }
            Op::Different => {
                let mut seen: Vec<String> = Vec::new();
                for r in cards(pop(st)?)? {
                    let has = match arg(0) {
                        0 => self.races_of(r),
                        1 => self.attributes_of(r),
                        _ => self.card_at(r).map(|id| self.name_key(id)).into_iter().collect(),
                    };
                    for x in has {
                        if !seen.iter().any(|s| s.eq_ignore_ascii_case(&x)) {
                            seen.push(x);
                        }
                    }
                }
                st.stack.push(Value::Int(seen.len() as i32));
            }
            Op::It => st.stack.push(Value::Cards(env.it.into_iter().collect())),
            // Outside an inner filter it is the card being tested:
            // `count(equip_card, equips_of(outer))` (Ultimate Armory).
            Op::Outer => st.stack.push(Value::Cards(env.outer.or(env.it).into_iter().collect())),
            // The targets of the links of these cards (Fairy's Hand Mirror).
            Op::TargetsOf | Op::OtherTargets => {
                let within: Option<Vec<CardRef>> = if arg(0) == 1 {
                    Some(match pop(st)? {
                        Value::Zones(zs) => zs.into_iter().flat_map(|(p, z)| self.zone_cards(p, z)).collect(),
                        Value::Cards(c) => c,
                        v => return Err(format!("`{}` in {v:?}", i.op.name())),
                    })
                } else {
                    None
                };
                let of = cards(pop(st)?)?;
                let mut out: Vec<CardRef> = Vec::new();
                for l in self.chain.iter().filter(|l| of.contains(&l.source)) {
                    if i.op == Op::TargetsOf {
                        out.extend(self.targets_now(l).into_iter().flatten());
                    } else {
                        out.extend(self.retargets(l));
                    }
                }
                // An Equip Card's: the other monsters it could equip to
                // (Tailor of the Fickle).
                if i.op == Op::OtherTargets {
                    for &r in of.iter().filter(|r| !self.chain.iter().any(|l| l.source == **r)) {
                        out.extend(self.equip_targets(r));
                    }
                }
                if let Some(w) = within {
                    out.retain(|r| w.contains(r));
                }
                out.dedup();
                st.stack.push(Value::Cards(out));
            }
            // From the top down to the n-th monster (Morphing Jar #2).
            Op::Excavate => {
                let n = int(pop(st)?)?.max(0) as usize;
                let Value::Players(ps) = pop(st)? else { return Err("excavate: not players".into()) };
                let mut out = Vec::new();
                for p in ps {
                    let mut found = 0;
                    for k in (0..self.players[p].deck.len()).rev() {
                        if found >= n {
                            break;
                        }
                        let r = CardRef::new(p, Location::Deck, k);
                        if self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()) {
                            found += 1;
                        }
                        out.push(r);
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            Op::Discarded => {
                // Since it was face-up; at its activation, the discard it
                // answered.
                let n = env.this.and_then(|t| self.field_card(t)).map_or(0, |f| f.counter);
                let n = if n > 0 { n } else { self.last_discard.filter(|d| d.0 == env.me).map_or(0, |d| d.1) };
                st.stack.push(Value::Int(n as i32));
            }
            Op::PaidLp => {
                let n = env.this.and_then(|t| self.field_card(t)).map_or(0, |f| f.paid_lp);
                st.stack.push(Value::Int(n));
            }
            // Life Absorbing Machine: each payment in their last turn, half
            // of it rounded up.
            Op::HalfLpPaid => {
                let Value::Players(ps) = pop(st)? else { return Err("half_lp_paid_last_turn: not players".into()) };
                let n: i32 = ps
                    .iter()
                    .map(|&p| {
                        let last = if self.turn_player == p { self.turn.saturating_sub(2) } else { self.turn.saturating_sub(1) };
                        self.lp_paid[p].iter().filter(|&&(t, _)| t == last && last > 0).map(|&(_, n)| (n + 1) / 2).sum::<i32>()
                    })
                    .sum();
                st.stack.push(Value::Int(n));
            }
            Op::LevelSumPossible => {
                let cands: Vec<CardRef> = cards(pop(st)?)?.into_iter().filter(|&r| r.loc == Location::Monster && self.level_of(r) > 0).collect();
                let level = int(pop(st)?)?;
                st.stack.push(Value::Int((level > 0 && self.level_sum_completes(&cands, &[], level)) as i32));
            }
            Op::BattleStep => st.stack.push(Value::Int((self.phase == Phase::Battle && self.attack.is_some() && !self.in_damage_calc) as i32)),
            // Super Rejuvenation: this turn's, by their player.
            Op::DiscardedOrTributed => {
                let Value::Players(ps) = pop(st)? else { return Err("discarded_or_tributed: not players".into()) };
                let race = crate::effects::RACES[i.args[0].int() as usize];
                let n = self.discarded_tributed.iter().filter(|(t, p, rs)| *t == self.turn && ps.contains(p) && rs.iter().any(|r| r.eq_ignore_ascii_case(race))).count();
                st.stack.push(Value::Int(n as i32));
            }
            // The amount chosen as the card was activated; before that, the
            // least (none possible: more than anyone can pay).
            Op::LpAmount => {
                let (step, n) = (arg(0) as i32, arg(1) as usize);
                let mut top = 0;
                for _ in 0..n {
                    top = top.max(int(pop(st)?)?);
                }
                let most = (top + step - 1).div_euclid(step) * step;
                st.stack.push(Value::Int(match self.lp_amount_answer {
                    Some(a) => a,
                    None if most >= step => step,
                    None => i32::MAX,
                }));
            }
            Op::FreeZones => {
                let ps: Vec<PlayerId> = if i.args[0].int() >= 1 {
                    match pop(st)? {
                        Value::Players(ps) => ps,
                        _ => Vec::new(),
                    }
                } else {
                    vec![0, 1]
                };
                // 2: Spell & Trap Zones (`free_spell_trap_zones`).
                let n: usize = if i.args[0].int() == 2 {
                    ps.iter().map(|&p| self.players[p].free_spell_trap_zones()).sum()
                } else {
                    // A Spell/Trap still in the hand will take a place too
                    // (Spatial Collapse).
                    let itself = |p: PlayerId| usize::from(env.this.is_some_and(|t| t.player == p && t.loc == Location::Hand && self.card_at(t).and_then(|id| self.card(id)).is_some_and(|c| !c.is_monster())));
                    ps.iter().map(|&p| self.players[p].free_monster_zones().min(self.field_room(p).saturating_sub(itself(p)))).sum()
                };
                st.stack.push(Value::Int(n as i32));
            }
            // Shift: the monsters the attacker could attack now.
            Op::AttackOptions => {
                let t = match self.attacking() {
                    Some((a, _)) if a.player == self.turn_player => {
                        let op = opponent(a.player);
                        self.attack_targets(a.idx)
                            .into_iter()
                            .filter_map(|t| match t {
                                AttackTarget::Monster(z) => Some(CardRef::monster(op, z)),
                                AttackTarget::Direct => None,
                            })
                            .collect()
                    }
                    _ => Vec::new(),
                };
                st.stack.push(Value::Cards(t));
            }
            Op::AttackTargetOf => {
                let t = match self.attacking() {
                    Some((_, AttackTarget::Monster(_))) => self.attack_target_ref().into_iter().collect(),
                    _ => Vec::new(),
                };
                st.stack.push(Value::Cards(t));
            }
            Op::EquippedToOf => {
                let of = cards(pop(st)?)?;
                let to: Vec<CardRef> = of.iter().filter_map(|&r| self.equipped_monster(r)).collect();
                st.stack.push(Value::Cards(to));
            }
            // The top n of each's Deck, top first (Cyber Jar).
            Op::TopOfDeck => {
                let n = match pop(st)? {
                    Value::Int(n) => n.max(0) as usize,
                    v => return Err(format!("`top_of_deck` of {v:?}")),
                };
                let Value::Players(ps) = pop(st)? else { return Err("top_of_deck: not players".into()) };
                let mut out = Vec::new();
                for p in ps {
                    let len = self.players[p].deck.len();
                    out.extend((len.saturating_sub(n)..len).rev().map(|k| CardRef::new(p, Location::Deck, k)));
                }
                st.stack.push(Value::Cards(out));
            }
            Op::LoadTarget => st.stack.push(Value::Cards(slot_get(&st.targets, arg(0) as u16))),
            Op::LoadOut => st.stack.push(Value::Cards(slot_get(&st.outs, arg(0) as u16))),
            Op::StoreOut => {
                let v = cards(pop(st)?)?;
                slot_set(&mut st.outs, arg(0) as u16, v);
            }
            Op::Paying => st.paying = arg(0) != 0,
            Op::Pop => {
                pop(st)?;
            }
            Op::Filter => {
                let from = match pop(st)? {
                    Value::Zones(zs) => zs.into_iter().flat_map(|(p, z)| self.zone_cards(p, z)).collect(),
                    Value::Cards(c) => c,
                    v => return Err(format!("`filter` of {v:?}")),
                };
                let mut out = Vec::new();
                // A Spell's effect doesn't see monsters unaffected by Spells
                // (Deepsea Warrior with "Umi").
                let spell = env.this.and_then(|t| self.card_at(t)).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell);
                for r in from {
                    if spell && !st.paying && self.spell_immune_from(r, env.me) {
                        continue;
                    }
                    if self.vm_eval_in(code, arg(0) as usize, &Env { it: Some(r), outer: env.it, ..*env }, st)?.is_some_and(|v| v.truthy()) {
                        out.push(r);
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            // As `Filter`, stopping at the first card it holds for.
            Op::Exists => {
                let from = match pop(st)? {
                    Value::Zones(zs) => {
                        let mut out: Vec<CardRef> = zs.iter().flat_map(|&(p, z)| self.zone_cards(p, z)).collect();
                        if let Some(&(p, _)) = zs.iter().find(|z| z.1 == zone_kind(Location::FieldZone))
                            && self.field_treated_as().is_some()
                        {
                            out.push(CardRef::new(p, Location::FieldZone, TREATED_FIELD));
                        }
                        out
                    }
                    Value::Cards(c) => c,
                    v => return Err(format!("`exists` of {v:?}")),
                };
                let spell = env.this.and_then(|t| self.card_at(t)).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell);
                let mut any = false;
                for r in from {
                    if spell && !st.paying && self.spell_immune_from(r, env.me) {
                        continue;
                    }
                    if self.vm_eval_in(code, arg(0) as usize, &Env { it: Some(r), outer: env.it, ..*env }, st)?.is_some_and(|v| v.truthy()) {
                        any = true;
                        break;
                    }
                }
                st.stack.push(Value::Int(any as i32));
            }
            Op::CardCode => st.stack.push(Value::Int(arg(0) as i32)),
            Op::TurnPlayer => st.stack.push(Value::Players(vec![self.turn_player])),
            Op::HandRevealed => {
                let shown = match pop(st)? {
                    Value::Players(ps) => ps.iter().any(|&p| self.hand_revealed(p)),
                    _ => false,
                };
                st.stack.push(Value::Int(shown as i32));
            }
            Op::TurnOf => {
                let whose = match pop(st)? {
                    Value::Players(ps) => ps.contains(&self.turn_player),
                    _ => false,
                };
                st.stack.push(Value::Int(whose as i32));
            }
            // Main Phase 1, nothing done in it yet (Cold Wave).
            Op::PhaseStart => st.stack.push(Value::Int((self.phase == Phase::Main1 && !self.phase_acted) as i32)),
            Op::InBattlePhase => {
                let whose = if i.args[0].int() == 1 {
                    match pop(st)? {
                        Value::Players(ps) => ps.contains(&self.turn_player),
                        _ => false,
                    }
                } else {
                    true
                };
                st.stack.push(Value::Int((self.phase == Phase::Battle && whose) as i32));
            }
            Op::InMainPhase => {
                let whose = if i.args[0].int() == 1 {
                    match pop(st)? {
                        Value::Players(ps) => ps.contains(&self.turn_player),
                        _ => false,
                    }
                } else {
                    true
                };
                st.stack.push(Value::Int((matches!(self.phase, Phase::Main1 | Phase::Main2) && whose) as i32));
            }
            // Past Main Phase 1 of their turn (Soul Exchange can't be
            // activated in Main Phase 2).
            Op::HadBattlePhase => {
                let Value::Players(ps) = pop(st)? else { return Err("had_battle_phase: not players".into()) };
                let past = ps.contains(&self.turn_player) && matches!(self.phase, Phase::Battle | Phase::Main2 | Phase::End);
                st.stack.push(Value::Int(past as i32));
            }
            // Last Will: a monster on their field went to their GY this turn.
            Op::LostMonster => {
                let Value::Players(ps) = pop(st)? else { return Err("monster_sent_to_graveyard: not players".into()) };
                let lost = self.grave_log.iter().any(|l| l.turn == self.turn && ps.contains(&l.owner) && l.from_monsters_of == Some(l.owner));
                st.stack.push(Value::Int(lost as i32));
            }
            Op::BattleAhead => {
                let Value::Players(ps) = pop(st)? else { return Err("can_battle: not players".into()) };
                let tp = self.turn_player;
                let ahead = ps.contains(&tp)
                    && self.turn > 1
                    && (self.phase == Phase::Battle
                        || matches!(self.phase, Phase::Draw | Phase::Standby | Phase::Main1) && !self.battle_phase_banned(tp) && !self.skips.contains(&(tp, Phase::Battle)));
                st.stack.push(Value::Int(ahead as i32));
            }
            Op::HasSummoned => {
                let Value::Players(ps) = pop(st)? else { return Err("has_summoned: not players".into()) };
                let did = ps.iter().any(|&p| self.players[p].summoned_this_turn);
                st.stack.push(Value::Int(did as i32));
            }
            Op::CanNormalSummon => {
                let Value::Players(ps) = pop(st)? else { return Err("can_normal_summon: not players".into()) };
                let can = ps.iter().any(|&p| self.can_summon_by_effect(p));
                st.stack.push(Value::Int(can as i32));
            }
            Op::Declared => {
                let kept = env.this.and_then(|t| self.kept_declaration(t, false));
                st.stack.push(Value::Int(st.declared.or(kept.map(|d| d as i32)).unwrap_or(-1)));
            }
            Op::Rolled => st.stack.push(Value::Int(st.rolled)),
            // Skull Lair: the Levels on the field, as a set.
            Op::LevelsOf => {
                let mut ls: Vec<i32> = cards(pop(st)?)?.into_iter().map(|r| self.level_of(r) as i32).filter(|&l| l > 0).collect();
                ls.sort_unstable();
                ls.dedup();
                st.stack.push(Value::Set(ls));
            }
            // De-Fusion: the materials of each Fusion Summoned monster, all
            // in the user's GY or none.
            Op::FusionMaterials => {
                let mut out = Vec::new();
                for r in cards(pop(st)?)? {
                    let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) else { continue };
                    let Some((_, mats)) = self.fusion_mats.iter().rev().find(|(f, _)| *f == t) else { continue };
                    let found: Vec<Option<CardRef>> = mats.iter().map(|&m| self.find(m).filter(|g| g.loc == Location::Grave && g.player == env.me)).collect();
                    if !found.is_empty() && found.iter().all(Option::is_some) {
                        out.extend(found.into_iter().flatten());
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            Op::Counters => {
                let n: u32 = cards(pop(st)?)?.into_iter().filter_map(|r| self.field_card(r)).map(|f| f.counters).sum();
                st.stack.push(Value::Int(n as i32));
            }
            Op::DamageStep => st.stack.push(Value::Int((self.in_damage_calc && self.attack.is_some()) as i32)),
            Op::LastBattleDamage => {
                let Value::Players(ps) = pop(st)? else { return Err("last_battle_damage: not players".into()) };
                let n = ps.first().map_or(0, |&p| self.last_battle_damage[p]);
                st.stack.push(Value::Int(n));
            }
            // Still in a GY, the last copy there (Vampire Baby).
            Op::BattleKills => {
                let at = cards(pop(st)?)?;
                let mut out = Vec::new();
                for r in at {
                    let Some(f) = self.field_card(r) else { continue };
                    for &(turn, owner, card) in &f.battle_kills {
                        if turn == self.turn
                            && let Some(i) = self.players[owner].graveyard.iter().rposition(|&c| c == card)
                        {
                            let g = CardRef::grave(owner, i);
                            if !out.contains(&g) {
                                out.push(g);
                            }
                        }
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            // This turn's, still in the GY.
            Op::HostTurns => {
                let n = cards(pop(st)?)?.first().and_then(|&r| self.field_card(r)).map_or(0, |f| f.host_turns as i32);
                st.stack.push(Value::Int(n));
            }
            Op::DestroyedInBattle | Op::SentByOpponent | Op::DestroyedByOpponent => {
                let Value::Players(ps) = pop(st)? else { return Err("not players".into()) };
                let battle = i.op == Op::DestroyedInBattle;
                let mut out = Vec::new();
                for l in &self.grave_log {
                    let hit = match i.op {
                        Op::DestroyedInBattle => l.battle,
                        Op::SentByOpponent => l.by == Some(1 - l.owner),
                        // Dark Necrofear: in its owner's own Monster Zone.
                        _ => l.destroyed_by == Some(1 - l.owner) && l.from_monsters_of == Some(l.owner),
                    };
                    let _ = battle;
                    if l.turn == self.turn && hit && ps.contains(&l.owner)
                        && let Some(k) = self.players[l.owner].graveyard.find(l.card)
                    {
                        out.push(CardRef::grave(l.owner, k));
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            Op::EquipsOf => {
                let at = cards(pop(st)?)?;
                let out = at.into_iter().flat_map(|r| self.equips_of(r).into_iter().map(|(_, eq)| eq)).collect();
                st.stack.push(Value::Cards(out));
            }
            Op::Except => {
                let b = cards(pop(st)?)?;
                let a = cards(pop(st)?)?;
                st.stack.push(Value::Cards(a.into_iter().filter(|r| !b.contains(r)).collect()));
            }
            Op::AttachedTo => {
                let mut to: Vec<CardRef> = cards(pop(st)?)?.into_iter().filter_map(|r| self.equipped_monster(r)).collect();
                to.dedup();
                st.stack.push(Value::Cards(to));
            }
            // Who controls them (owns them, off the field).
            Op::Controller => {
                let mut ps: Vec<PlayerId> = cards(pop(st)?)?.into_iter().map(|r| r.player).collect();
                ps.sort_unstable();
                ps.dedup();
                st.stack.push(Value::Players(ps));
            }
            Op::Count => {
                let n = cards(pop(st)?)?.len();
                st.stack.push(Value::Int(n as i32));
            }
            Op::Min | Op::Max => {
                let vals: Vec<i32> = cards(pop(st)?)?
                    .into_iter()
                    .filter_map(|r| match self.vm_prop(r, arg(0) as u16) {
                        Value::Int(n) => Some(n),
                        _ => None,
                    })
                    .collect();
                // None to compare: nothing equals it.
                let v = if i.op == Op::Min { vals.into_iter().min().unwrap_or(i32::MAX) } else { vals.into_iter().max().unwrap_or(i32::MIN) };
                st.stack.push(Value::Int(v));
            }
            Op::Prop => {
                let c = cards(pop(st)?)?;
                st.stack.push(c.first().map_or(Value::Int(0), |&r| self.vm_prop(r, arg(0) as u16)));
            }
            Op::Is => {
                let c = cards(pop(st)?)?;
                st.stack.push(Value::Int(c.first().is_some_and(|&r| self.vm_is(r, arg(0) as u16, env)) as i32));
            }
            Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let b = pop(st)?;
                let a = pop(st)?;
                let r = match (&a, &b) {
                    // `race == outer.race`: a Type both have.
                    (Value::Set(x), Value::Set(y)) if matches!(i.op, Op::Eq | Op::Ne) => x.iter().any(|n| y.contains(n)) == (i.op == Op::Eq),
                    (Value::Set(s), Value::Int(n)) | (Value::Int(n), Value::Set(s)) if matches!(i.op, Op::Eq | Op::Ne) => {
                        s.contains(n) == (i.op == Op::Eq)
                    }
                    _ => {
                        let (a, b) = (int(a)?, int(b)?);
                        match i.op {
                            Op::Eq => a == b,
                            Op::Ne => a != b,
                            Op::Lt => a < b,
                            Op::Le => a <= b,
                            Op::Gt => a > b,
                            _ => a >= b,
                        }
                    }
                };
                st.stack.push(Value::Int(r as i32));
            }
            Op::And | Op::Or => {
                let b = int(pop(st)?)?;
                let a = int(pop(st)?)?;
                st.stack.push(Value::Int(if i.op == Op::And { a & b } else { a | b }));
            }
            Op::Not => {
                let a = pop(st)?.truthy();
                st.stack.push(Value::Int(!a as i32));
            }
            Op::StopUnless => {
                if !pop(st)?.truthy() {
                    return Ok(Step::Ret(None));
                }
            }
            Op::Intersect => {
                let b = pop(st)?;
                let a = cards(pop(st)?)?;
                let kept = match b {
                    Value::Zones(zs) => a.into_iter().filter(|r| zs.contains(&(r.player, zone_kind(r.loc)))).collect(),
                    Value::Cards(c) => a.into_iter().filter(|r| c.contains(r)).collect(),
                    v => return Err(format!("`intersect` with {v:?}")),
                };
                st.stack.push(Value::Cards(kept));
            }
            Op::EventDestroys => st.stack.push(Value::Cards(self.would_destroy(env.event))),
            // A monster gone from its zone (destroyed by this effect,
            // Tributed for its cost) counts the ATK it had there face-up.
            Op::Sum => {
                let face_up_only = arg(0) as u16 & crate::script::op::SUM_FACE_UP != 0;
                let prop = arg(0) as u16 & !crate::script::op::SUM_FACE_UP;
                let mut total = 0;
                for r in cards(pop(st)?)? {
                    let left = self.left_atk.iter().rev().find(|l| l.at == r && !self.holds(r, l.card));
                    let gone = left.is_some() || r.loc == Location::Monster && self.field_card(r).is_none();
                    total += match left {
                        Some(l) if prop == 0 && (l.face_up || !face_up_only) => l.atk,
                        // Its DEF there (Mystik Wok).
                        Some(l) if prop == 1 && r.loc == Location::Monster => l.def,
                        // The Level it had there (Metamorphosis).
                        Some(l) if prop == 2 => i32::from(l.level),
                        // As printed, whatever it was on the field
                        // (Ring of Destruction's `original_atk`).
                        Some(_) if prop == 7 || prop == 8 => match self.vm_prop(r, prop) {
                            Value::Int(n) => n,
                            _ => 0,
                        },
                        _ if gone => 0,
                        _ => match self.vm_prop(r, prop) {
                            Value::Int(n) => n,
                            _ => 0,
                        },
                    };
                }
                st.stack.push(Value::Int(total));
            }
            Op::Mul | Op::Div | Op::Add | Op::Sub => {
                let b = int(pop(st)?)?;
                let a = int(pop(st)?)?;
                let v = match i.op {
                    Op::Mul => a.saturating_mul(b),
                    Op::Add => a.saturating_add(b),
                    Op::Sub => a.saturating_sub(b),
                    _ if b == 0 => 0,
                    _ => a.div_euclid(b),
                };
                st.stack.push(Value::Int(v));
            }
            Op::JumpUnless => {
                if !pop(st)?.truthy() {
                    st.pc = arg(0) as usize;
                }
            }
            Op::Jump => st.pc = arg(0) as usize,
            // Marked on the field, or marked as it left it this step (The
            // Immortal of Thunder in the GY).
            Op::Marked => {
                let marked = cards(pop(st)?)?.into_iter().any(|r| {
                    self.field_card(r).is_some_and(|f| f.marked) || self.tracked(r).is_some_and(|t| self.marked_left.contains(&t.uid))
                });
                st.stack.push(Value::Int(marked as i32));
            }
            Op::BattleDamageAmount => {
                let Value::Players(ps) = pop(st)? else { return Err("battle_damage_amount: not players".into()) };
                let n = match (self.in_damage_calc, self.battle_outcome()) {
                    (true, Some(o)) => ps.first().and_then(|&p| o.damage[p]).map_or(0, |(_, n)| n),
                    _ => 0,
                };
                st.stack.push(Value::Int(n));
            }
            Op::InMainPhase1 => st.stack.push(Value::Int((self.phase == Phase::Main1) as i32)),
            Op::TakesBattleDamage => {
                let Value::Players(ps) = pop(st)? else { return Err("takes_battle_damage: not players".into()) };
                let takes = ps.iter().any(|&p| self.would_take_battle_damage(p));
                st.stack.push(Value::Int(takes as i32));
            }
            Op::Lp => {
                let Value::Players(ps) = pop(st)? else { return Err("lp: not players".into()) };
                let lp = ps.first().map_or(0, |&p| self.players[p].lp);
                st.stack.push(Value::Int(lp));
            }
            // An equip card's (`this`) Standby Phases on its monster.
            Op::StandbyPhasesEquipped => {
                let n = env.this.and_then(|r| self.field_card(r)).map_or(0, |f| f.standbys as i32);
                st.stack.push(Value::Int(n));
            }
            // Like `name`: a face-down card's needs `face_up &`.
            Op::Archetype => {
                let c = cards(pop(st)?)?;
                let crate::script::load::Arg::Str(a) = &i.args[0] else { return Err("archetype: no name".into()) };
                let yes = c.first().is_some_and(|&r| self.in_archetype(r, a));
                st.stack.push(Value::Int(yes as i32));
            }
            Op::TurnsEquipped => {
                let c = cards(pop(st)?)?;
                let code = arg(0) as CardId;
                let n = c.first().map_or(-1, |&r| {
                    self.equips_of(r)
                        .into_iter()
                        .filter(|(id, _)| *id == code)
                        .filter_map(|(_, at)| self.field_card(at))
                        .map(|f| f.equip_turns as i32)
                        .max()
                        .unwrap_or(-1)
                });
                st.stack.push(Value::Int(n));
            }
            Op::Target
            | Op::Select
            | Op::Destroy
            | Op::Equip
            | Op::GainLp
            | Op::Damage
            | Op::SendToGraveyard
            | Op::SpecialSummon
            | Op::Flip
            | Op::Reveal
            | Op::Look
            | Op::NormalSummonOrSet
            | Op::Draw
            | Op::ReturnToHand
            | Op::Banish
            | Op::ChangePosition
            | Op::FusionSummon
            | Op::FusionSummonBanish
            | Op::FusionSummonTributed
            | Op::ChoosePlayer
            | Op::AddToHand
            | Op::DestroyAt
            | Op::CannotAttackNextTurn
            | Op::HalveThenDouble
            | Op::Discard
            | Op::Tribute
            | Op::Random
            | Op::ReorderDeckTop
            | Op::SetAtk
            | Op::TakeControl
            | Op::TakeControlBattle
            | Op::TakeControlKeep
            | Op::TakeControlYours
            | Op::NegateEffect
            | Op::NegateActivation
            | Op::NegateSummon
            | Op::CannotActivate
            | Op::PayLp
            | Op::CallCoin
            | Op::RitualSummon
            | Op::RollDieByOpp
            | Op::SetAtkTurn
            | Op::LoseLp
            | Op::TossCoins
            | Op::RollDie
            | Op::NoBattleDamage
            | Op::EndBattlePhase
            | Op::GiveControl
            | Op::SwapAtkDef
            | Op::ToDeckTop
            | Op::ToDeck
            | Op::SetCard
            | Op::SkipNext
            | Op::KeepPosition
            | Op::NegateTurn
            | Op::NoSpellTraps
            | Op::NoPositionChanges
            | Op::SwitchControl
            | Op::EquipMonster
            | Op::Declare
            | Op::AskOpp
            | Op::BanishUntil
            | Op::Retarget
            | Op::MoveEquip
            | Op::SecondBattlePhase
            | Op::LockZones
            | Op::ToOppDeck
            | Op::ResetDiscarded
            | Op::Borrow
            | Op::SummonAsMonsters
            | Op::ShuffleZones
            | Op::RedirectAttack
            | Op::Mark
            | Op::Unmark
            | Op::SummonAtStandby
            | Op::AddCounter
            | Op::ShuffleDeck
            | Op::ToDeckBottom
            | Op::DestroyAtBattleEnd
            | Op::NegateAttack
            | Op::ToOtherHand
            | Op::Ask
            | Op::BoostTurn
            | Op::BoostLasting
            | Op::CollectEquips
            | Op::ForceActivate
            | Op::GraveBanishFromField
            | Op::ChangeAttacker
            | Op::DestroyAtDamageEnd
            | Op::PlaceFaceUp
            | Op::BoostScaled
            | Op::ReverseAtkDef
            | Op::DestroyInstead
            | Op::NoSummons
            | Op::Grant
            | Op::Later
            | Op::NoBattleDamageTurn
            | Op::BattleProofTurn
            | Op::SummonTokens
            | Op::TributeAsOwn
            | Op::NoBattlePhase
            | Op::SetAtkBattle
            | Op::SetStats
            | Op::NoDamageUntil
            | Op::ApplyToOther
            | Op::BattleOwn
            | Op::NotDestroyedByAnswered
            | Op::SelectLevelSum
            | Op::FaceDownSafe
            | Op::ExtraAttack
            | Op::LaterThisTurn
            | Op::Act
            | Op::TurnRule
            | Op::AsTrapMonster
            | Op::PiercingTurn
            | Op::DirectTurn
            | Op::SwapDeckGrave
            | Op::TrapFromHand
            | Op::Condemn
            | Op::RearrangeFaceDown
            | Op::RollOff
            | Op::RollDieAgain
            | Op::Remember
            | Op::MakeDirect
            | Op::ProtectSet
            | Op::AdvanceTurnCount
            | Op::SkipDraws
            | Op::ToDeckFaceUp
            | Op::ChooseEffect
            | Op::SetBaseStats
            | Op::LaterDraw
            | Op::RegisterBattleDamage
            | Op::StruggleEnd
            | Op::LastTurn
            | Op::AddShield => {
                st.pc = i.at;
                return Ok(Step::Action(i));
            }
            // Read by `script_choices` only.
            Op::TargetAsk => {}
            op => return Err(format!("header instruction `{}` in code", op.name())),
        }
        Ok(Step::Next)
    }

    /// The scripted effect's conditions beyond its trigger (Trap Hole:
    /// 1000 or more ATK).
    pub(super) fn script_conditions_hold(
        &self,
        eff: &EffectDecl,
        me: PlayerId,
        this: Option<CardRef>,
        trigger_card: Option<CardRef>,
    ) -> bool {
        self.script_conditions_for(eff, me, this, trigger_card, News::default())
    }

    /// [`Self::script_conditions_hold`], with what else the event was (a
    /// sigil's).
    pub(super) fn script_conditions_for(&self, eff: &EffectDecl, me: PlayerId, this: Option<CardRef>, trigger_card: Option<CardRef>, news: News) -> bool {
        let Some(id) = this.and_then(|r| self.card_at(r)) else { return true };
        let Some((s, i)) = self.script_of(eff, id) else { return true };
        let env = Env { news, ..Env::of(me, this, trigger_card) };
        s.effects[i].conditions.iter().all(|&a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false))
    }

    /// Who the targets of a scripted effect can be: a Spell or Trap doesn't
    /// target itself (De-Spell); a monster can (Man-Eater Bug).
    fn script_targetable(&self, source: CardRef, cands: Vec<CardRef>) -> Vec<CardRef> {
        let spell_trap_source = self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.kind != CardKind::Monster);
        cands.into_iter().filter(|&c| !spell_trap_source || c != source).collect()
    }

    /// Run the activation code with `picks` as its targets, actions left
    /// undone. `bind`: the picks were made already (resolving): take them
    /// as they are.
    fn script_plan(&self, s: &CardScript, e: &EffectScript, env: &Env, source: CardRef, picks: &[CardRef], bind: bool) -> Plan {
        self.script_plan_as(s, e, env, source, picks, bind, false)
    }

    /// [`Duel::script_plan`]; `opp_stop`: a `target(..., by = $opp)` with
    /// no pick yet is a choice (the opponent's), not passed over.
    #[allow(clippy::too_many_arguments)]
    fn script_plan_as(&self, s: &CardScript, e: &EffectScript, env: &Env, source: CardRef, picks: &[CardRef], bind: bool, opp_stop: bool) -> Plan {
        let mut st = VmState { declared: env.declared.map(i32::from), ..VmState::default() };
        let Some(start) = e.activation else { return Plan::Done(st) };
        st.pc = start as usize;
        let mut used = 0;
        // Cards a cost takes away (Blast Juggler Tributing itself): they
        // can't be targeted after.
        let mut gone: Vec<CardRef> = Vec::new();
        loop {
            let step = match self.vm_step(&s.bytes, &mut st, env) {
                Ok(s) => s,
                Err(_) => return Plan::Fail,
            };
            match step {
                Step::Next => {}
                Step::Ret(_) => return Plan::Done(st),
                Step::Action(i) => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let take = |st: &mut VmState| st.stack.pop();
                    match i.op {
                        // A target, or a cost's pick (Tribute to the
                        // Doomed's discard): chosen as it activates.
                        Op::Target | Op::Select => {
                            // Spell Shield Type-8: none may be picked now.
                            let may_skip = i.op == Op::Select
                                && i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0
                                && take(&mut st).is_some_and(|v| v.truthy());
                            // Its cost isn't paid: no picks for it.
                            if i.op == Op::Select && self.waived.get() {
                                take(&mut st);
                                take(&mut st);
                                st.stack.push(Value::Cards(Vec::new()));
                                continue;
                            }
                            // A set of counts: exactly one of them (Skull
                            // Lair: a Level on the field).
                            let (count, sizes, cands) = match (take(&mut st), take(&mut st)) {
                                (Some(Value::Int(n)), Some(Value::Cards(c))) => (n.max(0) as usize, Vec::new(), c),
                                (Some(Value::Set(s)), Some(Value::Cards(c))) => {
                                    let mut s: Vec<usize> = s.into_iter().filter(|&n| n > 0).map(|n| n as usize).collect();
                                    s.sort_unstable();
                                    s.dedup();
                                    (s.last().copied().unwrap_or(0), s, c)
                                }
                                _ => return Plan::Fail,
                            };
                            let flags = i.args[if i.op == Op::Target { 1 } else { 0 }].int() as u16;
                            // `up_to`: the last pick, so the picks left are all its;
                            // `optional`, from none.
                            let optional = may_skip || i.op == Op::Target && flags & crate::script::op::TARGET_OPTIONAL != 0;
                            let up_to = flags & TARGET_UP_TO != 0 || optional;
                            let min = if optional { 0 } else if up_to { 1.min(count) } else if let Some(&s) = sizes.first() { s } else { count };
                            let count = if (up_to || !sizes.is_empty()) && picks.len() > used { (picks.len() - used).min(count) } else { count };
                            // The picks made must be one of the counts.
                            if !sizes.is_empty() && picks.len() > used && !sizes.contains(&count) {
                                return Plan::Fail;
                            }
                            // Left out, with picks to come after it.
                            let after = if may_skip { picks_after(&s.bytes, st.pc) } else { 0 };
                            let none_last = after == 0 && may_skip && !bind && env.skipping && picks.len() <= used;
                            let left_out = none_last || after > 0
                                && if bind {
                                    picks.len().saturating_sub(used) <= after
                                } else {
                                    picks.get(used).map_or(env.skipping, |p| !cands.contains(p))
                                };
                            let chosen = if left_out {
                                Vec::new()
                            } else if bind {
                                let end = (used + count).min(picks.len());
                                let c = picks[used..end].to_vec();
                                used = end;
                                c
                            } else {
                                let tribute = i.op == Op::Select && flags & crate::script::op::SELECT_TRIBUTE != 0;
                                let cands: Vec<CardRef> = self.script_targetable(source, cands).into_iter().filter(|&c| !gone.contains(&c) && (!tribute || self.can_be_tributed(c))).collect();
                                // Lord of D.: cards that can't be targeted
                                // (a cost's pick doesn't target).
                                let by = self.card_at(source).unwrap_or_default();
                                let by_monster = self.card(by).is_some_and(|c| c.is_monster());
                                let cands: Vec<CardRef> = if i.op == Op::Target && !self.is_sigil(source) {
                                    cands.into_iter().filter(|&c| !self.untargetable_by(c, env.me) && !self.spell_trap_untargetable(c, env.me, by) && !(by_monster && self.turn_rule(rule::UNTARGETABLE_BY_MONSTERS, c))).collect()
                                } else {
                                    cands
                                };
                                // Mataza the Zapper: no target for what
                                // only takes control.
                                let takes = i.op == Op::Target && e.category & crate::script::op::category::CONTROL != 0 && !e.no_zone_needed;
                                let cands: Vec<CardRef> = if takes { cands.into_iter().filter(|&c| !self.control_locked(c)).collect() } else { cands };
                                // Soul Release: no card to banish from a GY
                                // nothing can be banished from (Kycoo the
                                // Ghost Destroyer, Necrovalley).
                                let cands: Vec<CardRef> = if i.op == Op::Target
                                    && (self.grave_banish_banned(env.me) || self.grave_locked(0) || self.grave_locked(1))
                                    && banishes_target(s, e, i.args[0].int() as u16)
                                {
                                    cands.into_iter().filter(|c| c.loc != Location::Grave || !self.grave_banish_banned(env.me) && !self.grave_locked(c.player)).collect()
                                } else {
                                    cands
                                };
                                // Soul Demolition: the opponent chooses it as
                                // the card is activated.
                                let by_opp = i.op == Op::Target && flags & crate::script::op::TARGET_BY_OPP != 0 && picks.len() <= used;
                                if by_opp && cands.len() < count {
                                    return Plan::Fail;
                                }
                                if by_opp && opp_stop {
                                    return Plan::Choice(cands, count, count, Vec::new());
                                }
                                if by_opp {
                                    cands[..count].to_vec()
                                } else {
                                if picks.len() <= used && count > 0 || picks.len() < used + count {
                                    let fits: Vec<usize> = sizes.iter().copied().filter(|&s| s <= cands.len()).collect();
                                    return if cands.len() < min || (!sizes.is_empty() && fits.is_empty()) { Plan::Fail } else { Plan::Choice(cands, min, count, fits) };
                                }
                                let mine = &picks[used..used + count];
                                if !mine.iter().all(|p| cands.contains(p)) {
                                    return Plan::Fail;
                                }
                                // Soul Exchange: as many of the monsters it
                                // lets the player Tribute as the pick takes.
                                if flags & crate::script::op::SELECT_TRIBUTE != 0 {
                                    let extras = self.tributable_extras(env.me);
                                    let must = cands.iter().filter(|c| extras.contains(c)).count().min(count);
                                    if mine.iter().filter(|c| extras.contains(c)).count() < must {
                                        return Plan::Fail;
                                    }
                                }
                                used += count;
                                mine.to_vec()
                                }
                            };
                            if i.op == Op::Target {
                                slot_set(&mut st.targets, i.args[0].int() as u16, chosen);
                            } else {
                                st.stack.push(Value::Cards(chosen));
                            }
                        }
                        // An LP cost: it can't be activated without the LP.
                        Op::PayLp => {
                            let (Some(Value::Int(n)), Some(Value::Players(who))) = (take(&mut st), take(&mut st)) else {
                                return Plan::Fail;
                            };
                            let half = i.args[0].int() as u16 & crate::script::op::PAY_LP_HALF != 0;
                            // Spell Economics: a Spell Card's activation costs no LP.
                            let activation = !self.field_card(source).is_some_and(|f| f.position.is_face_up()) && matches!(source.loc, Location::Hand | Location::SpellTrap | Location::FieldZone);
                            let free = activation && self.card_at(source).is_some_and(|id| self.spell_economics_for(env.me, id));
                            // The Jammers' LP too, till they are paid.
                            let decl = || {
                                let k = s.effects.iter().position(|x| std::ptr::eq(x, e))?;
                                self.card(self.card_at(source)?)?.effects.iter().find(|x| usize::from(x.script.effect) == k)
                            };
                            let extra = if self.lasting.sigils.extra_paid || self.no_sigils() { 0 } else { decl().map_or(0, |x| self.activation_lp(env.me, source, x)) };
                            if !half && !self.waived.get() && who.iter().any(|&p| !(free && p == env.me) && !self.can_pay_lp(p, n + if p == env.me { extra } else { 0 })) {
                                return Plan::Fail;
                            }
                        }
                        Op::Remember => {
                            if let Some(Value::Int(n)) = take(&mut st) {
                                st.declared = Some(n);
                            }
                        }
                        // Mask of Restrict: no Tributes, so no Tribute cost.
                        Op::Tribute if !self.waived.get() && self.no_tributes() => return Plan::Fail,
                        // Archfiend's Roar's monster Tributing itself.
                        Op::Tribute if !bind && !self.waived.get() && matches!(st.stack.last(), Some(Value::Cards(c)) if c.iter().any(|&r| !self.can_be_tributed(r))) => return Plan::Fail,
                        // Fewer counters than it takes (Legendary Flame Lord).
                        Op::Act if !bind && !self.waived.get() && !self.act_payable(&i, &st) => return Plan::Fail,
                        // Neither effect can be chosen.
                        Op::ChooseEffect if !bind && env.declared.is_none() && self.effect_choices(s, e, &i, env, source, &st).is_empty() => return Plan::Fail,
                        // Costs aren't paid while planning.
                        _ => {
                            let acted = self.plan_skip(&i, &mut st, env);
                            if matches!(i.op, Op::Tribute | Op::Discard | Op::SendToGraveyard | Op::Banish | Op::Destroy) {
                                // Its `$out` holds what it took, or would
                                // take (Catapult Turtle's Tributed
                                // monster, Enemy Controller's).
                                if let Some(Value::Cards(c)) = st.stack.last_mut() {
                                    c.clone_from(&acted);
                                }
                                if !self.waived.get() {
                                    gone.extend(acted);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// An action while planning: its operands taken off the stack and
    /// nothing done (a result of cards is pushed empty). The cards it
    /// would act on.
    fn plan_skip(&self, i: &Instr, st: &mut VmState, env: &Env) -> Vec<CardRef> {
        let take = |st: &mut VmState| st.stack.pop();
        match i.op {
            Op::Destroy
            | Op::SendToGraveyard
            | Op::SpecialSummon
            | Op::Flip
            | Op::ReturnToHand
            | Op::AddToHand
            | Op::Banish
            | Op::ChangePosition
            | Op::Discard
            | Op::Tribute
            | Op::TakeControl
            | Op::TakeControlBattle
            | Op::TakeControlKeep
            | Op::TakeControlYours
            | Op::NegateEffect
            | Op::NegateActivation
            | Op::NegateSummon => {
                let mut acted = match take(st) {
                    Some(Value::Cards(c)) => c,
                    _ => Vec::new(),
                };
                // Spiritualism's can't be negated.
                if matches!(i.op, Op::NegateEffect | Op::NegateActivation) {
                    acted.retain(|&r| !self.unnegatable_at(r));
                }
                // Mulligan's Offer: nothing from the Deck.
                if i.op == Op::AddToHand {
                    acted.retain(|&r| is_field(r.loc) || !self.cannot_add(r));
                }
                // Kycoo the Ghost Destroyer: nothing from a GY.
                if i.op == Op::Banish && self.grave_banish_banned(env.me) {
                    acted.retain(|r| r.loc != Location::Grave);
                }
                // Necrovalley.
                if i.op == Op::Banish {
                    acted.retain(|r| r.loc != Location::Grave || !self.grave_locked(r.player));
                }
                st.stack.push(Value::Cards(Vec::new()));
                acted
            }
            Op::Act => {
                Self::plan_act(i.args[0].int() as usize, st);
                Vec::new()
            }
            Op::TurnRule => Vec::new(),
            Op::Select | Op::Random | Op::Target => {
                if i.op == Op::Select && i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                    take(st);
                }
                take(st);
                take(st);
                if i.op != Op::Target {
                    st.stack.push(Value::Cards(Vec::new()));
                }
                Vec::new()
            }
            Op::Equip => {
                for _ in 0..3 {
                    take(st);
                }
                Vec::new()
            }
            Op::Reveal | Op::Look | Op::NormalSummonOrSet | Op::DestroyAt | Op::CannotAttackNextTurn | Op::HalveThenDouble | Op::DestroyInstead | Op::NotDestroyedByAnswered => {
                take(st);
                Vec::new()
            }
            Op::FusionSummon | Op::FusionSummonBanish | Op::FusionSummonTributed | Op::FaceDownSafe | Op::AsTrapMonster | Op::StruggleEnd => Vec::new(),
            Op::LaterDraw | Op::RegisterBattleDamage | Op::AddShield | Op::LastTurn => {
                take(st);
                Vec::new()
            }
            Op::SetBaseStats => {
                for _ in 0..3 {
                    take(st);
                }
                Vec::new()
            }
            Op::ExtraAttack | Op::LaterThisTurn => {
                take(st);
                Vec::new()
            }
            // Planning: all of them (some make the Levels: its target).
            Op::SelectLevelSum => {
                let c = match take(st) {
                    Some(Value::Cards(c)) => c,
                    _ => Vec::new(),
                };
                take(st);
                st.stack.push(Value::Cards(c));
                Vec::new()
            }
            // Planning: any player will do.
            Op::ChoosePlayer => {
                st.stack.push(Value::Players(vec![env.me]));
                Vec::new()
            }
            // Planning: all Heads.
            Op::TossCoins => {
                let n = take(st).and_then(|v| match v {
                    Value::Int(n) => Some(n),
                    _ => None,
                });
                st.stack.push(Value::Int(n.unwrap_or(0)));
                Vec::new()
            }
            Op::EndBattlePhase | Op::NegateAttack | Op::SwapDeckGrave | Op::MakeDirect | Op::ProtectSet | Op::ChooseEffect => Vec::new(),
            Op::PiercingTurn
            | Op::DirectTurn
            | Op::TrapFromHand
            | Op::Condemn
            | Op::RearrangeFaceDown
            | Op::Remember
            | Op::AdvanceTurnCount
            | Op::ToDeckFaceUp => {
                take(st);
                Vec::new()
            }
            // Planning: the opponent loses it by the least.
            Op::RollOff => {
                st.rolled = 2;
                st.stack.push(Value::Players(vec![opponent(env.me)]));
                Vec::new()
            }
            // Planning: yes.
            Op::Ask | Op::AskOpp => {
                st.stack.push(Value::Int(1));
                Vec::new()
            }
            Op::BanishUntil => {
                take(st);
                take(st);
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::SecondBattlePhase | Op::LockZones | Op::ResetDiscarded => Vec::new(),
            Op::Borrow | Op::SummonAsMonsters => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::ShuffleZones => {
                take(st);
                Vec::new()
            }
            Op::ToOppDeck => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::Retarget | Op::MoveEquip => {
                take(st);
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::RedirectAttack | Op::BattleOwn | Op::CollectEquips | Op::ChangeAttacker => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::DestroyAtDamageEnd => {
                take(st);
                Vec::new()
            }
            Op::PlaceFaceUp => match take(st) {
                Some(Value::Cards(c)) => {
                    st.stack.push(Value::Cards(Vec::new()));
                    c
                }
                _ => {
                    st.stack.push(Value::Cards(Vec::new()));
                    Vec::new()
                }
            },
            Op::BoostTurn | Op::BoostScaled => {
                take(st);
                Vec::new()
            }
            Op::BoostLasting => {
                take(st);
                take(st);
                Vec::new()
            }
            Op::SetStats => {
                for _ in 0..3 {
                    take(st);
                }
                Vec::new()
            }
            Op::ReverseAtkDef => Vec::new(),
            // Planning: the first (Skull Lair's lowest Level).
            Op::Declare => {
                // Blast Magician: planning as if the most were declared (or
                // what was, once it is), so a target is chosen for it.
                if i.args[0].int() as u16 & !(crate::script::op::declare::PAIR_BY_OPP | crate::script::op::declare::SECOND) == crate::script::op::declare::COUNT {
                    let max = match take(st) {
                        Some(Value::Int(n)) => n,
                        _ => 0,
                    };
                    let n = st.declared.unwrap_or(max);
                    st.declared = Some(n);
                    st.stack.push(Value::Int(n));
                } else if i.args[0].int() as u16 & !(crate::script::op::declare::PAIR_BY_OPP | crate::script::op::declare::SECOND) == crate::script::op::declare::LEVEL {
                    let max = match take(st) {
                        Some(Value::Int(n)) => n,
                        _ => 0,
                    };
                    st.stack.push(Value::Int(self.levels_on_field(max).first().map_or(0, |&l| l as i32)));
                } else {
                    st.stack.push(Value::Int(0));
                }
                Vec::new()
            }
            Op::EquipMonster => {
                for _ in 0..4 {
                    take(st);
                }
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::NoBattleDamage
            | Op::NoBattleDamageTurn
            | Op::NoDamageUntil
            | Op::ApplyToOther
            | Op::BattleProofTurn
            | Op::SwapAtkDef
            | Op::Mark
            | Op::Unmark
            | Op::SummonAtStandby
            | Op::AddCounter
            | Op::ShuffleDeck
            | Op::ToDeckBottom
            | Op::DestroyAtBattleEnd
            | Op::ToOtherHand
            | Op::SkipNext
            | Op::NegateTurn
            | Op::NoSpellTraps
            | Op::NoSummons
            | Op::ForceActivate
            | Op::GraveBanishFromField
            | Op::TributeAsOwn
            | Op::NoBattlePhase
            | Op::NoPositionChanges => {
                take(st);
                Vec::new()
            }
            Op::SummonTokens => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::SwitchControl => {
                take(st);
                take(st);
                Vec::new()
            }
            Op::Draw => {
                take(st);
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            Op::GiveControl | Op::ToDeckTop | Op::ToDeck | Op::SetCard => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            // Planning: a 1, which nothing is decided by.
            Op::RollDie | Op::RollDieAgain | Op::RollDieByOpp => {
                st.rolled = 1;
                st.stack.push(Value::Int(1));
                Vec::new()
            }
            // Planning: the call is right.
            Op::CallCoin => {
                st.stack.push(Value::Int(1));
                Vec::new()
            }
            Op::RitualSummon => {
                take(st);
                st.stack.push(Value::Cards(Vec::new()));
                Vec::new()
            }
            // Players or cards, and a number: `draw`, `damage`, `gain_lp`,
            // `reorder_deck_top`, `set_atk`.
            _ => {
                take(st);
                take(st);
                Vec::new()
            }
        }
    }

    /// The cards the chain link of the card at `at` would destroy if it
    /// resolved now (Fake Trap's `$event.destroys`): its resolution run
    /// without doing anything, every card a `destroy` gets counted (and
    /// every card a `select` could pick).
    fn would_destroy(&self, at: Option<CardRef>) -> Vec<CardRef> {
        let Some(at) = at else { return Vec::new() };
        let Some(link) = self.chain.iter().rev().find(|l| l.source == at && self.link_in_place(l)) else { return Vec::new() };
        let Some(eff) = self.link_effect(link) else { return Vec::new() };
        let Some((s, i)) = self.script_of(eff, link.card) else { return Vec::new() };
        let env = Env::of_link(link);
        let picks: Vec<CardRef> = link.targets.iter().map(|(r, _, _)| *r).collect();
        let mut st = match self.script_plan(&s, &s.effects[i], &env, link.source, &picks, true) {
            Plan::Done(st) => st,
            _ => VmState::default(),
        };
        self.follow_targets(link, &mut st);
        st.stack.clear();
        st.pc = s.effects[i].resolution as usize;
        let mut out = Vec::new();
        // A bound on the steps (the code has no loops; this is a guard).
        for _ in 0..10_000 {
            let i = match self.vm_step(&s.bytes, &mut st, &env) {
                Ok(Step::Next) => continue,
                Ok(Step::Action(i)) => i,
                _ => break,
            };
            let mut pos = i.at;
            let _ = decode(&s.bytes, &mut pos);
            st.pc = pos;
            match i.op {
                Op::Destroy => {
                    let c = match st.stack.pop() {
                        Some(Value::Cards(c)) => c,
                        _ => Vec::new(),
                    };
                    out.extend(c.iter().copied().filter(|r| is_field(r.loc)));
                    st.stack.push(Value::Cards(c));
                }
                // Any of them could be picked.
                Op::Select | Op::Random => {
                    if i.op == Op::Select && i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                        st.stack.pop();
                    }
                    st.stack.pop();
                    let c = st.stack.pop().unwrap_or(Value::Cards(Vec::new()));
                    st.stack.push(c);
                }
                _ => {
                    self.plan_skip(&i, &mut st, &env);
                }
            }
        }
        out
    }

    /// The link on the chain of the card at `at` would destroy 1 Spell or
    /// Trap, one it targets or answers (Curse of Royal): not all there are
    /// (Heavy Storm), even when that is one.
    fn destroys_one_spell_trap(&self, at: CardRef) -> bool {
        let Some(link) = self.chain.iter().rev().find(|l| l.source == at && self.link_in_place(l)) else { return false };
        let picked: Vec<CardRef> = self.targets_now(link).into_iter().flatten().chain(link.trigger_card).collect();
        let mut hit = self.would_destroy(Some(at));
        hit.retain(|&r| matches!(r.loc, Location::SpellTrap | Location::FieldZone) || self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| !c.is_monster()));
        hit.dedup();
        hit.len() == 1 && picked.contains(&hit[0])
    }

    /// The effects of a `choose_effect` that can be chosen now: each one
    /// whose condition holds, and that has what it targets.
    fn effect_choices(&self, s: &CardScript, e: &EffectScript, i: &Instr, env: &Env, source: CardRef, st: &VmState) -> Vec<u16> {
        let holds = |at: usize| self.vm_eval_in(&s.bytes, at, env, st).is_ok_and(|v| v.is_some_and(|v| v.truthy()));
        (0..2)
            .filter(|&k| holds(i.args[k as usize + 1].int() as usize))
            .filter(|&k| !matches!(self.script_plan(s, e, &Env { declared: Some(k), ..*env }, source, &[], false), Plan::Fail))
            .collect()
    }

    /// What the effect chosen as the link at `li` was activated targets
    /// (Dark Scorpion - Gorg the Strong): its candidates, and how many.
    pub(super) fn chosen_target_options(&self, li: usize) -> Option<(Vec<CardRef>, usize)> {
        let link = self.chain.get(li)?;
        link.declared?;
        let (s, i) = self.script_of(self.link_effect(link)?, link.card)?;
        let picks: Vec<CardRef> = link.targets.iter().map(|t| t.0).collect();
        match self.script_plan(&s, &s.effects[i], &Env::of_link(link), link.source, &picks, false) {
            Plan::Choice(cands, min, _, _) if min > 0 => Some((cands, min)),
            _ => None,
        }
    }

    /// Where a link's targets are now, in its order (rule
    /// `targets-are-cards`): a target that is a new card is nowhere.
    pub(super) fn targets_now(&self, l: &Link) -> Vec<Option<CardRef>> {
        l.targets.iter().map(|&(_, _, t)| self.find(t)).collect()
    }

    /// The target slots of a link's resolution, bound to the places its
    /// targets were chosen at: each moved to where that card is now, and
    /// dropped if it is a new card.
    fn follow_targets(&self, l: &Link, st: &mut VmState) {
        let now: Vec<(CardRef, Option<CardRef>)> = l.targets.iter().map(|&(r, _, t)| (r, self.find(t))).collect();
        for (_, cards) in &mut st.targets {
            *cards = cards.iter().filter_map(|r| now.iter().find(|(was, _)| was == r).and_then(|(_, n)| *n)).collect();
        }
    }

    /// Whether paying the cost at `start` surely takes one of the user's
    /// monsters off the field (a fixed card, not a pick): Magical
    /// Labyrinth's `tribute(this.equipped)`.
    fn cost_frees_zone(&self, code: &[u8], start: usize, env: &Env) -> bool {
        let env = &Env { costing: true, ..*env };
        let mut st = VmState { pc: start, ..Default::default() };
        for _ in 0..256 {
            match self.vm_step(code, &mut st, env) {
                Ok(Step::Next) => {}
                // A pick, all of them the user's monsters (Temple of the
                // Kings' Mystical Beast of Serket).
                Ok(Step::Action(i)) if i.op == Op::Select => {
                    let cands = st.stack.iter().rev().nth(1);
                    // A sigil's: some will do, what was picked is looked at
                    // after (Blue-Eyes Radiance: from the hand or field).
                    if env.this.is_some_and(|t| self.is_sigil(t)) {
                        return matches!(cands, Some(Value::Cards(c)) if c.iter().any(|r| r.loc == Location::Monster && r.player == env.me));
                    }
                    return matches!(cands, Some(Value::Cards(c)) if !c.is_empty() && c.iter().all(|r| r.loc == Location::Monster && r.player == env.me));
                }
                Ok(Step::Action(i)) if matches!(i.op, Op::Tribute | Op::SendToGraveyard | Op::Banish | Op::Destroy) => {
                    return matches!(st.stack.last(), Some(Value::Cards(c)) if c.iter().any(|r| r.loc == Location::Monster && r.player == env.me && self.field_card(*r).is_some()));
                }
                // One of these (Metamorphosis).
                Ok(Step::Action(i)) if i.op == Op::Select => {
                    let mut pos = i.at;
                    let _ = decode(code, &mut pos);
                    st.pc = pos;
                    if i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                        st.stack.pop();
                    }
                    st.stack.pop();
                }
                _ => return false,
            }
        }
        false
    }

    /// Every target list a scripted effect can be activated with (as
    /// `target_options`); empty when it can't be.
    /// What the link `l` could target instead of its one target: its
    /// effect's targets now, when its only choice is that one target.
    fn retargets(&self, l: &Link) -> Vec<CardRef> {
        let [(_, _, t)] = l.targets.as_slice() else { return Vec::new() };
        let now = self.find(*t);
        let Some(id) = self.card_at(l.source) else { return Vec::new() };
        let Some(eff) = self.card(id).and_then(|c| c.effects.get(l.effect)) else { return Vec::new() };
        let choices = self.script_choices(eff, id);
        if choices.len() != 1 || !choices[0].name.starts_with("target") {
            return Vec::new();
        }
        self.script_target_options(eff, l.player, l.source, l.trigger_card)
            .into_iter()
            .filter_map(|t| match t.as_slice() {
                [r] if Some(*r) != now => Some(*r),
                _ => None,
            })
            .collect()
    }

    /// The other monsters the Equip Card at `r` could be equipped to now
    /// (Tailor of the Fickle's "correct target"): an Equip Spell's own
    /// target, for its controller. A monster that is an Equip Card goes
    /// only on the monster whose effect equipped it, and a linked card
    /// isn't an Equip Card: none.
    pub(super) fn equip_targets(&self, r: CardRef) -> Vec<CardRef> {
        let Some(f) = self.field_card(r).filter(|f| r.loc == Location::SpellTrap && f.position.is_face_up() && !f.tie.link) else { return Vec::new() };
        let Some(now) = self.equipped_monster(r) else { return Vec::new() };
        let Some(card) = self.card(f.card).filter(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Equip)) else { return Vec::new() };
        // Its equip: the effect whose choice is its target.
        let Some(eff) = card.effects.iter().find(|e| {
            let choices = self.script_choices(e, f.card);
            choices.len() == 1 && choices[0].name.starts_with("target")
        }) else {
            return Vec::new();
        };
        // Snatch Steal lets its monster go as it moves: that frees a zone.
        let moving_control = f.tie.control;
        let mut out: Vec<CardRef> = self
            .script_target_options_as(eff, r.player, r, None, moving_control)
            .into_iter()
            .filter_map(|t| match t.as_slice() {
                [m] if *m != now && m.loc == Location::Monster && self.field_card(*m).is_some_and(|x| x.position.is_face_up()) => Some(*m),
                _ => None,
            })
            .collect();
        out.dedup();
        out
    }

    /// The effect of the card `id` that is its activation as a card: a
    /// free-chain one, used from the hand or Set (Double Spell's copy).
    pub(super) fn activation_effect(&self, id: CardId) -> Option<usize> {
        self.card(id)?.effects.iter().position(|e| matches!(e.trigger, Trigger::Activate | Trigger::Quick) && !e.field_effect && !e.from_grave && !e.from_hand && !e.from_deck)
    }

    /// Whether the Equip Spell at `at` (anywhere: Guardian Elma's in the
    /// GY) could be equipped to the monster at `to` by `me`: its own equip
    /// target would take it.
    pub(super) fn equip_fits(&self, at: CardRef, to: CardRef, me: PlayerId) -> bool {
        if to.loc != Location::Monster || !self.field_card(to).is_some_and(|f| f.position.is_face_up()) {
            return false;
        }
        // From a GY: not under Necrovalley, and with a zone to go to.
        if at.loc == Location::Grave && (self.grave_locked(at.player) || !self.room_for_spell_trap(me, false)) {
            return false;
        }
        if at.loc == Location::Deck && !self.room_for_spell_trap(me, false) {
            return false;
        }
        let Some(id) = self.card_at(at) else { return false };
        let Some(card) = self.card(id).filter(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Equip)) else { return false };
        let Some(eff) = card.effects.iter().find(|e| {
            let ch = self.script_choices(e, id);
            ch.len() == 1 && ch[0].name.starts_with("target")
        }) else {
            return false;
        };
        let Some((s, i)) = self.script_of(eff, id) else { return false };
        let env = Env::of(me, Some(at), None);
        matches!(self.script_plan(&s, &s.effects[i], &env, at, &[to], false), Plan::Done(_))
    }

    /// Whether Double Spell (`env.this`) could copy the Spell at `r`: its
    /// card activation could be made by `env.me` now, it isn't a Double
    /// Spell, and one that stays on the field has a zone (beside Double
    /// Spell's own, from the hand).
    fn copyable(&self, r: CardRef, env: &Env) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        let Some(c) = self.card(id).filter(|c| c.kind == CardKind::Spell) else { return false };
        if env.this.and_then(|t| self.card_at(t)) == Some(id) {
            return false;
        }
        let Some(e) = self.activation_effect(id) else { return false };
        use crate::card::Subtype;
        if c.subtypes.iter().any(|s| matches!(s, Subtype::Equip | Subtype::Continuous)) {
            let free = self.players[env.me].free_spell_trap_zones();
            let need = if env.this.is_some_and(|t| t.loc == Location::Hand) { 2 } else { 1 };
            if free < need {
                return false;
            }
        }
        let eff = c.effects[e].clone();
        !self.target_options(&eff, env.me, r, None).is_empty()
    }

    /// Set up the face-up card at `at` as equipped to (or linked with) the
    /// monster at `to`, as its own resolution would leave it: an Equip
    /// Spell's resolution runs with `to` as its target (its ATK/DEF, Snatch
    /// Steal's control), quietly (no events, nothing triggers); a card that
    /// links (Call of the Haunted) gets its link's ties. For a laid-out
    /// board (a seed). `Err`: `to` isn't a correct target for it.
    pub fn attach_equip(&mut self, at: CardRef, to: CardRef) -> Result<(), String> {
        let id = self.card_at(at).ok_or("no card there")?;
        let name = self.card(id).map(|c| c.name.clone()).unwrap_or_default();
        let equip_spell = self.card(id).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Equip));
        let effects = self.card(id).map(|c| c.effects.clone()).unwrap_or_default();
        if equip_spell {
            return self.equip_by_resolution(at, to, true, &mut Vec::new());
        }
        self.attach_link(at, to, &name, &effects)
    }

    /// The face-up Equip Spell at `at` equips the monster at `to` as its
    /// own resolution would, with `to` its target: `quiet` (a seed), with
    /// no events and nothing triggered; else as a card's effect would
    /// (Guardian Elma). `Err`: `to` isn't a correct target for it.
    pub(super) fn equip_by_resolution(&mut self, at: CardRef, to: CardRef, quiet: bool, out: &mut Vec<Event>) -> Result<(), String> {
        let id = self.card_at(at).ok_or("no card there")?;
        let name = self.card(id).map(|c| c.name.clone()).unwrap_or_default();
        let target = self.card_at(to).and_then(|m| self.card(m)).map(|c| c.name.clone()).unwrap_or_default();
        let effects = self.card(id).map(|c| c.effects.clone()).unwrap_or_default();
        {
            let eff = effects
                .iter()
                .find(|e| {
                    let ch = self.script_choices(e, id);
                    ch.len() == 1 && ch[0].name.starts_with("target")
                })
                .ok_or_else(|| format!("{name} has no equip target"))?;
            let (s, i) = self.script_of(eff, id).ok_or_else(|| format!("{name} has no script"))?;
            let env = Env::of(at.player, Some(at), None);
            // Checked against its candidates: a wrong target is refused.
            let mut st = match self.script_plan(&s, &s.effects[i], &env, at, &[to], false) {
                Plan::Done(st) => st,
                _ => return Err(format!("{target} isn't a correct target for {name}")),
            };
            slot_set(&mut st.targets, 0, vec![to]);
            st.stack.clear();
            st.pc = s.effects[i].resolution as usize;
            let mut ctx = Ctx::new(at.player, id, Some(at));
            let (spawned, happenings) = (self.spawned.len(), self.happenings.len());
            let before = self.effect_player.replace(at.player);
            let mut ev = Vec::new();
            loop {
                match self.vm_step(&s.bytes, &mut st, &env) {
                    Ok(Step::Next) => {}
                    Ok(Step::Action(ins)) => {
                        if !self.vm_action(&s.bytes, ins, &mut st, &mut ctx, &mut ev) {
                            break;
                        }
                    }
                    _ => break,
                }
            }
            self.effect_player = before;
            if quiet {
                self.spawned.truncate(spawned);
                self.happenings.truncate(happenings);
            } else {
                out.extend(ev);
            }
            self.picking = None;
            match self.field_card(at).and_then(|f| f.equipped_to) {
                Some(_) => Ok(()),
                None => Err(format!("{name} didn't equip to {target}")),
            }
        }
    }

    /// A card that links (Call of the Haunted, Spellbinding Circle) set up
    /// on the monster at `to` with its link's ties (a seed).
    fn attach_link(&mut self, at: CardRef, to: CardRef, name: &str, effects: &[EffectDecl]) -> Result<(), String> {
        let id = self.card_at(at).ok_or("no card there")?;
        // A link (Call of the Haunted, Spellbinding Circle): the ties its
        // `link(...)` gives.
        let mut flags = None;
        for eff in effects {
            let Some((s, i)) = self.script_of(eff, id) else { continue };
            let mut pos = s.effects[i].resolution as usize;
            while let Ok(ins) = decode(&s.bytes, &mut pos) {
                if ins.op == Op::Ret {
                    break;
                }
                if ins.op == Op::Equip {
                    flags = Some(ins.args[0].int() as u16);
                }
            }
            if flags.is_some() {
                break;
            }
        }
        let flags = flags.ok_or_else(|| format!("{name} doesn't equip or link"))?;
        use crate::script::op::{EQUIP_BOUND_DESTROYED, EQUIP_BOUND_LEAVES, EQUIP_CONTROL, EQUIP_LINK};
        let to_is = self.tracked(to);
        let f = self.field_card_mut(at).ok_or("no card there")?;
        f.equipped_to = to_is;
        f.tie = crate::state::Tie {
            link: flags & EQUIP_LINK != 0,
            control: flags & EQUIP_CONTROL != 0,
            bound_leaves: flags & EQUIP_BOUND_LEAVES != 0,
            bound_destroyed: flags & EQUIP_BOUND_DESTROYED != 0,
            banish_bound: false,
            ends_with: flags & crate::script::op::LINK_ENDS_WITH != 0,
        };
        Ok(())
    }

    pub(super) fn script_target_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>) -> Vec<Vec<CardRef>> {
        self.script_target_options_as(eff, me, source, trigger_card, false)
    }

    /// [`Self::script_target_options`]; `zone_freed`: a Monster Zone will
    /// be free when it goes on (Snatch Steal moved by Tailor of the
    /// Fickle gives its monster back first).
    fn script_target_options_as(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>, zone_freed: bool) -> Vec<Vec<CardRef>> {
        let _s = crate::prof::span("duel.target_options");
        let Some(id) = self.card_at(source) else { return Vec::new() };
        let Some((s, i)) = self.script_of(eff, id) else { return Vec::new() };
        let e = &s.effects[i];
        // Shield Breaker, amplified: no effect that would Summon a monster in
        // Defense Position is activated.
        if e.defense_summon && !self.is_sigil(source) && self.no_defense_summons(me) {
            return Vec::new();
        }
        let env = Env { news: self.news_of(source), ..Env::of(me, Some(source), trigger_card) };
        // What it must find to do anything (rule `requirements`).
        let free_ritual = self.ritual_spell_free(me, id);
        if !free_ritual && !e.requires.iter().all(|&a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false)) {
            return Vec::new();
        }
        // A Ritual Spell: the Ritual Monster in the hand, and the Levels to
        // Tribute for it.
        if let Some(code) = e.ritual.filter(|&c| c != 0)
            && !free_ritual
            && !self.ritual_possible(me, code)
        {
            return Vec::new();
        }
        // A Special Summon, or taking control, needs a Monster Zone for the
        // monster (Premature Burial, Snatch Steal, Change of Heart), or a
        // cost that empties one (Magical Labyrinth Tributes its monster).
        use crate::script::op::category::{CONTROL, FUSION, REVIVE};
        // Dark Magic Curtain: no card summons for its player the turn it
        // is activated, but its own.
        if (e.category & (REVIVE | FUSION) != 0 || e.ritual.is_some()) && self.special_locked(me, id) {
            return Vec::new();
        }
        // The Seal of Orichalcos: no Fusion Summon (from the Extra Deck).
        if e.category & FUSION != 0 && self.extra_locked(me) {
            return Vec::new();
        }
        // Jam Breeding Machine: its player summons its Tokens only.
        if (e.category & (REVIVE | FUSION) != 0 || e.ritual.is_some()) && self.summons_only(me).is_some() {
            return Vec::new();
        }
        // Spatial Collapse: a Spell/Trap in the hand takes a place itself.
        if (e.category & (REVIVE | CONTROL | FUSION) != 0 || e.tokens.is_some())
            && source.loc == Location::Hand
            && self.card(id).is_some_and(|c| !c.is_monster())
            && self.field_room(me) < 2
            && !e.activation.is_some_and(|a| self.cost_frees_zone(&s.bytes, a as usize, &env))
        {
            return Vec::new();
        }
        // Tokens (Multiply): not while they can't be summoned.
        if let Some(t) = e.tokens
            && (self.special_locked(me, id) || self.summon_banned(me, t) || !self.has_room(me, 0))
        {
            return Vec::new();
        }
        if e.category & (REVIVE | CONTROL) != 0
            && !zone_freed
            && !e.no_zone_needed
            && !eff.to_opponent
            && (if e.category & REVIVE != 0 { !self.has_room(me, 0) } else { self.players[me].free_monster_zone().is_none() || self.field_room(me) == 0 })
            && !e.activation.is_some_and(|a| self.cost_frees_zone(&s.bytes, a as usize, &env))
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut todo: Vec<Vec<CardRef>> = vec![Vec::new()];
        while let Some(prefix) = todo.pop() {
            match self.script_plan(&s, e, &env, source, &prefix, false) {
                Plan::Done(_) => {
                    if !self.is_sigil(source) || self.sigil_cost_leaves_a_way(eff, &s, e, &env, id, &prefix) {
                        out.push(prefix);
                    }
                }
                Plan::Fail => {}
                Plan::Choice(cands, min, max, sizes) => {
                    // An optional last target left out: done. A cost's pick
                    // left out: on to the targets.
                    if min == 0 {
                        match self.script_plan(&s, e, &Env { skipping: true, ..env }, source, &prefix, false) {
                            Plan::Choice(cands, min, _, _) if min > 0 => {
                                for comb in combinations(&cands, min).into_iter().rev() {
                                    let mut next = prefix.clone();
                                    next.extend(comb);
                                    todo.push(next);
                                }
                            }
                            Plan::Fail => {}
                            _ => out.push(prefix.clone()),
                        }
                    }
                    for k in (min.max(1)..=max.min(cands.len())).rev().filter(|k| sizes.is_empty() || sizes.contains(k)) {
                        for comb in combinations(&cands, k).into_iter().rev() {
                            let mut next = prefix.clone();
                            next.extend(comb);
                            todo.push(next);
                        }
                    }
                }
            }
            if out.len() >= MAX_OPTIONS {
                break;
            }
        }
        // A summon procedure needs a Monster Zone for the monster: with
        // none free, a Tribute from the field must make it (Valkyrion the
        // Magna Warrior may Tribute from the hand too).
        if eff.trigger == Trigger::Procedure && !eff.field_effect && !eff.to_opponent && self.players[me].free_monster_zone().is_none() {
            out.retain(|t| t.iter().any(|r| r.loc == Location::Monster));
        }
        // Kaiser Colosseum, Rivalry of Warlords: once those are gone.
        if eff.trigger == Trigger::Procedure && !eff.field_effect {
            let to = if eff.to_opponent { opponent(me) } else { me };
            out.retain(|t| !self.only_rides(to, id) && !self.cannot_place(to, id, true, t));
        }
        // Metalsilver Armor: not one monster but its own.
        if !self.is_sigil(source) && !out.iter().all(Vec::is_empty) {
            out.retain(|t| !matches!(t.get(self.script_cost_picks(eff, id, t.len())..), Some([r]) if self.cannot_target_one(me, *r)));
        }
        // Protector of the Sanctuary: not what would make a player draw who
        // can't, unless it is a monster's mandatory trigger (Morphing Jar
        // still flips; the draw just doesn't happen).
        let voluntary = eff.optional
            || self.card(id).is_some_and(|c| !c.is_monster())
            || matches!(
                eff.trigger,
                Trigger::Ignition | Trigger::Quick | Trigger::Procedure | Trigger::Happened | Trigger::CardActivated | Trigger::OpponentActivates | Trigger::OpponentAttack
            );
        if voluntary {
            out.retain(|t| !self.activation_draw_barred(eff, me, source, trigger_card, t));
        }
        out
    }

    /// The picks a scripted effect asks for when activated, for the prompt
    /// (`Duel::choices`): one for each `target`, with its count.
    pub(super) fn script_choices(&self, eff: &EffectDecl, id: CardId) -> Vec<Choice> {
        let Some((s, i)) = self.script_of(eff, id) else { return Vec::new() };
        let Some(start) = s.effects[i].activation else { return Vec::new() };
        let mut out = Vec::new();
        let mut pos = start as usize;
        let mut last = 1;
        // The number before it, and whether `last` was pushed just now: for a
        // pick that may be left out, that is `true`, not how many (Shovel).
        let (mut before, mut just_pushed) = (1, false);
        // An optional target's question (`optional = "..."`).
        let mut ask = String::new();
        while let Ok(ins) = decode(&s.bytes, &mut pos) {
            if ins.op == Op::Select && just_pushed && ins.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                last = before;
            }
            just_pushed = ins.op == Op::PushInt || just_pushed && ins.op == Op::TargetAsk;
            match ins.op {
                Op::Ret => break,
                Op::PushInt => (before, last) = (last, ins.args[0].int()),
                // Skull Lair: any of a set of counts (`levels_of`).
                Op::LevelsOf => last = -1,
                // A cost's pick, made as it activates (the cards to discard).
                Op::Select if last < 0 => {
                    out.push(Choice {
                        name: format!("cost{}", out.len() + 1),
                        min: 1,
                        max: Some(usize::MAX),
                        prompt: select_prompt(&s.bytes, ins.at, 1, true),
                        select: ins.args[0].int() as u16 & crate::script::op::TARGET_SELECT != 0,
                    });
                    last = 1;
                }
                Op::Select => {
                    let up_to = ins.args[0].int() as u16 & TARGET_UP_TO != 0;
                    let none_too = ins.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0;
                    out.push(Choice {
                        name: format!("cost{}", out.len() + 1),
                        min: if none_too { 0 } else if up_to { 1 } else { last as usize },
                        max: (up_to || none_too).then_some(last as usize),
                        prompt: if ask.is_empty() { select_prompt(&s.bytes, ins.at, last as usize, up_to) } else { std::mem::take(&mut ask) },
                        select: ins.args[0].int() as u16 & crate::script::op::TARGET_SELECT != 0,
                    });
                }
                Op::TargetAsk => {
                    if let Some(crate::script::load::Arg::Str(q)) = ins.args.first() {
                        ask = q.clone();
                    }
                }
                // The opponent's own pick (Soul Demolition): not this player's.
                Op::Target if ins.args[1].int() as u16 & crate::script::op::TARGET_BY_OPP != 0 => {}
                Op::Target => {
                    let flags = ins.args[1].int() as u16;
                    let select = flags & crate::script::op::TARGET_SELECT != 0;
                    let (min, max) = if flags & crate::script::op::TARGET_OPTIONAL != 0 {
                        (0, Some(last))
                    } else if flags & crate::script::op::TARGET_UP_TO != 0 {
                        (1, Some(last))
                    } else {
                        (last, None)
                    };
                    out.push(Choice {
                        name: format!("target{}", ins.args[0].int()),
                        min: min as usize,
                        max: max.map(|m| m as usize),
                        prompt: std::mem::take(&mut ask),
                        select,
                    });
                }
                _ => {}
            }
        }
        // Serial Spell's copy pays no cost: it picks no cards for one.
        if self.serial_copy || self.waived.get() {
            out.retain(|c| !c.name.starts_with("cost"));
        }
        out
    }


    /// Once the cost of a sigil's effect takes `picks` (its first ones), it
    /// can still do what it must: a card to Special Summon is left, with a
    /// zone for it (Dragon Lord's Decree).
    fn sigil_cost_leaves_a_way(&self, eff: &EffectDecl, s: &CardScript, e: &EffectScript, env: &Env, id: CardId, picks: &[CardRef]) -> bool {
        let paid = &picks[..self.script_cost_picks(eff, id, picks.len())];
        if paid.is_empty() {
            return true;
        }
        let freed = paid.iter().filter(|r| r.loc == Location::Monster && r.player == env.me).count();
        if e.category & crate::script::op::category::REVIVE != 0 && !e.no_zone_needed && !self.has_room(env.me, freed) {
            return false;
        }
        let was = self.paying_with.replace(paid.to_vec());
        let ok = e.requires.iter().all(|&a| self.vm_pred(&s.bytes, a as usize, env).unwrap_or(false));
        self.paying_with.replace(was);
        ok
    }

    /// Whether the effect has a cost to pay that something else can take the
    /// place of: not one its effect or targets read, nor a choice made in it.
    pub(super) fn cost_can_be_waived(&self, eff: &EffectDecl, id: CardId, me: PlayerId, source: CardRef) -> bool {
        let Some((s, i)) = self.script_of(eff, id) else { return false };
        let e = &s.effects[i];
        let Some(start) = e.activation.filter(|_| !e.cost_feeds && !eff.is_fusion()) else { return false };
        let _ = (me, source);
        let mut pos = start as usize;
        let mut pays = false;
        while let Ok(ins) = decode(&s.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::ChooseEffect | Op::Declare => return false,
                Op::PayLp | Op::Tribute | Op::Discard | Op::SendToGraveyard | Op::Banish | Op::ReturnToHand | Op::ToDeck | Op::LpAmount | Op::Destroy => pays = true,
                Op::Act => pays |= crate::script::op::calls::ACTS.get(ins.args[0].int() as usize).is_some_and(|c| c.0 != "needs"),
                _ => {}
            }
        }
        pays
    }

    /// How many of an activation's picks are its cost's (they come before
    /// its targets): not shown as targets.
    /// `picks`: how many there are.
    pub(super) fn script_cost_picks(&self, eff: &EffectDecl, id: CardId, picks: usize) -> usize {
        let (costs, targets): (Vec<Choice>, Vec<Choice>) = self.script_choices(eff, id).into_iter().partition(|c| c.name.starts_with("cost"));
        // A count from a set (Skull Lair): every pick is the cost's. One
        // that may be left out: every pick but the targets.
        if costs.iter().any(|c| c.max == Some(usize::MAX) || c.min == 0) {
            return picks.saturating_sub(targets.iter().map(|c| c.min).sum());
        }
        costs.iter().map(|c| c.min).sum::<usize>().min(picks)
    }

    /// The LP amounts the cost of the link at `li` lets its player choose
    /// (`lp_amount`: Bark of Dark Ruler), if it has one: its code is run up
    /// to it, which acts on nothing.
    pub(super) fn lp_amount_options(&self, li: usize) -> Option<Vec<i32>> {
        let link = self.chain.get(li).filter(|l| !l.cost_free)?;
        let eff = self.link_effect(link)?;
        let (s, i) = self.script_of(eff, link.card)?;
        let start = s.effects[i].activation?;
        let env = Env::of_link(link);
        let mut st = VmState { pc: start as usize, ..Default::default() };
        loop {
            let mut pos = st.pc;
            let ins = decode(&s.bytes, &mut pos).ok()?;
            if ins.op == Op::LpAmount {
                let (step, n) = (ins.args[0].int() as i32, ins.args[1].int() as usize);
                let top = st.stack.iter().rev().take(n).filter_map(|v| if let Value::Int(x) = v { Some(*x) } else { None }).max()?;
                let most = ((top + step - 1).div_euclid(step) * step).min((self.players[link.player].lp - self.link_activation_lp(li)).div_euclid(step) * step);
                return Some((1..).map(|k| k * step).take_while(|&a| a <= most).collect());
            }
            match self.vm_step(&s.bytes, &mut st, &env).ok()? {
                Step::Next => {}
                _ => return None,
            }
        }
    }

    /// The cards the opponent may choose for the link at `li`'s
    /// `target(..., by = $opp)` now, and how many (Soul Demolition).
    pub(super) fn opp_target_options(&self, li: usize) -> Option<(Vec<CardRef>, usize)> {
        let link = self.chain.get(li)?;
        let eff = self.link_effect(link)?;
        let (s, i) = self.script_of(eff, link.card)?;
        let env = Env::of_link(link);
        let picks: Vec<CardRef> = link.targets.iter().map(|t| t.0).collect();
        match self.script_plan_as(&s, &s.effects[i], &env, link.source, &picks, false, true) {
            Plan::Choice(cands, min, _, _) if min > 0 => Some((cands, min)),
            _ => None,
        }
    }

    /// Pay the cost of the chain link at `li` as it is activated (rule `semicolon-is-the-cost`):
    /// its `cost:` runs, a pick in it taken from the link's chosen cards
    /// (they come first), up to its first target.
    /// What a `declare(race)` or `declare(attribute)` in the cost of the
    /// link at `li` offers, if its cost starts with one (Array of Revealing
    /// Light): declared as the card is activated.
    /// `skip`: the declarations already made (Abyssal Designator's
    /// Attribute, before its Type).
    pub(super) fn cost_declare_options(&self, li: usize, mut skip: usize) -> Option<(DeclareKind, Vec<String>, Vec<u16>)> {
        use crate::script::op::declare;
        let link = self.chain.get(li)?;
        let eff = self.link_effect(link)?;
        let (s, i) = self.script_of(eff, link.card)?;
        let start = s.effects[i].activation?;
        let env = Env::of_link(link);
        let mut st = VmState { pc: start as usize, ..Default::default() };
        let mut used = 0;
        loop {
            match self.vm_step(&s.bytes, &mut st, &env).ok()? {
                Step::Next => {}
                // A cost paid first (Mystik Wok's Tribute), the cards
                // picked for it known.
                Step::Action(ins) if ins.op == Op::Select => {
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    if ins.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                        st.stack.pop();
                    }
                    let Some(Value::Int(n)) = st.stack.pop() else { return None };
                    st.stack.pop();
                    let end = (used + n.max(0) as usize).min(link.targets.len());
                    st.stack.push(Value::Cards(link.targets[used..end].iter().map(|t| t.0).collect()));
                    used = end;
                }
                Step::Action(ins) if matches!(ins.op, Op::Tribute | Op::Discard | Op::SendToGraveyard | Op::Banish) => {
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let acted = self.plan_skip(&ins, &mut st, &env);
                    if let Some(Value::Cards(c)) = st.stack.last_mut() {
                        *c = acted;
                    }
                }
                Step::Action(ins) if ins.op == Op::Declare && skip > 0 => {
                    skip -= 1;
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    st.stack.push(Value::Int(0));
                }
                // Blast Magician: how many, as many as leave the targets it
                // picked allowed (the planner checks each number).
                Step::Action(ins) if ins.op == Op::Declare && ins.args[0].int() as u16 == declare::COUNT => {
                    let max = match st.stack.last() {
                        Some(Value::Int(n)) => *n,
                        _ => return None,
                    };
                    let picks: Vec<CardRef> = link.targets.iter().map(|t| t.0).collect();
                    let values: Vec<u16> = (1..=max.max(0) as u16)
                        .filter(|&k| matches!(self.script_plan(&s, &s.effects[i], &Env { declared: Some(k), ..env }, link.source, &picks, false), Plan::Done(_)))
                        .collect();
                    let labels = values.iter().map(|k| k.to_string()).collect();
                    return (!values.is_empty()).then_some((DeclareKind::Option, labels, values));
                }
                Step::Action(ins) if ins.op == Op::Declare => {
                    let raw = ins.args[0].int() as u16;
                    let any = raw & declare::ANY != 0;
                    let (kind, all): (DeclareKind, &[&str]) = match raw & !(declare::SECOND | declare::ANY) {
                        declare::RACE if any => (DeclareKind::Race, &crate::effects::ALL_RACES),
                        declare::ATTRIBUTE if any => (DeclareKind::Attribute, &crate::effects::ALL_ATTRIBUTES),
                        declare::RACE => (DeclareKind::Race, &crate::effects::RACES),
                        declare::ATTRIBUTE => (DeclareKind::Attribute, &crate::effects::ATTRIBUTES),
                        // Poison of the Old Man: which of its effects.
                        declare::OPTION => {
                            let crate::script::load::Arg::Str(q) = &ins.args[1] else { return None };
                            let labels: Vec<String> = q.split('|').map(str::to_string).collect();
                            let n = labels.len() as u16;
                            return Some((DeclareKind::Option, labels, (0..n).collect()));
                        }
                        _ => return None,
                    };
                    return Some((kind, all.iter().map(|s| s.to_string()).collect(), (0..all.len() as u16).collect()));
                }
                // Mind Crush: a card name, declared as it is activated (the
                // value: 1 for a Monster Card's).
                Step::Action(ins) if ins.op == Op::Act && crate::script::op::calls::ACTS.get(ins.args[0].int() as usize).is_some_and(|c| c.0 == "declare_name") => {
                    let monsters = matches!(st.stack.last(), Some(Value::Int(n)) if *n != 0);
                    if link.declared_name.is_none() {
                        return Some((DeclareKind::Name, Vec::new(), vec![u16::from(monsters)]));
                    }
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    st.stack.pop();
                    st.stack.pop();
                }
                // Already chosen (a declaration answered it).
                Step::Action(ins) if ins.op == Op::ChooseEffect && skip > 0 => {
                    skip -= 1;
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                }
                // Don Zaloog: the effects that can be activated.
                Step::Action(ins) if ins.op == Op::ChooseEffect => {
                    let crate::script::load::Arg::Str(q) = &ins.args[0] else { return None };
                    let labels: Vec<&str> = q.split('|').collect();
                    let open = self.effect_choices(&s, &s.effects[i], &ins, &env, link.source, &st);
                    let names = open.iter().map(|&k| labels.get(k as usize).copied().unwrap_or_default().to_string()).collect();
                    return (!open.is_empty()).then_some((DeclareKind::Option, names, open));
                }
                _ => return None,
            }
        }
    }

    /// The Spell Counters the cost of the link at `li` removes as its first
    /// step, or the next after a number declared (Blast Magician): whose
    /// field, how many, and the card if it is from one
    /// (`remove_spell_counters`, not `remove_field_spell_counters`: Mega Ton
    /// Magical Cannon).
    pub(super) fn counter_cost(&self, li: usize) -> Option<(PlayerId, u32, Option<CardRef>)> {
        let link = self.chain.get(li)?;
        let eff = self.link_effect(link)?;
        let (s, i) = self.script_of(eff, link.card)?;
        let start = s.effects[i].activation?;
        let env = Env::of_link(link);
        if link.cost_free {
            return None;
        }
        let mut st = VmState { pc: start as usize, ..Default::default() };
        let act = |ins: &Instr| crate::script::op::calls::ACTS.get(ins.args[0].int() as usize).map(|c| c.0);
        let mut declared = self.cost_declared.iter();
        loop {
            match self.vm_step(&s.bytes, &mut st, &env).ok()? {
                Step::Next => {}
                Step::Action(ins) if ins.op == Op::Declare && ins.args[0].int() as u16 == crate::script::op::declare::COUNT => {
                    let d = i32::from(*declared.next()?);
                    let mut pos = ins.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    st.stack.pop();
                    st.stack.push(Value::Int(d));
                    st.declared = Some(d);
                }
                Step::Action(ins) if ins.op == Op::Act && matches!(act(&ins), Some("remove_field_spell_counters" | "remove_spell_counters")) => {
                    let n = match st.stack.last() {
                        Some(Value::Int(n)) => (*n).max(0) as u32,
                        _ => return None,
                    };
                    return match st.stack.iter().rev().nth(1) {
                        Some(Value::Players(ps)) => Some((ps.first().copied().unwrap_or(link.player), n, None)),
                        Some(Value::Cards(c)) => c.first().map(|&r| (link.player, n, Some(r))),
                        _ => None,
                    };
                }
                _ => return None,
            }
        }
    }

    pub(super) fn script_pay(&mut self, li: usize, ev: &mut Vec<Event>) {
        let Some(link) = self.chain.get(li).cloned().filter(|l| !l.cost_free) else { return };
        let Some(eff) = self.link_effect(&link).cloned() else { return };
        let Some((s, i)) = self.script_of(&eff, link.card) else { return };
        let Some(start) = s.effects[i].activation else { return };
        let env = Env::of_link(&link);
        let picks: Vec<CardRef> = link.targets.iter().map(|(r, _, _)| *r).collect();
        let mut st = VmState { pc: start as usize, ..Default::default() };
        let mut ctx = Ctx::new(link.player, link.card, Some(link.source));
        ctx.paying = true;
        ctx.free_lp = link.card_activation && self.spell_economics_for(link.player, link.card);
        // Array of Revealing Light: what was declared as it was activated.
        ctx.declared = std::mem::take(&mut self.cost_declared);
        let mut used = 0;
        // A Fusion effect's picks (the Fusion Monster, its materials): a
        // cost reads them (The Light - Hex-Sealed Fusion Tributes them).
        if eff.is_fusion() {
            slot_set(&mut st.targets, 0, picks.clone());
            slot_set(&mut st.targets, 1, picks.clone());
        }
        let before = self.effect_player.replace(link.player);
        let paying = std::mem::replace(&mut self.lasting.sigils.paying, true);
        loop {
            let Ok(step) = self.vm_step(&s.bytes, &mut st, &env) else { break };
            match step {
                Step::Next => {}
                Step::Ret(_) => break,
                // A target: the cards chosen for it, and on to what comes
                // after (a cost that reads it: Sword of the Soul-Eater);
                // usually only the end.
                Step::Action(i) if i.op == Op::Target => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let flags = i.args[1].int() as u16;
                    let count = match st.stack.pop() {
                        Some(Value::Int(n)) if flags & (TARGET_UP_TO | crate::script::op::TARGET_OPTIONAL) == 0 => n.max(0) as usize,
                        _ => picks.len().saturating_sub(used),
                    };
                    st.stack.pop();
                    let end = (used + count).min(picks.len());
                    slot_set(&mut st.targets, i.args[0].int() as u16, picks[used..end].to_vec());
                    used = end;
                }
                // Which effect: the link keeps it.
                Step::Action(i) if i.op == Op::ChooseEffect => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let d = ctx.declared.pop();
                    st.declared = d.map(i32::from);
                    self.chain[li].declared = d;
                }
                // A number the link keeps (Pandemonium).
                Step::Action(i) if i.op == Op::Remember => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let n = match st.stack.pop() {
                        Some(Value::Int(n)) => n.max(0),
                        _ => 0,
                    };
                    st.declared = Some(n);
                    self.chain[li].declared = Some(n as u16);
                }
                Step::Action(i) if i.op == Op::Select => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let optional = i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0;
                    if optional {
                        st.stack.pop();
                    }
                    let count = match st.stack.pop() {
                        // Enemy Controller: nothing Tributed.
                        Some(Value::Int(_)) if optional && { let after = picks_after(&s.bytes, st.pc); after > 0 && picks.len() - used <= after } => 0,
                        Some(Value::Int(n)) => n.max(0) as usize,
                        // Skull Lair: one of a set of counts, the rest of
                        // the picks (planning checked it is one).
                        Some(Value::Set(_)) => picks.len().saturating_sub(used),
                        _ => 0,
                    };
                    st.stack.pop();
                    let end = (used + count).min(picks.len());
                    st.stack.push(Value::Cards(picks[used..end].to_vec()));
                    used = end;
                }
                // Mind Crush: the name was declared as it was activated.
                Step::Action(i) if i.op == Op::Act && link.declared_name.is_some() && crate::script::op::calls::ACTS.get(i.args[0].int() as usize).is_some_and(|c| c.0 == "declare_name") => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    st.stack.pop();
                    st.stack.pop();
                }
                Step::Action(i) => {
                    if !self.vm_action(&s.bytes, i, &mut st, &mut ctx, ev) {
                        break;
                    }
                }
            }
        }
        self.effect_player = before;
        self.lasting.sigils.paying = paying;
        if let Some(l) = self.chain.get_mut(li) {
            l.cost_outs = st.outs.into_iter().filter(|(_, refs)| refs.iter().any(|r| r.loc == Location::Grave)).collect();
        }
    }

    /// Resolve a scripted link: fill its target slots from the cards
    /// chosen (those still there), then run its resolution. `false`: it
    /// stopped for the player's answer.
    pub(super) fn script_resolve(&mut self, link: &Link, eff: &EffectDecl, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let Some((s, i)) = self.script_of(eff, link.card) else { return true };
        self.lasting.resolving = link.is.map(|t| t.uid);
        // Necrovalley: an effect that would move a card in a GY is negated.
        if link.trigger != Trigger::Procedure && !self.is_sigil(link.source) && self.grave_lock_negates(link, eff) {
            ev.push(Event::Negated { player: link.player, card: link.card, by: None });
            return true;
        }
        let env = Env { declared: link.declared, ..Env::of_ctx(ctx) };
        let picks: Vec<CardRef> = link.targets.iter().map(|(r, _, _)| *r).collect();
        self.waived.set(link.cost_free);
        let plan = self.script_plan(&s, &s.effects[i], &env, link.source, &picks, true);
        self.waived.set(false);
        let mut st = match plan {
            Plan::Done(st) => st,
            _ => VmState::default(),
        };
        // Slot 0: every pick as made (Polymerization's Fusion Monster and
        // materials, which come from the engine, not a `target`).
        slot_set(&mut st.targets, 0, picks);
        // Each target where it is now: the card itself, followed if it
        // moved within the field (Ring of Destruction's target taken by
        // Enemy Controller), gone if it is a new card (rule
        // `targets-are-cards`). A cost's output keeps the places its cards
        // left (Catapult Turtle's `left`).
        self.follow_targets(link, &mut st);
        // A card its cost sent from the hand or Deck: where it went.
        for (k, refs) in &link.cost_outs {
            if slot_get(&st.outs, *k).iter().any(|r| matches!(r.loc, Location::Hand | Location::Deck)) {
                slot_set(&mut st.outs, *k, refs.clone());
            }
        }
        st.stack.clear();
        st.pc = s.effects[i].resolution as usize;
        st.declared = link.declared.map(i32::from);
        // What its cost took off the field, as it was (Catapult Turtle).
        self.left_atk.extend(link.left.iter().copied());
        // The name it declared as it was activated (Mind Crush).
        if link.declared_name.is_some() {
            self.lasting.declared_name = link.declared_name;
        }
        self.script_run(link, eff, st, ctx, ev)
    }

    /// Run a link's code from where `st` is. `false`: it stopped for the
    /// player's answer (the link goes back on the chain, its VM in
    /// `vm_suspended`).
    pub(super) fn script_run(&mut self, link: &Link, eff: &EffectDecl, mut st: VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let Some((s, _)) = self.script_of(eff, link.card) else { return true };
        let mut env = Env::of_ctx(ctx);
        let before = self.effect_player.replace(link.player);
        let before_link = self.effect_link.replace((link.is, link.targets.iter().map(|&(_, _, t)| t).collect()));
        let before_card = self.lasting.effect_card.replace(link.card);
        let applying = std::mem::replace(&mut self.lasting.sigils.applying, link.by_group);
        loop {
            if self.is_over() {
                break;
            }
            let step = match self.vm_step(&s.bytes, &mut st, &env) {
                Ok(step) => step,
                Err(e) => {
                    debug_assert!(false, "YGOScript card {} at {}: {e}", link.card, st.pc);
                    break;
                }
            };
            match step {
                Step::Next => {}
                Step::Ret(_) => break,
                Step::Action(i) => {
                    // Unmarked Grave: asked before a monster is banished.
                    let asks = self.grave_asks(super::graves::GraveFrom::Effect, true, |d| {
                        d.vm_action(&s.bytes, i.clone(), &mut st.clone(), &mut ctx.clone(), &mut Vec::new());
                    });
                    if asks {
                        st.pc = i.at;
                    }
                    let muted = self.lasting.unmarked.mute(true);
                    let goes_on = !asks && self.vm_action(&s.bytes, i, &mut st, ctx, ev);
                    self.lasting.unmarked.mute(muted);
                    if !goes_on {
                        self.effect_player = before;
                        self.effect_link = before_link;
                        self.lasting.effect_card = before_card;
                        self.lasting.sigils.applying = applying;
                        self.vm_suspended = Some((st, ctx.clone()));
                        self.chain.push(link.clone());
                        return false;
                    }
                    // A summon procedure's card is now the monster.
                    env.this = ctx.this;
                }
            }
        }
        self.effect_player = before;
        self.effect_link = before_link;
        self.lasting.effect_card = before_card;
        self.lasting.sigils.applying = applying;
        true
    }

    /// Some cards whose Levels make exactly `level` (The Puppet Magic of
    /// Dark Ruler).
    pub(super) fn level_sum_fine(&self, set: &[CardRef], level: i32) -> bool {
        !set.is_empty() && set.iter().map(|r| self.level_of(*r) as i32).sum::<i32>() == level
    }

    /// Whether `picked` (among `cands`) can grow into cards whose Levels
    /// make exactly `level`.
    pub(super) fn level_sum_completes(&self, cands: &[CardRef], picked: &[CardRef], level: i32) -> bool {
        let rest: Vec<CardRef> = cands.iter().copied().filter(|r| !picked.contains(r)).collect();
        let n = rest.len().min(16);
        (0u32..1 << n).any(|mask| {
            let mut set = picked.to_vec();
            set.extend((0..n).filter(|k| mask >> k & 1 == 1).map(|k| rest[k]));
            self.level_sum_fine(&set, level)
        })
    }

    /// An action of a cost can be paid now, its operands on the stack:
    /// enough counters to remove.
    fn act_payable(&self, i: &Instr, st: &VmState) -> bool {
        let name = crate::script::op::calls::ACTS.get(i.args[0].int() as usize).map(|a| a.0);
        match (name, st.stack.as_slice()) {
            (Some("remove_counters"), [.., Value::Cards(c), Value::Int(n)]) => !c.is_empty() && c.iter().all(|&r| self.field_card(r).is_some_and(|f| f.counters as i32 >= *n)),
            (Some("needs"), [.., Value::Cards(c)]) => !c.is_empty(),
            (Some("pay_coins"), [.., Value::Players(p), Value::Int(n)]) => p.iter().all(|&p| self.coins(p) as i32 >= *n),
            _ => true,
        }
    }

    /// A player holding a winning hand (Exodia's pieces), or with a
    /// face-up card whose condition holds (Destiny Board): they win.
    pub(super) fn check_win(&mut self, ev: &mut Vec<Event>) {
        if self.is_over() {
            return;
        }
        for p in [self.turn_player, opponent(self.turn_player)] {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                if !self.field_card(r).is_some_and(|f| f.position.is_face_up()) || self.negated_at(r) {
                    continue;
                }
                let Some(s) = self.card_at(r).and_then(|id| self.db.script_arc(id)) else { continue };
                let env = Env::of(p, Some(r), None);
                if s.effects.iter().filter_map(|e| e.win).any(|a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false)) {
                    self.finish(DuelResult::Win { winner: p, reason: WinReason::CardEffect }, ev);
                    return;
                }
            }
            for k in 0..self.players[p].hand.len() {
                let r = CardRef::hand(p, k);
                let Some(id) = self.card_at(r) else { continue };
                let Some(s) = self.db.script_arc(id) else { continue };
                let env = Env::of(p, Some(r), None);
                if s.effects.iter().filter_map(|e| e.win).any(|a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false)) {
                    self.finish(DuelResult::Win { winner: p, reason: WinReason::CardEffect }, ev);
                    return;
                }
            }
        }
    }

    /// Special Summon the card at `r` to `p`'s field in `position`: the
    /// zone, if it was.
    #[allow(clippy::too_many_arguments)]
    /// The coins the effect of chain link `link` tossed, final: all Heads
    /// if Proton Blast said so; kept for Lucky Chance and Proton Blast.
    fn coin_results(&mut self, link: Option<usize>, results: &mut [bool]) {
        let Some(k) = link else { return };
        if self.lasting.all_heads.contains(&k) {
            results.iter_mut().for_each(|h| *h = true);
        }
        match self.lasting.coin_log.iter_mut().find(|(l, _)| *l == k) {
            Some((_, log)) => log.extend_from_slice(results),
            None => self.lasting.coin_log.push((k, results.to_vec())),
        }
    }

    /// Monsters on the field went back to their owners' hands (now at
    /// `returned`): the face-up cards watching for it trigger, once
    /// (Spring of Rebirth, Spirit's Invitation).
    fn monsters_returned(&mut self, returned: &[CardRef]) {
        if returned.is_empty() {
            return;
        }
        // Each of them, for a sigil's "each time a monster is returned".
        for &r in returned {
            self.sigils_hear(crate::script::op::event::MONSTER_RETURNED, r.player, 0, Some(r), News::default());
        }
        for p in 0..2 {
            let refs: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .collect();
            for at in refs {
                let Some(card) = self.field_card(at).filter(|f| f.position.is_face_up()).map(|f| f.card) else { continue };
                // Each of its effects for it (Criosphinx has one for each
                // player's monsters).
                let effects: Vec<(usize, EffectDecl)> = self.card(card).map(|c| c.effects.iter().cloned().enumerate().filter(|(_, e)| e.trigger == Trigger::MonsterReturned).collect()).unwrap_or_default();
                for (k, eff) in effects {
                    let whose = players_for(eff.whose, p);
                    let first = returned.iter().copied().find(|&r| whose.contains(&r.player) && self.script_conditions_hold(&eff, p, Some(at), Some(r)));
                    if let Some(r) = first.filter(|_| !(matches!(at.loc, Location::SpellTrap | Location::FieldZone) && self.unresolved(at))) {
                        self.spawn_effect(p, at, card, k, Some(r));
                    }
                }
            }
        }
    }

    /// The Equip Spell Card `equip` of `player`'s was equipped to a monster
    /// (`left`: one that was equipped left the field): the face-up cards
    /// watching for it trigger, once for cards that do so at the same time
    /// (Morale Boost).
    /// Any Equip Card counts, as in ygopro (Union Monsters and monsters
    /// equipped by an effect too; rule `morale-boost`).
    pub(super) fn equip_news(&mut self, player: PlayerId, _equip: CardId, left: bool) {
        let trigger = if left { Trigger::EquipCardLeft } else { Trigger::EquipCardEquipped };
        for p in 0..2 {
            let refs: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .collect();
            for at in refs {
                let Some(card) = self.field_card(at).filter(|f| f.position.is_face_up()).map(|f| f.card) else { continue };
                let Some(c) = self.card(card) else { continue };
                let effects: Vec<usize> = c.effects.iter().enumerate().filter(|(_, e)| e.trigger == trigger && players_for(e.whose, p).contains(&player)).map(|(i, _)| i).collect();
                for effect in effects {
                    let is = self.tracked(at);
                    if self.spawned.iter().any(|t| matches!(t, Todo::Effect(x) if x.is == is && x.effect == effect)) {
                        continue;
                    }
                    self.spawn_effect(p, at, card, effect, None);
                }
            }
        }
    }

    /// The card `card` (`is`) went from `from` to its owner's Deck: face-up
    /// from the field, its `returned_to_deck(this)` trigger activates
    /// there (Serpentine Princess).
    pub(super) fn returned_to_deck(&mut self, from: CardRef, card: CardId, is: Tracked) {
        let face_up = from.loc == Location::Monster && self.left_atk.iter().rev().find(|l| l.at == from && l.card == card).is_some_and(|l| l.face_up);
        if !face_up {
            return;
        }
        let Some(at) = self.find(is) else { return };
        self.spawn_trigger(at, card, Trigger::ReturnedToDeck, None);
    }

    pub(super) fn vm_special_summon(&mut self, p: PlayerId, r: CardRef, position: Position, fusion: bool, by: CardId, procedure: bool, ev: &mut Vec<Event>) -> Option<usize> {
        self.players[p].free_monster_zone()?;
        // Level Up!: as if by its own procedure, Summoning conditions
        // ignored.
        let free = self.free_summon;
        // A Spirit can't be Special Summoned; Dark Paladin only by a Fusion
        // Summon.
        if !free && self.card_at(r).is_some_and(|id| {
            self.summon_rule(id, crate::script::op::summon_rule::NO_SPECIAL_SUMMON).is_some()
                || !fusion && self.summon_rule(id, crate::script::op::summon_rule::FUSION_SUMMON_ONLY).is_some()
        }) {
            return None;
        }
        // Chaos Emperor Dragon: by its own summon, or the card that names it.
        if !procedure
            && !free
            && self.card_at(r).is_some_and(|id| {
                self.summon_rule(id, crate::script::op::summon_rule::NO_REVIVAL).is_some() && !self.db.script(id).is_some_and(|s| s.special_only.contains(&by))
            })
        {
            return None;
        }
        // Archlord Zerato: only by its own procedure.
        if !procedure && !free && self.card_at(r).is_some_and(|id| self.summon_rule(id, crate::script::op::summon_rule::OWN_PROCEDURE_ONLY).is_some()) {
            return None;
        }
        // Dark Ruler Ha Des: not from the GY; Tyrant Dragon: only with its
        // Tribute paid.
        if r.loc == Location::Grave
            && !free
            && let Some(id) = self.card_at(r)
            && (self.summon_rule(id, crate::script::op::summon_rule::NOT_FROM_GRAVEYARD).is_some()
                || self.summon_rule(id, crate::script::op::summon_rule::TRIBUTE_FROM_GRAVEYARD).is_some() && !self.grave_tribute_paid.contains(&r))
        {
            return None;
        }
        // Dark Magic Curtain: no other Summons this turn. Jam Breeding
        // Machine: only its Tokens.
        if self.special_locked(p, by) || self.card_at(r).is_some_and(|c| if self.sigil_name(by) == Some("dragonriders") { self.summon_barred(p, c) } else { self.summon_banned(p, c) }) {
            return None;
        }
        // Shield Breaker, amplified.
        if !position.is_attack() && self.no_defense_summons(p) {
            return None;
        }
        // The Seal of Orichalcos: nothing from the Extra Deck.
        if r.loc == Location::Extra && self.extra_locked(p) {
            return None;
        }
        // Prohibition: a card with its name can't be summoned.
        if self.prohibitions() && self.prohibited_at(r) {
            return None;
        }
        // Kaiser Colosseum, Gravekeeper's Chief, Rivalry of Warlords.
        if self.card_at(r).is_some_and(|c| self.card(c).is_some_and(|c| c.is_monster()) && self.cannot_place(p, c, position.is_face_up(), &[])) {
            return None;
        }
        // A Union Monster that was an Equip Card.
        let union_used = self.field_card(r).filter(|_| r.loc == Location::SpellTrap).and_then(|f| f.union_used);
        let owner = self.owner_of(r);
        // Dismounted, it is still a monster that leaving banishes.
        let banish_leaving = self.field_card(r).is_some_and(|f| f.banish_leaving);
        let (moved, proper) = self.take(r, ev)?;
        if banish_leaving {
            self.lasting.banish_leaving.retain(|&u| u != moved.uid);
        }
        let card = moved.id;
        if let Some(i) = self.foreign.iter().position(|&(c, _)| c == moved.uid) {
            self.foreign.remove(i);
        }
        // Summoned by the card its summon condition names (Harpie Lady
        // Sisters by Elegant Egotist): properly.
        let proper = proper || self.db.script(card).is_some_and(|s| s.special_only.contains(&by));
        // Light of Intervention: face-up instead of Set.
        let position = if !position.is_face_up() && self.no_sets() { Position::FaceUpDefense } else { position };
        let zone = self.place_monster(p, moved, position).expect("a free zone");
        // From a GY (Card of Safe Return): whose, and whether a chain still
        // has links to resolve after this one (its "when" misses then).
        if r.loc == Location::Grave {
            self.note_raised(p, r.player, moved);
            self.from_grave.push((moved.uid, r.player, !self.chain.is_empty()));
        }
        // Vampire Lord: a Zombie from there stays one.
        let zombie = if r.loc == Location::Grave && r.player != p && self.grave_is_zombie(r.player) { crate::effects::RACES.iter().position(|&x| x == "zombie").map(|i| i as u8) } else { None };
        // Embodiment of Apophis: a monster, still a Trap Card.
        let trap_monster = self.trap_monster_next.take().filter(|_| self.card(card).is_some_and(|c| c.kind == CardKind::Trap));
        if let Some(m) = self.players[p].monsters[zone].as_mut() {
            m.trap_monster = trap_monster;
            m.union_used = union_used;
            m.special = true;
            m.revived = r.loc == Location::Grave;
            m.also_race = zombie;
            m.raised_by = (r.loc == Location::Grave && r.player != p).then_some(p);
            m.banish_leaving = banish_leaving;
            m.summoned_by = Some(by);
            m.proper = proper || fusion || procedure || free;
            // Another player's card (Parasite Paracide drawn by the
            // opponent, a monster revived from their GY): still theirs.
            if owner != p {
                m.owner = Some(owner);
            }
        }
        if fusion {
            self.lasting.sigils.how.push((moved.uid, crate::script::op::summon::FUSION));
            ev.push(Event::FusionSummon { player: p, card, zone });
        } else {
            ev.push(Event::SpecialSummon { player: p, card, zone });
        }
        // By its summon procedure (Larvae Moth), it can still be negated
        // (Solemn Judgment); by a card's effect, it is summoned.
        let r = CardRef::monster(p, zone);
        // In face-down Defense Position: Set (Shadow of Eyes answers it).
        if !position.is_face_up() {
            self.happenings.push(Happening::Set { at: r, card });
            self.sigils_hear(crate::script::op::event::SET, p, 0, Some(r), super::sigils::News::default());
        }
        self.players[p].summoned_this_turn = true;
        self.lasting.special_summons.retain(|&(_, t)| t == self.turn);
        self.lasting.special_summons.push((p, self.turn));
        self.spawned.push(if procedure { Todo::WouldSummon { r, card, kind: SummonKind::Special } } else { Todo::SummonDone { r, card, kind: SummonKind::Special } });
        Some(zone)
    }

    /// Turn the face-down monster at `r` face-up in `position`; its FLIP
    /// effect starts.
    fn vm_flip(&mut self, r: CardRef, position: Position, effects: bool, ev: &mut Vec<Event>) {
        let turn = self.turn;
        let Some(m) = self.field_card_mut(r).filter(|m| !m.position.is_face_up()) else { return };
        m.position = position;
        m.flipped_turn = Some(turn);
        let card = m.card;
        ev.push(Event::Flip { player: r.player, zone: r.idx, card });
        if position.is_attack() {
            ev.push(Event::PositionChanged { player: r.player, zone: r.idx, position });
        }
        if effects {
            self.spawn_trigger(r, card, Trigger::Flip, None);
        }
        self.spawn_trigger(r, card, Trigger::TurnedFaceUp, None);
        self.mark_flipped(r);
        self.position_triggers(r, Position::FaceDownDefense, position);
    }

    /// Carry out an action. `false`: it waits for the player's answer.
    /// The step's slots that point into a pile it took cards from move up
    /// with the cards after them (Painful Choice: the pick, once the rest
    /// left the Deck).
    fn vm_action(&mut self, code: &[u8], i: Instr, st: &mut VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        self.pile_taken.clear();
        self.lasting.batch += 1;
        self.leave_unaffected(&i, st, ctx);
        let done = self.vm_act(code, i, st, ctx, ev);
        self.opp_milled.clear();
        self.lasting.opp_from_hand.clear();
        for r in std::mem::take(&mut self.pile_taken) {
            for (_, refs) in st.outs.iter_mut().chain(st.targets.iter_mut()) {
                // Gone from there (Cyber Jar's revealed cards, once
                // summoned).
                refs.retain(|q| *q != r);
                for q in refs.iter_mut().filter(|q| q.player == r.player && q.loc == r.loc && q.idx > r.idx) {
                    q.idx -= 1;
                }
            }
        }
        done
    }

    /// The action `i` of a card's effect does nothing to a monster it doesn't
    /// affect (Blue-Eyes Radiance), but may still pick it. A cost isn't an
    /// effect; an Equip Card is equipped to it all the same (its effects
    /// aren't applied: `immune_to`).
    fn leave_unaffected(&self, i: &Instr, st: &mut VmState, ctx: &Ctx) {
        let Some(by) = ctx.this.filter(|_| !ctx.paying && !matches!(i.op, Op::Select | Op::Random | Op::Target | Op::Equip | Op::EquipMonster | Op::MoveEquip)) else { return };
        let spares = |r: CardRef| r != by && (self.unaffected(r) || self.spell_trap_immune(r, ctx.me, ctx.card));
        if self.is_sigil(by) || !(0..2).any(|p| (0..MONSTER_ZONES).any(|z| spares(CardRef::monster(p, z)))) {
            return;
        }
        for v in &mut st.stack {
            if let Value::Cards(c) = v {
                c.retain(|&r| !spares(r));
            }
        }
    }

    fn vm_act(&mut self, code: &[u8], i: Instr, st: &mut VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let mut pos = i.at;
        let _ = decode(code, &mut pos);
        st.pc = pos;
        let mut pop = || st.stack.pop();
        let cards = |v: Option<Value>| match v {
            Some(Value::Cards(c)) => c,
            _ => Vec::new(),
        };
        let int = |v: Option<Value>| match v {
            Some(Value::Int(n)) => n,
            _ => 0,
        };
        let me = ctx.me;
        match i.op {
            Op::Select => {
                // `up_to`: from 1 to the count (The Cheerful Coffin); the
                // player stops with `Pass`.
                let up_to = i.args[0].int() as u16 & TARGET_UP_TO != 0;
                // `select = true`: shown even with one choice.
                let always = i.args[0].int() as u16 & crate::script::op::TARGET_SELECT != 0;
                // `by = $opp`: the opponent picks, always, from cards shown
                // to them.
                let by_opp = i.args[0].int() as u16 & crate::script::op::SELECT_BY_OPP != 0;
                let picker = if by_opp { opponent(me) } else { me };
                let always = always || by_opp;
                if i.args[0].int() as u16 & crate::script::op::SELECT_OPTIONAL != 0 {
                    pop();
                }
                let count = int(pop()).max(0) as usize;
                let mut cands = cards(pop());
                // Necrovalley: not from the GY while there are others.
                if cands.iter().any(|r| r.loc != Location::Grave) {
                    cands.retain(|r| r.loc != Location::Grave || !self.grave_locked(r.player));
                }
                if i.args[0].int() as u16 & crate::script::op::SELECT_TRIBUTE != 0 {
                    cands.retain(|&r| self.can_be_tributed(r));
                }
                // Soul Exchange: Tributing, the picker must take the
                // opponent's monsters it lets them, as many as it can.
                if i.args[0].int() as u16 & crate::script::op::SELECT_TRIBUTE != 0 {
                    let extras: Vec<CardRef> = self.tributable_extras(picker).into_iter().filter(|r| cands.contains(r)).collect();
                    if extras.len() >= count.min(cands.len()) && !extras.is_empty() {
                        cands = extras;
                    } else if !ctx.pick_done {
                        for r in extras {
                            if !ctx.picked.contains(&r) {
                                ctx.picked.push(r);
                            }
                        }
                    }
                }
                let cands = cands;
                // `different_names = true` (Mustering of the Dark
                // Scorpions): as many as there are names, a name picked
                // isn't offered again.
                let distinct = i.args[0].int() as u16 & crate::script::op::SELECT_DISTINCT != 0;
                let name = |r: CardRef| self.card_at(r).map(|id| self.name_key(id));
                let names = if distinct { cands.iter().map(|&r| name(r)).collect::<std::collections::HashSet<_>>().len() } else { cands.len() };
                let most = count.min(names);
                // The player always picks what touches the board (or a hand
                // or GY), even the only choice; only a forced pick from a
                // Deck (the one card to draw or summon) isn't asked.
                let from_deck = cands.iter().all(|r| matches!(r.loc, Location::Deck | Location::Extra));
                let always = always || !from_deck;
                let ask = !cands.is_empty() && (always || if up_to { cands.len() > 1 } else { cands.len() > count });
                let picked = if !ask {
                    cands
                } else if ctx.picked.len() >= most || ctx.pick_done && !ctx.picked.is_empty() {
                    ctx.pick_done = false;
                    std::mem::take(&mut ctx.picked)
                } else {
                    // The player's choice (Fissure: a tie for the lowest ATK).
                    let options: Vec<CardRef> =
                        cands.iter().copied().filter(|&c| !ctx.picked.contains(&c) && !(distinct && ctx.picked.iter().any(|&p| name(p) == name(c)))).collect();
                    let left = most - ctx.picked.len();
                    let good = options.iter().all(|r| r.player == picker);
                    let min = if up_to { usize::from(ctx.picked.is_empty()) } else { left };
                    let prompt = select_prompt(code, i.at, count, up_to);
                    self.picking = Some(Picking { good, shown: by_opp, distinct, ..Picking::new(picker, ctx.card, prompt, options, min, left) });
                    st.stack.push(Value::Cards(cands));
                    st.stack.push(Value::Int(count as i32));
                    st.pc = i.at;
                    return false;
                };
                st.stack.push(Value::Cards(picked));
            }
            Op::Destroy => {
                let mut what = cards(pop());
                // Tiki Soul: its player says whether their Trap Monsters
                // are Set instead (rule `tiki-soul`).
                let banish = i.args[0].int() as u16 & crate::script::op::DESTROY_BANISH != 0;
                let to_top = i.args[0].int() as u16 & crate::script::op::DESTROY_TO_DECK_TOP != 0;
                // Dented Shield: an Equip Card goes instead of its monster.
                if self.shield_effect(&what, banish, to_top, ctx.link) {
                    st.stack.push(Value::Cards(what));
                    st.pc = i.at;
                    return false;
                }
                if !banish && !to_top
                    && let Some((p, soul, saved)) = self.tiki_savable(&what, Some(me))
                {
                    if ctx.answers.is_empty() {
                        self.asking = Some((p, soul, "Set the Trap Monsters in the Spell & Trap Zone instead?".into()));
                        st.stack.push(Value::Cards(what));
                        st.pc = i.at;
                        return false;
                    }
                    if ctx.answers.remove(0) {
                        what.retain(|r| !saved.contains(r));
                        for &r in saved.iter().rev() {
                            self.tiki_set(r, ev);
                        }
                    }
                }
                let saved = self.shield_done();
                what.retain(|r| !saved.contains(r));
                // Fake Trap: destroyed instead of its controller's Traps.
                if let Some(k) = self.decoys.iter().position(|d| Some(d.link) == ctx.link && self.holds(d.at, d.card)) {
                    let d = self.decoys[k];
                    let trap = |r: CardRef| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Trap);
                    let saved: Vec<CardRef> =
                        what.iter().copied().filter(|&r| r != d.at && r.player == d.player && r.loc == Location::SpellTrap && trap(r)).collect();
                    if !saved.is_empty() {
                        what.retain(|r| !saved.contains(r));
                        // The Set ones are shown, to confirm.
                        for &r in &saved {
                            if self.field_card(r).is_some_and(|f| !f.position.is_face_up())
                                && let Some(card) = self.card_at(r)
                            {
                                ev.push(Event::Revealed { player: r.player, card });
                            }
                        }
                        self.decoys.remove(k);
                        self.destroy(d.at, false, ev);
                    }
                }
                // White Hole: the monsters of a player it spares stay.
                what.retain(|r| !(r.loc == Location::Monster && self.spared.iter().any(|s| Some(s.link) == ctx.link && s.player == r.player)));
                // The field's, then the hand's and Deck's (Chain
                // Destruction), each pile's last first so the others keep
                // their places.
                let (mut piles, field): (Vec<CardRef>, Vec<CardRef>) = what.into_iter().partition(|r| matches!(r.loc, Location::Hand | Location::Deck));
                piles.sort_by_key(|r| std::cmp::Reverse(r.idx));
                self.lasting.destroying = field.clone();
                // They go together: what the first ones change (a GY that
                // fills up, Burial Ground) protects none of the others.
                self.lasting.exposed = field.iter().filter(|&&r| field.len() > 1 && !self.rule_on(rule::EFFECT_DESTROY_PROOF, r) && !self.sigil_rule(rule::EFFECT_DESTROY_PROOF, r)).filter_map(|&r| self.tracked(r)).map(|t| t.uid).collect();
                self.shield_pass(&field);
                let done: Vec<CardRef> = field.into_iter().filter(|r| is_field(r.loc)).chain(piles).filter(|&r| {
                    self.destroy_to_top = to_top;
                    let done = self.destroy_as(r, false, banish, ev);
                    self.destroy_to_top = false;
                    done
                })
                    .collect();
                self.lasting.destroying.clear();
                self.lasting.exposed.clear();
                self.shield_pass(&[]);
                self.group_destroyed(ctx.card, &done);
                st.stack.push(Value::Cards(done));
            }
            Op::SendToGraveyard => {
                let mut done = Vec::new();
                for (r, moved, proper, owner) in self.take_all(&cards(pop()), ev) {
                    let card = moved.id;
                    self.note_treat(me, ctx.card, card);
                    self.put_in_grave(owner, moved, proper);
                    ev.push(if r.loc == Location::Hand { Event::Discard { player: r.player, card } } else { Event::SentToGrave { player: r.player, card } });
                    if r.loc == Location::Hand {
                        let by = (!ctx.paying).then_some(me);
                        self.note_discard(r.player, card, by);
                    }
                    // From the hand or Deck its place there means nothing
                    // now: where it went, so `$out.1.atk` is its ATK (Armed
                    // Dragon LV5). From the field the place is kept: the
                    // ATK it had there.
                    if !is_field(r.loc) && r.loc != Location::Grave && self.players[owner].graveyard.cards().last().is_some_and(|c| c.id == card) {
                        done.push(CardRef::new(owner, Location::Grave, self.players[owner].graveyard.len() - 1));
                    } else {
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            Op::SpecialSummon => {
                let what = cards(pop());
                let raw = i.args[0].int() as u16;
                // The Shallow Grave: each to its owner's field.
                let to_owner = raw & crate::script::op::SUMMON_TO_OWNER != 0;
                // Lava Golem: to the opponent's field.
                let user = me;
                let me = if ctx.procedure && self.card(ctx.card).is_some_and(|c| c.effects.iter().any(|e| e.to_opponent)) { opponent(me) } else { me };
                // Time Machine: where and how it was when battle destroyed it.
                let as_before = raw & crate::script::op::SUMMON_AS_BEFORE != 0;
                let free = raw & crate::script::op::SUMMON_IGNORE_CONDITIONS != 0;
                let position = raw & !(crate::script::op::SUMMON_TO_OWNER | crate::script::op::SUMMON_AS_BEFORE | crate::script::op::SUMMON_IGNORE_CONDITIONS);
                // Tyrant Dragon from the GY: its player Tributes 1 Dragon
                // they control first (their pick), or it isn't summoned
                // (rule `summon-conditions`). Before the positions, so a
                // monster that can't come isn't asked about.
                let mut what = what;
                let mut k = 0;
                while k < what.len() {
                    let r = what[k];
                    let to = if to_owner { self.owner_of(r) } else { me };
                    let race = self.card_at(r).filter(|_| r.loc == Location::Grave).and_then(|id| self.summon_rule(id, crate::script::op::summon_rule::TRIBUTE_FROM_GRAVEYARD));
                    let Some(race) = race.filter(|_| !ctx.grave_paid.contains(&r)) else {
                        k += 1;
                        continue;
                    };
                    let cands = self.grave_summon_tributes(to, race);
                    if cands.is_empty() {
                        what.remove(k);
                        continue;
                    }
                    let Some(&pick) = ctx.picked.first().filter(|p| cands.contains(p)) else {
                        let name = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
                        let race_name = crate::effects::RACES.get(race as usize).copied().unwrap_or_default();
                        ctx.picked.clear();
                        self.picking = Some(Picking { good: true, ..Picking::new(to, ctx.card, format!("Choose 1 {race_name} monster to Tribute to Special Summon \"{name}\""), cands, 1, 1) });
                        st.stack.push(Value::Cards(what));
                        st.pc = i.at;
                        return false;
                    };
                    ctx.picked.clear();
                    ctx.pick_done = false;
                    self.tribute_cards(&[pick], ev);
                    ctx.grave_paid.push(r);
                    k += 1;
                }

                let or_set = position == crate::script::op::position::ATTACK_OR_SET;
                // The player's choice, one monster at a time (it waits for
                // each): the player it goes to.
                if (position == crate::script::op::position::CHOOSE || or_set)
                    && !as_before
                    && let Some(&next) = what.get(ctx.positions.len())
                    && let Some(monster) = self.card_at(next)
                    && let to = if to_owner { self.owner_of(next) } else { me }
                    && self.players[to].free_monster_zone().is_some()
                {
                    self.choosing_position = Some((if me == user { to } else { user }, ctx.card, monster));
                    self.choosing_set = or_set;
                    st.stack.push(Value::Cards(what));
                    st.pc = i.at;
                    return false;
                }
                let positions = std::mem::take(&mut ctx.positions);
                let mut each: Vec<(CardRef, bool)> = what
                    .into_iter()
                    .enumerate()
                    .map(|(k, r)| {
                        let defense = match position {
                            crate::script::op::position::ATTACK => false,
                            crate::script::op::position::DEFENSE | crate::script::op::position::SET => true,
                            _ => positions.get(k).copied().unwrap_or(false),
                        };
                        (r, defense)
                    })
                    .collect();
                // The last of a pile first: the others keep their places.
                each.sort_by_key(|(r, _)| std::cmp::Reverse(r.idx));
                let mut done = Vec::new();
                let set = position == crate::script::op::position::SET;
                // Summoned at the same time: one summon.
                let spawned_from = self.spawned.len();
                for (r, defense) in each {
                    let position = if set || or_set && defense {
                        Position::FaceDownDefense
                    } else if defense {
                        Position::FaceUpDefense
                    } else {
                        Position::FaceUpAttack
                    };
                    let mut to = if to_owner { self.owner_of(r) } else { me };
                    let mut position = position;
                    if as_before {
                        let id = self.card_at(r);
                        let Some((p, pos)) = self.battle_graves.iter().rev().find(|&&(o, c, ..)| o == r.player && Some(c) == id).map(|&(_, _, p, pos)| (p, pos)) else { continue };
                        (to, position) = (p, pos);
                    }
                    // Chain Energy: from the hand, for LP.
                    let cost = self.hand_cost();
                    if r.loc == Location::Hand && cost > 0 {
                        if !self.can_pay_lp(to, cost) {
                            continue;
                        }
                        self.pay_lp_cost(to, cost, None, ev);
                    }
                    if ctx.grave_paid.contains(&r) {
                        self.grave_tribute_paid.push(r);
                    }
                    self.free_summon = free;
                    let placed = self.vm_special_summon(to, r, position, false, ctx.card, ctx.procedure, ev);
                    self.free_summon = false;
                    if let Some(zone) = placed {
                        done.push(CardRef::monster(to, zone));
                        // A summon procedure's card: `this` is now the
                        // monster (Gradius' Option links it). Its own
                        // Special Summon too (Van'Dalgyon the Dark Dragon
                        // Lord remembers on the field).
                        if ctx.this == Some(r) {
                            ctx.this = Some(CardRef::monster(to, zone));
                        }
                        // A summon procedure from the Deck (Metalzoa):
                        // the Deck is shuffled after.
                        if ctx.procedure && r.loc == Location::Deck {
                            self.shuffle_deck(r.player);
                            ev.push(Event::DeckShuffled { player: r.player });
                        }
                    }
                }
                self.group_summons(spawned_from);
                ctx.grave_paid.clear();
                self.grave_tribute_paid.clear();
                st.stack.push(Value::Cards(done));
            }
            Op::Flip => {
                let what = cards(pop());
                // Ceasefire's: no FLIP effects.
                let effects = i.args[0].int() as u16 & crate::script::op::FLIP_QUIET == 0;
                for &r in &what {
                    self.vm_flip(r, Position::FaceUpDefense, effects, ev);
                }
                let done: Vec<CardRef> = what.into_iter().filter(|&r| self.field_card(r).is_some_and(|f| f.position.is_face_up())).collect();
                st.stack.push(Value::Cards(done));
            }
            // Ask the user for a player (they answer with
            // `Action::ChoosePlayer`, which resumes here).
            Op::ChoosePlayer => {
                if ctx.players_chosen.is_empty() {
                    self.choosing_player = Some((me, ctx.card));
                    st.pc = i.at;
                    return false;
                }
                let p = ctx.players_chosen.remove(0);
                st.stack.push(Value::Players(vec![p]));
            }
            // The player calls (`Action::CallCoin` resumes here), then the
            // coin is tossed: 1 if they called it right (Time Wizard).
            Op::CallCoin => {
                if ctx.coin_calls.is_empty() {
                    self.calling_coin = Some((me, ctx.card));
                    st.pc = i.at;
                    return false;
                }
                let Some(mut results) = self.coins_kept(me, 1, ev) else {
                    st.pc = i.at;
                    return false;
                };
                let called = ctx.coin_calls.remove(0);
                self.coin_results(ctx.link, &mut results);
                st.stack.push(Value::Int((results.first() == Some(&called)) as i32));
            }
            // A Ritual Summon (Black Luster Ritual): the Ritual Monster, then
            // its Tributes. A Ritual Monster given, picked already: exactly
            // its Level (Contract with the Abyss, Earth Chant).
            Op::RitualSummon => {
                let what = pop();
                let exact = matches!(what, Some(Value::Cards(_)));
                let from = match &what {
                    Some(Value::Cards(c)) => c.clone(),
                    v => self.rituals_named(me, int(v.clone()) as CardId),
                };
                // Unbound Rite: any Ritual Monster, with no Tributes; or as
                // usual, when it can be.
                let done = match self.free_ritual(!from.is_empty(), ctx, ev) {
                    Ok(done) => Some(done),
                    Err(false) => None,
                    Err(true) => self.ritual_by_spell(&from, exact, ctx, ev),
                };
                match done {
                    Some(done) => st.stack.push(Value::Cards(done)),
                    None => {
                        st.stack.extend(what);
                        st.pc = i.at;
                        return false;
                    }
                }
            }
            // The effect's targets as picked: the Fusion Monster, then its
            // materials (slot 0, see `script_resolve`). Nothing if any is
            // gone.
            // The materials were Tributed as the cost: only the Special
            // Summon, which is no Fusion Summon (The Light - Hex-Sealed Fusion).
            Op::FusionSummonTributed => {
                let picks = slot_get(&st.targets, 0);
                let Some(&fusion) = picks.first() else { return true };
                if fusion.loc != Location::Extra || self.card_at(fusion).is_none_or(|id| self.db.script(id).is_none_or(|s| s.materials.is_empty())) {
                    return true;
                }
                if self.prohibitions() && self.prohibited_at(fusion) {
                    return true;
                }
                let Some(defense) = self.fusion_position(self.card_at(fusion).unwrap_or_default(), ctx) else {
                    st.pc = i.at;
                    return false;
                };
                let position = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                self.vm_special_summon(me, fusion, position, false, ctx.card, false, ev);
            }
            Op::FusionSummon | Op::FusionSummonBanish => {
                let banish = i.op == Op::FusionSummonBanish;
                let picks = slot_get(&st.targets, 0);
                let Some((&fusion, materials)) = picks.split_first() else { return true };
                let want = self.fusion_material_count(self.card_at(fusion).unwrap_or_default());
                if fusion.loc != Location::Extra || materials.len() != want || want == 0 {
                    return true;
                }
                // Prohibition: neither the Fusion Monster nor its materials
                // can be used.
                if self.prohibitions() && (self.prohibited_at(fusion) || materials.iter().any(|&r| self.prohibited_at(r))) {
                    return true;
                }
                // The Dragon it rides instead of being Summoned.
                if !self.take_seat(self.card_at(fusion).unwrap_or_default(), materials, ctx) {
                    st.pc = i.at;
                    return false;
                }
                if self.lasting.sigils.seat.is_none() && self.card_at(fusion).is_some_and(|id| self.only_rides(me, id)) {
                    return true;
                }
                // Cybernetic Fusion Support: a material from the GY uses it,
                // and all are banished.
                let support = materials.iter().any(|r| r.loc == Location::Grave);
                if support && !self.lasting.fusion_support.contains(&(me, self.turn)) {
                    return true;
                }
                let Some(defense) = self.fusion_position(self.card_at(fusion).unwrap_or_default(), ctx) else {
                    st.pc = i.at;
                    return false;
                };
                if support {
                    let turn = self.turn;
                    match self.lasting.fusion_support.iter().position(|&e| e == (me, turn)) {
                        Some(k) => {
                            self.lasting.fusion_support.remove(k);
                        }
                        None => return true,
                    }
                }
                self.fuse(me, fusion, materials, banish || support, defense, ctx.card, false, ev);
            }
            Op::Draw => {
                let count = int(pop()).max(0);
                let Some(Value::Players(ps)) = pop() else {
                    st.stack.push(Value::Cards(Vec::new()));
                    return true;
                };
                // The cards drawn (Hiro's Shadow Scout): the end of each hand.
                let mut drawn = Vec::new();
                // Muko: from the Deck to the GY instead, not drawn.
                let milled = ctx.link.is_some_and(|k| self.lasting.draws_milled.contains(&k));
                for p in ps {
                    if milled {
                        for _ in 0..count {
                            let Some(top) = self.players[p].deck.len().checked_sub(1) else { break };
                            self.send_to_grave(CardRef::new(p, Location::Deck, top), ev);
                        }
                        continue;
                    }
                    let before = self.players[p].hand.len();
                    for _ in 0..count {
                        self.draw(p, ev);
                    }
                    let n = self.players[p].hand.len().saturating_sub(before);
                    drawn.extend((before..self.players[p].hand.len()).map(|k| CardRef::hand(p, k)));
                    // Watapon: drawn by a card effect.
                    for k in before..self.players[p].hand.len() {
                        let at = CardRef::hand(p, k);
                        if let Some(id) = self.card_at(at).filter(|&id| self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AddedFromDeck))) {
                            self.spawn_trigger(at, id, Trigger::AddedFromDeck, None);
                        }
                    }
                    // Greed counts them while it is face-up.
                    if n > 0 {
                        let turn = self.turn;
                        for (at, pred) in self.live_rules(crate::script::op::rule::COUNTS_EFFECT_DRAWS) {
                            if self.script_pred_on(at, pred, at)
                                && let Some(uid) = self.field_card(at).map(|f| f.uid)
                            {
                                match self.lasting.effect_draws.iter_mut().find(|d| d.0 == uid && d.1 == p && d.2 == turn) {
                                    Some(d) => d.3 += n as u32,
                                    None => self.lasting.effect_draws.push((uid, p, turn, n as u32)),
                                }
                            }
                        }
                    }
                }
                st.stack.push(Value::Cards(drawn));
            }
            // Invader of the Throne.
            Op::SwitchControl => {
                let b = cards(pop());
                let a = cards(pop());
                if let (Some(&a), Some(&b)) = (a.first(), b.first()) {
                    self.switch_control(a, b, ev);
                }
            }
            Op::ReturnToHand => {
                let mut done = Vec::new();
                let mut returned = Vec::new();
                for (r, moved, _, owner) in self.take_all(&cards(pop()).into_iter().filter(|r| is_field(r.loc)).collect::<Vec<_>>(), ev) {
                    let card = moved.id;
                    // Dark Magician of Chaos: banished instead.
                    if !self.put_in_hand(owner, moved, ev) {
                        continue;
                    }
                    ev.push(Event::ReturnedToHand { player: r.player, card });
                    if r.loc == Location::Monster && let Some(k) = self.players[owner].hand.len().checked_sub(1) {
                        returned.push(CardRef::hand(owner, k));
                    }
                    // Major Riot answers it.
                    if r.loc == Location::Monster && r.player != me {
                        let h = Happening::Returned { player: r.player, by: me };
                        if !self.happenings.contains(&h) {
                            self.happenings.push(h);
                        }
                    }
                    done.push(r);
                }
                self.monsters_returned(&returned);
                st.stack.push(Value::Cards(done));
            }
            Op::Banish => {
                let mut done = Vec::new();
                let mut what = cards(pop());
                // Kycoo the Ghost Destroyer: nothing from a GY.
                if self.grave_banish_banned(me) {
                    what.retain(|r| r.loc != Location::Grave);
                }
                // Necrovalley.
                what.retain(|r| r.loc != Location::Grave || !self.grave_locked(r.player));
                for (r, moved, _, owner) in self.take_all(&what, ev) {
                    if self.put_in_banished(owner, moved, r, me, ev) {
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // As Normal Monsters, face-down (Magical Hats).
            Op::SummonAsMonsters => {
                let mut done = Vec::new();
                // A pile's last first, so the others keep their places
                // (Magical Hats' two from the Deck).
                let mut what = cards(pop());
                what.sort_by_key(|r| std::cmp::Reverse(r.idx));
                let spawned_from = self.spawned.len();
                for r in what {
                    if self.card_at(r).and_then(|id| self.card(id)).is_none_or(|c| c.is_monster()) {
                        continue;
                    }
                    if let Some(z) = self.vm_special_summon(me, r, Position::FaceDownDefense, false, ctx.card, false, ev) {
                        if let Some(m) = self.players[me].monsters[z].as_mut() {
                            m.hat = true;
                        }
                        done.push(CardRef::monster(me, z));
                    }
                }
                self.group_summons(spawned_from);
                st.stack.push(Value::Cards(done));
            }
            // Face-down monsters swap zones at random (Magical Hats).
            Op::ShuffleZones => {
                let from = cards(pop());
                for p in 0..2 {
                    let zones: Vec<usize> = from
                        .iter()
                        .filter(|r| r.player == p && r.loc == Location::Monster)
                        .filter(|&&r| self.field_card(r).is_some_and(|f| !f.position.is_face_up()))
                        .map(|r| r.idx)
                        .collect();
                    if zones.len() < 2 {
                        continue;
                    }
                    let mut order: Vec<usize> = zones.clone();
                    order.shuffle(&mut self.rng);
                    // zones[k]'s card goes to order[k].
                    let taken: Vec<Option<FieldCard>> = zones.iter().map(|&z| self.players[p].monsters[z].take()).collect();
                    for (&z, f) in order.iter().zip(taken) {
                        self.players[p].monsters[z] = f;
                    }
                    // What points at a moved card follows it: it points
                    // at the card (rule `targets-are-cards`).
                }
            }
            // To this player's hand till the end of the turn (Graverobber).
            Op::Borrow => {
                let mut done = Vec::new();
                let from: Vec<CardRef> = cards(pop()).into_iter().filter(|r| r.loc == Location::Grave && r.player != me).collect();
                for (r, moved, _, owner) in self.take_all(&from, ev) {
                    let card = moved.id;
                    self.players[me].hand.push(moved);
                    self.foreign.push((moved.uid, owner));
                    self.borrowed.push((moved.uid, me));
                    ev.push(Event::AddedToHand { player: me, card });
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            // Swapped between the hands, all taken first (Exchange).
            Op::ToOtherHand => {
                let from: Vec<CardRef> = cards(pop()).into_iter().filter(|r| r.loc == Location::Hand).collect();
                for (r, moved, _, owner) in self.take_all(&from, ev) {
                    let card = moved.id;
                    let to = opponent(r.player);
                    self.players[to].hand.push(moved);
                    self.foreign.retain(|&(u, _)| u != moved.uid);
                    if owner != to {
                        self.foreign.push((moved.uid, owner));
                    }
                    ev.push(Event::AddedToHand { player: to, card });
                }
            }
            // Answered (Forced Requisition).
            Op::ResetDiscarded => {
                if let Some(f) = ctx.this.and_then(|t| self.field_card_mut(t)) {
                    f.counter = 0;
                }
            }
            // Into the opponent's Deck, still its owner's (Parasite
            // Paracide).
            Op::ToOppDeck => {
                let mut done = Vec::new();
                let mut decks = Vec::new();
                for (r, moved, _, owner) in self.take_all(&cards(pop()), ev) {
                    let card = moved.id;
                    if self.banished_leaving(owner, moved) {
                        continue;
                    }
                    self.not_to_grave(card);
                    if self.card(card).is_some_and(|c| c.is_token() || c.is_extra_deck()) {
                        continue;
                    }
                    let to = opponent(owner);
                    self.players[to].deck.push(moved);
                    self.foreign.push((moved.uid, owner));
                    ev.push(Event::ReturnedToDeck { player: to, card, bottom: false });
                    decks.push(to);
                    done.push(r);
                }
                decks.dedup();
                for p in decks {
                    self.players[p].deck.shuffle(&mut self.rng);
                    ev.push(Event::DeckShuffled { player: p });
                }
                st.stack.push(Value::Cards(done));
            }
            // This turn's Battle Phase twice, or the next turn's if it is
            // the opponent's (Weather Report).
            Op::SecondBattlePhase => {
                let turn = if self.turn_player == me { self.turn } else { self.turn + 1 };
                self.second_battle = Some((me, turn));
            }
            // The player picks the zones, one at a time (Ground Collapse).
            Op::LockZones => {
                let raw = i.args[0].int() as u16;
                let n = (raw & 0xFF) as usize;
                // Ojama King: the opponent's only, and the player may stop
                // after the first.
                let whose = raw >> 8 & 0xF;
                let up_to = raw & 0x1000 != 0;
                const DONE: u16 = u16::MAX;
                let players: Vec<PlayerId> = match whose {
                    crate::script::op::who::USER => vec![me],
                    crate::script::op::who::OPP => vec![opponent(me)],
                    _ => vec![0, 1],
                };
                let stopped = ctx.declared.contains(&DONE);
                let free: Vec<u16> = players
                    .iter()
                    .flat_map(|&p| (0..MONSTER_ZONES).map(move |z| (p, z)))
                    .filter(|&(p, z)| self.players[p].monsters[z].is_none() && self.players[p].locked & (1 << z) == 0)
                    .map(|(p, z)| (p * MONSTER_ZONES + z) as u16)
                    .filter(|v| !ctx.declared.contains(v))
                    .collect();
                if !stopped && ctx.declared.len() < n && !free.is_empty() {
                    let mut options: Vec<String> = free
                        .iter()
                        .map(|&v| {
                            let (p, z) = (v as usize / MONSTER_ZONES, v as usize % MONSTER_ZONES);
                            format!("{} Monster Zone {}", if p == me { "Your" } else { "Opponent's" }, z + 1)
                        })
                        .collect();
                    let mut values = free;
                    if up_to && !ctx.declared.is_empty() {
                        options.push("Done".to_string());
                        values.push(DONE);
                    }
                    self.declaring = Some((me, ctx.card, DeclareKind::Zone, options, values));
                    st.pc = i.at;
                    return false;
                }
                let picked: Vec<(PlayerId, usize)> = ctx.declared.drain(..).filter(|&v| v != DONE).map(|v| (v as usize / MONSTER_ZONES, v as usize % MONSTER_ZONES)).collect();
                if let Some(f) = ctx.this.and_then(|t| self.field_card_mut(t)) {
                    f.locks = picked;
                }
                self.sync_locks();
            }
            // The link of this card targets these instead (Fairy's Hand
            // Mirror, Shift).
            Op::Retarget => {
                let to = cards(pop());
                let of = cards(pop());
                let mut done = Vec::new();
                // Still an appropriate target for it, at resolution.
                if let Some(&new) = to.first()
                    && let Some(id) = self.card_at(new)
                    && let Some(k) = self.chain.iter().rposition(|l| of.contains(&l.source))
                    && self.retargets(&self.chain[k]).contains(&new)
                {
                    self.chain[k].targets = vec![(new, id, self.tracked(new).unwrap_or_default())];
                    done.push(new);
                }
                st.stack.push(Value::Cards(done));
            }
            // The attack goes on to this monster (Shift): no replay.
            Op::RedirectAttack => {
                let to = cards(pop());
                let mut done = Vec::new();
                // One the attacker could attack now (not the one it attacks).
                if let Some(&new) = to.iter().find(|r| r.loc == Location::Monster)
                    && let Some((a, now)) = self.attacking()
                    && new.player != a.player
                    && now != AttackTarget::Monster(new.idx)
                    && self.attack_targets(a.idx).contains(&AttackTarget::Monster(new.idx))
                    && let Some(id) = self.tracked(new)
                {
                    let target = AttackTarget::Monster(new.idx);
                    if let Some(at) = self.attack.as_mut() {
                        at.1 = target;
                    }
                    for t in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
                        if let Todo::DamageStart { attacker, target: tt, defender, .. } = t
                            && *attacker == a.idx
                        {
                            *tt = target;
                            *defender = Some(id);
                        }
                    }
                    self.attack_field = self.opponent_monsters();
                    ev.push(Event::AttackChanged { player: a.player, attacker: a.idx, target, own: false });
                    done.push(new);
                }
                st.stack.push(Value::Cards(done));
            }
            // These Equip Cards go to that monster (Tailor of the Fickle).
            Op::MoveEquip => {
                let to = cards(pop());
                let what = cards(pop());
                let mut done = Vec::new();
                if let (Some(&m), Some(&r)) = (to.first(), what.first())
                    && self.equip_targets(r).contains(&m)
                    && self.regear(r, m, ev)
                {
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            // Back at that player's n-th Standby Phase from now
            // (Dimensionhole, Lightforce Sword).
            Op::BanishUntil => {
                let n = match int(pop()) {
                    0 => END_PHASE_RETURN,
                    n => n.max(1) as u32,
                };
                let standby_of = match pop() {
                    Some(Value::Players(ps)) => ps.first().copied().unwrap_or(me),
                    _ => me,
                };
                let what = cards(pop());
                let mut done = Vec::new();
                let counter = ctx.this.filter(|_| n > 1 && n != END_PHASE_RETURN).and_then(|t| self.tracked(t)).map(|t| t.uid);
                let before: Vec<(CardRef, Option<Position>)> = what.iter().map(|&r| (r, self.field_card(r).filter(|_| r.loc == Location::Monster).map(|f| f.position))).collect();
                for (r, moved, _, owner) in self.take_all(&what, ev) {
                    let card = moved.id;
                    if !self.put_in_banished(owner, moved, r, me, ev) {
                        continue;
                    }
                    let is = self.players[owner].banished.cards().last().map(|c| c.tracked()).unwrap_or_default();
                    let zone = before.iter().find(|(q, _)| *q == r).and_then(|(_, p)| *p).map(|p| (r.player, r.idx, p));
                    self.returns.push(TimedReturn { card, is, owner, standby_of, left: n, counter, zone });
                    done.push(r);
                }
                self.sync_locks();
                st.stack.push(Value::Cards(done));
            }
            Op::ChangePosition => {
                let flags = i.args[0].int() as u16;
                // Shadow of Eyes: no FLIP effect.
                let flip_effects = flags & crate::script::op::POSITION_QUIET == 0;
                let to_pos = flags & !crate::script::op::POSITION_QUIET;
                let defense = to_pos == crate::script::op::position::DEFENSE;
                let mut done = Vec::new();
                for r in cards(pop()) {
                    let Some(m) = self.field_card(r).filter(|_| r.loc == Location::Monster) else { continue };
                    // Face-down (Darkness Approaches), or the other face-up
                    // position (Bite Shoes).
                    // Light of Intervention: nothing turns face-down.
                    if to_pos == crate::script::op::position::SET && self.no_sets() {
                        continue;
                    }
                    // The other position of a Set monster is face-up Attack:
                    // it is flipped (Curse of Fiend).
                    if to_pos == crate::script::op::position::OTHER && m.position == Position::FaceDownDefense {
                        self.vm_flip(r, Position::FaceUpAttack, flip_effects, ev);
                        done.push(r);
                        continue;
                    }
                    if to_pos == crate::script::op::position::SET || to_pos == crate::script::op::position::OTHER {
                        // A Token has no face-down side: Defense (Swords of Concealing Light).
                        let token = self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_token());
                        let to = match m.position {
                            _ if to_pos == crate::script::op::position::SET && token => Position::FaceUpDefense,
                            _ if to_pos == crate::script::op::position::SET => Position::FaceDownDefense,
                            Position::FaceUpAttack => Position::FaceUpDefense,
                            Position::FaceUpDefense => Position::FaceUpAttack,
                            p => p,
                        };
                        let face_down = m.position.is_face_up() && !to.is_face_up();
                        if self.turn_to(r, to, ev) {
                            done.push(r);
                        }
                        if face_down {
                            self.turned_face_down(r, ev);
                        }
                        continue;
                    }
                    if m.position == Position::FaceDownDefense {
                        // Face-down to Attack: flipped face-up (its FLIP
                        // effect starts); to Defense: nothing changes.
                        if !defense {
                            self.vm_flip(r, Position::FaceUpAttack, flip_effects, ev);
                            done.push(r);
                        }
                        continue;
                    }
                    let to = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    if self.turn_to(r, to, ev) {
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            Op::Reveal => {
                for r in cards(pop()) {
                    if let Some(card) = self.card_at(r) {
                        ev.push(Event::Revealed { player: r.player, card });
                    }
                }
            }
            // ygopro's `Duel.ConfirmCards(tp, cards)`: the user sees them,
            // the other player only that they looked. Cards on the field
            // are shown to both (the server sends those confirms to both).
            // Right after the chain resolves, each player picks a monster in
            // hand to Normal Summon or Set (`Todo::EffectSummon`).
            Op::NormalSummonOrSet => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.spawned.push(Todo::EffectSummon { player: p, card: ctx.card, untributed: 0 });
                    }
                }
            }
            Op::Look => {
                for r in cards(pop()) {
                    if let Some(card) = self.card_at(r) {
                        if matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone) {
                            ev.push(Event::Revealed { player: r.player, card });
                        } else {
                            ev.push(Event::Looked { viewer: me, player: r.player, loc: r.loc, card });
                        }
                    }
                }
            }
            // Equip this card to the monster; it gives it ATK and DEF (or,
            // `original`, they become its original ATK and DEF).
            Op::Equip => {
                let def = int(pop());
                let atk = int(pop());
                let to = cards(pop());
                let Some(mut this) = ctx.this else { return true };
                let flags = i.args[0].int() as u16;
                use crate::script::op::{EQUIP_BOUND_DESTROYED, EQUIP_BOUND_LEAVES, EQUIP_CONTROL, EQUIP_LINK, EQUIP_ORIGINAL};
                let link = flags & EQUIP_LINK != 0;
                // An Equip Card needs a face-up monster; a link takes any,
                // or any face-up card when it ends with it (Mask of
                // Dispel's Spell).
                let ends_with = flags & crate::script::op::LINK_ENDS_WITH != 0;
                let target = to.first().copied().filter(|&t| {
                    t.loc == Location::Monster && self.field_card(t).is_some_and(|m| link || m.position.is_face_up())
                        || ends_with && is_field(t.loc) && self.field_card(t).is_some_and(|f| f.position.is_face_up())
                });
                // From the hand (a monster card, Cocoon of Evolution): to a
                // Spell & Trap Zone first. If its monster is gone, face-down
                // or no longer the player's, or there's no zone, the card
                // goes to the GY instead.
                if this.loc == Location::Hand {
                    let hand = &self.players[this.player].hand;
                    let Some(idx) = (hand.get(this.idx) == Some(&ctx.card)).then_some(this.idx).or_else(|| hand.iter().position(|&c| c == ctx.card))
                    else {
                        return true;
                    };
                    let zone = self.players[this.player].free_spell_trap_zone();
                    let (Some(zone), Some(_)) = (zone, target.filter(|t| t.player == this.player)) else {
                        let moved = self.players[this.player].hand.remove(idx);
                        self.put_in_grave(this.player, moved, true);
                        ev.push(Event::SentToGrave { player: this.player, card: moved.id });
                        return true;
                    };
                    let moved = self.players[this.player].hand.remove(idx);
                    let card = moved.id;
                    self.players[this.player].spell_traps[zone] = Some(FieldCard::placed(moved, Position::FaceUpAttack, self.turn));
                    ev.push(Event::Placed { player: this.player, card });
                    this = CardRef::spell_trap(this.player, zone);
                    ctx.this = Some(this);
                }
                let Some(target) = target else { return true };
                let target_is = self.tracked(target);
                let Some(f) = self.field_card_mut(this) else { return true };
                f.equipped_to = target_is;
                if flags & EQUIP_ORIGINAL != 0 {
                    f.script_original = Some([atk, def]);
                } else {
                    f.script_equip = [atk, def];
                }
                f.tie = crate::state::Tie {
                    link,
                    control: flags & EQUIP_CONTROL != 0,
                    bound_leaves: flags & EQUIP_BOUND_LEAVES != 0,
                    bound_destroyed: flags & EQUIP_BOUND_DESTROYED != 0,
                    banish_bound: flags & crate::script::op::EQUIP_BANISH_BOUND != 0,
                    ends_with,
                };
                let card = f.card;
                ctx.stays = true;
                ev.push(Event::Equip { player: me, card, to: target });
                // Equipped (Gearfried the Iron Knight); a link doesn't equip.
                if !link && target.loc == Location::Monster && let Some(m) = self.card_at(target) {
                    self.spawn_trigger(target, m, Trigger::Equipped, Some(this));
                    self.happenings.push(Happening::Equipped { at: target, card: m });
                    self.equip_news(this.player, card, false);
                }
                // Snatch Steal: its monster is the player's while it is on it.
                if flags & EQUIP_CONTROL != 0 && target.player != this.player {
                    // Not while its effects are negated (on Gora Turtle of
                    // Illusion); see `check_lasting`.
                    if !self.negated_at(this) {
                        self.move_control(target, this.player, None, ev);
                    }
                }
            }
            Op::GainLp | Op::Damage => {
                let amount = int(pop());
                let Some(Value::Players(ps)) = pop() else { return true };
                for p in ps {
                    if i.op == Op::GainLp {
                        self.gain_lp(p, amount, ctx.this.filter(|&r| self.holds(r, ctx.card)), ev);
                    } else if let Some(p) = self.damage_to(p, ctx.link) {
                        self.lasting.damage_by = Some(ctx.card);
                        self.take_damage(p, amount, false, ev);
                        self.lasting.damage_by = None;
                    }
                }
            }
            // From a GY or the Deck to the owner's hand.
            Op::AddToHand => {
                let mut done = Vec::new();
                let all = cards(pop());
                let from: Vec<CardRef> = all
                    .iter()
                    .copied()
                    .filter(|r| matches!(r.loc, Location::Grave | Location::Deck | Location::Banished) && !self.cannot_add(*r))
                    .collect();
                // Gadget Call: Special Summoned instead.
                let from = match self.summoned_not_added(&from, ctx, ev) {
                    Ok(None) => from,
                    Ok(Some((was, now))) => {
                        for (_, slot) in st.outs.iter_mut().chain(st.targets.iter_mut()) {
                            for x in slot.iter_mut().filter(|x| **x == was) {
                                *x = now;
                            }
                        }
                        done.push(now);
                        from.into_iter().filter(|&r| r != was).collect()
                    }
                    // Its position is being asked.
                    Err(()) => {
                        st.stack.push(Value::Cards(all));
                        st.pc = i.at;
                        return false;
                    }
                };
                for (r, moved, _, _) in self.take_all(&from, ev) {
                    let card = moved.id;
                    let before = self.players[r.player].hand.len();
                    self.put_in_hand(r.player, moved, ev);
                    ev.push(Event::AddedToHand { player: r.player, card });
                    // Where it is now: a slot that held it follows it
                    // (Sangan's `cannot_activate($user, $out.1)` after
                    // `add_to_hand($out.1)` locks the card added).
                    let now = if self.players[r.player].hand.len() > before { CardRef::hand(r.player, before) } else { r };
                    // Its own effect on being added from the Deck (Watapon).
                    if r.loc == Location::Deck && now.loc == Location::Hand && self.card(card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::AddedFromDeck)) {
                        self.spawn_trigger(now, card, Trigger::AddedFromDeck, None);
                    }
                    for (_, slot) in st.outs.iter_mut().chain(st.targets.iter_mut()) {
                        for x in slot.iter_mut().filter(|x| **x == r) {
                            *x = now;
                        }
                    }
                    done.push(now);
                }
                st.stack.push(Value::Cards(done));
            }
            // Destroyed in the N-th End Phase of those players after this
            // turn (Steel Scorpion).
            Op::DestroyAt => {
                let n = i.args[0].int() as u32;
                let mask = i.args[1].int() as u16;
                // 0: this turn's End Phase (Karate Man, Limiter Removal).
                // Both players' (Zone Eater): this turn's End Phase is the 1st.
                let any = n > 0 && mask == who::USER | who::OPP;
                let (left, whose, since) = match n {
                    0 => (1, self.turn_player, self.turn - 1),
                    _ if any => (n, self.turn_player, self.turn - 1),
                    _ => (n, if mask == who::USER { me } else { opponent(me) }, self.turn),
                };
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.doom = Some(crate::state::Doom { left, of: left, whose, since, any });
                    }
                }
            }
            // Halved until the End Phase of its controller's next turn,
            // doubled after (Hourglass of Courage).
            Op::HalveThenDouble => {
                let (tp, turn) = (self.turn_player, self.turn);
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.halved_until = Some(if r.player == tp { turn + 2 } else { turn + 1 });
                    }
                }
            }
            // It can't attack during its controller's next turn (Electric
            // Lizard).
            Op::CannotAttackNextTurn => {
                let tp = self.turn_player;
                let turn = self.turn;
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turn = Some(if r.player == tp { turn + 2 } else { turn + 1 });
                    }
                }
            }
            // Discarded from the hand to the GY.
            Op::Discard => {
                let mut done = Vec::new();
                let from: Vec<CardRef> = cards(pop()).into_iter().filter(|r| r.loc == Location::Hand).collect();
                self.lasting.discarded_to_grave = 0;
                for (r, moved, _, owner) in self.take_all(&from, ev) {
                    let card = moved.id;
                    let before = self.players[owner].graveyard.len();
                    self.put_in_grave(owner, moved, false);
                    self.lasting.discarded_to_grave += (self.players[owner].graveyard.len() > before) as u32;
                    ev.push(Event::Discard { player: r.player, card });
                    // By the effect of a card, not as a cost (Blessings of
                    // the Nile), and into the GY.
                    let by = (!ctx.paying && self.players[owner].graveyard.len() > before).then_some(me);
                    self.note_discard(r.player, card, by);
                    done.push(r);
                    // By an effect of the opponent's card (Electric Snake).
                    let at = CardRef::new(owner, Location::Grave, self.players[owner].graveyard.len().saturating_sub(1));
                    if me != r.player && self.holds(at, card) {
                        self.spawn_trigger(at, card, Trigger::Discarded, None);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // Monsters Tributed (a cost), from the field or the hand
            // (Valkyrion the Magna Warrior).
            Op::Tribute => {
                let from: Vec<CardRef> =
                    cards(pop()).into_iter().filter(|&r| matches!(r.loc, Location::Monster | Location::Hand) || self.field_card(r).is_some_and(|f| f.union != 0)).collect();
                // Mask of Restrict, there as it resolves: nothing is
                // Tributed.
                let from = if self.no_tributes() { Vec::new() } else { from };
                let done = self.tribute_cards(&from, ev);
                st.stack.push(Value::Cards(done));
            }
            // At random (the duel's own random numbers, so a replay agrees).
            Op::Random => {
                let count = int(pop()).max(0) as usize;
                let mut cands = cards(pop());
                cands.shuffle(&mut self.rng);
                cands.truncate(count);
                st.stack.push(Value::Cards(cands));
            }
            // The player orders the top cards of their Deck (Big Eye): they
            // pick them from the top down, the last left at the bottom of
            // them.
            Op::ReorderDeckTop => {
                let n = int(pop()).max(0) as usize;
                let Some(Value::Players(ps)) = pop() else { return true };
                let Some(&p) = ps.first() else { return true };
                let len = self.players[p].deck.len();
                let k = n.min(len);
                if k < 2 {
                    return true;
                }
                // The last card of a Deck is its top.
                let top: Vec<CardRef> = (0..k).map(|j| CardRef::new(p, Location::Deck, len - 1 - j)).collect();
                if ctx.picked.len() < k {
                    // All of them, in order: the first picked goes on top.
                    let options: Vec<CardRef> = top.iter().copied().filter(|r| !ctx.picked.contains(r)).collect();
                    let left = k - ctx.picked.len();
                    self.picking = Some(Picking { good: true, ordered: true, ..Picking::new(p, ctx.card, format!("Order the top {k} cards of your Deck (1 goes on top)"), options, left, left) });
                    st.stack.push(Value::Players(ps));
                    st.stack.push(Value::Int(n as i32));
                    st.pc = i.at;
                    return false;
                }
                let mut order = std::mem::take(&mut ctx.picked);
                let rest: Vec<CardRef> = top.iter().copied().filter(|r| !order.contains(r)).collect();
                order.extend(rest);
                // Reordered in place: the cards haven't left the Deck.
                let deck = &mut self.players[p].deck;
                let picked: Vec<Card> = order.iter().filter_map(|&r| deck.card(r.idx)).collect();
                deck.truncate(len - k);
                for c in picked.into_iter().rev() {
                    deck.put_back(deck.len(), c);
                }
            }
            // Its ATK during this damage calculation (Sanga of the Thunder).
            Op::SetStats => {
                let def = int(pop());
                let atk = int(pop());
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.final_stats = Some([atk, def]);
                    }
                }
            }
            Op::SetAtk => {
                let n = int(pop());
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.calc_atk = Some(n);
                    }
                }
            }
            Op::LoseLp => {
                let amount = int(pop());
                let Some(Value::Players(ps)) = pop() else { return true };
                for p in ps {
                    self.change_lp(p, -amount, LpCause::Other, ev);
                }
            }
            // The player answers (`Action::Answer` resumes here).
            // The player declares (`Action::Declare` resumes here).
            Op::Declare => {
                use crate::script::op::declare;
                let raw = i.args[0].int() as u16;
                let pair = raw & declare::PAIR_BY_OPP != 0;
                let by_opp = raw & declare::BY_OPP != 0;
                let second = raw & declare::SECOND != 0;
                let any = raw & declare::ANY != 0;
                let kind = raw & !(declare::PAIR_BY_OPP | declare::BY_OPP | declare::SECOND | declare::ANY);
                let (k, all): (DeclareKind, Vec<String>) = match kind {
                    declare::RACE if any => (DeclareKind::Race, crate::effects::ALL_RACES.iter().map(|s| s.to_string()).collect()),
                    declare::ATTRIBUTE if any => (DeclareKind::Attribute, crate::effects::ALL_ATTRIBUTES.iter().map(|s| s.to_string()).collect()),
                    declare::RACE => (DeclareKind::Race, crate::effects::RACES.iter().map(|s| s.to_string()).collect()),
                    declare::ATTRIBUTE => (DeclareKind::Attribute, crate::effects::ATTRIBUTES.iter().map(|s| s.to_string()).collect()),
                    // Any name: `Action::DeclareName` keeps it on this card.
                    declare::CARD_NAME => (DeclareKind::Name, Vec::new()),
                    declare::LEVEL | declare::COUNT => (DeclareKind::Option, Vec::new()),
                    _ => {
                        let labels = match &i.args[1] {
                            crate::script::load::Arg::Str(q) => q.split('|').map(str::to_string).collect(),
                            _ => Vec::new(),
                        };
                        (DeclareKind::Option, labels)
                    }
                };
                // Earthshaker: the player declares 2, the opponent picks 1
                // of them.
                let need = if pair { 3 } else { 1 };
                let n = ctx.declared.len();
                // Skull Lair: the Levels of face-up monsters on the field,
                // up to `max`; the value is the Level.
                let max = (kind == declare::LEVEL || kind == declare::COUNT).then(|| int(pop()));
                if let Some(max) = max
                    && n < need
                {
                    // Blast Magician: 1 up to the most it can remove.
                    let levels = if kind == declare::COUNT { (1..=max.max(0) as u16).collect() } else { self.levels_on_field(max) };
                    let options = levels.iter().map(|l| if kind == declare::COUNT { l.to_string() } else { format!("Level {l}") }).collect();
                    self.declaring = Some((me, ctx.card, k, options, levels));
                    st.stack.push(Value::Int(max));
                    st.pc = i.at;
                    return false;
                }
                if n < need {
                    let (who, values): (PlayerId, Vec<u16>) = match n {
                        // DNA Checkup: their second is another than the first.
                        0 if second && by_opp => (opponent(me), (0..all.len() as u16).filter(|&v| st.declared != Some(v as i32)).collect()),
                        0 => (if by_opp { opponent(me) } else { me }, (0..all.len() as u16).collect()),
                        1 if pair => (me, (0..all.len() as u16).filter(|&v| v != ctx.declared[0]).collect()),
                        _ => (opponent(me), ctx.declared[..2].to_vec()),
                    };
                    let options = values.iter().map(|&v| all.get(v as usize).cloned().unwrap_or_default()).collect();
                    self.declaring = Some((who, ctx.card, k, options, values));
                    st.pc = i.at;
                    return false;
                }
                let d = ctx.declared.drain(..need).last().unwrap_or(0);
                // This card keeps it (DNA Surgery, The Regulation of Tribe).
                self.lasting.declares += 1;
                let at = self.lasting.declares;
                if let Some(f) = ctx.this.and_then(|t| self.field_card_mut(t)) {
                    if second {
                        f.declared_second = Some(d);
                    } else {
                        f.declared = Some(d);
                        f.declared_at = at;
                    }
                } else if let Some(t) = ctx.this {
                    self.sigil_declares(t, second, d);
                }
                if !second {
                    st.declared = Some(d as i32);
                }
                st.stack.push(Value::Int(d as i32));
            }
            Op::Ask | Op::AskOpp => {
                if ctx.answers.is_empty() {
                    let q = match &i.args[0] {
                        crate::script::load::Arg::Str(q) => q.clone(),
                        _ => String::new(),
                    };
                    // `by = $opp`: the opponent answers (Magic Drain).
                    let who = if i.op == Op::AskOpp { opponent(me) } else { me };
                    self.asking = Some((who, ctx.card, q));
                    st.pc = i.at;
                    return false;
                }
                let yes = ctx.answers.remove(0);
                if yes && self.sigil_name(ctx.card) == Some("plants_vs_zombies") {
                    self.deed(me, "zombies_ate_the_plant");
                }
                st.stack.push(Value::Int(yes as i32));
            }
            // Till the end of the turn (Rush Recklessly).
            Op::BoostLasting => {
                let targets = cards(pop());
                let mode = int(pop());
                let until = if mode == 1 {
                    u32::MAX
                } else if mode == 2 {
                    BATTLE_PHASE_BOOST
                } else if mode == 3 {
                    DAMAGE_CALC_BOOST
                } else if mode == 4 {
                    self.turn + 1
                } else if mode == 5 {
                    UNTIL_NEGATED_BOOST
                } else if mode == 6 {
                    self.turn + if self.turn_player == me { 2 } else { 1 }
                } else if self.turn_player == me {
                    self.turn + 1
                } else {
                    self.turn
                };
                let env = Env::of_ctx(ctx);
                for r in targets {
                    let atk = self.vm_int_on(code, i.args[0].int() as usize, &env, r, st);
                    let def = self.vm_int_on(code, i.args[1].int() as usize, &env, r, st);
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.boosts.push((atk, def, until));
                    }
                    self.note_by_sigil(ctx.card, r, until);
                }
            }
            Op::BoostTurn | Op::BoostScaled => {
                let scaled = i.op == Op::BoostScaled;
                let turn = self.turn;
                let env = Env::of_ctx(ctx);
                for r in cards(pop()) {
                    let atk = self.vm_int_on(code, i.args[0].int() as usize, &env, r, st);
                    let def = self.vm_int_on(code, i.args[1].int() as usize, &env, r, st);
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        let slot = if scaled { &mut m.turn_scaled } else { &mut m.turn_boost };
                        let (a, d) = match *slot {
                            Some((a, d, t)) if t == turn => (a, d),
                            _ => (0, 0),
                        };
                        *slot = Some((a + atk, d + def, turn));
                        if !scaled {
                            let (a, d) = m.turn_gains.filter(|&(_, _, t)| t == turn).map_or((0, 0), |(a, d, _)| (a, d));
                            m.turn_gains = Some((a + atk.max(0), d + def.max(0), turn));
                        }
                    }
                    self.note_by_sigil(ctx.card, r, turn);
                }
            }
            // Coins tossed, not called: how many came up Heads (Barrel
            // Dragon).
            Op::TossCoins => {
                let n = int(pop()).clamp(0, 16);
                let Some(mut results) = self.coins_kept(me, n as usize, ev) else {
                    st.stack.push(Value::Int(n));
                    st.pc = i.at;
                    return false;
                };
                self.coin_results(ctx.link, &mut results);
                st.stack.push(Value::Int(results.iter().filter(|&&h| h).count() as i32));
            }
            // A six-sided die (Skull Dice): `rolled()` reads it after.
            Op::RollDie | Op::RollDieByOpp => {
                // The opponent rolls it (Sanctuary); Dice Re-Roll may have it
                // rolled again.
                let roller = if i.op == Op::RollDie { me } else { opponent(me) };
                let Some(result) = self.rolls_kept(roller, 1, ev).and_then(|r| r.first().copied()) else {
                    st.pc = i.at;
                    return false;
                };
                st.rolled = result as i32;
                st.stack.push(Value::Int(st.rolled));
            }
            // For the battle being fought (Kuriboh).
            Op::NoBattleDamage => {
                let Some(Value::Players(ps)) = pop() else { return true };
                if self.attack.is_some() {
                    for p in ps {
                        self.no_battle_damage[p] = true;
                    }
                }
            }
            // The Battle Phase is over (The Unhappy Maiden): `advance`
            // moves on to Main Phase 2 once the chain is done.
            Op::EndBattlePhase => {
                if self.phase == Phase::Battle {
                    self.battle_ended = Some(self.turn);
                }
            }
            // Before the damage step: it never comes.
            Op::NegateAttack => {
                if let Some((a, _)) = self.attacking() {
                    let declared = |t: &Todo| matches!(t, Todo::DamageStart { attacker, .. } if *attacker == a.idx);
                    self.todo.retain(|t| !declared(t));
                    self.spawned.retain(|t| !declared(t));
                    self.end_battle_step();
                    ev.push(Event::AttackNegated { player: a.player });
                }
            }
            // To the opponent of its controller, for good (Mushroom Man #2).
            Op::GiveControl => {
                let mut done = Vec::new();
                for r in cards(pop()) {
                    if r.loc == Location::Monster
                        && self.field_card(r).is_some()
                        && let Some(to) = self.move_control(r, opponent(r.player), None, ev)
                    {
                        done.push(to);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // A monster or Spell/Trap on the field keeps the mark with it;
            // a card in a pile (a GY) keeps it till it leaves.
            Op::Mark => {
                for r in cards(pop()) {
                    if is_field(r.loc) {
                        if let Some(f) = self.field_card_mut(r) {
                            f.marked = true;
                        }
                    } else if let Some(t) = self.tracked(r) {
                        self.marked_left.push(t.uid);
                    }
                }
            }
            // Back from the GY at the user's next Standby Phase (Revival Jam).
            Op::SummonAtStandby => {
                let position = if i.args[0].int() & 1 == 1 { Position::FaceUpDefense } else { Position::FaceUpAttack };
                // The next turn's, whoever's (Vampire's Curse), or the user's.
                let standby_of = if i.args[0].int() & 2 != 0 { opponent(self.turn_player) } else { me };
                for r in cards(pop()).into_iter().filter(|r| r.loc == Location::Grave) {
                    if let Some(t) = self.tracked(r) {
                        let card = self.card_at(r).unwrap_or_default();
                        self.timed_summons.push(TimedSummon { card, is: t, owner: r.player, standby_of, position });
                    }
                }
            }
            Op::Unmark => {
                for r in cards(pop()) {
                    if let Some(t) = self.tracked(r) {
                        self.marked_left.retain(|&u| u != t.uid);
                    }
                    if let Some(f) = self.field_card_mut(r) {
                        f.marked = false;
                    }
                }
            }
            Op::AddCounter => {
                for r in cards(pop()) {
                    if let Some(f) = self.field_card_mut(r).filter(|f| f.position.is_face_up()) {
                        f.counters += 1;
                    }
                }
            }
            // Face-up in the user's Spell & Trap Zones, not activated
            // (Destiny Board's "Spirit Message" cards); a Field Spell in
            // their Field Zone, the one there going to the GY (Ocean
            // Dominion).
            Op::PlaceFaceUp => {
                let mut done = Vec::new();
                let what: Vec<CardRef> = cards(pop()).into_iter().filter(|r| matches!(r.loc, Location::Hand | Location::Deck)).collect();
                for r in what {
                    if self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.subtypes.contains(&crate::card::Subtype::Field)) {
                        done.extend(self.place_field_spell(me, r, ev));
                        continue;
                    }
                    if self.players[me].free_spell_trap_zone().is_none() {
                        continue;
                    }
                    let Some(r) = self.tracked(r).and_then(|t| self.find(t)) else { continue };
                    let Some((moved, _)) = self.take(r, ev) else { continue };
                    let card = moved.id;
                    let zone = self.players[me].free_spell_trap_zone().expect("checked");
                    self.players[me].spell_traps[zone] = Some(FieldCard::placed(moved, Position::FaceUpAttack, self.turn));
                    ev.push(Event::Placed { player: me, card });
                    done.push(CardRef::spell_trap(me, zone));
                }
                st.stack.push(Value::Cards(done));
            }
            Op::DestroyAtDamageEnd => {
                for r in cards(pop()) {
                    if let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) {
                        self.doomed_at_damage_end.push(t);
                    }
                }
            }
            // Every face-up Equip Card on the field to that monster, or
            // destroyed (Collected Power, rule `collected-power`).
            Op::CollectEquips => {
                let to = cards(pop()).into_iter().find(|&m| m.loc == Location::Monster && self.field_card(m).is_some_and(|f| f.position.is_face_up()));
                let equips: Vec<CardRef> = (0..2)
                    .flat_map(|p| (0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(p, z)))
                    .filter(|&r| {
                        self.field_card(r).is_some_and(|f| f.position.is_face_up() && !f.tie.link)
                            && (self.field_card(r).is_some_and(|f| f.equipped_to.is_some())
                                || self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Equip)))
                    })
                    .collect();
                let mut done = Vec::new();
                let mut doomed = Vec::new();
                for r in equips {
                    match to {
                        Some(m) if self.is_equipped_to(r, m) => done.push(r),
                        Some(m) if self.equip_targets(r).contains(&m) && self.regear(r, m, ev) => done.push(r),
                        _ => doomed.push(r),
                    }
                }
                for r in doomed {
                    self.destroy(r, false, ev);
                }
                st.stack.push(Value::Cards(done));
            }
            // That monster attacks instead (Dark Spirit of the Silent).
            Op::ChangeAttacker => {
                let mut done = Vec::new();
                if let Some(&n) = cards(pop()).iter().find(|r| r.loc == Location::Monster)
                    && let Some((a, target)) = self.attacking()
                    && n.player == a.player
                    && n != a
                    && let Some(t) = self.tracked(n)
                {
                    self.attack = Some((n, target, t));
                    for todo in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
                        if let Todo::DamageStart { attacker, card, .. } = todo
                            && *attacker == a.idx
                        {
                            *attacker = n.idx;
                            *card = t;
                        }
                    }
                    if let Some(m) = self.field_card_mut(n) {
                        m.attacked_this_turn = true;
                        m.attacks_this_turn = m.attacks_this_turn.saturating_add(1);
                    }
                    self.bp_attacker = Some(t.uid);
                    ev.push(Event::AttackChanged { player: n.player, attacker: n.idx, target, own: false });
                    done.push(n);
                }
                st.stack.push(Value::Cards(done));
            }
            Op::DestroyAtBattleEnd => {
                for r in cards(pop()) {
                    if let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) {
                        self.doomed_at_battle_end.push(t);
                    }
                }
            }
            Op::ShuffleDeck => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.shuffle_deck(p);
                        ev.push(Event::DeckShuffled { player: p });
                    }
                }
            }
            // From the hand, in the order given: the first lowest (Yado
            // Karu).
            Op::ToDeckBottom => {
                let mut placed = [0usize; 2];
                // From the Deck too: its top card to the bottom (Maharaghi).
                let hand: Vec<CardRef> = cards(pop()).into_iter().filter(|r| matches!(r.loc, Location::Hand | Location::Grave | Location::Deck)).collect();
                let mut taken = self.take_all(&hand, ev);
                taken.sort_by_key(|(r, ..)| hand.iter().position(|h| h == r));
                for (_, moved, _, owner) in taken {
                    let card = moved.id;
                    self.players[owner].deck.insert(placed[owner], moved);
                    placed[owner] += 1;
                    ev.push(Event::ReturnedToDeck { player: owner, card, bottom: true });
                }
            }
            // Original ATK and DEF switched this turn (Shield & Sword).
            Op::SwapAtkDef => {
                let turn = self.turn;
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.swapped_turn = Some(turn);
                    }
                }
            }
            // Negated for the rest of the turn (Mystic Probe).
            Op::NegateTurn => {
                let turn = self.turn;
                for r in cards(pop()) {
                    if let Some(f) = self.field_card_mut(r).filter(|f| f.position.is_face_up()) {
                        f.negated_turn = Some(turn);
                        // Copycat's stats go for good (ygopro's RESET_DISABLE).
                        f.final_stats = None;
                    }
                }
            }
            // For the rest of this turn (Dark Magic Curtain): by the card
            // whose effect this is, they may still Special Summon.
            // Last Will: its `from: granted;` effect is the user's for the
            // rest of the turn, once.
            Op::FaceDownSafe => self.face_down_safe.push(self.turn),
            Op::SetBaseStats => {
                let def = int(pop());
                let atk = int(pop());
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.base_stats = Some([atk, def]);
                    }
                }
            }
            Op::LaterDraw => {
                if let Some(Value::Players(ps)) = pop()
                    && let Some(effect) = self.card(ctx.card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later))
                {
                    let owner = ctx.this.map(|r| self.owner_of(r)).unwrap_or(me);
                    for whose in ps {
                        self.laters.push(Later { player: me, turn: self.turn, whose, card: ctx.card, owner, effect, same_turn: false, draw: true, at: None });
                    }
                }
            }
            // The Secret of the Bandit: once on a monster, however many.
            Op::RegisterBattleDamage => {
                let what = cards(pop());
                if let Some(effect) = self.card(ctx.card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Registered)) {
                    let is = ctx.this.and_then(|r| self.tracked(r));
                    for r in what {
                        let Some(m) = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) else { continue };
                        let uid = m.uid;
                        if self.registered.iter().any(|g| g.monster == uid && g.turn == self.turn && g.card == ctx.card) {
                            continue;
                        }
                        self.registered.push(super::types::Registered { player: me, turn: self.turn, card: ctx.card, is, effect, monster: uid });
                    }
                }
            }
            Op::StruggleEnd => self.struggles.push((self.turn, me)),
            // Last Turn: the rest comes once the duel is open again.
            Op::LastTurn => {
                let kept = cards(pop()).into_iter().find_map(|r| self.tracked(r));
                self.last_turn = Some(LastTurn {
                    player: me,
                    card: ctx.card,
                    turn: self.turn,
                    kept,
                    summoned: None,
                    stage: LastTurnStage::Summon,
                    back_to: self.phase,
                    saved: Vec::new(),
                    battle_ended: None,
                    bp_attacker: None,
                });
            }
            Op::AddShield => {
                for r in cards(pop()) {
                    if let Some(f) = self.field_card_mut(r).filter(|f| f.position.is_face_up()) {
                        f.shields = f.shields.saturating_add(1);
                    }
                }
            }
            Op::AsTrapMonster => {
                let a = |k: usize| i.args[k].int();
                // The Type and Attribute it declared (Swamp Mirrorer).
                let kept = ctx.this.and_then(|t| self.field_card(t)).map(|f| (f.declared, f.declared_second));
                let race = if a(0) == 0xFF { kept.and_then(|k| k.0).unwrap_or(0) as usize } else { a(0) as usize };
                let attribute = if a(1) == 0xFF { kept.and_then(|k| k.1).unwrap_or(0) as usize } else { a(1) as usize };
                // `trap = false`: not a Trap Card (Tiki Peace's).
                self.trap_monster_next = Some(crate::state::TrapMonster { race: race as u8, attribute: attribute as u8, level: (a(2) & 0xFF) as u8, atk: a(3) as i16 as i32, def: a(4) as i16 as i32, effect: a(2) & 0x100 != 0, not_trap: a(2) & 0x200 != 0, name: 0 });
            }
            Op::ExtraAttack => {
                for r in cards(pop()) {
                    if let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) {
                        self.extra_attacks.push((t, self.turn));
                    }
                }
            }
            // Super Rejuvenation: in this turn's End Phase; already in it,
            // once this chain is done.
            Op::LaterThisTurn => {
                if pop().is_some()
                    && let Some(effect) = self.card(ctx.card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later))
                {
                    let owner = ctx.this.map(|r| self.owner_of(r)).unwrap_or(me);
                    let later = Later { player: me, turn: self.turn, whose: self.turn_player, card: ctx.card, owner, effect, same_turn: true, draw: false, at: ctx.this.filter(|r| r.loc == Location::Monster) };
                    if self.phase == Phase::End {
                        self.spawned.push(Todo::RunLater(later));
                    } else {
                        self.laters.push(later);
                    }
                }
            }
            // The Puppet Magic of Dark Ruler: the player picks, then Done.
            Op::SelectLevelSum => {
                let cands: Vec<CardRef> = cards(pop()).into_iter().filter(|&r| r.loc == Location::Monster && self.level_of(r) > 0).collect();
                let level = int(pop());
                if !ctx.pick_done {
                    if level <= 0 || !self.level_sum_completes(&cands, &[], level) {
                        st.stack.push(Value::Cards(Vec::new()));
                        return true;
                    }
                    self.picking = Some(Picking { ritual: Some(level), sum_exact: true, ..Picking::new(me, ctx.card, format!("Choose monsters whose Levels total exactly {level}"), cands.clone(), 1, cands.len()) });
                    st.stack.push(Value::Int(level));
                    st.stack.push(Value::Cards(cands));
                    st.pc = i.at;
                    return false;
                }
                let picked: Vec<CardRef> = ctx.picked.iter().copied().filter(|r| cands.contains(r)).collect();
                ctx.pick_done = false;
                ctx.picked.clear();
                st.stack.push(Value::Cards(if self.level_sum_fine(&picked, level) { picked } else { Vec::new() }));
            }
            Op::Later => {
                if let Some(Value::Players(ps)) = pop()
                    && let Some(effect) = self.card(ctx.card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later))
                {
                    let owner = ctx.this.map(|r| self.owner_of(r)).unwrap_or(me);
                    for whose in ps {
                        self.laters.push(Later { player: me, turn: self.turn, whose, card: ctx.card, owner, effect, same_turn: false, draw: false, at: None });
                    }
                }
            }
            Op::Grant => {
                if let Some(effect) = self.card(ctx.card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Granted))
                    && let Some(t) = ctx.this.and_then(|r| self.tracked(r))
                {
                    let owner = ctx.this.map(|r| self.owner_of(r)).unwrap_or(me);
                    self.grants.push(Grant { player: me, turn: self.turn, card: ctx.card, owner, uid: t.uid, effect });
                }
            }
            // Waboku: for the rest of the turn.
            // Ancient Lamp: the attacker battles its controller's own
            // monster; the Damage Step goes on with it.
            Op::BattleOwn => {
                let to = cards(pop());
                let mut done = Vec::new();
                if let Some(&new) = to.iter().find(|r| r.loc == Location::Monster)
                    && let Some((a, _)) = self.attacking()
                    && new.player == a.player
                    && new != a
                    && let Some(id) = self.tracked(new)
                {
                    let target = AttackTarget::Monster(new.idx);
                    if let Some(at) = self.attack.as_mut() {
                        at.1 = target;
                    }
                    self.attack_on_own = true;
                    for t in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
                        if let Todo::DamageFlip { attacker, target: tt, defender, .. } = t
                            && *attacker == a.idx
                        {
                            *tt = target;
                            *defender = Some(id);
                        }
                    }
                    ev.push(Event::AttackChanged { player: a.player, attacker: a.idx, target, own: true });
                    done.push(new);
                }
                st.stack.push(Value::Cards(done));
            }
            Op::ApplyToOther => {
                for r in cards(pop()) {
                    let Some(id) = self.card_at(r) else { continue };
                    if let Some(k) = self.chain.iter().rposition(|l| l.source == r && crate::ridden::same(l.card, id) && l.card_activation && !l.negated)
                        && !self.to_other_player.contains(&k)
                    {
                        self.to_other_player.push(k);
                    }
                }
            }
            Op::NoDamageUntil => {
                if let Some(Value::Players(ps)) = pop() {
                    let through = self.turn + 1;
                    self.no_damage_until.extend(ps.into_iter().map(|p| (p, through)));
                }
            }
            Op::NoBattleDamageTurn | Op::BattleProofTurn => {
                if let Some(Value::Players(ps)) = pop() {
                    let turn = self.turn;
                    let list = if i.op == Op::NoBattleDamageTurn { &mut self.no_damage_turn } else { &mut self.battle_proof_turn };
                    for p in ps {
                        list.push((p, turn));
                    }
                }
            }
            // Bait Doll.
            Op::ForceActivate => {
                for r in cards(pop()) {
                    let Some(id) = self.card_at(r) else { continue };
                    if r.loc != Location::SpellTrap || self.field_card(r).is_none_or(|f| f.position.is_face_up()) {
                        continue;
                    }
                    ev.push(Event::Revealed { player: r.player, card: id });
                    if self.card(id).is_none_or(|c| c.kind != CardKind::Trap) {
                        continue;
                    }
                    match self.forceable(r, id) {
                        Some(effect) => {
                            let trigger = self.card(id).and_then(|c| c.effects.get(effect)).map_or(Trigger::Quick, |e| e.trigger);
                            self.forced = Some(Pending { player: r.player, source: r, card: id, trigger, trigger_card: None, is: self.tracked(r), trigger_id: None, effect, news: News::default(), order: 0 });
                        }
                        // Its timing is wrong: destroyed face-down.
                        None => {
                            self.destroy(r, false, ev);
                        }
                    }
                }
            }
            Op::GraveBanishFromField => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.grave_field_locks.push((p, self.turn));
                    }
                }
            }
            Op::NoSummons => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.summon_locks.push((p, self.turn, ctx.card));
                    }
                }
            }
            // Tokens of the card, as many as asked and the zones allow
            // (Multiply, Jam Breeding Machine): none while the user can't
            // summon them.
            Op::SummonTokens => {
                let token = i.args[0].int() as CardId;
                let flags = i.args[1].int() as u16;
                let position = if flags & 0xFF == crate::script::op::position::DEFENSE { Position::FaceUpDefense } else { Position::FaceUpAttack };
                let n = int(pop()).max(0) as usize;
                let mut done = Vec::new();
                // Ojama Trio: to the opponent's field.
                let to = if flags & crate::script::op::TOKENS_TO_OPPONENT != 0 { opponent(me) } else { me };
                // What a sigil gives them (`atk =`, `race =`...).
                let given = self.token_next.unwrap_or_default();
                let races = given.traits.races.map_or_else(|| self.races_in(to, Location::Monster, token), |b| super::stats::names_in(&crate::effects::ALL_RACES, b));
                if self.special_locked(me, ctx.card) || self.summon_banned(me, token) || self.cannot_place_as(to, token, &races, true, &[]) || position == Position::FaceUpDefense && self.no_defense_summons(me) {
                    self.token_next = None;
                    st.stack.push(Value::Cards(done));
                    return true;
                }
                // Cobra Jar: its player chooses each Token's position first.
                let choose = flags & 0xFF == crate::script::op::position::TOKEN_CHOICE;
                if choose && ctx.positions.len() < n.min(self.players[me].free_monster_zones()) {
                    self.choosing_position = Some((me, ctx.card, token));
                    self.choosing_set = false;
                    st.stack.push(Value::Int(n as i32));
                    st.pc = i.at;
                    return false;
                }
                // All at the same time: one summon.
                let spawned_from = self.spawned.len();
                self.token_next = None;
                self.lasting.declares += 1;
                let at = self.lasting.declares;
                for _ in 0..n {
                    if !self.has_room(to, 0) {
                        break;
                    }
                    let position = match choose && !ctx.positions.is_empty() {
                        true if ctx.positions.remove(0) => Position::FaceUpDefense,
                        true => Position::FaceUpAttack,
                        false => position,
                    };
                    let Some(r) = self.summon_token(to, token, position, ctx.card, ev) else { break };
                    if let Some(m) = self.field_card_mut(r) {
                        m.token_from = Some((ctx.card, done.len() as u8));
                        if given != TokenNext::default() {
                            m.base_stats = given.stats;
                            m.traits.push(crate::state::Traits { at, ..given.traits });
                            m.leave_damage = given.leave_damage;
                        }
                    }
                    if flags & crate::script::op::TOKENS_NO_TRIBUTE_SUMMON != 0
                        && let Some(uid) = self.field_card(r).map(|m| m.uid)
                    {
                        self.untributable.push(uid);
                    }
                    if flags & crate::script::op::TOKENS_NO_TRIBUTE_SUMMON_THIS_TURN != 0
                        && let Some(uid) = self.field_card(r).map(|m| m.uid)
                    {
                        self.untributable_turn.push((uid, self.turn));
                    }
                    done.push(r);
                }
                self.group_summons(spawned_from);
                st.stack.push(Value::Cards(done));
            }
            // Soul Exchange: the opponent's monsters the user may Tribute
            // this turn as their own.
            Op::TributeAsOwn => {
                let turn = self.turn;
                for r in cards(pop()).into_iter().filter(|r| r.loc == Location::Monster && r.player != me) {
                    if let Some(t) = self.tracked(r) {
                        self.tribute_as_own.push((me, t, turn));
                    }
                }
            }
            // Soul Exchange's oath: no Battle Phase this turn.
            Op::NoBattlePhase => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.no_battle_phase.push((p, self.turn, ctx.card));
                    }
                }
            }
            // Till the end of the Battle Phase (Fairy Box).
            Op::SetAtkBattle => {
                let n = int(pop());
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(t) = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()).map(|m| m.tracked()) {
                        self.battle_atk.retain(|&(u, _)| u != t);
                        self.battle_atk.push((t, n));
                    }
                }
            }
            // Till the user's next turn (Cold Wave).
            Op::NoSpellTraps => {
                let until = if me == self.turn_player { self.turn + 2 } else { self.turn + 1 };
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.no_spell_traps.push((p, until));
                    }
                }
            }
            // Every effect that adds or subtracts ATK or DEF is reversed
            // till the End Phase (Reverse Trap).
            Op::ReverseAtkDef => {
                self.reversed_turn = Some(self.turn);
            }
            // Those players' monsters can't change position, by their
            // controllers, during their next turn (Mesmeric Control).
            Op::NoPositionChanges => {
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        // Their next turn: not this one if it is theirs.
                        let next = if p == self.turn_player { self.turn + 2 } else { self.turn + 1 };
                        self.position_locks.push((p, next));
                    }
                }
            }
            // Its controller can't change its position this turn (Dark
            // Zebra).
            // 1: till the End Phase of the controller's next turn (Goblin
            // Attack Force).
            Op::KeepPosition => {
                let next = int(pop()) == 1;
                let until = self.turn + 2;
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.position_changed_this_turn = true;
                        if next {
                            m.kept_until = Some(until);
                        }
                    }
                }
            }
            Op::EquipMonster => {
                let def = int(pop());
                let atk = int(pop());
                let to = cards(pop()).into_iter().next();
                let what = cards(pop());
                let original = i.args[0].int() as u16 & crate::script::op::EQUIP_MONSTER_ORIGINAL != 0;
                let control = i.args[0].int() as u16 & crate::script::op::EQUIP_MONSTER_CONTROL != 0;
                let mut done = Vec::new();
                if let Some(to) = to.filter(|&t| t.loc == Location::Monster && self.field_card(t).is_some_and(|m| m.position.is_face_up())) {
                    let from: Vec<CardRef> = what.into_iter().filter(|&r| r != to && matches!(r.loc, Location::Monster | Location::Grave | Location::Deck)).collect();
                    // Masked Beast Des Gardius: from the Deck, shuffled after.
                    let decks: Vec<PlayerId> = from.iter().filter(|r| r.loc == Location::Deck).map(|r| r.player).collect();
                    let taken = self.take_all(&from, ev);
                    for p in decks {
                        self.shuffle_deck(p);
                    }
                    for (r, moved, _, owner) in taken {
                        let card = moved.id;
                        self.not_to_grave(card);
                        // In its user's Spell & Trap Zone, whoever's the
                        // monster is (Archfiend of Gilfer). No zone: to its
                        // owner's GY.
                        let Some(zone) = self.players[me].free_spell_trap_zone() else {
                            self.put_in_grave(owner, moved, false);
                            ev.push(Event::SentToGrave { player: owner, card });
                            continue;
                        };
                        let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
                        f.owner = (owner != me).then_some(owner);
                        f.equipped_to = self.tracked(to);
                        if original {
                            let c = self.card(card);
                            f.script_original = Some([c.map_or(0, |c| c.atk), c.map_or(0, |c| c.def)]);
                        } else {
                            f.script_equip = [atk, def];
                        }
                        f.tie.control = control;
                        self.players[me].spell_traps[zone] = Some(f);
                        ev.push(Event::Equip { player: me, card, to });
                        // Dark Necrofear: the monster is its user's while
                        // it is on it.
                        if control && to.player != me {
                            self.move_control(to, me, None, ev);
                        }
                        if let Some(m) = self.card_at(to) {
                            self.spawn_trigger(to, m, Trigger::Equipped, Some(CardRef::spell_trap(me, zone)));
                            self.happenings.push(Happening::Equipped { at: to, card: m });
                            self.equip_news(me, card, false);
                        }
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // Skipped the next time it comes (Time Seal).
            Op::SkipNext if i.args[0].int() as u16 == crate::script::op::phase::TURN => {
                if let Some(Value::Players(ps)) = pop() {
                    self.skip_turns.extend(ps);
                }
            }
            Op::SkipNext => {
                use crate::script::op::phase;
                let to = match i.args[0].int() as u16 {
                    phase::DRAW => Phase::Draw,
                    phase::STANDBY => Phase::Standby,
                    phase::MAIN_1 => Phase::Main1,
                    _ => Phase::Battle,
                };
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.skips.push((p, to));
                    }
                }
            }
            // Set from the user's hand (Dust Tornado), Deck (Pure Chaos) or
            // GY (Spellbook), the last first so the others keep their places.
            Op::SetCard => {
                let mut what: Vec<CardRef> = cards(pop()).into_iter().filter(|r| (matches!(r.loc, Location::Hand | Location::Deck) || r.loc == Location::Grave && !self.grave_locked(me)) && r.player == me && !self.spell_trap_sets_locked(me)).collect();
                what.sort_by_key(|r| std::cmp::Reverse(r.idx));
                let mut done = Vec::new();
                for r in what {
                    if r.loc == Location::Hand {
                        if self.set_spell_trap(me, r.idx, ev) {
                            done.push(r);
                        }
                        continue;
                    }
                    // A Field Spell from the GY goes to the Field Zone, the
                    // one there to the GY.
                    if r.loc == Location::Grave && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.subtypes.contains(&Subtype::Field)) {
                        let Some((moved, _)) = self.take(r, ev) else { continue };
                        if self.players[me].field_zone.is_some() {
                            self.send_to_grave(CardRef::field_zone(me), ev);
                        }
                        ev.push(Event::SetSpellTrap { player: me, zone: 0, card: moved.id, field: true });
                        self.players[me].field_zone = Some(FieldCard::placed(moved, Position::FaceDownDefense, self.turn));
                        done.push(CardRef::field_zone(me));
                        continue;
                    }
                    // A monster (Haunted Castle): Set, not Special Summoned.
                    if let Some(card) = self.card_at(r).filter(|&id| self.card(id).is_some_and(|c| c.is_monster())) {
                        if self.players[me].free_monster_zone().is_some() && !self.no_monster_sets(me) && !self.cannot_place(me, card, self.no_sets(), &[])
                            && let Some((moved, _)) = self.take(r, ev)
                        {
                            let up = self.no_sets();
                            let zone = self.place_monster(me, moved, if up { Position::FaceUpDefense } else { Position::FaceDownDefense }).expect("a free zone");
                            let at = CardRef::monster(me, zone);
                            ev.push(Event::Summon { player: me, card, zone, set: true });
                            self.happenings.push(Happening::Set { at, card });
                            self.sigils_hear(crate::script::op::event::SET, me, 0, Some(at), super::sigils::News::default());
                            done.push(at);
                        }
                        continue;
                    }
                    let (Some(zone), Some(card)) = (self.players[me].free_spell_trap_zone(), self.card_at(r)) else { continue };
                    if self.card(card).is_none_or(|c| c.subtypes.contains(&Subtype::Field)) {
                        continue;
                    }
                    let Some((moved, _)) = self.take(r, ev) else { continue };
                    self.players[me].spell_traps[zone] = Some(FieldCard::placed(moved, Position::FaceDownDefense, self.turn));
                    ev.push(Event::SetSpellTrap { player: me, zone, card, field: false });
                    done.push(CardRef::spell_trap(me, zone));
                }
                st.stack.push(Value::Cards(done));
            }
            // Into the owner's Deck, shuffled (The Forceful Sentry), or on top
            // of it (Sword of Deep-Seated).
            Op::ToDeck | Op::ToDeckTop => {
                let top = i.op == Op::ToDeckTop;
                let mut done = Vec::new();
                let mut owners = Vec::new();
                for (r, moved, _, owner) in self.take_all(&cards(pop()), ev) {
                    let card = moved.id;
                    if self.banished_leaving(owner, moved) {
                        continue;
                    }
                    self.not_to_grave(card);
                    if self.card(card).is_some_and(|c| c.is_token()) {
                        continue;
                    }
                    if self.card(card).is_some_and(|c| c.is_extra_deck()) {
                        self.players[owner].extra.push(moved);
                        ev.push(Event::ReturnedToExtra { player: owner, card });
                    } else {
                        // From the Deck (Drill Bug): the Deck is shuffled,
                        // then it goes on top.
                        if top && r.loc == Location::Deck {
                            self.shuffle_deck(owner);
                        }
                        let is = moved.tracked();
                        self.players[owner].deck.push(moved);
                        ev.push(Event::ReturnedToDeck { player: owner, card, bottom: false });
                        if !top {
                            owners.push(owner);
                        }
                        self.returned_to_deck(r, card, is);
                    }
                    done.push(r);
                }
                owners.dedup();
                for p in owners {
                    self.players[p].deck.shuffle(&mut self.rng);
                    ev.push(Event::DeckShuffled { player: p });
                }
                st.stack.push(Value::Cards(done));
            }
            // Its ATK till the end of this turn (Goddess of Whim).
            Op::SetAtkTurn => {
                let n = int(pop());
                let turn = self.turn;
                for r in cards(pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.turn_atk = Some((n, turn));
                    }
                }
            }
            // Until the End Phase (Change of Heart).
            Op::TakeControl | Op::TakeControlBattle | Op::TakeControlKeep | Op::TakeControlYours => {
                // The turn whose End Phase gives it back.
                let turn = match i.op {
                    Op::TakeControlKeep => None,
                    Op::TakeControlYours if self.turn_player != me => Some(self.turn + 1),
                    Op::TakeControlYours if self.phase == Phase::End => Some(self.turn + 2),
                    _ => Some(self.turn),
                };
                let mut done = Vec::new();
                for r in cards(pop()) {
                    if let Some(to) = self.move_control(r, me, turn, ev) {
                        done.push(to);
                    }
                }
                // Back as the Battle Phase ends (else in the End Phase).
                if i.op == Op::TakeControlBattle {
                    let back: Vec<Tracked> = done.iter().filter_map(|&r| self.tracked(r)).collect();
                    self.control_back_at_battle_end.extend(back);
                }
                st.stack.push(Value::Cards(done));
            }
            // The effect of their chain links (Anti Raigeki on Raigeki).
            Op::NegateEffect => {
                let mut done = Vec::new();
                for r in cards(pop()).into_iter().filter(|&r| !self.unnegatable_at(r)).collect::<Vec<_>>() {
                    let Some(id) = self.card_at(r) else { continue };
                    if let Some(l) = self.chain.iter_mut().rev().find(|l| l.source == r && crate::ridden::same(l.card, id) && !l.negated) {
                        l.negated = true;
                        ev.push(Event::Negated { player: l.player, card: id, by: Some(ctx.card) });
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // A Spell/Trap Card's activation on the chain: negated (Magic
            // Jammer; "and if you do, destroy it" is the script's).
            Op::NegateActivation => {
                let mut done = Vec::new();
                for r in cards(pop()).into_iter().filter(|&r| !self.unnegatable_at(r)).collect::<Vec<_>>() {
                    let Some(id) = self.card_at(r) else { continue };
                    // A monster effect's activation too (Gravekeeper's
                    // Watcher).
                    let monster_effect = self.card(id).is_some_and(|c| c.is_monster());
                    // A sigil's: a face-up Spell/Trap's effect's too.
                    let by_sigil = self.sigil_resolving();
                    if let Some(l) = self.chain.iter_mut().rev().find(|l| l.source == r && crate::ridden::same(l.card, id) && (l.card_activation || r.loc == Location::Monster || monster_effect || by_sigil) && !l.negated) {
                        l.negated = true;
                        let p = l.player;
                        if let Some(li) = self.chain.iter().rposition(|l| l.source == r && crate::ridden::same(l.card, id)) {
                            self.lasting.unactivated.push(li);
                        }
                        // An opponent's activation a Counter Trap negated
                        // (Van'Dalgyon the Dark Dragon Lord): the last
                        // Counter Trap's, all it negated (rule
                        // `van-dalgyon`).
                        if p != me
                            && self.is_counter_trap(ctx.card)
                            && !self.lasting.in_damage_step
                            && let Some(counter) = ctx.this.and_then(|t| self.tracked(t))
                        {
                            let kind = match self.card(id).map(|c| c.kind) {
                                Some(CardKind::Spell) => 1,
                                Some(CardKind::Trap) => 2,
                                _ => 4,
                            };
                            let types = match self.lasting.counter_negated {
                                Some((q, c, t, false)) if q == me && c == counter => t | kind,
                                _ => kind,
                            };
                            self.lasting.counter_negated = Some((me, counter, types, false));
                            self.happenings.push(Happening::CounterNegated { player: me });
                        }
                        ev.push(Event::Negated { player: p, card: id, by: Some(ctx.card) });
                        done.push(r);
                        // Its oath, paid as it was activated, goes with it
                        // (Soul Exchange's Battle Phase, Dark Magic
                        // Curtain's Summons): the latest of that card's.
                        let turn = self.turn;
                        if let Some(k) = self.no_battle_phase.iter().rposition(|&e| e == (p, turn, id)) {
                            self.no_battle_phase.remove(k);
                        }
                        if let Some(k) = self.summon_locks.iter().rposition(|&e| e == (p, turn, id)) {
                            self.summon_locks.remove(k);
                        }
                        if let Some(k) = self.lasting.no_activations.iter().rposition(|&e| e == (p, turn, id)) {
                            self.lasting.no_activations.remove(k);
                        }
                        // Chaos Sorcerer may attack after all.
                        if let Some(k) = self.tracked(r).and_then(|t| self.lasting.attack_oaths.iter().rposition(|&e| e == (t, turn))) {
                            self.lasting.attack_oaths.remove(k);
                            if let Some(m) = self.field_card_mut(r) {
                                m.no_attack_turn = None;
                            }
                        }
                        if let Some(k) = self.lasting.rules.iter().rposition(|t| t.oath && t.player == p && t.card == id && t.turn == turn) {
                            self.lasting.rules.remove(k);
                        }
                        // "You can only activate ... once per Duel" (The Seal
                        // of Orichalcos, Exchange of the Spirit): a Card's
                        // activation negated may be tried again (rule
                        // `activate-once-negated`).
                        let card_link = self.chain.iter().rev().find(|l| l.source == r && crate::ridden::same(l.card, id)).filter(|l| l.card_activation).map(|l| l.effect as u16);
                        if let Some(e) = card_link
                            && let Some(d) = self.card(id).and_then(|c| c.effects.get(e as usize))
                        {
                            let (duel, turn_limit) = (d.once_per_duel_by_name, d.once_per_turn_by_name);
                            let key = self.name_key(id);
                            if duel && let Some(k) = self.used_this_duel.iter().rposition(|u| *u == (p, key.clone(), e)) {
                                self.used_this_duel.remove(k);
                            }
                            if turn_limit && let Some(k) = self.used_this_turn.iter().rposition(|u| *u == (p, key.clone(), e)) {
                                self.used_this_turn.remove(k);
                            }
                        }
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            // A summon under way: negated, it never succeeds (no window, no
            // FLIP effect); the monster stays till the script destroys it.
            Op::NegateSummon => {
                let mut done = Vec::new();
                for r in cards(pop()) {
                    let Some(id) = self.card_at(r) else { continue };
                    let pending = |t: &Todo| matches!(t, Todo::SummonDone { r: x, card, .. } | Todo::WouldSummon { r: x, card, .. } if *x == r && *card == id);
                    if !self.todo.iter().chain(&self.spawned).any(pending) {
                        continue;
                    }
                    self.todo.retain(|t| !pending(t) && !matches!(t, Todo::Window { cause: WindowCause::WouldSummon(x), .. } if *x == r));
                    self.spawned.retain(|t| !pending(t) && !matches!(t, Todo::Window { cause: WindowCause::WouldSummon(x), .. } if *x == r));
                    ev.push(Event::Negated { player: r.player, card: id, by: Some(ctx.card) });
                    let is = self.tracked(r);
                    self.lasting.unsummoned.extend(is);
                    self.release_summon_triggers();
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            // Those players can't activate cards (or their effects) with
            // these names for the rest of the turn (Sangan).
            Op::CannotActivate => {
                let named = cards(pop());
                let who = match pop() {
                    Some(Value::Players(p)) => p,
                    _ => Vec::new(),
                };
                for r in named {
                    let Some(id) = self.card_at(r) else { continue };
                    let key = self.name_key(id);
                    for &p in &who {
                        if !self.name_locks.contains(&(p, key.clone())) {
                            self.name_locks.push((p, key.clone()));
                        }
                    }
                }
            }
            // An LP cost (Seven Tools of the Bandit); `half` (Solemn
            // Judgment).
            Op::PayLp => {
                let n = int(pop());
                let half = i.args[0].int() as u16 & crate::script::op::PAY_LP_HALF != 0;
                let who = match pop() {
                    Some(Value::Players(p)) => p,
                    _ => Vec::new(),
                };
                for p in who {
                    let n = if ctx.free_lp && p == me {
                        0
                    } else if half {
                        self.players[p].lp / 2
                    } else {
                        n
                    };
                    if n > 0 {
                        self.pay_lp_cost(p, n, ctx.this.filter(|&r| self.holds(r, ctx.card)), ev);
                    }
                }
            }
            // This card answers the link of `$event.card`: destroyed instead
            // of its controller's Traps when that link would destroy them
            // (Fake Trap). It stays on the field till the chain is resolved.
            Op::DestroyInstead => {
                let Some(&at) = cards(pop()).first() else { return true };
                let answered = ctx.trigger_card.and_then(|t| self.chain.iter().rposition(|l| l.source == t));
                if let Some(link) = answered
                    && self.holds(at, ctx.card)
                    && let Some(is) = self.tracked(at)
                {
                    self.decoys.push(Decoy { player: me, at, card: ctx.card, is, link });
                }
            }
            // The link of `$event.card` this card answered destroys none of
            // those players' monsters (White Hole).
            Op::NotDestroyedByAnswered => {
                let who = match pop() {
                    Some(Value::Players(p)) => p,
                    _ => Vec::new(),
                };
                if let Some(link) = ctx.trigger_card.and_then(|t| self.chain.iter().rposition(|l| l.source == t)) {
                    for player in who {
                        self.spared.push(Spared { player, link });
                    }
                }
            }
            Op::Act => return self.vm_call(i.args[0].int() as usize, i.at, st, ctx, ev),
            // For the rest of the turn (Charm of Shabti).
            Op::TurnRule => {
                let raw = i.args[0].int() as u16;
                let pred = i.args[1].int() as u16;
                // Amazoness Scouts: the monsters it holds for now.
                let only = (raw & crate::script::op::rule::THIS_TURN_CURRENT != 0).then(|| {
                    (0..2)
                        .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
                        .filter(|&r| self.field_card(r).is_some() && self.turn_pred(me, ctx.card, pred, r))
                        .filter_map(|r| self.tracked(r))
                        .collect()
                });
                let rule = lasting::TurnRule { kind: raw & !crate::script::op::rule::THIS_TURN_CURRENT, player: me, card: ctx.card, pred, turn: self.turn, oath: ctx.paying, only };
                self.lasting.rules.retain(|t| t.turn == rule.turn);
                self.lasting.rules.push(rule);
            }
            Op::PiercingTurn | Op::DirectTurn => {
                let direct = (i.op == Op::DirectTurn).then(|| i.args[0].int() as i32);
                let turn = self.turn;
                for r in cards(pop()) {
                    if let Some(is) = self.tracked(r).filter(|_| r.loc == Location::Monster) {
                        self.turn_grants.push(TurnGrant { is, turn, direct });
                    }
                }
            }
            // Exchange of the Spirit: the cards aren't "sent" to the GY.
            Op::SwapDeckGrave => {
                let piles = [0, 1].map(|p| {
                    let pl = &mut self.players[p];
                    pl.grave_proper.clear();
                    let (deck, grave) = (pl.deck.len(), pl.graveyard.len());
                    (pl.deck.drain(0..deck), pl.graveyard.drain(0..grave))
                });
                for (p, (deck, grave)) in piles.into_iter().enumerate() {
                    for c in grave {
                        if self.card(c.id).is_some_and(|d| d.is_extra_deck()) {
                            self.players[p].extra.push(c);
                            ev.push(Event::ReturnedToExtra { player: p, card: c.id });
                        } else {
                            self.players[p].deck.push(c);
                        }
                    }
                    // The Deck's top card is at the bottom of the GY.
                    for c in deck.into_iter().rev() {
                        self.deck_face_up.retain(|&u| u != c.uid);
                        // Another player's card (Parasite Paracide): theirs.
                        let owner = match self.foreign.iter().position(|&(u, _)| u == c.uid) {
                            Some(k) => self.foreign.remove(k).1,
                            None => p,
                        };
                        self.players[owner].graveyard.push(c);
                    }
                }
                for p in 0..2 {
                    self.shuffle_deck(p);
                    ev.push(Event::DeckShuffled { player: p });
                }
            }
            Op::TrapFromHand => {
                if let Some(Value::Players(ps)) = pop() {
                    let turn = self.turn;
                    self.hand_traps.extend(ps.into_iter().map(|p| (p, turn)));
                }
            }
            Op::Condemn => {
                let left = i.args[0].int() as u32;
                let target = cards(pop()).into_iter().filter(|r| r.loc == Location::Monster).find_map(|r| self.tracked(r));
                if let Some(target) = target
                    && let Some(f) = ctx.this.filter(|t| t.loc == Location::Monster).and_then(|t| self.field_card_mut(t)).filter(|f| f.position.is_face_up())
                {
                    f.condemned = Some(crate::state::Condemned { target, left, by: me });
                }
            }
            // Wandering Mummy: the first picked goes in the first of the
            // zones, and so on.
            Op::RearrangeFaceDown => {
                let Some(Value::Players(ps)) = pop() else { return true };
                let Some(&p) = ps.first() else { return true };
                let all: Vec<CardRef> = (0..MONSTER_ZONES)
                    .map(|z| CardRef::monster(p, z))
                    .filter(|&r| self.field_card(r).is_some_and(|f| f.position == Position::FaceDownDefense))
                    .collect();
                if all.len() < 2 {
                    return true;
                }
                if ctx.picked.len() < all.len() {
                    let options: Vec<CardRef> = all.iter().copied().filter(|r| !ctx.picked.contains(r)).collect();
                    let left = options.len();
                    self.picking = Some(Picking { good: true, ordered: true, ..Picking::new(p, ctx.card, "Rearrange your face-down monsters (1 goes in the first zone)".into(), options, left, left) });
                    st.stack.push(Value::Players(ps));
                    st.pc = i.at;
                    return false;
                }
                let order = std::mem::take(&mut ctx.picked);
                let mut taken: Vec<Option<FieldCard>> = order.iter().map(|r| self.players[p].monsters[r.idx].take()).collect();
                for (to, f) in all.iter().zip(taken.iter_mut()) {
                    self.players[p].monsters[to.idx] = f.take();
                }
            }
            Op::RollOff => {
                let (mine, theirs) = loop {
                    let Some(r) = self.toss(true, &[me, opponent(me)], ev) else {
                        st.pc = i.at;
                        return false;
                    };
                    if r[0] != r[1] {
                        break (i32::from(r[0]), i32::from(r[1]));
                    }
                };
                st.rolled = mine.max(theirs);
                st.stack.push(Value::Players(vec![if mine < theirs { me } else { opponent(me) }]));
            }
            Op::RollDieAgain => {
                let again = i.args[0].int() as u8;
                loop {
                    let Some(result) = self.rolls_kept(me, 1, ev).and_then(|r| r.first().copied()) else {
                        st.pc = i.at;
                        return false;
                    };
                    st.rolled = result as i32;
                    if result != again {
                        break;
                    }
                }
                st.stack.push(Value::Int(st.rolled));
            }
            Op::Remember => {
                let n = int(pop()).max(0) as u16;
                if let Some(t) = ctx.this.filter(|&t| self.is_sigil(t)) {
                    self.sigil_declares(t, false, n);
                } else if let Some(f) = ctx.this.and_then(|t| self.field_card_mut(t)) {
                    f.declared = Some(n);
                }
                // For the rest of this effect, even with the card gone
                // (Chaos Emperor Dragon).
                st.declared = Some(i32::from(n));
            }
            // Toon Defense.
            Op::MakeDirect => self.make_attack_direct(ev),
            // Timidity.
            Op::ProtectSet => {
                let until = opponent(me);
                let in_end = (self.phase == Phase::End && self.turn_player == until).then_some(self.turn);
                self.set_shields.push(SetShield { until, in_end });
            }
            // Pyro Clock of Destiny: what the count reaches happens now.
            Op::AdvanceTurnCount => {
                for r in cards(pop()) {
                    if r.loc == Location::SpellTrap {
                        let Some(timer) = self.lasting_left(r) else { continue };
                        if let Some(f) = self.field_card_mut(r) {
                            f.counter += 1;
                        }
                        if timer.left <= 1 {
                            self.destroy(r, false, ev);
                        }
                        continue;
                    }
                    let Some(uid) = self.tracked(r).map(|t| t.uid) else { continue };
                    // Final Countdown.
                    self.count_down(|c| c.uid == uid, ev);
                    let mut due = Vec::new();
                    self.returns.retain_mut(|t| {
                        if t.counter != Some(uid) {
                            return true;
                        }
                        t.left = t.left.saturating_sub(1);
                        if t.left == 0 {
                            due.push(*t);
                        }
                        t.left > 0
                    });
                    self.give_back(due, ev);
                }
            }
            // Reckless Greed: they don't add up.
            Op::SkipDraws => {
                let n = int(pop()).max(0) as u32;
                if let Some(Value::Players(ps)) = pop() {
                    for p in ps {
                        self.skip_draws[p] = self.skip_draws[p].max(n);
                    }
                }
            }
            // Pharaoh's Treasure: into its controller's Deck.
            Op::ToDeckFaceUp => {
                for (r, moved, _, owner) in self.take_all(&cards(pop()), ev) {
                    if self.banished_leaving(owner, moved) {
                        continue;
                    }
                    self.not_to_grave(moved.id);
                    if owner != r.player {
                        self.foreign.push((moved.uid, owner));
                    }
                    self.players[r.player].deck.push(moved);
                    self.deck_face_up.push(moved.uid);
                    ev.push(Event::ReturnedToDeck { player: r.player, card: moved.id, bottom: false });
                    self.shuffle_deck(r.player);
                    ev.push(Event::DeckShuffled { player: r.player });
                }
            }
            // Targets are chosen at activation (rule `target-means-target`).
            _ => {}
        }
        true
    }
}

