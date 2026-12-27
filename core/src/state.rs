use serde::{Deserialize, Serialize};

use crate::card::CardId;
pub use crate::pile::{Card, Pile, Tracked, Uid};

pub const STARTING_LP: i32 = 8000;
pub const MONSTER_ZONES: usize = 5;
pub const SPELL_TRAP_ZONES: usize = 5;
/// The order free zones are filled in: from the center out.
pub const ZONE_FILL_ORDER: [usize; 5] = [2, 1, 3, 0, 4];
pub const OPENING_HAND: usize = 5;
pub const HAND_LIMIT: usize = 6;

pub type PlayerId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Position {
    FaceUpAttack,
    FaceDownDefense,
    FaceUpDefense,
}

impl Position {
    pub fn is_face_up(self) -> bool {
        self != Position::FaceDownDefense
    }
    pub fn is_attack(self) -> bool {
        self == Position::FaceUpAttack
    }
}

/// Where a card is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Location {
    Hand,
    Monster,
    SpellTrap,
    Grave,
    Deck,
    /// The Field Spell zone (`idx` is always 0).
    FieldZone,
    Banished,
    /// The Extra Deck (Fusion Monsters).
    Extra,
    /// A player's Rogue Mode sigils and curses. Not a place for cards: what
    /// is here is no card, on no field (rule `sigils-are-not-cards`).
    Sigil,
}

/// A reference to one card slot: `idx` is the hand/zone/pile index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CardRef {
    pub player: PlayerId,
    pub loc: Location,
    pub idx: usize,
}

impl CardRef {
    pub fn new(player: PlayerId, loc: Location, idx: usize) -> Self {
        Self { player, loc, idx }
    }
    pub fn monster(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::Monster, idx)
    }
    pub fn spell_trap(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::SpellTrap, idx)
    }
    pub fn hand(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::Hand, idx)
    }
    pub fn grave(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::Grave, idx)
    }
    pub fn field_zone(player: PlayerId) -> Self {
        Self::new(player, Location::FieldZone, 0)
    }
    pub fn extra(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::Extra, idx)
    }
    pub fn sigil(player: PlayerId, idx: usize) -> Self {
        Self::new(player, Location::Sigil, idx)
    }
}

/// What a monster copied from another card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copied {
    pub name: CardId,
    pub level: u8,
}

/// Level, Types and Attributes a face-up monster was given: a Token by the
/// sigil that Summoned it, or Tokens that copy a monster (Scapegoat Pasture).
/// What isn't given stays as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traits {
    pub level: Option<u8>,
    /// A bit for each of `effects::ALL_RACES`.
    pub races: Option<u32>,
    /// A bit for each of `effects::ALL_ATTRIBUTES`.
    pub attributes: Option<u8>,
    /// Till the end of that turn; `None`: while it is face-up.
    pub until: Option<u32>,
    /// When, by the count of `FieldCard::declared_at`: the last of these
    /// and of what cards declare counts.
    pub at: u32,
}

