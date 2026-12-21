//! Computer players.
//!
//! [`RuleAgent`] is driven by an ordered JSON rule list (`assets/data/ai/basic.json`, extended by `assets/data/ai/2004.json`):
//! for each decision it walks the rules top to bottom and takes the first
//! rule that has a matching legal action whose conditions hold, choosing
//! between candidates with the rule's `pick`. If nothing matches it passes
//! or moves to the next phase.
//!
//! ```json
//! { "rules": [
//!   { "action": "respond" },
//!   { "action": "attack", "when": ["wins_battle"], "pick": "best_attack" },
//!   { "action": "normal_summon", "when": ["beats_opponent_strongest"], "pick": "highest_atk" },
//!   { "action": "activate", "effect": "equip", "when": ["target_own"], "pick": "highest_atk" }
//! ] }
//! ```
//!
//! Rules only look at public information plus the agent's own hand.
//!
//! An AI file may also name an `executor`: Rust logic modelled on WindBot
//! (IceYGO/windbot) that decides first, reading its numbers from the file's
//! `tables`. `windbot` is WindBot's `DefaultExecutor` (summon or set,
//! reposition, set spells/traps, attack); `classic2004` adds the per-card
//! play of `Classic2004SmartExecutor`. The rule list then handles what the
//! executor leaves alone. A file can build on another with
//! `"_extends": "basic.json"`: its rules come first, its tables win.

pub mod classic2004;
pub mod scores;
pub mod tables;
pub mod windbot;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::action::{Action, AttackTarget};
use crate::engine::WindowCause;
use crate::engine::{Duel, PromptKind, opponent};
use crate::log::describe::{describe_action, describe_actions};
use crate::state::{CardRef, Location, PlayerId, Position};
use crate::{CardId, DuelError, Phase};

/// Something that picks an action for the prompted player.
pub trait Agent: Send {
    fn choose(&mut self, duel: &Duel, legal: &[Action]) -> Action;

    /// The same choice, and why (for duel logs). By default, no reason.
    fn choose_traced(&mut self, duel: &Duel, legal: &[Action]) -> (Action, Option<Decision>) {
        (self.choose(duel, legal), None)
    }
}

/// Placeholder AI: never does anything, just moves through the phases.
#[derive(Debug, Default, Clone, Copy)]
pub struct PassAgent;

impl Agent for PassAgent {
    fn choose(&mut self, _duel: &Duel, legal: &[Action]) -> Action {
        fallback(legal)
    }
}

fn fallback(legal: &[Action]) -> Action {
    [Action::Pass, Action::NextPhase, Action::EndTurn]
        .into_iter()
        .find(|a| legal.contains(a))
        .unwrap_or_else(|| legal[0].clone())
}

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

/// Rust decision logic an AI file can name (see the module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorKind {
    /// WindBot's `DefaultExecutor`.
    Windbot,
    /// `Classic2004SmartExecutor` on top of WindBot's.
    Classic2004,
}

impl ExecutorKind {
    /// Card handlers and target choices, made before the rule list.
    fn first(self, cx: &scores::Ctx, legal: &[Action]) -> Option<(Action, String)> {
        match self {
            ExecutorKind::Windbot => None,
            ExecutorKind::Classic2004 => classic2004::first(cx, legal, respond_ok(cx.duel, cx.me)),
        }
    }

    /// Summon, Set, reposition and attack, after the rule list's activations.
    fn main(self, cx: &scores::Ctx, legal: &[Action]) -> Option<(Action, String)> {
        match self {
            ExecutorKind::Windbot => windbot::decide(cx, legal),
            ExecutorKind::Classic2004 => classic2004::decide(cx, legal),
        }
    }

    fn pick(self, cx: &scores::Ctx, legal: &[Action]) -> Option<(Action, String)> {
        match self {
            ExecutorKind::Windbot => None,
            ExecutorKind::Classic2004 => classic2004::pick(cx, legal),
        }
    }

