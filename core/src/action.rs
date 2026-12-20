use serde::{Deserialize, Serialize};

use crate::state::{CardRef, PlayerId, MONSTER_ZONES, SPELL_TRAP_ZONES};

/// Where a Spell & Trap Zone `Action::NormalSummon` tribute starts: tribute
/// `SPELL_TRAP_TRIBUTE + z` is the summoner's Spell & Trap Zone `z`, and
/// `SPELL_TRAP_TRIBUTE + SPELL_TRAP_ZONES` their Field Zone (Rogue sigil
/// Illusionary Tribute).
pub const SPELL_TRAP_TRIBUTE: usize = 2 * MONSTER_ZONES;

/// The card a Normal Summon or Set by `p` tributes as `z` (see
/// `Action::NormalSummon`).
pub fn tribute_ref(p: PlayerId, z: usize) -> CardRef {
    if z < MONSTER_ZONES {
        CardRef::monster(p, z)
    } else if z < SPELL_TRAP_TRIBUTE {
        CardRef::monster(1 - p, z - MONSTER_ZONES)
    } else if z - SPELL_TRAP_TRIBUTE < SPELL_TRAP_ZONES {
        CardRef::spell_trap(p, z - SPELL_TRAP_TRIBUTE)
    } else {
        CardRef::field_zone(p)
    }
}

/// What an attacking monster targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackTarget {
    /// Opponent's monster zone index.
    Monster(usize),
    Direct,
}

/// A response the prompted player can give to the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Move to the next phase (Main 1 on turn 1 goes straight to End).
    NextPhase,
    /// Skip straight to the End Phase from Main 1, Battle or Main 2.
    ToEndPhase,
    /// From Main Phase 2, conduct a second Battle Phase (Weather Report).
    BattleAgain,
    /// End the turn (only legal in the End Phase).
    EndTurn,
    /// Normal Summon the card at `hand_idx` in face-up Attack Position,
    /// tributing the monsters in the given own monster zones (see
    /// `tribute_ref` for the opponent's monsters and Spells/Traps).
    NormalSummon { hand_idx: usize, tributes: Vec<usize> },
    /// Normal Set the card at `hand_idx` in face-down Defense Position.
    SetMonster { hand_idx: usize, tributes: Vec<usize> },
    /// Flip Summon the face-down monster in own zone `zone`.
    FlipSummon { zone: usize },
    /// Switch the face-up monster in own zone `zone` between ATK and DEF.
    ChangePosition { zone: usize },
    /// Set a spell or trap from hand face-down.
    SetSpellTrap { hand_idx: usize },
    /// Activate a card: a spell in hand or set on the field, or a set trap
    /// while responding. `targets` are monster zones (see the card's effect).
    Activate { source: CardRef, targets: Vec<CardRef> },
    /// Attack with the monster in own zone `attacker`.
    Attack { attacker: usize, target: AttackTarget },
    /// Decline to respond.
    Pass,
    /// Call the coin toss of the effect resolving now: heads or tails.
    CallCoin { heads: bool },
    /// Make the declaration the resolving effect asks for (see
    /// `Duel::declare_options`).
    Declare { value: u32 },
    /// Pick a card for the resolving effect (see `Duel::pick_options`).
    Pick { card: CardRef },
    /// Toss the coin(s) or roll the dice just tossed for the resolving
    /// effect again (`again`), or keep the result (Rogue sigil Let's Go
    /// Gambling).
    Retry { again: bool },
    /// Choose the result of the coin toss (`face` 1: heads, 0: tails) or
    /// die roll (1 to 6) about to be made for the resolving effect (Rogue
    /// sigil Divine Gambler).
    ChooseToss { face: u8 },
    /// The position the monster a resolving effect Special Summons comes
    /// out in, when the effect leaves it to the player (YGOScript
    /// `special_summon` without `position =`: Monster Reborn).
    ChoosePosition { defense: bool },
    /// Answer a script's `choose_player()`: the chooser's opponent, or
    /// themself.
    ChoosePlayer { opponent: bool },
    /// Normal Summon the card at `hand_idx` in face-up Defense Position
    /// (only with a `summon_in_defense` static: Rogue sigil Anime Rule #1),
    /// tributing as `NormalSummon` does.
    SummonDefense { hand_idx: usize, tributes: Vec<usize> },
    /// Normal Summon (or with `set`, Set) the card at `hand_idx`, a monster
    /// that needs Tributes, without Tributing: paying LP instead (only with
    /// an `lp_for_tributes` static: Mausoleum of the Emperor).
    LpSummon { hand_idx: usize, set: bool },
}