/// A card that is on the field. Spells/traps use `FaceDownDefense` for "set"
/// and `FaceUpAttack` for "face-up".
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldCard {
    pub card: CardId,
    /// Which card it is (rule `targets-are-cards`): kept while it moves
    /// within the field, with `life` (see `pile::Card`).
    #[serde(default = "crate::pile::fresh_uid")]
    pub uid: Uid,
    #[serde(default)]
    pub life: u32,
    pub position: Position,
    /// The turn it was placed on the field (a Set Trap can't be activated
    /// that turn).
    pub placed_turn: u32,
    pub attacked_this_turn: bool,
    /// Its battle position changed this turn (by its controller).
    pub position_changed_this_turn: bool,
    /// The monster this equip card is equipped to.
    pub equipped_to: Option<Tracked>,
    /// End Phases a lasting card has been on the field (`effects::Lasts`).
    pub counter: u32,
    /// Properly summoned (a Fusion Monster by Fusion Summon): it can be
    /// revived from the GY.
    pub proper: bool,
    /// The turn it was summoned (its position can't be changed that turn).
    pub summoned_turn: Option<u32>,
    /// The turn it was Normal or Flip Summoned (Infinite Dismissal).
    #[serde(default)]
    pub summoned_normally: Option<u32>,
    /// The turn it was last flipped face-up, by any means (a Spirit
    /// returns to the hand).
    #[serde(default)]
    pub flipped_turn: Option<u32>,
    /// The turn it was last Flip Summoned (Jack-in-the-Box).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flip_summoned: Option<u32>,
    /// The ATK it gained by `grow` while face-up, by the sigil (Beanstalk,
    /// Notched Blade): part of `boosts`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grown_by: Vec<(CardId, i32)>,
    /// ATK/DEF that became its original ones while it is face-up
    /// (Twin-Headed Behemoth's 1000).
    #[serde(default)]
    pub base_stats: Option<[i32; 2]>,
    /// The monster it copied, while it is face-up (Perfect Adaptation; its
    /// ATK and DEF are `base_stats`).
    #[serde(default)]
    pub copied: Option<Copied>,
    /// What it was given, in order.
    #[serde(default)]
    pub traits: Vec<Traits>,
    /// The name it has this turn (Mimicry).
    #[serde(default)]
    pub name_turn: Option<(CardId, u32)>,
    /// The cards it is treated as too, each in one turn (Tainted Goddess'
    /// Blessing).
    #[serde(default)]
    pub treated_as: Vec<(CardId, u32)>,
    /// Unaffected by other cards' effects till the end of this turn
    /// (Blue-Eyes Radiance).
    #[serde(default)]
    pub unaffected_until: Option<u32>,
    /// Not destroyed by card effects until the end of that turn's Standby
    /// Phase (Seal of the Sun).
    #[serde(default)]
    pub effect_proof_until: Option<u32>,
    /// The turn it was Normal Summoned in, not Set, while it stays face-up
    /// (Conscription Drum).
    #[serde(default)]
    pub normal_turn: Option<u32>,
    /// Counters each removed instead of it being destroyed by another
    /// card's effect (Magic Reflector).
    #[serde(default)]
    pub shields: u8,
    /// Its effects are negated for the rest of this turn (Mystic Probe).
    #[serde(default)]
    pub negated_turn: Option<u32>,
    /// Its controller can't change its position till the end of this turn
    /// (Goblin Attack Force: two turns on).
    #[serde(default)]
    pub kept_until: Option<u32>,
    /// The monsters it destroyed by battle: (the turn, their owner, the
    /// card) (Vampire Baby, Sword Hunter).
    #[serde(default)]
    pub battle_kills: Vec<(u32, PlayerId, CardId)>,
    /// What it declared (an index in `effects::RACES` for a Type: DNA
    /// Surgery).
    #[serde(default)]
    pub declared: Option<u16>,
    /// When it declared that, among the duel's declarations: the latest
    /// Type or Attribute given is the one that counts.
    #[serde(default)]
    pub declared_at: u32,
    /// The second thing it declared as it was activated (Abyssal
    /// Designator's Type, after its Attribute): `declared_second()`.
    #[serde(default)]
    pub declared_second: Option<u16>,
    /// Its `becomes_face_up(this)` effect applied as it last became
    /// face-up (Ojama King's zones): cleared while it is face-down.
    #[serde(default)]
    pub faced_up: bool,
    /// The LP its `lp_amount` cost paid (Bark of Dark Ruler).
    #[serde(default)]
    pub paid_lp: i32,
    /// A Trap Card that is a monster here (Embodiment of Apophis).
    #[serde(default)]
    pub trap_monster: Option<TrapMonster>,
    /// The Mirror Walls it attacked while face-up (where they are): its
    /// ATK is halved while each stays.
    #[serde(default)]
    pub halved_by: Vec<Tracked>,
    /// The Main Monster Zones it keeps unusable while face-up (Ground
    /// Collapse): (player, zone).
    #[serde(default)]
    pub locks: Vec<(PlayerId, usize)>,
    /// The card name it declared (Prohibition): while it is face-up, cards
    /// with that name can't be used.
    #[serde(default)]
    pub named: Option<CardId>,
    /// On the field when its name was declared (Prohibition): it can still
    /// be used.
    #[serde(default)]
    pub unprohibited: bool,
    /// A Spell or Trap Card Special Summoned as a Normal Monster (ATK 0/DEF
    /// 0) by Magical Hats: its own effects don't apply, and it is destroyed
    /// at the end of the Battle Phase.
    #[serde(default)]
    pub hat: bool,
    /// What a scripted equip gives its monster: ATK, DEF.
    pub script_equip: [i32; 2],
    /// It was Special Summoned (not Normal or Flip Summoned, nor Set).
    pub special: bool,
    /// The card whose effect Special Summoned it (`summoned_by ==
    /// monster_reborn`: Call of Darkness), while it stays on the field.
    #[serde(default)]
    pub summoned_by: Option<CardId>,
    /// What a scripted equip makes its monster's original ATK, DEF
    /// (`equip(..., original = true)`: Cocoon of Evolution).
    #[serde(default)]
    pub script_original: Option<[i32; 2]>,
    /// It is destroyed in an End Phase to come (Steel Scorpion).
    #[serde(default)]
    pub doom: Option<Doom>,
    /// It can't attack during this turn (Electric Lizard).
    #[serde(default)]
    pub no_attack_turn: Option<u32>,
    /// It can't attack in these turns (Harpie Lady 3).
    #[serde(default)]
    pub no_attack_turns: Vec<u32>,
    /// Its owner, when another player controls it (Change of Heart).
    #[serde(default)]
    pub owner: Option<PlayerId>,
    /// Control goes back to its owner in this turn's End Phase.
    #[serde(default)]
    pub control_until: Option<u32>,
    /// Its ATK during this damage calculation (Sanga of the Thunder).
    #[serde(default)]
    pub calc_atk: Option<i32>,
    /// Its effects used already while it is face-up (`limit:
    /// once_while_face_up`).
    #[serde(default)]
    pub used_once: Vec<u16>,
    /// An equip card: its controller's End Phases while equipped (Cocoon
    /// of Evolution's turns, for Larvae Moth).
    #[serde(default)]
    pub equip_turns: u32,
    /// Its effects used this turn (`limit: once_per_turn`): effect, turn.
    #[serde(default)]
    pub used_turn: Vec<(u16, u32)>,
    /// Its ATK till the end of that turn (Goddess of Whim's): ATK, turn.
    #[serde(default)]
    pub turn_atk: Option<(i32, u32)>,
    /// Its final ATK and DEF while it stays face-up (Copycat's
    /// `set_stats`); lost for good when it is negated.
    #[serde(default)]
    pub final_stats: Option<[i32; 2]>,
    /// The last turn it destroyed a monster by battle, whatever became of
    /// it (Insect Queen).
    #[serde(default)]
    pub battle_win_turn: Option<u32>,
    /// A Gemini monster Normal Summoned again on the field: an Effect
    /// Monster with its effects, until it leaves or is turned face-down
    /// (Gigaplant).
    #[serde(default)]
    pub gemini: bool,
    /// Its original ATK and DEF are switched in that turn (Shield & Sword).
    #[serde(default)]
    pub swapped_turn: Option<u32>,
    /// A Token's: the damage its controller takes as it leaves the field
    /// (Ojamagic).
    #[serde(default)]
    pub leave_damage: i32,
    /// What an effect gave it while it stays face-up ([`GIFT_PIERCING`],
    /// [`GIFT_BATTLE_PROOF`]: Pure Chaos). Turned face-down, it is gone.
    #[serde(default)]
    pub gifts: u8,
    /// The sigils and curses whose effects gave it something, each till
    /// which turn (as `boosts`): for its info ([`crate::Duel::sigils_on`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_sigils: Vec<(CardId, u32)>,
    /// The monsters it has as those with the highest ATK (Pole Position,
    /// `held_strongest`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strongest: Vec<Tracked>,
    /// An equip card: the Standby Phases of its monster's controller it
    /// has been on it (Germ Infection).
    #[serde(default)]
    pub standbys: u32,
    /// Marked by its effect while it stays on the field (`mark(this)`:
    /// The Immortal of Thunder's FLIP effect resolved).
    #[serde(default)]
    pub marked: bool,
    /// Counters put on it while it stays on the field face-up
    /// (`add_counter(this)`: Castle of Dark Illusions' Standby Phases).
    #[serde(default)]
    pub counters: u32,
    /// Spell Counters on it (rule `spell-counters`).
    #[serde(default)]
    pub spell_counters: u32,
    /// ATK and DEF it gains till the end of that turn (`boost(cards, atk,
    /// def, until = end_of_turn)`: Rush Recklessly).
    #[serde(default)]
    pub turn_boost: Option<(i32, i32, u32)>,
    /// What of `turn_boost` were gains, without the losses (Token
    /// Resonance doubles them).
    #[serde(default)]
    pub turn_gains: Option<(i32, i32, u32)>,
    /// Levels it has gained on the field (`raise_level`: Ancient Dragon).
    #[serde(default)]
    pub level_up: u8,
    /// ATK and DEF it gains past this turn: till the end of that turn
    /// (Bazoo the Soul-Eater), or while it stays face-up on the field
    /// (`u32::MAX`: Zombyra the Dark). Turned face-down, they end.
    #[serde(default)]
    pub boosts: Vec<(i32, i32, u32)>,
    /// An Equip Card's monster and that monster's controller as last
    /// counted, and how many of that controller's End Phases it has been
    /// on it (Ekibyo Drakmord).
    #[serde(default)]
    pub host: Option<(PlayerId, Tracked)>,
    #[serde(default)]
    pub host_turns: u32,
    /// Like `turn_boost`, but worked out from its own ATK or DEF (Limiter
    /// Removal's doubling): Reverse Trap doesn't reverse it.
    #[serde(default)]
    pub turn_scaled: Option<(i32, i32, u32)>,
    /// Its original ATK and DEF are halved until the End Phase of that turn,
    /// and doubled after it (Hourglass of Courage).
    #[serde(default)]
    pub halved_until: Option<u32>,
    /// A card attached to a monster (`equipped_to`): what it is to it.
    #[serde(default)]
    pub tie: Tie,
    /// How many monsters were Tributed for its Tribute Summon (Gilford the
    /// Lightning's 3).
    #[serde(default)]
    pub tributes: u8,
    /// The monsters Tributed for its Tribute Summon or Set: each as the
    /// card in the GY it went to (none if it went elsewhere), and its
    /// printed ATK (Maju Garzett, Guardian Tryce).
    #[serde(default)]
    pub tributed: Vec<(Option<crate::pile::Tracked>, i32)>,
    /// The turn it last attacked or was attacked, with damage calculated
    /// (Mirage Knight).
    #[serde(default)]
    pub battled_turn: Option<u32>,
    /// How many monsters it has destroyed by battle while face-up (Great
    /// Dezard).
    #[serde(default)]
    pub defeated: u32,
    /// The monster it will destroy in a Standby Phase to come (Viser Des).
    #[serde(default)]
    pub condemned: Option<Condemned>,
    /// The turn it last inflicted battle damage to its controller's
    /// opponent, until its controller's Standby Phase is over (Mucus Yolk).
    #[serde(default)]
    pub dealt_damage: Option<u32>,
    /// The same, by a direct attack (Silent Swordsman LV5).
    #[serde(default)]
    pub dealt_direct_damage: Option<u32>,
    /// The attacks it declared this turn (Hayabusa Knight has two).
    #[serde(default)]
    pub attacks_this_turn: u8,
    /// How a Union Monster is equipped: [`UNION_OWN`], [`UNION_CAPTIVE`], or
    /// 0 for any other card.
    #[serde(default)]
    pub union: u8,
    /// The turn a Union Monster last equipped or unequipped itself, kept as
    /// it goes from zone to zone.
    #[serde(default)]
    pub union_used: Option<u32>,
    /// Its controller's Standby Phases it has been face-up for.
    #[serde(default)]
    pub own_standbys: u32,
    /// How many times its original ATK was halved (Adhesion Trap Hole).
    #[serde(default)]
    pub orig_halved: u8,
    /// A focus monster equipped to a Dragon by Dragonriders' effect.
    #[serde(default)]
    pub rider: bool,
    /// Who rides this monster, in the order their effects follow its own in
    /// `card`, and whether each gives any (`ridden.rs`).
    #[serde(default)]
    pub riders: Vec<(Uid, CardId, bool)>,
    /// A Normal Spell Card equipped to a Dragon by Spelleater's effect.
    #[serde(default)]
    pub swallowed: bool,
    /// The turn it last used Breath's effect, and Spelleater's (Spirit
    /// Mode).
    #[serde(default)]
    pub breathed_turn: Option<u32>,
    #[serde(default)]
    pub spell_breathed_turn: Option<u32>,
    /// What it did in its controller's last turn (Held Breath, Smoke Ring).
    #[serde(default)]
    pub last_turn: Option<crate::engine::OwnTurn>,
    /// How many times its original ATK was halved for that turn only, after
    /// every other change to it (Shrink).
    #[serde(default)]
    pub shrunk: Option<(u8, u32)>,
    /// What it attacked this turn, in order: each monster's uid, `None`
    /// for a direct attack (Asura Priest attacks each monster once).
    #[serde(default)]
    pub attacked_targets: Vec<Option<u32>>,
    /// The monsters that battled it while it was in Attack Position (The
    /// Unhappy Girl): held while it stays so.
    #[serde(default)]
    pub pinned: Vec<Tracked>,
    /// The cards with `pins_flipped_monsters` that were face-up as it was
    /// flipped face-up (Judgment of the Desert).
    #[serde(default)]
    pub desert: Vec<Tracked>,
    /// The last turn that ended with it face-up and no card in the hand of
    /// its controller, not the turn player: that turn, and who (The Agent
    /// of Wisdom - Mercury).
    #[serde(default)]
    pub empty_hand_end: Option<(u32, PlayerId)>,
    /// Special Summoned from a GY (Molten Zombie).
    #[serde(default)]
    pub revived: bool,
    /// Banished when it leaves the field, while it stays face-up
    /// (`banish_when_it_leaves`: Graverise).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub banish_leaving: bool,
    /// A Type it is treated as besides its own, while it stays face-up: its
    /// place in `effects::RACES` (`also_treated_as`: Outbreak).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub also_race: Option<u8>,
    /// Who Special Summoned it from their opponent's GY, and who Normal
    /// Summoned it from their own (hidden achievements).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raised_by: Option<PlayerId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clocked_in: Option<PlayerId>,
    /// Its DEF for the rest of that turn (Micro Ray).
    #[serde(default)]
    pub turn_def: Option<(i32, u32)>,
    /// Its ATK and DEF switched by those cards (Weapon Change).
    #[serde(default)]
    pub switched: Vec<Switched>,
    /// A Token: the card that summoned it, and which of those it summoned
    /// together this is (from 0): its artwork (each Sheep its colour).
    #[serde(default)]
    pub token_from: Option<(CardId, u8)>,
}

