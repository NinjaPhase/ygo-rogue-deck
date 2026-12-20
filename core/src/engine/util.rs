//! Free helper functions.

use super::*;

pub fn opponent(p: PlayerId) -> PlayerId {
    1 - p
}

/// Players covered by `c`, seen from `me`.
pub(super) fn players_for(c: Controller, me: PlayerId) -> Vec<PlayerId> {
    match c {
        Controller::You => vec![me],
        Controller::Opponent => vec![opponent(me)],
        Controller::Any => vec![me, opponent(me)],
    }
}

pub(super) fn zone_of(loc: Location) -> Zone {
    match loc {
        Location::Monster => Zone::Monster,
        Location::SpellTrap => Zone::SpellTrap,
        Location::FieldZone => Zone::Field,
        Location::Hand => Zone::Hand,
        Location::Grave => Zone::Grave,
        Location::Extra => Zone::Extra,
        Location::Banished => Zone::Banished,
        Location::Deck => Zone::Deck,
        Location::Sigil => Zone::Sigil,
    }
}

pub(super) fn is_field(loc: Location) -> bool {
    matches!(loc, Location::Monster | Location::SpellTrap | Location::FieldZone)
}

/// Every way to pick `k` of `items`, in order.
pub(super) fn combinations<T: Copy>(items: &[T], k: usize) -> Vec<Vec<T>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        for mut rest in combinations(&items[i + 1..], k - 1) {
            rest.insert(0, items[i]);
            out.push(rest);
        }
    }
    out
}

/// Every ordered way to pick `k` of `items`.
pub(super) fn permutations<T: Copy + PartialEq>(items: &[T], k: usize) -> Vec<Vec<T>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for (i, &first) in items.iter().enumerate() {
        let rest: Vec<T> = items.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, &t)| t).collect();
        for mut tail in permutations(&rest, k - 1) {
            tail.insert(0, first);
            out.push(tail);
        }
    }
    out
}

/// The card selector an operation acts on, if any.
pub(super) fn op_what(op: &Operation) -> Option<&Selector> {
    match op {
        Operation::Destroy { what, .. }
        | Operation::SendToGrave { what }
        | Operation::Banish { what }
        | Operation::ReturnToHand { what }
        | Operation::AddToHand { what, .. }
        | Operation::Discard { what }
        | Operation::Tribute { what }
        | Operation::ChangePosition { what, .. }
        | Operation::Flip { what, .. }
        | Operation::TogglePosition { what }
        | Operation::SpecialSummon { what, .. }
        | Operation::BanishFor { what, .. }
        | Operation::SetCard { what }
        | Operation::BecomeEquip { what, .. }
        | Operation::Halve { what }
        | Operation::NoAttackWhile { what, .. }
        | Operation::SetFaceDown { what }
        | Operation::SwapControl { what }
        | Operation::Reveal { what }
        | Operation::SwapPosition { what }
        | Operation::DoubleBaseAtk { what }
        | Operation::LockPosition { what }
        | Operation::TakeControl { what, .. }
        | Operation::GiveControl { what }
        | Operation::BoostUntilEnd { what, .. }
        | Operation::SwapAtkDef { what }
        | Operation::ToDeck { what, .. }
        | Operation::OrderTop { what }
        | Operation::Doom { what, .. }
        | Operation::NoAttackNextTurn { what }
        | Operation::NoAttackTurns { what, .. }
        | Operation::BoostByAtk { what, .. }
        | Operation::ZeroAtkThisBattle { what, .. }
        | Operation::DamageController { what, .. }
        | Operation::SwitchPosition { what }
        | Operation::ChangeAttacker { what }
        | Operation::MoveEquips { what }
        | Operation::DeFuse { what }
        | Operation::ForceActivate { what }
        | Operation::TributeAsOwn { what }
        | Operation::RemoveCounters { what, .. }
        | Operation::SummonEquip { what, .. }
        | Operation::HalveBaseAtk { what, .. }
        | Operation::SetBaseStats { what, .. }
        | Operation::ResetBoosts { what }
        | Operation::NoAttackForGood { what }
        | Operation::LevelUp { what, .. }
        | Operation::TrapAsNormal { what, .. }
        | Operation::MustAttack { what }
        | Operation::PiercingUntilEnd { what }
        | Operation::ShieldUntilEnd { what }
        | Operation::ReturnAtEnd { what }
        | Operation::NoDirectAttack { what }
        | Operation::AttackAll { what }
        | Operation::UseSpell { what }
        | Operation::ExtraAttackThisTurn { what, .. }
        | Operation::OnBattleDamage { what, .. }
        | Operation::DestroyShield { what }
        | Operation::EffectProofUntilStandby { what }
        | Operation::Mark { what }
        | Operation::UseSigilEffect { what } => Some(what),
        Operation::Call { what, .. } | Operation::SetRaceUntilEnd { what, .. } => {
            Some(what)
        }
        Operation::AddCounters { what: Some(what), .. } => Some(what),
        Operation::HandLevelDown { what, .. }
        | Operation::HandLevelBecomes { what, .. }
        | Operation::AddCopyToHand { what }
        | Operation::UnaffectedFor { what, .. }
        | Operation::Grant { what, .. } => {
            Some(what)
        }
        Operation::TreatAsMaterials { what, .. } | Operation::CopyNameAndStats { what, .. } => Some(what),
        Operation::UseGraveTrap { what } | Operation::BoostBySumAtk { what, .. } | Operation::NoBattleDamageFrom { what } => Some(what),
        _ => ioc::op_what(op),
    }
}



