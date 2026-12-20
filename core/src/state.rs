use serde::{Deserialize, Serialize};

use crate::Phase;
use crate::card::CardId;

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
    /// The player's Rogue sigils with duel effects (`idx` into
    /// `Player::sigils`): never moved, targeted or negated.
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

/// A card that is on the field. Spells/traps use `FaceDownDefense` for "set"
/// and `FaceUpAttack` for "face-up".
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldCard {
    pub card: CardId,
    pub position: Position,
    /// Turn this card was placed on the field.
    pub placed_turn: u32,
    pub attacked_this_turn: bool,
    /// Flip Summoned or changed position this turn.
    pub position_changed_this_turn: bool,
    /// For equip spells: the monster this card is equipped to.
    pub equipped_to: Option<CardRef>,
    /// End Phases counted by a lasting card (`effects::Lasts`).
    #[serde(default)]
    pub counter: u32,
    /// A monster that must first be properly summoned (Fusion,
    /// Special-Summon-only) and was (it can be revived).
    #[serde(default)]
    pub proper: bool,
    /// The player who owns it, when someone else controls it.
    #[serde(default)]
    pub owner: Option<PlayerId>,
    /// Goes back to its owner in the End Phase (Change of Heart).
    #[serde(default)]
    pub borrowed: bool,
    /// ATK/DEF gained for a while (`BoostUntilEnd`).
    #[serde(default)]
    pub boosts: Vec<TempBoost>,
    /// Original ATK and DEF switched until the end of the turn.
    #[serde(default)]
    pub swapped: bool,
    /// Its ATK is 0 until the end of the Battle Phase (Fairy Box).
    #[serde(default)]
    pub zero_atk_bp: bool,
    /// The turn a once-per-turn effect was last used.
    #[serde(default)]
    pub used_turn: Option<u32>,
    /// A once-while-face-up effect was used.
    #[serde(default)]
    pub used_once: bool,
    /// It has been flipped face-up since it was placed.
    #[serde(default)]
    pub flipped: bool,
    /// Destroyed in the End Phase of this turn.
    #[serde(default)]
    pub doom_turn: Option<u32>,
    /// How many turns `doom_turn` was set to count (its controller's, or
    /// with `doom_every` every turn): the UI's timer shows how many are
    /// left (see [`crate::Duel::doom_left`]).
    #[serde(default)]
    pub doom_turns: u32,
    #[serde(default)]
    pub doom_every: bool,
    /// Can't attack in this turn.
    #[serde(default)]
    pub no_attack_turn: Option<u32>,
    /// Can't be Tributed in this turn (Mind Control).
    #[serde(default)]
    pub no_tribute_turn: Option<u32>,
    /// It was Special Summoned.
    #[serde(default)]
    pub special: bool,
    /// The card this one is bound to (Mask of Dispel, Spirit Message): it
    /// is destroyed once that card leaves the field.
    #[serde(default)]
    pub target: Option<(CardRef, CardId)>,
    /// The equip card whose effect gives its controller this monster: once
    /// that card is gone, the monster goes back to its owner.
    #[serde(default)]
    pub held_by: Option<(CardRef, CardId)>,
    /// The Fusion Materials used for its Fusion Summon.
    #[serde(default)]
    pub materials: Vec<CardId>,
    /// When doomed, this equip card goes back to its owner's hand.
    #[serde(default)]
    pub doom_equip: Option<CardId>,
    /// What was declared for this card as it was activated (Types,
    /// Attributes, card names, zones or options; see `effects::Declare`).
    #[serde(default)]
    pub declared: Vec<u32>,
    /// Attacks declared this turn.
    #[serde(default)]
    pub attacks: u32,
    /// Monsters it destroyed by battle this Battle Phase: (owner, card).
    #[serde(default)]
    pub battle_kills: Vec<(PlayerId, CardId)>,
    /// The ATK and DEF a scripted Equip Card gives the monster it is
    /// equipped to (YGOScript `equip`).
    #[serde(default)]
    pub script_equip: [i32; 2],
    /// Its ATK is halved while this card stays face-up there (Mirror Wall).
    #[serde(default)]
    pub halved_by: Option<(CardRef, CardId)>,
    /// It can't attack while this card stays face-up there (Invitation to a
    /// Dark Sleep).
    #[serde(default)]
    pub bound_by: Option<(CardRef, CardId)>,
    /// Its battle position can't change until the end of this turn.
    #[serde(default)]
    pub position_locked_until: Option<u32>,
    /// The turn it was Normal or Flip Summoned.
    #[serde(default)]
    pub summoned_turn: Option<u32>,
    /// The turn it was Normal Summoned (not Set or Flip Summoned:
    /// Conscription Drum).
    #[serde(default)]
    pub normal_summon_turn: Option<u32>,
    /// For a monster card used as an Equip Card: [ATK, DEF] it gives.
    #[serde(default)]
    pub equip_bonus: [i32; 2],
    /// Destroyed at the end of the Battle Phase (Magical Hats).
    #[serde(default)]
    pub doom_battle: bool,
    /// Original ATK doubled until the end of the turn (Karate Man).
    #[serde(default)]
    pub doubled: bool,
    /// Its battle position can't change while this card stays face-up there
    /// (Spellbinding Circle).
    #[serde(default)]
    pub pos_bound_by: Option<(CardRef, CardId)>,
    /// The turn it last battled (attacking or attacked: After the Struggle).
    #[serde(default)]
    pub battled_turn: Option<u32>,
    /// Destructions it survives by losing one of these instead (Magic
    /// Reflector's counter).
    #[serde(default)]
    pub shield: u32,
    /// The turn it was last flipped face-up (a Spirit's return).
    #[serde(default)]
    pub flipped_turn: Option<u32>,
    /// How many monsters were Tributed for its Tribute Summon.
    #[serde(default)]
    pub tributes: u32,
    /// Monsters it has destroyed by battle since it came to the field.
    #[serde(default)]
    pub total_kills: u32,
    /// Monsters in face-up Attack Position it destroyed by battle this turn
    /// (owner, card), like `battle_kills`.
    #[serde(default)]
    pub attack_kills: Vec<(PlayerId, CardId)>,
    /// The Rogue sigils whose given effect it used, and the turn it last
    /// did (Maelstrom, Ultimate Gate Combination).
    #[serde(default)]
    pub sigil_used: Vec<(CardId, u32)>,
    /// The Rogue sigils that marked it (Apex Predator: the monsters it
    /// weakened).
    #[serde(default)]
    pub sigil_marks: Vec<CardId>,
    /// The `sigil_marks` of the monster it last destroyed by battle.
    #[serde(default)]
    pub last_kill_marks: Vec<CardId>,
    /// Its Type until the end of that turn (D. Tribe).
    #[serde(default)]
    pub race_until: Option<(String, u32)>,
    /// Normal Summons and Sets each player made while this card was
    /// face-up (Narrow Pass).
    #[serde(default)]
    pub summons: [u32; 2],
    /// Spell Counters on it.
    #[serde(default)]
    pub spell_counters: u32,
    /// A monster card equipped by its own Union effect.
    #[serde(default)]
    pub union: bool,
    /// Its original ATK is halved (Adhesion Trap Hole).
    #[serde(default)]
    pub base_halved: bool,
    /// Its original ATK is this until the end of the given turn (Amazoness
    /// Spellcaster).
    #[serde(default)]
    pub base_atk_set: Option<(i32, u32)>,
    /// It must attack in this turn, if able (Amazoness Archers).
    #[serde(default)]
    pub must_attack_turn: Option<u32>,
    /// It goes back to the hand (Extra Deck) in this turn's End Phase.
    #[serde(default)]
    pub return_turn: Option<u32>,
    /// Its controller takes this much damage when it leaves the field, for
    /// any reason (Shadow Duel curse Ojamagic's Tokens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leave_damage: Option<i32>,
    /// It can't attack directly (Magical Scientist).
    #[serde(default)]
    pub no_direct: bool,
    /// It can attack directly in this turn (Kiryu).
    #[serde(default)]
    pub direct_turn: Option<u32>,
    /// Extra attacks it may declare in a turn (Gray Wing, Combination
    /// Attack): (turn, how many).
    #[serde(default)]
    pub extra_attack: Option<(u32, u32)>,
    /// It can attack each of the opponent's monsters in this turn
    /// (Diffusion Wave-Motion).
    #[serde(default)]
    pub attack_all_turn: Option<u32>,
    /// The monsters it attacked this turn.
    #[serde(default)]
    pub attacked_cards: Vec<CardId>,
    /// A Token's copied Level, Type, Attribute, ATK and DEF (Physical
    /// Double).
    #[serde(default)]
    pub token_stats: Option<TokenStats>,
    /// A Token: the card whose effect summoned it and which of that
    /// effect's Tokens it is (0: the first). The game picks its artwork by
    /// it (Scapegoat's four Sheep are four colours).
    #[serde(default)]
    pub token_from: Option<(CardId, u8)>,
    /// Unaffected by other cards' effects until the end of this turn
    /// (Blue-Eyes Radiance).
    #[serde(default)]
    pub unaffected_until: Option<u32>,
    /// The card whose effect Special Summoned it (Dark Mimic LV3).
    #[serde(default)]
    pub summoned_by: Option<CardId>,
    /// It can't declare an attack until the end of this turn (Harpie Lady 3).
    #[serde(default)]
    pub no_attack_until: Option<u32>,
    /// Its original ATK and DEF are halved (Fusilier Dragon, the Dual-Mode
    /// Beast Normal Summoned without Tributing).
    #[serde(default)]
    pub stats_halved: bool,
    /// Its Attribute, changed by its own effect (Homunculus the Alchemic
    /// Being).
    #[serde(default)]
    pub attribute: Option<String>,
    /// Its effects are negated while it stays on the field (Rescue Cat).
    #[serde(default)]
    pub negated: bool,
    /// It inflicts piercing battle damage while it stays on the field
    /// (Rogue sigil Pure Chaos's `grant`).
    #[serde(default)]
    pub granted_piercing: bool,
    /// It inflicts piercing battle damage in this turn (Exarion Universe).
    #[serde(default)]
    pub piercing_turn: Option<u32>,
    /// In this turn, monster effects can't target it and card effects can't
    /// destroy it (Amazoness Scouts).
    #[serde(default)]
    pub shielded_turn: Option<u32>,
    /// It can't be destroyed by battle while it stays on the field (Rogue
    /// sigil Pure Chaos's `grant`).
    #[serde(default)]
    pub granted_battle_proof: bool,
    /// Its original ATK and DEF, set by an effect for as long as it stays
    /// (Megarock Dragon, Sand Moth).
    #[serde(default)]
    pub base_stats: Option<(i32, i32)>,
    /// Levels gained (Ancient Dragon).
    #[serde(default)]
    pub level_plus: i32,
    /// A Trap Card Special Summoned as a Normal Monster that isn't a Trap,
    /// named as this card (Tiki Peace).
    #[serde(default)]
    pub as_normal: Option<CardId>,
    /// The name, stats and traits it copied from another monster, until the
    /// end of turn `until` (`None`: while it stays face-up) (Rogue sigils
    /// Scapegoat Pasture, Perfect Adaptation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copied: Option<Copied>,
    /// It was Fusion Summoned (Rogue sigil Oblivion Fusion Destruction).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fusion_summoned: bool,
    /// A Token with none of its card's effects (Rogue sigil Scapegoat
    /// Pasture's Sheep Token, which can be Tributed, as upstream's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plain: bool,
}