/// A monster's ATK and DEF changed places by the effect of `by`, while that
/// is face-up, until the end of turn `until` (Weapon Change).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Switched {
    pub by: Tracked,
    pub until: u32,
    /// What the switch adds to its ATK and to its DEF.
    pub atk: i32,
    pub def: i32,
}

/// The monster `target` is destroyed in the `left`-th Standby Phase of `by`
/// from now, while the card that keeps this stays `by`'s (Viser Des).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condemned {
    pub target: Tracked,
    pub left: u32,
    pub by: PlayerId,
}

/// [`FieldCard::union`]: equipped by its own effect.
pub const UNION_OWN: u8 = 1;
/// [`FieldCard::union`]: equipped by another card's (Union Rider).
pub const UNION_CAPTIVE: u8 = 2;

/// A Trap Card Special Summoned as a monster (Embodiment of Apophis): the
/// monster it is, a Normal Monster with these (Type and Attribute as
/// indices in `effects::RACES` and `effects::ATTRIBUTES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrapMonster {
    pub race: u8,
    pub attribute: u8,
    pub level: u8,
    pub atk: i32,
    pub def: i32,
    /// An Effect Monster, not a Normal one (Metal Reflect Slime).
    #[serde(default)]
    pub effect: bool,
    /// Not a Trap Card while it is a monster (Tiki Peace's).
    #[serde(default)]
    pub not_trap: bool,
    /// Its name while it is a monster, face-down too (Tiki Peace's); 0:
    /// its own.
    #[serde(default)]
    pub name: u32,
}

