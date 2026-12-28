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
    /// Starting LP per player, instead of `STARTING_LP`.
    pub starting_lp: Option<[i32; 2]>,
    /// Each player's Extra Deck (Fusion Monsters).
    pub extra: [Vec<CardId>; 2],
    /// Each player's Rogue Mode sigils and curses, in order: sigils, then
    /// curses.
    #[serde(default, skip_serializing_if = "no_sigils")]
    pub sigils: [Vec<SigilCard>; 2],
    /// Each player's Duel Spirit (Spirit Mode), if they play as one.
    #[serde(default, skip_serializing_if = "no_spirits")]
    pub spirits: [Option<DuelSpirit>; 2],
}

/// The Duel Spirit a player plays as: off the field, it holds Spell
/// Counters. What it does (its passive, its groups, its buffs) is in
/// `DuelConfig::sigils`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelSpirit {
    /// Its card: a monster with that name has "your Duel Spirit's name".
    pub card: CardId,
    /// The Types of its focus monsters.
    pub races: Vec<String>,
    /// Its focus monsters are those of this Level or lower, whatever their
    /// Type (Baby Dragon).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<u8>,
    /// The ids among its player's sigils that are groups, whose
    /// `SigilCard::carried` is their Rank.
    pub groups: Vec<String>,
    /// The coins its player had as the Duel started (Treasury).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub coins: u32,
    /// The cards its player won from the card roulette this run (Souvenir,
    /// Doggy Bag).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub won: Vec<CardId>,
}

fn no_spirits(s: &[Option<DuelSpirit>; 2]) -> bool {
    s.iter().all(Option::is_none)
}

fn no_sigils(s: &[Vec<SigilCard>; 2]) -> bool {
    s.iter().all(Vec::is_empty)
}

/// A sigil or curse a player has in a Duel. Two copies of one are two of
/// these, each with its own "once per" uses (rule
/// `sigil-copies-have-their-own-uses`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SigilCard {
    /// Its id in `sigils.dat` (`script::file::amplified_key` for a curse's
    /// amplified version).
    pub id: String,
    /// Its name, as shown.
    pub name: String,
    /// What its player chose as they gained it (`chosen()`): a Type, as in
    /// `effects::RACES` (DNA Rewrite), an archetype (Name Changer), a coin's
    /// face or a die's number (Weighted Coins, Weighted Dice).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
    /// What its run counted for it in earlier Duels (`carried()`): Ritual
    /// Summons (Ritual Scar, Grand Ritual Altar), turns (Ominous Clock).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub carried: u32,
    /// Its place in the game's lists, curses first, from 1 (see
    /// `rogue::RogueData::place_sigils`): the order its effects go on a
    /// chain in, beside others that triggered with them (rule
    /// `sigil-trigger-order`). 0: not in the lists.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub place: u32,
    /// Its script, for one written in the run (Pure Chaos): the YGOScript
    /// source, compiled as the Duel starts. `None`: `sigils.dat`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Sigils and curses get card ids from here up in a Duel (real card ids are
/// under 10^8), one for each copy.
pub const SIGIL_ID_BASE: CardId = 1_000_000_000;

/// Tokens about to be Summoned (`summon_tokens(..., atk =, level =, race =)`):
/// their original ATK and DEF, and the rest, when not as printed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenNext {
    pub stats: Option<[i32; 2]>,
    pub traits: crate::state::Traits,
    /// Damage to its controller as it leaves the field (Ojamagic).
    pub leave_damage: i32,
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
    /// A monster was summoned.
    Summon(CardRef),
    /// A monster is being summoned, not yet successfully: only what
    /// negates a summon can be activated (Solemn Judgment).
    WouldSummon(CardRef),
    /// `attacker` declared an attack.
    Attack { attacker: CardRef, target: AttackTarget },
    /// Damage calculation of `attacker`'s attack is about to happen.
    DamageCalc { attacker: CardRef, target: AttackTarget },
    /// The turn player entered this phase.
    Phase(Phase),
    /// A card was activated: respond to the chain.
    Chain,
    /// Things just happened (`Duel::happenings`, `from..to`) that Set
    /// Traps answer: damage taken (Numinous Healer), a card sent to the GY
    /// (Michizure), a monster Set (Shadow of Eyes).
    Happened { from: u16, to: u16 },
}

