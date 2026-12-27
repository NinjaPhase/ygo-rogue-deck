//! Readable actions and events (card names instead of ids).


use serde_json::{Map, Value};

use crate::engine::{Happening, Link, PromptKind, WindowCause};
use crate::{Action, AttackTarget, CardId, CardRef, Duel, Event, Location};

/// A card's name (`#id` if the database doesn't know it).
pub fn name(duel: &Duel, id: CardId) -> String {
    duel.card(id).map(|c| c.name.clone()).unwrap_or_else(|| format!("#{id}"))
}

fn loc_word(loc: Location) -> &'static str {
    match loc {
        Location::Hand => "hand",
        Location::Monster => "monster",
        Location::SpellTrap => "spell/trap",
        Location::Grave => "GY",
        Location::Deck => "deck",
        Location::FieldZone => "field zone",
        Location::Banished => "banished",
        Location::Extra => "extra",
        Location::Sigil => "sigil",
    }
}

/// `p1 monster 2 (Celtic Guardian)`.
pub fn describe_ref(duel: &Duel, r: CardRef) -> String {
    let at = format!("p{} {} {}", r.player, loc_word(r.loc), r.idx);
    match duel.card_at(r) {
        Some(id) => format!("{at} ({})", name(duel, id)),
        None => at,
    }
}

/// [`describe_action`] for each of `actions`.
pub fn describe_actions<'a>(duel: &Duel, actions: impl IntoIterator<Item = &'a Action>) -> Vec<String> {
    actions.into_iter().map(|a| describe_action(duel, a)).collect()
}

/// An action as the prompted player would do it, e.g.
/// `activate Dark Hole (p0 hand 1)`.
pub fn describe_action(duel: &Duel, a: &Action) -> String {
    let p = duel.prompt().player;
    let hand = |i: usize| {
        let r = crate::action::summon_ref(p, i);
        let from = if r.loc == crate::state::Location::Grave { " from the GY" } else { "" };
        duel.card_at(r).map(|id| name(duel, id) + from).unwrap_or_else(|| format!("hand {i}"))
    };
    let zone = |z: usize| describe_ref(duel, CardRef::monster(p, z));
    let tributes = |t: &[usize]| {
        if t.is_empty() {
            String::new()
        } else {
            let at = |z: usize| describe_ref(duel, crate::action::tribute_ref(p, z));
            format!(" tributing {}", t.iter().map(|&z| at(z)).collect::<Vec<_>>().join(", "))
        }
    };
    match a {
        Action::NextPhase => "next phase".into(),
        Action::ToEndPhase => "to End Phase".into(),
        Action::EndTurn => "end turn".into(),
        Action::NormalSummon { hand_idx, tributes: t } => format!("summon {}{}", hand(*hand_idx), tributes(t)),
        Action::SetMonster { hand_idx, tributes: t } => format!("set {}{}", hand(*hand_idx), tributes(t)),
        Action::FlipSummon { zone: z } => format!("flip summon {}", zone(*z)),
        Action::ChangePosition { zone: z } => format!("change position {}", zone(*z)),
        Action::SetSpellTrap { hand_idx } => format!("set spell/trap {}", hand(*hand_idx)),
        Action::Activate { source, targets } => {
            let src = describe_ref(duel, *source);
            if targets.is_empty() {
                format!("activate {src}")
            } else {
                let t: Vec<_> = targets.iter().map(|&r| describe_ref(duel, r)).collect();
                format!("activate {src} -> [{}]", t.join(", "))
            }
        }
        Action::Attack { attacker, target } => {
            let to = match target {
                AttackTarget::Direct => "directly".to_string(),
                AttackTarget::Monster(z) => describe_ref(duel, CardRef::monster(1 - p, *z)),
            };
            format!("attack {} -> {to}", zone(*attacker))
        }
        Action::Pass => "pass".into(),
        Action::ChoosePlayer { opponent } => (if *opponent { "choose the opponent" } else { "choose themself" }).to_string(),
        Action::CallCoin { heads } => format!("call {}", if *heads { "Heads" } else { "Tails" }),
        Action::Declare { index } => format!("declare option {index}"),
        Action::DeclareName { card } => format!("declare {}", duel.card(*card).map_or("?", |c| c.name.as_str())),
        Action::Answer { yes } => (if *yes { "answer yes" } else { "answer no" }).to_string(),
        Action::ChoosePosition { defense } => format!("summon in {} Position", if *defense { "Defense" } else { "Attack" }),
        Action::Pick { card } => format!("pick {}", describe_ref(duel, *card)),
    }
}

/// An event as a JSON object: `{"name": "Destroyed", "player": 1, "card":
/// "Celtic Guardian", ...}` (card ids become names).
pub fn event_table(duel: &Duel, e: &Event) -> Value {
    let v = serde_json::to_value(e).unwrap_or(Value::Null);
    let (kind, fields) = match v {
        Value::String(s) => (s, Map::new()),
        Value::Object(m) if m.len() == 1 => {
            let (k, inner) = m.into_iter().next().expect("one entry");
            match inner {
                Value::Object(f) => (k, f),
                other => {
                    let mut f = Map::new();
                    f.insert("value".into(), other);
                    (k, f)
                }
            }
        }
        other => ("Unknown".into(), Map::from_iter([("value".to_string(), other)])),
    };
    let mut out = Map::new();
    out.insert("name".into(), Value::String(kind));
    for (k, v) in fields {
        let v = match (k.as_str(), &v) {
            ("card", Value::Number(n)) => n
                .as_u64()
                .map(|id| Value::String(name(duel, id as CardId)))
                .unwrap_or(v),
            _ => v,
        };
        out.insert(k, v);
    }
    Value::Object(out)
}