/// What a card attached to a monster (`equipped_to`) is to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tie {
    /// Attached without being an Equip Card (`link`: Spellbinding Circle,
    /// Call of the Haunted). Destroyed when that monster is destroyed.
    pub link: bool,
    /// Its controller controls the monster while attached (Snatch Steal).
    pub control: bool,
    /// The monster is destroyed when this card leaves the field (Call of
    /// the Haunted) ...
    pub bound_leaves: bool,
    /// ... or when this card is destroyed (Premature Burial).
    pub bound_destroyed: bool,
    /// ... or banished when this card is destroyed (Fulfillment of the
    /// Contract, Re-Fusion).
    #[serde(default)]
    pub banish_bound: bool,
    /// This card is destroyed when the card it is linked to leaves the
    /// field, which may be any face-up card (Mask of Dispel's Spell).
    #[serde(default)]
    pub ends_with: bool,
}

/// A monster to be destroyed in the `left`-th End Phase of `whose` turns
/// after turn `since` (`destroy_at`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doom {
    pub left: u32,
    pub of: u32,
    pub whose: PlayerId,
    pub since: u32,
    /// Every player's End Phase counts, not only `whose` (Zone Eater).
    #[serde(default)]
    pub any: bool,
}

impl FieldCard {
    /// A new card on the field (tests, seeds, Tokens).
    pub fn new(card: CardId, position: Position, turn: u32) -> Self {
        Self::placed(Card::fresh(card), position, turn)
    }