/// Something that happened that a Set Trap can answer once the duel is
/// open again (`Trigger::Happened`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happening {
    /// `player` took damage, battle or effect; `direct`: battle damage
    /// from a direct attack (Sebek's Blessing).
    Damage { player: PlayerId, direct: bool },
    /// `card` went to its owner's GY, at `at`: from the field or not,
    /// destroyed by an effect of whose card (`None`: not destroyed by an
    /// effect).
    ToGrave { at: CardRef, card: CardId, from_field: bool, destroyed_by: Option<PlayerId> },
    /// A monster was Set at `at`.
    Set { at: CardRef, card: CardId },
    /// The monster at `at` was equipped with an Equip Card.
    Equipped { at: CardRef, card: CardId },
    /// `player` drew, in their Draw Phase's draw or not (Appropriate).
    Drew { player: PlayerId, in_draw_phase: bool },
    /// The card at `at` was drawn by its player's normal draw (Drop Off).
    NormalDraw { at: CardRef, card: CardId },
    /// A monster of `player`'s went from the field to the hand by an
    /// effect of `by`'s (Major Riot).
    Returned { player: PlayerId, by: PlayerId },
    /// `player` discarded from the hand (Forced Requisition).
    HandDiscard { player: PlayerId },
    /// The only monster a battle destroyed went to its owner's GY, at
    /// `at`, from `controller`'s field (Time Machine).
    BattleDestroyed { at: CardRef, card: CardId, controller: PlayerId },
    /// The face-up Attack Position monster at `at` was changed to face-up
    /// Defense Position (Tragedy).
    ToDefense { at: CardRef, card: CardId },
    /// A monster of `controller`'s was destroyed on the field, by battle or
    /// an effect, and went to its owner's GY, at `at` (Desrook Archfiend);
    /// by battle or not, in the Damage Step or not (Soul Rope).
    MonsterDestroyed { at: CardRef, card: CardId, controller: PlayerId, battle: bool, damage_step: bool },
    /// A Counter Trap Card of `player`'s negated the activation of an
    /// opponent's card or effect, outside the Damage Step (Van'Dalgyon the
    /// Dark Dragon Lord).
    CounterNegated { player: PlayerId },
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
    /// The resolving `card`'s effect has the player pick a card
    /// (`Action::Pick`, one of `Duel::pick_options`).
    Pick { card: CardId },
    /// The opponent's monsters changed after the monster in `attacker`'s
    /// zone declared its attack (a replay): attack again (one of the
    /// `Attack` actions) or not (`Pass`; it has still attacked).
    Replay { attacker: usize },
    /// The resolving `card`'s effect Special Summons `monster` and the
    /// player chooses its position (`Action::ChoosePosition`): face-up
    /// Attack or Defense.
    ChoosePosition { card: CardId, monster: CardId },
    /// A script's `choose_player()` (Mooyan Curry): the player chooses
    /// themself or their opponent (`Action::ChoosePlayer`).
    ChoosePlayer { card: CardId },
    /// A script's `call_coin()` (Time Wizard): the player calls Heads or
    /// Tails (`Action::CallCoin`) before the coin is tossed.
    CallCoin { card: CardId },
    /// A script's `ask(...)`: the player answers yes or no
    /// (`Action::Answer`); `Duel::ask_text` is the question.
    Ask { card: CardId },
    /// A script's `declare(...)`: the player declares one of
    /// `Duel::declare_options` (`Action::Declare`).
    Declare { card: CardId },
    /// A script's `normal_summon_or_set`: the player Normal Summons or
    /// Sets 1 monster from their hand for `card`'s effect, with the same
    /// actions as in their own Main Phase (`Action::NormalSummon`,
    /// `Action::SetMonster`), the turn's Normal Summon not used up.
    SummonOrSet { card: CardId },
}

