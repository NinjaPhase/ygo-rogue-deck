//! The AI file's rule list: what to do with the cards no behaviour plays.
//!
//! Rules are tried top to bottom; the first with a legal action whose
//! conditions hold is played, its `pick` choosing between several. They go
//! by what an effect does (its script's categories), not by which card it
//! is.

pub mod equips;
pub mod waste;

use serde::{Deserialize, Serialize};

use crate::CardId;
use crate::action::{Action, AttackTarget};
use crate::engine::{Duel, PromptKind, opponent};
use crate::log::describe::describe_action;
use crate::phase::Phase;
use crate::state::{CardRef, Location, PlayerId, Position};

use super::behaviour::aim::targets;
use super::respond_ok;
use super::trace::{Decision, Rejected, RuleTrace, Scored};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    /// Activate a trap in a response window (or chain).
    Respond,
    /// Choose the targets of a mandatory effect (a flipped monster's).
    FlipEffect,
    Activate,
    NormalSummon,
    SetMonster,
    FlipSummon,
    ChangePosition,
    SetSpellTrap,
    Attack,
    /// Skip the Battle Phase (go to End / Main 2 without attacking).
    EndPhase,
}

/// What a card's activate effect does, for `activate` rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    Equip,
    Damage,
    Recover,
    DestroyAll,
    /// Destroys only (or chosen) opponent cards.
    DestroyOpponent,
    Draw,
    /// A Field Spell.
    Field,
    /// Special Summon from a GY.
    Revive,
    Banish,
    /// Change a monster's battle position.
    Position,
    /// Fusion Summon (Polymerization).
    Fusion,
    /// Stays on the field with a lasting effect.
    Lasting,
    /// An equip that weakens or stops the monster (Germ Infection,
    /// Paralyzing Potion); `equip` is only the helpful ones.
    Weaken,
    /// Burn paid for by tributing a monster (Catapult Turtle).
    TributeBurn,
    /// A coin toss decides it (Time Wizard, Barrel Dragon).
    Coin,
    /// Add cards from the Deck or GY to the hand.
    Search,
    /// Take control of the opponent's monster.
    Control,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardFilter {
    Spell,
    Trap,
    Monster,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cond {
    Always,
    /// The opponent controls more monsters than we do.
    OpponentMoreMonsters,
    /// We control no monsters.
    NoOwnMonsters,
    /// Our LP is below the value.
    LpBelow(i32),
    /// The opponent's LP is below the value.
    OpponentLpBelow(i32),
    /// It is this phase.
    Phase(Phase),
    /// Summon: the monster's ATK beats every face-up opponent monster.
    BeatsOpponentStrongest,
    /// Summon/set: the monster's ATK does NOT beat the opponent's strongest.
    WeakerThanOpponent,
    /// Attack: direct, or the known target loses the battle.
    WinsBattle,
    /// Activate: the effect's target is our own monster.
    TargetOwn,
    /// Activate: the effect's target is the opponent's monster.
    TargetOpponent,
    /// Change position: the monster is in ATK and would lose to the
    /// opponent's strongest attacker.
    Threatened,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    #[default]
    First,
    HighestAtk,
    HighestDef,
    LowestAtk,
    /// Attack: direct first, then the strongest monster we can beat.
    BestAttack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub action: RuleAction,
    #[serde(default)]
    pub effect: Option<EffectKind>,
    #[serde(default)]
    pub card: Option<CardFilter>,
    #[serde(default)]
    pub when: Vec<Cond>,
    #[serde(default)]
    pub pick: Pick,
}

/// The first rule with a legal action whose conditions hold, and its
/// best action by the rule's `pick`.
pub fn choose(rules: &[Rule], duel: &Duel, me: PlayerId, legal: &[Action], mut trace: Option<&mut Decision>) -> Option<Action> {
    for (index, rule) in rules.iter().enumerate() {
        let matched: Vec<&Action> = legal.iter().filter(|a| matches_rule(duel, me, rule, a)).collect();
        if let Some(t) = trace.as_deref_mut() {
            t.rules_checked = index + 1;
            if !matched.is_empty() {
                let mut rt = RuleTrace {
                    index,
                    rule: serde_json::to_string(rule).unwrap_or_default(),
                    matched: matched.len(),
                    rejected: Vec::new(),
                    candidates: Vec::new(),
                };
                for a in &matched {
                    match rule.when.iter().find(|c| !cond_holds(duel, me, **c, a)) {
                        Some(c) => rt.rejected.push(Rejected {
                            action: describe_action(duel, a),
                            cond: cond_name(*c),
                            why: cond_why(duel, me, *c, a),
                        }),
                        None => rt.candidates.push(Scored {
                            action: describe_action(duel, a),
                            score: score(duel, me, rule.pick, a),
                        }),
                    }
                }
                t.rules.push(rt);
            }
        }
        let candidates: Vec<&Action> =
            matched.into_iter().filter(|a| rule.when.iter().all(|c| cond_holds(duel, me, *c, a))).collect();
        if let Some(best) = candidates.into_iter().max_by_key(|a| score(duel, me, rule.pick, a)) {
            if let Some(t) = trace {
                t.path = "rules".into();
                t.chosen_rule = Some(index);
            }
            return Some(best.clone());
        }
    }
    None
}

fn cond_name(c: Cond) -> String {
    match serde_json::to_value(c) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(v) => v.to_string(),
        Err(_) => format!("{c:?}"),
    }
}

