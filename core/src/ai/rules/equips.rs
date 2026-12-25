//! What an Equip Card does to the monster it is equipped to: whose monster
//! it is meant for. Read from the card's compiled script, so every Equip
//! Card counts, not only those the AI knows by name.

use crate::card::CardData;
use crate::effects::Continuous;
use crate::engine::Duel;
use crate::script::op::category;
use crate::state::CardRef;

/// An Equip Card that weakens or stops its monster (Paralyzing Potion, Mask
/// of the Accursed, Germ Infection): meant for the opponent's. One that
/// pays for something with ATK is not (Shooting Star Bow - Ceal, Stim-Pack).
pub fn harms(duel: &Duel, card: &CardData) -> bool {
    if !card.effects.iter().any(|e| e.is_equip()) {
        return false;
    }
    let lasting = || card.effects.iter().flat_map(|e| &e.continuous);
    if stops_attacks(card) {
        return true;
    }
    let (atk, def) = flat_change(duel, card).unwrap_or((0, 0));
    let shrinks = lasting().any(|c| matches!(c, Continuous::EquippedGains { atk, .. } if *atk < 0));
    atk <= 0 && shrinks || atk < 0 && def <= 0 && lasting().next().is_none()
}

/// An Equip Card that takes control of its monster (Snatch Steal, Falling
/// Down): only the opponent's.
pub fn takes_control(card: &CardData) -> bool {
    card.effects.iter().any(|e| e.is_equip() && e.script.category & category::CONTROL != 0)
}

/// Its monster can't attack.
fn stops_attacks(card: &CardData) -> bool {
    card.effects.iter().any(|e| e.is_equip()) && card.effects.iter().flat_map(|e| &e.continuous).any(|c| *c == Continuous::EquippedCannotAttack)
}

/// Whether equipping `card` to the monster at `r` stops nothing more: an
/// Equip Card keeps it from attacking already.
pub fn stopped_already(duel: &Duel, card: &CardData, r: CardRef) -> bool {
    stops_attacks(card) && duel.attack_barred_by_equip(r)
}

/// The ATK an Equip Card meant for our own monsters gives one, about: 300 for
/// one that counts something (Mage Power).
pub fn atk_gain(duel: &Duel, card: &CardData) -> i32 {
    if harms(duel, card) || takes_control(card) {
        return 0;
    }
    let grows = card.effects.iter().flat_map(|e| &e.continuous).any(|c| matches!(c, Continuous::EquippedGains { atk, .. } if *atk > 0));
    flat_change(duel, card).map_or(0, |(atk, _)| atk).max(if grows { 300 } else { 0 })
}

/// The ATK and DEF the card gives its monster as it is equipped, when its
/// script has them as constants.
fn flat_change(duel: &Duel, card: &CardData) -> Option<(i32, i32)> {
    use crate::script::load::decode;
    use crate::script::op::Op;
    let script = duel.db().script(card.id)?;
    for eff in &script.effects {
        // The last two numbers before `equip`.
        let (mut atk, mut def) = (None, None);
        let mut pos = eff.resolution as usize;
        while let Ok(ins) = decode(&script.bytes, &mut pos) {
            let n = match ins.op {
                Op::Ret => break,
                Op::Equip => return Some((atk?, def?)),
                Op::PushInt | Op::PushInt32 => Some(ins.args[0].int() as i32),
                Op::PushNeg => Some(-ins.args[0].int() as i32),
                _ => None,
            };
            (atk, def) = (def, n);
        }
    }
    None
}
