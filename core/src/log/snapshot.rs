//! The board at one moment, readable (names, field ATK/DEF).

use serde::{Deserialize, Serialize};

use super::describe::{describe_link, name};
use crate::card::CardKind;
use crate::state::{FieldCard, PlayerId, Position};
use crate::{CardRef, Duel};

/// Both players' cards and the chain.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub players: [PlayerSnap; 2],
    /// The chain being built, first link first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chain: Vec<ChainSnap>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlayerSnap {
    pub lp: i32,
    pub hand: Vec<String>,
    pub deck: usize,
    /// One entry per zone (`None`: empty).
    pub monsters: Vec<Option<FieldSnap>>,
    pub spell_traps: Vec<Option<FieldSnap>>,
    #[serde(default)]
    pub field: Option<FieldSnap>,
    pub grave: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banished: Vec<String>,
    pub extra: usize,
    pub normal_summoned: bool,
}

/// A card on the field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldSnap {
    pub card: String,
    pub id: u32,
    /// `atk`, `def`, `set` (face-down) or `up` (a face-up spell/trap).
    pub pos: String,
    /// Monsters: ATK and DEF on the field (boosts included).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atk: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub def: Option<i32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub attacked: bool,
    /// The owner, when the other player controls it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<PlayerId>,
    /// An equip's monster zone (`p1 monster 2`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipped_to: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChainSnap {
    pub player: PlayerId,
    pub card: String,
    /// `p1 Trap Hole -> [Celtic Guardian]`.
    pub text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub negated: bool,
}

impl Snapshot {
    pub fn of(duel: &Duel) -> Self {
        Self {
            players: [0, 1].map(|p| PlayerSnap::of(duel, p)),
            chain: duel
                .chain()
                .iter()
                .map(|l| ChainSnap {
                    player: l.player,
                    card: name(duel, l.card),
                    text: describe_link(duel, l),
                    negated: l.negated,
                })
                .collect(),
        }
    }
}

impl PlayerSnap {
    fn of(duel: &Duel, p: PlayerId) -> Self {
        let pl = &duel.players[p];
        let names = |ids: &[u32]| ids.iter().map(|&id| name(duel, id)).collect::<Vec<_>>();
        Self {
            lp: pl.lp,
            hand: names(&pl.hand),
            deck: pl.deck.len(),
            monsters: pl
                .monsters
                .iter()
                .enumerate()
                .map(|(z, m)| m.as_ref().map(|m| field(duel, CardRef::monster(p, z), m, true)))
                .collect(),
            spell_traps: pl
                .spell_traps
                .iter()
                .enumerate()
                .map(|(z, m)| m.as_ref().map(|m| field(duel, CardRef::spell_trap(p, z), m, false)))
                .collect(),
            field: pl.field_zone.as_ref().map(|m| field(duel, CardRef::field_zone(p), m, false)),
            grave: names(&pl.graveyard),
            banished: names(&pl.banished),
            extra: pl.extra.len(),
            normal_summoned: pl.normal_summoned_this_turn,
        }
    }
}

fn field(duel: &Duel, r: CardRef, m: &FieldCard, monster_zone: bool) -> FieldSnap {
    let is_monster = monster_zone && duel.card(m.card).is_none_or(|c| c.kind != CardKind::Spell && c.kind != CardKind::Trap);
    let pos = match (is_monster, m.position) {
        (true, Position::FaceUpAttack) => "atk",
        (true, Position::FaceUpDefense) => "def",
        (_, Position::FaceDownDefense) => "set",
        (false, _) => "up",
    };
    FieldSnap {
        card: name(duel, m.card),
        id: m.card,
        pos: pos.to_string(),
        atk: is_monster.then(|| duel.atk(r)),
        def: is_monster.then(|| duel.def(r)),
        attacked: m.attacked_this_turn,
        owner: None,
        equipped_to: duel.equipped_monster(r).map(|t| format!("p{} monster {}", t.player, t.idx)),
    }
}
