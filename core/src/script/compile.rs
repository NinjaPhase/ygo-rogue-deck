//! AST → bytecode, one card entry at a time (`COMPILE.md`).
//!
//! An entry is the card's header (what the card is, its effects, their
//! fields and where their code starts), then the code blocks. `target(...)`
//! is lifted out of `resolve:` into the activation code (rule `target-means-target`); what a
//! resolution needs to do anything becomes `requires` (rule `requirements`) and what it
//! does a `category`, for the AI.

use std::collections::HashMap;

use super::ast::*;
use super::op::{self, Op, category};
use super::smart::*;
use super::{Error, Idents};
use crate::effects::{ALL_RACES, ATTRIBUTES, RACES};

/// One card's compiled entry.
#[derive(Debug, Clone, PartialEq)]
pub struct CardCode {
    pub code: u32,
    pub bytes: Vec<u8>,
    /// Source lines of instruction ranges: (start, end, line), offsets in
    /// `bytes`.
    pub spans: Vec<(u32, u32, u32)>,
}

/// The value an expression leaves on the stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    Int,
    Bool,
    Cards,
    Zones,
    Players,
    Code,
    /// Nothing (an action without a result).
    Unit,
}

/// What a code block holds, to compile once the header is written.
enum Block<'a> {
    Activation(&'a EffectDef),
    Resolution(&'a EffectDef),
    Condition(&'a Expr),
    /// `count(cards) > 0`.
    Requires(Expr),
    /// A number (`boost(this, ..., per = <n>)`).
    Value(&'a Expr),
    /// A number, no more than that (`boost(..., per = <n>, max = <m>)`).
    AtMost(&'a Expr, i64),
}

struct Cx<'a> {
    file: &'a str,
    idents: &'a Idents,
    out: Vec<u8>,
    spans: Vec<(u32, u32, u32)>,
    /// Predicates still to place: where their address goes, and the filter.
    /// Code run on each card, placed after the block: (its address's
    /// slot, the expression, what it returns: Bool for a filter, Int for
    /// a per-card number).
    /// Per-card code still to write: where its address goes, the
    /// expression, its type, and the slots filled where it was written.
    preds: Vec<(usize, Expr, Ty, Vec<u16>, Vec<u16>)>,
    targets: Vec<u16>,
    outs: Vec<u16>,
    /// Compiling `tribute(...)`'s cards: `monster_zone` is
    /// `op::TRIBUTABLE_ZONE`, a `select` is `op::SELECT_TRIBUTE`.
    tributing: bool,
    /// Compiling what `banish(...)` takes: its GY zones go through
    /// `banish_source` (Spirit Elimination).
    banishing: bool,
    /// Compiling a sigil or curse, not a card.
    rogue: bool,
    /// Compiling a curse.
    curse: bool,
}

pub fn compile_card(file: &str, card: &CardDef, idents: &Idents) -> Result<CardCode, Error> {
    let err = |pos: &Pos, msg: String| Error { file: file.into(), line: pos.line, col: pos.col, msg };
    // A sigil or curse has no card code: it is known by its id.
    let code = match card.kind {
        BlockKind::Card => idents.code(&card.ident).map_err(|m| err(&card.pos, m))?,
        _ => 0,
    };
    let mut cx = Cx { file, idents, out: Vec::new(), spans: Vec::new(), preds: Vec::new(), targets: Vec::new(), outs: Vec::new(), tributing: false, banishing: false, rogue: card.kind != BlockKind::Card, curse: card.kind == BlockKind::Curse };
    cx.op(Op::Card);
    put_u32(&mut cx.out, code);
    for (name, kind, pos) in &card.lists {
        let listed = idents.name_code(name).map_err(|m| err(pos, m))?;
        let k = op::LIST_KINDS
            .iter()
            .position(|k| k == kind)
            .ok_or_else(|| err(pos, format!("`{kind}` is not one of {}", op::LIST_KINDS.join(", "))))?;
        cx.op(Op::List);
        put_u32(&mut cx.out, listed);
        put_smart(&mut cx.out, k as u16);
    }
    for (name, pos) in &card.materials {
        // Either art of a card with two (Dark Magician) is the material.
        let m = idents.name_code(name).map_err(|m| err(pos, m))?;
        cx.op(Op::Material);
        put_u32(&mut cx.out, m);
    }
    if card.substitute {
        cx.op(Op::Substitute);
    }
    for c in &card.summon_condition {
        if let Some((kind, n)) = cx.summon_rule(c)? {
            cx.op(Op::SummonRule);
            put_smart(&mut cx.out, kind);
            put_u32(&mut cx.out, n);
            continue;
        }
        let by = cx.special_only(c, code)?;
        cx.op(Op::SpecialOnly);
        put_u32(&mut cx.out, by);
    }
    // The header: each effect's fields, with its blocks' addresses to fill.
    let mut blocks: Vec<(usize, Block)> = Vec::new();
    // `per = 1`, for an equipped or linked monster's plain boost.
    let once = Expr { kind: ExprKind::Int(1), pos: card.pos.clone() };
    for eff in &card.effects {
        if let Some((pos, slot)) = unpicked_equip(eff) {
            return Err(err(&pos, format!("an Equip Card's or a link's monster is the player's pick: its `target` from a Deck needs `select = true` (`$target.{slot}`)")));
        }
        let start = cx.out.len();
        cx.op(Op::EffectBegin);
        if let Some(l) = &eff.label {
            cx.op(Op::Label);
            put_str(&mut cx.out, l);
        }
        if eff.optional {
            cx.op(Op::Optional);
        }
        if eff.unnegatable {
            cx.op(Op::Unnegatable);
        }
        if eff.either_player {
            cx.op(Op::EitherPlayer);
        }
        if eff.both_players {
            cx.op(Op::BothPlayers);
        }
        if eff.maintenance {
            cx.op(Op::Maintenance);
        }
        if eff.smart_opponent {
            cx.op(Op::SmartOpponent);
        }
        if eff.damage_step {
            cx.op(Op::DamageStepToo);
        }
        if eff.no_zone_needed {
            cx.op(Op::NoZoneNeeded);
        }
        if eff.ignores_graveyard_lock {
            cx.op(Op::IgnoresGraveyardLock);
        }
        if eff.to_opponent {
            cx.op(Op::ToOpponent);
        }
        if let Some(p) = &eff.prompt {
            cx.op(Op::Prompt);
            put_str(&mut cx.out, p);
        }
        if let Some((s, pos)) = &eff.speed {
            let n = match s.as_str() {
                "normal" => 1,
                "quick" => 2,
                "counter" => 3,
                _ => return Err(err(pos, format!("speed is `quick` or `counter`, not `{s}`"))),
            };
            cx.op(Op::Speed);
            put_smart(&mut cx.out, n);
        }
        if eff.procedure {
            // A condition that holds now (The Fiend Megacyber's), not an
            // event.
            let event = eff.condition.iter().any(|c| matches!(&c.kind, ExprKind::Call(f, _) if f == "when" || f == "during"));
            if eff.resolve.iter().any(is_target) || event {
                return Err(Error { file: file.into(), line: eff.line, col: 1, msg: "a `summon { ... }` takes a `label:`, a `cost:`, a `condition:` that holds as it is used (it Special Summons the card), and a `resolve:` of what happens with the summon, no target (Gradius' Option's `link($out.1)`)".into() });
            }
            cx.op(Op::Procedure);
        }
        if let Some((l, pos)) = &eff.limit {
            let n = match l.as_str() {
                "once_per_chain" | "once_per_battle" | "once_while_face_up" | "once_per_turn_as_union" | "once_per_turn_shared" if cx.rogue => return Err(err(pos, format!("a sigil's or curse's `limit:` is `once_per_turn`, `twice_per_turn` or `once_per_duel`, each copy its own, or `once_per_turn_by_name` or `once_per_duel_by_name`, shared by its copies, not `{l}`"))),
                "once_while_face_up" => op::limit::ONCE_WHILE_FACE_UP,
                "once_per_turn" => op::limit::ONCE_PER_TURN,
                "once_per_turn_by_name" => op::limit::ONCE_PER_TURN_BY_NAME,
                "once_per_chain" => op::limit::ONCE_PER_CHAIN,
                "once_per_duel_by_name" => op::limit::ONCE_PER_DUEL_BY_NAME,
                "once_per_battle" => op::limit::ONCE_PER_BATTLE,
                "once_per_duel" if cx.rogue => op::limit::ONCE_PER_DUEL,
                "twice_per_turn" if cx.rogue => op::limit::TWICE_PER_TURN,
                // One use a turn between the card's effects that have it.
                "once_per_turn_as_union" | "once_per_turn_shared" => op::limit::ONCE_PER_TURN_AS_UNION,
                _ => return Err(err(pos, format!("`limit:` is `once_while_face_up`, `once_per_turn`, `once_per_turn_by_name`, `once_per_chain`, `once_per_duel_by_name`, `once_per_battle` or `once_per_turn_as_union`, not `{l}`"))),
            };
            cx.op(Op::Limit);
            put_smart(&mut cx.out, n);
        }
        if let Some((z, pos)) = &eff.from {
            let n = match z.as_str() {
                "hand" => 0,
                // A summon procedure from the Deck (Metalzoa).
                // Or a Trigger Effect used from the Deck (Theinen the Great Sphinx).
                "deck" => 1,
                // XY-Dragon Cannon.
                "extra_deck" if eff.procedure => op::FROM_EXTRA,
                "union" => op::FROM_UNION,
                "field" => op::FROM_FIELD,
                "face_down" => op::FROM_FACE_DOWN,
                "graveyard" => op::FROM_GRAVE,
                "banished" => op::FROM_BANISHED,
                "granted" => op::FROM_GRANTED,
                "later" => op::FROM_LATER,
                "registered" => op::FROM_REGISTERED,
                _ => return Err(err(pos, format!("`from:` is `hand`, `deck` (a `summon`), `field`, `face_down`, `graveyard`, `granted`, `later` or `registered`, not `{z}`"))),
            };
            cx.op(Op::From);
            put_smart(&mut cx.out, n);
        }
        if eff.optional && eff.prompt.is_none() {
            return Err(Error { file: file.into(), line: eff.line, col: 1, msg: "an optional effect needs a `prompt:` (rule `you-can-is-optional`)".into() });
        }
        for c in &eff.condition {
            match &c.kind {
                ExprKind::Call(f, args) if f == "when" => cx.trigger(c, args)?,
                ExprKind::Call(f, args) if f == "during" => cx.during(c, args)?,
                _ => {
                    cx.op(Op::Condition);
                    blocks.push((cx.addr_slot(), Block::Condition(c)));
                }
            }
        }
        let targets: Vec<&Expr> = eff.resolve.iter().filter(|s| is_target(s)).collect();
        if let Some(early) = targets.iter().rev().skip(1).find(|s| {
            matches!(&s.kind, ExprKind::Call(_, a) if a.iter().any(|x| matches!(&x.kind, ExprKind::Named(n, v) if n == "up_to" && v.kind == ExprKind::Ident("true".into()))))
        }) {
            return Err(err(&early.pos, "only an effect's last `target` can be `up_to = true`".into()));
        }
        if let Some(early) = targets.iter().rev().skip(1).find(|s| matches!(&s.kind, ExprKind::Call(_, a) if a.iter().any(|x| matches!(&x.kind, ExprKind::Named(n, _) if n == "optional")))) {
            return Err(err(&early.pos, "only an effect's last `target` can be `optional`".into()));
        }
        for r in requirements(&eff.resolve) {
            cx.op(Op::Requires);
            blocks.push((cx.addr_slot(), Block::Requires(r)));
        }
        // A Ritual Spell: what it Ritual Summons, to check it can.
        for s in &eff.resolve {
            if let ExprKind::Call(f, args) = &s.kind
                && f == "ritual_summon"
                && let [Expr { kind: ExprKind::Ident(m), pos }] = args.as_slice()
            {
                let code = idents.code(m).map_err(|e| err(pos, e))?;
                cx.op(Op::Ritual);
                put_u32(&mut cx.out, code);
            }
            // Tokens it summons (Multiply, Jam Breeding Machine).
            if let ExprKind::Call(f, args) = &s.kind
                && (f == "summon_tokens" || f == "summon_copy_token" || f == "summon_original_token")
                && let Some(Expr { kind: ExprKind::Ident(t), pos }) = args.first()
            {
                let code = idents.code(t).map_err(|e| err(pos, e))?;
                cx.op(Op::Tokens);
                put_u32(&mut cx.out, code);
            }
        }
        if let Some(l) = &eff.lasts {
            let (n, who) = cx.lasts(l)?;
            cx.op(Op::Lasts);
            put_smart(&mut cx.out, n);
            put_smart(&mut cx.out, who);
        }
        // Which monsters are 2 Tributes, and for which: one says nothing
        // without the other.
        let lasting = |name: &str| eff.continuous.iter().find(|c| matches!(&c.kind, ExprKind::Call(f, _) if f == name));
        if let Some(c) = lasting("counts_as_two_tributes").filter(|_| lasting("double_tribute").is_none()) {
            return cx.err(&c.pos, "`counts_as_two_tributes` goes with the monsters it is for, in the same `continuous:`: double_tribute(monster & normal)");
        }
        for c in &eff.continuous {
            // A sigil's lasting rule used a number of times (Gaia Plate).
            if cx.rogue && eff.limit.is_some() && !matches!(&c.kind, ExprKind::Call(f, _) if op::rule::LIMITED.contains(&f.as_str())) {
                return cx.err(&c.pos, format!("a `limit:` counts the uses of {} only: put this in an effect of its own", op::rule::LIMITED.join(", ")));
            }
            // `win(<condition>)` (Exodia): its player wins when it holds.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "win"
            {
                let [cond] = args.as_slice() else {
                    return cx.err(&c.pos, "`win` takes a condition: win(count(name == exodia_the_forbidden_one, $user.hand) > 0)");
                };
                cx.op(Op::WinIf);
                blocks.push((cx.addr_slot(), Block::Condition(cond)));
                continue;
            }
            // `atk_becomes(this, <number>)`: its ATK becomes the number,
            // counted as it is read (Maju Garzett: `this.tributes_atk`).
            // `Op::Gains` with `i32::MIN` ATK says so.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "atk_becomes"
            {
                let [Expr { kind: ExprKind::Ident(t), .. }, n] = args.as_slice() else {
                    return cx.err(&c.pos, "`atk_becomes` takes `this` and a number: atk_becomes(this, this.tributes_atk)");
                };
                if t != "this" {
                    return cx.err(&c.pos, "`atk_becomes` takes `this` and a number: atk_becomes(this, this.tributes_atk)");
                }
                cx.op(Op::Gains);
                for v in [i32::MIN, 0] {
                    cx.out.extend_from_slice(&v.to_le_bytes());
                }
                blocks.push((cx.addr_slot(), Block::Value(n)));
                continue;
            }
            // `boost(this, 100, 0, per = count(...))`: this monster's own,
            // by a number counted as it is.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "boost"
                && let Some(ExprKind::Ident(t)) = args.first().map(|a| &a.kind)
                && (t == "this" || attached(t))
            {
                let equipped = attached(t);
                let usage = if equipped {
                    "`boost(equipped, <atk>, <def>, per = <number>)`: the monster this card equips gains that much for each (Germ Infection: boost(equipped, -300, 0, per = standby_phases_equipped()))"
                } else {
                    "`boost(this, <atk>, <def>, per = <number>)`: this card gains that much for each (Shadow Ghoul: boost(this, 100, 0, per = count(monster, $user.graveyard)))"
                };
                // An equipped or linked monster's plain boost counts once
                // (Shadow Spell: boost(linked, -700, 0)).
                let per = args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "per" => Some(v.as_ref()),
                    _ => None,
                });
                let per = if equipped { Some(per.unwrap_or(&once)) } else { per };
                let pos = positional(args);
                let (Some(per), [_, atk, def]) = (per, pos.as_slice()) else { return cx.err(&c.pos, usage) };
                let num = |x: &Expr| match &x.kind {
                    ExprKind::Int(n) => Ok(*n as i32),
                    _ => cx.err(&x.pos, "a number of ATK or DEF, like 100"),
                };
                let (atk, def) = (num(atk)?, num(def)?);
                cx.op(if equipped { Op::EquipGains } else { Op::Gains });
                for n in [atk, def] {
                    cx.out.extend_from_slice(&n.to_le_bytes());
                }
                blocks.push((cx.addr_slot(), Block::Value(per)));
                continue;
            }
            // `boost(<filter>, atk, def, per = <n>)`: face-up monsters the
            // filter holds for, by a number counted as it is (Castle of Dark
            // Illusions' Zombies, by its counters).
            if let ExprKind::Call(f, args) = &c.kind
                && f == "boost"
                && let Some(per) = args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "per" => Some(v.as_ref()),
                    _ => None,
                })
            {
                // `max =`: a sigil's gain stops there (Grave Lantern).
                let max = args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "max" => Some(v.as_ref()),
                    _ => None,
                });
                let pos = positional(args);
                let [which, atk, def] = pos.as_slice() else {
                    return cx.err(&c.pos, "`boost(<filter>, <atk>, <def>, per = <number>)`: boost(race == ZOMBIE, 200, 200, per = counters(this))");
                };
                if mentions(which, "atk") || mentions(which, "def") {
                    return cx.err(&which.pos, "a `boost` filter can't read ATK or DEF (they are what it changes)");
                }
                let num = |x: &Expr| match &x.kind {
                    ExprKind::Int(n) => Ok(*n as i32),
                    _ => cx.err(&x.pos, "a number of ATK or DEF, like 200"),
                };
                let (atk, def) = (num(atk)?, num(def)?);
                cx.op(Op::BoostIfPer);
                for n in [atk, def] {
                    cx.out.extend_from_slice(&n.to_le_bytes());
                }
                cx.per_card(which, Ty::Bool);
                let block = match max {
                    None => Block::Value(per),
                    Some(m) => {
                        let each = atk.max(def);
                        let ExprKind::Int(n) = m.kind else { return cx.err(&m.pos, "`max` is a number of ATK or DEF, like 500") };
                        let same = [atk, def].iter().all(|&x| x == each || x == 0);
                        if !cx.rogue || each <= 0 || !same || n as i32 % each != 0 {
                            return cx.err(&m.pos, "`max` is only for a sigil's or curse's `boost(..., per = n)` that gives the same ATK and DEF (or only one of them), and a multiple of it");
                        }
                        Block::AtMost(per, n / i64::from(each))
                    }
                };
                blocks.push((cx.addr_slot(), block));
                continue;
            }
            // `cannot_attack(<filter>[, <who>])`: monsters the filter holds
            // for (Gravity Bind's `level >= 4`).
            if let ExprKind::Call(f, args) = &c.kind
                && f == "cannot_attack"
                && let Some(first) = args.first()
                && who_mask(first).is_none()
                && !matches!(&first.kind, ExprKind::Ident(t) if attached(t))
            {
                let who = match args.get(1) {
                    None => 0,
                    Some(w) => match who_mask(w) {
                        Some(m) => m,
                        None => return cx.err(&w.pos, "whose monsters: `$user`, `$opp` or `$user | $opp`"),
                    },
                };
                if args.len() > 2 {
                    return cx.err(&c.pos, "`cannot_attack` takes a filter and whose: cannot_attack(race == INSECT, $opp)");
                }
                cx.op(Op::AttackBan);
                put_smart(&mut cx.out, who);
                cx.per_card(first, Ty::Bool);
                continue;
            }
            // Demotion: once for each Level.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "lower_level"
                && let [which, Expr { kind: ExprKind::Int(n), .. }] = args.as_slice()
            {
                for _ in 0..*n {
                    cx.op(Op::Rule);
                    put_smart(&mut cx.out, op::rule::LOWER_LEVEL);
                    cx.per_card(which, Ty::Bool);
                }
                continue;
            }
            // The rules on the cards a filter holds for (`op::rule::NAMED`):
            // `negate(<filter>)` (Jinzo's Traps, Imperial Order's Spells),
            // `cannot_activate(<filter>)`. `piercing(this)` and
            // `piercing(equipped)` are no filter.
            if let ExprKind::Call(f, args) = &c.kind
                && let Some(&(_, kind)) = op::rule::NAMED.iter().find(|(n, _)| n == f)
                && !(f == "piercing" && matches!(args.as_slice(), [Expr { kind: ExprKind::Ident(_), .. }]))
            {
                let [which] = args.as_slice() else { return cx.err(&c.pos, format!("`{f}` takes a filter: {f}(trap)")) };
                cx.op(Op::Rule);
                put_smart(&mut cx.out, kind);
                cx.per_card(which, Ty::Bool);
                continue;
            }
            // `original_stats_while(1000, 1000, <condition>)` (Arsenal Bug):
            // the condition as a rule, then its numbers.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "original_stats_while"
            {
                let [Expr { kind: ExprKind::Int(atk), .. }, Expr { kind: ExprKind::Int(def), .. }, cond] = args.as_slice() else {
                    return cx.err(&c.pos, "`original_stats_while` takes ATK, DEF and a condition: original_stats_while(1000, 1000, count(face_up & race == INSECT & other, $user.monster_zone) == 0)");
                };
                cx.op(Op::Rule);
                put_smart(&mut cx.out, op::rule::ORIGINAL_STATS_WHILE);
                cx.per_card(cond, Ty::Bool);
                cx.op(Op::Continuous);
                put_smart(&mut cx.out, op::continuous::ORIGINAL_STATS);
                put_smart(&mut cx.out, 0);
                for n in [0, *atk as i32, *def as i32] {
                    cx.out.extend_from_slice(&n.to_le_bytes());
                }
                continue;
            }
            // `boost(<filter>, atk, def)` with a filter that isn't only
            // Types or Attributes (Chorus of Sanctuary).
            if let ExprKind::Call(f, args) = &c.kind
                && f == "boost"
                && let [which, atk, def] = args.as_slice()
                && !matches!(&which.kind, ExprKind::Ident(t) if t == "this" || t == "equipped")
                && cx.attributes(which).ok().flatten().is_none()
                && cx.races(which).is_err()
            {
                if mentions(which, "atk") || mentions(which, "def") {
                    return cx.err(&which.pos, "a `boost` filter can't read ATK or DEF (they are what it changes)");
                }
                let num = |x: &Expr| match &x.kind {
                    ExprKind::Int(n) => Ok(*n as i32),
                    _ => cx.err(&x.pos, "a number of ATK or DEF, like 500 or -400"),
                };
                let (atk, def) = (num(atk)?, num(def)?);
                cx.op(Op::BoostIf);
                for n in [atk, def] {
                    cx.out.extend_from_slice(&n.to_le_bytes());
                }
                cx.per_card(which, Ty::Bool);
                continue;
            }
            // Buster Rancher.
            if let ExprKind::Call(f, args) = &c.kind
                && f == "damage_calculation_boost"
            {
                let usage = "`damage_calculation_boost(equipped, <atk>, <def>, if = <filter on the monster it battles>)`";
                let when = args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "against" => Some(v.as_ref()),
                    _ => None,
                });
                let pos = positional(args);
                let (Some(when), [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Int(atk), .. }, Expr { kind: ExprKind::Int(def), .. }]) = (when, pos.as_slice()) else {
                    return cx.err(&c.pos, usage);
                };
                if t != "equipped" {
                    return cx.err(&c.pos, usage);
                }
                cx.op(Op::CalcBoost);
                for n in [*atk as i32, *def as i32] {
                    cx.out.extend_from_slice(&n.to_le_bytes());
                }
                cx.per_card(when, Ty::Bool);
                continue;
            }
            let (kind, who, races, a, b) = cx.continuous(c)?;
            cx.op(Op::Continuous);
            put_smart(&mut cx.out, kind);
            put_smart(&mut cx.out, who);
            for n in [races, a, b] {
                cx.out.extend_from_slice(&n.to_le_bytes());
            }
        }
        let cat = categories(eff);
        if cat != 0 {
            cx.op(Op::Category);
            put_smart(&mut cx.out, cat);
        }
        if !eff.cost.is_empty() && eff.resolve.iter().any(reads_cost) {
            cx.op(Op::CostFeeds);
        }
        let raised = raises(eff);
        if raised != 0 {
            cx.op(Op::Raises);
            put_smart(&mut cx.out, raised);
        }
        let coins: i64 = eff.resolve.iter().map(coin_count).sum();
        if coins > 0 {
            cx.op(Op::Coins);
            put_smart(&mut cx.out, coins.min(255) as u16);
        }
        if !eff.cost.is_empty() || eff.resolve.iter().any(is_target) {
            cx.op(Op::Activation);
            blocks.push((cx.addr_slot(), Block::Activation(eff)));
        }
        cx.op(Op::Resolution);
        blocks.push((cx.addr_slot(), Block::Resolution(eff)));
        cx.op(Op::EffectEnd);
        cx.spans.push((start as u32, cx.out.len() as u32, eff.line));
    }
    cx.op(Op::CardEnd);
    // The blocks, in the order the header names them.
    for (slot, block) in blocks {
        cx.patch(slot);
        match block {
            Block::Activation(eff) => {
                cx.targets.clear();
                cx.outs.clear();
                // A Fusion effect's picks (the Fusion Monster, its materials)
                // are `$target.1` for its cost (The Light - Hex-Sealed Fusion).
                if eff.resolve.iter().any(|s| mentions_call(s, "fusion_summon")) {
                    cx.targets.push(1);
                }
                // A cost that reads a target is paid once the targets are
                // chosen (Sword of the Soul-Eater Tributes all but its
                // monster); its picks can't come first then.
                let after = eff.cost.iter().any(reads_target);
                if after {
                    for s in eff.resolve.iter().filter(|s| is_target(s)) {
                        cx.statement(s)?;
                    }
                }
                for s in &eff.cost {
                    if matches!(&s.kind, ExprKind::Binary(..) | ExprKind::Not(..)) {
                        return cx.err(&s.pos, "a condition goes in `condition:` or `resolve:`, not `cost:`");
                    }
                    if after && mentions_call(s, "select") {
                        return cx.err(&s.pos, "a cost that reads `$target` is paid after the targets: it can't `select` (its picks would come after them)");
                    }
                    cx.op(Op::Paying);
                    put_smart(&mut cx.out, 1);
                    cx.statement(s)?;
                    cx.op(Op::Paying);
                    put_smart(&mut cx.out, 0);
                }
                if !after {
                    for s in eff.resolve.iter().filter(|s| is_target(s)) {
                        cx.statement(s)?;
                    }
                }
                cx.op(Op::Ret);
            }
            Block::Resolution(eff) if eff.procedure => {
                // A summon procedure Special Summons its card (the player
                // chooses its position). From the field it is a Gemini
                // Summon: its `resolve:` says it (Gigaplant).
                if !eff.from.as_ref().is_some_and(|(z, _)| z == "field") {
                    cx.op(Op::This);
                    cx.op(Op::SpecialSummon);
                    put_smart(&mut cx.out, op::position::CHOOSE);
                    cx.op(Op::Pop);
                }
                // What happens with the summon, `this` the summoned
                // monster (Gradius' Option's link).
                if !eff.resolve.is_empty() {
                    cx.targets.clear();
                    cx.outs.clear();
                    cx.cost_slots(eff)?;
                    for s in &eff.resolve {
                        cx.statement(s)?;
                    }
                }
                cx.op(Op::Ret);
            }
            Block::Resolution(eff) => {
                // Slots the cost and targets fill are there to read.
                cx.targets.clear();
                cx.outs.clear();
                cx.cost_slots(eff)?;
                for s in eff.resolve.iter() {
                    if is_target(s) {
                        let ExprKind::Call(_, args) = &s.kind else { unreachable!() };
                        let args = positional(args);
                        let Some(last) = args.last() else { return cx.err(&s.pos, "`target` needs a slot") };
                        let slot = cx.slot(last)?;
                        cx.targets.push(slot);
                    } else {
                        cx.statement(s)?;
                    }
                }
                cx.op(Op::Ret);
            }
            Block::Condition(e) => {
                let start = cx.out.len();
                cx.want(e, false, &[Ty::Bool])?;
                cx.op(Op::Ret);
                cx.spans.push((start as u32, cx.out.len() as u32, e.pos.line));
            }
            Block::Value(e) => {
                let start = cx.out.len();
                // A condition counts 1 while it holds (Boar Soldier).
                cx.want(e, false, &[Ty::Int, Ty::Bool])?;
                cx.op(Op::Ret);
                cx.spans.push((start as u32, cx.out.len() as u32, e.pos.line));
            }
            Block::AtMost(e, max) => {
                let start = cx.out.len();
                cx.want(e, false, &[Ty::Int])?;
                cx.int(max);
                cx.op(Op::AtMost);
                cx.op(Op::Ret);
                cx.spans.push((start as u32, cx.out.len() as u32, e.pos.line));
            }
            Block::Requires(e) => {
                let start = cx.out.len();
                // Any of `all(f, z)`: stops at the first.
                if let ExprKind::Call(f, args) = &e.kind
                    && f == "all"
                    && let [filter, zones] = args.as_slice()
                {
                    cx.cards_in(zones)?;
                    cx.op(Op::Exists);
                    cx.per_card(filter, Ty::Bool);
                } else {
                    cx.want(&e, false, &[Ty::Cards])?;
                    cx.op(Op::Count);
                    cx.int(0);
                    cx.op(Op::Gt);
                }
                cx.op(Op::Ret);
                cx.spans.push((start as u32, cx.out.len() as u32, e.pos.line));
            }
        }
        cx.flush_preds()?;
    }
    Ok(CardCode { code, bytes: cx.out, spans: cx.spans })
}