    /// `card` arrives on the field: it has moved.
    pub fn placed(card: Card, position: Position, turn: u32) -> Self {
        let card = card.moved();
        Self {
            card: card.id,
            uid: card.uid,
            life: card.life,
            position,
            placed_turn: turn,
            attacked_this_turn: false,
            position_changed_this_turn: false,
            equipped_to: None,
            counter: 0,
            proper: false,
            summoned_turn: None,
            summoned_normally: None,
            token_from: None,
            tributes: 0,
            tributed: Vec::new(),
            battled_turn: None,
            defeated: 0,
            condemned: None,
            dealt_damage: None,
            dealt_direct_damage: None,
            flipped_turn: None,
            flip_summoned: None,
            grown_by: Vec::new(),
            base_stats: None,
            copied: None,
            traits: Vec::new(),
            name_turn: None,
            treated_as: Vec::new(),
            unaffected_until: None,
            effect_proof_until: None,
            normal_turn: None,
            shields: 0,
            negated_turn: None,
            kept_until: None,
            battle_kills: Vec::new(),
            declared: None,
            declared_at: 0,
            declared_second: None,
            faced_up: false,
            paid_lp: 0,
            trap_monster: None,
            halved_by: Vec::new(),
            locks: Vec::new(),
            named: None,
            unprohibited: false,
            hat: false,
            script_equip: [0, 0],
            special: false,
            summoned_by: None,
            script_original: None,
            doom: None,
            no_attack_turn: None,
            no_attack_turns: Vec::new(),
            owner: None,
            control_until: None,
            calc_atk: None,
            used_once: Vec::new(),
            equip_turns: 0,
            used_turn: Vec::new(),
            turn_atk: None,
            final_stats: None,
            battle_win_turn: None,
            gemini: false,
            swapped_turn: None,
            leave_damage: 0,
            gifts: 0,
            by_sigils: Vec::new(),
            strongest: Vec::new(),
            standbys: 0,
            marked: false,
            counters: 0,
            spell_counters: 0,
            turn_boost: None,
            turn_gains: None,
            level_up: 0,
            boosts: Vec::new(),
            host: None,
            host_turns: 0,
            turn_scaled: None,
            halved_until: None,
            tie: Tie::default(),
            attacks_this_turn: 0,
            attacked_targets: Vec::new(),
            pinned: Vec::new(),
            desert: Vec::new(),
            empty_hand_end: None,
            revived: false,
            banish_leaving: false,
            also_race: None,
            raised_by: None,
            clocked_in: None,
            turn_def: None,
            switched: Vec::new(),
            union: 0,
            union_used: None,
            own_standbys: 0,
            orig_halved: 0,
            shrunk: None,
            rider: false,
            riders: Vec::new(),
            swallowed: false,
            breathed_turn: None,
            spell_breathed_turn: None,
            last_turn: None,
        }
    }