    /// Actions only the executor takes, which the rule list must skip:
    /// summons, sets, position changes and attacks, and the activations of
    /// cards it has a handler for (even when the handler holds the card).
    fn claims(self, duel: &Duel, a: &Action) -> bool {
        match a {
            Action::NormalSummon { .. }
            | Action::SetMonster { .. }
            | Action::FlipSummon { .. }
            | Action::ChangePosition { .. }
            | Action::SetSpellTrap { .. }
            | Action::Attack { .. } => true,
            Action::Activate { source, .. } => {
                self == ExecutorKind::Classic2004 && duel.card_at(*source).is_some_and(classic2004::handles)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleSet {
    /// The AI file this one builds on (resolved by `RuleAgent::load`).
    #[serde(rename = "_extends", default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor: Option<ExecutorKind>,
    #[serde(default, skip_serializing_if = "is_default_tables")]
    pub tables: tables::AiTables,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn is_default_tables(t: &tables::AiTables) -> bool {
    *t == tables::AiTables::default()
}

impl RuleSet {
    /// `self` on top of `base`: our rules first, our executor and table
    /// entries win.
    fn over(self, base: RuleSet) -> RuleSet {
        let mut rules = self.rules;
        rules.extend(base.rules);
        RuleSet { extends: None, executor: self.executor.or(base.executor), tables: self.tables.over(&base.tables), rules }
    }
}

#[derive(Debug, Clone)]
pub struct RuleAgent {
    pub rules: RuleSet,
}

fn ai_error(msg: String) -> DuelError {
    DuelError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, msg))
}

impl RuleAgent {
    /// An AI file's text. One with `_extends` needs `from_json_str_in`.
    pub fn from_json_str(s: &str) -> Result<Self, DuelError> {
        let rules: RuleSet = serde_json::from_str(s)?;
        if let Some(e) = &rules.extends {
            return Err(ai_error(format!("_extends {e:?} needs a folder: load the file, or use from_json_str_in")));
        }
        Ok(Self { rules })
    }

    /// An AI file's text, its `_extends` read from `dir`.
    pub fn from_json_str_in(s: &str, dir: impl AsRef<Path>) -> Result<Self, DuelError> {
        Ok(Self { rules: resolve(serde_json::from_str(s)?, dir.as_ref(), &mut Vec::new())? })
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        let path = path.as_ref();
        let mut seen = vec![canonical(path)];
        let set: RuleSet = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        Ok(Self { rules: resolve(set, path.parent().unwrap_or(Path::new(".")), &mut seen)? })
    }

    /// The rules with every `_extends` merged in, as JSON (what a duel log
    /// records, so the AI can be rebuilt from it).
    pub fn resolved_json(&self) -> String {
        serde_json::to_string(&self.rules).unwrap_or_default()
    }
}

fn canonical(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

fn resolve(set: RuleSet, dir: &Path, seen: &mut Vec<PathBuf>) -> Result<RuleSet, DuelError> {
    let Some(parent) = set.extends.clone() else { return Ok(set) };
    let path = dir.join(&parent);
    let key = canonical(&path);
    if seen.contains(&key) {
        return Err(ai_error(format!("_extends cycle at {}", path.display())));
    }
    seen.push(key);
    let text = std::fs::read_to_string(&path).map_err(|e| ai_error(format!("_extends {}: {e}", path.display())))?;
    let base: RuleSet = serde_json::from_str(&text)?;
    let base = resolve(base, path.parent().unwrap_or(dir), seen)?;
    Ok(set.over(base))
}

/// Whether `me` may answer the window open now: not our own chain link,
/// not our own summon.
fn respond_ok(duel: &Duel, me: PlayerId) -> bool {
    match duel.prompt().kind {
        PromptKind::Window { cause: WindowCause::Chain } => duel.chain().last().is_some_and(|l| l.player != me),
        PromptKind::Window { cause: WindowCause::Summon(r) | WindowCause::WouldSummon(r) } => r.player != me,
        PromptKind::Window { .. } => true,
        _ => false,
    }
}

impl Agent for RuleAgent {
    fn choose(&mut self, duel: &Duel, legal: &[Action]) -> Action {
        duel.steady(|| self.decide(duel, legal, None))
    }

    fn choose_traced(&mut self, duel: &Duel, legal: &[Action]) -> (Action, Option<Decision>) {
        let mut d = Decision::default();
        let a = duel.steady(|| self.decide(duel, legal, Some(&mut d)));
        (a, Some(d))
    }
}

impl RuleAgent {
    /// The AI's choice; with `trace`, also why (the same choice either way).
    pub fn decide(&self, duel: &Duel, legal: &[Action], mut trace: Option<&mut Decision>) -> Action {
        let _s = crate::prof::span("ai.decide");
        let me = duel.prompt().player;
        // A script's `call_coin()`: Heads (either is as good).
        if let PromptKind::CallCoin { .. } = duel.prompt().kind {
            if let Some(t) = trace {
                t.path = "call_coin".into();
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return Action::CallCoin { heads: true };
        }
        // A script's `ask(...)`: yes (keeping its card, using a "you
        // can").
        if let PromptKind::Ask { .. } = duel.prompt().kind {
            if let Some(t) = trace {
                t.path = "ask".into();
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return Action::Answer { yes: true };
        }
        // A script's `declare(...)`: the first (a Type: the one most of the
        // opponent's face-up monsters have, for The Regulation of Tribe).
        if let PromptKind::Declare { .. } = duel.prompt().kind {
            let a = duel.ai_declare();
            if let Some(t) = trace {
                t.path = "declare".into();
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return a;
        }
        // A script's `choose_player()` (Mooyan Curry's LP): itself.
        if let PromptKind::ChoosePlayer { .. } = duel.prompt().kind {
            let a = Action::ChoosePlayer { opponent: false };
            if let Some(t) = trace {
                t.path = "choose_player".into();
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return a;
        }
        // A monster a script Special Summons: Defense when it defends
        // better than it attacks.
        if let PromptKind::ChoosePosition { monster, .. } = duel.prompt().kind {
            let defense = duel.card(monster).is_some_and(|c| c.def > c.atk);
            let a = Action::ChoosePosition { defense };
            if let Some(t) = trace {
                t.path = "choose_position".into();
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return a;
        }
        let exec = self.rules.executor;
        let cx = scores::Ctx::new(duel, &self.rules.tables);
        let by_executor = |found: Option<(Action, String)>, trace: Option<&mut Decision>| {
            let (a, why) = found?;
            if let Some(t) = trace {
                t.path = "executor".into();
                t.note = Some(why);
            }
            Some(a)
        };
        // An effect's Normal Summon or Set (Ultimate Offering): as in the
        // Main Phase, else the cheapest summon there is.
        if let PromptKind::SummonOrSet { .. } = duel.prompt().kind {
            let found = windbot::effect_summon(&cx, legal);
            let a = found.as_ref().map_or_else(|| fallback(legal), |(a, _)| a.clone());
            if let Some(t) = trace {
                t.path = "effect_summon".into();
                t.note = found.map(|(_, why)| why);
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return a;
        }
        if let PromptKind::Pick { .. } = duel.prompt().kind {
            if let Some(a) = by_executor(exec.and_then(|e| e.pick(&cx, legal)), trace.as_deref_mut()) {
                return a;
            }
            let a = pick(duel, legal);
            if let Some(t) = trace {
                let good = duel.pick_prompt().is_some_and(|(_, good)| good);
                t.path = "pick".into();
                t.note = Some(match (good, legal.contains(&Action::Pass)) {
                    (true, false) => "good pick: the most valuable".into(),
                    (false, false) => "bad pick: the least valuable".into(),
                    (true, true) => "any number, good: the most valuable, else stop".into(),
                    (false, true) => "any number, bad: one that defends better than it attacks, else stop".into(),
                });
                t.options =
                    legal.iter().map(|o| Scored { action: describe_action(duel, o), score: i64::from(value_of(duel, o)) }).collect();
            }
            return a;
        }
        if let Some(a) = by_executor(exec.and_then(|e| e.first(&cx, legal)), trace.as_deref_mut()) {
            return a;
        }
        // The rule list never aims an effect the wrong way (card handlers
        // above may, on purpose: Book of Moon on our Magician of Faith),
        // nor at a card that is leaving anyway.
        let open: Vec<Action> = legal
            .iter()
            .filter(|a| !exec.is_some_and(|e| e.claims(duel, a)) && !misaimed(duel, me, a) && !wasted(duel, me, a) && !futile_boost(duel, me, a) && !futile_dice(duel, me, a))
            .cloned()
            .collect();
        if let Some(a) = self.rule_list(duel, me, &open, trace.as_deref_mut()) {
            return a;
        }
        if let Some(a) = by_executor(exec.and_then(|e| e.main(&cx, legal)), trace.as_deref_mut()) {
            return a;
        }
        let a = fallback(legal);
        if let Some(t) = trace {
            // Passing a response window is the usual answer, not a gap in
            // the rules.
            // Nothing but moving on was legal: there was no choice.
            let only_moves = legal
                .iter()
                .all(|l| matches!(l, Action::Pass | Action::NextPhase | Action::EndTurn | Action::ToEndPhase));
            let window = !matches!(duel.prompt().kind, PromptKind::Idle);
            t.path = if only_moves {
                "no_choice"
            } else if window && a == Action::Pass {
                "pass"
            } else {
                "fallback"
            }
            .into();
            t.note = Some(format!("no rule matched {} legal action(s): {}", legal.len(), describe_action(duel, &a)));
            t.unclaimed = legal
                .iter()
                .filter(|l| !matches!(l, Action::Pass | Action::NextPhase | Action::EndTurn | Action::ToEndPhase))
                .map(|l| describe_action(duel, l))
                .collect();
        }
        a
    }

    /// The first rule with a legal action whose conditions hold, and its
    /// best action by the rule's `pick`.
    fn rule_list(&self, duel: &Duel, me: PlayerId, legal: &[Action], mut trace: Option<&mut Decision>) -> Option<Action> {
        for (index, rule) in self.rules.rules.iter().enumerate() {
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
}

/// Why the AI chose what it did (`Agent::choose_traced`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// `rules` (a rule chose), `executor` (the file's executor chose;
    /// `note` says why), `declare`, `pick`, `battle_again`,
    /// `no_choice` (only moving on was legal), `pass` (no rule answered a
    /// response window) or `fallback` (there were other actions but no rule
    /// took one: it moved on).
    pub path: String,
    /// How many rules were looked at (up to the one that chose).
    #[serde(default)]
    pub rules_checked: usize,
    /// The rules that had actions of their kind, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<RuleTrace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_rule: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// For `fallback`: the actions it could have taken that no rule took.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unclaimed: Vec<String>,
    /// For `pick` and `declare`: the options and their values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<Scored>,
}

/// One rule, as the AI tried it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleTrace {
    pub index: usize,
    /// The rule, as JSON.
    pub rule: String,
    /// Legal actions of the rule's kind (and effect/card filter).
    pub matched: usize,
    /// Those a `when` condition ruled out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<Rejected>,
    /// Those left, with the rule's `pick` score (the highest wins).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<Scored>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rejected {
    pub action: String,
    /// The first condition that failed.
    pub cond: String,
    /// The numbers behind it.
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scored {
    pub action: String,
    pub score: i64,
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
    let card_atk = subject(duel, me, a).and_then(|id| duel.card(id)).map(|c| c.atk).unwrap_or(0);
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

/// What to pick: the strongest card when the pick is good for us (a
/// summon), the weakest otherwise (a discard).
fn pick(duel: &Duel, legal: &[Action]) -> Action {
    // A Ritual Summon's Tributes: the least valuable that still finish,
    // then Done.
    if duel.pick_ritual().is_some() {
        if legal.contains(&Action::Pass) {
            return Action::Pass;
        }
        return legal.iter().min_by_key(|a| value_of(duel, a)).cloned().unwrap_or_else(|| fallback(legal));
    }
    let good = duel.pick_prompt().is_some_and(|(_, good)| good);
    // Cards in the opponent's hidden hand are picked blind (The
    // Inexperienced Spy): the first.
    let me = duel.prompt().player;
    let blind = |a: &Action| {
        matches!(a, Action::Pick { card } if card.loc == Location::Hand && card.player != me && !duel.players[card.player].hand_shown)
    };
    if let Some(a) = legal.iter().find(|a| blind(a)) {
        return a.clone();
    }
    // "Any number of" (the player may stop): take every good card; of the
    // others (which monsters go face-down), only those that defend better
    // than they attack.
    if legal.contains(&Action::Pass) {
        let defends = |a: &&Action| match a {
            Action::Pick { card } => duel.card_at(*card).and_then(|id| duel.card(id)).map(|c| c.def - c.atk),
            _ => None,
        };
        let best = if good {
            legal.iter().filter(|a| matches!(a, Action::Pick { .. })).max_by_key(|a| value_of(duel, a))
        } else {
            legal.iter().filter(|a| defends(a).is_some_and(|d| d > 0)).max_by_key(|a| defends(a))
        };
        return best.cloned().unwrap_or(Action::Pass);
    }
    let value = |a: &&Action| value_of(duel, a);
    let best = if good { legal.iter().max_by_key(value) } else { legal.iter().min_by_key(value) };
    best.cloned().unwrap_or_else(|| fallback(legal))
}

/// How much a picked card is worth.
fn value_of(duel: &Duel, a: &Action) -> i32 {
    match a {
        Action::Pick { card } => duel
            .card_at(*card)
            .and_then(|id| duel.card(id))
            .map_or(0, |c| if c.is_monster() { c.atk.max(c.def) } else { 1000 }),
        _ => 0,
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
            EffectKind::Equip => cat::EQUIP,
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
            _ => bit != 0 && eff.script.category & bit != 0,
        };        if !ok {
            return false;
        }
    }
    true
}

/// An activation that aims an effect the wrong way: hurting a card of our
/// own on the field (Shrink on our monster) or helping one of the
/// opponent's. Only the choices where the player decides whose card it is
/// count: a card that must target our own ("a monster you control") means
/// it. With several targeting effects, only when every one is misaimed.
fn misaimed(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    let Action::Activate { source, targets } = a else { return false };
    if targets.is_empty() {
        return false;
    }
    let Some(card) = duel.card_at(*source).and_then(|id| duel.card(id)) else { return false };
    // An Equip Card helps the monster it is equipped to.
    card.effects.iter().any(|e| e.is_equip()) && targets.iter().any(|r| r.player != me)
}

/// An activation that targets one of the opponent's Spell/Traps that goes
/// to the GY anyway once its own activation resolves (Dust Tornado or
/// Mystical Space Typhoon on Goblin's Secret Remedy): destroying it doesn't
/// negate it, so the card is spent for nothing. Equips, Continuous cards
/// and set cards are still fair game.
fn wasted(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    targets(a).iter().any(|&r| r.player != me && duel.leaves_after_resolving(r))
}

/// The flat ATK and DEF a card gives one monster until the end of the turn,
/// read from its compiled script: its resolution holds a single `boost`
/// whose two amounts are constants (Castle Walls, Reinforcements, Rush
/// Recklessly). A boost that lowers a stat, scales with a card's stats or
/// isn't a constant can't be read this way and gives `None`.
fn flat_boost(duel: &Duel, id: CardId) -> Option<(i32, i32)> {
    use crate::script::load::{Arg, decode};
    use crate::script::op::Op;
    let script = duel.db().script(id)?;
    let constant = |addr: &Arg| {
        let Arg::Addr(a) = addr else { return None };
        let mut pos = *a as usize;
        let value = decode(&script.bytes, &mut pos).ok()?;
        let n = match value.op {
            Op::PushInt | Op::PushInt32 => value.args[0].int(),
            Op::PushNeg => -value.args[0].int(),
            _ => return None,
        };
        (decode(&script.bytes, &mut pos).ok()?.op == Op::Ret).then_some(n as i32)
    };
    let mut found = None;
    for eff in &script.effects {
        let mut pos = eff.resolution as usize;
        while let Ok(ins) = decode(&script.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::BoostTurn if found.is_none() => found = Some((constant(&ins.args[0])?, constant(&ins.args[1])?)),
                Op::BoostTurn => return None,
                _ => {}
            }
        }
    }
    found.filter(|&(atk, def)| atk >= 0 && def >= 0 && atk + def > 0)
}

/// A stat boost that changes nothing: a flat boost (see [`flat_boost`]) to
/// the monster it would help, outside a battle of that monster or in one
/// where it neither saves it nor wins the battle for it. As WindBot's
/// executors, which only play a Rush Recklessly or Castle Walls that changes
/// the outcome of the battle.
fn futile_boost(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    let Action::Activate { source, targets } = a else { return false };
    let Some((atk_boost, def_boost)) = duel.card_at(*source).and_then(|id| flat_boost(duel, id)) else { return false };
    let [t] = targets[..] else { return false };
    let PromptKind::Window { cause: WindowCause::Attack { attacker, target: AttackTarget::Monster(z) } | WindowCause::DamageCalc { attacker, target: AttackTarget::Monster(z) } } =
        duel.prompt().kind
    else {
        return true;
    };
    let defender = CardRef::monster(opponent(attacker.player), z);
    if t.player != me || (t != attacker && t != defender) {
        return true;
    }
    !battle_improves(duel, me, attacker, defender, |r| if r == t { (atk_boost, def_boost) } else { (0, 0) })
}

/// Whether changing the battling monsters' ATK/DEF by `change` makes the
/// battle between `attacker` and `defender` go better for `me`: more of
/// theirs destroyed, or fewer of ours.
fn battle_improves(duel: &Duel, me: PlayerId, attacker: CardRef, defender: CardRef, change: impl Fn(CardRef) -> (i32, i32)) -> bool {
    // (the attacker is destroyed, the defender is destroyed).
    let outcome = |changed: bool| {
        let delta = |r: CardRef| if changed { change(r) } else { (0, 0) };
        let atk = duel.atk(attacker) + delta(attacker).0;
        let defending_in_attack = duel.field_card(defender).is_some_and(|m| m.position == Position::FaceUpAttack);
        if defending_in_attack {
            let other = duel.atk(defender) + delta(defender).0;
            (atk <= other, atk >= other)
        } else {
            let other = duel.def(defender) + delta(defender).1;
            (false, atk > other)
        }
    };
    let score = |(attacker_dies, defender_dies): (bool, bool)| {
        let (mine_dies, theirs_dies) =
            if attacker.player == me { (attacker_dies, defender_dies) } else { (defender_dies, attacker_dies) };
        i32::from(theirs_dies) - i32::from(mine_dies)
    };
    score(outcome(true)) > score(outcome(false))
}

/// What one pip of a die changes, read from a card's compiled script: its
/// resolution rolls (`roll_die()`) and has a single `boost` of `rolled() *
/// n` to both ATK and DEF (Graceful Dice: 100, Skull Dice: -100).
fn dice_boost(duel: &Duel, id: CardId) -> Option<i32> {
    use crate::script::load::{Arg, decode};
    use crate::script::op::Op;
    let script = duel.db().script(id)?;
    let per_pip = |addr: &Arg| {
        let Arg::Addr(a) = addr else { return None };
        let mut pos = *a as usize;
        (decode(&script.bytes, &mut pos).ok()?.op == Op::Rolled).then_some(())?;
        let value = decode(&script.bytes, &mut pos).ok()?;
        let n = match value.op {
            Op::PushInt | Op::PushInt32 => value.args[0].int(),
            Op::PushNeg => -value.args[0].int(),
            _ => return None,
        };
        (decode(&script.bytes, &mut pos).ok()?.op == Op::Mul).then_some(n as i32)
    };
    let (mut rolls, mut found) = (false, None);
    for eff in &script.effects {
        let mut pos = eff.resolution as usize;
        while let Ok(ins) = decode(&script.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::RollDie => rolls = true,
                Op::BoostTurn if found.is_none() => found = Some((per_pip(&ins.args[0])?, per_pip(&ins.args[1])?)),
                Op::BoostTurn => return None,
                _ => {}
            }
        }
    }
    let (atk, def) = found?;
    (rolls && atk == def).then_some(atk)
}

/// A die's boost that isn't worth rolling: outside a battle between two
/// monsters, or in one where the average roll (3.5) neither saves our
/// monster nor destroys theirs. A gain is for our monsters (Graceful Dice),
/// a loss for theirs (Skull Dice).
fn futile_dice(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    let Action::Activate { source, .. } = a else { return false };
    let Some(per_pip) = duel.card_at(*source).and_then(|id| dice_boost(duel, id)) else { return false };
    let PromptKind::Window { cause: WindowCause::Attack { attacker, target: AttackTarget::Monster(z) } | WindowCause::DamageCalc { attacker, target: AttackTarget::Monster(z) } } =
        duel.prompt().kind
    else {
        return true;
    };
    let defender = CardRef::monster(opponent(attacker.player), z);
    let average = per_pip * 7 / 2;
    let side = if per_pip > 0 { me } else { opponent(me) };
    let face_up = |r: CardRef| duel.field_card(r).is_some_and(|m| m.position.is_face_up());
    !battle_improves(duel, me, attacker, defender, |r| if r.player == side && face_up(r) { (average, average) } else { (0, 0) })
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
    let card_atk = subject(duel, me, a)
        .and_then(|id| duel.card(id))
        .map(|c| c.atk)
        .unwrap_or(0);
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

fn targets(a: &Action) -> &[CardRef] {
    match a {
        Action::Activate { targets, .. } => targets,
        _ => &[],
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
