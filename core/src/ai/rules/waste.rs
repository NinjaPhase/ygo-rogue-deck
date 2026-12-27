//! Activations that would do nothing, or the wrong thing: the rule list
//! never sees them. (A card's behaviour may still make one on purpose:
//! Book of Moon on our own Magician of Faith.)

use crate::CardId;
use crate::action::{Action, AttackTarget};
use crate::card::{CardData, CardKind, Subtype};
use crate::effects::Trigger;
use crate::engine::{Duel, PromptKind, WindowCause, opponent};
use crate::state::{CardRef, Location, PlayerId, Position};

use super::super::behaviour::aim::targets;
use super::super::view::{DUEL, View};
use super::equips;

/// Whether `a` isn't worth making, whatever the rules say.
pub fn pointless(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    misaimed(duel, me, a) || wasted(duel, me, a) || replaces_field(duel, me, a) || futile_boost(duel, me, a) || futile_dice(duel, me, a)
}

/// Whether playing the Spell or Trap `a` activates would come to nothing,
/// tried out on a copy of the duel: a Special Summon with nothing to summon
/// (Return from the Different Dimension, half our LP for it), or ATK and DEF
/// changed for the turn (Limiter Removal, Shrink, Reverse Trap) outside a
/// battle, or in one that goes no better for it. Not for a card whose effect
/// does anything else.
pub fn in_vain(duel: &Duel, v: &View, a: &Action) -> bool {
    let Action::Activate { source, .. } = a else { return false };
    if !matches!(source.loc, Location::Hand | Location::SpellTrap) {
        return false;
    }
    let Some(card) = duel.card_at(*source).and_then(|id| duel.card(id)).filter(|c| !c.is_monster()) else { return false };
    match only_does(duel, card) {
        Some(Does::Summon) => v.summons_any(a) == Some(false),
        // A Normal Spell can't wait for a battle.
        Some(Does::Stats { .. }) if card.kind == CardKind::Spell && !card.subtypes.contains(&Subtype::QuickPlay) => false,
        // The monsters destroyed for it are only worth the Duel.
        Some(Does::Stats { destroys }) => v.battle_gain(a).is_none_or(|n| n < if destroys { DUEL } else { 1 }),
        None => false,
    }
}

/// All that a card's effect does.
enum Does {
    Summon,
    /// Changes ATK or DEF until the end of the turn; `destroys`: and
    /// destroys monsters then (Limiter Removal).
    Stats { destroys: bool },
}

/// What `card`'s effect does, read from its compiled script, if that is only
/// one of [`Does`]. What it does later (its End Phase) isn't looked at.
fn only_does(duel: &Duel, card: &CardData) -> Option<Does> {
    use crate::script::load::decode;
    use crate::script::op::{Op, calls};
    let script = duel.db().script(card.id)?;
    let (mut summon, mut stats, mut destroys) = (false, false, false);
    for (eff, code) in card.effects.iter().zip(&script.effects) {
        if eff.trigger == Trigger::Later {
            continue;
        }
        let mut pos = code.resolution as usize;
        loop {
            let ins = decode(&script.bytes, &mut pos).ok()?;
            match ins.op {
                Op::Ret => break,
                Op::SpecialSummon => summon = true,
                Op::BoostTurn | Op::BoostScaled | Op::ReverseAtkDef | Op::SetAtkTurn | Op::SetAtkBattle | Op::SwapAtkDef => stats = true,
                Op::Act if calls::ACTS.get(ins.args[0].int() as usize).is_some_and(|c| c.0 == "halve_original_atk_this_turn") => stats = true,
                Op::DestroyAt => destroys = true,
                // Working out what to do it to.
                Op::PushInt | Op::PushNeg | Op::PushInt32 | Op::Player | Op::Zone | Op::Union | Op::This | Op::It | Op::Outer | Op::LoadTarget | Op::LoadOut
                | Op::StoreOut | Op::Pop | Op::Filter | Op::CardCode | Op::Count | Op::Exists | Op::Min | Op::Max | Op::Sum | Op::Prop | Op::Is | Op::Archetype
                | Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge | Op::And | Op::Or | Op::Not | Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Intersect
                | Op::Except | Op::FreeZones | Op::Controller | Op::StopUnless | Op::Jump | Op::JumpUnless | Op::Select | Op::Target | Op::Query
                | Op::LaterThisTurn => {}
                _ => return None,
            }
        }
    }
    match (summon, stats) {
        (true, false) if !destroys => Some(Does::Summon),
        (false, true) => Some(Does::Stats { destroys }),
        _ => None,
    }
}

/// Another Field Spell while we have one face-up: ours would only go to the
/// GY for it.
fn replaces_field(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    let Action::Activate { source, .. } = a else { return false };
    let field = CardRef::field_zone(me);
    *source != field
        && duel.field_card(field).is_some_and(|f| f.position.is_face_up())
        && duel.card_at(*source).and_then(|id| duel.card(id)).is_some_and(|c| c.subtypes.contains(&Subtype::Field))
}