    /// The card, as it is now.
    pub fn as_card(&self) -> Card {
        Card { id: crate::ridden::plain(self.card), uid: self.uid, life: self.life }
    }

    pub fn tracked(&self) -> Tracked {
        self.as_card().tracked()
    }

    /// Turned face-down: a new card to whatever pointed at it.
    pub fn renew(&mut self) {
        self.life += 1;
        self.counters = 0;
        self.spell_counters = 0;
        self.orig_halved = 0;
        self.shrunk = None;
        self.boosts.clear();
        self.grown_by.clear();
        self.banish_leaving = false;
        self.also_race = None;
        self.defeated = 0;
        self.condemned = None;
        self.dealt_damage = None;
        self.dealt_direct_damage = None;
        self.base_stats = None;
        self.copied = None;
        self.traits.clear();
        self.name_turn = None;
        self.treated_as.clear();
        self.unaffected_until = None;
        self.effect_proof_until = None;
        self.normal_turn = None;
        self.shields = 0;
        self.pinned.clear();
        self.desert.clear();
        self.empty_hand_end = None;
        self.turn_def = None;
        self.switched.clear();
        // The "LV" monsters: a monster turned face-down didn't destroy
        // anything by battle this turn (rule `level-up-triggers`).
        self.battle_win_turn = None;
        self.gemini = false;
        self.gifts = 0;
        self.by_sigils.clear();
        self.strongest.clear();
    }
}