/// A banished card coming back at a player's Standby Phase (Dimensionhole,
/// Lightforce Sword).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedReturn {
    pub card: CardId,
    /// The card banished (found again from it).
    pub is: Tracked,
    pub owner: PlayerId,
    /// Whose Standby Phases count.
    pub standby_of: PlayerId,
    /// Standby Phases left; back at the one that makes it 0.
    pub left: u32,
    /// The card that counts them, when it is more than one (Lightforce
    /// Sword, for Pyro Clock of Destiny).
    pub counter: Option<crate::pile::Uid>,
    /// A monster's zone and position (its zone is kept free); `None`: to
    /// its owner's hand.
    pub zone: Option<(PlayerId, usize, Position)>,
}

/// [`TimedReturn::left`] of a card back in this turn's End Phase (Strike
/// Ninja), not after some Standby Phases.
pub(super) const END_PHASE_RETURN: u32 = u32::MAX;

/// A card in the GY coming back to the field at a player's next Standby
/// Phase (Revival Jam): no chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedSummon {
    pub card: CardId,
    /// The card in the GY (found again from it).
    pub is: Tracked,
    pub owner: PlayerId,
    /// Whose Standby Phase: whose field it goes to.
    pub standby_of: PlayerId,
    pub position: Position,
}

/// An effect a card's resolution gave its player for the rest of the
/// turn (Last Will's summon): used once, from where the card is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grant {
    pub player: PlayerId,
    pub turn: u32,
    pub card: CardId,
    /// The card's own copy (its owner's GY, or banished).
    pub owner: PlayerId,
    pub uid: crate::pile::Uid,
    pub effect: usize,
}

/// A card's `from: later;` effect scheduled by `at_end_phase(<player>)`:
/// it resolves at the start of `whose` first End Phase after `turn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Later {
    pub player: PlayerId,
    pub turn: u32,
    pub whose: PlayerId,
    pub card: CardId,
    pub owner: PlayerId,
    pub effect: usize,
    /// In the End Phase of `turn` itself, whoever's (Super Rejuvenation).
    pub same_turn: bool,
    /// At the start of `whose` next Draw Phase, before the draw, instead
    /// of the End Phase (Maharaghi).
    pub draw: bool,
    /// Where the card was when it scheduled this, for a monster whose
    /// `from: later;` effect is about itself (Fiendish Engine Omega).
    pub at: Option<CardRef>,
}

/// Last Turn, resolved this turn: what it still does (rule `last-turn`).
#[derive(Debug, Clone)]
pub struct LastTurn {
    /// Who activated it.
    pub player: PlayerId,
    pub card: CardId,
    pub turn: u32,
    /// The monster its player kept.
    pub kept: Option<Tracked>,
    /// The monster the turn player summoned for it.
    pub summoned: Option<Tracked>,
    pub stage: LastTurnStage,
    /// While its Battle Phase is under way: the phase it interrupted, and
    /// the turn's own attacks, Battle Phase end and attacker as they were.
    pub back_to: Phase,
    pub saved: Vec<(Uid, u8, bool, Vec<Option<u32>>)>,
    pub battle_ended: Option<u32>,
    pub bp_attacker: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastTurnStage {
    /// The turn player is to summon from their Deck.
    Summon,
    /// They are picking it.
    Picking,
    /// Its Battle Phase is to start.
    Battle,
    /// Its Battle Phase is under way.
    InBattle,
    /// The End Phase decides the duel.
    Check,
}

/// A `from: registered;` effect waiting for its monster's battle damage
/// this turn (The Secret of the Bandit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registered {
    pub player: PlayerId,
    pub turn: u32,
    pub card: CardId,
    /// The card with the effect.
    pub is: Option<Tracked>,
    pub effect: usize,
    /// The monster's uid.
    pub monster: u32,
}

