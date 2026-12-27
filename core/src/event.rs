use serde::{Deserialize, Serialize};

use crate::action::AttackTarget;
use crate::card::CardId;
use crate::state::{CardRef, DuelResult, Location, PlayerId, Position};
use crate::Phase;

/// Something that happened in the duel, for logs and UI animation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    DuelStart { first_player: PlayerId },
    TurnStart { turn: u32, player: PlayerId },
    PhaseChanged { player: PlayerId, phase: Phase },
    /// The turn player skips this phase (Time Seal).
    PhaseSkipped { player: PlayerId, phase: Phase },
    Draw { player: PlayerId, card: CardId },
    Summon { player: PlayerId, card: CardId, zone: usize, set: bool },
    FlipSummon { player: PlayerId, card: CardId, zone: usize },
    PositionChanged { player: PlayerId, zone: usize, position: Position },
    /// A Spell/Trap was Set (`card`: which; 0 in logs from before it was kept).
    SetSpellTrap {
        player: PlayerId,
        zone: usize,
        #[serde(default)]
        card: CardId,
        /// A Field Spell, Set in the field zone (`zone` is then 0).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        field: bool,
    },
    /// `link`: the chain link it starts (1 for the first), 0 if it starts
    /// none (it resolves at once).
    Activate {
        player: PlayerId,
        card: CardId,
        targets: Vec<CardRef>,
        #[serde(default)]
        link: usize,
        /// Where it is activated: its zone, the hand, or the GY (Sangan).
        #[serde(default)]
        from: Option<CardRef>,
    },
    /// The effect of `player`'s `card`, at `at`, applies now with no
    /// activation and no chain (Fire Princess, Skull Invitation): what it
    /// does comes next. Only to show it: it counts as no activation.
    Applies { player: PlayerId, card: CardId, at: CardRef },
    Equip { player: PlayerId, card: CardId, to: CardRef },
    Tribute { player: PlayerId, card: CardId },
    Attack { player: PlayerId, attacker: usize, target: AttackTarget },
    Flip { player: PlayerId, zone: usize, card: CardId },
    /// Damage calculation: the attack went through, and `card` in `attacker`
    /// fought with `atk` ATK. `defender`: the monster it fought (`None`: a
    /// direct attack), with `against` ATK, or DEF when `defense`. The damage
    /// and what is destroyed follow.
    Battled {
        attacker: CardRef,
        card: CardId,
        atk: i32,
        defender: Option<(CardRef, CardId)>,
        against: i32,
        defense: bool,
    },
    /// `battle`: destroyed by battle (else by a card effect or rule).
    Destroyed { player: PlayerId, card: CardId, #[serde(default)] battle: bool },
    SentToGrave { player: PlayerId, card: CardId },
    Discard { player: PlayerId, card: CardId },
    /// A monster was Special Summoned from a Graveyard.
    SpecialSummon { player: PlayerId, card: CardId, zone: usize },
    /// A Fusion Monster was summoned from the Extra Deck.
    FusionSummon { player: PlayerId, card: CardId, zone: usize },
    /// A Ritual Monster was Ritual Summoned.
    RitualSummon { player: PlayerId, card: CardId, zone: usize },
    /// `player`'s hand was shown to their opponent.
    HandRevealed { player: PlayerId, cards: Vec<CardId> },
    /// A Fusion Monster went back to the Extra Deck.
    ReturnedToExtra { player: PlayerId, card: CardId },
    /// A set card was shown to both players and stays set.
    Revealed { player: PlayerId, card: CardId },
    /// `viewer` looked at `player`'s `card` in their hand or Deck (`loc`):
    /// only `viewer` is shown which. Hidden information: never show `card`
    /// to the other player.
    Looked { viewer: PlayerId, player: PlayerId, loc: Location, card: CardId },
    /// The chain starts resolving (`links` cards, last first).
    ChainResolving { links: usize },
    /// Chain link `link` (1 for the first) starts to resolve: `player`'s
    /// `card`. `negated`: it was negated, and does nothing.
    ChainLink { player: PlayerId, card: CardId, link: usize, negated: bool },
    /// A monster on the field went back to its owner's hand.
    ReturnedToHand { player: PlayerId, card: CardId },
    /// A card was banished from a Graveyard.
    /// `by`: the player whose effect banished it.
    Banished { player: PlayerId, card: CardId, #[serde(default)] by: PlayerId },
    /// `player`'s card was banished face-down: which one isn't said.
    BanishedFaceDown { player: PlayerId },
    /// A Field Spell was activated into `player`'s field zone.
    FieldActivated { player: PlayerId, card: CardId },
    /// `battle`: battle damage. `burn`: effect damage. Neither: a gain, or
    /// LP paid or lost.
    LpChanged { player: PlayerId, delta: i32, lp: i32, #[serde(default)] battle: bool, #[serde(default)] burn: bool },
    /// `player` called a coin toss (heads or tails), like ygopro's
    /// `HINT_OPSELECTED` after `Duel.AnnounceCoin`.
    CoinCalled { player: PlayerId, heads: bool },
    /// Coins were tossed for `player`'s effect, all at once (`true`:
    /// heads), like ygopro's `MSG_TOSS_COIN`.
    CoinToss { player: PlayerId, results: Vec<bool> },
    /// `player` took control of a monster, now in their zone `zone`.
    ControlChanged { player: PlayerId, card: CardId, zone: usize },
    /// An activation or summon was negated and the card destroyed.
    /// `by`: the card that negated it, when known.
    Negated {
        player: PlayerId,
        card: CardId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<CardId>,
    },
    /// A card went from a GY or Deck to its owner's hand.
    AddedToHand { player: PlayerId, card: CardId },
    /// A card was put on top of (or under) its owner's Deck.
    ReturnedToDeck { player: PlayerId, card: CardId, bottom: bool },
    DeckShuffled { player: PlayerId },
    /// The turn player's Battle Phase ended early.
    BattlePhaseEnded { player: PlayerId },
    /// A die was rolled for `player`'s effect.
    DiceRolled { player: PlayerId, result: u8 },
    /// A sigil or curse of `player` applies an effect with no chain
    /// (Ojamagic; a Summon by Fusion Time).
    SigilApplied { player: PlayerId, card: CardId },
    /// `player`'s LP were 0 and their sigil `card` (its id: `sigil`) made
    /// them `lp` instead (Phoenix Feather).
    SavedAtZero { player: PlayerId, card: CardId, sigil: String, lp: i32 },
    /// Sigils or curses (`by`) made the damage `player` takes less: `left`
    /// of `full` (0: none). Told before the damage left, if any.
    DamageCut { player: PlayerId, full: i32, left: i32, battle: bool, by: Vec<CardId> },
    /// `player`'s Doomsday Clock (`card`) strikes the opponent: how often it
    /// already did, and how much of the damage is what it stopped since.
    /// Told before the damage.
    ClockStruck { player: PlayerId, card: CardId, strikes: i32, stored: i32 },
    /// The sigil or curse `card` turns `player`'s next LP change around: to
    /// a gain (`gain`; `cost`: LP they would have paid, else damage), or a
    /// gain to damage.
    TurnedAround { player: PlayerId, card: CardId, gain: bool, cost: bool },
    /// `player`'s `card` was the `n`th of `of` cards the sigil `by` counts
    /// on their way to a GY (The Third Gate): the last is banished.
    Counted { player: PlayerId, card: CardId, by: CardId, n: u32, of: u32 },
    /// `player`'s `card` at `at` would have been destroyed (`battle`: by
    /// battle, else by an effect), but for their sigil or curse `by`.
    Saved { player: PlayerId, card: CardId, at: CardRef, battle: bool, by: CardId },
    /// The attack of `player`'s monster was negated.
    AttackNegated { player: PlayerId },
    /// The current attack changed: now `attacker` (zone) attacks `target`,
    /// a zone of the opponent's, or of `player`'s own when `own` (Ancient
    /// Lamp).
    AttackChanged {
        player: PlayerId,
        attacker: usize,
        target: AttackTarget,
        #[serde(default)]
        own: bool,
    },
    /// `player` declared `label` (a Type, Attribute, card name, zone or
    /// option) for `card`'s effect.
    Declared { player: PlayerId, card: CardId, label: String },
    /// `player`'s turn was skipped.
    TurnSkipped { player: PlayerId },
    DuelEnd { result: DuelResult },
    /// A card was put face-up in a Spell & Trap Zone or the Field Zone
    /// without being activated (a sigil, as the duel starts).
    Placed { player: PlayerId, card: CardId },
}
