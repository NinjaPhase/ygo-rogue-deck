//! [`RuleAgent`]: one decision, from the prompt to the action.

use std::path::Path;

use crate::DuelError;
use crate::action::Action;
use crate::engine::{Duel, PromptKind};
use crate::log::describe::{describe_action, describe_actions};

use super::behaviour::aim;
use super::behaviour::kit::Kit;
use super::behaviour::referee;
use super::config::{ExecutorKind, RuleSet};
use super::general::{pick, windbot};
use super::rules::{self, waste};
use super::trace::{Decision, Scored};
use super::view::View;
use super::{Agent, fallback, respond_ok};

/// An AI that plays by an AI file.
#[derive(Debug, Clone)]
pub struct RuleAgent {
    pub rules: RuleSet,
    /// The behaviours loaded for the duel it is playing.
    kit: Kit,
}

impl From<RuleSet> for RuleAgent {
    fn from(rules: RuleSet) -> Self {
        Self { rules, kit: Kit::default() }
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
    /// An AI file's text. One with `_extends` needs `from_json_str_in`.
    pub fn from_json_str(s: &str) -> Result<Self, DuelError> {
        RuleSet::from_json_str(s).map(Self::from)
    }

    /// An AI file's text, its `_extends` read from `dir`.
    pub fn from_json_str_in(s: &str, dir: impl AsRef<Path>) -> Result<Self, DuelError> {
        RuleSet::from_json_str_in(s, dir).map(Self::from)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        RuleSet::load(path).map(Self::from)
    }

    /// See [`RuleSet::resolved_json`].
    pub fn resolved_json(&self) -> String {
        self.rules.resolved_json()
    }

    /// The behaviours loaded for the duel it last decided in.
    pub fn kit(&self) -> &Kit {
        &self.kit
    }

    /// The AI's choice; with `trace`, also why (the same choice either way).
    pub fn decide(&mut self, duel: &Duel, legal: &[Action], mut trace: Option<&mut Decision>) -> Action {
        let _s = crate::prof::span("ai.decide");
        let v = View::new(duel, &self.rules.tables);
        if let Some((path, a, note)) = answer(duel, &v, legal) {
            if let Some(t) = trace {
                t.path = path.into();
                t.note = note;
                t.options = describe_actions(duel, legal).into_iter().map(|action| Scored { action, score: 0 }).collect();
            }
            return a;
        }
        let exec = self.rules.executor;
        let noted = |path: &str, found: Option<(Action, String)>, trace: Option<&mut Decision>| {
            let (a, why) = found?;
            if let Some(t) = trace {
                t.path = path.into();
                t.note = Some(why);
            }
            Some(a)
        };
        let kind = duel.prompt().kind;
        if let PromptKind::Pick { .. } = kind {
            if let Some(a) = noted("executor", exec.and_then(|e| e.pick(&v, legal)), trace.as_deref_mut()) {
                return a;
            }
            let a = pick::pick(duel, legal);
            if let Some(t) = trace {
                t.path = "pick".into();
                t.note = Some(pick::describe(v.pick_is_good(), legal.contains(&Action::Pass)).into());
                t.options =
                    legal.iter().map(|o| Scored { action: describe_action(duel, o), score: i64::from(pick::value_of(duel, o)) }).collect();
            }
            return a;
        }

        // 1. The cards we know.
        self.kit.prepare(self.rules.behaviour_sets(), duel, legal);
        let choosing = matches!(kind, PromptKind::ChooseTargets { .. });
        if choosing || kind == PromptKind::Idle || respond_ok(duel, v.me) {
            let (found, opinions) = referee::judge(&self.kit, &v, legal);
            // An effect that must pick its targets, of a card no behaviour
            // plays.
            let found = found.or_else(|| {
                let aim = choosing && opinions.is_empty() && exec == Some(ExecutorKind::Classic2004);
                aim.then(|| aim::target_choice(&v, &legal.iter().filter(|a| matches!(a, Action::Activate { .. })).collect::<Vec<_>>()))?
            });
            if let Some(t) = trace.as_deref_mut() {
                t.opinions = opinions;
            }
            if let Some(a) = noted("behaviour", found, trace.as_deref_mut()) {
                return a;
            }
        }

        // 2. The rules, for the cards we don't.
        let kit = &self.kit;
        let claimed = |a: &Action| exec.is_some_and(|e| e.claims(a)) || v.plays(a).is_some_and(|id| kit.get(id).is_some());
        let open: Vec<Action> = legal.iter().filter(|a| !claimed(a) && !waste::pointless(duel, v.me, a) && !waste::in_vain(duel, &v, a)).cloned().collect();
        if let Some(a) = rules::choose(&self.rules.rules, duel, v.me, &open, trace.as_deref_mut()) {
            return a;
        }

        // 3. Summons, Sets, positions and attacks.
        if let Some(a) = noted("executor", exec.and_then(|e| e.main(&v, legal)), trace.as_deref_mut()) {
            return a;
        }

        let a = fallback(legal);
        if let Some(t) = trace {
            trace_fallback(t, duel, legal, &a);
        }
        a
    }
}

/// The prompts with one sensible answer whatever the deck: what kind it
/// was, the answer, and why.
pub(super) fn answer(duel: &Duel, v: &View, legal: &[Action]) -> Option<(&'static str, Action, Option<String>)> {
    Some(match duel.prompt().kind {
        // Heads (either is as good).
        PromptKind::CallCoin { .. } => ("call_coin", Action::CallCoin { heads: true }, None),
        // Yes (keeping its card, using a "you can").
        PromptKind::Ask { .. } => ("ask", Action::Answer { yes: true }, None),
        // The first (a Type: the one most of the opponent's face-up monsters
        // have, for The Regulation of Tribe).
        PromptKind::Declare { .. } => ("declare", duel.ai_declare(), None),
        // Itself (Mooyan Curry's LP).
        PromptKind::ChoosePlayer { .. } => ("choose_player", Action::ChoosePlayer { opponent: false }, None),
        // As a Normal Summon would start (never face-down here).
        PromptKind::ChoosePosition { monster, .. } => {
            // ... where it can be (Shield Breaker).
            let defense = !windbot::starts_in_attack(v, v.played(monster), 0) && legal.contains(&Action::ChoosePosition { defense: true });
            ("choose_position", Action::ChoosePosition { defense }, None)
        }
        // An effect's Normal Summon or Set (Ultimate Offering): as in the
        // Main Phase, else the cheapest summon there is.
        PromptKind::SummonOrSet { .. } => match windbot::effect_summon(v, legal) {
            Some((a, why)) => ("effect_summon", a, Some(why)),
            None => ("effect_summon", fallback(legal), None),
        },
        _ => return None,
    })
}

/// Nothing was worth doing: whether there was a choice at all, and what was
/// left.
fn trace_fallback(t: &mut Decision, duel: &Duel, legal: &[Action], a: &Action) {
    let moves = |l: &Action| matches!(l, Action::Pass | Action::NextPhase | Action::EndTurn | Action::ToEndPhase);
    t.path = if legal.iter().all(moves) {
        "no_choice"
    } else if duel.prompt().kind != PromptKind::Idle && *a == Action::Pass {
        // Passing a response window is the usual answer, not a gap in the
        // rules.
        "pass"
    } else {
        "fallback"
    }
    .into();
    t.note = Some(format!("no rule matched {} legal action(s): {}", legal.len(), describe_action(duel, a)));
    t.unclaimed = legal.iter().filter(|l| !moves(l)).map(|l| describe_action(duel, l)).collect();
}