/// A card that went to a GY this turn, and why (`destroyed_in_battle`,
/// `sent_by_opponent`): Lady Panther, Fairy Guardian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraveLog {
    pub turn: u32,
    /// Whose GY.
    pub owner: PlayerId,
    pub card: Tracked,
    /// Destroyed by battle.
    pub battle: bool,
    /// Whose card's effect sent it there (none: battle or the rules).
    pub by: Option<PlayerId>,
    /// From whose Monster Zone it came, if it was a monster on the field
    /// (Last Will).
    pub from_monsters_of: Option<PlayerId>,
    /// Destroyed, by that player's card: the effect's, or the monster's
    /// it battled (Dark Necrofear).
    pub destroyed_by: Option<PlayerId>,
}

/// What a `declare(...)` declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclareKind {
    /// A monster Type (`effects::RACES`).
    Race,
    /// An Attribute (`effects::ATTRIBUTES`).
    Attribute,
    /// One of the script's own options ("ATK", "DEF").
    Option,
    /// A Main Monster Zone (Ground Collapse): "Your Monster Zone 3".
    Zone,
    /// Any card name (Prohibition): `Action::DeclareName`.
    Name,
    /// Which of the player's cards' effects that triggered at the same time
    /// goes on the chain next (never a sigil's: rule `sigil-trigger-order`): the cards' names.
    Order,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prompt {
    pub player: PlayerId,
    pub kind: PromptKind,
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
    /// Which card it is (rule `targets-are-cards`): `source` is found
    /// again from it as the link resolves.
    pub is: Option<Tracked>,
    /// The chosen cards: where each was when chosen, its code, and the
    /// card itself (found again from it as the link resolves).
    pub targets: Vec<(CardRef, CardId, Tracked)>,
    /// The monster that opened the window it answered.
    pub trigger_card: Option<CardRef>,
    /// Which card `trigger_card` was then, to find it again if it moved
    /// before the link resolves.
    pub trigger_id: Option<Tracked>,
    /// A sigil's: what else the event was.
    pub(super) news: News,
    /// Negated: it resolves without effect.
    pub negated: bool,
    /// The activation of a Spell/Trap Card (not a monster's effect).
    pub card_activation: bool,
    /// Which of the card's effects it is.
    pub effect: usize,
    /// The field cards its cost took away, which card each was and the
    /// ATK it had there face-up (Catapult Turtle's Tributed monster, for
    /// `sum(atk, $out.1)` as it resolves).
    pub left: Vec<Left>,
    /// Its cost's slots as paid, where they hold a card the cost moved
    /// from the hand or Deck to the GY (Armed Dragon LV5's sent monster,
    /// for `$out.1.atk` as it resolves).
    pub cost_outs: Vec<(u16, Vec<CardRef>)>,
    /// The card name declared as it was activated (Mind Crush), for
    /// `declared_name()` as it resolves.
    pub declared_name: Option<crate::CardId>,
    /// Which effect was chosen as it was activated (`choose_effect`: Don
    /// Zaloog).
    pub declared: Option<u16>,
    /// A Spell Card's activation: the cards face-up as it was activated
    /// that gain a Spell Counter as it resolves (rule `spell-counters`).
    pub spell_watchers: Vec<Tracked>,
    /// The cards face-up on the field as this Spell Card was activated: only
    /// they count it (Tower of Babel).
    pub(super) face_up: Vec<Tracked>,
    /// The Curses of Darkness face-up as this Spell Card was activated.
    pub curses: Vec<Tracked>,
    /// A Normal Trap's effect Trap of Darkness resolves as its own: Trap
    /// of Darkness's link, to finish once this one has resolved.
    pub(super) borrowed_by: Option<Box<Link>>,
    /// Its cost isn't paid, and has no picks (Spelleater's Rank III).
    pub(super) cost_free: bool,
    /// The group whose effect applies this Spell Card's: what it destroys,
    /// the group's effect does.
    pub(super) by_group: Option<CardId>,
}

/// In `used_this_turn`, the number of the Trap Card a `trap_same_turn()`
/// card let its player activate (Temple of the Kings).
pub(super) const SAME_TURN_TRAP: u16 = u16::MAX;

