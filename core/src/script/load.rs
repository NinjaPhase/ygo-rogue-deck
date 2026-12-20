//! Reading a card's bytecode: decoding instructions, and running the
//! header once at load into what the engine keeps of each effect.

use super::op::{Op, Operand, ROGUE_BASE};
use super::smart::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    Int(i64),
    Code(u32),
    Str(String),
    Addr(u16),
}

impl Arg {
    pub fn int(&self) -> i64 {
        match self {
            Arg::Int(n) => *n,
            Arg::Code(c) => *c as i64,
            Arg::Addr(a) => *a as i64,
            Arg::Str(_) => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    pub at: usize,
    pub op: Op,
    pub args: Vec<Arg>,
}

/// The instruction at `*pos`, moving past it. Rogue opcodes are refused
/// (D40: this build is plain Yu-Gi-Oh).
pub fn decode(code: &[u8], pos: &mut usize) -> Result<Instr, String> {
    let at = *pos;
    let raw = get_smart(code, pos)?;
    if raw >= ROGUE_BASE {
        return Err(format!("Rogue opcode {raw:#06x} at {at}: not in this build"));
    }
    let op = Op::from_u16(raw).ok_or_else(|| format!("unknown opcode {raw:#04x} at {at}"))?;
    let mut args = Vec::new();
    for o in op.operands() {
        args.push(match o {
            Operand::Smart => Arg::Int(get_smart(code, pos)? as i64),
            Operand::Code => Arg::Code(get_u32(code, pos)?),
            Operand::Int32 => Arg::Int(get_u32(code, pos)? as i32 as i64),
            Operand::Str => Arg::Str(get_str(code, pos)?),
            Operand::Addr => Arg::Addr(get_u16(code, pos)?),
        });
    }
    Ok(Instr { at, op, args })
}

/// One effect, as its header describes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectScript {
    pub label: Option<String>,
    pub optional: bool,
    pub prompt: Option<String>,
    /// 0: not given.
    pub speed: u16,
    /// `when(...)`: event, whose, kinds.
    pub trigger: Option<[u16; 3]>,
    pub conditions: Vec<u16>,
    pub requires: Vec<u16>,
    pub category: u16,
    pub activation: Option<u16>,
    pub resolution: u16,
    /// Its resolution changes a player's LP (a player is its target).
    pub player_target: bool,
    /// `lasts:`: End Phases, whose (`who` mask).
    pub lasts: Option<[u16; 2]>,
    /// `continuous:`: kind (`continuous::*`), whose (`who` mask), races
    /// (bits), and its two numbers.
    pub continuous: Vec<(u16, u16, i32, i32, i32)>,
}

/// A card's script: its bytecode and what its header says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardScript {
    pub code: u32,
    pub bytes: Vec<u8>,
    pub lists: Vec<(u32, u16)>,
    pub effects: Vec<EffectScript>,
}

pub fn read_card(bytes: &[u8]) -> Result<CardScript, String> {
    // Every instruction decodes (blocks follow one another).
    let mut instrs = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        instrs.push(decode(bytes, &mut pos)?);
    }
    let mut it = instrs.iter();
    let mut card = CardScript { bytes: bytes.to_vec(), ..Default::default() };
    match it.next() {
        Some(Instr { op: Op::Card, args, .. }) => card.code = args[0].int() as u32,
        _ => return Err("a card entry starts with `card`".into()),
    }
    let mut eff: Option<EffectScript> = None;
    let mut resolution_seen = false;
    for i in it.by_ref() {
        let a = |k: usize| i.args[k].int() as u16;
        match (i.op, eff.as_mut()) {
            (Op::CardEnd, None) => break,
            (Op::List, None) => card.lists.push((i.args[0].int() as u32, a(1))),
            (Op::EffectBegin, None) => {
                eff = Some(EffectScript::default());
                resolution_seen = false;
            }
            (Op::EffectEnd, Some(_)) => {
                if !resolution_seen {
                    return Err("an effect without `resolution`".into());
                }
                card.effects.push(eff.take().expect("matched"));
            }
            (Op::Label, Some(e)) => e.label = Some(match &i.args[0] {
                Arg::Str(s) => s.clone(),
                _ => unreachable!(),
            }),
            (Op::Optional, Some(e)) => e.optional = true,
            (Op::Prompt, Some(e)) => e.prompt = Some(match &i.args[0] {
                Arg::Str(s) => s.clone(),
                _ => unreachable!(),
            }),
            (Op::Speed, Some(e)) => e.speed = a(0),
            (Op::Trigger, Some(e)) => e.trigger = Some([a(0), a(1), a(2)]),
            (Op::Condition, Some(e)) => e.conditions.push(a(0)),
            (Op::Requires, Some(e)) => e.requires.push(a(0)),
            (Op::Category, Some(e)) => e.category |= a(0),
            (Op::Lasts, Some(e)) => e.lasts = Some([a(0), a(1)]),
            (Op::Continuous, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.continuous.push((a(0), a(1), n(2), n(3), n(4)))
            }
            (Op::Activation, Some(e)) => e.activation = Some(a(0)),
            (Op::Resolution, Some(e)) => {
                e.resolution = a(0);
                resolution_seen = true;
            }
            (op, _) => return Err(format!("`{}` out of place in the header at {}", op.name(), i.at)),
        }
    }
    if eff.is_some() {
        return Err("the header ends inside an effect".into());
    }
    // Every address lands on an instruction.
    let starts: Vec<usize> = instrs.iter().map(|i| i.at).collect();
    for i in &instrs {
        for arg in &i.args {
            if let Arg::Addr(t) = arg
                && !starts.contains(&(*t as usize))
            {
                return Err(format!("`{}` at {} points into the middle of an instruction", i.op.name(), i.at));
            }
        }
    }
    for e in &mut card.effects {
        let mut pos = e.resolution as usize;
        while let Ok(i) = decode(bytes, &mut pos) {
            match i.op {
                Op::Ret => break,
                Op::GainLp | Op::Damage | Op::Draw => e.player_target = true,
                _ => {}
            }
        }
    }
    Ok(card)
}