/// What a monster copied from another (see [`FieldCard::copied`]): its name
/// and original ATK/DEF, and its Level, Type and Attribute where given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copied {
    pub name: CardId,
    pub atk: i32,
    pub def: i32,
    #[serde(default)]
    pub level: Option<u8>,
    #[serde(default)]
    pub race: Option<String>,
    #[serde(default)]
    pub attribute: Option<String>,
    #[serde(default)]
    pub until: Option<u32>,
}

/// What a Token copied from a monster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenStats {
    pub atk: i32,
    pub def: i32,
    pub level: u8,
    pub race: Option<String>,
    pub attribute: Option<String>,
}

/// ATK/DEF gained until the end of turn `until` (`None`: for good).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TempBoost {
    pub atk: i32,
    pub def: i32,
    pub until: Option<u32>,
    /// Only until the end of the Damage Step it was gained in.
    #[serde(default)]
    pub battle: bool,
    /// Only until the end of the Battle Phase.
    #[serde(default)]
    pub battle_phase: bool,
    /// Only while the monster stays face-up: ends when it is turned
    /// face-down (upstream's RESETS_STANDARD; Rogue sigil Spring Growth).
    #[serde(default)]
    pub face_up: bool,
}

/// How a card got to its GY (one entry per card that went there; dropped
/// when it leaves).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraveMark {
    pub card: CardId,
    pub turn: u32,
    pub battle: bool,
    pub destroyed: bool,
    pub by_opponent: bool,
    pub from_monster_zone: bool,
    pub fusion_material: bool,
    #[serde(default)]
    pub by_continuous_spell: bool,
}

