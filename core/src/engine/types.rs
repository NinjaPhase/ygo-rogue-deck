//! The duel's public types, and the bookkeeping types it keeps internally.

use super::*;

/// At most this many target lists are offered for one card (a safety cap
/// on choices with many cards to pick from).
pub(super) const MAX_OPTIONS: usize = 2000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DuelConfig {
    pub seed: u64,
    pub first_player: PlayerId,
    /// End the duel (decided on LP) once this turn would be exceeded.
    pub max_turns: Option<u32>,
    /// Lasting ATK/DEF boosts to each player's own monsters (Rogue Mode
    /// sigils).
    pub boosts: [Vec<StatBoost>; 2],
    /// Starting LP per player, instead of `STARTING_LP`.
    pub starting_lp: Option<[i32; 2]>,
    /// Each player's Extra Deck (Fusion Monsters).
    pub extra: [Vec<CardId>; 2],
    /// Each player's Rogue sigils with duel effects.
    #[serde(default)]
    pub sigils: [Vec<SigilCard>; 2],
    /// Each player's opening hand size, instead of `OPENING_HAND` (a
    /// Shadow Duel curse: Thin Ranks).
    #[serde(default)]
    pub opening_hand: [Option<usize>; 2],
    /// Each player's hand size limit, instead of `HAND_LIMIT` (a Shadow
    /// Duel curse: Hand Limiter).
    #[serde(default)]
    pub hand_limit: [Option<usize>; 2],
    /// Cards each player takes from their Deck into their hand as the duel
    /// starts, before the opening hand (Set It Up; one not in the Deck is
    /// skipped).
    #[serde(default)]
    pub in_hand: [Vec<CardId>; 2],
    /// What each player's own cards are also treated as, wherever they are
    /// (Rogue sigils DNA Rewrite and Name Changer).
    #[serde(default)]
    pub treat_as: [TreatAs; 2],
    /// Each player's weighted coins and dice (Rogue sigils Weighted Coins
    /// and Weighted Dice).
    #[serde(default)]
    pub luck: [Luck; 2],
}

/// What a player's own monsters are also treated as for a whole duel,
/// wherever they are (hand, Deck, Extra Deck, field, GY, banished): read by
/// `Duel::race_of` and the name, Type and subtype checks of card filters
/// and sigil boosts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreatAs {
    /// Their monsters are this Type instead of their own (DNA Rewrite).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
    /// Their monsters are also of these archetypes: a card filter or sigil
    /// boost that looks for the name matches them (Name Changer).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archetypes: Vec<String>,
    /// Their monsters also have these subtypes (Name Changer's Toon).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<Subtype>,
}

impl TreatAs {
    pub fn is_empty(&self) -> bool {
        self.race.is_none() && self.archetypes.is_empty() && self.subtypes.is_empty()
    }
}

/// How a player's own coin tosses and dice rolls land: the favoured face
/// counts as `weight` plain faces (Weighted Coins: heads or tails twice as
/// likely; Weighted Dice: the number three times as likely).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Luck {
    /// The favoured coin face (heads: true) and its weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coin: Option<(bool, u32)>,
    /// The favoured die number (1 to 6) and its weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub die: Option<(u8, u32)>,
}

/// Sigil cards get ids from here up (real card ids are under 10^8).
pub const SIGIL_ID_BASE: CardId = 1_000_000_000;

/// A Rogue sigil's duel effects, held by its owner for the whole duel in
/// their sigil zone (`Location::Sigil`): usable like a face-up card's that
/// nothing can touch.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SigilCard {
    pub name: String,
    #[serde(default)]
    pub text: String,
    pub effects: Vec<EffectDecl>,
    /// What it does as the duel starts, outside any chain (see
    /// [`StartOp`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start: Vec<StartOp>,
    /// Custom Tokens its effects summon, not in the card database
    /// (`assets/data/rogue/tokens.json`: upstream's Moth Token...).
    /// `Duel::new` adds them to the duel's own cards.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<CardData>,
}