/// A call's positional arguments (named ones, `select = true`, left out).
/// Every function name the compiler knows (steps, conditions, triggers and
/// `continuous:` effects): a proc can't take one of them.
pub const FUNCTIONS: &[&str] = &[
    "can_mount", "mount_rider", "change_mount", "rider_dismounted", "rider_one_level_higher", "two_riders", "strong_warriors_ride_any", "warriors_only_ride", "dragons_never_ride", "two_swallowed_spells",
    "tally", "add_to_tally", "destroyed_in_defense", "fusions_by", "fusion_summon_one_of", "gaia_and_his_mount", "can_tribute_one_less", "spirit_counters_for_tributes", "can_breathe_from_hand", "rider_sent_instead", "applied_spell_can_stay",
    "spelleater_rank", "can_apply_swallowed", "appliable_spells", "swallow_spell", "equip_swallowed", "apply_spell", "normal_spell_resolved", "spell_lost_its_dragon", "swallows_opponents_spells", "swallowed_counters_from_anywhere",
    "breathers", "behind_burnt", "breathe", "burnt_column", "close_zones", "close_burnt_zones", "move_to_another_zone", "monster_burnt", "one_breather_can_attack", "rested_breathe_double", "can_breathe_after_spell", "opponent_fills_behind_monsters",
    "inflicted_damage", "destroyed_or_tributed", "can_normal_summon_from_graveyard", "refills_empty_deck", "passive_uses_opponents_graveyard", "opponents_graveyard_is_zombie", "sigils_use_opponents_graveyard",
    "sent_to_graveyard_instead_of_banished", "can_tribute_from_graveyard_for", "battles", "answers_a_raise", "banish_when_it_leaves", "also_treated_as",
    "coins", "weak_to", "pay_coins", "coins_if_you_win", "banished_from_graveyard",
    "spirit_counter_room", "spirit_counters_instead", "equip_cards_hold_spell_counters", "spirit_counters_removed_instead", "spell_counters_left_field",
    "needs", "spirit_counters", "rank", "total_ranks", "passive_removes_fewer", "passive_removes_fewer_by", "passive_reaches_graveyard", "passive_can_use_graveyard", "finished_attack", "add_spirit_counters", "remove_spirit_counters", "equips_one_of", "can_be_equipped_with", "equip_from_deck",
    "spell_counters_removed", "first_spell_activated", "first_spell_resolved", "field_monster_sent_to_graveyard", "equip_card_sent_to_graveyard", "destroyed_by_group_effect", "raises_ranks", "spirit_holds_six_counters", "counts_as_two_tributes", "grow", "tributed_growth", "flip_summonable_again", "can_attack_again_in_a_row", "can_attack_twice_in_a_row",
    "can_fusion_summon", "can_ritual_summon", "can_summon_spirit", "lists_as_material", "materials_of_the_one_that_left", "fusion_summon_with", "fusion_summon_banishing", "ritual_summon_from", "tribute_summon_spirit", "unaffected_until_opponents_turn_ends",
    "attack_in_defense_with_def", "summon_or_set_without_tributing", "unaffected_by_opponents_monsters", "one_more_attack", "must_conduct_battle_phase", "negates_own_monster_effects", "normal_summons_per_turn", "lists_name_of", "add_copy_from_outside", "effect_proof_until_standby_phase_ends",
    "set_spells_act_in_opponents_turn", "set_spells_act_as_quick_play", "must_set_spells_first", "closes_outer_zones", "can_tribute_spell_traps_for", "returns_to_hand_after_resolving", "summons_gadgets_instead",
    "ritual_spells_reach_deck", "rituals_wait_in_extra_deck", "ritual_summons_can_banish_from_graveyard", "any_monster_is_any_material", "ritual_sources", "can_fusion_summon_without_materials", "fusion_summon_without_materials",
    "atk_def_cannot_be_reduced", "atk_def_losses_halved", "opening_hands_are", "banishes_every", "can_normal_summon_in_defense", "doubles_field_spell_gains", "summon_copy_from_outside", "remember_fallen", "lock_names", "lost_equips", "carry_equips", "equip_spells_lost", "fallen", "battle_damage_this_turn",
    "treat_as_materials", "copy_monster_this_turn", "copy_monster", "become_monster_this_turn", "gains_doubled", "original_stats_swapped", "one_less_tribute", "unaffected_by_spell_traps", "unaffected_by_opponents_spell_traps", "cannot_be_targeted_by_opponents_spell_traps", "cannot_be_destroyed_by_opponents_spell_traps", "negates_activated_spells", "negates_activated_traps", "use_gift", "every_type_and_attribute", "attacked_monster_loses_atk", "can_change_position_at_once", "ritual_spells_need_no_tributes", "may_stay_on_field", "additional_normal_summon", "normal_summon_without_tributing", "duel_start", "race_everywhere", "attribute_everywhere", "archetype_everywhere", "field_spell_types", "chosen", "opening_hand", "hand_limit_change", "extra_normal_draw", "only_draws_from_deck", "can_attack_when_summoned", "level_four_in_hand", "first_standby_phase", "can_pay_lp", "first_lp_payment", "carried", "ritual_summons", "turn_count", "turn_of", "weighted_coins", "weighted_dice", "chooses_results", "tosses_again_once_per_turn", "saved_at_zero", "rolled_die", "declared_attack", "clock_strikes", "cost_prevented", "battle_damage_doubled_with", "battle_damage_taken", "effect_damage_taken", "damage_taken", "effect_damage_inflicted", "lp_gains", "cannot_gain_lp", "effect_damage_less", "stops_battle_damage", "stops_effect_damage", "battle_damage_becomes_effect_damage", "lp_changes_reversed", "effects_reversed", "activation_cost", "cannot_tribute_summon", "cannot_tribute_to_summon", "more_tributes", "cannot_set_monsters", "cannot_summon_in_defense", "cannot_special_summon", "only_normal_draws", "cannot_add_from_deck", "final_countdown_after", "lp_lost", "lp_cost_prevented", "give_up_normal_draw", "shuffle_in_from_outside", "add_guardian_and_its_card", "activate_field_spell",
    "lower_of", "cannot_be_tributed_this_turn", "pierced", "material_listed_on", "return_control_to_owners", "no_draw_next_draw_phase", "double_battle_damage_to", "union_attack",
    "attacks_per_equip",
    "double_battle_damage", "no_battle_damage_to_controller", "opponent_cannot_activate", "kept_in_attack_position", "control_cannot_change",
    "banished_when_it_leaves", "negate_opponents_targeting", "can_attack_directly", "second_attack", "spares_controllers_traps", "never_negated",
    "pins_battled_monsters", "to_defense_position", "spell_economics", "pins_flipped_monsters", "opponent_draws_only_in_draw_phase", "dora_of_fate", "low_normals_lost_in_battle", "boost_original_this_turn", "original_def_this_turn", "no_damage_from_battles_with", "shuffle_battle_destroyed", "negate_graveyard_effects", "opponent_cannot_target", "no_battle_damage_while", "counts_effect_draws", "spell_activation_damage", "trap_activation_damage", "all_attributes_become", "damage_step_end_battled", "attacks_defense_position", "any_battle_damage",
    "counters_when_destroyed", "destroyed_by_card_of", "destroyed_after_flip", "event_destroyed_after_flip", "face_up_destroyed", "equips_that_fit", "attacked_in_defense", "attacker_atk", "battle_level", "event_def", "has_attacked", "discarded_to_graveyard",
    "defender_def", "equip_from_graveyard", "no_spell_cards", "lp_become_zero", "set_def_this_turn", "switch_stats_while_face_up",
    "would_discard", "would_damage", "standby_phases", "doubled", "normal_summoned", "declared_name", "declared_number", "excavate_summonable",
    "banished_by_this", "battle_phase_over", "targets_one_monster", "bottom_monster", "unions_on", "linked_to", "union_hosts", "swap_lp", "reflect_effect_damage",
    "no_effect_damage", "hand_limit", "race_this_turn", "no_normal_summons", "no_summons_next_turn", "go_to_end_phase", "cannot_attack_this_turn",
    "halve_original_atk", "halve_original_atk_this_turn", "no_direct_attacks", "banish_face_down", "union_equip", "summon_copy_token", "roll_and_choose", "declare_name", "declare_number", "equip_captive",
    "attack_directly_this_turn", "host_before", "hit_directly", "equipped_atk", "can_special_summon", "sent_by_effect_of", "stays_on_field", "this_turn", "destroyed_when_targeted", "battle_damage_as_effect", "control_only_one", "graveyard_unaffected",
    "graveyard_locked", "opponent_monster_limit", "one_type_each", "two_normal_summons_each", "survives_equal_atk", "cannot_be_destroyed_by_battle_with",
    "opponent_cannot_target_one", "destroyed_instead_in_battle", "destroyed_instead", "damage_calculation_boost", "level", "material_type",
    "took_effect_damage", "monsters_sent_to_graveyard", "monsters_left_field", "trap_monster_battled", "cards_banished", "spell_resolved", "destroyed_to_graveyard", "equipped_returned_to_hand", "banished", "spell_counted", "damage_step_end_attacked", "must_tribute",
    "battle_damage_dealt", "has_activated", "counted_spell_of", "cards_banished_count", "draw_phase", "remove_counters", "cannot_be_tributed",
    "cannot_attack_while_face_up", "piercing_while_face_up", "battle_proof_while_face_up", "monster_flipped", "no_activations", "no_monster_effects", "no_spell_trap_activations", "no_spell_trap_sets",
    "negate_spell_traps_this_turn", "no_trap_cards", "monster_to_defense", "equipped_destroyed_by_battle", "equipped_destroyed", "negate_traps_this_turn", "cannot_attack_turns", "no_attacks_next_turn", "atk_by_name_this_turn", "no_effect_damage_this_turn", "lock_activation", "copy_chained_spell", "negate_monsters_this_turn", "forbid_names", "final_countdown", "redo_dice_this_turn", "direct_damage_becomes",
    "destroyed_along_with", "summon_original_token", "cannot_be_destroyed_by_opponents_effects", "unaffected_by_opponents_spells", "must_attack",
    "no_battle_phases", "five_cards_each", "no_discard_costs", "counts_spells", "negated_on_a_roll_of_3", "negated_on_a_roll_of_2_5",
    "negated_on_a_roll_of_1_3_6", "counters_go_after_attack", "tributed_atk_doubled", "wins_the_match",
    "activated", "add_to_hand", "all", "archetype", "ask", "attack_cost", "attack_declared", "attack_options",
    "attack_target", "attacked", "attacked_monster", "damage_step_end", "tributed_for_summon", "tribute_from_graveyard", "attacks", "banish", "banish_instead", "battle_damage",
    "battle_phase", "battle_substitute", "battled", "boost", "borrow", "call_coin",
    "cannot_activate", "cannot_attack", "cannot_attack_next_turn", "cannot_be_attacked", "cannot_be_destroyed_by_answered",
    "cannot_change_position", "cannot_set", "card_activated", "change_position", "choose_player",
    "control_changed", "count", "different", "damage", "declare", "declared", "destroy", "destroy_at", "destroyed_in_battle", "sent_by_opponent",
    "destroy_instead", "monster_destroyed", "monster_left_field", "lp_paid", "lp_gained", "destroyed", "destroyed_by_battle", "direct_attack", "discard", "discarded",
    "added_from_deck", "discarded_from_hand", "draw", "drawn", "drew", "during", "end_battle_phase", "equip",
    "equip_monster", "equipped", "equipped_to", "equips_of", "excavate", "flip", "flipped",
    "free_zones", "lp_amount", "fusion_summon", "gain_lp", "give_control", "grave_damage", "halve_attackers",
    "halve_def_against", "halve_then_double_original", "hand_cost", "if", "keep_position", "link", "lock_position", "lock_zones", "look", "lose_lp", "lp",
    "mark", "marked", "max", "megamorph", "min", "move_equip", "negate", "negate_activation",
    "negate_effect", "negate_summon", "no_battle_damage", "no_position_changes", "no_spell_traps", "other_targets",
    "parasite", "pay_lp", "phase", "piercing", "race_becomes", "random", "redirect_attack",
    "reflect_battle_damage", "reorder_deck_top", "reset_discarded", "retarget", "return_to_hand",
    "returned_to_hand", "reveal", "reveal_hand", "reverse_atk_def", "ritual_summon", "second_battle_phase", "select",
    "main_phase", "watch_draws", "set_level_this_turn", "no_spell_trap_activations_for", "halves_other_monsters", "can_normal_summon", "normal_summon_or_set", "roll_die", "rolled", "no_summons", "has_summoned", "cannot_be_destroyed_by_battle", "no_damage_from_battle", "cannot_be_targeted", "grant_this_turn", "monster_sent_to_graveyard", "set_stats", "attack_in_defense", "attack_half_target", "no_damage", "hand_revealed", "free_spell_trap_zones", "attacked_face_down", "destroys_by_battle", "apply_to_other_player", "battle_own_monster", "destroy_flip_summoned", "at_end_phase",
    "summon_tokens", "tribute_as_own", "no_battle_phase", "had_battle_phase", "no_damage_from_attacks", "destroy_unless",
    "no_tributes", "summon_without_tributes_alone", "fewer_tributes", "negate_first_spell_targeting", "cannot_be_tributed_for_summon", "cannot_be_tributed", "takes_no_effect_damage", "no_traps_on_normal_summon", "leave_together", "place_face_up", "no_grave_banish", "keep", "collect_equips", "change_attacker", "destroy_at_damage_step_end", "controller_turns_equipped", "destroyed_by_opponent", "no_special_summons", "no_direct_attack", "one_attacker", "no_hand_limit", "gain_damage", "attribute_becomes", "no_summons_except", "summoned_from_graveyard", "negate_battle_destroyed", "negate_spells_targeting", "negate_traps_targeting", "banish_battle_destroyed", "opponent_cannot_attack", "second_attack_if_monster", "monster_grave_damage", "paid_lp", "half_lp_paid_last_turn", "level_sum_possible", "select_level_sum", "face_down_cannot_be_attacked", "battle_step", "extra_attack", "discarded_or_tributed", "at_end_phase_this_turn", "normal_draw", "as_trap_monster", "damage_calculation",
    "piercing_this_turn", "direct_attack_this_turn", "swap_deck_and_graveyard", "trap_from_hand_this_turn", "destroy_at_standby", "rearrange_face_down",
    "roll_off", "remember", "make_direct_attack", "protect_set_spell_traps", "advance_turn_count", "skip_draw_phases", "to_deck_face_up", "can_battle", "choose_effect",
    "double_tribute", "destroy_in_standby", "original_stats_while", "gains_per_spell", "field_treated_as", "name_becomes", "destroyed_with", "trap_same_turn", "can_tribute",
    "turned_face_up", "defeats", "attacks_face_down", "destroyed_while_set", "damage_step_end_flipped", "treated_as",
    "add_counter", "counters", "spell_counters", "atk_becomes", "battle_damage_becomes", "last_turn", "monster_returned_to_hand", "copy_spell", "equip_from_graveyard", "equip_card_equipped", "equip_card_left_field", "targets_chosen", "excavate_spell_trap", "highest_level_sent_to_graveyard", "kept_by_this", "tribute_materials", "add_spell_counters", "remove_spell_counters", "remove_field_spell_counters", "clear_spell_counters", "must_attack_this_turn", "must_attack_only", "attack_all_this_turn", "only_attacker_this_turn", "swap_original_atk", "set_def_this_turn", "share_lp", "lower_hand_levels_this_turn", "no_activation_this_turn", "banish_kept", "banish_until_end_phase", "return_to_field", "to_extra_deck_at_end_phase", "cannot_attack_directly", "negate_destroyed_this_turn", "negate_effects", "cannot_be_destroyed_by_spell_traps", "cannot_be_destroyed_by_untargeted_spell_traps", "negate_monster_effects_targeting_only", "control_cannot_switch", "control_returns_to_owners", "to_attack_position", "battle_damage_to_opponent", "destroy_weaker_attackers", "gains_battler_original_atk", "unaffected_by_other_spells", "battlers_original_atk_200", "control_face_up", "fusion_summon_only", "at_draw_phase", "set_base_stats", "register_battle_damage", "add_shield", "destroy_battled_at_battle_end", "battle_damage_amount", "main_phase_1", "redo_coin_toss", "deck_top_revealed", "gains_become_damage", "no_spirit_return", "choose_attack_targets", "direct_attack_only", "halve_battle_damage", "attack_all", "cannot_be_destroyed_by_targeting", "cannot_be_destroyed_by_effects", "lower_level", "copy_linked_stats", "fusion_materials", "damage_step", "shuffle_deck", "to_deck_bottom", "keep_counters_while", "position_changed", "only_attacked", "attack_tribute",
    "direct_damage", "last_battle_damage", "destroy_at_battle_end", "negate_attack", "direct_attack_if", "to_other_hand",
    "send_to_graveyard", "sent_to_graveyard", "set", "set_atk", "set_card", "set_spells_first", "shuffle_zones",
    "skip_next", "special_only", "special_summon", "special_summon_at_standby", "standby_phases_equipped",
    "start_of_main_phase_1", "sum", "summon_as_monsters", "summoned", "swap_atk_def",
    "switch_control", "take_control", "takes_battle_damage", "target", "targets_of", "to_deck",
    "to_deck_top", "took_damage", "toon", "top_of_deck", "toss_coins", "tribute", "turn_of", "turn_player",
    "turns_equipped", "unaffected_by_spells", "unique_names", "unmark", "when", "win", "would_be_summoned", "summon_without_tributes", "no_normal_or_flip_summons", "no_normal_or_flip_summons_next_turn", "banish_until_end_phase_doubled", "counter_negated", "counter_negated_types", "claim_counter_negation", "gemini", "gemini_summon", "can_gemini_summon", "fusion_support", "lucky_call", "all_heads", "name_next_trap_monster", "link_coins", "one_coin_monster_below", "coin_heads", "judged_card", "judges_opponent_effects", "after_coin_effects", "calls_one_coin_monster_effects", "sets_destroyed_trap_monsters", "borrows_graveyard_trap", "normal_summon_untributed", "can_summon_untributed", "extra_tribute_summon", "no_extra_deck_summons", "indestructible_once_per_turn",
];

fn positional(args: &[Expr]) -> Vec<Expr> {
    args.iter().filter(|a| !matches!(a.kind, ExprKind::Named(..))).cloned().collect()
}

fn is_target(s: &Expr) -> bool {
    matches!(&s.kind, ExprKind::Call(f, _) if f == "target")
}

/// Whether `e` reads a target slot (`$target.N`).
fn reads_target(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(v) => v == "target",
        ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => reads_target(b),
        ExprKind::Call(_, args) => args.iter().any(reads_target),
        ExprKind::Binary(_, a, b) => reads_target(a) || reads_target(b),
        _ => false,
    }
}

/// How many coins `e` tosses: `toss_coins(n)`, `call_coin()` (Lucky
/// Chance, Proton Blast).
fn coin_count(e: &Expr) -> i64 {
    match &e.kind {
        ExprKind::Call(g, args) => {
            let own = match (g.as_str(), args.first().map(|a| &a.kind)) {
                ("toss_coins", Some(ExprKind::Int(n))) => *n,
                ("call_coin", _) => 1,
                _ => 0,
            };
            own + args.iter().map(coin_count).sum::<i64>()
        }
        ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => coin_count(b),
        ExprKind::Binary(_, a, b) => coin_count(a) + coin_count(b),
        ExprKind::List(l) => l.iter().map(coin_count).sum(),
        _ => 0,
    }
}

/// Whether `e` reads what a cost did: `$out`, a declaration, the LP paid
/// (Burst Breath's Tributed monster).
fn reads_cost(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(v) => v == "out",
        ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => reads_cost(b),
        ExprKind::Call(f, args) => matches!(f.as_str(), "declared" | "declared_name" | "declared_second" | "paid_lp") || args.iter().any(reads_cost),
        ExprKind::Binary(_, a, b) => reads_cost(a) || reads_cost(b),
        ExprKind::List(l) => l.iter().any(reads_cost),
        _ => false,
    }
}

/// The selects in `e`: (one picked by its player, one by the other: `by =`).
fn selects_by(e: &Expr, out: &mut (bool, bool)) {
    match &e.kind {
        ExprKind::Call(g, args) => {
            if g == "select" {
                if args.iter().any(|a| matches!(&a.kind, ExprKind::Named(n, _) if n == "by")) {
                    out.1 = true;
                } else {
                    out.0 = true;
                }
            }
            for a in args {
                selects_by(a, out);
            }
        }
        ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => selects_by(b, out),
        ExprKind::Binary(_, a, b) => {
            selects_by(a, out);
            selects_by(b, out);
        }
        ExprKind::List(l) => l.iter().for_each(|x| selects_by(x, out)),
        _ => {}
    }
}

/// Whether `e` calls `f` anywhere.
fn mentions_call(e: &Expr, f: &str) -> bool {
    match &e.kind {
        ExprKind::Call(g, args) => g == f || args.iter().any(|a| mentions_call(a, f)),
        ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => mentions_call(b, f),
        ExprKind::Binary(_, a, b) => mentions_call(a, f) || mentions_call(b, f),
        _ => false,
    }
}

/// Whether `e` reads what is known only once the effect is used: a slot
/// (`$target.N`, `$out.N`) or what was declared (Earthshaker's Attribute).
fn known_on_use(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(v) => v == "target" || v == "out",
        ExprKind::Field(b, _) | ExprKind::Not(b) => known_on_use(b),
        ExprKind::Call(f, args) => matches!(f.as_str(), "declared" | "declared_name" | "declared_number" | "rolled") || args.iter().any(known_on_use),
        ExprKind::Binary(_, a, b) => known_on_use(a) || known_on_use(b),
        _ => false,
    }
}

/// The cards a resolution must find some of to do anything (rule `requirements`): what it
/// destroys or sends, or selects from, when that is known beforehand.
fn requirements(resolve: &[Expr]) -> Vec<Expr> {
    let mut out = Vec::new();
    // A comparison step ends the resolution unless it holds: what comes
    // after it isn't needed to do anything.
    let mut after_condition = false;
    // Each player picks their own (Rigorous Reaver's "Each player discards
    // 1 card"): either may have nothing, and the other still picks.
    let mut by = (false, false);
    for r in resolve {
        selects_by(r, &mut by);
    }
    if by.0 && by.1 {
        return out;
    }
    for (i, s) in resolve.iter().enumerate() {
        let ExprKind::Call(f, args) = &s.kind else {
            after_condition |= matches!(s.kind, ExprKind::Binary(..));
            continue;
        };
        let cards = match f.as_str() {
            // Windstorm of Etaqua: the cards it turns over (when nothing
            // before it must have happened first).
            "change_position" if !after_condition => args.first().filter(|a| matches!(&a.kind, ExprKind::Call(g, _) if g == "all")),
            "select" => Some(s),
            // `special_summon(filter, count, zones)`: picks like a select.
            "special_summon" if positional(args).len() == 3 => Some(s),
            "destroy" | "send_to_graveyard" | "discard" | "tribute" => args.first(),
            // An action on what a select picks, as the effect's first step:
            // Reinforcement of the Army's `add_to_hand(select(...,
            // $user.deck))` (not Good Goblin Housekeeping's, from a hand its
            // draw fills; not a `keep`, which only holds the picks; not when
            // a later step picks too, each player's own: Rigorous Reaver,
            // Spear Cretin).
            _ if i == 0 && f != "keep" && !resolve[1..].iter().any(|r| mentions_call(r, "select")) => {
                args.first().filter(|a| matches!(&a.kind, ExprKind::Call(g, _) if g == "select"))
            }
            _ => None,
        };
        let Some(cards) = cards else { continue };
        if known_on_use(cards) {
            continue;
        }
        // A select that may pick none needs nothing.
        if matches!(&cards.kind, ExprKind::Call(g, a) if g == "select" && a.iter().any(|x| matches!(&x.kind, ExprKind::Named(n, v) if n == "up_to" && v.kind == ExprKind::Ident("true".into())))) {
            continue;
        }
        // From a select: that there is something to select.
        let cards = match &cards.kind {
            ExprKind::Call(g, a) if matches!(g.as_str(), "select" | "special_summon" | "random") && positional(a).len() >= 3 => {
                let a = positional(a);
                Expr { kind: ExprKind::Call("all".into(), vec![a[0].clone(), a[2].clone()]), pos: cards.pos.clone() }
            }
            _ => cards.clone(),
        };
        out.push(cards);
    }
    out
}

/// `$user`, `$opp` or an `|` of them, as a `who` mask.
/// The monster this card is attached to, in `continuous:`: `equipped` (an
/// Equip Card's) or `linked` (`link`'s: Spellbinding Circle).
fn attached(word: &str) -> bool {
    word == "equipped" || word == "linked"
}

fn who_mask(e: &Expr) -> Option<u16> {
    match &e.kind {
        ExprKind::Var(v) if v == "user" => Some(op::who::USER),
        ExprKind::Var(v) if v == "opp" => Some(op::who::OPP),
        ExprKind::Binary(BinOp::Or, a, b) => Some(who_mask(a)? | who_mask(b)?),
        _ => None,
    }
}

/// `3 / 2`, `2` or `0`: a multiplier's two numbers.
fn fraction(e: &Expr) -> Option<(i32, i32)> {
    match &e.kind {
        ExprKind::Int(n) if (0..100).contains(n) => Some((*n as i32, 1)),
        ExprKind::Binary(BinOp::Div, a, b) => match (&a.kind, &b.kind) {
            (ExprKind::Int(a), ExprKind::Int(b)) if (0..100).contains(a) && (1..100).contains(b) => Some((*a as i32, *b as i32)),
            _ => None,
        },
        _ => None,
    }
}

/// A sigil's or curse's rules about damage and LP (`op::lp_rule`), and how
/// each is used.
const LP_RULES: &[(&str, &str)] = &[
    ("cannot_gain_lp", "cannot_gain_lp($user)"),
    ("effect_damage_less", "effect_damage_less($user, 400), with `inflict = true` to inflict what it takes off"),
    ("stops_battle_damage", "stops_battle_damage($user), with `turn = $opp` for only the opponent's turn"),
    ("stops_effect_damage", "stops_effect_damage($user), with `from = card` for only a card's"),
    ("battle_damage_becomes_effect_damage", "battle_damage_becomes_effect_damage($opp, 1 / 2)"),
    ("lp_changes_reversed", "lp_changes_reversed($user | $opp)"),
    ("effects_reversed", "effects_reversed($user | $opp), with `by = $user` for only the holder's effects"),
    ("activation_cost", "activation_cost(spell, 300), or `trap` or `monster`"),
    ("saved_at_zero", "saved_at_zero($user, 1000)"),
];

/// Whose cards an expression reaches: (the user's, the opponent's).
fn owners(e: &Expr, slots: &HashMap<String, Expr>) -> (bool, bool) {
    match &e.kind {
        ExprKind::Var(v) => match v.as_str() {
            "user" => (true, false),
            "opp" => (false, true),
            _ => (false, false),
        },
        ExprKind::Field(b, f) => match &b.kind {
            ExprKind::Var(v) if v == "target" || v == "out" => {
                slots.get(&format!("{v}.{f}")).map_or((false, false), |src| owners(src, slots))
            }
            _ => owners(b, slots),
        },
        ExprKind::Call(_, args) => args.iter().fold((false, false), |(a, b), x| {
            let (c, d) = owners(x, slots);
            (a || c, b || d)
        }),
        ExprKind::Binary(_, a, b) => {
            let (x, y) = owners(a, slots);
            let (z, w) = owners(b, slots);
            (x || z, y || w)
        }
        ExprKind::Not(b) => owners(b, slots),
        _ => (false, false),
    }
}