/// The numbers a condition looked at, for a trace.
fn cond_why(duel: &Duel, me: PlayerId, c: Cond, a: &Action) -> String {
    let op = opponent(me);
    let card_atk = subject_atk(duel, me, a);
    let strongest = || opponent_strongest(duel, me).map_or("none face-up".to_string(), |s| s.to_string());
    let refs = |t: &[CardRef]| t.iter().map(|r| format!("p{}", r.player)).collect::<Vec<_>>().join(", ");
    match c {
        Cond::Always => String::new(),
        Cond::OpponentMoreMonsters => format!(
            "they have {}, we have {}",
            duel.players[op].monster_count(),
            duel.players[me].monster_count()
        ),
        Cond::NoOwnMonsters => format!("we have {}", duel.players[me].monster_count()),
        Cond::LpBelow(v) => format!("our LP {} vs {v}", duel.players[me].lp),
        Cond::OpponentLpBelow(v) => format!("their LP {} vs {v}", duel.players[op].lp),
        Cond::Phase(_) => format!("it is {}", duel.phase.label()),
        Cond::BeatsOpponentStrongest | Cond::WeakerThanOpponent => {
            format!("ATK {card_atk} vs their strongest {}", strongest())
        }
        Cond::WinsBattle => match a {
            Action::Attack { attacker, target: AttackTarget::Monster(z) } => {
                let atk = duel.atk(CardRef::monster(me, *attacker));
                let r = CardRef::monster(op, *z);
                match duel.field_card(r).map(|m| m.position) {
                    Some(Position::FaceUpAttack) => format!("ATK {atk} vs ATK {}", duel.atk(r)),
                    Some(Position::FaceUpDefense) => format!("ATK {atk} vs DEF {}", duel.def(r)),
                    _ => format!("ATK {atk} vs a face-down monster (needs 1800)"),
                }
            }
            _ => "not an attack".into(),
        },
        Cond::TargetOwn | Cond::TargetOpponent => {
            let t = targets(a);
            if t.is_empty() { "no targets".into() } else { format!("targets {}", refs(t)) }
        }
        Cond::Threatened => format!("ATK {card_atk} vs their best attacker"),
    }
}

/// The card an action is "about" (summoned monster, attacker, activated card).
fn subject(duel: &Duel, me: PlayerId, a: &Action) -> Option<CardId> {
    let p = &duel.players[me];
    match a {
        Action::NormalSummon { hand_idx, .. }
        | Action::SetMonster { hand_idx, .. }
        | Action::SetSpellTrap { hand_idx } => p.hand.get(*hand_idx).copied(),
        Action::FlipSummon { zone } | Action::ChangePosition { zone } => {
            duel.card_at(CardRef::monster(me, *zone))
        }
        Action::Attack { attacker, .. } => duel.card_at(CardRef::monster(me, *attacker)),
        Action::Activate { source, .. } => duel.card_at(*source),
        _ => None,
    }
}

