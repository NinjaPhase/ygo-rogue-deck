//! A card's bytecode as text (`ygoc --disasm <card>`).

use std::fmt::Write;

use super::Idents;
use super::file::DatFile;
use super::load::{Arg, decode};
use super::op::{self, Op};

/// One line per instruction: its address, name and operands, with the
/// `.ygo` line it came from when the source map has it.
pub fn disasm(dat: &DatFile, code: u32, idents: &Idents) -> Result<String, String> {
    let bytes = dat.entry(code).ok_or_else(|| format!("no script for card {code}"))?;
    let mut out = String::new();
    let mut pos = 0;
    let mut last_line = None;
    while pos < bytes.len() {
        let i = decode(bytes, &mut pos)?;
        let mut args: Vec<String> = Vec::new();
        for (k, a) in i.args.iter().enumerate() {
            args.push(match a {
                Arg::Int(n) => match (i.op, k) {
                    (Op::Zone, 0) => op::ZONES.get(*n as usize).map_or(n.to_string(), |z| z.to_string()),
                    (Op::Prop | Op::Min | Op::Max, 0) => op::name_of(&op::PROPS, op::MORE_PROPS, *n as usize).map_or(n.to_string(), |z| z.to_string()),
                    (Op::Is, 0) => op::name_of(&op::TESTS, op::MORE_TESTS, *n as usize).map_or(n.to_string(), |z| z.to_string()),
                    (Op::Lasts, 1) | (Op::Continuous, 1) => ["", "$user", "$opp", "$user | $opp"].get(*n as usize).filter(|z| !z.is_empty()).map_or(n.to_string(), |z| z.to_string()),
                    (Op::Continuous, 0) => match *n as u16 {
                        op::continuous::CANNOT_ATTACK => "cannot_attack".into(),
                        op::continuous::BOOST => "boost".into(),
                        op::continuous::LOCK_POSITION => "lock_position".into(),
                        _ => n.to_string(),
                    },
                    (Op::Continuous, 2) => {
                        let races: Vec<String> = crate::effects::RACES.iter().enumerate().filter(|(b, _)| n >> b & 1 == 1).map(|(_, r)| r.to_string()).collect();
                        if races.is_empty() { "-".into() } else { races.join("|") }
                    }
                    (Op::ChangePosition, 0) | (Op::SpecialSummon, 0) => op::position::NAMES.get(*n as usize).map_or(n.to_string(), |z| z.to_string()),
                    (Op::Player, 0) => ["", "$user", "$opp", "$user | $opp"].get(*n as usize).filter(|z| !z.is_empty()).map_or(n.to_string(), |z| z.to_string()),
                    (Op::List, 1) => op::LIST_KINDS.get(*n as usize).map_or(n.to_string(), |z| z.to_string()),
                    _ => n.to_string(),
                },
                Arg::Code(c) => match idents.ident(*c) {
                    Some(name) => format!("{c} ({name})"),
                    None => c.to_string(),
                },
                Arg::Str(s) => format!("{s:?}"),
                Arg::Addr(t) => format!("@{t:04}"),
            });
        }
        let line = dat.line_of(code, i.at);
        let note = match line {
            Some((f, l)) if line != last_line => format!("  ; {f}:{l}"),
            _ => String::new(),
        };
        last_line = line;
        let text = format!("{:04}  {} {}", i.at, i.op.name(), args.join(", "));
        let text = text.trim_end();
        if note.is_empty() {
            writeln!(out, "{text}").expect("string");
        } else {
            writeln!(out, "{text:<56}{note}").expect("string");
        }
    }
    Ok(out)
}