/// Something a sigil does as the duel starts (upstream's `EVENT_STARTUP`
/// relics), by the rules rather than as an effect: nothing can respond to
/// it or negate it. `Duel::new` runs them for the first player, then the
/// other, each sigil's in order. "Random" picks use the duel's seeded RNG.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum StartOp {
    /// Before the opening hands are drawn, add up to `count` random cards
    /// matching `filter` from the Deck to the hand, so they come on top of
    /// the opening hand. With `create`: when the Deck holds no match, a new
    /// copy of that card from outside the Duel instead (Metal Coating,
    /// LEVEL UP); with no `filter`, always that (the Deck is not looked at).
    ToHand {
        #[serde(default)]
        filter: Option<CardFilter>,
        #[serde(default = "one")]
        count: usize,
        #[serde(default)]
        create: Option<CardId>,
    },
    /// Before the opening hands are drawn, place 1 random card matching
    /// `filter` from the Deck face-up in the Spell & Trap Zone (a Field
    /// Spell in the Field Zone), without activating it: no cost is paid
    /// (Toon Premiere). `create` as for `to_hand` (Pyramid of Lightning: a
    /// new card, the Deck's are left). Nothing if the zone is full.
    Place {
        #[serde(default)]
        filter: Option<CardFilter>,
        #[serde(default)]
        create: Option<CardId>,
    },
    /// After both opening hands are drawn, shuffle a new copy of `id` from
    /// outside the Duel into the opponent's Deck face-up: drawing it runs
    /// its `drawn` effect (Parasite Infestation).
    PlantInOpponentDeck { id: CardId },
    /// Before the opening hands are drawn, Set 1 random card matching
    /// `filter` from the Deck face-down in the Spell & Trap Zone (Rogue
    /// sigil Pure Chaos). Nothing if the zone is full.
    Set { filter: CardFilter },
    /// After both opening hands are drawn, Special Summon `count` Tokens
    /// `id` to the field in face-up Defense Position (as many as fit, none
    /// while Special Summons are barred); each one's controller takes
    /// `leave_damage` when it leaves the field (Shadow Duel curse Ojamagic,
    /// amplified).
    Token {
        id: CardId,
        #[serde(default = "one")]
        count: usize,
        #[serde(default)]
        leave_damage: Option<i32>,
    },
    /// Before the opening hands are drawn, add 1 random pair of `pairs` to
    /// the hand: each card from the Deck, or a new copy from outside the
    /// Duel when the Deck holds none (Guardian's Armory: a Guardian and its
    /// Equip Spell).
    ToHandPair { pairs: Vec<Vec<CardId>> },
}

fn one() -> usize {
    1
}

impl StartOp {
    /// It runs after both opening hands are drawn (otherwise before).
    pub fn after_opening_hands(&self) -> bool {
        matches!(self, StartOp::PlantInOpponentDeck { .. } | StartOp::Token { .. })
    }

    /// The cards it brings from outside the Duel.
    pub fn created(&self) -> Vec<CardId> {
        match self {
            StartOp::ToHand { create, .. } | StartOp::Place { create, .. } => create.iter().copied().collect(),
            StartOp::PlantInOpponentDeck { id } | StartOp::Token { id, .. } => vec![*id],
            StartOp::ToHandPair { pairs } => pairs.iter().flatten().copied().collect(),
            StartOp::Set { .. } => Vec::new(),
        }
    }
}

/// One thing done to a duel, kept so the duel can be rebuilt (a quick-save).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Act(Action),
    FullChain { player: PlayerId, on: bool },
    Surrender(PlayerId),
}

/// A duel's inputs and every step taken: replaying it rebuilds the duel
/// exactly (the engine is deterministic from `cfg.seed`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuelRecord {
    pub decks: [Vec<CardId>; 2],
    pub cfg: DuelConfig,
    pub steps: Vec<Step>,
}

/// Why a response window is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowCause {
    /// A monster would be summoned: only summon negation (Solemn Judgment,
    /// Horn of Heaven) can be used.
    Summoning(CardRef),
    /// A monster was summoned.
    Summon(CardRef),
    /// `attacker` declared an attack.
    Attack { attacker: CardRef, target: AttackTarget },
    /// Damage calculation of `attacker`'s attack is about to happen.
    DamageCalc { attacker: CardRef, target: AttackTarget },
    /// The turn player entered this phase.
    Phase(Phase),
    /// A card was activated: respond to the chain.
    Chain,
    /// Something happened that "when" traps answer.
    Event(Happening),
}