/// What a monster may do for the rest of a turn (`piercing_this_turn`,
/// `direct_attack_this_turn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TurnGrant {
    pub(super) is: Tracked,
    pub(super) turn: u32,
    /// Attack directly, while its ATK is no more than this (0: any); else
    /// its attacks pierce.
    pub(super) direct: Option<i32>,
}

/// A monster an effect of its owner's opponent destroyed while the owner had
/// it, now in the GY: till the owner's next Standby Phase is over (Vampire
/// Lord).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Avenged {
    pub(super) is: Tracked,
    pub(super) owner: PlayerId,
    /// Destroyed in this turn's Standby Phase of the owner: the next one
    /// counts.
    pub(super) in_standby: Option<u32>,
    /// It was face-up (Gernia).
    pub(super) face_up: bool,
}

/// Timidity: Set Spells and Traps aren't destroyed until the next End Phase
/// of `until`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct SetShield {
    pub(super) until: PlayerId,
    /// Resolved in that player's End Phase: not till this one ends.
    pub(super) in_end: Option<u32>,
}

/// A card taken off the field during this step: where it was, which card,
/// its ATK there (face-up, or its ATK if Set; 0 if not a monster),
/// whether it was face-up, and whether it was marked (`mark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    /// The monster it was equipped to or linked with (Kiryu).
    pub host: Option<Tracked>,
    /// The Level it had there (Metamorphosis).
    pub level: u8,
    /// [`FieldCard::own_standbys`] (Wave-Motion Cannon).
    pub standbys: u32,
    pub at: CardRef,
    pub card: CardId,
    pub atk: i32,
    pub def: i32,
    pub face_up: bool,
    pub marked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Window {
    pub(super) responder: PlayerId,
    pub(super) cause: WindowCause,
    /// The other player passed just before (both passing resolves the chain).
    pub(super) other_passed: bool,
}

/// A mandatory effect waiting to start a chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pending {
    pub(super) player: PlayerId,
    pub(super) source: CardRef,
    pub(super) card: CardId,
    pub(super) trigger: Trigger,
    pub(super) trigger_card: Option<CardRef>,
    /// Which card `source` is (found again from it).
    pub(super) is: Option<Tracked>,
    /// Which card `trigger_card` was when the trigger happened.
    pub(super) trigger_id: Option<Tracked>,
    pub(super) effect: usize,
    /// A sigil's: what else the event was.
    pub(super) news: News,
    /// Its place among its player's cards' effects that triggered with it, as
    /// they ordered them (0: not yet).
    pub(super) order: u8,
}

impl Link {
    /// The link `c` makes with these targets: an effect's activation, till
    /// `card_activation` says otherwise.
    pub(super) fn of(c: &Pending, targets: Vec<(CardRef, CardId, Tracked)>) -> Link {
        Link {
            player: c.player,
            source: c.source,
            card: c.card,
            trigger: c.trigger,
            is: c.is,
            targets,
            trigger_card: c.trigger_card,
            trigger_id: c.trigger_id,
            news: c.news,
            negated: false,
            card_activation: false,
            effect: c.effect,
            left: Vec::new(),
            cost_outs: Vec::new(),
            declared_name: None,
            declared: None,
            spell_watchers: Vec::new(),
            face_up: Vec::new(),
            curses: Vec::new(),
            borrowed_by: None,
            cost_free: false,
            by_group: None,
        }
    }
}

/// The Tributes of a Normal Summon or Set, already paid.
pub(super) struct TributesPaid {
    /// Fewer than usual, as a Duel Spirit's passive allows: the Spell
    /// Counters removed in place of the others.
    pub(super) by_spirit: Option<u32>,
    pub(super) count: usize,
    /// The zone of the first of its own monsters Tributed, where it goes.
    pub(super) onto: Option<usize>,
    /// Those in the GY: who controlled each, where it is, its card.
    pub(super) own: Vec<(PlayerId, CardRef, Option<CardId>)>,
    /// Each one's card in the GY and printed ATK.
    pub(super) mats: Vec<(Option<Tracked>, i32)>,
    /// Their original ATK.
    pub(super) atks: Vec<i32>,
}