/// An activation that aims an effect the wrong way: destroying a card of
/// our own on the field (Mystical Space Typhoon on our own Trap, even with
/// nothing of the opponent's to aim at: better kept), or an Equip Card on the
/// wrong side ([`equips`]: one that helps goes to ours, one that harms or
/// takes control to theirs, if it isn't stopped by another already). Only the choices where the player decides whose card it is
/// count: a card that must target our own ("a monster you control") means
/// it. With several targeting effects, only when every one is misaimed.
fn misaimed(duel: &Duel, me: PlayerId, a: &Action) -> bool {
    let Action::Activate { source, targets } = a else { return false };
    if targets.is_empty() {
        return false;
    }
    let Some(card) = duel.card_at(*source).and_then(|id| duel.card(id)) else { return false };
    if card.effects.iter().any(|e| e.is_equip()) {
        let mut monsters = targets.iter().filter(|r| r.loc == Location::Monster);
        let theirs = equips::harms(duel, card) || equips::takes_control(card);
        if monsters.any(|&r| (r.player != me) != theirs || equips::stopped_already(duel, card, r)) {
            return true;
        }
    }
    let on_field = |r: &&CardRef| matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone);
    let ours = targets.iter().filter(on_field).filter(|r| r.player == me).count();
    let theirs = targets.iter().filter(on_field).count() - ours;
    // One of ours with one of theirs can be the price of a card that takes
    // two; not of one that takes "up to" two.
    ours > 0 && destroys_either_sides(duel, card.id).is_some_and(|up_to| theirs == 0 || up_to)
}

/// Whether every targeting effect of a card, read from its compiled script,
/// destroys its targets and lets the player choose whose they are (its
/// `target` looks at both players' cards); if so, whether it targets "up to"
/// a number of them.
fn destroys_either_sides(duel: &Duel, id: CardId) -> Option<bool> {
    use crate::script::load::decode;
    use crate::script::op::{Op, TARGET_UP_TO};
    let script = duel.db().script(id)?;
    let mut found = None;
    for eff in &script.effects {
        // Whose cards each `target` looks at (a `who` mask).
        let (mut whose, mut targeting, mut either, mut up_to) = (0, false, false, false);
        let mut pos = eff.activation.map_or(script.bytes.len(), usize::from);
        while let Ok(ins) = decode(&script.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::Player => whose |= ins.args[0].int(),
                // A cost's pick.
                Op::Select => whose = 0,
                Op::Target => {
                    targeting = true;
                    either |= whose == 3;
                    up_to |= ins.args[1].int() as u16 & TARGET_UP_TO != 0;
                    whose = 0;
                }
                _ => {}
            }
        }
        if !targeting {
            continue;
        }
        // `destroy($target.1)`, `destroy(all(<filter>, $target.1))`.
        let (mut loaded, mut destroys) = (false, false);
        let mut pos = eff.resolution as usize;
        while let Ok(ins) = decode(&script.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::LoadTarget => loaded = true,
                Op::Filter => {}
                Op::Destroy if loaded => {
                    destroys = true;
                    break;
                }
                _ => loaded = false,
            }
        }
        if !(either && destroys) {
            return None;
        }
        found = Some(found.unwrap_or(false) | up_to);
    }
    found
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
/// where it neither saves it, nor wins the battle for it, nor saves us from
/// losing the Duel. As WindBot's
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
/// battle between `attacker` and `defender` go better for `me`: the Duel not
/// lost to its damage (or won by it), more of theirs destroyed, or fewer of
/// ours.
fn battle_improves(duel: &Duel, me: PlayerId, attacker: CardRef, defender: CardRef, change: impl Fn(CardRef) -> (i32, i32)) -> bool {
    // (the attacker is destroyed, the defender is destroyed, the damage to
    // the attacker's player, to the defender's).
    let outcome = |changed: bool| {
        let delta = |r: CardRef| if changed { change(r) } else { (0, 0) };
        let atk = duel.atk(attacker) + delta(attacker).0;
        let defending_in_attack = duel.field_card(defender).is_some_and(|m| m.position == Position::FaceUpAttack);
        if defending_in_attack {
            let other = duel.atk(defender) + delta(defender).0;
            (atk <= other, atk >= other, (other - atk).max(0), (atk - other).max(0))
        } else {
            let other = duel.def(defender) + delta(defender).1;
            (false, atk > other, (other - atk).max(0), 0)
        }
    };
    let score = |(attacker_dies, defender_dies, to_attacker, to_defender): (bool, bool, i32, i32)| {
        let ((mine_dies, to_me), (theirs_dies, to_them)) = if attacker.player == me {
            ((attacker_dies, to_attacker), (defender_dies, to_defender))
        } else {
            ((defender_dies, to_defender), (attacker_dies, to_attacker))
        };
        let lost = to_me >= duel.players[me].lp;
        let won = to_them >= duel.players[opponent(me)].lp;
        i32::from(theirs_dies) - i32::from(mine_dies) + 10 * (i32::from(won) - i32::from(lost))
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