/// The ATK of the monster an action is about, as it would be on our field.
fn subject_atk(duel: &Duel, me: PlayerId, a: &Action) -> i32 {
    subject(duel, me, a).map_or(0, |id| duel.stats_if_played(me, id).0)
}

fn matches_rule(duel: &Duel, me: PlayerId, rule: &Rule, a: &Action) -> bool {
    let kind = duel.prompt().kind;
    let kind_ok = match (rule.action, a) {
        (RuleAction::FlipEffect, Action::Activate { .. }) => matches!(kind, PromptKind::ChooseTargets { .. }),
        // Don't chain to our own cards, or answer our own summons.
        (RuleAction::Respond, Action::Activate { .. }) => respond_ok(duel, me),
        (RuleAction::Activate, Action::Activate { .. }) => kind == PromptKind::Idle,
        (RuleAction::NormalSummon, Action::NormalSummon { .. })
        | (RuleAction::SetMonster, Action::SetMonster { .. })
        | (RuleAction::FlipSummon, Action::FlipSummon { .. })
        | (RuleAction::ChangePosition, Action::ChangePosition { .. })
        | (RuleAction::SetSpellTrap, Action::SetSpellTrap { .. })
        | (RuleAction::Attack, Action::Attack { .. }) => true,
        (RuleAction::EndPhase, Action::ToEndPhase) => true,
        _ => false,
    };
    if !kind_ok {
        return false;
    }
    let card = subject(duel, me, a).and_then(|id| duel.card(id));
    if let Some(f) = rule.card {
        let ok = card.is_some_and(|c| match f {
            CardFilter::Spell => c.kind == crate::card::CardKind::Spell,
            CardFilter::Trap => c.kind == crate::card::CardKind::Trap,
            CardFilter::Monster => c.is_monster(),
        });
        if !ok {
            return false;
        }
    }
    if let Some(kind) = rule.effect {
        let Some(id) = card.map(|c| c.id) else {
            return false;
        };
        let Some(data) = duel.card(id) else { return false };
        // A card's effect says what it does in its script's categories.
        let Some(eff) = data.effects.iter().find(|e| e.trigger != crate::effects::Trigger::Flip || kind == EffectKind::Position) else {
            return false;
        };
        use crate::script::op::category as cat;
        let bit = match kind {
            EffectKind::Damage => cat::DAMAGE,
            EffectKind::Recover => cat::RECOVER,
            EffectKind::DestroyAll => cat::DESTROY_ALL,
            EffectKind::DestroyOpponent => cat::DESTROY_OPP,
            EffectKind::Revive => cat::REVIVE,
            EffectKind::Lasting => cat::LASTING,
            EffectKind::Draw => cat::DRAW,
            EffectKind::Banish => cat::BANISH,
            EffectKind::Position => cat::POSITION,
            EffectKind::Fusion => cat::FUSION,
            EffectKind::Control => cat::CONTROL,
            _ => 0,
        };
        let ok = match kind {
            // A Field Spell's lasting boost.
            EffectKind::Field => data.subtypes.contains(&crate::card::Subtype::Field),
            // Only the helpful ones; `weaken` has the others.
            EffectKind::Equip => eff.is_equip() && !equips::harms(duel, data) && !equips::takes_control(data),
            EffectKind::Weaken => equips::harms(duel, data),
            // Equips have rules of their own, which choose the monster.
            EffectKind::Lasting => eff.script.category & bit != 0 && !eff.is_equip(),
            _ => bit != 0 && eff.script.category & bit != 0,
        };
        if !ok {
            return false;
        }
    }
    true
}

/// The opponent's strongest face-up battle stat (ATK if in attack, else DEF).
fn opponent_strongest(duel: &Duel, me: PlayerId) -> Option<i32> {
    let op = opponent(me);
    (0..duel.players[op].monsters.len())
        .map(|z| CardRef::monster(op, z))
        .filter_map(|r| {
            let m = duel.field_card(r)?;
            match m.position {
                Position::FaceUpAttack => Some(duel.atk(r)),
                Position::FaceUpDefense => Some(duel.def(r)),
                Position::FaceDownDefense => None,
            }
        })
        .max()
}