/// A pick waiting on a player (see `PromptKind::Pick`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Picking {
    pub(super) player: PlayerId,
    pub(super) card: CardId,
    pub(super) prompt: String,
    pub(super) good: bool,
    /// The cards are shown to the picker though they are another
    /// player's hidden cards (Painful Choice: the opponent picks).
    pub(super) shown: bool,
    pub(super) options: Vec<CardRef>,
    /// How many cards must still be picked.
    pub(super) min: usize,
    /// How many cards it still takes at most.
    pub(super) max: usize,
    /// A discard down to the hand size limit at the end of the turn, not an
    /// effect's pick: `picked` holds the cards chosen so far, discarded
    /// together once the last is (so the hand's indices hold till then).
    pub(super) hand_limit: bool,
    pub(super) picked: Vec<CardRef>,
    /// The order of the picks matters (Big Eye: the first goes on top):
    /// the UI numbers them and waits for Done.
    pub(super) ordered: bool,
    /// A Ritual Summon's Tributes (Black Luster Ritual): the Level their
    /// Levels must make. The player picks any of `options` that still
    /// leave a way to finish (none more than needed) and stops with
    /// `Pass` once the Levels are made; `picked` holds the picks.
    pub(super) ritual: Option<i32>,
    /// With `ritual`: the Levels must make exactly that number, any cards
    /// (The Puppet Magic of Dark Ruler's banish).
    pub(super) sum_exact: bool,
    /// The monster to Tribute for an attack, not an effect's pick (Panther
    /// Warrior): the attacker's zone and its target, attacking once picked.
    pub(super) attack: Option<(usize, AttackTarget)>,
    /// No two cards of the same name (Mustering of the Dark Scorpions).
    pub(super) distinct: bool,
    /// The Fusion Materials of this Fusion Monster, picked one at a time:
    /// only cards that still leave a way to have them all; `picked` holds
    /// the picks.
    pub(super) fusion: Option<CardId>,
    /// A question beside the effect's own picks: these go to `Ctx::aside`.
    pub(super) aside: bool,
}

impl Picking {
    /// `player` picks `min` to `max` of `options` for `card`: a plain pick,
    /// the other fields as their notes say when they aren't used.
    pub(super) fn new(player: PlayerId, card: CardId, prompt: String, options: Vec<CardRef>, min: usize, max: usize) -> Picking {
        Picking {
            player,
            card,
            prompt,
            good: false,
            shown: false,
            options,
            min,
            max,
            hand_limit: false,
            picked: Vec::new(),
            ordered: false,
            ritual: None,
            sum_exact: false,
            attack: None,
            distinct: false,
            fusion: None,
            aside: false,
        }
    }

    /// `card` was picked. Whether there is more to pick.
    pub(super) fn take(&mut self, card: CardRef) -> bool {
        self.options.retain(|&r| r != card);
        self.min = self.min.saturating_sub(1);
        self.max = self.max.saturating_sub(1);
        self.max > 0 && !self.options.is_empty()
    }
}

/// A card destroyed instead of its controller's Trap Cards when the chain
/// link it answered would destroy them (Fake Trap's `destroy_instead`). It
/// stays on the field till the chain is resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Decoy {
    pub(super) player: PlayerId,
    pub(super) at: CardRef,
    pub(super) card: CardId,
    pub(super) is: Tracked,
    /// The chain index of the link it answered.
    pub(super) link: usize,
}

/// A player whose monsters the chain link `link` destroys none of as it
/// resolves (White Hole's `cannot_be_destroyed_by_answered`). The monsters
/// in their Monster Zones then, whichever they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Spared {
    pub(super) player: PlayerId,
    /// The chain index of the link answered.
    pub(super) link: usize,
}

/// How many cards a pick still takes (see `Duel::pick_progress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickProgress {
    /// Cards that must still be picked.
    pub min: usize,
    /// Cards that can still be picked (never more than there are options).
    pub max: usize,
}