/// Something that happened, for `when` and `whenever` effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Happening {
    pub kind: EventKind,
    /// The player it happened to.
    pub player: PlayerId,
    /// How many cards it involved.
    pub count: usize,
    /// The card involved (a Set or summoned monster), if one.
    pub card: Option<CardRef>,
}

/// What kind of decision the engine is waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// The turn player acts freely in the current phase.
    Idle,
    /// The prompted player may activate something (or `Pass`).
    Window { cause: WindowCause },
    /// A mandatory effect (a flip effect) must pick its targets: one of the
    /// `Activate` actions (`source` is the monster's zone).
    ChooseTargets { source: CardRef },
    /// The resolving `card`'s effect tosses a coin: call heads or tails
    /// (`Action::CallCoin`), like ygopro's `Duel.AnnounceCoin`.
    CallCoin { card: CardId },
    /// The resolving `card`'s effect asks for its `index`th declaration
    /// (`Action::Declare`, one of `Duel::declare_options`).
    Declare { card: CardId, index: usize },
    /// The resolving `card`'s effect has the player pick a card
    /// (`Action::Pick`, one of `Duel::pick_options`), like ygopro's
    /// `Duel.SelectMatchingCard` in an operation.
    Pick { card: CardId },
    /// The opponent's monsters changed after the monster in `attacker`'s
    /// zone declared its attack (a replay): attack again (one of the
    /// `Attack` actions) or not (`Pass`; it has still attacked).
    Replay { attacker: usize },
    /// The turn player's monster in `attacker`'s zone attacks one of the
    /// player's monsters, and they choose which (one of the `Attack`
    /// actions): Patrician of Darkness.
    AttackTarget { attacker: usize },
    /// The player tossed a coin or rolled a die for the resolving `card`'s
    /// effect and may toss or roll again (`Action::Retry`): Rogue sigil
    /// Let's Go Gambling.
    Retry { card: CardId },
    /// The player chooses the result of their toss for the resolving
    /// `card`'s effect: a die's number (`die`) or a coin's face
    /// (`Action::ChooseToss`): Rogue sigil Divine Gambler.
    ChooseToss { card: CardId, die: bool },
    /// The resolving `card`'s effect Special Summons `monster` and the
    /// player chooses its position (`Action::ChoosePosition`): face-up
    /// Attack or Defense.
    ChoosePosition { card: CardId, monster: CardId },
    /// A script's `choose_player()` (Mooyan Curry): the player chooses
    /// themself or their opponent (`Action::ChoosePlayer`).
    ChoosePlayer { card: CardId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prompt {
    pub player: PlayerId,
    pub kind: PromptKind,
}

/// An `Operation::Watch` waiting for its conditions.
#[derive(Debug, Clone)]
pub(super) struct Watch {
    pub(super) player: PlayerId,
    pub(super) card: CardId,
    pub(super) source: Option<CardRef>,
    pub(super) turn: u32,
    pub(super) cond: Vec<Condition>,
    pub(super) then: Vec<Operation>,
}

/// One activation on the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub player: PlayerId,
    /// Where the card is (its zone after activation; the monster's zone
    /// for a flip effect).
    pub source: CardRef,
    pub card: CardId,
    pub trigger: Trigger,
    /// The chosen cards and who they were when chosen.
    pub targets: Vec<(CardRef, CardId)>,
    /// The monster that opened the window it answered.
    pub trigger_card: Option<CardRef>,
    /// Which card `trigger_card` was then, to find it again if it moved
    /// within its hand, GY or banished pile before the link resolves.
    pub trigger_id: Option<CardId>,
    /// The link (chain index) this one answered, for `opponent_activates`.
    pub answers: Option<usize>,
    /// Negated: it resolves without effect.
    pub negated: bool,
    /// Traps its destroy replacement covers, flagged when it was activated
    /// (Fake Trap).
    pub protects: Vec<(CardRef, CardId)>,
    /// The ATK of the monsters tributed as its cost.
    pub cost_atk: i32,
    /// The activation of a Spell/Trap Card (not a monster's effect or a
    /// mandatory effect).
    pub card_activation: bool,
    /// Its controller's call for its coin toss (heads: true), once made.
    pub call: Option<bool>,
    /// The declarations made for it so far.
    pub declared: Vec<u32>,
    /// How many cards the event it answers involved.
    pub event_count: usize,
    /// Bait Doll: what the forced trap's controller chose for it.
    pub forced: Option<Vec<CardRef>>,
    /// Which of the card's effects it is.
    pub effect: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Window {
    pub(super) responder: PlayerId,
    pub(super) cause: WindowCause,
    /// The other player passed just before (both passing resolves the chain).
    pub(super) other_passed: bool,
}

/// A destroy replacement waiting on one chain link (Fake Trap): when that
/// link destroys any of `protects`, `by` is destroyed instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DestroyReplace {
    pub(super) by: CardRef,
    pub(super) card: CardId,
    pub(super) link: usize,
    pub(super) protects: Vec<(CardRef, CardId)>,
}

