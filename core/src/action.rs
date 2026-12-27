use serde::{Deserialize, Serialize};

use crate::state::{CardRef, PlayerId};

/// The card a Normal Summon or Set by `p` tributes as `z` (see
/// `Action::NormalSummon`): their monster in zone `z`, or from
/// `MONSTER_ZONES` on, the opponent's in zone `z - MONSTER_ZONES` (one
/// they may Tribute as their own: Soul Exchange), or from
/// `SPELL_TRAP_TRIBUTE` on, their Spell or Trap (Illusionary Tribute), the
/// last the one in their Field Zone, or from `GRAVE_TRIBUTE` on, the card in
/// their GY banished as a Tribute (Family Plot), or from
/// `THEIR_GRAVE_TRIBUTE` on, in the opponent's (the same, for Vampire Lord).
pub fn tribute_ref(p: PlayerId, z: usize) -> CardRef {
    use crate::state::{MONSTER_ZONES, SPELL_TRAP_ZONES};
    if let Some(k) = z.checked_sub(THEIR_GRAVE_TRIBUTE) {
        return CardRef::grave(1 - p, k);
    }
    if let Some(k) = z.checked_sub(GRAVE_TRIBUTE) {
        return CardRef::grave(p, k);
    }
    if let Some(k) = z.checked_sub(SPELL_TRAP_TRIBUTE) {
        return if k >= SPELL_TRAP_ZONES { CardRef::field_zone(p) } else { CardRef::spell_trap(p, k) };
    }
    if z >= MONSTER_ZONES { CardRef::monster(1 - p, z - MONSTER_ZONES) } else { CardRef::monster(p, z) }
}

/// Where a Tribute's number (see [`tribute_ref`]) is a Spell or Trap.
pub const SPELL_TRAP_TRIBUTE: usize = 2 * crate::state::MONSTER_ZONES;

/// Where it is a card in the GY.
pub const GRAVE_TRIBUTE: usize = SPELL_TRAP_TRIBUTE + crate::state::SPELL_TRAP_ZONES + 1;

/// Where it is a card in the opponent's GY.
pub const THEIR_GRAVE_TRIBUTE: usize = GRAVE_TRIBUTE + 1000;

/// Where the `hand_idx` of a Normal Summon is a card in its player's GY,
/// Summoned as if it were in their hand (Skull Servant's passive).
pub const GRAVE_HAND: usize = 1000;

/// The card a Normal Summon or Set by `p` plays (see `Action::NormalSummon`).
pub fn summon_ref(p: PlayerId, hand_idx: usize) -> CardRef {
    match hand_idx.checked_sub(GRAVE_HAND) {
        Some(k) => CardRef::grave(p, k),
        None => CardRef::hand(p, hand_idx),
    }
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
    /// tributing the monsters in the given own monster zones. From
    /// `GRAVE_HAND` on, a card in the GY ([`summon_ref`]).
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