/// What happens next once nothing is waiting for a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Todo {
    Window { responder: PlayerId, cause: WindowCause },
    Effect(Pending),
    /// Start of the damage step of a declared attack.
    DamageStart { attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked> },
    /// The Damage Step goes on after the attacker's `attacks_face_down`
    /// effect (Sasuke Samurai): the target is flipped, if it is still
    /// attacked.
    DamageFaceDown { attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked> },
    /// The Damage Step goes on after the `attacked_face_down` effect of
    /// the target the attack flipped (Blast Sphere, Ancient Lamp): damage
    /// calculation, if the attack still stands.
    DamageFlip { attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>, flipped: Option<Tracked> },
    /// Damage calculation (`flipped`: the target was flipped face-up at
    /// the start of the damage step).
    DamageCalc { attacker: usize, card: Tracked, target: AttackTarget, defender: Option<Tracked>, flipped: Option<Tracked> },
    /// The end of the Damage Step: the monsters destroyed by battle (where
    /// they are, which card) go to the GY, after the effects that
    /// damage calculation set off (FLIP, `attacked`) have resolved.
    /// `by[k]`: the monster that destroyed `destroyed[k]` by battle.
    /// `attacker`: the attacking monster, if damage calculation was
    /// performed (Spear Dragon's `damage_step_end`).
    DamageEnd { destroyed: [Option<(CardRef, CardId)>; 2], by: [Option<(CardRef, CardId)>; 2], attacker: Option<(CardRef, Tracked)>, defender: Option<(CardRef, Tracked)> },
    /// A monster is being summoned: each player may negate it (Solemn
    /// Judgment), then it succeeds (`SummonDone`).
    WouldSummon { r: CardRef, card: CardId, kind: SummonKind },
    /// A summon succeeded: its window and effects follow.
    SummonDone { r: CardRef, card: CardId, kind: SummonKind },
    /// Monsters summoned at the same time by one action (Multiply's
    /// Tokens, Valkyrion's three): one summon, with one window and one
    /// trigger of each card watching summons.
    /// At most one to each Monster Zone of both players.
    SummonGroup { group: [Option<(CardRef, CardId)>; 10], kind: SummonKind },
    /// A card's `from: later;` effect, due now (Sinister Serpent).
    RunLater(Later),
    /// An effect that applies at once, with no chain, from wherever its
    /// card is now (`left_field(this)`: Spiritual Energy Settle Machine).
    Unchained(Pending),
    /// The chain is done: `player` Normal Summons or Sets 1 monster for the
    /// effect of `card` (`normal_summon_or_set`).
    EffectSummon { player: PlayerId, card: CardId, untributed: u8 },
    /// The turn player's normal draw, after the effects that may replace it
    /// (Freed the Matchless General): not if one was activated.
    NormalDraw { player: PlayerId },
    /// A Field Spell an effect put on the field to activate it starts its
    /// chain (`activate_field_spell`: Heavenly Court).
    CardActivation(Pending),
}

/// How a monster is being summoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SummonKind {
    Normal,
    Flip,
    Special,
}

/// What damage calculation would do as things stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct BattleOutcome {
    pub(crate) destroy_attacker: bool,
    pub(crate) destroy_defender: bool,
    /// The attacker, the defender would be destroyed but for a sigil's
    /// protection that has a `limit:` (Gaia Plate), which this uses.
    pub(crate) kept: [bool; 2],
    /// They would be, but for whatever protects them.
    pub(crate) doomed: [bool; 2],
    /// The battle damage each player would take, had no sigil or curse cut
    /// it.
    pub(crate) full: [i32; 2],
    /// The battle damage each player would take, and the monster dealing it.
    pub(crate) damage: [Option<(CardRef, i32)>; 2],
    /// A sigil makes that damage effect damage (Scorching Strikes).
    pub(crate) burned: [bool; 2],
    /// The sigil that stopped it, with a `limit:` this uses (Straw Doll).
    pub(crate) stopped: [Option<super::sigil_damage::Stopper>; 2],
}