/// `FieldCard::gifts`: it inflicts piercing battle damage.
pub const GIFT_PIERCING: u8 = 1;
/// `FieldCard::gifts`: it can't be destroyed by battle.
pub const GIFT_BATTLE_PROOF: u8 = 2;
/// Till when a sigil's [`GIFT_BATTLE_PROOF`] is noted in
/// `FieldCard::by_sigils`: for good, and told from its other gifts.
pub const BATTLE_PROOF_NOTE: u32 = u32::MAX - 16;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Player {
    pub lp: i32,
    pub deck: Pile,
    pub hand: Pile,
    pub monsters: [Option<FieldCard>; MONSTER_ZONES],
    pub spell_traps: [Option<FieldCard>; SPELL_TRAP_ZONES],
    pub field_zone: Option<FieldCard>,
    pub graveyard: Pile,
    pub banished: Pile,
    pub extra: Pile,
    /// Its sigils and curses in force this Duel, in the order the run holds
    /// them, curses last (`DuelConfig::sigils`). They never change.
    #[serde(default)]
    pub sigils: Vec<Card>,
    /// GY cards that were properly summoned (revivable Fusion Monsters).
    pub grave_proper: Vec<CardId>,
    pub normal_summoned_this_turn: bool,
    /// It Normal, Flip or Special Summoned this turn (Dark Magic Curtain).
    #[serde(default)]
    pub summoned_this_turn: bool,
    /// Its hand is shown to the opponent (a seeded duel's Show Hand).
    pub hand_shown: bool,
    /// Monster Zones that can't be used (a bit each): a banished monster's
    /// till it is back (Dimensionhole).
    #[serde(default)]
    pub locked: u8,
    /// Spell & Trap Zones that can't be used (Narrow Gate).
    #[serde(default)]
    pub spell_traps_locked: u8,
    /// Its Spells and Traps go behind its monsters while one of those zones
    /// is free (Chimney).
    #[serde(default)]
    pub fills_behind: bool,
}