/// A mandatory effect waiting to start a chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pending {
    pub(super) player: PlayerId,
    pub(super) source: CardRef,
    pub(super) card: CardId,
    pub(super) trigger: Trigger,
    pub(super) trigger_card: Option<CardRef>,
    /// Which card `trigger_card` was when the trigger happened (see
    /// `Link::trigger_id`).
    pub(super) trigger_id: Option<CardId>,
    pub(super) event_count: usize,
}

/// A pick waiting on a player (see `PromptKind::Pick`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Picking {
    pub(super) player: PlayerId,
    pub(super) card: CardId,
    pub(super) name: String,
    pub(super) prompt: String,
    pub(super) good: bool,
    pub(super) options: Vec<CardRef>,
    /// The player may stop picking (`Action::Pass`).
    pub(super) up_to: bool,
    /// How many cards must still be picked before the player may stop.
    pub(super) min: usize,
    /// How many cards the effect still takes at most.
    pub(super) max: usize,
    /// A discard down to the hand size limit at the end of the turn, not an
    /// effect's pick: `picked` holds the cards chosen so far, discarded
    /// together once the last is (so the hand's indices hold till then).
    pub(super) hand_limit: bool,
    pub(super) picked: Vec<CardRef>,
}

/// How many cards a pick still takes (see `Duel::pick_progress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickProgress {
    /// Cards that must still be picked.
    pub min: usize,
    /// Cards that can still be picked (never more than there are options).
    pub max: usize,
}

/// A card banished for a while (Dimensionhole, Lightforce Sword).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TimedReturn {
    pub(super) owner: PlayerId,
    pub(super) card: CardId,
    /// The Monster Zone (and position) it comes back to; `None`: the hand.
    pub(super) zone: Option<(PlayerId, usize, Position)>,
    /// Whose Standby Phases count down.
    pub(super) of: PlayerId,
    pub(super) left: u32,
}

/// What happens next once nothing is waiting for a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Todo {
    Window { responder: PlayerId, cause: WindowCause },
    Effect(Pending),
    /// Start of the damage step of a declared attack.
    DamageStart { attacker: usize, card: CardId, target: AttackTarget, defender: Option<CardId> },
    /// Damage calculation (`flipped`: the target was flipped face-up at
    /// the start of the damage step).
    DamageCalc { attacker: usize, card: CardId, target: AttackTarget, defender: Option<CardId>, flipped: Option<CardId> },
    /// A summon that wasn't negated succeeds: its window and effects follow.
    SummonDone { r: CardRef, card: CardId, kind: SummonKind },
    /// The Draw Phase's normal draw, after what happens before it (Freed,
    /// Maharaghi).
    NormalDraw { player: PlayerId },
}

/// How a monster is being summoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SummonKind {
    Normal,
    Flip,
    Special,
}

/// Operations waiting for a later time (`Operation::Later`).
#[derive(Debug, Clone)]
pub(super) struct LaterOp {
    pub(super) at: LaterAt,
    pub(super) turn: u32,
    pub(super) player: PlayerId,
    pub(super) card: CardId,
    pub(super) this: Option<CardRef>,
    pub(super) chosen: Vec<(String, Vec<(CardRef, CardId)>)>,
    pub(super) ops: Vec<Operation>,
    /// The cards the operation before it acted on (`Amount::Last`).
    pub(super) last: Vec<(PlayerId, CardId)>,
}

/// What damage calculation would do as things stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct BattleOutcome {
    pub(super) destroy_attacker: bool,
    pub(super) destroy_defender: bool,
    /// The battle damage each player would take, and the monster dealing it.
    pub(super) damage: [Option<(CardRef, i32)>; 2],
}