/// An event on one line, e.g. `Destroyed p1 Celtic Guardian battle=true`.
pub fn describe_event(duel: &Duel, e: &Event) -> String {
    let Value::Object(m) = event_table(duel, e) else { return format!("{e:?}") };
    let text = |v: &Value| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    // The kind, whose player, the card, then the rest.
    let mut parts = Vec::new();
    for key in ["name", "player", "card"] {
        if let Some(v) = m.get(key) {
            parts.push(if key == "player" { format!("p{}", text(v)) } else { text(v) });
        }
    }
    for (k, v) in &m {
        if !matches!(k.as_str(), "name" | "player" | "card") {
            parts.push(format!("{k}={}", text(v)));
        }
    }
    parts.join(" ")
}

/// What the engine is waiting for, e.g. `Window (chain)` or
/// `ChooseTargets p1 monster 0 (Man-Eater Bug)`.
pub fn describe_prompt(duel: &Duel) -> String {
    let attack = |attacker: CardRef, target: AttackTarget| {
        let to = match target {
            AttackTarget::Direct => "directly".to_string(),
            AttackTarget::Monster(z) => describe_ref(duel, CardRef::monster(1 - attacker.player, z)),
        };
        format!("{} -> {to}", describe_ref(duel, attacker))
    };
    match duel.prompt().kind {
        PromptKind::Idle => "Idle".into(),
        PromptKind::Window { cause } => {
            let why = match cause {
                WindowCause::Summon(r) => format!("summoned {}", describe_ref(duel, r)),
                WindowCause::WouldSummon(r) => format!("summoning {}", describe_ref(duel, r)),
                WindowCause::Attack { attacker, target } => format!("attack {}", attack(attacker, target)),
                WindowCause::DamageCalc { attacker, target } => format!("damage calculation {}", attack(attacker, target)),
                WindowCause::Phase(p) => format!("{} Phase", p.label()),
                WindowCause::Chain => "chain".into(),
                WindowCause::Happened { from, to } => {
                    let what: Vec<String> = duel
                        .happenings(from, to)
                        .iter()
                        .map(|h| match *h {
                            Happening::Damage { player, .. } => format!("p{player} took damage"),
                            Happening::ToGrave { card, destroyed_by: Some(b), .. } => format!("{} destroyed by p{b}", name(duel, card)),
                            Happening::ToGrave { card, .. } => format!("{} to the GY", name(duel, card)),
                            Happening::Set { at, .. } => format!("Set {}", describe_ref(duel, at)),
                            Happening::Equipped { at, .. } => format!("equipped {}", describe_ref(duel, at)),
                            Happening::Drew { player, .. } => format!("p{player} drew"),
                            Happening::NormalDraw { at, .. } => format!("p{} drew for the normal draw", at.player),
                            Happening::Returned { player, .. } => format!("p{player}'s monster went back to the hand"),
                            Happening::HandDiscard { player } => format!("p{player} discarded"),
                            Happening::BattleDestroyed { card, .. } => format!("{} destroyed by battle", name(duel, card)),
                            Happening::MonsterDestroyed { card, .. } => format!("{} destroyed", name(duel, card)),
                            Happening::ToDefense { card, .. } => format!("{} changed to Defense Position", name(duel, card)),
                            Happening::CounterNegated { player } => format!("p{player}'s Counter Trap negated an activation"),
                        })
                        .collect();
                    what.join(", ")
                }
            };
            format!("Window ({why})")
        }
        PromptKind::ChooseTargets { source } => format!("ChooseTargets {}", describe_ref(duel, source)),
        PromptKind::Pick { .. } if duel.hand_limit_discard().is_some() => "Discard for the hand size limit".to_string(),
        PromptKind::Pick { card } => format!("Pick for {}", name(duel, card)),
        PromptKind::ChoosePlayer { card } => format!("Choose a player for {}", name(duel, card)),
        PromptKind::Declare { card } => format!("Declare for {}", name(duel, card)),
        PromptKind::CallCoin { card } => format!("Call the coin toss for {}", name(duel, card)),
        PromptKind::SummonOrSet { card } => format!("Normal Summon or Set a monster for {}", name(duel, card)),
        PromptKind::Ask { card } => format!("{} ({})", duel.ask_text().unwrap_or("Yes or no?"), name(duel, card)),
        PromptKind::ChoosePosition { card, monster } => format!("Choose the position of {} for {}", name(duel, monster), name(duel, card)),
        PromptKind::Replay { attacker } => {
            format!("Replay {}", describe_ref(duel, CardRef::monster(duel.turn_player, attacker)))
        }
    }
}

/// One chain link: `p1 Trap Hole -> [p0 monster 1 (Celtic Guardian)]`.
pub fn describe_link(duel: &Duel, l: &Link) -> String {
    let mut s = format!("p{} {}", l.player, name(duel, l.card));
    if !l.targets.is_empty() {
        let t: Vec<_> = l.targets.iter().map(|&(_, id, _)| name(duel, id)).collect();
        s += &format!(" -> [{}]", t.join(", "));
    }
    if l.negated {
        s += " (negated)";
    }
    s
}