impl Player {
    /// A player with a Deck of new cards (tests, the UI's previews).
    pub fn new(deck: Vec<CardId>) -> Self {
        Self::with_deck(Pile::from(deck))
    }

    pub fn with_deck(deck: Pile) -> Self {
        Self {
            lp: STARTING_LP,
            deck,
            ..Default::default()
        }
    }

    /// Main Monster Zone `z` is empty (and can be used).
    pub fn monster_zone_free(&self, z: usize) -> bool {
        self.monsters[z].is_none() && self.locked & (1 << z) == 0
    }

    pub fn free_monster_zone(&self) -> Option<usize> {
        ZONE_FILL_ORDER.into_iter().find(|&z| self.monster_zone_free(z))
    }

    /// Main Monster Zones that are empty (and can be used).
    pub fn free_monster_zones(&self) -> usize {
        (0..MONSTER_ZONES).filter(|&z| self.monster_zone_free(z)).count()
    }

    pub fn free_spell_trap_zone(&self) -> Option<usize> {
        let free = |z: &usize| self.spell_traps[*z].is_none() && self.spell_traps_locked & (1 << z) == 0;
        let behind = ZONE_FILL_ORDER.into_iter().find(|z| self.fills_behind && self.monsters[*z].is_some() && free(z));
        behind.or_else(|| ZONE_FILL_ORDER.into_iter().find(free))
    }

    /// Spell & Trap Zones that are empty (and can be used).
    pub fn free_spell_trap_zones(&self) -> usize {
        (0..SPELL_TRAP_ZONES).filter(|&z| self.spell_traps[z].is_none() && self.spell_traps_locked & (1 << z) == 0).count()
    }

    pub fn monster_count(&self) -> usize {
        self.monsters.iter().filter(|m| m.is_some()).count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DuelResult {
    Win { winner: PlayerId, reason: WinReason },
    Draw,
}

impl DuelResult {
    /// Whether `p` won. A draw is not a win (in Rogue Mode it ends the run
    /// like a loss).
    pub fn won_by(self, p: PlayerId) -> bool {
        matches!(self, DuelResult::Win { winner, .. } if winner == p)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WinReason {
    LifePoints,
    DeckOut,
    TurnLimit,
    /// All five Exodia pieces in hand.
    Exodia,
    /// Final Countdown's 20 turns passed.
    FinalCountdown,
    /// The loser gave up.
    Surrender,
    /// Destiny Board and the four Spirit Messages on the field.
    DestinyBoard,
    /// A card's effect decided it (Last Turn).
    CardEffect,
}
