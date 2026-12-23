use serde::{Deserialize, Serialize};

use crate::state::{CardRef, PlayerId};

/// The card a Normal Summon or Set by `p` tributes as `z` (see
/// `Action::NormalSummon`): their monster in zone `z`, or from
/// `MONSTER_ZONES` on, the opponent's in zone `z - MONSTER_ZONES` (one
/// they may Tribute as their own: Soul Exchange).
pub fn tribute_ref(p: PlayerId, z: usize) -> CardRef {
    use crate::state::MONSTER_ZONES;
    if z >= MONSTER_ZONES { CardRef::monster(1 - p, z - MONSTER_ZONES) } else { CardRef::monster(p, z) }
}

/// `action` with its Tributes in the order legal actions list them: any
/// order is legal, and the first decides the zone the monster goes to.
pub(crate) fn with_sorted_tributes(action: &Action) -> Action {
    let mut a = action.clone();
    if let Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } = &mut a {
        tributes.sort_unstable();
    }
    a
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
    /// End the turn (only legal in the End Phase).
    EndTurn,
    /// Normal Summon the card at `hand_idx` in face-up Attack Position,
    /// tributing the monsters in the given own monster zones.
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
    /// Pick a card for the resolving effect (see `Duel::pick_options`).
    Pick { card: CardRef },
    /// The position the monster a resolving effect Special Summons comes
    /// out in, when the effect leaves it to the player (YGOScript
    /// `special_summon` without `position =`: Monster Reborn).
    ChoosePosition { defense: bool },
    /// Answer a script's `choose_player()`: the chooser's opponent, or
    /// themself.
    ChoosePlayer { opponent: bool },
    /// Answer a script's `call_coin()`: call Heads, or Tails.
    CallCoin { heads: bool },
    /// Answer a script's `ask(...)`: yes or no.
    Answer { yes: bool },
    /// Answer a script's `declare(...)`: the option at `index`
    /// (`Duel::declare_options`).
    Declare { index: u8 },
    /// Answer a `declare(card_name)` (Prohibition): any card's name, by
    /// one card that has it (`Duel::declarable_names`).
    DeclareName { card: crate::CardId },
}