fn cond_holds(duel: &Duel, me: PlayerId, c: Cond, a: &Action) -> bool {
    let op = opponent(me);
    let card_atk = subject_atk(duel, me, a);
    match c {
        Cond::Always => true,
        Cond::OpponentMoreMonsters => {
            duel.players[op].monster_count() > duel.players[me].monster_count()
        }
        Cond::NoOwnMonsters => duel.players[me].monster_count() == 0,
        Cond::LpBelow(v) => duel.players[me].lp < v,
        Cond::OpponentLpBelow(v) => duel.players[op].lp < v,
        Cond::Phase(p) => duel.phase == p,
        Cond::BeatsOpponentStrongest => opponent_strongest(duel, me).is_none_or(|s| card_atk > s),
        Cond::WeakerThanOpponent => opponent_strongest(duel, me).is_some_and(|s| card_atk <= s),
        Cond::WinsBattle => match a {
            Action::Attack { attacker, target } => {
                let atk = duel.atk(CardRef::monster(me, *attacker));
                match target {
                    AttackTarget::Direct => true,
                    AttackTarget::Monster(z) => {
                        let r = CardRef::monster(op, *z);
                        match duel.field_card(r).map(|m| m.position) {
                            Some(Position::FaceUpAttack) => atk > duel.atk(r),
                            Some(Position::FaceUpDefense) => atk > duel.def(r),
                            // Unknown face-down monster: only with a big attacker.
                            _ => atk >= 1800,
                        }
                    }
                }
            }
            _ => false,
        },
        Cond::TargetOwn => targets(a).iter().all(|t| t.player == me) && !targets(a).is_empty(),
        Cond::TargetOpponent => {
            targets(a).iter().all(|t| t.player == op) && !targets(a).is_empty()
        }
        Cond::Threatened => match a {
            Action::ChangePosition { zone } => {
                let r = CardRef::monster(me, *zone);
                let in_atk = duel.field_card(r).is_some_and(|m| m.position.is_attack());
                let their_best_atk = (0..duel.players[op].monsters.len())
                    .map(|z| CardRef::monster(op, z))
                    .filter(|&r| duel.field_card(r).is_some_and(|m| m.position.is_attack()))
                    .map(|r| duel.atk(r))
                    .max();
                in_atk && their_best_atk.is_some_and(|b| b > duel.atk(r))
            }
            _ => false,
        },
    }
}

fn score(duel: &Duel, me: PlayerId, pick: Pick, a: &Action) -> i64 {
    let stat_of = |atk: bool| -> i64 {
        if let Some(&t) = targets(a).first() {
            if t.loc == Location::Monster {
                return i64::from(if atk { duel.atk(t) } else { duel.def(t) });
            }
            // A card in a GY (e.g. Monster Reborn): its printed stats.
            if let Some(c) = duel.card_at(t).and_then(|id| duel.card(id))
                && c.is_monster()
            {
                return i64::from(if atk { c.atk } else { c.def });
            }
        }
        subject(duel, me, a)
            .and_then(|id| duel.card(id))
            .map(|c| i64::from(if atk { c.atk } else { c.def }))
            .unwrap_or(0)
    };
    match pick {
        Pick::First => 0,
        Pick::HighestAtk => stat_of(true),
        Pick::HighestDef => stat_of(false),
        Pick::LowestAtk => -stat_of(true),
        Pick::BestAttack => match a {
            Action::Attack { attacker, target } => {
                let atk = i64::from(duel.atk(CardRef::monster(me, *attacker)));
                match target {
                    AttackTarget::Direct => 100_000 + atk,
                    AttackTarget::Monster(z) => {
                        let r = CardRef::monster(opponent(me), *z);
                        let victim = duel.field_card(r).map(|m| m.position);
                        let value = match victim {
                            Some(Position::FaceUpAttack) => i64::from(duel.atk(r)),
                            Some(Position::FaceUpDefense) => i64::from(duel.def(r)),
                            _ => 0,
                        };
                        // Prefer killing the strongest; use the weakest
                        // attacker that still wins.
                        value * 10 - atk / 10
                    }
                }
            }
            _ => 0,
        },
    }
}