/// An `equip` or `link` whose monster is a `target` the player might not be
/// shown: where, and the slot. The player always picks the monster, even
/// from one (Magical Labyrinth on its only "Labyrinth Wall"). A target on
/// the field, in a hand or a GY is always shown (rule `pick-by-default`); one from a Deck
/// needs `select = true`.
fn unpicked_equip(eff: &EffectDef) -> Option<(Pos, String)> {
    // The `$target.N` slots `e` reads.
    fn slots_in(e: &Expr, out: &mut Vec<String>) {
        match &e.kind {
            ExprKind::Field(b, n) if matches!(&b.kind, ExprKind::Var(v) if v == "target") => out.push(n.clone()),
            ExprKind::Field(b, _) | ExprKind::Not(b) | ExprKind::Named(_, b) => slots_in(b, out),
            ExprKind::Binary(_, a, b) => {
                slots_in(a, out);
                slots_in(b, out);
            }
            ExprKind::Call(_, args) | ExprKind::List(args) => args.iter().for_each(|a| slots_in(a, out)),
            _ => {}
        }
    }
    // Every call in the steps, nested ones and `if`'s branches too.
    fn calls<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
        match &e.kind {
            ExprKind::Call(_, args) => {
                out.push(e);
                args.iter().for_each(|a| calls(a, out));
            }
            ExprKind::List(l) => l.iter().for_each(|a| calls(a, out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    eff.cost.iter().chain(&eff.resolve).for_each(|s| calls(s, &mut all));
    let picked = |slot: &str| {
        all.iter().any(|c| match &c.kind {
            ExprKind::Call(f, args) if f == "target" => {
                let pos = positional(args);
                let from_deck = pos.get(2).is_some_and(|z| mentions(z, "deck") || mentions(z, "extra_deck"));
                matches!(pos.last().map(|e| &e.kind), Some(ExprKind::Int(n)) if n.to_string() == slot)
                    && (!from_deck || args.iter().any(|a| matches!(&a.kind, ExprKind::Named(n, v) if n == "select" && v.kind == ExprKind::Ident("true".into()))))
            }
            _ => false,
        })
    };
    for c in &all {
        let ExprKind::Call(f, args) = &c.kind else { continue };
        if f != "equip" && f != "link" {
            continue;
        }
        let mut slots = Vec::new();
        if let Some(first) = args.first() {
            slots_in(first, &mut slots);
        }
        if let Some(slot) = slots.into_iter().find(|s| !picked(s)) {
            return Some((c.pos.clone(), slot));
        }
    }
    None
}

/// What the effect does, for the AI.
fn categories(eff: &EffectDef) -> u16 {
    let mut slots: HashMap<String, Expr> = HashMap::new();
    let mut cat = 0;
    // `if`'s branches count as steps too, and so do the actions inside
    // others (Premature Burial's `equip(special_summon(...), ...)`), after
    // them.
    fn flat(steps: &[Expr], out: &mut Vec<Expr>) {
        for s in steps {
            match &s.kind {
                ExprKind::Call(f, args) if f == "if" => {
                    for a in args {
                        if let ExprKind::List(l) = &a.kind {
                            flat(l, out);
                        }
                    }
                }
                ExprKind::Call(_, args) => {
                    out.push(s.clone());
                    let inner: Vec<Expr> = args.iter().filter(|a| matches!(a.kind, ExprKind::Call(..))).cloned().collect();
                    flat(&inner, out);
                }
                _ => out.push(s.clone()),
            }
        }
    }
    let mut steps = Vec::new();
    flat(&eff.cost, &mut steps);
    flat(&eff.resolve, &mut steps);
    // What only an `if` does: a summon there is a maybe (De-Fusion's
    // materials), so a lock on summons doesn't stop the card.
    let mut maybe = Vec::new();
    for s in eff.resolve.iter().chain(&eff.cost) {
        if let ExprKind::Call(f, args) = &s.kind
            && f == "if"
        {
            for a in args {
                if let ExprKind::List(l) = &a.kind {
                    flat(l, &mut maybe);
                }
            }
        }
    }
    for s in &steps {
        let ExprKind::Call(f, named) = &s.kind else { continue };
        let args = &positional(named);
        let slot_of = |e: Option<&Expr>| match e.map(|e| &e.kind) {
            Some(ExprKind::Int(n)) => Some(n.to_string()),
            _ => None,
        };
        match f.as_str() {
            "target" => {
                if let Some(n) = slot_of(args.last()) {
                    slots.insert(format!("target.{n}"), s.clone());
                }
            }
            "select" if args.len() == 4 => {
                if let Some(n) = slot_of(args.last()) {
                    slots.insert(format!("out.{n}"), s.clone());
                }
            }
            "destroy" => {
                let Some(what) = args.first() else { continue };
                if mentions(what, "spell") || mentions(what, "trap") {
                    cat |= category::DESTROY_SPELL;
                    continue;
                }
                match owners(what, &slots) {
                    (true, true) => cat |= category::DESTROY_ALL,
                    (false, true) => cat |= category::DESTROY_OPP,
                    _ => {}
                }
            }
            "equip" => {
                cat |= category::EQUIP;
                // Snatch Steal takes the monster it equips.
                if named.iter().any(|a| matches!(&a.kind, ExprKind::Named(n, v) if n == "control" && v.kind == ExprKind::Ident("true".into()))) {
                    cat |= category::CONTROL;
                }
            }
            "special_summon" | "ritual_summon" if !maybe.contains(s) => cat |= category::REVIVE,
            "draw" => cat |= category::DRAW,
            "banish" => cat |= category::BANISH,
            "change_position" => cat |= category::POSITION,
            "return_to_hand" => cat |= category::BOUNCE,
            "add_to_hand" => cat |= category::TO_HAND,
            "fusion_summon" => cat |= category::FUSION,
            "take_control" => cat |= category::CONTROL,
            "damage" if args.first().is_some_and(|p| owners(p, &slots) == (false, true)) => cat |= category::DAMAGE,
            "gain_lp" => cat |= category::RECOVER,
            _ => {}
        }
    }
    if eff.lasts.is_some() || !eff.continuous.is_empty() {
        cat |= category::LASTING;
    }
    cat
}

/// What the effect would Special Summon from a GY (`op::raises`), an `if`'s
/// steps too: it could.
fn raises(eff: &EffectDef) -> u16 {
    use op::raises::*;
    // The cards `e` gives: not what a filter in it counts.
    fn from(e: &Expr, slots: &HashMap<String, Expr>) -> u16 {
        match &e.kind {
            ExprKind::Ident(w) if w == "this" => THIS,
            ExprKind::Field(b, f) => match &b.kind {
                ExprKind::Var(v) if v == "target" => TARGET,
                ExprKind::Var(v) if v == "event" => EVENT,
                ExprKind::Var(v) if v == "out" => slots.get(f).map_or(0, |s| from(s, slots)),
                // `who`'s numbers are `USER` and `OPP`.
                _ if f == "graveyard" => who_mask(b).unwrap_or(0),
                _ if f == "sigil_graveyard" => SIGILS,
                _ => from(b, slots),
            },
            ExprKind::Call(f, args) => {
                let args = positional(args);
                match (f.as_str(), args.as_slice()) {
                    ("all", [_, zones]) | ("select" | "random" | "special_summon", [_, _, zones, ..]) => from(zones, slots),
                    _ => args.iter().fold(0, |a, x| a | from(x, slots)),
                }
            }
            ExprKind::Binary(_, a, b) => from(a, slots) | from(b, slots),
            _ => 0,
        }
    }
    fn walk(e: &Expr, slots: &mut HashMap<String, Expr>, out: &mut u16) {
        let ExprKind::Call(f, args) = &e.kind else {
            if let ExprKind::List(l) = &e.kind {
                l.iter().for_each(|x| walk(x, slots, out));
            }
            return;
        };
        args.iter().for_each(|x| walk(x, slots, out));
        let at = positional(args);
        if let ("select", [.., Expr { kind: ExprKind::Int(n), .. }]) = (f.as_str(), at.as_slice())
            && at.len() == 4
        {
            slots.insert(n.to_string(), e.clone());
        }
        if f == "special_summon" {
            *out |= if at.len() >= 3 { from(e, slots) } else { at.first().map_or(0, |c| from(c, slots)) };
        }
    }
    let (mut slots, mut out) = (HashMap::new(), 0);
    eff.cost.iter().chain(&eff.resolve).for_each(|s| walk(s, &mut slots, &mut out));
    out
}

/// Whether `e` names `word` anywhere (`all(spell, $target.1)`).
fn mentions(e: &Expr, word: &str) -> bool {
    match &e.kind {
        ExprKind::Ident(w) => w == word,
        ExprKind::Field(b, f) => f == word || mentions(b, word),
        ExprKind::Call(_, args) => args.iter().any(|a| mentions(a, word)),
        ExprKind::Binary(_, a, b) => mentions(a, word) || mentions(b, word),
        ExprKind::Not(b) | ExprKind::Named(_, b) => mentions(b, word),
        _ => false,
    }
}

/// `WARRIOR`, `DARK`, `NORMAL`: an upper-case name's value.
fn constant(name: &str) -> Option<i32> {
    let lower = name.to_ascii_lowercase().replace('_', "-");
    // `SEA_SERPENT` is "sea serpent"; `BEAST_WARRIOR` "beast-warrior".
    if let Some(i) = ALL_RACES.iter().position(|r| *r == lower || *r == lower.replace('-', " ")) {
        return Some(i as i32);
    }
    if let Some(i) = ATTRIBUTES.iter().position(|a| *a == lower) {
        return Some(i as i32);
    }
    Some(match name {
        "NORMAL" => op::summon::NORMAL,
        "SPECIAL" => op::summon::SPECIAL,
        "FLIP" => op::summon::FLIP,
        "TRIBUTE" => op::summon::TRIBUTE,
        "RITUAL" => op::summon::RITUAL,
        "FUSION" => op::summon::FUSION,
        _ => return None,
    } as i32)
}

impl Cx<'_> {
    fn err<T>(&self, pos: &Pos, msg: impl Into<String>) -> Result<T, Error> {
        Err(Error { file: self.file.into(), line: pos.line, col: pos.col, msg: msg.into() })
    }

    fn op(&mut self, op: Op) {
        put_smart(&mut self.out, op as u16);
    }

    /// Room for a block's address, filled by `patch`.
    fn addr_slot(&mut self) -> usize {
        let at = self.out.len();
        put_u16(&mut self.out, 0);
        at
    }

    /// Point the address at `slot` to here.
    fn patch(&mut self, slot: usize) {
        let here = u16::try_from(self.out.len()).expect("card entry over 64 KiB");
        self.out[slot..slot + 2].copy_from_slice(&here.to_le_bytes());
    }

    fn int(&mut self, n: i64) {
        if (0..=SMART_MAX as i64).contains(&n) {
            self.op(Op::PushInt);
            put_smart(&mut self.out, n as u16);
        } else if (-(SMART_MAX as i64)..0).contains(&n) {
            self.op(Op::PushNeg);
            put_smart(&mut self.out, (-n) as u16);
        } else {
            self.op(Op::PushInt32);
            self.out.extend_from_slice(&(n as i32).to_le_bytes());
        }
    }

    /// `lasts: end_phases(3, $opp)` → (End Phases, whose).
    fn lasts(&self, e: &Expr) -> Result<(u16, u16), Error> {
        self.lasts_of(e, false)
    }

    /// [`Self::lasts`]; with `both`, `end_phases(5, $user | $opp)` counts
    /// every player's End Phase (Zone Eater).
    fn lasts_of(&self, e: &Expr, both: bool) -> Result<(u16, u16), Error> {
        let ExprKind::Call(f, args) = &e.kind else { return self.err(&e.pos, "expected `end_phases(<count>, <whose>)`") };
        if f != "end_phases" {
            return self.err(&e.pos, format!("`lasts:` takes `end_phases(<count>, <whose>)`, not `{f}`"));
        }
        let [n, who] = args.as_slice() else { return self.err(&e.pos, "`end_phases` takes a count and whose: end_phases(3, $opp)") };
        let ExprKind::Int(n) = n.kind else { return self.err(&n.pos, "the number of End Phases") };
        let Some(who) = who_mask(who).filter(|&w| both || w != (op::who::USER | op::who::OPP)) else {
            return self.err(&who.pos, "whose End Phases: `$user` or `$opp`");
        };
        Ok((n as u16, who))
    }

    /// A lasting effect → (kind, whose monsters, races, two numbers):
    /// `cannot_attack($opp)`, `boost(race == A | race == B, 200, 200)`,
    /// `lock_position(race == DRAGON, defense)`.
    fn continuous(&self, e: &Expr) -> Result<(u16, u16, i32, i32, i32), Error> {
        let ExprKind::Call(f, args) = &e.kind else { return self.err(&e.pos, "expected a lasting effect, like `cannot_attack($opp)`") };
        let both = op::who::USER | op::who::OPP;
        match (f.as_str(), args.as_slice()) {
            // Des Volstgalph: for each Normal or Quick-Play Spell resolved.
            ("gains_per_spell", [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Int(n), .. }]) if t == "this" => {
                Ok((op::continuous::GAINS_PER_SPELL, 0, 0, *n as i32, 0))
            }
            ("gains_per_spell", _) => self.err(&e.pos, "`gains_per_spell` takes `this` and ATK: gains_per_spell(this, 200)"),
            // Rod of the Mind's Eye.
            ("battle_damage_becomes", [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Int(n), .. }]) if attached(t) => {
                Ok((op::continuous::BATTLE_DAMAGE_BECOMES, 0, 0, *n as i32, 0))
            }
            ("battle_damage_becomes", _) => self.err(&e.pos, "`battle_damage_becomes` takes `equipped` and the damage: battle_damage_becomes(equipped, 1000)"),
            // Royal Magical Library: `spell_counters(3)`; Magical Marionette:
            // `spell_counters()`; Breaker the Magical Warrior:
            // `spell_counters(1, per_spell = false)`.
            ("spell_counters", rest) => {
                let mut max = 0;
                let mut per = 1;
                for a in rest {
                    match &a.kind {
                        ExprKind::Int(n) if *n > 0 => max = *n as i32,
                        ExprKind::Named(k, v) if k == "per_spell" => match &v.kind {
                            ExprKind::Ident(b) if b == "false" => per = 0,
                            ExprKind::Ident(b) if b == "true" => per = 1,
                            _ => return self.err(&v.pos, "`per_spell` is true or false"),
                        },
                        _ => return self.err(&a.pos, "`spell_counters` takes the most it holds and `per_spell = false`: spell_counters(3), spell_counters(1, per_spell = false), spell_counters()"),
                    }
                }
                Ok((op::continuous::SPELL_COUNTERS, 0, 0, max, per))
            }
            // Maiden of the Aqua; the Toons that go with Toon World.
            ("field_treated_as" | "destroyed_with" | "name_becomes", [Expr { kind: ExprKind::Ident(name), pos }]) => {
                let code = self.idents.name_code(name).or_else(|m| self.err(pos, m))?;
                let kind = match f.as_str() {
                    "destroyed_with" => op::continuous::DESTROYED_WITH,
                    "name_becomes" => op::continuous::NAME_BECOMES,
                    _ => op::continuous::FIELD_TREATED_AS,
                };
                Ok((kind, 0, 0, code as i32, 0))
            }
            ("field_treated_as" | "destroyed_with" | "name_becomes", _) => self.err(&e.pos, format!("`{f}` takes a card: field_treated_as(umi), destroyed_with(toon_world), name_becomes(umi)")),
            // Temple of the Kings.
            ("trap_same_turn", []) => Ok((op::continuous::TRAP_SAME_TURN, 0, 0, 0, 0)),
            ("trap_same_turn", _) => self.err(&e.pos, "`trap_same_turn` takes nothing: trap_same_turn()"),
            // An equip card's monster (Paralyzing Potion).
            ("cannot_attack", [Expr { kind: ExprKind::Ident(t), .. }]) if attached(t) => Ok((op::continuous::CANNOT_ATTACK_EQUIPPED, 0, 0, 0, 0)),
            // Ring of Magnetism: the opponent's attacks go to its monster.
            ("only_attacked", [Expr { kind: ExprKind::Ident(t), .. }]) if attached(t) => Ok((op::continuous::ONLY_ATTACKED_EQUIPPED, 0, 0, 0, 0)),
            ("only_attacked", _) => self.err(&e.pos, "`only_attacked` takes `equipped`: only_attacked(equipped)"),
            // Panther Warrior: 1 other monster Tributed to declare its attack.
            ("attack_tribute", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::ATTACK_TRIBUTE, 0, 0, 0, 0)),
            ("attack_tribute", _) => self.err(&e.pos, "`attack_tribute` takes `this`: attack_tribute(this)"),
            // Spellbinding Circle: it keeps its position.
            ("lock_position", [Expr { kind: ExprKind::Ident(t), .. }]) if attached(t) => Ok((op::continuous::LOCK_POSITION_EQUIPPED, 0, 0, 0, 0)),
            // Dark Elf: LP to declare its attack.
            ("attack_cost", [Expr { kind: ExprKind::Ident(t), .. }, n]) if t == "this" => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::ATTACK_COST, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the LP it costs, like 1000"),
            },
            // Toll: every attack by those players.
            // Gravekeeper's Servant: the top of their Deck to the GY.
            ("attack_cost", [who, Expr { kind: ExprKind::Named(k, n), .. }]) if who_mask(who).is_some() && k == "deck" => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::ATTACK_MILL, who_mask(who).expect("checked"), 0, *n as i32, 0)),
                _ => self.err(&n.pos, "how many cards from the top of the Deck, like 1"),
            },
            ("attack_cost", [who, n]) if who_mask(who).is_some() => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::ATTACK_COST_ALL, who_mask(who).expect("checked"), 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the LP it costs, like 500"),
            },
            ("attack_cost", _) => self.err(&e.pos, "`attack_cost` takes `this` (or whose attacks) and the LP, or `deck = n`: attack_cost(this, 1000), attack_cost($opp, deck = 1)"),
            ("cannot_attack", [who]) => {
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                Ok((op::continuous::CANNOT_ATTACK, who, 0, 0, 0))
            }
            ("cannot_attack", _) => self.err(&e.pos, "`cannot_attack` takes whose monsters: cannot_attack($opp)"),
            ("boost", [which, atk, def]) => {
                let num = |x: &Expr| match &x.kind {
                    ExprKind::Int(n) => Ok(*n as i32),
                    _ => self.err(&x.pos, "a number of ATK or DEF, like 200 or -200"),
                };
                // Attributes (Hoshiningen), or Types (the Field Spells).
                if let Some(attrs) = self.attributes(which)? {
                    return Ok((op::continuous::BOOST_ATTRIBUTE, both, attrs, num(atk)?, num(def)?));
                }
                let races = self.races(which)?;
                Ok((op::continuous::BOOST, both, races, num(atk)?, num(def)?))
            }
            ("boost", _) => self.err(&e.pos, "`boost` takes races, ATK and DEF: boost(race == INSECT | race == BEAST, 200, 200)"),
            ("lock_position", [races, pos]) => {
                let races = self.races(races)?;
                if races.count_ones() != 1 {
                    return self.err(&e.pos, "`lock_position` takes one race for now: lock_position(race == DRAGON, defense)");
                }
                let p = match &pos.kind {
                    ExprKind::Ident(p) if p == "attack" => op::position::ATTACK,
                    ExprKind::Ident(p) if p == "defense" => op::position::DEFENSE,
                    _ => return self.err(&pos.pos, "the position: `attack` or `defense`"),
                };
                Ok((op::continuous::LOCK_POSITION, both, races, p as i32, 0))
            }
            ("lock_position", _) => self.err(&e.pos, "`lock_position` takes a race and a position: lock_position(race == DRAGON, defense)"),
            ("direct_attack", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::DIRECT_ATTACK, 0, 0, 0, 0)),
            // Total Defense Shogun.
            ("attack_in_defense", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::ATTACK_IN_DEFENSE, 0, 0, 0, 0)),
            ("attack_in_defense", _) => self.err(&e.pos, "`attack_in_defense` takes `this`: attack_in_defense(this)"),
            ("attack_half_target", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "equipped" => Ok((op::continuous::ATTACK_HALF_TARGET, 0, 0, 0, 0)),
            ("attack_half_target", _) => self.err(&e.pos, "`attack_half_target` takes `equipped`: attack_half_target(equipped)"),
            ("piercing", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::PIERCING, 0, 0, 0, 0)),
            ("piercing", [Expr { kind: ExprKind::Ident(t), .. }]) if attached(t) => Ok((op::continuous::PIERCING_EQUIPPED, 0, 0, 0, 0)),
            ("piercing", _) => self.err(&e.pos, "`piercing` takes `this` or `equipped`: piercing(this)"),
            ("direct_attack", _) => self.err(&e.pos, "`direct_attack` takes `this`: direct_attack(this)"),
            // Hayabusa Knight: a second attack.
            ("attacks", [Expr { kind: ExprKind::Ident(t), .. }, n]) if t == "this" => match &n.kind {
                ExprKind::Int(n) if *n >= 2 => Ok((op::continuous::ATTACKS, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "how many attacks each Battle Phase, 2 or more"),
            },
            ("attacks", [Expr { kind: ExprKind::Ident(t), .. }, n]) if attached(t) => match &n.kind {
                ExprKind::Int(n) if *n >= 2 => Ok((op::continuous::ATTACKS_EQUIPPED, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "how many attacks each Battle Phase, 2 or more"),
            },
            ("attacks", _) => self.err(&e.pos, "`attacks` takes `this` or `equipped` and a count: attacks(this, 2)"),
            // Armed Samurai - Ben Kei.
            ("attacks_per_equip", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::ATTACKS_PER_EQUIP, 0, 0, 0, 0)),
            ("attacks_per_equip", _) => self.err(&e.pos, "`attacks_per_equip` takes `this`: attacks_per_equip(this)"),
            // Light of Intervention, Banisher of the Light.
            ("cannot_set", []) => Ok((op::continuous::NO_SETS, 0, 0, 0, 0)),
            // Second Coin Toss.
            ("redo_coin_toss", []) => Ok((op::continuous::REDO_COIN_TOSS, 0, 0, 0, 0)),
            // Convulsion of Nature.
            ("deck_top_revealed", []) => Ok((op::continuous::DECK_TOP_REVEALED, 0, 0, 0, 0)),
            // Bad Reaction to Simochi.
            ("gains_become_damage", [who]) => {
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                Ok((op::continuous::GAINS_BECOME_DAMAGE, who, 0, 0, 0))
            }
            // Anti-Spell Fragrance.
            ("set_spells_first", []) => Ok((op::continuous::SPELLS_SET_FIRST, 0, 0, 0, 0)),
            // Mirror Wall.
            ("halve_attackers", []) => Ok((op::continuous::HALVE_ATTACKERS, 0, 0, 0, 0)),
            // Dark Artist: the Attributes of the attackers that halve its DEF.
            ("halve_def_against", [attrs]) => match self.attributes(attrs)? {
                Some(bits) => Ok((op::continuous::HALVE_DEF_AGAINST, 0, bits, 0, 0)),
                None => self.err(&attrs.pos, "the Attributes: halve_def_against(attribute == LIGHT)"),
            },
            ("halve_def_against", _) => self.err(&e.pos, "`halve_def_against` takes the attackers' Attributes: halve_def_against(attribute == LIGHT)"),
            // Kotodama.
            ("unique_names", []) => Ok((op::continuous::UNIQUE_NAMES, 0, 0, 0, 0)),
            // The Toons: `toon(toon_world)`.
            ("toon", [Expr { kind: ExprKind::Ident(w), pos }]) => {
                let code = self.idents.code(w).map_or_else(|m| self.err(pos, m), Ok)?;
                Ok((op::continuous::TOON, 0, 0, code as i32, 0))
            }
            ("toon", _) => self.err(&e.pos, "`toon` takes the card it needs: toon(toon_world)"),
            // Kiseitai.
            ("parasite", []) => Ok((op::continuous::PARASITE, 0, 0, 0, 0)),
            // Chain Energy.
            ("hand_cost", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::HAND_COST, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the LP for each card, like 500"),
            },
            // A sigil's: its player's opening hand, hand size limit, normal
            // draw.
            ("opening_hands_are" | "banishes_every" | "opening_hand" | "hand_limit" | "hand_limit_change" | "extra_normal_draw" | "more_tributes" | "normal_summons_per_turn" | "passive_removes_fewer" | "equip_cards_hold_spell_counters" | "spirit_counters_removed_instead", [n]) if self.rogue => {
                let kind = op::players_rule::NAMES.iter().find(|(x, _)| x == f).expect("named").1;
                let least = match kind {
                    op::players_rule::HAND_LIMIT | op::players_rule::OPENING_HANDS_ARE => 0,
                    op::players_rule::BANISHES_EVERY => 2,
                    op::players_rule::EXTRA_NORMAL_DRAW | op::players_rule::MORE_TRIBUTES | op::players_rule::PASSIVE_REMOVES_FEWER | op::players_rule::EQUIPS_HOLD_COUNTERS | op::players_rule::SPIRIT_COUNTERS_INSTEAD | op::players_rule::NORMAL_SUMMONS => 1,
                    _ => i64::from(i16::MIN),
                };
                match &n.kind {
                    ExprKind::Int(n) if *n >= least => Ok((op::continuous::PLAYERS_RULE, 0, kind, *n as i32, 0)),
                    _ => self.err(&n.pos, format!("a number (of cards): `{f}(1)`")),
                }
            }
            // Coins and dice: the face or number chosen for the sigil.
            ("weighted_coins" | "weighted_dice", args) if self.rogue => match args {
                [Expr { kind: ExprKind::Call(d, a), .. }, Expr { kind: ExprKind::Int(n), .. }] if d == "chosen" && a.is_empty() && *n > 0 => {
                    let kind = if f == "weighted_coins" { op::players_rule::WEIGHTED_COINS } else { op::players_rule::WEIGHTED_DICE };
                    Ok((op::continuous::PLAYERS_RULE, 0, kind, *n as i32, 0))
                }
                _ => self.err(&e.pos, format!("`{f}` takes `chosen()` and how many times as likely: {f}(chosen(), 2)")),
            },
            ("chooses_results", []) if self.rogue => Ok((op::continuous::PLAYERS_RULE, 0, op::players_rule::CHOOSES_RESULTS, 0, 0)),
            ("tosses_again_once_per_turn", []) if self.rogue => Ok((op::continuous::PLAYERS_RULE, 0, op::players_rule::TOSSES_AGAIN, 0, 0)),
            (_, []) if self.rogue && op::players_rule::PLAIN.iter().any(|(x, _)| x == f) => {
                let kind = op::players_rule::PLAIN.iter().find(|(x, _)| x == f).expect("named").1;
                Ok((op::continuous::PLAYERS_RULE, 0, kind, 0, 0))
            }
            // A sigil's or curse's: damage taken, LP gained, times a number.
            (_, args) if self.rogue && op::times::NAMES.iter().any(|(x, _)| x == f) => {
                let kind = op::times::NAMES.iter().find(|(x, _)| x == f).expect("named").1 | if self.curse { op::times::CURSE } else { 0 };
                match args {
                    [w, by] => match (who_mask(w), fraction(by)) {
                        (Some(who), Some((n, d))) => Ok((op::continuous::TIMES, who, kind, n, d)),
                        _ => self.err(&e.pos, format!("`{f}` takes whose and a number to multiply by: {f}($user, 1 / 2)")),
                    },
                    _ => self.err(&e.pos, format!("`{f}` takes whose and a number to multiply by: {f}($user, 1 / 2)")),
                }
            }
            (_, args) if self.rogue && LP_RULES.iter().any(|(x, _)| x == f) => {
                use op::lp_rule as lp;
                let usage = LP_RULES.iter().find(|(x, _)| x == f).expect("named").1;
                let named = |i: usize, k: &str, v: &str| match args.get(i).map(|a| &a.kind) {
                    None => Some(false),
                    Some(ExprKind::Named(x, y)) if x == k && matches!(&y.kind, ExprKind::Ident(w) | ExprKind::Var(w) if w == v) => Some(true),
                    _ => None,
                };
                let lp_amount = |i: usize| match args.get(i).map(|a| &a.kind) {
                    Some(ExprKind::Int(n)) if *n > 0 => Some(*n as i32),
                    _ => None,
                };
                let who = args.first().and_then(who_mask);
                let user = who.filter(|&w| w == op::who::USER);
                let found = match (f.as_str(), args.len()) {
                    ("cannot_gain_lp", 1) => who.map(|w| (w, lp::NO_GAIN, 0, 0)),
                    ("effect_damage_less", 2 | 3) => who.zip(lp_amount(1)).zip(named(2, "inflict", "true")).map(|((w, n), i)| (w, lp::LESS_EFFECT_DAMAGE, n, i32::from(i))),
                    ("stops_battle_damage", 1 | 2) => user.zip(named(1, "turn", "opp")).map(|(w, theirs)| (w, lp::STOPS_BATTLE, i32::from(!theirs), 0)),
                    ("stops_effect_damage", 1 | 2) => user.zip(named(1, "from", "card")).map(|(w, card)| (w, lp::STOPS_EFFECT, i32::from(!card), 0)),
                    ("battle_damage_becomes_effect_damage", 2) => who.zip(fraction(&args[1])).map(|(w, (n, d))| (w, lp::BATTLE_TO_EFFECT, n, d)),
                    ("saved_at_zero", 2) => user.zip(lp_amount(1)).map(|(w, n)| (w, lp::SAVES, n, 0)),
                    ("lp_changes_reversed", 1) => who.map(|w| (w, lp::ALL_REVERSED, 0, 0)),
                    ("effects_reversed", 1 | 2) => who.zip(named(1, "by", "user")).map(|(w, mine)| (w, lp::EFFECTS_REVERSED, i32::from(mine), 0)),
                    ("activation_cost", 2) => lp_amount(1).and_then(|n| match &args[0].kind {
                        ExprKind::Ident(k) if k == "spell" => Some((op::who::USER, lp::SPELL_COST, n, 0)),
                        ExprKind::Ident(k) if k == "trap" => Some((op::who::USER, lp::TRAP_COST, n, 0)),
                        ExprKind::Ident(k) if k == "monster" => Some((op::who::USER, lp::MONSTER_COST, n, 0)),
                        _ => None,
                    }),
                    _ => None,
                };
                match found {
                    Some((w, kind, n, more)) => Ok((op::continuous::LP_RULE, w, kind, n, more)),
                    None => self.err(&e.pos, format!("`{f}` is used as {usage}")),
                }
            }
            ("only_draws_from_deck", []) if self.rogue => Ok((op::continuous::PLAYERS_RULE, 0, op::players_rule::ONLY_DRAWS, 0, 0)),
            // A sigil's: what monsters are, wherever they are.
            ("race_everywhere" | "attribute_everywhere" | "archetype_everywhere", args) if self.rogue => {
                use op::everywhere as ev;
                let usage = format!("`{f}` takes whose monsters and what they are (a constant, `declared()`, `declared_second()`, `chosen()` or `every`): attribute_everywhere($user, LIGHT), attribute_everywhere($user, LIGHT, except = extra_deck | banished)");
                let (whose, what, main) = match args {
                    [w, v] => (w, v, 0),
                    [w, v, Expr { kind: ExprKind::Named(k, x), .. }] if k == "except" && matches!(&x.kind, ExprKind::Binary(BinOp::Or, a, b) if a.kind == ExprKind::Ident("extra_deck".into()) && b.kind == ExprKind::Ident("banished".into())) => (w, v, 1),
                    _ => return self.err(&e.pos, usage),
                };
                let Some(who) = who_mask(whose) else { return self.err(&e.pos, usage) };
                let kind = match f.as_str() {
                    "race_everywhere" => ev::RACE,
                    "attribute_everywhere" => ev::ATTRIBUTE,
                    _ => ev::ARCHETYPE,
                };
                let what = match &what.kind {
                    ExprKind::Call(d, a) if d == "chosen" && a.is_empty() && kind != ev::ATTRIBUTE => ev::CHOSEN,
                    _ if kind == ev::ARCHETYPE => return self.err(&what.pos, "`archetype_everywhere` takes `chosen()`"),
                    ExprKind::Call(d, a) if d == "declared" && a.is_empty() => ev::DECLARED,
                    ExprKind::Call(d, a) if d == "declared_second" && a.is_empty() => ev::DECLARED_SECOND,
                    ExprKind::Ident(x) if x == "every" => ev::EVERY,
                    ExprKind::Ident(x) => {
                        let list: &[&str] = if kind == ev::RACE { &crate::effects::RACES } else { &crate::effects::ATTRIBUTES };
                        match list.iter().position(|y| y.eq_ignore_ascii_case(&x.replace('_', "-")) || y.eq_ignore_ascii_case(&x.replace('_', " "))) {
                            Some(i) => i as i32,
                            None => return self.err(&what.pos, usage),
                        }
                    }
                    _ => return self.err(&what.pos, usage),
                };
                Ok((op::continuous::EVERYWHERE, who, kind, what, main))
            }
            // DNA Surgery.
            ("race_becomes", [Expr { kind: ExprKind::Call(d, a), .. }]) if d == "declared" && a.is_empty() => Ok((op::continuous::RACE_DECLARED, 0, 0, 0, 0)),
            // Parasite Paracide: a Type constant.
            ("race_becomes", [Expr { kind: ExprKind::Ident(r), pos }]) => match crate::effects::RACES.iter().position(|x| x.eq_ignore_ascii_case(&r.replace('_', "-")) || x.eq_ignore_ascii_case(&r.replace('_', " "))) {
                Some(i) => Ok((op::continuous::RACE_SIDE, 0, 0, i as i32, 0)),
                None => self.err(pos, "a Type, like INSECT"),
            },
            ("race_becomes", _) => self.err(&e.pos, "`race_becomes` takes `declared()` (all face-up monsters) or a Type (its controller's: race_becomes(INSECT))"),
            // Megamorph.
            ("megamorph", [Expr { kind: ExprKind::Ident(t), .. }]) if attached(t) => Ok((op::continuous::LP_SCALED_ATK, 0, 0, 0, 0)),
            // Skull Invitation.
            ("grave_damage", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::GRAVE_DAMAGE, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the damage for each card, like 300"),
            },
            // Fatal Abacus.
            ("monster_grave_damage", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::MONSTER_GRAVE_DAMAGE, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the damage for each monster, like 500"),
            },
            // Curse of Darkness.
            ("trap_activation_damage", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::TRAP_ACTIVATION_DAMAGE, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the damage each Trap Card's player takes, like 1000"),
            },
            ("spell_activation_damage", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::SPELL_ACTIVATION_DAMAGE, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the damage for each Spell Card, like 1000"),
            },
            // DNA Transplant.
            ("all_attributes_become", [Expr { kind: ExprKind::Call(d, a), .. }]) if d == "declared" && a.is_empty() => Ok((op::continuous::ALL_ATTRIBUTES_DECLARED, 0, 0, 0, 0)),
            ("all_attributes_become", _) => self.err(&e.pos, "`all_attributes_become` takes `declared()`"),
            // Relinquished.
            ("battle_substitute", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "equipped_monster" => Ok((op::continuous::BATTLE_SUBSTITUTE, 0, 0, 0, 0)),
            ("reflect_battle_damage", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::REFLECT_BATTLE_DAMAGE, 0, 0, 0, 0)),
            // The Eye of Truth, Ceremonial Bell; Respect Play's turn player.
            ("reveal_hand", [Expr { kind: ExprKind::Call(t, a), .. }]) if t == "turn_player" && a.is_empty() => Ok((op::continuous::REVEAL_HAND_TURN, 0, 0, 0, 0)),
            ("reveal_hand", [who]) if who_mask(who).is_some() => Ok((op::continuous::REVEAL_HAND, who_mask(who).expect("checked"), 0, 0, 0)),
            ("reveal_hand", _) => self.err(&e.pos, "`reveal_hand` takes whose hands: reveal_hand($opp), reveal_hand($user | $opp), reveal_hand(turn_player())"),
            ("banish_instead", []) => Ok((op::continuous::BANISH_INSTEAD, 0, 0, 0, 0)),
            // Mask of Restrict.
            ("no_tributes", []) => Ok((op::continuous::NO_TRIBUTES, 0, 0, 0, 0)),
            ("no_special_summons", []) => Ok((op::continuous::NO_SPECIAL_SUMMONS, 0, 0, 0, 0)),
            ("no_summons", []) => Ok((op::continuous::NO_SUMMONS, 0, 0, 0, 0)),
            ("no_direct_attack", [Expr { kind: ExprKind::Ident(t), .. }]) if t == "this" => Ok((op::continuous::NO_DIRECT_ATTACK, 0, 0, 0, 0)),
            ("no_direct_attack", _) => self.err(&e.pos, "`no_direct_attack` takes `this`: no_direct_attack(this)"),
            ("one_attacker", []) => Ok((op::continuous::ONE_ATTACKER, 0, 0, 0, 0)),
            ("summon_without_tributes_alone", []) => Ok((op::continuous::NO_TRIBUTE_ALONE, 0, 0, 0, 0)),
            ("summon_without_tributes", []) => Ok((op::continuous::NO_TRIBUTE_SUMMON, 0, 0, 0, 0)),
            ("no_extra_deck_summons", []) => Ok((op::continuous::NO_EXTRA_DECK_SUMMONS, 0, 0, 0, 0)),
            ("indestructible_once_per_turn", []) => Ok((op::continuous::INDESTRUCTIBLE_ONCE_PER_TURN, 0, 0, 0, 0)),
            ("gemini", []) => Ok((op::continuous::GEMINI, 0, 0, 0, 0)),
            ("judges_opponent_effects", []) => Ok((op::continuous::JUDGES_OPPONENT_EFFECTS, 0, 0, 0, 0)),
            ("after_coin_effects", []) => Ok((op::continuous::AFTER_COIN_EFFECTS, 0, 0, 0, 0)),
            ("calls_one_coin_monster_effects", []) => Ok((op::continuous::CALLS_ONE_COIN_MONSTER_EFFECTS, 0, 0, 0, 0)),
            ("sets_destroyed_trap_monsters", []) => Ok((op::continuous::SETS_DESTROYED_TRAP_MONSTERS, 0, 0, 0, 0)),
            ("borrows_graveyard_trap", []) => Ok((op::continuous::BORROWS_GRAVEYARD_TRAP, 0, 0, 0, 0)),
            // Fusilier Dragon, Behemoth the King of All Animals.
            ("fewer_tributes", [Expr { kind: ExprKind::Int(n), .. }]) if (0..=2).contains(n) => Ok((op::continuous::FEWER_TRIBUTES, 0, 0, *n as i32, 0)),
            ("fewer_tributes", [Expr { kind: ExprKind::Int(n), .. }, Expr { kind: ExprKind::Named(k, v), .. }]) if (0..=2).contains(n) && k == "original_atk" => match &v.kind {
                ExprKind::Int(a) if *a > 0 => Ok((op::continuous::FEWER_TRIBUTES, 0, 0, *n as i32, *a as i32)),
                _ => self.err(&v.pos, "the original ATK it gets, like 2000"),
            },
            ("fewer_tributes", _) => self.err(&e.pos, "`fewer_tributes` takes the Tributes and maybe the original ATK: fewer_tributes(0) halves its original ATK and DEF, fewer_tributes(1, original_atk = 2000)"),
            ("no_grave_banish", [who]) if who_mask(who).is_some() => Ok((op::continuous::NO_GRAVE_BANISH, who_mask(who).expect("checked"), 0, 0, 0)),
            ("no_grave_banish", _) => self.err(&e.pos, "`no_grave_banish` takes whose: no_grave_banish($opp)"),
            // Infinite Cards.
            ("no_hand_limit", []) => Ok((op::continuous::NO_HAND_LIMIT, 0, 0, 0, 0)),
            // Enervating Mist.
            ("opponent_hand_limit", [n]) => match &n.kind {
                ExprKind::Int(n) if *n >= 0 => Ok((op::continuous::OPPONENT_HAND_LIMIT, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the opponent's hand size limit, like 5"),
            },
            // Fire Princess.
            ("gain_damage", [n]) => match &n.kind {
                ExprKind::Int(n) if *n > 0 => Ok((op::continuous::GAIN_DAMAGE, 0, 0, *n as i32, 0)),
                _ => self.err(&n.pos, "the damage each time its controller gains LP, like 500"),
            },
            // Scroll of Bewitchment.
            ("attribute_becomes", [Expr { kind: ExprKind::Call(d, a), .. }]) if d == "declared" && a.is_empty() => Ok((op::continuous::ATTRIBUTE_DECLARED, 0, 0, 0, 0)),
            ("attribute_becomes", _) => self.err(&e.pos, "`attribute_becomes` takes `declared()` (the equipped monster is the Attribute this card declared)"),
            // Jam Breeding Machine.
            ("no_summons_except", [Expr { kind: ExprKind::Ident(t), pos }]) => {
                let code = self.idents.code(t).map_or_else(|m| self.err(pos, m), Ok)?;
                Ok((op::continuous::SUMMONS_ONLY, 0, 0, code as i32, 0))
            }
            ("no_summons_except", _) => self.err(&e.pos, "`no_summons_except` takes the one card its controller may summon: no_summons_except(slime_token)"),
            _ => self.err(&e.pos, format!("unknown lasting effect `{f}` (there are `cannot_attack`, `boost`, `lock_position`, `direct_attack`, `attack_cost`, `piercing`, `attacks`, `negate`, `cannot_activate`, `cannot_set`, `set_spells_first`, `banish_instead`, `reveal_hand`, `cannot_change_position`, `battle_substitute`, `reflect_battle_damage`, `unaffected_by_spells`, `cannot_be_attacked`, `race_becomes`, `megamorph`, `grave_damage`, `halve_def_against`, `win`)")),
        }
    }

    /// `attribute == A | attribute == B` → their bits (`effects::ATTRIBUTES`
    /// order); `None` if `e` isn't about Attributes.
    fn attributes(&self, e: &Expr) -> Result<Option<i32>, Error> {
        match &e.kind {
            ExprKind::Binary(BinOp::Or, a, b) => match (self.attributes(a)?, self.attributes(b)?) {
                (Some(x), Some(y)) => Ok(Some(x | y)),
                (None, None) => Ok(None),
                _ => self.err(&e.pos, "Attributes or Types, not both: attribute == LIGHT | attribute == DARK"),
            },
            ExprKind::Binary(BinOp::Eq, a, b) if matches!(&a.kind, ExprKind::Ident(n) if n == "attribute") => match &b.kind {
                ExprKind::Ident(r) => match crate::effects::ATTRIBUTES.iter().position(|x| x.eq_ignore_ascii_case(r)) {
                    Some(i) => Ok(Some(1 << i)),
                    None => self.err(&b.pos, "an Attribute, like `LIGHT` or `DARK`"),
                },
                _ => self.err(&b.pos, "an Attribute, like `LIGHT` or `DARK`"),
            },
            _ => Ok(None),
        }
    }

    /// `race == A | race == B` → their bits (`effects::RACES` order).
    fn races(&self, e: &Expr) -> Result<i32, Error> {
        match &e.kind {
            ExprKind::Binary(BinOp::Or, a, b) => Ok(self.races(a)? | self.races(b)?),
            ExprKind::Binary(BinOp::Eq, a, b) if matches!(&a.kind, ExprKind::Ident(n) if n == "race") => match &b.kind {
                ExprKind::Ident(r) if constant(r).is_some() && r.chars().all(|c| c.is_ascii_uppercase() || c == '_') && !matches!(r.as_str(), "NORMAL" | "SPECIAL" | "FLIP" | "TRIBUTE" | "RITUAL" | "FUSION") && !crate::effects::ATTRIBUTES.iter().any(|a| a.eq_ignore_ascii_case(r)) => {
                    Ok(1 << constant(r).expect("a race"))
                }
                _ => self.err(&b.pos, "a race, like `INSECT` or `BEAST_WARRIOR`"),
            },
            _ => self.err(&e.pos, "races joined with `|`: race == INSECT | race == BEAST"),
        }
    }

    /// `when(summoned($opp, NORMAL | FLIP))` → the trigger header.
    fn trigger(&mut self, at: &Expr, args: &[Expr]) -> Result<(), Error> {
        let start = self.out.len();
        self.trigger_header(at, args)?;
        // A sigil isn't on the field: nothing happens to it.
        let mut pos = start;
        if self.rogue && let Ok(i) = super::load::decode(&self.out, &mut pos) {
            let (ev, who) = (i.args[0].int() as u16, i.args[1].int());
            if who == 0 || !op::SIGIL_EVENTS.contains(&ev) && ev != op::event::NORMAL_DRAW {
                return self.err(&at.pos, "a sigil or curse can't answer that: the events for it are listed in YGOSCRIPT.md, section 9b, always by whose (`drew($opp)`, never `this`)");
            }
        }
        Ok(())
    }

    fn header(&mut self, event: u16, who: u16, kinds: u16) -> Result<(), Error> {
        self.op(Op::Trigger);
        put_smart(&mut self.out, event);
        put_smart(&mut self.out, who);
        put_smart(&mut self.out, kinds);
        Ok(())
    }

    /// The events only a sigil or curse answers: `None` for another.
    fn sigil_trigger(&mut self, ev: &Expr, name: &str, args: &[Expr]) -> Result<Option<()>, Error> {
        let whose = args.first().and_then(who_mask);
        let named = |i: usize, n: &str| match args.get(i).map(|a| &a.kind) {
            Some(ExprKind::Named(k, v)) if k == n => Some(&**v),
            _ => None,
        };
        let word = |v: &Expr| match &v.kind {
            ExprKind::Ident(w) => Some(w.clone()),
            ExprKind::Var(w) => Some(format!("${w}")),
            _ => None,
        };
        let (event, who, kinds) = match (name, args.len()) {
            ("destroys_by_battle", 1) => match &args[0].kind {
                ExprKind::Field(p, z) if z == "monster_zone" => (op::event::BATTLE_DESTROYING, who_mask(p), 0),
                _ => return Ok(None),
            },
            ("duel_start", 0) => (op::event::DUEL_START, Some(op::who::USER), 0),
            ("normal_draw", 1) if whose == Some(op::who::USER) => (op::event::NORMAL_DRAW, whose, 0),
            ("monster_left_field", 1) => (op::event::MONSTER_LEFT_FIELD, whose, 0),
            ("equip_spells_lost", 1) => (op::event::EQUIPS_LOST, whose, 0),
            ("equip_spells_lost", 2) => match named(1, "by").and_then(word).as_deref() {
                Some("destroyed") => (op::event::EQUIPS_LOST, whose, 1),
                _ => return self.err(&ev.pos, "whose monster, and `by = destroyed` if only when it was destroyed: equip_spells_lost($user, by = destroyed)"),
            },
            ("lp_paid", 1) => (op::event::LP_PAID, whose, 0),
            ("spell_counters_removed", 1) => (op::event::SPELL_COUNTERS_REMOVED, whose, 0),
            ("spell_counters_left_field", 1) => (op::event::COUNTERS_LEFT_FIELD, whose, 0),
            ("finished_attack", 1) => (op::event::FINISHED_ATTACK, whose, 0),
            ("battles", 1) => (op::event::BATTLES, whose, 0),
            ("inflicted_damage", 1) => (op::event::INFLICTED_DAMAGE, whose, 0),
            ("destroyed_or_tributed", 1) => (op::event::DESTROYED_OR_TRIBUTED, whose, 0),
            ("first_spell_activated", 1) => (op::event::FIRST_SPELL_ACTIVATED, whose, 0),
            ("first_spell_resolved", 1) => (op::event::FIRST_SPELL_RESOLVED, whose, 0),
            ("field_monster_sent_to_graveyard", 1) => (op::event::FIELD_MONSTER_TO_GRAVEYARD, whose, 0),
            ("equip_card_sent_to_graveyard", 1) => (op::event::EQUIP_CARD_TO_GRAVEYARD, whose, 0),
            ("banished_from_graveyard", 1) => (op::event::BANISHED_FROM_GRAVEYARD, whose, 0),
            ("banished_from_graveyard", 2) => match named(1, "by").and_then(word).as_deref() {
                Some("$user") if whose == Some(op::who::USER) => (op::event::BANISHED_FROM_GRAVEYARD, whose, 1),
                _ => return self.err(&ev.pos, "whose GY, and `by = $user` for cards you banish from yours: banished_from_graveyard($user, by = $user)"),
            },
            ("rider_dismounted", 1) => (op::event::RIDER_DISMOUNTED, whose, 0),
            ("normal_spell_resolved", 1) => (op::event::NORMAL_SPELL_RESOLVED, whose, 0),
            ("spell_lost_its_dragon", 1) => (op::event::SPELL_LOST_ITS_DRAGON, whose, 0),
            ("monster_burnt", 1) => (op::event::MONSTER_BURNT, whose, 0),
            ("monster_burnt", 2) => match named(1, "by").and_then(word).as_deref() {
                Some("group") => (op::event::MONSTER_BURNT, whose, 1),
                _ => return self.err(&ev.pos, "whose monster or group, and `by = group` for a group's effects only: monster_burnt($user, by = group)"),
            },
            ("destroyed_by_group_effect", 1) => (op::event::DESTROYED_BY_GROUP, whose, 0),
            ("monster_flipped", 1) => (op::event::TURNED_FACE_UP, whose, 0),
            ("rolled_die", 1) => (op::event::ROLLED_DIE, whose, 0),
            ("lp_lost", 1) => (op::event::LP_LOST, whose, 0),
            ("lp_cost_prevented", 1) => (op::event::LP_COST_PREVENTED, whose, 0),
            // 1: the other player's effect; 2: not one of a sigil with this
            // condition.
            ("took_effect_damage", 2 | 3) => {
                let echoes = args.len() == 3 && named(2, "except").and_then(word).as_deref() == Some("echoes");
                if whose != Some(op::who::OPP) || named(1, "by").and_then(word).as_deref() != Some("$user") || args.len() == 3 && !echoes {
                    return self.err(&ev.pos, "damage you inflict: took_effect_damage($opp, by = $user), with `except = echoes` to leave out a sigil's with this same condition");
                }
                (op::event::EFFECT_DAMAGE, whose, if echoes { 3 } else { 1 })
            }
            ("lp_gained", 1) => (op::event::LP_GAINED, whose, 0),
            ("lp_gained", 2) => match named(1, "except").and_then(word).as_deref() {
                Some("echoes") => (op::event::LP_GAINED, whose, 1),
                _ => return self.err(&ev.pos, "`lp_gained` takes whose, and `except = echoes` to leave out LP from a sigil with this same condition: lp_gained($user, except = echoes)"),
            },
            ("monster_destroyed", 1) => (op::event::MONSTER_DESTROYED, whose, 3),
            ("monster_destroyed", 2) => match named(1, "by").and_then(word).as_deref() {
                Some("battle") => (op::event::MONSTER_DESTROYED, whose, 1),
                Some("effect") => (op::event::MONSTER_DESTROYED, whose, 2),
                // By battle, or by its controller's opponent's effect.
                Some("$user") if whose == Some(op::who::OPP) => (op::event::MONSTER_DESTROYED, whose, 1 | 4),
                _ => return self.err(&ev.pos, "`monster_destroyed` takes whose monster, and `by = battle` or `by = effect`: monster_destroyed($user, by = battle)"),
            },
            ("monster_destroyed", 3) => match (named(1, "by").and_then(word).as_deref(), named(2, "together").and_then(word).as_deref()) {
                (Some("effect"), Some("true")) => (op::event::MONSTER_DESTROYED, whose, 2 | op::event::TOGETHER),
                // 4: by its controller's opponent's effect.
                (Some("$user"), Some("true")) if whose == Some(op::who::OPP) => (op::event::MONSTER_DESTROYED, whose, 4 | op::event::TOGETHER),
                _ => return self.err(&ev.pos, "once for monsters destroyed together: monster_destroyed($user, by = effect, together = true)"),
            },
            ("destroyed_to_graveyard", 2) if named(1, "together").and_then(word).as_deref() == Some("true") => (op::event::DESTROYED_TO_GRAVEYARD, whose, op::event::TOGETHER),
            // 2: by an effect of the opponent's card.
            ("sent_to_graveyard", 2) if whose.is_some() && named(1, "by").is_some() => match named(1, "by").and_then(word).as_deref() {
                Some("$opp") => (op::event::TO_GRAVEYARD, whose, 2),
                _ => return self.err(&ev.pos, "by the opponent's card effect: sent_to_graveyard($user, by = $opp)"),
            },
            _ => return Ok(None),
        };
        let Some(who) = who else { return self.err(&ev.pos, format!("`{name}` takes whose: `$user`, `$opp` or `$user | $opp`")) };
        if !self.rogue {
            return self.err(&ev.pos, format!("only a sigil or curse can use `{name}` like this"));
        }
        self.header(event, who, kinds)?;
        Ok(Some(()))
    }

    fn trigger_header(&mut self, at: &Expr, args: &[Expr]) -> Result<(), Error> {
        let [ev] = args else { return self.err(&at.pos, "`when` takes one event") };
        let ExprKind::Call(name, ev_args) = &ev.kind else { return self.err(&ev.pos, "expected an event, like `summoned(...)`") };
        if self.sigil_trigger(ev, name, ev_args)?.is_some() {
            return Ok(());
        }
        match name.as_str() {
            "summoned" => {
                let [who, kinds] = ev_args.as_slice() else {
                    return self.err(&ev.pos, "`summoned` takes whose summon (or `this`) and which kinds: summoned($opp, NORMAL | FLIP)");
                };
                // 0: this card's own summon (Senju of the Thousand Hands).
                let who = match &who.kind {
                    ExprKind::Ident(t) if t == "this" => 0,
                    _ => match who_mask(who) {
                        Some(w) => w,
                        None => return self.err(&who.pos, "expected `this`, `$user`, `$opp` or `$user | $opp`"),
                    },
                };
                let kinds = self.const_int(kinds)?;
                if !self.rogue && kinds as u16 & (op::summon::RITUAL | op::summon::FUSION) != 0 {
                    return self.err(&ev.pos, "only a sigil or curse can use `RITUAL` and `FUSION`");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::SUMMONED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, kinds as u16);
                Ok(())
            }
            // The monster an equip card equips battled (Sword of Dragon's
            // Soul).
            "destroys_by_battle" if matches!(ev_args.as_slice(), [Expr { kind: ExprKind::Ident(t), .. }] if t == "equipped") => {
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::EQUIPPED_DESTROYS);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "battle_damage" if matches!(ev_args.first(), Some(Expr { kind: ExprKind::Ident(t), .. }) if t == "equipped") => {
                if ev_args.len() != 2 || who_mask(&ev_args[1]) != Some(op::who::OPP) {
                    return self.err(&ev.pos, "`battle_damage(equipped, $opp)`: the opponent of the monster's controller");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::EQUIPPED_DAMAGE);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "took_effect_damage" | "monsters_sent_to_graveyard" | "monsters_left_field" | "trap_monster_battled" => {
                let who = match ev_args.as_slice() {
                    [w] => who_mask(w),
                    _ => None,
                };
                let Some(who) = who else { return self.err(&ev.pos, format!("`{name}` takes whose: {name}($opp)")) };
                self.op(Op::Trigger);
                put_smart(
                    &mut self.out,
                    match name.as_str() {
                        "took_effect_damage" => op::event::EFFECT_DAMAGE,
                        "monsters_left_field" => op::event::MONSTERS_LEFT_FIELD,
                        "trap_monster_battled" => op::event::TRAP_MONSTER_BATTLED,
                        _ => op::event::MONSTERS_TO_GRAVEYARD,
                    },
                );
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Spirit of the Pot of Greed: either player's.
            "spell_resolved" => {
                if ev_args.len() != 1 || who_mask(&ev_args[0]) != Some(3) {
                    return self.err(&ev.pos, "`spell_resolved` takes both players: when(spell_resolved($user | $opp))");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::SPELL_RESOLVED);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "cards_banished" => {
                if !ev_args.is_empty() {
                    return self.err(&ev.pos, "`cards_banished` takes nothing: when(cards_banished())");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::CARDS_BANISHED);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Granadora; Desrook Archfiend, Pandemonium.
            "destroyed_to_graveyard" => {
                let usage = "`destroyed_to_graveyard` takes `this`, or whose monster and `by = effect` (not by battle): destroyed_to_graveyard($user, by = effect)";
                let who = match ev_args.first().map(|w| &w.kind) {
                    // `this`, or `this, by = effect`: on the field, not by battle (Mecha-Dog Marron).
                    Some(ExprKind::Ident(t)) if t == "this" && ev_args.len() <= 2 => 0,
                    Some(_) => who_mask(&ev_args[0]).map_or_else(|| self.err(&ev.pos, usage), Ok)?,
                    None => return self.err(&ev.pos, usage),
                };
                let by_effect = match ev_args.get(1).map(|b| &b.kind) {
                    None => 0,
                    Some(ExprKind::Named(n, v)) if n == "by" && matches!(&v.kind, ExprKind::Ident(x) if x == "effect") => 1,
                    Some(_) => return self.err(&ev.pos, usage),
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DESTROYED_TO_GRAVEYARD);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, by_effect);
                Ok(())
            }
            "any_battle_damage" => {
                if !matches!(ev_args.as_slice(), [w] if who_mask(w) == Some(op::who::USER | op::who::OPP)) {
                    return self.err(&ev.pos, "`any_battle_damage` takes both players: when(any_battle_damage($user | $opp))");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::ANY_PLAYER_BATTLE_DAMAGE);
                put_smart(&mut self.out, op::who::USER | op::who::OPP);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "battled" if matches!(ev_args.as_slice(), [Expr { kind: ExprKind::Ident(t), .. }] if t == "equipped") => {
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::BATTLED);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 1);
                Ok(())
            }
            // The only monster a battle destroyed, whose (Time Machine).
            "destroyed_by_battle" if ev_args.first().is_some_and(|w| who_mask(w).is_some()) => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, "`destroyed_by_battle` takes `this`, or whose monster: destroyed_by_battle($user | $opp)") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DESTROYED_BY_BATTLE);
                put_smart(&mut self.out, who_mask(who).expect("checked"));
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "flipped" | "attacked" | "attacked_face_down" | "attacked_monster" | "battled" | "destroyed_by_battle" | "equipped_destroyed_by_battle" | "equipped_destroyed" | "destroys_by_battle" | "damage_step_end" | "tributed_for_summon" | "normal_draw" | "damage_calculation" | "turned_face_up" | "defeats" | "attacks_face_down" | "destroyed_while_set" | "damage_step_end_flipped" | "returned_to_deck" | "left_field" | "destroyed_while_equipped" | "equipped_returned_to_hand" | "banished" | "spell_counted" | "damage_step_end_attacked" | "damage_step_end_battled" | "attacks_defense_position" | "attacks_face_up_defense" | "becomes_face_up" => {
                if !matches!(ev_args.as_slice(), [Expr { kind: ExprKind::Ident(t), .. }] if t == "this") {
                    return self.err(&ev.pos, format!("`{name}` takes `this`: when({name}(this))"));
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, match name.as_str() {
                    "flipped" => op::event::FLIPPED,
                    "attacked" => op::event::ATTACKED,
                    "attacked_face_down" => op::event::ATTACKED_FACE_DOWN,
                    "destroys_by_battle" => op::event::BATTLE_DESTROYING,
                    "attacked_monster" => op::event::ATTACKED_MONSTER,
                    "battled" => op::event::BATTLED,
                    "damage_step_end" => op::event::DAMAGE_STEP_END,
                    "tributed_for_summon" => op::event::TRIBUTED_FOR_SUMMON,
                    "normal_draw" => op::event::NORMAL_DRAW,
                    "damage_calculation" => op::event::DAMAGE_CALCULATION,
                    "turned_face_up" => op::event::TURNED_FACE_UP,
                    "defeats" => op::event::DEFEATS,
                    "attacks_face_down" => op::event::ATTACKS_FACE_DOWN,
                    "destroyed_while_set" => op::event::DESTROYED_WHILE_SET,
                    "damage_step_end_flipped" => op::event::DAMAGE_STEP_END_FLIPPED,
                    "damage_step_end_battled" => op::event::DAMAGE_STEP_END_BATTLED,
                    "attacks_defense_position" => op::event::ATTACKS_DEFENSE,
                    "attacks_face_up_defense" => op::event::ATTACKS_FACE_UP_DEFENSE,
                    "becomes_face_up" => op::event::BECOMES_FACE_UP,
                    "returned_to_deck" => op::event::RETURNED_TO_DECK,
                    "left_field" => op::event::LEFT_FIELD,
                    "destroyed_while_equipped" => op::event::DESTROYED_WHILE_EQUIPPED,
                    "equipped_returned_to_hand" => op::event::EQUIPPED_RETURNED,
                    "banished" => op::event::BANISHED_SELF,
                    "equipped_destroyed_by_battle" => op::event::EQUIPPED_DIED_BY_BATTLE,
                    "equipped_destroyed" => op::event::EQUIPPED_DIED,
                    "spell_counted" => op::event::SPELL_COUNTED,
                    "damage_step_end_attacked" => op::event::DAMAGE_STEP_END_ATTACKED,
                    _ => op::event::DESTROYED_BY_BATTLE,
                });
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "position_changed" => {
                let usage = "`position_changed` takes `this` and the position it changed to: position_changed(this, to = defense)";
                let [this, to] = ev_args.as_slice() else { return self.err(&ev.pos, usage) };
                if !matches!(&this.kind, ExprKind::Ident(t) if t == "this") {
                    return self.err(&this.pos, usage);
                }
                let to = match &to.kind {
                    ExprKind::Named(n, v) if n == "to" => match &v.kind {
                        ExprKind::Ident(p) if p == "attack" => op::position::ATTACK,
                        ExprKind::Ident(p) if p == "defense" => op::position::DEFENSE,
                        _ => return self.err(&v.pos, "`to = attack` or `to = defense`"),
                    },
                    _ => return self.err(&to.pos, usage),
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::POSITION_CHANGED);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, to);
                Ok(())
            }
            "battle_damage" => {
                let usage = "`battle_damage` takes `this` (or `$user.monster_zone`: any monster you control) and whose LP: battle_damage(this, $opp)";
                let [by, who] = ev_args.as_slice() else { return self.err(&ev.pos, usage) };
                // 1: any monster its controller controls (Robbin' Goblin).
                let any = match &by.kind {
                    ExprKind::Ident(t) if t == "this" => 0,
                    ExprKind::Field(p, z) if z == "monster_zone" && who_mask(p) == Some(op::who::USER) => 1,
                    _ => return self.err(&by.pos, usage),
                };
                let Some(who) = who_mask(who).filter(|&w| w == op::who::OPP) else {
                    return self.err(&who.pos, "battle damage to `$opp` for now");
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::BATTLE_DAMAGE);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, any);
                Ok(())
            }
            "attack_declared" => {
                let [who] = ev_args.as_slice() else {
                    return self.err(&ev.pos, "`attack_declared` takes whose attack: attack_declared($opp), or attack_declared(this)");
                };
                // 0: this monster declared it (Jirai Gumo).
                let who = match &who.kind {
                    ExprKind::Ident(t) if t == "this" => 0,
                    // 3: either player's (Attack Guidance Armor, sigils).
                    _ => match who_mask(who).filter(|&w| w == op::who::OPP || w == op::who::USER | op::who::OPP || self.rogue) {
                        Some(w) => w,
                        None => return self.err(&who.pos, "an attack by `$opp`, `$user | $opp` or by `this` for now"),
                    },
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::ATTACK_DECLARED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "activated" => {
                let [who] = ev_args.as_slice() else {
                    return self.err(&ev.pos, "`activated` takes whose activation: activated($opp)");
                };
                let Some(who) = who_mask(who) else {
                    return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`");
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::ACTIVATED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Any player's: a summon under way (Solemn Judgment), a Spell or
            // Trap Card's activation (Magic Jammer).
            "would_be_summoned" | "card_activated" => {
                let [who] = ev_args.as_slice() else {
                    return self.err(&ev.pos, format!("`{name}` takes whose: {name}($user | $opp)"));
                };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, if name == "card_activated" { op::event::CARD_ACTIVATED } else { op::event::WOULD_BE_SUMMONED });
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // A card into a player's GY (Michizure): `sent_to_graveyard($user,
            // from = field)`.
            "sent_to_graveyard" if ev_args.first().is_some_and(|w| who_mask(w).is_some()) => {
                let usage = "`sent_to_graveyard` takes whose GY, and where from if only the field: sent_to_graveyard($user, from = field)";
                let who = who_mask(&ev_args[0]).expect("checked");
                let field = match &ev_args[1..] {
                    [] => 0,
                    [Expr { kind: ExprKind::Named(n, from), .. }] if n == "from" && matches!(&from.kind, ExprKind::Ident(f) if f == "field") => 1,
                    _ => return self.err(&ev.pos, usage),
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::TO_GRAVEYARD);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, field);
                Ok(())
            }
            // Whose damage (Numinous Healer), Set monster (Shadow of Eyes) or
            // draw (Solemn Wishes).
            // Appropriate: `drew($opp, outside = draw_phase)`.
            // Drop Off: `drew($opp, normal = true)`, the card drawn the
            // event's card.
            "drew" if ev_args.len() == 2 => {
                let usage = "`drew` takes whose draw, and `outside = draw_phase` or `normal = true`: drew($opp, outside = draw_phase)";
                let [who, Expr { kind: ExprKind::Named(n, v), .. }] = ev_args.as_slice() else { return self.err(&ev.pos, usage) };
                let k = match (n.as_str(), &v.kind) {
                    ("outside", ExprKind::Ident(p)) if p == "draw_phase" => 1,
                    ("normal", ExprKind::Ident(p)) if p == "true" => 2,
                    _ => return self.err(&ev.pos, usage),
                };
                let Some(who) = who_mask(who) else { return self.err(&ev.pos, usage) };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DREW);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, k);
                Ok(())
            }
            // Watapon.
            "added_from_deck" => {
                let [Expr { kind: ExprKind::Ident(t), .. }] = ev_args.as_slice() else { return self.err(&ev.pos, "`added_from_deck` takes `this`: added_from_deck(this)") };
                if t != "this" {
                    return self.err(&ev.pos, "`added_from_deck` takes `this`: added_from_deck(this)");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::ADDED_FROM_DECK);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Parasite Paracide.
            "drawn" => {
                let [Expr { kind: ExprKind::Ident(t), .. }] = ev_args.as_slice() else { return self.err(&ev.pos, "`drawn` takes `this`: drawn(this)") };
                if t != "this" {
                    return self.err(&ev.pos, "`drawn` takes `this`: drawn(this)");
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DRAWN);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Forced Requisition.
            "discarded_from_hand" => {
                let usage = "`discarded_from_hand` takes whose, and by whose card effect: discarded_from_hand($user), discarded_from_hand($user, by = $opp)";
                let (who, by) = match ev_args.as_slice() {
                    [who] => (who, 0),
                    [who, Expr { kind: ExprKind::Named(n, by), .. }] => match who_mask(by).filter(|_| n == "by") {
                        Some(by) => (who, by),
                        None => return self.err(&ev.pos, usage),
                    },
                    _ => return self.err(&ev.pos, usage),
                };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::HAND_DISCARD);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, by);
                Ok(())
            }
            // Morale Boost: `equip_card_equipped($user)`,
            // `equip_card_left_field($opp)`.
            "equip_card_equipped" | "equip_card_left_field" => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, format!("`{name}` takes whose Equip Cards: {name}($user)")) };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, if name == "equip_card_equipped" { op::event::EQUIP_CARD_EQUIPPED } else { op::event::EQUIP_CARD_LEFT });
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Spring of Rebirth: `monster_returned_to_hand($user | $opp)`.
            "monster_returned_to_hand" => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, "`monster_returned_to_hand` takes whose monsters (their owner): monster_returned_to_hand($user | $opp)") };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::MONSTER_RETURNED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // Major Riot: `returned_to_hand($user, by = $opp)`.
            "returned_to_hand" => {
                let usage = "`returned_to_hand` takes whose monster and by whose effect: returned_to_hand($user, by = $opp)";
                let [who, Expr { kind: ExprKind::Named(n, by), .. }] = ev_args.as_slice() else { return self.err(&ev.pos, usage) };
                let (Some(who), Some(by)) = (who_mask(who), who_mask(by).filter(|_| n == "by")) else { return self.err(&ev.pos, usage) };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::RETURNED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, by);
                Ok(())
            }
            "direct_damage" => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, "`direct_damage` takes whose: direct_damage($opp)") };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DIRECT_DAMAGE);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "counter_negated" => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, "`counter_negated` takes whose Counter Trap: counter_negated($user)") };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::COUNTER_NEGATED);
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "took_damage" | "set" | "drew" | "summoned_from_graveyard" | "monster_to_defense" => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, format!("`{name}` takes whose: {name}($user)")) };
                let Some(who) = who_mask(who) else { return self.err(&who.pos, "expected `$user`, `$opp` or `$user | $opp`") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, match name.as_str() {
                    "took_damage" => op::event::TOOK_DAMAGE,
                    "set" => op::event::SET,
                    "summoned_from_graveyard" => op::event::SUMMONED_FROM_GRAVE,
                    "monster_to_defense" => op::event::MONSTER_TO_DEFENSE,
                    _ => op::event::DREW,
                });
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            // A card of whose destroyed by whose effect (Gust):
            // `destroyed($user, by = $opp)`; this card discarded by whose
            // effect (Electric Snake): `discarded(this, by = $opp)`.
            // This card destroyed, by battle or by an effect (Chimera the
            // Flying Mythical Beast): `destroyed(this)`.
            "destroyed" if matches!(ev_args.as_slice(), [Expr { kind: ExprKind::Ident(t), .. }] if t == "this") => {
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::DESTROYED);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "destroyed" | "discarded" => {
                let usage = if name == "destroyed" { "`destroyed` takes whose card and by whose effect: destroyed($user, by = $opp)" } else { "`discarded` takes `this` and by whose effect: discarded(this, by = $opp)" };
                let [what, Expr { kind: ExprKind::Named(n, by), .. }] = ev_args.as_slice() else { return self.err(&ev.pos, usage) };
                let Some(by) = who_mask(by).filter(|_| n == "by") else { return self.err(&ev.pos, usage) };
                let who = match (&what.kind, name.as_str()) {
                    (ExprKind::Ident(t), "discarded") if t == "this" => 0,
                    (_, "destroyed") => match who_mask(what) {
                        Some(w) => w,
                        None => return self.err(&what.pos, usage),
                    },
                    _ => return self.err(&what.pos, usage),
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, if name == "destroyed" { op::event::DESTROYED } else { op::event::DISCARDED });
                put_smart(&mut self.out, who);
                put_smart(&mut self.out, by);
                Ok(())
            }
            // A monster of whose was equipped (Armored Glass).
            "equipped" if ev_args.first().is_some_and(|w| who_mask(w).is_some()) => {
                let [who] = ev_args.as_slice() else { return self.err(&ev.pos, "`equipped` takes `this`, or whose monster: equipped($user | $opp)") };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::EQUIPPED);
                put_smart(&mut self.out, who_mask(who).expect("checked"));
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "control_changed" | "equipped" => {
                if !matches!(ev_args.as_slice(), [Expr { kind: ExprKind::Ident(t), .. }] if t == "this") {
                    return self.err(&ev.pos, format!("`{name}` takes `this`: when({name}(this))"));
                }
                self.op(Op::Trigger);
                put_smart(&mut self.out, if name == "equipped" { op::event::EQUIPPED } else { op::event::CONTROL_CHANGED });
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, 0);
                Ok(())
            }
            "sent_to_graveyard" => {
                let usage = "`sent_to_graveyard` takes `this`, and where from if only the field: sent_to_graveyard(this, from = field)";
                // 0: from the field (Sangan); 1: from anywhere (Sword of
                // Deep-Seated).
                let anywhere = match ev_args.as_slice() {
                    [Expr { kind: ExprKind::Ident(t), .. }] if t == "this" => 1,
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }]
                        if t == "this" && n == "from" && matches!(&from.kind, ExprKind::Ident(f) if f == "field") =>
                    {
                        0
                    }
                    // Night Assailant: from its owner's hand.
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }]
                        if t == "this" && n == "from" && matches!(&from.kind, ExprKind::Ident(f) if f == "hand") =>
                    {
                        6
                    }
                    // Makyura the Destructor: from a Monster Zone.
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }]
                        if t == "this" && n == "from" && matches!(&from.kind, ExprKind::Ident(f) if f == "monster_zone") =>
                    {
                        3
                    }
                    // Penguin Knight: from its owner's Deck, by an effect of
                    // the opponent's.
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }, Expr { kind: ExprKind::Named(b, by), .. }]
                        if t == "this"
                            && n == "from"
                            && matches!(&from.kind, ExprKind::Ident(f) if f == "deck")
                            && b == "by"
                            && matches!(&by.kind, ExprKind::Var(p) if p == "opp") =>
                    {
                        2
                    }
                    // Despair from the Dark: from its owner's hand or Deck,
                    // by an effect of the opponent's.
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }, Expr { kind: ExprKind::Named(b, by), .. }]
                        if t == "this"
                            && n == "from"
                            && matches!(&from.kind, ExprKind::Ident(f) if f == "hand_or_deck")
                            && b == "by"
                            && matches!(&by.kind, ExprKind::Var(p) if p == "opp") =>
                    {
                        4
                    }
                    // Elephant Statue of Blessing: from its owner's hand, by
                    // an effect of the opponent's.
                    [Expr { kind: ExprKind::Ident(t), .. }, Expr { kind: ExprKind::Named(n, from), .. }, Expr { kind: ExprKind::Named(b, by), .. }]
                        if t == "this"
                            && n == "from"
                            && matches!(&from.kind, ExprKind::Ident(f) if f == "hand")
                            && b == "by"
                            && matches!(&by.kind, ExprKind::Var(p) if p == "opp") =>
                    {
                        5
                    }
                    _ => return self.err(&ev.pos, usage),
                };
                self.op(Op::Trigger);
                put_smart(&mut self.out, op::event::SENT_TO_GRAVEYARD);
                put_smart(&mut self.out, 0);
                put_smart(&mut self.out, anywhere);
                Ok(())
            }
            _ => self.err(
                &ev.pos,
                format!("unknown event `{name}` (known: summoned, would_be_summoned, flipped, attacked, attacked_monster, battled, destroyed_by_battle, destroys_by_battle, battle_damage, attack_declared, activated, card_activated, sent_to_graveyard, took_damage, summoned_from_graveyard, destroyed, set, discarded, control_changed, drew, equipped, returned_to_hand, drawn, discarded_from_hand, position_changed, direct_damage, turned_face_up, defeats, attacks_face_down, destroyed_while_set, damage_step_end_flipped)"),
            ),
        }
    }

    /// `during(phase($user, standby_phase))` → the `during` header.
    fn during(&mut self, at: &Expr, args: &[Expr]) -> Result<(), Error> {
        let usage = "`during` takes a phase: during(phase($user, standby_phase)) or during(phase($opp, damage_calculation))";
        let [Expr { kind: ExprKind::Call(f, pargs), .. }] = args else { return self.err(&at.pos, usage) };
        let [who, step] = pargs.as_slice() else { return self.err(&at.pos, usage) };
        if f != "phase" {
            return self.err(&at.pos, usage);
        }
        // Either player's (Burning Land): `$user | $opp`.
        let Some(who) = who_mask(who) else {
            return self.err(&who.pos, "whose turn: `$user`, `$opp` or `$user | $opp`");
        };
        let ExprKind::Ident(name) = &step.kind else { return self.err(&step.pos, usage) };
        let Some(&(_, n)) = op::step::NAMES.iter().find(|(s, _)| s == name) else {
            let known: Vec<&str> = op::step::NAMES.iter().map(|(s, _)| *s).collect();
            return self.err(&step.pos, format!("unknown step `{name}` (known: {})", known.join(", ")));
        };
        if (n == op::step::BATTLE_PHASE_START || n == op::step::MAIN_PHASE_1_START) && !self.rogue {
            return self.err(&step.pos, format!("only a sigil or curse can use `{name}`"));
        }
        self.op(Op::During);
        put_smart(&mut self.out, n);
        put_smart(&mut self.out, who);
        Ok(())
    }

    /// A `summon_condition:` that isn't `special_only`: its
    /// `op::summon_rule` kind and number.
    fn summon_rule(&self, e: &Expr) -> Result<Option<(u16, u32)>, Error> {
        Ok(Some(match &e.kind {
            ExprKind::Ident(f) if f == "not_from_graveyard" => (op::summon_rule::NOT_FROM_GRAVEYARD, 0),
            ExprKind::Ident(f) if f == "no_normal_summon_while_controlling" => (op::summon_rule::NO_NORMAL_SUMMON_WITH_MONSTER, 0),
            ExprKind::Ident(f) if f == "materials_only" => (op::summon_rule::MATERIALS_ONLY, 0),
            ExprKind::Ident(f) if f == "no_special_summon" => (op::summon_rule::NO_SPECIAL_SUMMON, 0),
            ExprKind::Ident(f) if f == "no_summon_without_archfiend" => (op::summon_rule::NEEDS_ARCHFIEND, 0),
            ExprKind::Ident(f) if f == "no_revival" => (op::summon_rule::NO_REVIVAL, 0),
            ExprKind::Ident(f) if f == "set_only" => (op::summon_rule::SET_ONLY, 0),
            ExprKind::Ident(f) if f == "no_set" => (op::summon_rule::NO_SET, 0),
            ExprKind::Ident(f) if f == "unnegatable_summon" => (op::summon_rule::UNNEGATABLE_SUMMON, 0),
            ExprKind::Ident(f) if f == "no_answers_on_summon" => (op::summon_rule::NO_ANSWERS_ON_SUMMON, 0),
            ExprKind::Call(f, args) if f == "no_answers_on_summon" && matches!(args.as_slice(), [Expr { kind: ExprKind::Ident(o), .. }] if o == "own") => {
                (op::summon_rule::NO_ANSWERS_ON_SUMMON, 1)
            }
            // Victory Dragon.
            ExprKind::Call(f, args) if f == "must_tribute" => match args.as_slice() {
                [Expr { kind: ExprKind::Int(n), .. }, Expr { kind: ExprKind::Ident(r), .. }] if (1..=5).contains(n) && r == "monster" => {
                    (op::summon_rule::MUST_TRIBUTE, op::summon_rule::ANY_MONSTER | (*n as u32) << 8)
                }
                [Expr { kind: ExprKind::Int(n), .. }, Expr { kind: ExprKind::Ident(r), .. }] if (1..=5).contains(n) && constant(r).is_some() => {
                    (op::summon_rule::MUST_TRIBUTE, constant(r).unwrap_or(0) as u32 | (*n as u32) << 8)
                }
                _ => return self.err(&e.pos, "`must_tribute` takes how many and a Type: must_tribute(3, DRAGON), or monster for any"),
            },
            ExprKind::Call(f, args) if f == "can_tribute" => {
                let which = match args.as_slice() {
                    [Expr { kind: ExprKind::Int(3), .. }, Expr { kind: ExprKind::Ident(w), .. }] if w == "monster" => op::summon_rule::EXTRA_FOR_MONSTERS,
                    [Expr { kind: ExprKind::Int(3), .. }, Expr { kind: ExprKind::Ident(w), .. }] if w == "spell_trap" => op::summon_rule::EXTRA_FOR_SPELL_TRAPS,
                    _ => return self.err(&e.pos, "`can_tribute` takes 3 and the opponent's cards it is for: can_tribute(3, monster) or can_tribute(3, spell_trap)"),
                };
                (op::summon_rule::EXTRA_TRIBUTES, 3 | which << 8)
            }
            ExprKind::Ident(f) if f == "own_procedure_only" => (op::summon_rule::OWN_PROCEDURE_ONLY, 0),
            ExprKind::Ident(f) if f == "fusion_only" => (op::summon_rule::FUSION_ONLY, 0),
            ExprKind::Ident(f) if f == "fusion_summon_only" => (op::summon_rule::FUSION_SUMMON_ONLY, 0),
            ExprKind::Call(f, args) if f == "control_face_up" => {
                let [Expr { kind: ExprKind::Ident(name), pos }] = args.as_slice() else {
                    return self.err(&e.pos, "`control_face_up` takes a card: control_face_up(butterfly_dagger_elma)");
                };
                (op::summon_rule::CONTROL_FACE_UP, self.idents.code(name).or_else(|m| self.err(pos, m))?)
            }
            ExprKind::Call(f, args) if f == "material_type" => {
                let [Expr { kind: ExprKind::Ident(r), .. }, Expr { kind: ExprKind::Int(n), .. }] = args.as_slice() else {
                    return self.err(&e.pos, "`material_type` takes a Type and how many: material_type(DRAGON, 5)");
                };
                match constant(r).filter(|_| (2..=10).contains(n)) {
                    Some(race) => (op::summon_rule::MATERIAL_TYPE, race as u32 | (*n as u32) << 8),
                    None => return self.err(&e.pos, "`material_type` takes a Type and how many: material_type(DRAGON, 5)"),
                }
            }
            ExprKind::Call(f, args) if f == "tribute_from_graveyard" => {
                let [Expr { kind: ExprKind::Ident(r), pos }] = args.as_slice() else {
                    return self.err(&e.pos, "`tribute_from_graveyard` takes a Type: tribute_from_graveyard(DRAGON)");
                };
                match constant(r).filter(|_| r.chars().all(|c| c.is_ascii_uppercase() || c == '_')) {
                    Some(n) if RACES.iter().any(|x| x.eq_ignore_ascii_case(&r.replace('_', "-")) || x.eq_ignore_ascii_case(&r.replace('_', " "))) => (op::summon_rule::TRIBUTE_FROM_GRAVEYARD, n as u32),
                    _ => return self.err(pos, "a Type: DRAGON, WARRIOR, ..."),
                }
            }
            _ => return Ok(None),
        }))
    }

    /// `summon_condition: special_only(by = <card>)` → the card's code;
    /// `special_only` alone: its own (its `summon { ... }` procedure).
    fn special_only(&self, e: &Expr, own: u32) -> Result<u32, Error> {
        let usage = "`summon_condition:` takes `special_only(by = <card>)`, `special_only`, `not_from_graveyard`, `tribute_from_graveyard(<Type>)`, `no_normal_summon_while_controlling`, `can_tribute(3, monster)`, `materials_only`, `own_procedure_only` or `no_special_summon`";
        if matches!(&e.kind, ExprKind::Ident(f) if f == "special_only") {
            return Ok(own);
        }
        let ExprKind::Call(f, args) = &e.kind else { return self.err(&e.pos, usage) };
        match (f.as_str(), args.as_slice()) {
            ("special_only", [Expr { kind: ExprKind::Named(n, v), .. }]) if n == "by" => match &v.kind {
                ExprKind::Ident(name) => self.idents.code(name).map_or_else(|m| self.err(&v.pos, m), Ok),
                _ => self.err(&v.pos, "`by` is a card name: special_only(by = elegant_egotist)"),
            },
            _ => self.err(&e.pos, usage),
        }
    }

    fn const_int(&self, e: &Expr) -> Result<i32, Error> {
        match &e.kind {
            ExprKind::Int(n) => Ok(*n as i32),
            ExprKind::Ident(n) => constant(n).map_or_else(|| self.err(&e.pos, format!("`{n}` is not a constant")), Ok),
            ExprKind::Binary(BinOp::Or, a, b) => Ok(self.const_int(a)? | self.const_int(b)?),
            _ => self.err(&e.pos, "expected a constant"),
        }
    }

    fn slot(&self, e: &Expr) -> Result<u16, Error> {
        match &e.kind {
            ExprKind::Int(n) if (1..=SMART_MAX as i64).contains(n) => Ok(*n as u16),
            _ => self.err(&e.pos, "expected a slot number (1, 2, ...)"),
        }
    }

    /// The slots a cost fills, for its resolution to read (rule `slots`).
    fn cost_slots(&mut self, eff: &EffectDef) -> Result<(), Error> {
        for s in &eff.cost {
            if let ExprKind::Call(f, args) = &s.kind
                && let args = positional(args)
                && matches!(f.as_str(), "select" | "destroy" | "send_to_graveyard" | "discard" | "tribute" | "banish" | "keep")
                && args.len() == if f == "select" { 4 } else { 2 }
            {
                let n = self.slot(args.last().expect("checked"))?;
                self.outs.push(n);
            }
        }
        Ok(())
    }

    /// A statement of `cost:` or `resolve:`: its value is dropped.
    fn statement(&mut self, s: &Expr) -> Result<(), Error> {
        // `if(<condition>, [ ... ], [ ... ])`: one branch or the other
        // (Time Wizard's call); the second can be left out.
        if let ExprKind::Call(f, args) = &s.kind
            && f == "if"
        {
            let usage = "`if` takes a condition and one or two lists of steps: if(call_coin(), [ ... ], [ ... ])";
            let (cond, yes, no) = match args.as_slice() {
                [c, Expr { kind: ExprKind::List(y), .. }] => (c, y, None),
                [c, Expr { kind: ExprKind::List(y), .. }, Expr { kind: ExprKind::List(n), .. }] => (c, y, Some(n)),
                _ => return self.err(&s.pos, usage),
            };
            let start = self.out.len();
            self.want(cond, false, &[Ty::Bool])?;
            self.op(Op::JumpUnless);
            let to_else = self.addr_slot();
            self.spans.push((start as u32, self.out.len() as u32, s.pos.line));
            for x in yes {
                if is_target(x) {
                    return self.err(&x.pos, "a `target` can't be inside `if`: targets are picked as it activates");
                }
                self.statement(x)?;
            }
            if let Some(no) = no {
                self.op(Op::Jump);
                let to_end = self.addr_slot();
                self.patch(to_else);
                for x in no {
                    if is_target(x) {
                        return self.err(&x.pos, "a `target` can't be inside `if`: targets are picked as it activates");
                    }
                    self.statement(x)?;
                }
                self.patch(to_end);
            } else {
                self.patch(to_else);
            }
            return Ok(());
        }
        let start = self.out.len();
        // A condition (`count(...) == 3`): the resolution stops here
        // unless it holds.
        if matches!(&s.kind, ExprKind::Binary(..) | ExprKind::Not(..)) {
            self.want(s, false, &[Ty::Bool])?;
            self.op(Op::StopUnless);
            self.spans.push((start as u32, self.out.len() as u32, s.pos.line));
            return Ok(());
        }
        if !matches!(&s.kind, ExprKind::Call(..)) {
            return self.err(&s.pos, "expected an action, like `destroy(...)`, or a condition, like `count(...) == 3`");
        }
        let ty = self.expr(s, false)?;
        if ty != Ty::Unit {
            self.op(Op::Pop);
        }
        self.spans.push((start as u32, self.out.len() as u32, s.pos.line));
        Ok(())
    }

    fn want(&mut self, e: &Expr, pred: bool, tys: &[Ty]) -> Result<Ty, Error> {
        let ty = self.expr(e, pred)?;
        if tys.contains(&ty) {
            Ok(ty)
        } else {
            let names: Vec<String> = tys.iter().map(|t| format!("{t:?}").to_lowercase()).collect();
            self.err(&e.pos, format!("expected {}, found {}", names.join(" or "), format!("{ty:?}").to_lowercase()))
        }
    }

    /// Zones or cards to choose among.
    fn cards_in(&mut self, e: &Expr) -> Result<(), Error> {
        self.want(e, false, &[Ty::Zones, Ty::Cards]).map(|_| ())
    }

    /// `filter` applied to the cards on top of the stack.
    fn filter(&mut self, f: &Expr) -> Result<(), Error> {
        self.op(Op::Filter);
        self.per_card(f, Ty::Bool);
        Ok(())
    }

    /// The address of code that works `e` out for one card (`atk` is its
    /// ATK): a filter (Bool) or a number (Int: Limiter Removal's `atk`).
    fn per_card(&mut self, e: &Expr, ty: Ty) {
        let slot = self.addr_slot();
        self.preds.push((slot, e.clone(), ty, self.targets.clone(), self.outs.clone()));
    }

    fn flush_preds(&mut self) -> Result<(), Error> {
        while !self.preds.is_empty() {
            let (slot, f, ty, targets, outs) = self.preds.remove(0);
            // Bazoo the Soul-Eater's `300 * count($out.1)`: what its cost
            // put there.
            self.targets = targets;
            self.outs = outs;
            self.patch(slot);
            self.want(&f, true, &[ty])?;
            self.op(Op::Ret);
        }
        Ok(())
    }

    fn arity(&self, e: &Expr, name: &str, args: &[Expr], ok: &[usize], usage: &str) -> Result<(), Error> {
        if ok.contains(&args.len()) { Ok(()) } else { self.err(&e.pos, format!("`{name}` takes {usage}")) }
    }

    /// Store the value on top in out slot `n`, keeping it on the stack.
    fn store_out(&mut self, n: u16) {
        self.op(Op::StoreOut);
        put_smart(&mut self.out, n);
        self.op(Op::LoadOut);
        put_smart(&mut self.out, n);
        self.outs.push(n);
    }

    fn prop_index(&self, e: &Expr) -> Result<u16, Error> {
        match &e.kind {
            ExprKind::Ident(p) if let Some(k) = op::prop(p) => Ok(k),
            _ => self.err(&e.pos, format!("expected a card property ({})", op::PROPS.join(", "))),
        }
    }

    fn call(&mut self, e: &Expr, name: &str, args: &[Expr], pred: bool) -> Result<Ty, Error> {
        // Named arguments: `target`'s `select = true/false` and `up_to =
        // true/false`, `special_summon`'s and `change_position`'s
        // `position = attack/defense`.
        let mut select = false;
        let mut up_to = false;
        // `target(..., optional = "question")`.
        let mut optional: Option<String> = None;
        let mut optional_if: Option<Expr> = None;
        let mut position = op::position::CHOOSE;
        let mut original = false;
        let mut until: Option<String> = None;
        let mut face_up = false;
        // `equip`/`link`: `control`, `destroy_when`.
        let mut tie = 0;
        let mut banish = false;
        let mut to_top = false;
        let mut flip_effects = true;
        let mut by_opp = false;
        let mut monster_original = false;
        let mut monster_control = false;
        let mut to_owner = false;
        let mut as_before = false;
        // Level Up!: its Summoning conditions are ignored.
        let mut ignore_conditions = false;
        let mut pair = false;
        let mut declare_max: Option<Expr> = None;
        let mut roll_again: Option<u16> = None;
        let mut back: Option<Expr> = None;
        let mut distinct = false;
        // `summon_tokens`: they can be Tributed for a Tribute Summon.
        let mut tribute_summon = true;
        let mut to_opponent = false;
        // A sigil's: `atk`, `def`, `level`, `race`, `attribute`, `leave_damage`.
        let mut given: Vec<(&str, &Expr)> = Vec::new();
        // `summon_tokens(..., tribute_summon = not_this_turn)`: they can't be Tributed for a Tribute Summon the turn they are summoned (Dandylion).
        let mut not_this_turn = false;
        // `special_summon_at_standby(..., next_turn = true)`: the Standby Phase of the next turn, whoever's it is (Vampire's Curse).
        let mut next_turn_standby = false;
        let flag = |v: &Expr| match &v.kind {
            ExprKind::Ident(b) if b == "true" || b == "false" => Some(b == "true"),
            _ => None,
        };
        for a in args {
            let ExprKind::Named(n, v) = &a.kind else { continue };
            match (name, n.as_str(), &v.kind) {
                ("special_summon" | "change_position" | "special_summon_at_standby", "position", ExprKind::Ident(p)) if p == "attack" || p == "defense" || p == "set" => {
                    position = match p.as_str() {
                        "attack" => op::position::ATTACK,
                        "defense" => op::position::DEFENSE,
                        _ => op::position::SET,
                    };
                }
                ("special_summon_at_standby", "next_turn", ExprKind::Ident(b)) if b == "true" => next_turn_standby = true,
                ("roll_die", "again", ExprKind::Int(n)) if (1..=6).contains(n) => roll_again = Some(*n as u16),
                // Sixth Sense.
                ("roll_die", "by", ExprKind::Var(p)) if p == "opp" => by_opp = true,
                // Multiply, Jam Breeding Machine.
                ("summon_tokens", "position", ExprKind::Ident(p)) if p == "attack" || p == "defense" => {
                    position = if p == "attack" { op::position::ATTACK } else { op::position::DEFENSE };
                }
                // Cobra Jar: its player says for each.
                ("summon_tokens", "position", ExprKind::Ident(p)) if p == "choose" => position = op::position::TOKEN_CHOICE,
                ("summon_tokens", "tribute_summon", ExprKind::Ident(p)) if p == "not_this_turn" => not_this_turn = true,
                ("summon_tokens", "tribute_summon", _) => tribute_summon = flag(v).map_or_else(|| self.err(&v.pos, "`tribute_summon` is `true` or `false`"), Ok)?,
                ("summon_tokens", "to_opponent", _) => to_opponent = flag(v).map_or_else(|| self.err(&v.pos, "`to_opponent` is `true` or `false`"), Ok)?,
                ("summon_tokens", "atk" | "def" | "level" | "race" | "attribute" | "leave_damage", _) if self.rogue => given.push((n.as_str(), v.as_ref())),
                ("summon_tokens", _, _) => return self.err(&a.pos, format!("`summon_tokens` has no option `{n}` (it has `position = attack | defense | choose`, `tribute_summon = false` and `to_opponent = true`; in a sigil also `atk` and `def`, `level`, `race` and `attribute`, those of a card, and `leave_damage`)")),
                ("change_position", "position", ExprKind::Ident(p)) if p == "other" => position = op::position::OTHER,
                // Spear Cretin, Cyber Jar.
                ("special_summon", "position", ExprKind::Ident(p)) if p == "attack_or_set" => position = op::position::ATTACK_OR_SET,
                ("special_summon", "position", _) => return self.err(&v.pos, "`position` is `attack`, `defense`, `set` (face-down Defense) or `attack_or_set` (left out: the player chooses Attack or Defense)"),
                ("change_position", "position", _) => return self.err(&v.pos, "`position` is `attack`, `defense`, `set` or `other`"),
                // Shadow of Eyes: a face-down monster turned face-up starts no FLIP effect.
                ("change_position", "flip_effects", _) => flip_effects = flag(v).map_or_else(|| self.err(&v.pos, "`flip_effects` is `true` or `false`"), Ok)?,
                ("change_position", _, _) => return self.err(&a.pos, format!("`change_position` has no option `{n}` (it has `position` and `flip_effects`)")),
                ("special_summon", "to", ExprKind::Ident(o)) if o == "owner" => to_owner = true,
                ("special_summon", "to", ExprKind::Ident(o)) if o == "before" => as_before = true,
                ("special_summon", "ignore_conditions", _) => ignore_conditions = flag(v).map_or_else(|| self.err(&v.pos, "`ignore_conditions` is `true` or `false`"), Ok)?,
                ("special_summon", _, _) => return self.err(&a.pos, format!("`special_summon` has no option `{n}` (it has `position` and `to = owner`)")),
                ("target", "select", _) => select = flag(v).map_or_else(|| self.err(&v.pos, "`select` is `true` or `false`"), Ok)?,
                // Enemy Controller's Tribute, before its target.
                ("target" | "select", "optional", ExprKind::Str(q)) => optional = Some(q.clone()),
                ("target", "optional", _) => return self.err(&v.pos, "`optional` is the question asked first: optional = \"Also equip this card?\""),
                ("target", "by", ExprKind::Var(p)) if p == "opp" => by_opp = true,
                ("target", "by", _) => return self.err(&v.pos, "`by` is `$opp` (the opponent chooses this target)"),
                ("target" | "select" | "lock_zones", "up_to", _) => up_to = flag(v).map_or_else(|| self.err(&v.pos, "`up_to` is `true` or `false`"), Ok)?,
                ("sum", "face_up", _) => face_up = flag(v).map_or_else(|| self.err(&v.pos, "`face_up` is `true` or `false`"), Ok)?,
                ("sum", _, _) => return self.err(&a.pos, format!("`sum` has no option `{n}` (it has `face_up`)")),
                ("select", "select", _) => select = flag(v).map_or_else(|| self.err(&v.pos, "`select` is `true` or `false`"), Ok)?,
                ("select" | "ask" | "declare" | "declare_second", "by", ExprKind::Var(p)) if p == "opp" => by_opp = true,
                // Spell Shield Type-8: none may be picked while it holds.
                ("select", "optional_if", _) => optional_if = Some((**v).clone()),
                ("ask" | "declare" | "declare_second", "by", _) => return self.err(&v.pos, "`by` is `$opp` (the opponent answers)"),
                // Earthshaker.
                ("declare", "pick", ExprKind::Int(2)) => pair = true,
                // Skull Lair.
                ("declare", "max", _) => declare_max = Some((**v).clone()),
                ("declare", _, _) => return self.err(&a.pos, "`declare` takes `pick = 2, by = $opp` (the player declares 2, the opponent picks 1), or `max = n` with `level`"),
                // Dimensionhole, Lightforce Sword.
                ("banish", "back", ExprKind::Call(f, _)) if f == "standby" => back = Some((**v).clone()),
                // Strike Ninja: in this turn's End Phase.
                ("banish", "back", ExprKind::Ident(u)) if u == "end_phase" => back = Some((**v).clone()),
                ("banish", _, _) => return self.err(&a.pos, "`banish` takes `back = standby(<player>, <n>)` (back at that player's n-th Standby Phase from now) or `back = end_phase` (this turn's)"),
                // Parasite Paracide.
                ("to_deck", "to", ExprKind::Var(p)) if p == "opp" => to_owner = true,
                ("to_deck", _, _) => return self.err(&a.pos, "`to_deck` takes `to = $opp` (into the opponent's Deck)"),
                ("select", "by", _) => return self.err(&v.pos, "`by` is `$opp` (the opponent picks)"),
                ("select", "different_names", _) => distinct = flag(v).map_or_else(|| self.err(&v.pos, "`different_names` is `true` or `false`"), Ok)?,
                ("select", _, _) => return self.err(&a.pos, format!("`select` has no option `{n}` (it has `up_to`, `select` and `by = $opp`)")),
                ("swap_atk_def" | "boost" | "keep_position" | "negate", "until", ExprKind::Ident(u)) if u == "end_of_turn" => until = Some(u.clone()),
                // Bazoo the Soul-Eater; Zombyra the Dark.
                ("boost", "until", ExprKind::Ident(u)) if u == "end_of_opponents_turn" || u == "face_up" || u == "battle_phase_end" || u == "damage_calculation" || u == "end_of_next_turn" || u == "end_of_your_next_turn" || u == "negated" => until = Some(u.clone()),
                // Goblin Attack Force: till the End Phase of your next turn.
                ("keep_position", "until", ExprKind::Ident(u)) if u == "end_of_next_turn" => until = Some(u.clone()),
                ("negate", _, _) => return self.err(&a.pos, "`negate` as a step takes `until = end_of_turn`"),
                ("keep_position", _, _) => return self.err(&a.pos, "`keep_position` takes `until = end_of_turn` or `until = end_of_next_turn`"),
                ("boost", _, _) => return self.err(&a.pos, "`boost` as a step takes `until = end_of_turn`, `until = end_of_opponents_turn`, `until = end_of_your_next_turn` or `until = face_up`"),
                ("swap_atk_def", _, _) => return self.err(&a.pos, "`swap_atk_def` takes `until = end_of_turn`"),
                ("no_battle_damage" | "cannot_be_destroyed_by_battle", "until", ExprKind::Ident(u)) if u == "end_of_turn" => until = Some(u.clone()),
                ("no_damage", "until", ExprKind::Ident(u)) if u == "end_of_next_turn" => until = Some(u.clone()),
                ("no_damage", _, _) => return self.err(&a.pos, "`no_damage` takes `until = end_of_next_turn`"),
                ("no_battle_damage" | "cannot_be_destroyed_by_battle", _, _) => return self.err(&a.pos, format!("`{name}` takes `until = end_of_turn`")),
                ("set_atk", "until", ExprKind::Ident(u)) if u == "damage_calculation" || u == "end_of_turn" || u == "battle_phase_end" => until = Some(u.clone()),
                ("take_control", "until", ExprKind::Ident(u)) if u == "end_phase" || u == "battle_phase_end" || u == "your_end_phase" => until = Some(u.clone()),
                ("set_atk", "until", _) => return self.err(&v.pos, "`until` is `damage_calculation`, `battle_phase_end` or `end_of_turn`"),
                ("take_control", "until", _) => return self.err(&v.pos, "`until` is `end_phase`, `your_end_phase` or `battle_phase_end` (none: for good)"),
                ("set_atk" | "take_control", _, _) => return self.err(&a.pos, format!("`{name}` has no option `{n}` (it has `until`)")),
                ("target", _, _) => return self.err(&a.pos, format!("`target` has no option `{n}` (it has `select`, `up_to` and `optional`)")),
                ("flip", "flip_effects", _) => flip_effects = flag(v).map_or_else(|| self.err(&v.pos, "`flip_effects` is `true` or `false`"), Ok)?,
                ("flip", _, _) => return self.err(&a.pos, format!("`flip` has no option `{n}` (it has `flip_effects`)")),
                ("destroy", "banish", _) => banish = flag(v).map_or_else(|| self.err(&v.pos, "`banish` is `true` or `false`"), Ok)?,
                ("destroy", "to_deck_top", _) => to_top = flag(v).map_or_else(|| self.err(&v.pos, "`to_deck_top` is `true` or `false`"), Ok)?,
                ("destroy", _, _) => return self.err(&a.pos, format!("`destroy` has no option `{n}` (it has `banish` and `to_deck_top`)")),
                ("equip_monster", "original", _) => monster_original = flag(v).map_or_else(|| self.err(&v.pos, "`original` is `true` or `false`"), Ok)?,
                ("equip_monster", "control", _) => monster_control = flag(v).map_or_else(|| self.err(&v.pos, "`control` is `true` or `false`"), Ok)?,
                ("equip", "original", _) => original = flag(v).map_or_else(|| self.err(&v.pos, "`original` is `true` or `false`"), Ok)?,
                ("equip", "control", _) => {
                    if flag(v).map_or_else(|| self.err(&v.pos, "`control` is `true` or `false`"), Ok)? {
                        tie |= op::EQUIP_CONTROL;
                    }
                }
                ("equip" | "link", "destroy_when", ExprKind::Ident(w)) if w == "leaves" || w == "destroyed" => {
                    tie |= if w == "leaves" { op::EQUIP_BOUND_LEAVES } else { op::EQUIP_BOUND_DESTROYED };
                }
                ("equip", "banish_when", ExprKind::Ident(w)) if w == "destroyed" => tie |= op::EQUIP_BANISH_BOUND,
                ("equip", "banish_when", _) => return self.err(&v.pos, "`banish_when` is `destroyed` (this card)"),
                ("equip" | "link", "destroy_when", _) => return self.err(&v.pos, "`destroy_when` is `leaves` or `destroyed` (this card)"),
                // Mask of Dispel: gone with its Spell.
                ("link", "destroyed_with", ExprKind::Ident(w)) if w == "leaves" => tie |= op::LINK_ENDS_WITH,
                ("link", "destroyed_with", _) => return self.err(&v.pos, "`destroyed_with` is `leaves` (this card is destroyed when the linked card leaves the field)"),
                ("equip", _, _) => return self.err(&a.pos, format!("`equip` has no option `{n}` (it has `original`, `control` and `destroy_when`)")),
                ("link", _, _) => return self.err(&a.pos, format!("`link` has no option `{n}` (it has `destroy_when` and `destroyed_with`)")),
                // Contract with the Abyss: read where it is compiled.
                ("ritual_summon", "exact", ExprKind::Ident(t)) if t == "true" => {}
                // Fusion Gate: read where `fusion_summon` is compiled.
                ("fusion_summon", "banish" | "tributed", _) => {}
                // Metal Reflect Slime: read where `as_trap_monster` is
                // compiled.
                ("as_trap_monster", "effect" | "trap", _) => {}
                _ => return self.err(&a.pos, format!("`{name}` takes no named arguments")),
            }
        }
        let all_args = args;
        let args = &positional(args);
        match name {
            "all" => {
                self.arity(e, name, args, &[2], "a filter and zones: all(monster, $user.monster_zone | $opp.monster_zone)")?;
                self.cards_in(&args[1])?;
                self.filter(&args[0])?;
                Ok(Ty::Cards)
            }
            "count" => {
                self.arity(e, name, args, &[1, 2], "a filter and zones, or cards: count(monster, $user.graveyard), count($out.1)")?;
                // The cards a step moved, wherever they went (Monster
                // Recovery's draw).
                if let [cards] = args.as_slice() {
                    self.want(cards, pred, &[Ty::Cards])?;
                } else {
                    self.cards_in(&args[1])?;
                    self.filter(&args[0])?;
                }
                self.op(Op::Count);
                Ok(Ty::Int)
            }
            "min" | "max" => {
                self.arity(e, name, args, &[3], "a property, a filter and zones: min(atk, face_up, $opp.monster_zone)")?;
                let prop = self.prop_index(&args[0])?;
                self.cards_in(&args[2])?;
                self.filter(&args[1])?;
                self.op(if name == "min" { Op::Min } else { Op::Max });
                put_smart(&mut self.out, prop);
                Ok(Ty::Int)
            }
            "select" => {
                self.arity(e, name, args, &[3, 4], "a filter, a count, zones and an out slot: select(monster, 1, $user.hand, 1)")?;
                self.cards_in(&args[2])?;
                self.filter(&args[0])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                if let Some(c) = &optional_if {
                    self.want(c, pred, &[Ty::Bool])?;
                } else if let Some(q) = &optional {
                    // Always one that may be left out: the question asked.
                    self.want(&Expr { kind: ExprKind::Ident("true".into()), pos: e.pos.clone() }, pred, &[Ty::Bool])?;
                    self.op(Op::TargetAsk);
                    put_str(&mut self.out, q);
                }
                self.op(Op::Select);
                put_smart(
                    &mut self.out,
                    if optional_if.is_some() || optional.is_some() { op::SELECT_OPTIONAL } else { 0 }
                        | if distinct { op::SELECT_DISTINCT } else { 0 }
                        | if up_to { op::TARGET_UP_TO } else { 0 }
                        | if select { op::TARGET_SELECT } else { 0 }
                        | if by_opp { op::SELECT_BY_OPP } else { 0 }
                        | if self.tributing { op::SELECT_TRIBUTE } else { 0 },
                );
                if let Some(s) = args.get(3) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            "target" => {
                self.arity(e, name, args, &[2, 4], "a filter, a count, zones and a slot, or a card and a slot")?;
                if args.len() == 4 {
                    self.cards_in(&args[2])?;
                    self.filter(&args[0])?;
                    self.want(&args[1], pred, &[Ty::Int])?;
                } else {
                    self.want(&args[0], pred, &[Ty::Cards])?;
                    self.int(1);
                }
                let n = self.slot(args.last().expect("checked"))?;
                if let Some(q) = &optional {
                    self.op(Op::TargetAsk);
                    put_str(&mut self.out, q);
                }
                self.op(Op::Target);
                put_smart(&mut self.out, n);
                let flags = if select { op::TARGET_SELECT } else { 0 } | if up_to { op::TARGET_UP_TO } else { 0 } | if optional.is_some() { op::TARGET_OPTIONAL } else { 0 } | if by_opp { op::TARGET_BY_OPP } else { 0 };
                put_smart(&mut self.out, flags);
                self.targets.push(n);
                Ok(Ty::Unit)
            }
            "destroy" | "send_to_graveyard" => {
                self.arity(e, name, args, &[1, 2], "cards and, optionally, an out slot")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                if name == "destroy" {
                    self.op(Op::Destroy);
                    put_smart(&mut self.out, if banish { op::DESTROY_BANISH } else { 0 } | if to_top { op::DESTROY_TO_DECK_TOP } else { 0 });
                } else {
                    self.op(Op::SendToGraveyard);
                }
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            "choose_player" => {
                self.arity(e, name, args, &[0], "nothing: choose_player() asks the user for a player")?;
                self.op(Op::ChoosePlayer);
                Ok(Ty::Players)
            }
            "fusion_summon" => {
                // Fusion Gate: `banish = true`, the materials banished.
                let banish = match all_args {
                    [] => false,
                    [Expr { kind: ExprKind::Named(n, v), .. }] if n == "banish" && matches!(&v.kind, ExprKind::Ident(b) if b == "true") => true,
                    [Expr { kind: ExprKind::Named(n, v), .. }] if n == "tributed" && matches!(&v.kind, ExprKind::Ident(b) if b == "true") => {
                        self.op(Op::FusionSummonTributed);
                        return Ok(Ty::Unit);
                    }
                    _ => return self.err(&e.pos, "`fusion_summon` takes nothing, `banish = true` or `tributed = true`: its Fusion Monster and materials are the effect's targets"),
                };
                self.op(if banish { Op::FusionSummonBanish } else { Op::FusionSummon });
                Ok(Ty::Unit)
            }
            "add_to_hand" | "cannot_attack_next_turn" | "halve_then_double_original" => {
                self.arity(e, name, args, &[1], "the cards: add_to_hand($target.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                if name == "add_to_hand" {
                    self.op(Op::AddToHand);
                    Ok(Ty::Cards)
                } else if name == "halve_then_double_original" {
                    self.op(Op::HalveThenDouble);
                    Ok(Ty::Unit)
                } else {
                    self.op(Op::CannotAttackNextTurn);
                    Ok(Ty::Unit)
                }
            }
            "destroy_at" => {
                self.arity(e, name, args, &[2], "the cards and when: destroy_at($event.card, end_phases(2, $opp)) or destroy_at(this, end_of_turn)")?;
                // This turn's End Phase (Karate Man): 0.
                let (n, who) = match &args[1].kind {
                    ExprKind::Ident(w) if w == "end_of_turn" => (0, 0),
                    _ => self.lasts_of(&args[1], true)?,
                };
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::DestroyAt);
                put_smart(&mut self.out, n);
                put_smart(&mut self.out, who);
                Ok(Ty::Unit)
            }
            "banish" if back.is_some() => {
                self.arity(e, name, args, &[1], "the cards: banish($target.1, back = standby($user, 1))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                let Some(Expr { kind: ExprKind::Call(_, sargs), pos }) = back else {
                    // The End Phase: 0 Standby Phases.
                    self.want(&Expr { kind: ExprKind::Var("user".into()), pos: e.pos.clone() }, pred, &[Ty::Players])?;
                    self.int(0);
                    self.op(Op::BanishUntil);
                    return Ok(Ty::Cards);
                };
                let [who, n] = sargs.as_slice() else {
                    return self.err(&pos, "`standby` takes a player and a count: standby($opp, 4)");
                };
                self.want(who, pred, &[Ty::Players])?;
                self.want(n, pred, &[Ty::Int])?;
                self.op(Op::BanishUntil);
                Ok(Ty::Cards)
            }
            // Fairy's Hand Mirror, Shift.
            "targets_of" | "other_targets" => {
                self.arity(e, name, args, &[1, 2], "chain links' cards, and optionally where: other_targets($event.card, $user.monster_zone)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                if let Some(z) = args.get(1) {
                    self.cards_in(z)?;
                }
                self.op(if name == "targets_of" { Op::TargetsOf } else { Op::OtherTargets });
                put_smart(&mut self.out, (args.len() == 2) as u16);
                Ok(Ty::Cards)
            }
            "attack_target" | "attack_options" => {
                self.arity(e, name, args, &[0], "nothing: attack_target() is the monster attacked now, attack_options() those the attacker could attack")?;
                self.op(if name == "attack_target" { Op::AttackTargetOf } else { Op::AttackOptions });
                Ok(Ty::Cards)
            }
            "equipped_to" => {
                self.arity(e, name, args, &[1], "equip cards: equipped_to($target.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::EquippedToOf);
                Ok(Ty::Cards)
            }
            "retarget" | "move_equip" => {
                self.arity(e, name, args, &[2], "a link's card and its new target: retarget($event.card, select(...)); move_equip($target.1, select(...))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Cards])?;
                self.op(if name == "retarget" { Op::Retarget } else { Op::MoveEquip });
                Ok(Ty::Cards)
            }
            "redirect_attack" => {
                self.arity(e, name, args, &[1], "the monster now attacked: redirect_attack(select(...))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::RedirectAttack);
                Ok(Ty::Cards)
            }
            // Morphing Jar #2.
            "excavate" => {
                self.arity(e, name, args, &[2], "a player and how many monsters: excavate($user, count(monster, $out.1))")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::Excavate);
                Ok(Ty::Cards)
            }
            // Graverobber.
            "borrow" => {
                self.arity(e, name, args, &[1], "the opponent's cards: borrow(select(spell, 1, $opp.graveyard, select = true))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::Borrow);
                Ok(Ty::Cards)
            }
            // Forced Requisition.
            "discarded" | "reset_discarded" => {
                self.arity(e, name, args, &[0], "nothing")?;
                self.op(if name == "discarded" { Op::Discarded } else { Op::ResetDiscarded });
                Ok(if name == "discarded" { Ty::Int } else { Ty::Unit })
            }
            "second_battle_phase" => {
                self.arity(e, name, args, &[0], "nothing")?;
                self.op(Op::SecondBattlePhase);
                Ok(Ty::Unit)
            }
            // Blast Sphere: a Spell & Trap Zone to go to.
            "free_spell_trap_zones" => {
                self.arity(e, name, args, &[1], "players: free_spell_trap_zones($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::FreeZones);
                put_smart(&mut self.out, 2);
                Ok(Ty::Int)
            }
            // Bark of Dark Ruler: "Pay LP (in multiples of 100 points)".
            "paid_lp" | "battle_step" => {
                self.arity(e, name, args, &[0], "nothing")?;
                self.op(if name == "paid_lp" { Op::PaidLp } else { Op::BattleStep });
                Ok(if name == "paid_lp" { Ty::Int } else { Ty::Bool })
            }
            "face_down_cannot_be_attacked" => {
                self.arity(e, name, args, &[0], "nothing: face_down_cannot_be_attacked() (for the rest of this turn)")?;
                self.op(Op::FaceDownSafe);
                Ok(Ty::Unit)
            }
            "half_lp_paid_last_turn" => {
                self.arity(e, name, args, &[1], "a player: half_lp_paid_last_turn($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::HalfLpPaid);
                Ok(Ty::Int)
            }
            "discarded_or_tributed" => {
                let [p, Expr { kind: ExprKind::Ident(t), pos }] = args.as_slice() else {
                    return self.err(&e.pos, "a player and a Type: discarded_or_tributed($user, DRAGON)");
                };
                let Some(k) = crate::effects::RACES.iter().position(|r| r.eq_ignore_ascii_case(t)) else { return self.err(pos, "a Type, like DRAGON") };
                self.want(p, pred, &[Ty::Players])?;
                self.op(Op::DiscardedOrTributed);
                put_smart(&mut self.out, k as u16);
                Ok(Ty::Int)
            }
            "level_sum_possible" | "select_level_sum" => {
                self.arity(e, name, args, &[2, 3], "a Level and cards: select_level_sum($target.1.level, $user.monster_zone)")?;
                self.want(&args[0], pred, &[Ty::Int])?;
                self.want(&args[1], pred, &[Ty::Cards])?;
                if name == "level_sum_possible" {
                    self.op(Op::LevelSumPossible);
                    return Ok(Ty::Bool);
                }
                self.op(Op::SelectLevelSum);
                if let Some(s) = args.get(2) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            // Embodiment of Apophis: `as_trap_monster(REPTILE, EARTH, 4, 1600,
            // 1800), special_summon(this)`.
            "as_trap_monster" => {
                let usage = "a Type, an Attribute, a Level, ATK and DEF, and `effect = true` for an Effect Monster: as_trap_monster(REPTILE, EARTH, 4, 1600, 1800)";
                // Metal Reflect Slime: an Effect Monster.
                let effect = match all_args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "effect" => Some(v),
                    _ => None,
                }) {
                    Some(v) => flag(v).map_or_else(|| self.err(&v.pos, "`effect` is `true` or `false`"), Ok)?,
                    None => false,
                };
                // Tiki Peace's: `trap = false`, not a Trap Card.
                let not_trap = match all_args.iter().find_map(|a| match &a.kind {
                    ExprKind::Named(n, v) if n == "trap" => Some(v),
                    _ => None,
                }) {
                    Some(v) => !flag(v).map_or_else(|| self.err(&v.pos, "`trap` is `true` or `false`"), Ok)?,
                    None => false,
                };
                let pos = positional(args);
                // Swamp Mirrorer: the Type and Attribute it declared as it
                // was activated (`declare(any_race), declare_second(any_attribute)`
                // in its cost): `as_trap_monster(declared(), declared_second(), 4, 1800, 1000)`.
                if let [Expr { kind: ExprKind::Call(a, aa), .. }, Expr { kind: ExprKind::Call(b, ba), .. }, Expr { kind: ExprKind::Int(level), .. }, Expr { kind: ExprKind::Int(atk), .. }, Expr { kind: ExprKind::Int(def), .. }] = pos.as_slice()
                    && a == "declared"
                    && b == "declared_second"
                    && aa.is_empty()
                    && ba.is_empty()
                {
                    let level = *level | if effect { 0x100 } else { 0 };
                    self.op(Op::AsTrapMonster);
                    for n in [0xFFi64, 0xFF, level, *atk, *def] {
                        put_smart(&mut self.out, n as u16);
                    }
                    return Ok(Ty::Unit);
                }
                let [Expr { kind: ExprKind::Ident(race), .. }, Expr { kind: ExprKind::Ident(attr), .. }, Expr { kind: ExprKind::Int(level), .. }, Expr { kind: ExprKind::Int(atk), .. }, Expr { kind: ExprKind::Int(def), .. }] = pos.as_slice() else {
                    return self.err(&e.pos, usage);
                };
                let level = *level | if effect { 0x100 } else { 0 } | if not_trap { 0x200 } else { 0 };
                let race_ok = RACES.iter().any(|x| x.eq_ignore_ascii_case(&race.replace('_', "-")) || x.eq_ignore_ascii_case(&race.replace('_', " ")));
                let attr_ok = ATTRIBUTES.iter().any(|x| x.eq_ignore_ascii_case(attr));
                let (Some(r), Some(a)) = (constant(race).filter(|_| race_ok), constant(attr).filter(|_| attr_ok)) else { return self.err(&e.pos, usage) };
                self.op(Op::AsTrapMonster);
                for n in [r as i64, a as i64, level, *atk, *def] {
                    put_smart(&mut self.out, n as u16);
                }
                Ok(Ty::Unit)
            }
            // Exarion Universe; Temple of the Kings' partners; Pyro Clock of
            // Destiny; Pharaoh's Treasure.
            "piercing_this_turn" | "advance_turn_count" | "to_deck_face_up" => {
                self.arity(e, name, args, &[1], &format!("cards: {name}(this)"))?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(match name {
                    "piercing_this_turn" => Op::PiercingTurn,
                    "advance_turn_count" => Op::AdvanceTurnCount,
                    _ => Op::ToDeckFaceUp,
                });
                Ok(Ty::Unit)
            }
            // Jowls of Dark Demise; Secret Pass to the Treasures' 1000 ATK.
            // Viser Des' third Standby Phase.
            "direct_attack_this_turn" | "destroy_at_standby" => {
                let usage = "monsters and a number: direct_attack_this_turn($target.1, 1000) (while their ATK is no more; left out: any), destroy_at_standby($target.1, 3)";
                self.arity(e, name, args, if name == "destroy_at_standby" { &[2] } else { &[1, 2] }, usage)?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                let n = match args.get(1).map(|a| &a.kind) {
                    None => 0,
                    Some(ExprKind::Int(n)) if (1..=SMART_MAX as i64).contains(n) => *n as u16,
                    _ => return self.err(&args[1].pos, usage),
                };
                self.op(if name == "destroy_at_standby" { Op::Condemn } else { Op::DirectTurn });
                put_smart(&mut self.out, n);
                Ok(Ty::Unit)
            }
            "swap_deck_and_graveyard" | "make_direct_attack" | "protect_set_spell_traps" => {
                self.arity(e, name, args, &[0], "nothing")?;
                self.op(match name {
                    "swap_deck_and_graveyard" => Op::SwapDeckGrave,
                    "make_direct_attack" => Op::MakeDirect,
                    _ => Op::ProtectSet,
                });
                Ok(Ty::Unit)
            }
            "trap_from_hand_this_turn" | "rearrange_face_down" => {
                self.arity(e, name, args, &[1], &format!("players: {name}($user)"))?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(if name == "rearrange_face_down" { Op::RearrangeFaceDown } else { Op::TrapFromHand });
                Ok(Ty::Unit)
            }
            "can_battle" => {
                self.arity(e, name, args, &[1], "players: can_battle($user) holds while a Battle Phase of theirs is on or can still come this turn")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::BattleAhead);
                Ok(Ty::Bool)
            }
            // Dice Jar: the player who lost the roll-off.
            "roll_off" => {
                self.arity(e, name, args, &[0], "nothing: roll_off() is the player who rolled lower, and rolled() the winner's roll")?;
                self.op(Op::RollOff);
                Ok(Ty::Players)
            }
            "remember" => {
                self.arity(e, name, args, &[1], "a number this card keeps for declared(): remember(count(card, $out.1))")?;
                self.want(&args[0], pred, &[Ty::Int])?;
                self.op(Op::Remember);
                Ok(Ty::Unit)
            }
            "skip_draw_phases" => {
                self.arity(e, name, args, &[2], "players and how many: skip_draw_phases($user, 2)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::SkipDraws);
                Ok(Ty::Unit)
            }
            // Don Zaloog, Pyramid Energy.
            "choose_effect" => {
                let usage = "in `cost:`, 2 effects, each with its condition: choose_effect(\"Discard 1 random card\", count(card, $opp.hand) > 0, \"Send 2 cards\", true)";
                let [Expr { kind: ExprKind::Str(a), .. }, when_a, Expr { kind: ExprKind::Str(b), .. }, when_b] = args.as_slice() else { return self.err(&e.pos, format!("`choose_effect` takes, {usage}")) };
                self.op(Op::ChooseEffect);
                put_str(&mut self.out, &format!("{a}|{b}"));
                self.per_card(when_a, Ty::Bool);
                self.per_card(when_b, Ty::Bool);
                Ok(Ty::Unit)
            }
            "extra_attack" => {
                self.arity(e, name, args, &[1], "monsters: extra_attack(all(face_up, this))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::ExtraAttack);
                Ok(Ty::Unit)
            }
            "lp_amount" => {
                let usage = "a step and the numbers it may reach: lp_amount(100, max(atk, attacking, $opp.monster_zone))";
                let Some((Expr { kind: ExprKind::Int(step), .. }, rest)) = args.split_first() else { return self.err(&e.pos, usage) };
                if rest.is_empty() || *step <= 0 {
                    return self.err(&e.pos, usage);
                }
                for a in rest {
                    self.want(a, pred, &[Ty::Int])?;
                }
                self.op(Op::LpAmount);
                put_smart(&mut self.out, *step as u16);
                put_smart(&mut self.out, rest.len() as u16);
                Ok(Ty::Int)
            }
            // Prismatic Menagerie, Four Elements; names: Storybook.
            "different" if self.rogue => {
                self.arity(e, name, args, &[3], "`race`, `attribute` or `name`, a filter and zones: different(race, face_up, $user.monster_zone)")?;
                let kind = match &args[0].kind {
                    ExprKind::Ident(p) if p == "race" => 0,
                    ExprKind::Ident(p) if p == "attribute" => 1,
                    ExprKind::Ident(p) if p == "name" => 2,
                    _ => return self.err(&args[0].pos, "`different` counts `race`, `attribute` or `name`: different(race, face_up, $user.monster_zone)"),
                };
                self.cards_in(&args[2])?;
                self.filter(&args[1])?;
                self.op(Op::Different);
                put_smart(&mut self.out, kind);
                Ok(Ty::Int)
            }
            "free_zones" => {
                self.arity(e, name, args, &[0, 1], "nothing (both sides) or players: free_zones($user)")?;
                if let Some(p) = args.first() {
                    self.want(p, pred, &[Ty::Players])?;
                }
                self.op(Op::FreeZones);
                put_smart(&mut self.out, args.len() as u16);
                Ok(Ty::Int)
            }
            // Magical Hats.
            "summon_as_monsters" | "shuffle_zones" => {
                let max = if name == "shuffle_zones" { 1 } else { 2 };
                self.arity(e, name, args, &[1, max], "the cards (and an out slot for the monsters: summon_as_monsters($out.2, 3))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(if name == "shuffle_zones" { Op::ShuffleZones } else { Op::SummonAsMonsters });
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(if name == "shuffle_zones" { Ty::Unit } else { Ty::Cards })
            }
            // Ground Collapse.
            // Ground Collapse: either player's; Ojama King: the opponent's,
            // up to 3.
            "lock_zones" => {
                let (n, whose) = match args.as_slice() {
                    [Expr { kind: ExprKind::Int(n), .. }] => (*n, 0),
                    [Expr { kind: ExprKind::Int(n), .. }, w] if who_mask(w).is_some() => (*n, who_mask(w).expect("checked")),
                    _ => return self.err(&e.pos, "`lock_zones` takes how many, and whose: lock_zones(2); lock_zones(3, $opp, up_to = true)"),
                };
                if !(1..=5).contains(&n) {
                    return self.err(&e.pos, "`lock_zones` locks 1 to 5 zones");
                }
                self.op(Op::LockZones);
                put_smart(&mut self.out, n as u16 | whose << 8 | if up_to { 0x1000 } else { 0 });
                Ok(Ty::Unit)
            }
            "top_of_deck" => {
                self.arity(e, name, args, &[2], "players and a count: top_of_deck($user | $opp, 5)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::TopOfDeck);
                Ok(Ty::Cards)
            }
            "return_to_hand" | "banish" => {
                self.arity(e, name, args, &[1, 2], "the cards and, optionally, an out slot: banish($target.1), return_to_hand(all(monster, $user.monster_zone), 1)")?;
                self.banishing = name == "banish";
                let cards = self.want(&args[0], pred, &[Ty::Cards]);
                self.banishing = false;
                cards?;
                self.op(if name == "banish" { Op::Banish } else { Op::ReturnToHand });
                // Major Riot: how many went back.
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            "change_position" => {
                self.arity(e, name, args, &[1], "the cards and the position: change_position($target.1, position = attack)")?;
                if position == op::position::CHOOSE {
                    return self.err(&e.pos, "`change_position` needs `position = attack` or `position = defense`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::ChangePosition);
                put_smart(&mut self.out, position | if flip_effects { 0 } else { op::POSITION_QUIET });
                Ok(Ty::Cards)
            }
            // Mystic Probe: negated for the rest of the turn.
            "negate" => {
                self.arity(e, name, args, &[1], "cards and how long: negate(all(spell & continuous, $user.spell_trap_zone), until = end_of_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`negate` needs `until = end_of_turn`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::NegateTurn);
                Ok(Ty::Unit)
            }
            // Cold Wave.
            "no_spell_traps" => {
                self.arity(e, name, args, &[1], "players: no_spell_traps($user | $opp) (till the user's next turn)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NoSpellTraps);
                Ok(Ty::Unit)
            }
            // Mesmeric Control.
            "no_position_changes" => {
                self.arity(e, name, args, &[1], "players: no_position_changes($opp) (during their next turn)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NoPositionChanges);
                Ok(Ty::Unit)
            }
            // Reverse Trap.
            "reverse_atk_def" => {
                self.arity(e, name, args, &[0], "nothing: reverse_atk_def() (until the End Phase)")?;
                self.op(Op::ReverseAtkDef);
                Ok(Ty::Unit)
            }
            "start_of_main_phase_1" => {
                self.arity(e, name, args, &[0], "nothing: start_of_main_phase_1() holds in Main Phase 1 while nothing was done yet in it")?;
                self.op(Op::PhaseStart);
                Ok(Ty::Bool)
            }
            "keep_position" => {
                self.arity(e, name, args, &[1], "monsters and how long: keep_position(this, until = end_of_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`keep_position` needs `until = end_of_turn` or `until = end_of_next_turn`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.int(if until.as_deref() == Some("end_of_next_turn") { 1 } else { 0 });
                self.op(Op::KeepPosition);
                Ok(Ty::Unit)
            }
            // The cards drawn go in the out slot (Hiro's Shadow Scout).
            "draw" => {
                self.arity(e, name, args, &[2, 3], "a player, a count and an out slot: draw($user, 2), draw($opp, 3, 1)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::Draw);
                if let Some(s) = args.get(2) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            // Sword Hunter, Relinquished: monsters equipped to a monster.
            "equip_monster" => {
                let pos = positional(args);
                let usage = "monsters, the monster, and ATK and DEF or `original = true`: equip_monster(destroyed_by_battle(this), this, 200, 0), equip_monster($target.1, this, original = true)";
                match (pos.as_slice(), monster_original) {
                    ([cards, to], true) => {
                        self.want(cards, pred, &[Ty::Cards])?;
                        self.want(to, pred, &[Ty::Cards])?;
                        self.int(0);
                        self.int(0);
                    }
                    ([cards, to, atk, def], false) => {
                        self.want(cards, pred, &[Ty::Cards])?;
                        self.want(to, pred, &[Ty::Cards])?;
                        self.want(atk, pred, &[Ty::Int])?;
                        self.want(def, pred, &[Ty::Int])?;
                    }
                    _ => return self.err(&e.pos, usage),
                }
                self.op(Op::EquipMonster);
                put_smart(
                    &mut self.out,
                    if monster_original { op::EQUIP_MONSTER_ORIGINAL } else { 0 } | if monster_control { op::EQUIP_MONSTER_CONTROL } else { 0 },
                );
                Ok(Ty::Cards)
            }
            "destroyed_in_battle" | "sent_by_opponent" | "destroyed_by_opponent" => {
                self.arity(e, name, args, &[1], "players: destroyed_in_battle($user), sent_by_opponent($user), destroyed_by_opponent($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(match name {
                    "destroyed_in_battle" => Op::DestroyedInBattle,
                    "sent_by_opponent" => Op::SentByOpponent,
                    _ => Op::DestroyedByOpponent,
                });
                Ok(Ty::Cards)
            }
            // Deal of Phantom: cards kept as the effect is activated.
            "keep" => {
                self.arity(e, name, args, &[2], "the cards and an out slot: keep(all(monster, $user.graveyard), 1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                let n = self.slot(&args[1])?;
                self.store_out(n);
                Ok(Ty::Cards)
            }
            "place_face_up" => {
                self.arity(e, name, args, &[1], "the cards: place_face_up(select(name == spirit_message_i, 1, $user.hand | $user.deck))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::PlaceFaceUp);
                Ok(Ty::Cards)
            }
            "collect_equips" | "change_attacker" | "destroy_at_damage_step_end" => {
                self.arity(e, name, args, &[1], "a monster: collect_equips($target.1), change_attacker($target.1), destroy_at_damage_step_end($target.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(match name {
                    "collect_equips" => Op::CollectEquips,
                    "change_attacker" => Op::ChangeAttacker,
                    _ => Op::DestroyAtDamageEnd,
                });
                Ok(if name == "destroy_at_damage_step_end" { Ty::Unit } else { Ty::Cards })
            }
            "controller_turns_equipped" => {
                self.arity(e, name, args, &[1], "an Equip Card: controller_turns_equipped(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::HostTurns);
                Ok(Ty::Int)
            }
            "destroyed_by_battle" | "equips_of" => {
                self.arity(e, name, args, &[1], "a monster: destroyed_by_battle(this), equips_of(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(if name == "equips_of" { Op::EquipsOf } else { Op::BattleKills });
                Ok(Ty::Cards)
            }
            // DNA Surgery's Type, 7 Completed's ATK or DEF. Abyssal
            // Designator's Type, after its Attribute: `declare_second`.
            "declare" | "declare_second" => {
                let (kind, options) = match args.as_slice() {
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "race" => (op::declare::RACE, String::new()),
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "attribute" => (op::declare::ATTRIBUTE, String::new()),
                    // Abyssal Designator: DIVINE and Divine-Beast too.
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "any_race" => (op::declare::RACE | op::declare::ANY, String::new()),
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "any_attribute" => (op::declare::ATTRIBUTE | op::declare::ANY, String::new()),
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "card_name" => (op::declare::CARD_NAME, String::new()),
                    // Skull Lair: a Level on the field, up to `max`.
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "level" => {
                        let Some(max) = &declare_max else { return self.err(&e.pos, "`declare(level)` needs `max = n`: declare(level, max = count(monster, $user.graveyard))") };
                        self.want(max, pred, &[Ty::Int])?;
                        (op::declare::LEVEL, String::new())
                    }
                    // Blast Magician: how many Spell Counters, up to `max`.
                    [Expr { kind: ExprKind::Ident(w), .. }] if w == "count" => {
                        let Some(max) = &declare_max else { return self.err(&e.pos, "`declare(count)` needs `max = n`: declare(count, max = this.spell_counters)") };
                        self.want(max, pred, &[Ty::Int])?;
                        (op::declare::COUNT, String::new())
                    }
                    opts if opts.len() >= 2 && opts.iter().all(|o| matches!(o.kind, ExprKind::Str(_))) => {
                        let labels: Vec<&str> = opts
                            .iter()
                            .map(|o| match &o.kind {
                                ExprKind::Str(s) => s.as_str(),
                                _ => "",
                            })
                            .collect();
                        (op::declare::OPTION, labels.join("|"))
                    }
                    _ => return self.err(&e.pos, "`declare` takes `race`, `attribute`, `card_name`, or 2 or more options: declare(race), declare(\"ATK\", \"DEF\")"),
                };
                // Ordeal of a Traveler: the opponent calls 1 of the options.
                // DNA Checkup: the opponent declares a Type or Attribute (twice).
                if by_opp && !pair && (kind == op::declare::CARD_NAME || kind == op::declare::LEVEL) {
                    return self.err(&e.pos, "`by = $opp` alone goes with options, a Type or an Attribute: declare(\"Monster\", \"Spell\", \"Trap\", by = $opp)");
                }
                if pair && (!by_opp || kind == op::declare::OPTION || kind == op::declare::CARD_NAME) {
                    return self.err(&e.pos, "`pick = 2` goes with `by = $opp`, declaring a Type or Attribute");
                }
                if kind & op::declare::ANY != 0 && (pair || by_opp) {
                    return self.err(&e.pos, "`any_race` and `any_attribute` are declared by the card's player");
                }
                if name == "declare_second" && (pair || kind == op::declare::LEVEL || kind == op::declare::COUNT || kind == op::declare::CARD_NAME) {
                    return self.err(&e.pos, "`declare_second` takes `race`, `attribute` or options, declared by the card's player (`by = $opp`: by their opponent, another one than the first)");
                }
                self.op(Op::Declare);
                put_smart(&mut self.out, kind | if pair { op::declare::PAIR_BY_OPP } else if by_opp { op::declare::BY_OPP } else { 0 } | if name == "declare_second" { op::declare::SECOND } else { 0 });
                put_str(&mut self.out, &options);
                Ok(Ty::Int)
            }
            "declared" => {
                self.arity(e, name, args, &[0], "nothing: declared() is what this card declared")?;
                self.op(Op::Declared);
                Ok(Ty::Int)
            }
            // Invader of the Throne.
            "switch_control" => {
                self.arity(e, name, args, &[2], "two monsters, of different players: switch_control(this, select(monster, 1, $opp.monster_zone, select = true))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Cards])?;
                self.op(Op::SwitchControl);
                Ok(Ty::Unit)
            }
            "battle_phase" => {
                self.arity(e, name, args, &[0, 1], "nothing: battle_phase() holds in the Battle Phase; battle_phase($opp) in theirs")?;
                if let Some(p) = args.first() {
                    self.want(p, pred, &[Ty::Players])?;
                }
                self.op(Op::InBattlePhase);
                put_smart(&mut self.out, args.len() as u16);
                Ok(Ty::Bool)
            }
            "main_phase" => {
                self.arity(e, name, args, &[0, 1], "nothing: main_phase() holds in a Main Phase; main_phase($user) in yours")?;
                if let Some(p) = args.first() {
                    self.want(p, pred, &[Ty::Players])?;
                }
                self.op(Op::InMainPhase);
                put_smart(&mut self.out, args.len() as u16);
                Ok(Ty::Bool)
            }
            // Multiply, Jam Breeding Machine: `summon_tokens(kuriboh_token,
            // free_zones($user), position = defense, tribute_summon = false)`.
            "summon_tokens" => {
                let [Expr { kind: ExprKind::Ident(t), pos }, n] = args.as_slice() else {
                    return self.err(&e.pos, "the Token and how many: summon_tokens(slime_token, 1, position = attack)");
                };
                if position == op::position::CHOOSE {
                    return self.err(&e.pos, "`summon_tokens` needs `position = attack` or `position = defense`");
                }
                let code = self.idents.code(t).map_or_else(|m| self.err(pos, m), Ok)?;
                // What the Tokens are given comes first.
                let value = |what: &str| given.iter().find(|(n, _)| *n == what).map(|(_, v)| (*v).clone());
                match (value("atk"), value("def")) {
                    (Some(atk), Some(def)) => {
                        self.call(e, "next_token_stats", &[atk, def], pred)?;
                    }
                    (None, None) => {}
                    _ => return self.err(&e.pos, "give the Tokens both `atk` and `def`"),
                }
                for (what, f) in [("level", "next_token_level"), ("race", "next_token_race"), ("attribute", "next_token_attribute"), ("leave_damage", "next_token_leave_damage")] {
                    if let Some(v) = value(what) {
                        self.call(e, f, &[v], pred)?;
                    }
                }
                self.want(n, pred, &[Ty::Int])?;
                self.op(Op::SummonTokens);
                put_u32(&mut self.out, code);
                put_smart(&mut self.out, position | if tribute_summon { 0 } else { op::TOKENS_NO_TRIBUTE_SUMMON } | if not_this_turn { op::TOKENS_NO_TRIBUTE_SUMMON_THIS_TURN } else { 0 } | if to_opponent { op::TOKENS_TO_OPPONENT } else { 0 });
                Ok(Ty::Cards)
            }
            // Soul Exchange.
            "tribute_as_own" => {
                self.arity(e, name, args, &[1], "the opponent's monsters: tribute_as_own($target.1) (the user may and must Tribute them this turn)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::TributeAsOwn);
                Ok(Ty::Unit)
            }
            "no_battle_phase" => {
                self.arity(e, name, args, &[1], "players: no_battle_phase($user) (they can't conduct their Battle Phase this turn)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NoBattlePhase);
                Ok(Ty::Unit)
            }
            "had_battle_phase" => {
                self.arity(e, name, args, &[1], "players: had_battle_phase($user) holds once they conducted a Battle Phase this turn")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::HadBattlePhase);
                Ok(Ty::Bool)
            }
            // Dark Magic Curtain.
            "levels_of" => {
                self.arity(e, name, args, &[1], "cards: levels_of(all(face_up, $opp.monster_zone)) (a set of Levels; as select's count, exactly one of them)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::LevelsOf);
                Ok(Ty::Int)
            }
            "force_activate" => {
                self.arity(e, name, args, &[1], "Set cards: force_activate($target.1) (a Trap that can be activated is; one that can't is destroyed)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::ForceActivate);
                Ok(Ty::Unit)
            }
            "graveyard_banish_from_field" => {
                self.arity(e, name, args, &[1], "players: graveyard_banish_from_field($user) (till the turn ends they banish monsters they control instead of from a GY)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::GraveBanishFromField);
                Ok(Ty::Unit)
            }
            "banish_source" => {
                self.arity(e, name, args, &[1], "zones: banish_source($user.graveyard) (the user's Monster Zone instead under Spirit Elimination)")?;
                self.want(&args[0], pred, &[Ty::Zones])?;
                self.op(Op::SwapGraveField);
                Ok(Ty::Zones)
            }
            "no_summons" => {
                self.arity(e, name, args, &[1], "players: no_summons($user) (they can't Summon but can Normal Set, till the turn ends)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NoSummons);
                Ok(Ty::Unit)
            }
            "has_summoned" => {
                self.arity(e, name, args, &[1], "players: has_summoned($user) holds when they Normal, Flip or Special Summoned this turn")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::HasSummoned);
                Ok(Ty::Bool)
            }
            "can_normal_summon" => {
                self.arity(e, name, args, &[1], "players: can_normal_summon($user) holds when they have a monster in hand to Normal Summon or Set")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::CanNormalSummon);
                Ok(Ty::Bool)
            }
            "normal_summon_or_set" => {
                self.arity(e, name, args, &[1], "players: normal_summon_or_set($user) lets them Normal Summon or Set 1 monster after the chain")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NormalSummonOrSet);
                Ok(Ty::Unit)
            }
            // `special_summon(filter, count, zones)` (rule `special-summon-forms`): pick from the
            // zones as it resolves, then summon them.
            "special_summon" if args.len() == 3 => {
                self.cards_in(&args[2])?;
                self.filter(&args[0])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::Select);
                put_smart(&mut self.out, 0);
                self.op(Op::SpecialSummon);
                put_smart(&mut self.out, position | if to_owner { op::SUMMON_TO_OWNER } else { 0 } | if as_before { op::SUMMON_AS_BEFORE } else { 0 } | if ignore_conditions { op::SUMMON_IGNORE_CONDITIONS } else { 0 });
                Ok(Ty::Cards)
            }
            "special_summon" | "flip" | "reveal" | "look" => {
                self.arity(e, name, args, if name == "reveal" { &[1, 2] } else { &[1] }, "the cards, or a filter, a count and zones: special_summon($target.1); reveal(cards[, out slot]); look(cards)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                // Cyber Jar: what was revealed, kept.
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                self.op(match name {
                    "special_summon" => Op::SpecialSummon,
                    "flip" => Op::Flip,
                    "look" => Op::Look,
                    _ => Op::Reveal,
                });
                if name == "special_summon" {
                    put_smart(&mut self.out, position | if to_owner { op::SUMMON_TO_OWNER } else { 0 } | if as_before { op::SUMMON_AS_BEFORE } else { 0 } | if ignore_conditions { op::SUMMON_IGNORE_CONDITIONS } else { 0 });
                }
                if name == "flip" {
                    put_smart(&mut self.out, if flip_effects { 0 } else { op::FLIP_QUIET });
                }
                Ok(if name == "reveal" || name == "look" { Ty::Unit } else { Ty::Cards })
            }
            "turn_of" => {
                self.arity(e, name, args, &[1], "players: turn_of($opp) holds during their turn")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::TurnOf);
                Ok(Ty::Bool)
            }
            "turn_player" => {
                self.arity(e, name, args, &[0], "nothing: turn_player() is the player whose turn it is")?;
                self.op(Op::TurnPlayer);
                Ok(Ty::Players)
            }
            "skip_next" => {
                self.arity(e, name, args, &[2], "players and a phase: skip_next($opp, draw_phase)")?;
                let ExprKind::Ident(p) = &args[1].kind else { return self.err(&args[1].pos, "a phase: draw_phase, standby_phase, main_phase_1 or battle_phase, or turn") };
                let Some(&(_, phase)) = op::phase::NAMES.iter().find(|(n, _)| n == p) else {
                    return self.err(&args[1].pos, "a phase: draw_phase, standby_phase, main_phase_1 or battle_phase, or turn");
                };
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::SkipNext);
                put_smart(&mut self.out, phase);
                Ok(Ty::Unit)
            }
            "set_card" => {
                self.arity(e, name, args, &[1], "Spells/Traps in the hand: set_card(select(spell | trap, 1, $user.hand, select = true))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::SetCard);
                Ok(Ty::Cards)
            }
            "equip" => {
                self.arity(e, name, args, &[3], "a monster, ATK and DEF: equip($target.1, 300, 300)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.want(&args[2], pred, &[Ty::Int])?;
                self.op(Op::Equip);
                put_smart(&mut self.out, if original { op::EQUIP_ORIGINAL } else { 0 } | tie);
                Ok(Ty::Unit)
            }
            // Attached, not an Equip Card (Spellbinding Circle): `equip`
            // with no ATK/DEF.
            "link" => {
                self.arity(e, name, args, &[1], "a monster: link($target.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.int(0);
                self.int(0);
                self.op(Op::Equip);
                put_smart(&mut self.out, op::EQUIP_LINK | tie);
                Ok(Ty::Unit)
            }
            "gain_lp" | "damage" => {
                self.arity(e, name, args, &[2], "a player and an amount: damage($opp, 200)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(if name == "gain_lp" { Op::GainLp } else { Op::Damage });
                Ok(Ty::Unit)
            }
            "discard" | "tribute" | "take_control" | "negate_effect" | "negate_activation" | "negate_summon" => {
                self.arity(e, name, args, &[1, 2], "the cards and, optionally, an out slot: discard(select(card, 1, $user.hand))")?;
                self.tributing = name == "tribute";
                let cards = self.want(&args[0], pred, &[Ty::Cards]);
                self.tributing = false;
                cards?;
                self.op(match name {
                    "discard" => Op::Discard,
                    "tribute" => Op::Tribute,
                    "take_control" if until.as_deref() == Some("battle_phase_end") => Op::TakeControlBattle,
                    "take_control" if until.as_deref() == Some("your_end_phase") => Op::TakeControlYours,
                    "take_control" if until.is_none() => Op::TakeControlKeep,
                    "take_control" => Op::TakeControl,
                    "negate_activation" => Op::NegateActivation,
                    "negate_summon" => Op::NegateSummon,
                    _ => Op::NegateEffect,
                });
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            // Ancient Lamp.
            "battle_own_monster" => {
                self.arity(e, name, args, &[1], "a monster of the attacker's controller: battle_own_monster($target.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::BattleOwn);
                Ok(Ty::Cards)
            }
            // Mystical Refpanel.
            "apply_to_other_player" => {
                self.arity(e, name, args, &[1], "the activated card: apply_to_other_player($event.card)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::ApplyToOther);
                Ok(Ty::Unit)
            }
            "cannot_activate" => {
                self.arity(e, name, args, &[2], "players and cards, whose names they can't activate this turn: cannot_activate($user, $out.1)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Cards])?;
                self.op(Op::CannotActivate);
                Ok(Ty::Unit)
            }
            "pay_lp" => {
                self.arity(e, name, args, &[2], "a player and an amount, or `half`: pay_lp($user, 1000), pay_lp($user, half)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                let half = matches!(&args[1].kind, ExprKind::Ident(h) if h == "half");
                if half {
                    self.int(0);
                } else {
                    self.want(&args[1], pred, &[Ty::Int])?;
                }
                self.op(Op::PayLp);
                put_smart(&mut self.out, if half { op::PAY_LP_HALF } else { 0 });
                Ok(Ty::Unit)
            }
            "destroy_instead" => {
                self.arity(e, name, args, &[1], "`this`: destroy_instead(this)")?;
                if !matches!(&args[0].kind, ExprKind::Ident(t) if t == "this") {
                    return self.err(&args[0].pos, "`destroy_instead` takes `this`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::DestroyInstead);
                Ok(Ty::Unit)
            }
            "cannot_be_destroyed_by_answered" => {
                self.arity(e, name, args, &[1], "players: cannot_be_destroyed_by_answered($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NotDestroyedByAnswered);
                Ok(Ty::Unit)
            }
            "random" => {
                self.arity(e, name, args, &[3], "a filter, a count and zones: random(card, 1, $opp.hand)")?;
                self.cards_in(&args[2])?;
                self.filter(&args[0])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::Random);
                Ok(Ty::Cards)
            }
            "reorder_deck_top" => {
                self.arity(e, name, args, &[2], "a player and a count: reorder_deck_top($user, 5)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::ReorderDeckTop);
                Ok(Ty::Unit)
            }
            // Copycat: final ATK and DEF, while it stays face-up.
            "set_stats" => {
                self.arity(e, name, args, &[3], "monsters, an ATK and a DEF: set_stats(this, $target.1.original_atk, $target.1.original_def)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.want(&args[2], pred, &[Ty::Int])?;
                self.op(Op::SetStats);
                Ok(Ty::Unit)
            }
            "set_atk" => {
                self.arity(e, name, args, &[2], "monsters and an ATK: set_atk($target.1, 0, until = damage_calculation)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`set_atk` needs `until = damage_calculation`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(match until.as_deref() {
                    Some("end_of_turn") => Op::SetAtkTurn,
                    Some("battle_phase_end") => Op::SetAtkBattle,
                    _ => Op::SetAtk,
                });
                Ok(Ty::Unit)
            }
            "ask" => {
                let [Expr { kind: ExprKind::Str(q), .. }] = args.as_slice() else {
                    return self.err(&e.pos, "`ask` takes the question: ask(\"Pay 100 LP to keep Messenger of Peace?\")");
                };
                self.op(if by_opp { Op::AskOpp } else { Op::Ask });
                put_str(&mut self.out, q);
                Ok(Ty::Bool)
            }
            "to_deck" => {
                self.arity(e, name, args, &[1, 2], "the cards, and an out slot: to_deck($out.1), to_deck(all(card, $user.hand), 2) (their Decks are shuffled)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(if to_owner { Op::ToOppDeck } else { Op::ToDeck });
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            "lp" => {
                self.arity(e, name, args, &[1], "a player: lp($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::Lp);
                Ok(Ty::Int)
            }
            "boost" => {
                self.arity(e, name, args, &[3], "cards, ATK and DEF: boost($target.1, 700, 0, until = end_of_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`boost` as a step needs `until = end_of_turn` (a lasting one goes in `continuous:`)");
                }
                // Past this turn.
                if let Some(u) = until.as_deref().filter(|u| *u != "end_of_turn") {
                    // Half or Nothing: worked out once, as it resolves.
                    if u != "battle_phase_end" && [&args[1], &args[2]].iter().any(|a| mentions(a, "atk") || mentions(a, "def")) {
                        return self.err(&e.pos, "a lasting `boost` can't read ATK or DEF (except `until = battle_phase_end`)");
                    }
                    self.int(match u {
                        "face_up" => 1,
                        "battle_phase_end" => 2,
                        "damage_calculation" => 3,
                        // Juragedo: through the turn after this one.
                        "end_of_next_turn" => 4,
                        // While face-up, gone for good once its own effects
                        // are negated (The Winged Dragon of Ra).
                        "negated" => 5,
                        // Dominoes: through its player's next turn.
                        "end_of_your_next_turn" => 6,
                        _ => 0,
                    });
                    self.want(&args[0], pred, &[Ty::Cards])?;
                    self.op(Op::BoostLasting);
                    self.per_card(&args[1], Ty::Int);
                    self.per_card(&args[2], Ty::Int);
                    return Ok(Ty::Unit);
                }
                // Each card's numbers are worked out for it (Limiter
                // Removal's `atk` doubles each one's ATK).
                self.want(&args[0], pred, &[Ty::Cards])?;
                // A number read from the card's own ATK or DEF is a
                // multiplication (Reverse Trap leaves it alone).
                let scaled = [&args[1], &args[2]].iter().any(|a| mentions(a, "atk") || mentions(a, "def"));
                self.op(if scaled { Op::BoostScaled } else { Op::BoostTurn });
                self.per_card(&args[1], Ty::Int);
                self.per_card(&args[2], Ty::Int);
                Ok(Ty::Unit)
            }
            "call_coin" => {
                self.arity(e, name, args, &[0], "nothing: call_coin() has the player call a coin toss, true if they called it right")?;
                self.op(Op::CallCoin);
                Ok(Ty::Bool)
            }
            "sum" => {
                self.arity(e, name, args, &[2, 3], "a property and cards, or a property, a filter and zones: sum(atk, $out.1)")?;
                let prop = self.prop_index(&args[0])?;
                if args.len() == 3 {
                    self.cards_in(&args[2])?;
                    self.filter(&args[1])?;
                } else {
                    self.want(&args[1], pred, &[Ty::Cards])?;
                }
                self.op(Op::Sum);
                put_smart(&mut self.out, prop | if face_up { op::SUM_FACE_UP } else { 0 });
                Ok(Ty::Int)
            }
            // Any Ritual Monster the filter holds for, the Levels Tributed
            // exactly its own (Contract with the Abyss, Earth Chant): picked in
            // the hand, or where a sigil lets Ritual Spells reach.
            "ritual_summon" if all_args.len() == 2 => {
                self.arity(e, name, args, &[1], "a filter: ritual_summon(attribute == DARK, exact = true)")?;
                let pos = &e.pos;
                let ident = |s: &str| Expr { kind: ExprKind::Ident(s.into()), pos: pos.clone() };
                self.cards_in(&Expr { kind: ExprKind::Call("ritual_sources".into(), Vec::new()), pos: pos.clone() })?;
                self.filter(&Expr { kind: ExprKind::Binary(BinOp::And, Box::new(ident("ritual_ready")), Box::new(args[0].clone())), pos: pos.clone() })?;
                self.int(1);
                self.op(Op::Select);
                put_smart(&mut self.out, 0);
                self.op(Op::RitualSummon);
                Ok(Ty::Cards)
            }
            "ritual_summon" => {
                self.arity(e, name, args, &[1], "the Ritual Monster: ritual_summon(black_luster_soldier)")?;
                let ExprKind::Ident(m) = &args[0].kind else { return self.err(&args[0].pos, "the Ritual Monster's name") };
                let code = self.idents.code(m).map_or_else(|x| self.err(&args[0].pos, x), Ok)?;
                self.op(Op::CardCode);
                put_u32(&mut self.out, code);
                self.op(Op::RitualSummon);
                Ok(Ty::Cards)
            }
            "lose_lp" => {
                self.arity(e, name, args, &[2], "a player and an amount: lose_lp($user, 300)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.op(Op::LoseLp);
                Ok(Ty::Unit)
            }
            "toss_coins" => {
                self.arity(e, name, args, &[1], "how many coins: toss_coins(3) gives how many came up Heads")?;
                self.want(&args[0], pred, &[Ty::Int])?;
                self.op(Op::TossCoins);
                Ok(Ty::Int)
            }
            "roll_die" => {
                self.arity(e, name, args, &[0], "nothing: roll_die() rolls a six-sided die, and rolled() is the result")?;
                // Needle Wall: "If the result is 6, roll again."
                match roll_again {
                    Some(n) => {
                        self.op(Op::RollDieAgain);
                        put_smart(&mut self.out, n);
                    }
                    None if by_opp => self.op(Op::RollDieByOpp),
                    None => self.op(Op::RollDie),
                }
                Ok(Ty::Int)
            }
            "rolled" => {
                self.arity(e, name, args, &[0], "nothing: rolled() is the result of this resolution's roll_die()")?;
                self.op(Op::Rolled);
                Ok(Ty::Int)
            }
            // Crush Card Virus: no damage at all, through the next turn.
            "no_damage" => {
                self.arity(e, name, args, &[1], "players: no_damage($opp, until = end_of_next_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`no_damage` needs `until = end_of_next_turn`");
                }
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::NoDamageUntil);
                Ok(Ty::Unit)
            }
            "hand_revealed" => {
                self.arity(e, name, args, &[1], "players: hand_revealed($opp) holds while their hand is shown (The Eye of Truth)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::HandRevealed);
                Ok(Ty::Bool)
            }
            "no_battle_damage" => {
                self.arity(e, name, args, &[1], "a player: no_battle_damage($user), or for the turn no_battle_damage($user, until = end_of_turn)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(if until.is_some() { Op::NoBattleDamageTurn } else { Op::NoBattleDamage });
                Ok(Ty::Unit)
            }
            // Waboku: as a step, for the turn (a lasting
            // `cannot_be_destroyed_by_battle(<condition>)` is a rule).
            "cannot_be_destroyed_by_battle" => {
                self.arity(e, name, args, &[1], "players, for the turn: cannot_be_destroyed_by_battle($user, until = end_of_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "as a step, `cannot_be_destroyed_by_battle` needs `until = end_of_turn` (a lasting one goes in `continuous:`)");
                }
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::BattleProofTurn);
                Ok(Ty::Unit)
            }
            // Last Will.
            // Sinister Serpent: its `from: later;` effect, then.
            "at_draw_phase" => {
                self.arity(e, name, args, &[1], "a player: at_draw_phase($opp) (the card's `from: later;` effect resolves at the start of their next Draw Phase, before the draw)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::LaterDraw);
                Ok(Ty::Unit)
            }
            "set_base_stats" => {
                self.arity(e, name, args, &[3], "monsters, an ATK and a DEF: set_base_stats(special_summon(this), 1000, 1000)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.want(&args[1], pred, &[Ty::Int])?;
                self.want(&args[2], pred, &[Ty::Int])?;
                self.op(Op::SetBaseStats);
                Ok(Ty::Unit)
            }
            "register_battle_damage" | "add_shield" | "last_turn" => {
                self.arity(e, name, args, &[1], "cards: register_battle_damage($target.1); add_shield($target.1); last_turn($out.1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(match name {
                    "add_shield" => Op::AddShield,
                    "last_turn" => Op::LastTurn,
                    _ => Op::RegisterBattleDamage,
                });
                Ok(Ty::Unit)
            }
            "destroy_battled_at_battle_end" => {
                self.arity(e, name, args, &[0], "nothing: destroy_battled_at_battle_end()")?;
                self.op(Op::StruggleEnd);
                Ok(Ty::Unit)
            }
            "battle_damage_amount" => {
                self.arity(e, name, args, &[1], "a player: battle_damage_amount($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::BattleDamageAmount);
                Ok(Ty::Int)
            }
            "main_phase_1" => {
                self.arity(e, name, args, &[0], "nothing: main_phase_1()")?;
                self.op(Op::InMainPhase1);
                Ok(Ty::Bool)
            }
            "at_end_phase" | "at_end_phase_this_turn" => {
                self.arity(e, name, args, &[1], "a player: at_end_phase($opp) (the card's `from: later;` effect resolves at the start of their next End Phase); at_end_phase_this_turn($user): in this turn's")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(if name == "at_end_phase" { Op::Later } else { Op::LaterThisTurn });
                Ok(Ty::Unit)
            }
            "grant_this_turn" => {
                self.arity(e, name, args, &[0], "nothing: grant_this_turn() (the card's `from: granted;` effect)")?;
                self.op(Op::Grant);
                Ok(Ty::Unit)
            }
            "monster_sent_to_graveyard" => {
                self.arity(e, name, args, &[1], "players: monster_sent_to_graveyard($user) holds when a monster on their field went to their GY this turn")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::LostMonster);
                Ok(Ty::Bool)
            }
            "end_battle_phase" => {
                self.arity(e, name, args, &[0], "nothing: end_battle_phase()")?;
                self.op(Op::EndBattlePhase);
                Ok(Ty::Unit)
            }
            "give_control" | "to_deck_top" => {
                self.arity(e, name, args, &[1], "the cards: give_control(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(if name == "give_control" { Op::GiveControl } else { Op::ToDeckTop });
                Ok(Ty::Cards)
            }
            "swap_atk_def" => {
                self.arity(e, name, args, &[1], "monsters: swap_atk_def(all(face_up, $user.monster_zone | $opp.monster_zone), until = end_of_turn)")?;
                if until.is_none() {
                    return self.err(&e.pos, "`swap_atk_def` needs `until = end_of_turn`");
                }
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::SwapAtkDef);
                Ok(Ty::Unit)
            }
            "add_counter" | "to_deck_bottom" | "destroy_at_battle_end" | "to_other_hand" => {
                self.arity(e, name, args, &[1], "the cards: add_counter(this), to_deck_bottom(select(card, 2, $user.hand, up_to = true))")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(match name {
                    "add_counter" => Op::AddCounter,
                    "to_deck_bottom" => Op::ToDeckBottom,
                    "to_other_hand" => Op::ToOtherHand,
                    _ => Op::DestroyAtBattleEnd,
                });
                Ok(Ty::Unit)
            }
            // De-Fusion: kept in an out slot before the monster leaves.
            "fusion_materials" => {
                self.arity(e, name, args, &[1, 2], "the Fusion Monster and, optionally, an out slot: fusion_materials($target.1, 1)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::FusionMaterials);
                if let Some(s) = args.get(1) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(Ty::Cards)
            }
            "counters" => {
                self.arity(e, name, args, &[1], "the cards: counters(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::Counters);
                Ok(Ty::Int)
            }
            "last_battle_damage" => {
                self.arity(e, name, args, &[1], "a player: last_battle_damage($opp)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::LastBattleDamage);
                Ok(Ty::Int)
            }
            "negate_attack" => {
                self.arity(e, name, args, &[0], "nothing: negate_attack() negates the attack being declared")?;
                self.op(Op::NegateAttack);
                Ok(Ty::Unit)
            }
            "damage_step" => {
                self.arity(e, name, args, &[0], "nothing: damage_step() holds in a battle's Damage Step, up to damage calculation")?;
                self.op(Op::DamageStep);
                Ok(Ty::Bool)
            }
            "shuffle_deck" => {
                self.arity(e, name, args, &[1], "a player: shuffle_deck($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::ShuffleDeck);
                Ok(Ty::Unit)
            }
            "special_summon_at_standby" => {
                self.arity(e, name, args, &[1], "the cards: special_summon_at_standby(this, position = defense)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::SummonAtStandby);
                put_smart(&mut self.out, u16::from(position == op::position::DEFENSE) + 2 * u16::from(next_turn_standby));
                Ok(Ty::Unit)
            }
            "mark" | "unmark" => {
                self.arity(e, name, args, &[1], "the cards: mark(this), unmark(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(if name == "mark" { Op::Mark } else { Op::Unmark });
                Ok(Ty::Unit)
            }
            "marked" => {
                self.arity(e, name, args, &[1], "the cards: marked(this)")?;
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::Marked);
                Ok(Ty::Bool)
            }
            "takes_battle_damage" => {
                self.arity(e, name, args, &[1], "a player: takes_battle_damage($user)")?;
                self.want(&args[0], pred, &[Ty::Players])?;
                self.op(Op::TakesBattleDamage);
                Ok(Ty::Bool)
            }
            "standby_phases_equipped" => {
                self.arity(e, name, args, &[0], "nothing: standby_phases_equipped(), in an equip card's boost(equipped, ...)")?;
                self.op(Op::StandbyPhasesEquipped);
                Ok(Ty::Int)
            }
            "if" => self.err(&e.pos, "`if(...)` is a step of `resolve:`, on its own"),
            "win" => self.err(&e.pos, "`win(...)` goes in `continuous:`"),
            "archetype" => {
                self.arity(e, name, args, &[1], "the archetype's name, quoted: archetype(\"Archfiend\")")?;
                if !pred {
                    return self.err(&e.pos, "`archetype` is a card's: use it in a filter, count(archetype(\"Archfiend\"), $user.deck)");
                }
                let ExprKind::Str(a) = &args[0].kind else { return self.err(&args[0].pos, "the archetype's name, quoted: archetype(\"Archfiend\")") };
                self.op(Op::It);
                self.op(Op::Archetype);
                put_str(&mut self.out, a);
                Ok(Ty::Bool)
            }
            "turns_equipped" => {
                self.arity(e, name, args, &[1], "an equip card's name: turns_equipped(cocoon_of_evolution)")?;
                if !pred {
                    return self.err(&e.pos, "`turns_equipped` is a monster's: use it in a filter");
                }
                let ExprKind::Ident(card) = &args[0].kind else { return self.err(&args[0].pos, "a card name") };
                let code = self.idents.code(card).map_or_else(|m| self.err(&args[0].pos, m), Ok)?;
                self.op(Op::It);
                self.op(Op::TurnsEquipped);
                put_u32(&mut self.out, code);
                Ok(Ty::Int)
            }
            // `this_turn(cannot_be_destroyed_by_battle(<filter>))`.
            "this_turn" => {
                // Amazoness Scouts: only the cards it holds for now.
                let (args, current) = match args.as_slice() {
                    [first, Expr { kind: ExprKind::Ident(c), .. }] if c == "current" => (std::slice::from_ref(first), true),
                    _ => (args.as_slice(), false),
                };
                if let [Expr { kind: ExprKind::Call(f, a), .. }] = args
                    && let Some(&(_, kind)) = op::rule::THIS_TURN.iter().find(|(n, _)| n == f)
                    && let [which] = a.as_slice()
                {
                    self.op(Op::TurnRule);
                    put_smart(&mut self.out, kind | if current { op::rule::THIS_TURN_CURRENT } else { 0 });
                    self.per_card(which, Ty::Bool);
                    return Ok(Ty::Unit);
                }
                let known: Vec<&str> = op::rule::THIS_TURN.iter().map(|(n, _)| *n).collect();
                self.err(&e.pos, format!("`this_turn` takes one of {} with a filter: this_turn(piercing(controlled))", known.join(", ")))
            }
            // Dragon Blood Fusion: the filter's Fusion Monster, then the card.
            "lists_as_material" => {
                self.arity(e, name, args, &[1], "a card: select(fusion & lists_as_material($out.1), 1, $user.extra_deck)")?;
                if !pred {
                    return self.err(&e.pos, "`lists_as_material` is a card's: use it in a filter, select(fusion & lists_as_material($out.1), 1, $user.extra_deck)");
                }
                self.op(Op::It);
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::Query);
                put_smart(&mut self.out, op::calls::query("lists_as_material"));
                Ok(Ty::Bool)
            }
            // Level Up!: the filter's card, then the listing cards.
            "listed_by" | "material_listed_on" | "lists_name_of" | "equips_one_of" | "can_be_equipped_with" | "weak_to" => {
                self.arity(e, name, args, &[1], "cards whose `lists:` or `materials:` name it, or that it equips: listed_by($out.1), material_listed_on($event.card)")?;
                if !pred {
                    return self.err(&e.pos, format!("`{name}` is a card's: use it in a filter, select(monster & listed_by($out.1), 1, $user.deck)"));
                }
                self.op(Op::It);
                self.want(&args[0], pred, &[Ty::Cards])?;
                self.op(Op::Query);
                put_smart(&mut self.out, op::calls::query(name));
                Ok(Ty::Bool)
            }
            _ if op::calls::QUERIES.iter().chain(op::calls::ACTS).any(|c| c.0 == name) => {
                let (code, k) = match op::calls::QUERIES.iter().position(|c| c.0 == name) {
                    Some(k) => (Op::Query, k),
                    None => (Op::Act, op::calls::ACTS.iter().position(|c| c.0 == name).expect("checked")),
                };
                let (_, takes, gives) = if code == Op::Query { op::calls::QUERIES[k] } else { op::calls::ACTS[k] };
                let slots = if gives == 'c' { vec![takes.len(), takes.len() + 1] } else { vec![takes.len()] };
                let what: Vec<&str> = takes
                    .chars()
                    .map(|c| match c {
                        'p' => "a player",
                        'c' => "cards",
                        'k' => "a card name",
                        _ => "a number",
                    })
                    .collect();
                self.arity(e, name, args, &slots, &if what.is_empty() { "nothing".to_string() } else { what.join(", ") })?;
                for (a, t) in args.iter().zip(takes.chars()) {
                    self.want(a, pred, match t {
                        'p' => &[Ty::Players],
                        'c' => &[Ty::Cards],
                        'k' => &[Ty::Code],
                        _ => &[Ty::Int],
                    })?;
                }
                self.op(code);
                put_smart(&mut self.out, k as u16);
                if let Some(s) = args.get(takes.len()) {
                    let n = self.slot(s)?;
                    self.store_out(n);
                }
                Ok(match gives {
                    'c' => Ty::Cards,
                    'i' => Ty::Int,
                    'b' => Ty::Bool,
                    'k' => Ty::Code,
                    _ => Ty::Unit,
                })
            }
            "when" => self.err(&e.pos, "`when(...)` goes in `condition:`, on its own"),
            "during" => self.err(&e.pos, "`during(...)` goes in `condition:`, on its own"),
            _ => self.err(
                &e.pos,
                format!(
                    "unknown function `{name}` (known: {})",
                    FUNCTIONS.join(", ")
                ),
            ),
        }
    }

    /// Compile `e`; `pred`: inside a filter, where `face_up` and `atk` are
    /// the tested card's.
    fn expr(&mut self, e: &Expr, pred: bool) -> Result<Ty, Error> {
        match &e.kind {
            ExprKind::Int(n) => {
                self.int(*n);
                Ok(Ty::Int)
            }
            ExprKind::Str(_) => self.err(&e.pos, "strings go only in `label:` and `prompt:`"),
            ExprKind::Ident(name) => {
                let name = name.as_str();
                if name == "this" {
                    self.op(Op::This);
                    return Ok(Ty::Cards);
                }
                // In a filter inside a filter: the outer one's card
                // (Insect Imitation's `level == outer.level + 1`). In a
                // sigil's `per =`, the monster boosted (Unionize).
                if name == "outer" && (pred || self.rogue) {
                    self.op(Op::Outer);
                    return Ok(Ty::Cards);
                }
                if name == "true" || name == "false" {
                    self.int((name == "true") as i64);
                    return Ok(Ty::Bool);
                }
                if let Some(k) = op::test(name) {
                    if !pred {
                        return self.err(&e.pos, format!("`{name}` tests a card: use it in a filter, or as `$target.1.{name}`"));
                    }
                    self.op(Op::It);
                    self.op(Op::Is);
                    put_smart(&mut self.out, k as u16);
                    return Ok(Ty::Bool);
                }
                if let Some(k) = op::prop(name) {
                    if !pred {
                        return self.err(&e.pos, format!("`{name}` is a card's: use it in a filter, or as `$target.1.{name}`"));
                    }
                    self.op(Op::It);
                    self.op(Op::Prop);
                    put_smart(&mut self.out, k as u16);
                    return Ok(if name == "name" || name == "summoned_by" { Ty::Code } else { Ty::Int });
                }
                if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    let Some(v) = constant(name) else { return self.err(&e.pos, format!("unknown constant `{name}`")) };
                    self.int(v as i64);
                    return Ok(Ty::Int);
                }
                let code = match self.idents.name_code(name) {
                    Ok(c) => c,
                    Err(m) => return self.err(&e.pos, m),
                };
                self.op(Op::CardCode);
                put_u32(&mut self.out, code);
                Ok(Ty::Code)
            }
            ExprKind::Var(v) => {
                let n = match v.as_str() {
                    "user" => op::who::USER,
                    "opp" => op::who::OPP,
                    "both" => return self.err(&e.pos, "there is no `$both`: `$user | $opp` (or `$user.monster_zone | $opp.monster_zone`)"),
                    "target" | "out" => return self.err(&e.pos, format!("`${v}` needs a slot: `${v}.1`")),
                    "event" => return self.err(&e.pos, "`$event` needs a field: `$event.card`"),
                    _ => return self.err(&e.pos, format!("unknown variable `${v}`")),
                };
                self.op(Op::Player);
                put_smart(&mut self.out, n);
                Ok(Ty::Players)
            }
            ExprKind::Field(base, f) => {
                if let ExprKind::Var(v) = &base.kind {
                    match v.as_str() {
                        "target" | "out" => {
                            let n = self.slot(&Expr { kind: ExprKind::Int(f.parse().unwrap_or(0)), pos: e.pos.clone() })?;
                            let written = if v == "target" { &self.targets } else { &self.outs };
                            if !written.contains(&n) {
                                return self.err(&e.pos, format!("`${v}.{n}` is read before anything is put in it"));
                            }
                            self.op(if v == "target" { Op::LoadTarget } else { Op::LoadOut });
                            put_smart(&mut self.out, n);
                            return Ok(Ty::Cards);
                        }
                        "event" if f == "card" => {
                            self.op(Op::EventCard);
                            return Ok(Ty::Cards);
                        }
                        // The monsters summoned at the same time (Chain
                        // Destruction's "1 of them").
                        "event" if f == "cards" => {
                            self.op(Op::EventCards);
                            return Ok(Ty::Cards);
                        }
                        "event" if f == "destroys" => {
                            self.op(Op::EventDestroys);
                            return Ok(Ty::Cards);
                        }
                        "event" if self.rogue && f == "by" => {
                            self.op(Op::EventBy);
                            return Ok(Ty::Cards);
                        }
                        "event" if self.rogue && f == "amount" => {
                            self.op(Op::EventAmount);
                            return Ok(Ty::Int);
                        }
                        "event" => return self.err(&e.pos, format!("`$event` has no `{f}` (it has `card`, `cards` and `destroys`; in a sigil or curse, `by` and `amount`)")),
                        _ => {}
                    }
                }
                match self.expr(base, pred)? {
                    Ty::Players if self.rogue && f == "sigil_graveyard" => {
                        self.op(Op::Zone);
                        put_smart(&mut self.out, op::SIGIL_GRAVEYARD_ZONE);
                        if self.banishing {
                            self.op(Op::SwapGraveField);
                        }
                        Ok(Ty::Zones)
                    }
                    Ty::Players => {
                        let Some(k) = op::ZONES.iter().position(|z| z == f) else {
                            return self.err(&e.pos, format!("a player has no `{f}` (zones: {})", op::ZONES.join(", ")));
                        };
                        self.op(Op::Zone);
                        put_smart(&mut self.out, if self.tributing && f == "monster_zone" { op::TRIBUTABLE_ZONE } else { k as u16 });
                        // Spirit Elimination: a GY banish may come from
                        // the field instead.
                        if self.banishing && f == "graveyard" {
                            self.op(Op::SwapGraveField);
                        }
                        Ok(Ty::Zones)
                    }
                    Ty::Cards if f == "controller" => {
                        self.op(Op::Controller);
                        Ok(Ty::Players)
                    }
                    // The monsters they're equipped or linked to (Magical
                    // Labyrinth's Tribute).
                    Ty::Cards if attached(f) => {
                        self.op(Op::AttachedTo);
                        Ok(Ty::Cards)
                    }
                    Ty::Cards => {
                        if let Some(k) = op::prop(f) {
                            self.op(Op::Prop);
                            put_smart(&mut self.out, k as u16);
                            Ok(if f == "name" || f == "summoned_by" { Ty::Code } else { Ty::Int })
                        } else if let Some(k) = op::test(f) {
                            self.op(Op::Is);
                            put_smart(&mut self.out, k as u16);
                            Ok(Ty::Bool)
                        } else {
                            self.err(&e.pos, format!("a card has no `{f}`"))
                        }
                    }
                    t => self.err(&e.pos, format!("{} has no fields", format!("{t:?}").to_lowercase())),
                }
            }
            ExprKind::Call(name, args) => self.call(e, name, args, pred),
            ExprKind::Named(n, _) => self.err(&e.pos, format!("`{n} = ...` goes only in a call's arguments")),
            ExprKind::List(_) => self.err(&e.pos, "a list of steps goes only in `if(...)`"),
            ExprKind::Not(x) => {
                self.want(x, pred, &[Ty::Bool])?;
                self.op(Op::Not);
                Ok(Ty::Bool)
            }
            // `$user | $opp`: one player mask, folded at compile time.
            ExprKind::Binary(BinOp::Or, ..) if let Some(mask) = who_mask(e) => {
                self.op(Op::Player);
                put_smart(&mut self.out, mask);
                Ok(Ty::Players)
            }
            // `count(f, z) > 0` (or `>= 1`, `!= 0`): whether any holds,
            // stopping at the first; `== 0` (or `< 1`): whether none does.
            ExprKind::Binary(op, a, b)
                if let ExprKind::Call(c, args) = &a.kind
                    && c == "count"
                    && args.len() == 2
                    && let Some(any) = match (op, &b.kind) {
                        (BinOp::Gt | BinOp::Ne, ExprKind::Int(0)) | (BinOp::Ge, ExprKind::Int(1)) => Some(true),
                        (BinOp::Eq, ExprKind::Int(0)) | (BinOp::Lt, ExprKind::Int(1)) => Some(false),
                        _ => None,
                    } =>
            {
                self.cards_in(&args[1])?;
                self.op(Op::Exists);
                self.per_card(&args[0], Ty::Bool);
                if !any {
                    self.op(Op::Not);
                }
                Ok(Ty::Bool)
            }
            ExprKind::Binary(op, a, b) => {
                let ta = self.expr(a, pred)?;
                let tb = self.expr(b, pred)?;
                match op {
                    BinOp::And | BinOp::Or => {
                        let union = matches!((ta, tb), (Ty::Zones, Ty::Zones) | (Ty::Cards, Ty::Cards));
                        if *op == BinOp::Or && union {
                            self.op(Op::Union);
                            return Ok(ta);
                        }
                        // Cards in these zones (or among those cards).
                        if *op == BinOp::And && ta == Ty::Cards && matches!(tb, Ty::Zones | Ty::Cards) {
                            self.op(Op::Intersect);
                            return Ok(Ty::Cards);
                        }
                        let ok = matches!((ta, tb), (Ty::Bool, Ty::Bool) | (Ty::Int, Ty::Int));
                        if !ok {
                            return self.err(&e.pos, format!("can't combine {ta:?} and {tb:?}").to_lowercase());
                        }
                        self.op(if *op == BinOp::And { Op::And } else { Op::Or });
                        Ok(ta)
                    }
                    // Cards without others (Painful Choice: `$out.1 - $out.2`).
                    BinOp::Sub if ta == Ty::Cards && tb == Ty::Cards => {
                        self.op(Op::Except);
                        Ok(Ty::Cards)
                    }
                    BinOp::Mul | BinOp::Div | BinOp::Add | BinOp::Sub => {
                        if ta != Ty::Int || tb != Ty::Int {
                            return self.err(&e.pos, format!("can only do arithmetic on numbers, not {ta:?} and {tb:?}").to_lowercase());
                        }
                        self.op(match op {
                            BinOp::Mul => Op::Mul,
                            BinOp::Div => Op::Div,
                            BinOp::Add => Op::Add,
                            _ => Op::Sub,
                        });
                        Ok(Ty::Int)
                    }
                    _ => {
                        // A card's `name` against a card name: `==` and `!=` only.
                        let names = ta == Ty::Code && tb == Ty::Code && matches!(op, BinOp::Eq | BinOp::Ne);
                        if !names && (ta != Ty::Int || tb != Ty::Int) {
                            return self.err(&e.pos, format!("can only compare numbers, not {ta:?} and {tb:?}").to_lowercase());
                        }
                        self.op(match op {
                            BinOp::Eq => Op::Eq,
                            BinOp::Ne => Op::Ne,
                            BinOp::Lt => Op::Lt,
                            BinOp::Le => Op::Le,
                            BinOp::Gt => Op::Gt,
                            _ => Op::Ge,
                        });
                        Ok(Ty::Bool)
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::parser::parse;

    fn idents() -> Idents {
        let mut ids = Idents::default();
        ids.add(61854111, "Legendary Sword");
        ids.add(4206964, "Trap Hole");
        ids.add(66788016, "Fissure");
        ids
    }

    fn compile(src: &str) -> Result<CardCode, Error> {
        let cards = parse("t.ygo", src)?;
        compile_card("t.ygo", &cards[0], &idents())
    }

    #[test]
    fn compiles_an_equip() {
        let c = compile(
            "card legendary_sword { effect { label: \"x\"; resolve: [ target(face_up & race == WARRIOR, 1, $user.monster_zone | $opp.monster_zone, 1, select = true), equip($target.1, 300, 300) ]; } }",
        )
        .unwrap();
        assert_eq!(c.code, 61854111);
        assert!(c.bytes.windows(1).any(|w| w[0] == Op::Target as u8));
    }

    #[test]
    fn an_equips_or_links_monster_is_always_picked() {
        let card = |zone: &str, step: &str, select: &str| {
            format!("card legendary_sword {{ effect {{ resolve: [ target(face_up, 1, $user.{zone}, 1{select}), {step} ]; }} }}")
        };
        for step in ["equip($target.1, 0, 0)", "link($target.1)", "equip(special_summon($target.1, position = attack), 0, 0)"] {
            // On the field, the engine always shows the pick (rule `pick-by-default`).
            assert!(compile(&card("monster_zone", step, "")).is_ok(), "{step}");
            let e = compile(&card("deck", step, "")).unwrap_err();
            assert!(e.msg.contains("select = true"), "{step}: {e}");
            assert!(compile(&card("deck", step, ", select = true")).is_ok(), "{step}");
        }
    }

    #[test]
    fn players_are_a_mask() {
        let both = compile("card legendary_sword { effect { resolve: [ destroy(all(monster, ($user | $opp).monster_zone)) ]; } }").unwrap();
        assert!(both.bytes.windows(2).any(|w| w[0] == Op::Player as u8 && w[1] == 3), "folded to one mask");
        let e = compile("card legendary_sword { effect { resolve: [ destroy(all(monster, $both.monster_zone)) ]; } }").unwrap_err();
        assert!(e.msg.contains("no `$both`"), "{e}");
    }

    #[test]
    fn special_summon_position() {
        let pos = |src: &str| compile(src).map(|c| c.bytes.windows(2).find(|w| w[0] == Op::SpecialSummon as u8).map(|w| w[1]));
        let card = |arg: &str| format!("card legendary_sword {{ effect {{ resolve: [ target(monster, 1, $user.graveyard, 1), special_summon($target.1{arg}) ]; }} }}");
        assert_eq!(pos(&card("")).unwrap(), Some(op::position::CHOOSE as u8));
        assert_eq!(pos(&card(", position = attack")).unwrap(), Some(op::position::ATTACK as u8));
        assert_eq!(pos(&card(", position = defense")).unwrap(), Some(op::position::DEFENSE as u8));
        assert_eq!(pos(&card(", position = set")).unwrap(), Some(op::position::SET as u8));
        assert!(pos(&card(", position = sideways")).unwrap_err().msg.contains("`attack`, `defense`"));
    }

    #[test]
    fn target_select_is_a_flag() {
        let with = compile("card legendary_sword { effect { resolve: [ target(face_up, 1, $user.monster_zone | $opp.monster_zone, 1, select = true), destroy($target.1) ]; } }").unwrap();
        let without = compile("card legendary_sword { effect { resolve: [ target(face_up, 1, $user.monster_zone | $opp.monster_zone, 1), destroy($target.1) ]; } }").unwrap();
        let flag = |c: &CardCode| c.bytes.windows(3).find(|w| w[0] == Op::Target as u8 && w[1] == 1).map(|w| w[2]);
        assert_eq!(flag(&with), Some(op::TARGET_SELECT as u8));
        assert_eq!(flag(&without), Some(0));
        let e = compile("card legendary_sword { effect { resolve: [ target(face_up, 1, $user.monster_zone | $opp.monster_zone, 1, pick = true) ]; } }").unwrap_err();
        assert!(e.msg.contains("no option `pick`"), "{e}");
        let e = compile("card legendary_sword { effect { resolve: [ damage($opp, 1, select = true) ]; } }").unwrap_err();
        assert!(e.msg.contains("no named arguments"), "{e}");
    }

    #[test]
    fn unknown_idents_and_unread_slots_are_errors() {
        let e = compile("card legendary_swrod { effect { resolve: [ damage($opp, 1) ]; } }").unwrap_err();
        assert!(e.msg.contains("legendary_swrod"), "{e}");
        let e = compile("card fissure {\n effect {\n resolve: [ destroy($out.1) ];\n }\n}").unwrap_err();
        assert_eq!(e.line, 3);
        assert!(e.msg.contains("read before"), "{e}");
        let e = compile("card fissure { effect { resolve: [ destroy(face_up) ]; } }").unwrap_err();
        assert!(e.msg.contains("filter"), "{e}");
        let e = compile("card fissure { effect { resolve: [ explode($opp) ]; } }").unwrap_err();
        assert!(e.msg.contains("unknown function"), "{e}");
    }

    #[test]
    fn categories_and_requirements() {
        let src = "card fissure { effect { resolve: [ select(face_up & atk == min(atk, face_up, $opp.monster_zone), 1, $opp.monster_zone, 1), destroy($out.1) ]; } }";
        let cards = parse("t.ygo", src).unwrap();
        assert_eq!(categories(&cards[0].effects[0]), category::DESTROY_OPP);
        assert_eq!(requirements(&cards[0].effects[0].resolve).len(), 1);
    }
}