/// What the engine keeps of each scripted effect: its trigger and
/// conditions in the engine's terms, its label, prompt and options, and
/// where its code is (`EffectDecl::script`). The code itself stays in the
/// `CardScript`.
pub fn shells(card: &crate::card::CardData, script: &CardScript) -> Result<Vec<crate::effects::EffectDecl>, String> {
    use super::op::{event, summon, who};
    use crate::card::CardKind;
    use crate::effects::{CardFilter, Condition, EffectDecl, ScriptRef, Trigger};
    let mut out = Vec::new();
    for (i, e) in script.effects.iter().enumerate() {
        let mut d: EffectDecl = serde_json::from_str(r#"{"trigger":{"on":"activate"}}"#).map_err(|e| e.to_string())?;
        d.trigger = match e.trigger {
            Some([ev, w, kinds]) if ev == event::SUMMONED && w == who::OPP => {
                // Only some kinds of summon (Trap Hole: Normal and Flip).
                if kinds & summon::SPECIAL == 0 {
                    d.condition.push(Condition::TriggerCard { filter: CardFilter { special_summoned: Some(false), ..Default::default() } });
                } else if kinds == summon::SPECIAL {
                    d.condition.push(Condition::TriggerCard { filter: CardFilter { special_summoned: Some(true), ..Default::default() } });
                }
                Trigger::OpponentSummon
            }
            Some([ev, _, _]) if ev == event::FLIPPED => Trigger::Flip,
            Some([ev, w, _]) => return Err(format!("{}: the engine has no trigger for event {ev} by {w} yet", card.name)),
            // No condition: the card's activation, or an ignition effect (D21).
            None => match card.kind {
                CardKind::Spell if e.speed >= 2 => Trigger::Quick,
                CardKind::Spell => Trigger::Activate,
                CardKind::Trap => Trigger::Quick,
                _ if e.speed >= 2 => Trigger::Quick,
                _ => Trigger::Ignition,
            },
        };
        // A `who` mask as the engine's controller, from the user's side.
        let controller = |w: u16| match w {
            who::USER => "you",
            who::OPP => "opponent",
            _ => "any",
        };
        if let Some([n, w]) = e.lasts {
            d.lasts = Some(serde_json::from_value(serde_json::json!({ "end_phases": n, "of": controller(w) })).map_err(|e| e.to_string())?);
        }
        for &(kind, w, races, x, y) in &e.continuous {
            let races: Vec<&str> = crate::effects::RACES.iter().enumerate().filter(|(i, _)| races >> i & 1 == 1).map(|(_, r)| *r).collect();
            let s = match kind {
                super::op::continuous::CANNOT_ATTACK => serde_json::json!({ "static": "no_attack", "controller": controller(w) }),
                // A Field Spell's boost is read from its effect while it is
                // face-up (`Operation::FieldBoost`).
                super::op::continuous::BOOST => {
                    let op = serde_json::json!({ "op": "field_boost", "races": races, "atk": x, "def": y });
                    d.operation.push(serde_json::from_value(op).map_err(|e| e.to_string())?);
                    continue;
                }
                super::op::continuous::LOCK_POSITION => serde_json::json!({
                    "static": "lock_position",
                    "filter": { "race": races.first().copied().unwrap_or_default(), "face_up": true },
                    "to": if x as u16 == super::op::position::ATTACK { "attack" } else { "defense" },
                }),
                k => return Err(format!("{}: unknown lasting effect {k}", card.name)),
            };
            d.statics.push(serde_json::from_value(s).map_err(|e| e.to_string())?);
        }
        // Polymerization: the engine's Fusion choices are its targets.
        if e.category & super::op::category::FUSION != 0 {
            d.operation.push(serde_json::from_value(serde_json::json!({ "op": "fusion_summon" })).map_err(|e| e.to_string())?);
        }
        d.optional = e.optional;
        d.ask = e.prompt.clone();
        d.player_target = e.player_target;
        d.script = Some(ScriptRef { effect: i as u16, category: e.category });
        out.push(d);
    }
    Ok(out)
}