/// The monster a field card is equipped to.
pub(super) fn field_equipped_to(f: Option<&FieldCard>) -> Option<CardRef> {
    f.and_then(|f| f.equipped_to)
}

/// `v` with its declaration references (`declared_race`,
/// `declared_attribute`, `declared_name`) replaced by what was declared.
pub(super) fn bind<T: Clone + Serialize + serde::de::DeserializeOwned>(v: &T, declared: &[u32]) -> T {
    if declared.is_empty() {
        return v.clone();
    }
    let Ok(mut j) = serde_json::to_value(v) else { return v.clone() };
    bind_value(&mut j, declared);
    serde_json::from_value(j).unwrap_or_else(|_| v.clone())
}

pub(super) fn bind_value(j: &mut serde_json::Value, declared: &[u32]) {
    use serde_json::Value;
    match j {
        Value::Object(m) => {
            let at = |m: &serde_json::Map<String, Value>, key: &str| {
                m.get(key).and_then(Value::as_u64).and_then(|i| declared.get(i as usize)).copied()
            };
            if let Some(v) = at(m, "declared_race") {
                m.insert("race".into(), RACES.get(v as usize).map_or(Value::Null, |r| Value::String(r.to_string())));
                m.insert("declared_race".into(), Value::Null);
            }
            if let Some(v) = at(m, "declared_attribute") {
                m.insert("attribute".into(), crate::effects::ALL_ATTRIBUTES.get(v as usize).map_or(Value::Null, |a| Value::String(a.to_string())));
                m.insert("declared_attribute".into(), Value::Null);
            }
            if let Some(v) = at(m, "declared_atk_max") {
                m.insert("atk_max".into(), Value::from(v));
                m.insert("declared_atk_max".into(), Value::Null);
            }
            if let Some(v) = at(m, "declared_top") {
                m.insert("top".into(), Value::from(v));
                m.insert("declared_top".into(), Value::Null);
            }
            if let Some(v) = at(m, "declared_name") {
                m.insert("ids".into(), Value::Array(vec![Value::from(v)]));
                m.insert("declared_name".into(), Value::Null);
            }
            for v in m.values_mut() {
                bind_value(v, declared);
            }
        }
        Value::Array(a) => {
            for v in a {
                bind_value(v, declared);
            }
        }
        _ => {}
    }
}

/// The picks of a Fusion Summon, for prompts (the materials from `from`;
/// none: the hand or field).
pub(super) fn fusion_choices(from: &[Zone]) -> Vec<Choice> {
    let from = if from.is_empty() { vec![Zone::Hand, Zone::Monster] } else { from.to_vec() };
    let choice = |name: &str, zone: Vec<Zone>, prompt: &str| Choice {
        name: name.into(),
        filter: CardFilter { zone, controller: Controller::You, ..Default::default() },
        min: 1,
        max: None,
        ordered: false,
        prompt: prompt.into(),
        ask: String::new(),
        count_level_of: None,
        level_plus: None,
        level_sum_of: None,
        atk_max_of: None,
        level_below_of: None,
        count_tributes: false,
        max_count: None,
        max_free_zones: false,
        select: false,
    };
    vec![
        choice("fusion", vec![Zone::Extra], "Choose a Fusion Monster to summon"),
        choice("materials", from, "Choose its Fusion Materials"),
    ]
}

/// The mark (in `marks`) of the GY card at `idx`: copies of a card are
/// marked in the order they arrived, and copies without a mark (put there
/// directly) count as the oldest.
pub(super) fn mark_index(grave: &[CardId], marks: &[GraveMark], idx: usize, card: CardId) -> Option<usize> {
    let copies = grave.iter().filter(|&&c| c == card).count();
    let marked: Vec<usize> = marks.iter().enumerate().filter(|(_, m)| m.card == card).map(|(i, _)| i).collect();
    let k = grave[..idx].iter().filter(|&&c| c == card).count();
    let unmarked = copies.saturating_sub(marked.len());
    k.checked_sub(unmarked).and_then(|k| marked.get(k).copied())
}