impl FieldCard {
    pub fn new(card: CardId, position: Position, turn: u32) -> Self {
        Self {
            card,
            position,
            placed_turn: turn,
            attacked_this_turn: false,
            position_changed_this_turn: false,
            equipped_to: None,
            counter: 0,
            proper: false,
            owner: None,
            borrowed: false,
            boosts: Vec::new(),
            zero_atk_bp: false,
            swapped: false,
            used_turn: None,
            used_once: false,
            flipped: false,
            doom_turn: None,
            doom_turns: 0,
            doom_every: false,
            no_attack_turn: None,
            no_tribute_turn: None,
            special: false,
            target: None,
            held_by: None,
            materials: Vec::new(),
            doom_equip: None,
            declared: Vec::new(),
            attacks: 0,
            battle_kills: Vec::new(),
            script_equip: [0, 0],
            halved_by: None,
            bound_by: None,
            position_locked_until: None,
            summoned_turn: None,
            normal_summon_turn: None,
            equip_bonus: [0, 0],
            doom_battle: false,
            doubled: false,
            pos_bound_by: None,
            flipped_turn: None,
            tributes: 0,
            total_kills: 0,
            attack_kills: Vec::new(),
            race_until: None,
            summons: [0, 0],
            spell_counters: 0,
            union: false,
            base_halved: false,
            base_atk_set: None,
            must_attack_turn: None,
            return_turn: None,
            leave_damage: None,
            no_direct: false,
            direct_turn: None,
            extra_attack: None,
            attack_all_turn: None,
            attacked_cards: Vec::new(),
            token_stats: None,
            token_from: None,
            unaffected_until: None,
            summoned_by: None,
            battled_turn: None,
            shield: 0,
            no_attack_until: None,
            stats_halved: false,
            attribute: None,
            negated: false,
            granted_piercing: false,
            piercing_turn: None,
            shielded_turn: None,
            granted_battle_proof: false,
            base_stats: None,
            level_plus: 0,
            as_normal: None,
            copied: None,
            fusion_summoned: false,
            plain: false,
            sigil_used: Vec::new(),
            sigil_marks: Vec::new(),
            last_kill_marks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Player {
    pub lp: i32,
    pub deck: Vec<CardId>,
    pub hand: Vec<CardId>,
    pub monsters: [Option<FieldCard>; MONSTER_ZONES],
    pub spell_traps: [Option<FieldCard>; SPELL_TRAP_ZONES],
    pub field_zone: Option<FieldCard>,
    pub graveyard: Vec<CardId>,
    pub banished: Vec<CardId>,
    pub extra: Vec<CardId>,
    /// Rogue sigils with duel effects, as the cards that hold their effects
    /// (see `DuelConfig::sigils`).
    #[serde(default)]
    pub sigils: Vec<CardId>,
    /// Monsters that must first be properly summoned and were, now in the
    /// GY (one entry per copy).
    #[serde(default)]
    pub grave_proper: Vec<CardId>,
    pub normal_summoned_this_turn: bool,
    /// Spell & Trap Zones that can't be used (Narrow Gate).
    #[serde(default)]
    pub locked_st_zones: Vec<usize>,
    /// Conscription Drum's extra Normal Summon or Set was used this turn.
    #[serde(default)]
    pub extra_normal_used: bool,
    /// Ritual Summons this duel (Ritual Scar).
    #[serde(default)]
    pub rituals: u32,
    /// Jester's Coin's last toss: Some(heads).
    #[serde(default)]
    pub jester: Option<bool>,
    /// The turn they last rolled a die (Graceful & Skull Dice).
    #[serde(default)]
    pub dice_turn: Option<u32>,
    /// Cards whose name this player can't activate this turn (Sangan).
    #[serde(default)]
    pub locked_names: Vec<CardId>,
    /// Cards whose name this player can't activate for the rest of the
    /// Duel (Rogue sigil Royal Guard).
    #[serde(default)]
    pub duel_locked_names: Vec<CardId>,
    /// How the cards now in the GY got there.
    #[serde(default)]
    pub grave_marks: Vec<GraveMark>,
    /// The turn monsters in this player's GY are shielded from banishing
    /// (Spirit Elimination).
    #[serde(default)]
    pub grave_shield_turn: Option<u32>,
    /// The turn this player can activate 1 Trap Card from their hand
    /// (Makyura the Destructor); cleared once they do.
    #[serde(default)]
    pub hand_trap_turn: Option<u32>,
    /// Phases this player skips the next time they come (Time Seal,
    /// Solomon's Lawbook).
    #[serde(default)]
    pub skip_phases: Vec<Phase>,
    /// This player skips their next turn (Gamble).
    #[serde(default)]
    pub skip_turn: bool,
    /// Cards put face-up into this player's Deck: drawing one triggers its
    /// `drawn` effect (Parasite Paracide).
    #[serde(default)]
    pub planted: Vec<CardId>,
    /// Cards in this player's Deck or hand that the opponent owns (a
    /// planted Parasite Paracide): taken from there, they are the
    /// opponent's, so they go to the opponent's GY.
    #[serde(default)]
    pub foreign: Vec<CardId>,
    /// Cards in this player's hand that the opponent owns (Graverobber).
    #[serde(default)]
    pub borrowed: Vec<CardId>,
    /// Main Monster Zones that can't be used now (Ground Collapse,
    /// Dimensionhole).
    #[serde(default)]
    pub locked_zones: Vec<usize>,
    /// The turn this player may conduct two Battle Phases (Weather Report).
    #[serde(default)]
    pub bp_twice_turn: Option<u32>,
    /// Battle Phases this player has entered this turn.
    #[serde(default)]
    pub battle_phases: u32,
    /// The hand was shown to the opponent by an effect (Confiscation); it
    /// stays shown until that effect is over.
    #[serde(default)]
    pub hand_shown: bool,
    /// Cards whose once-per-turn-by-name effect this player used this turn.
    #[serde(default)]
    pub used_names: Vec<CardId>,
    /// Their hand size limit, if not the usual one (Hieroglyph Lithograph).
    #[serde(default)]
    pub hand_limit: Option<usize>,
    /// The turn they can't Normal Summon, Set or Special Summon in (Non
    /// Aggression Area).
    #[serde(default)]
    pub no_summon_turn: Option<u32>,
    /// The turn they can't Normal Summon or Flip Summon in, but can Set
    /// (Tour of Doom).
    #[serde(default)]
    pub no_normal_summon_turn: Option<u32>,
    /// Life Points this player paid as costs in their current turn, one
    /// entry per payment (Life Absorbing Machine).
    #[serde(default)]
    pub lp_paid: Vec<i32>,
    /// The same for their previous turn.
    #[serde(default)]
    pub lp_paid_last: Vec<i32>,
    /// How many times this player paid LP as a cost this duel (Rogue sigil
    /// Solar Covenant).
    #[serde(default)]
    pub lp_payments: u32,
    /// Cards whose once-per-Duel effect this player used.
    #[serde(default)]
    pub used_duel: Vec<CardId>,
    /// Cards this player Tributed or discarded, with the turn (Super
    /// Rejuvenation).
    #[serde(default)]
    pub given_up: Vec<(CardId, u32)>,
    /// Attacks this player declared this turn.
    #[serde(default)]
    pub attacks_declared: u32,
    /// LP this player lost to their own card effects and costs this duel.
    #[serde(default)]
    pub self_lp_lost: i32,
    /// Cards in their hand that count Levels lower: (card, turn, by)
    /// (Waning Star).
    #[serde(default)]
    pub hand_level_down: Vec<(CardId, u32, u8)>,
    /// Those that left the hand this turn: they keep the lower Level on the
    /// field until the end of the turn (card, turn, by; Waning Star).
    #[serde(default)]
    pub moved_level_down: Vec<(CardId, u32, u8)>,
    /// Cards in their hand that are another Level this turn: (card, turn,
    /// Level) (Level Conversion Lab).
    #[serde(default)]
    pub hand_level_set: Vec<(CardId, u32, u8)>,
    /// A Fusion Summon this turn of a monster matching the filter can use
    /// GY materials, banishing them all: (turn, filter) (Cybernetic Fusion
    /// Support).
    #[serde(default)]
    pub fusion_banish: Option<(u32, crate::effects::CardFilter)>,
    /// A `survive_at` static saved this player this duel.
    #[serde(default)]
    pub survived: bool,
    /// The turn a `negate_first_effect_damage` static was used in.
    #[serde(default)]
    pub damage_negated_turn: Option<u32>,
}

impl Player {
    pub fn new(deck: Vec<CardId>) -> Self {
        Self {
            lp: STARTING_LP,
            deck,
            ..Default::default()
        }
    }

    pub fn free_monster_zone(&self) -> Option<usize> {
        ZONE_FILL_ORDER.into_iter().find(|z| self.monsters[*z].is_none() && !self.locked_zones.contains(z))
    }

    /// Main Monster Zones that are empty and can be used.
    pub fn free_monster_zones(&self) -> usize {
        (0..MONSTER_ZONES).filter(|z| self.monsters[*z].is_none() && !self.locked_zones.contains(z)).count()
    }

    pub fn free_spell_trap_zone(&self) -> Option<usize> {
        ZONE_FILL_ORDER.into_iter().find(|&z| self.spell_traps[z].is_none() && !self.locked_st_zones.contains(&z))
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
