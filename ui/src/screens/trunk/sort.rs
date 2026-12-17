//! The trunk's sorts and the order they put cards in.

use std::cmp::Reverse;

use duel_core::card::{CardKind, Subtype};
use duel_core::{CardData, CardDb, CardId};

/// How the trunk is ordered. Ties fall back to `sort_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    CardType,
    /// Last received first (a card received again moves up).
    Newest,
    Attribute,
    MonsterType,
    Attack,
    Defense,
    Name,
}

impl SortBy {
    pub const ALL: [SortBy; 7] = [
        SortBy::CardType,
        SortBy::Newest,
        SortBy::Attribute,
        SortBy::MonsterType,
        SortBy::Attack,
        SortBy::Defense,
        SortBy::Name,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SortBy::CardType => "Card Type",
            SortBy::Newest => "Newest",
            SortBy::Attribute => "Attribute",
            SortBy::MonsterType => "Monster Type",
            SortBy::Attack => "Attack",
            SortBy::Defense => "Defense",
            SortBy::Name => "Name",
        }
    }

    /// The next sort, round in a circle (Y on a controller).
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// Monsters (highest level, then ATK first), then spells, then traps.
pub fn sort_key(db: &CardDb, id: CardId) -> (u8, Reverse<u8>, Reverse<i32>, String, CardId) {
    match db.get(id) {
        Some(c) => {
            let kind = match c.kind {
                CardKind::Monster => 0,
                CardKind::Spell => 1,
                CardKind::Trap => 2,
            };
            (kind, Reverse(c.level), Reverse(c.atk), c.name.clone(), id)
        }
        None => (3, Reverse(0), Reverse(0), String::new(), id),
    }
}

/// The trunk's order under `by`: (group, number, text, then `sort_key`).
/// Attack and Defense (and Attribute and Monster Type) put the monsters
/// first, Normal and Effect Monsters together, then Fusion and Ritual
/// Monsters; spells and traps follow in the usual order. `acquired`: when
/// the card was last received (`SaveData::acquired`), for Newest.
/// `bonus`: the ATK and DEF the run's sigils add to the card, so Attack
/// and Defense order by the stats the card has in the run.
pub fn sort_key_by(
    by: SortBy,
    db: &CardDb,
    id: CardId,
    acquired: u64,
    bonus: (i32, i32),
) -> (u8, Reverse<i64>, String, (u8, Reverse<u8>, Reverse<i32>, String, CardId)) {
    let base = sort_key(db, id);
    let Some(c) = db.get(id) else { return (2, Reverse(0), String::new(), base) };
    let monster = c.kind == CardKind::Monster;
    let rest = (2, Reverse(0), String::new(), base.clone());
    // Fusion and Ritual Monsters after the rest.
    let tier = u8::from(c.subtypes.iter().any(|s| matches!(s, Subtype::Fusion | Subtype::Ritual)));
    match by {
        SortBy::CardType => (card_type_rank(c), Reverse(0), String::new(), base),
        SortBy::Name => (0, Reverse(0), c.name.to_lowercase(), base),
        // By when received only: ties (cards never stamped) by name, not by type.
        SortBy::Newest => (0, Reverse(acquired as i64), c.name.to_lowercase(), base),
        _ if !monster => rest,
        SortBy::Attribute => (tier, Reverse(0), c.attribute.clone().unwrap_or_default().to_uppercase(), base),
        SortBy::MonsterType => (tier, Reverse(0), c.race.clone().unwrap_or_default().to_lowercase(), base),
        SortBy::Attack => (tier, Reverse((c.atk + bonus.0) as i64), String::new(), base),
        SortBy::Defense => (tier, Reverse((c.def + bonus.1) as i64), String::new(), base),
    }
}

/// Card Type's groups: Normal, Effect, Fusion then Ritual Monsters, then
/// spells, then traps.
fn card_type_rank(c: &CardData) -> u8 {
    let has = |sub: Subtype| c.subtypes.contains(&sub);
    match c.kind {
        CardKind::Monster if has(Subtype::Fusion) => 2,
        CardKind::Monster if has(Subtype::Ritual) => 3,
        CardKind::Monster if has(Subtype::Normal) => 0,
        CardKind::Monster => 1,
        CardKind::Spell => 4,
        CardKind::Trap => 5,
    }
}
