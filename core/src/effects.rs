//! Declarative (JSON) card effects — the replacement for Lua card scripts.
//!
//! Stored per card in the `effects` column of `assets/data/cards/cards.db`. An effect
//! says when it can be used (`trigger`, `condition`), what its user picks
//! (`choose`, in order), what it costs (`cost`), what happens (`operation`),
//! and what it keeps doing while it stays face-up on the field (`statics`,
//! `lasts`):
//!
//! ```json
//! { "trigger": {"on": "quick"},
//!   "choose": [
//!     {"name": "mine", "min": 2, "prompt": "Choose 2 of your monsters",
//!      "filter": {"zone": ["monster"], "controller": "you"}},
//!     {"name": "theirs", "prompt": "Choose 1 of your opponent's monsters",
//!      "filter": {"zone": ["monster"], "controller": "opponent"}}],
//!   "operation": [
//!     {"op": "destroy", "what": {"select": "chosen", "name": "mine"}},
//!     {"op": "destroy", "what": {"select": "chosen", "name": "theirs"}}] }
//! ```
//!
//! Controllers are relative to the player using the effect (for `statics`,
//! to the card's controller). A choice that can't be filled means the effect
//! can't be used. Only the last choice may take a varying number of cards
//! (`min` < `max`): the chosen cards are passed as one list, in order.

use serde::{Deserialize, Serialize};

use crate::card::{CardId, CardKind, Subtype};
use crate::Phase;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectDecl {
    pub trigger: Trigger,
    #[serde(default)]
    pub condition: Vec<Condition>,
    /// What the user picks, in order; the picks are the action's targets.
    #[serde(default)]
    pub choose: Vec<Choice>,
    /// Paid when the effect is activated, before anyone can respond
    /// (tributes, discards, Life Points). Refers to picks by name.
    #[serde(default)]
    pub cost: Vec<Operation>,
    #[serde(default)]
    pub operation: Vec<Operation>,
    /// Lasting effects while the card is face-up on the field.
    #[serde(default)]
    pub statics: Vec<Static>,
    /// The card destroys itself after this many End Phases.
    #[serde(default)]
    pub lasts: Option<Lasts>,
    /// A Fusion Monster's materials (with the `fusion` trigger), one card
    /// for each filter.
    #[serde(default)]
    pub materials: Vec<CardFilter>,
    /// Where the effect is used from. Default: a monster's effects from its
    /// Monster Zone, a spell's or trap's from the hand or its zone.
    #[serde(default)]
    pub from: Option<Zone>,
    /// A second zone it is used from too (EDOPro's cloned effect with
    /// another range: Theinen the Great Sphinx from the hand or the Deck).
    #[serde(default)]
    pub also_from: Option<Zone>,
    /// Once per turn for each copy on the field (a sigil's activated
    /// effects: once per turn for each trigger, so its effects don't share
    /// one use as with `once_per_turn_by_name`: Jin Trio).
    #[serde(default)]
    pub once_per_turn: bool,
    /// Once while this card stays face-up on the field.
    #[serde(default)]
    pub once_while_face_up: bool,
    /// "You can only use this effect of X once per turn": once per turn for
    /// its user, whichever copy uses it.
    #[serde(default)]
    pub once_per_turn_by_name: bool,
    /// As `once_per_turn_by_name`, but this many times per turn (Living
    /// Monolith: twice).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times_per_turn: Option<u32>,
    /// As `times_per_turn`, as many times as there are cards matching this
    /// (Rogue sigil Jin Trio: once for each of the trio you control).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times_per_turn_per: Option<CardFilter>,
    /// Ignition effects: the phases they can be used in (default: Main 1
    /// and Main 2).
    #[serde(default)]
    pub phases: Vec<Phase>,
    /// Resolves at once without starting a chain (a summoning procedure).
    #[serde(default)]
    pub no_chain: bool,
    /// A triggered effect its controller may decline ("you can").
    #[serde(default)]
    pub optional: bool,
    /// The question asked before the effect is used, in the effect's own
    /// words ("Special Summon a "Dark Magician" monster?"): a sigil's
    /// prompt. Without one the duel asks "Activate the effect of a card?".
    #[serde(default)]
    pub ask: Option<String>,
    /// Runs when an optional triggered effect is declined, or can't be
    /// used (its cost can't be paid): "pay 1000 LP or destroy this card".
    #[serde(default)]
    pub if_declined: Vec<Operation>,
    /// An effect of a face-up Continuous Spell/Trap or Field Spell (not the
    /// card's activation): used only while the card is face-up on the field.
    #[serde(default)]
    pub on_field: bool,
    /// Its activation and effect can't be negated.
    #[serde(default)]
    pub no_negate: bool,
    /// Once resolved, the card is shuffled into the Deck instead of going to
    /// the GY.
    #[serde(default)]
    pub shuffle_into_deck: bool,
    /// Either player can use it, from either side of the field
    /// (EFFECT_FLAG_BOTH_SIDE: Fusion Gate).
    #[serde(default)]
    pub both_sides: bool,
    /// A monster effect used while the monster is face-down on the field
    /// (Big Shield Gardna).
    #[serde(default)]
    pub face_down: bool,
    /// A triggered effect activated and controlled by the player whose
    /// monster (`trigger_card`) set it off, not the card's controller
    /// (EFFECT_FLAG_EVENT_PLAYER: Harpies' Hunting Ground).
    #[serde(default)]
    pub event_player: bool,
    /// The card's activation targets a player (EFFECT_FLAG_PLAYER_TARGET:
    /// Pot of Greed, Ookazi): Mystical Refpanel can turn it on the other.
    #[serde(default)]
    pub player_target: bool,
    /// Does nothing unless every chosen card is still there (Supply).
    #[serde(default)]
    pub all_targets: bool,
    /// Declarations made as the effect resolves, before its operations (a
    /// Type, an Attribute, a card name, a zone or an option), in order.
    /// Filters and statics name them with `declared_race`,
    /// `declared_attribute` and `declared_name` (the declaration's index);
    /// a card that stays on the field keeps its declarations.
    #[serde(default)]
    pub declare: Vec<Declare>,
    /// Once per Duel for its user, whichever copy uses it (Twin-Headed
    /// Behemoth).
    #[serde(default)]
    pub once_per_duel: bool,
    /// A YGOScript effect: the VM runs its code (`crate::script`), and
    /// `choose`, `cost` and `operation` stay empty.
    #[serde(skip)]
    pub script: Option<ScriptRef>,
}

/// Where a scripted effect's code is: the card's script, its effect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptRef {
    /// Which of the card script's effects.
    pub effect: u16,
    /// What it does, for the AI (`script::op::category`).
    pub category: u16,
}

/// One declaration (ygopro's `Duel.AnnounceRace`, `AnnounceAttribute`,
/// `AnnounceCard`, `SelectOption`, `SelectField`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Declare {
    /// Who declares, relative to the effect's user.
    #[serde(default = "you")]
    pub by: Controller,
    #[serde(flatten)]
    pub kind: DeclareKind,
}

/// What is declared. A value already declared for the same effect can't be
/// declared again (two different Attributes, two different zones).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "declare", rename_all = "snake_case")]
pub enum DeclareKind {
    /// A monster Type (an index into [`RACES`]).
    Race,
    /// An Attribute (an index into [`ATTRIBUTES`]).
    Attribute,
    /// An Attribute, DIVINE included (an index into [`ALL_ATTRIBUTES`]:
    /// Rogue sigil Genetic Override).
    AnyAttribute,
    /// A card name (its id).
    CardName,
    /// An unoccupied Main Monster Zone on either field (`player * 5 + zone`).
    EmptyZone,
    /// An unoccupied Main Monster Zone of the declaring player's opponent,
    /// or none more ("up to": `NO_ZONE`) once one has been declared (Ojama
    /// King).
    TheirZone,
    /// One of these options (its index); an option with `needs` only if
    /// the declaring player has a card matching it.
    Option { options: Vec<DeclareOption> },
    /// One of the values given to these earlier declarations.
    OneOf { decisions: Vec<usize> },
    /// An amount of LP: a multiple of `step`, at most the declaring
    /// player's LP (Wall of Revealing Light's `Duel.AnnounceNumber`).
    LpMultiple { step: u32 },
    /// A number from 1 to `max`; with `deck_of`, at most as many as that
    /// player (relative to the effect's user) has cards in their Deck
    /// (`Duel.AnnounceLevel`: Ancient Telescope).
    Number {
        max: u32,
        #[serde(default)]
        deck_of: Option<Controller>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclareOption {
    pub label: String,
    #[serde(default)]
    pub needs: Option<CardFilter>,
    /// Offered only if the monster the effect is about (its
    /// `trigger_card`) matches this (Mystic Swordsman LV6).
    #[serde(default)]
    pub needs_trigger_card: Option<CardFilter>,
    /// The AI takes this option only while it has fewer LP than the
    /// opponent (Yu-Jo Friendship's handshake).
    #[serde(default)]
    pub ai_when_behind: bool,
}

/// The value declared for "no more zones" (`DeclareKind::TheirZone`).
pub const NO_ZONE: u32 = 10;

/// Monster Types that can be declared, as the card database spells them.
pub const RACES: [&str; 20] = [
    "aqua",
    "beast",
    "beast-warrior",
    "dinosaur",
    "dragon",
    "fairy",
    "fiend",
    "fish",
    "insect",
    "machine",
    "plant",
    "pyro",
    "reptile",
    "rock",
    "sea serpent",
    "spellcaster",
    "thunder",
    "warrior",
    "winged",
    "zombie",
];

/// Attributes that can be declared.
pub const ATTRIBUTES: [&str; 6] = ["dark", "earth", "fire", "light", "water", "wind"];

/// [`ATTRIBUTES`] and DIVINE, which only some declarations offer
/// (`DeclareKind::AnyAttribute`) and every-Attribute monsters have.
pub const ALL_ATTRIBUTES: [&str; 7] = ["dark", "earth", "fire", "light", "water", "wind", "divine"];

/// Every monster Type, Divine-Beast included (what a monster with every Type
/// has: Rogue sigils Perfect Adaptation, Genetic Override).
pub const ALL_RACES: [&str; 21] = [
    "aqua",
    "beast",
    "beast-warrior",
    "dinosaur",
    "dragon",
    "fairy",
    "fiend",
    "fish",
    "insect",
    "machine",
    "plant",
    "pyro",
    "reptile",
    "rock",
    "sea serpent",
    "spellcaster",
    "thunder",
    "warrior",
    "winged",
    "zombie",
    "divine-beast",
];

/// Something that happened that "when" and "each time" effects answer
/// (ygopro's `EVENT_DAMAGE`, `EVENT_DRAW`, `EVENT_DISCARD`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// The player took damage (battle or effect; not a cost).
    Damage,
    /// The player drew a card (any draw).
    Draw,
    /// The player drew a card outside the Draw Phase's normal draw.
    DrawOutside,
    /// The player discarded a card from their hand.
    Discard,
    /// A card was sent to the player's GY (they own it).
    SentToGrave,
    /// A monster went from the field to the player's GY.
    MonsterToGrave,
    /// Cards were discarded from the player's hand by an effect of a card
    /// the opponent controls (Blessings of the Nile).
    DiscardedByOpponent,
    /// A monster the player controlled was destroyed and sent from the
    /// field to their GY (the card involved: it, in the GY; Backfire).
    MonsterDestroyed,
    /// The player's Spell was destroyed by the opponent's card effect.
    SpellDestroyed,
    /// The player's Trap was destroyed by the opponent's card effect.
    TrapDestroyed,
    /// A monster the player controls was equipped with a card.
    Equipped,
    /// The player Set a monster.
    MonsterSet,
    /// The player's monster went back to their hand by the opponent's
    /// card effect.
    ReturnedToHand,
    /// The player activated a Spell Card (Legendary Flame Lord's Spell
    /// Counters; the happening's card is it: Rogue sigil Agents of Heaven).
    SpellActivated,
    /// An Equip Card the player controlled left the field while equipped
    /// (Morale Boost).
    EquipLeft,
    /// The player's monster was destroyed (not by battle) and sent to their
    /// GY; `trigger_card` is it, in the GY (Pandemonium).
    DestroyedByEffect,
    /// A card the player owns was banished (`trigger_card`: where it is
    /// now; Soul Absorption).
    Banished,
    /// The player drew a card (`trigger_card`: it, in their hand; Heart of
    /// the Underdog).
    DrewCard,
    /// The player took damage from a card effect (not battle damage, except
    /// the kind treated as effect damage: Gravekeeper's Vassal), unless the
    /// damage came from a card that answers this event (Dark Room of
    /// Nightmare).
    EffectDamage,
    /// A monster card was sent to the player's GY (they own it), from
    /// anywhere (Coffin Seller).
    MonsterSentToGrave,
    /// The player's monster was destroyed by battle and sent to their GY
    /// (the happening's card is it, in the GY: Rope of Life).
    DestroyedByBattle,
    /// A monster the player owns went from the field to the hand (by any
    /// card: Spring of Rebirth; the happening's card is it, in the hand).
    MonsterToHand,
    /// The player made the Draw Phase's normal draw (the happening's card
    /// is the card drawn: Drop Off).
    NormalDraw,
    /// The player's face-up Attack Position monster was changed to face-up
    /// Defense Position (the happening's card is it: Tragedy).
    ToDefense,
    /// The player's monster inflicted battle damage to the opponent by a
    /// direct attack (the happening's card is it: Sebek's Blessing). The
    /// damage is the `battle_damage` amount.
    DirectBattleDamage,
    /// The player took battle damage (Damage Condenser). The damage is the
    /// `atk_max_damage_taken` filter's bound.
    BattleDamage,
    /// A monster went from the field to the player's GY (the happening's
    /// card is it, in the GY: Gigantic Cephalotus).
    FieldToGrave,
    /// The player gained LP by an effect: the happening's count is how many,
    /// its card the card whose effect gave them (Rogue sigils).
    LpGained,
    /// The player paid LP as a cost: the count is how many (Rogue sigils).
    LpPaid,
    /// A Token the player controlled was destroyed (it vanishes, so it never
    /// reaches a GY; the count is how many: Rogue sigil Token Martyrs).
    TokenDestroyed,
    /// A monster card the player owns was sent to their GY (from anywhere)
    /// by an effect of a card the opponent controls, not by battle (the
    /// happening's card is it, in the GY: Parting Gift).
    MonsterToGraveByOpponent,
    /// A monster the player controls was flipped face-up (the happening's
    /// card is it: Rogue sigil Pure Chaos).
    MonsterFlipped,
    /// The player Ritual Summoned a monster (the happening's card is it:
    /// Rogue sigil Ritual Incense).
    RitualSummoned,
    /// A monster the player controlled left the field, to wherever it went
    /// (the happening's card is it, where it is now; not a Token: Rogue
    /// sigil Storm Conduit).
    MonsterLeftField,
    /// An Equip Spell the player controlled went to the GY because the
    /// monster it equipped, which they controlled, left the field (the
    /// happening's card is it, in the GY: Rogue sigil Legacy of the Sword).
    EquipLostMonster,
    /// A face-up monster the player controlled was destroyed, Tokens
    /// included, one happening for each (the happening's card stands for
    /// the monster as it was on the field: `trigger_left`, `left_atk`;
    /// Rogue sigil Eternal Garden).
    MonsterDestroyedFaceUp,
    /// A Fusion Summoned monster the player controlled left the field (the
    /// happening's card stands for it, with its Fusion Materials:
    /// `trigger_materials`; Rogue sigil Oblivion Fusion Destruction).
    FusionMonsterLeft,
    /// A monster card was sent to the player's GY (they own it), from
    /// anywhere, one happening for each (the happening's card is it, in the
    /// GY: Rogue sigil Dark Ruler's Court).
    MonsterCardToGrave,
}

impl EffectDecl {
    /// Whether this effect equips its card to a monster.
    pub fn is_equip(&self) -> bool {
        self.operation.iter().any(|o| matches!(o, Operation::Equip { .. }))
    }

    /// Whether the card stays on the field after resolving (lasting effects).
    pub fn is_lasting(&self) -> bool {
        !self.statics.is_empty() || self.lasts.is_some()
    }

    /// How many targets each choice takes in `targets` (the last choice
    /// takes what is left).
    pub fn split<'a, T>(&self, targets: &'a [T]) -> Vec<(&str, &'a [T])> {
        let mut out = Vec::new();
        let mut rest = targets;
        for (i, c) in self.choose.iter().enumerate() {
            let n = if i + 1 == self.choose.len() { rest.len() } else { c.min.min(rest.len()) };
            let (now, later) = rest.split_at(n);
            out.push((c.name.as_str(), now));
            rest = later;
        }
        out
    }
}

/// When an effect can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum Trigger {
    /// Activated by its controller in their Main Phase, with nothing else
    /// going on (Spell Speed 1: spells).
    Activate,
    /// A set card activated in any response window or in its controller's
    /// own turn, also in response to another card (Spell Speed 2: traps).
    Quick,
    /// A set trap answering the opponent's summon.
    OpponentSummon,
    /// A set trap answering either player's summon (Normal, Flip or
    /// Special; `trigger_card` is the monster).
    AnySummon,
    /// Answering the opponent's attack declaration (a set trap; with
    /// `from`, a monster in the hand or on the field).
    OpponentAttack,
    /// A set trap answering either player's attack declaration (Attack
    /// Guidance Armor; `trigger_card` is the attacker).
    AnyAttack,
    /// Answering the opponent's card or effect: the last link of the chain.
    OpponentActivates,
    /// Answering the last link of the chain, whichever player's it is (your
    /// own only while you stop at every window: full chain).
    Chaining,
    /// Answering your own last link of the chain, also without full chain:
    /// a card made for nothing else (Serial Spell).
    ChainingOwn,
    /// A set trap negating a monster that would be Summoned (either
    /// player's Normal or Flip Summon, or a summoning procedure), while no
    /// chain is building.
    Summoning,
    /// At damage calculation (EDOPro's `EVENT_PRE_DAMAGE_CALCULATE`): the
    /// only effects that can be activated or chained then. `trigger_card`
    /// is the attacker.
    DamageCalc,
    /// This monster was flipped face-up.
    Flip,
    /// Checked whenever its owner's hand changes, while the card is in hand.
    InHand,
    /// Not an effect: a Fusion Monster's `materials`.
    Fusion,
    /// Not an effect: this monster can't be Normal Summoned or Set.
    SpecialOnly,
    /// Not an effect: this monster can't be Normal, Flip or Special
    /// Summoned unless the effect's `condition`s hold for its summoner (it
    /// can still be Set: the Guardians).
    SummonCondition,
    /// Not an effect: this monster can't be Normal or Flip Summoned unless
    /// the effect's `condition`s hold (Terrorking Archfiend).
    NormalCondition,
    /// Not an effect: this monster can't be Special Summoned (Tsukuyomi).
    NoSpecial,
    /// This monster was Tributed for a Tribute Summon (it is in the GY;
    /// `trigger_card` is the monster summoned: Zolga, Skull Knight #2).
    TributedForSummon,
    /// After damage calculation (before anything is destroyed), this
    /// monster battled (EDOPro's `EVENT_BATTLED`; `trigger_card` is the other
    /// monster; this one may then have been destroyed: D.D. Warrior Lady).
    AfterDamageCalc,
    /// Not an effect: `statics` of a monster, in force while it is face-up.
    Passive,
    /// A monster's effect its controller starts in an open game state
    /// (see `phases`, `from`).
    Ignition,
    /// This card was sent to the GY (from anywhere).
    SentToGrave,
    /// This card was sent from the field to the GY.
    LeftFieldToGrave,
    /// This monster was destroyed by battle.
    DestroyedByBattle,
    /// This monster (or, for a face-up Spell/Trap, any monster of its
    /// controller) inflicted battle damage to the opponent.
    BattleDamage,
    /// This monster declared an attack.
    AttackDeclared,
    /// This monster was attacked (`trigger_card` is the attacker).
    Attacked,
    /// This monster changed from Defense to Attack Position.
    ToAttack,
    /// This monster changed from Attack to face-up Defense Position.
    ToDefense,
    /// Its controller's Standby Phase, while face-up on the field.
    Standby,
    /// The second part of another effect (`follow_up`), chosen by the
    /// player it names; resolves at once.
    FollowUp,
    /// This monster was Normal Summoned.
    NormalSummoned,
    /// This monster was Special Summoned (a Fusion Summon too).
    SpecialSummoned,
    /// This face-up monster was chosen as an attack target (`trigger_card`
    /// is the attacker), at the attack declaration.
    Targeted,
    /// This monster destroyed a monster by battle.
    DestroysByBattle,
    /// This card was sent from the hand to the GY (Night Assailant).
    HandToGrave,
    /// Its controller gained Life Points (while face-up on the field).
    GainLp,
    /// The opponent's Standby Phase, while face-up on the field.
    OpponentStandby,
    /// The start of the opponent's Battle Phase (a sigil: Gaia's Bulwark).
    OpponentBattleStart,
    /// Each End Phase, while face-up on the field (or, with `from`, in the
    /// GY); see the `opponents_turn` / `your_turn` conditions.
    EndPhase,
    /// A monster was Special Summoned from the GY of this face-up card's
    /// controller.
    GraveRevived,
    /// An opponent's monster declared an attack (a face-up Spell/Trap's
    /// forced effect: Fairy Box). The attacker is the trigger card.
    AttackAnnounced,
    /// A set trap answering `event` happening to `who` (relative to the
    /// trap's controller), once nothing else is going on.
    When {
        event: EventKind,
        #[serde(default)]
        who: Controller,
    },
    /// Each time `event` happens to `who`, while this card is face-up on
    /// the field (a mandatory effect; `trigger_card` is the card involved).
    Whenever {
        event: EventKind,
        #[serde(default)]
        who: Controller,
    },
    /// This monster was Normal or Flip Summoned (not Special Summoned).
    Summoned,
    /// The end of the Battle Phase, while this monster is face-up.
    EndOfBattle,
    /// Either player's Standby Phase, while this card is face-up (use the
    /// `opponents_turn` condition for the opponent's only).
    AnyStandby,
    /// This face-down Defense Position monster was attacked
    /// (`trigger_card` is the attacker), before the damage step.
    AttackedFaceDown,
    /// This card, put face-up into a Deck (`plant`), was drawn.
    Drawn,
    /// This card was added from its owner's Deck to their hand by a card
    /// effect (Watapon; with `from: hand`).
    AddedFromDeck,
    /// This card was discarded from the hand by an effect of a card the
    /// opponent controls (Electric Snake, Minar).
    DiscardedByOpponent,
    /// This card was sent from the Deck to the GY by an effect of a card the
    /// opponent controls, not as a cost (Penguin Knight).
    MilledByOpponent,
    /// This card was sent to the GY after being flipped face-up (Spear
    /// Cretin).
    FlippedToGrave,
    /// Control of this monster changed (used by its new controller: Ameba,
    /// Griggle).
    ControlChanged,
    /// A monster was Normal or Flip Summoned by either player, while this
    /// card is face-up on the field (`trigger_card` is that monster, which
    /// can be this card itself: Mysterious Puppeteer).
    MonsterSummoned,
    /// At the end of the Damage Step, this monster battled and is still on
    /// the field (EDOPro's `EVENT_DAMAGE_STEP_END`; `trigger_card`: the other
    /// monster, if it is still on the field; Hyper Hammerhead, Getsu Fuhma).
    DamageStepEnd,
    /// At the end of the Damage Step, this monster attacked (a monster or
    /// directly) and is still on the field (`trigger_card`: the monster it
    /// attacked, if still there; Amazoness Sage).
    AttackEnd,
    /// This monster was Flip Summoned (Stealth Bird, Chopman).
    FlipSummoned,
    /// This card was banished (with `from: banished`: D.D. Scout Plane).
    Banished,
    /// Any monster inflicted battle damage to a player, while this card is
    /// face-up on the field (`trigger_card`: that monster; Begone, Knave!;
    /// with the `trigger_attacked_directly` condition, Des Counterblow).
    AnyBattleDamage,
    /// A monster was Normal, Flip or Special Summoned (Tokens included) by
    /// either player, while this card is face-up on the field
    /// (`trigger_card`: that monster; Stumbling; with a `trigger_card`
    /// condition, Soul-Absorbing Bone Tower).
    AnyMonsterSummoned,
    /// A Spell Card's activation resolved, while this card is face-up on
    /// the field (`trigger_card`: the Spell, where it is now; Curse of
    /// Darkness, Tower of Babel).
    SpellResolved,
    /// This monster was Special Summoned from the GY (Molten Zombie).
    RevivedFromGrave,
    /// The monster this card (a monster card used as an Equip Card by its
    /// own Union effect) equips destroyed a monster by battle
    /// (`trigger_card` is that monster: Zombie Tiger).
    EquippedDestroysByBattle,
    /// The monster this Union equips inflicted battle damage to the
    /// opponent (`trigger_card` is that monster: Burning Beast).
    EquippedBattleDamage,
    /// This monster inflicted battle damage by a direct attack (Decayed
    /// Commander).
    DirectDamage,
    /// This monster declared an attack on a face-down Defense Position
    /// monster (`trigger_card` is it: Paladin of White Dragon).
    AttacksFaceDown,
    /// A monster was Normal or Special Summoned (not Flip Summoned) by either
    /// player, while this card is face-up on the field (`trigger_card` is
    /// that monster: King Tiger Wanghu).
    NormalOrSpecialSummoned,
    /// This Set card, or face-down monster, was destroyed and sent to the
    /// GY (used from the GY: Statue of the Wicked, Dark Coffin, Sand Moth).
    DestroyedFaceDown,
    /// The controller's Draw Phase, before the normal draw (EVENT_PREDRAW:
    /// Freed the Matchless General).
    BeforeDraw,
    /// This card went face-up from the field into the Deck (used from the
    /// Deck: Serpentine Princess).
    ReturnedToDeck,
    /// This card's attack ended (the end of its Damage Step: Spear Dragon).
    AttackEnded,
    /// A monster was Normal Summoned (not Flip Summoned) by either player,
    /// while this card is face-up or a sigil (`trigger_card`: that monster;
    /// Vanguard Call).
    MonsterNormalSummoned,
    /// A monster was Flip Summoned by either player, while this card is
    /// face-up or a sigil (`trigger_card`: that monster; Exxod, Master of
    /// The Guard).
    MonsterFlipSummoned,
    /// A monster destroyed an opponent's monster by battle and is still on
    /// the field, while this card is face-up or a sigil (`trigger_card`: the
    /// monster that destroyed it; Wildfire, Stampede).
    MonsterDestroysByBattle,
    /// A Trap Card's activation resolved, while this card is face-up on the
    /// field (`trigger_card`: the Trap, where it is now; Chain Burst).
    TrapResolved,
    /// This card left the field while face-up, to wherever it went (its
    /// effect starts from there: Mokey Mokey King).
    LeftField,
    /// A Rogue sigil's effect at the start of the Duel, once turn 1 has
    /// begun and before anyone acts (EVENT_STARTUP: My Pride and Soul).
    DuelStart,
    /// This card was destroyed on the field, by battle or by a card
    /// effect, wherever it went (EVENT_DESTROYED; its effect starts from
    /// there: Chimera the Flying Mythical Beast).
    Destroyed,
    /// This card in its owner's hand or Deck (`from`, `also_from`): face-up
    /// monsters with both these ids that its owner controlled were
    /// destroyed at the same time (Theinen the Great Sphinx: Andro Sphinx
    /// and Sphinx Teleia; EVENT_LEAVE_FIELD).
    BothDestroyed { ids: [CardId; 2] },
    /// This card in its owner's hand or Deck: its owner's card raised the
    /// event `event` (`raise_event`; EVENT_CUSTOM+id: Dark Sage, raised by
    /// Time Wizard's right call). `trigger_card` is the card that raised it.
    Raised { event: CardId },
    /// This monster: a Spell Card was activated that targets only it
    /// (Big Shield Gardna, a mandatory Quick Effect that goes on the chain
    /// at once; `trigger_card` is the Spell).
    TargetedBySpell,
    /// After damage calculation, the monster this Equip Card equips
    /// battled (`trigger_card` is the other monster: Sword of Dragon's
    /// Soul).
    EquippedBattled,
    /// While this card is face-up on the field: a chain link's effect that
    /// tossed coins resolved with at least one heads; `event_count` is the
    /// number of heads. Applied at once, right after that link (Proton
    /// Blast; see `engine::tlm`).
    CoinsResolved,
    // Hobby League 5 to Crossroads of Chaos (2007-2008, see `engine::tlm`).
    /// This card in its owner's hand: their Counter Trap Card negated the
    /// activation of an opponent's card or effect, not in the Damage Step
    /// (Van'Dalgyon the Dark Dragon Lord). The event count says what was
    /// negated: 1 for a Spell Card, 2 a Trap Card, 4 a monster effect
    /// (see `per_negated_kind`).
    CounterNegated,
}

impl Trigger {
    /// Can be chained to another card's activation (or opens on its own
    /// window) rather than only starting things in an open Main Phase.
    pub fn is_response(self) -> bool {
        matches!(
            self,
            Trigger::Quick
                | Trigger::OpponentSummon
                | Trigger::OpponentAttack
                | Trigger::AnyAttack
                | Trigger::OpponentActivates
                | Trigger::Chaining
                | Trigger::ChainingOwn
                | Trigger::Summoning
                | Trigger::DamageCalc
                | Trigger::AnySummon
                | Trigger::When { .. }
        )
    }

    /// Markers that aren't effects anyone activates.
    pub fn is_marker(self) -> bool {
        matches!(self, Trigger::Fusion | Trigger::InHand | Trigger::SpecialOnly | Trigger::Passive) || self.is_summon_rule()
    }

    /// Markers restricting how a monster can be summoned.
    pub fn is_summon_rule(self) -> bool {
        matches!(self, Trigger::SummonCondition | Trigger::NormalCondition | Trigger::NoSpecial)
    }

    /// Effects that happen on their own when something occurs.
    pub fn is_mandatory(self) -> bool {
        matches!(
            self,
            Trigger::Flip
                | Trigger::SentToGrave
                | Trigger::LeftFieldToGrave
                | Trigger::Destroyed
                | Trigger::DuelStart
                | Trigger::DestroyedByBattle
                | Trigger::BattleDamage
                | Trigger::AttackDeclared
                | Trigger::Attacked
                | Trigger::ToAttack
                | Trigger::ToDefense
                | Trigger::Standby
                | Trigger::FollowUp
                | Trigger::NormalSummoned
                | Trigger::SpecialSummoned
                | Trigger::Targeted
                | Trigger::DestroysByBattle
                | Trigger::HandToGrave
                | Trigger::GainLp
                | Trigger::OpponentStandby
                | Trigger::OpponentBattleStart
                | Trigger::EndPhase
                | Trigger::GraveRevived
                | Trigger::AttackAnnounced
                | Trigger::Whenever { .. }
                | Trigger::Summoned
                | Trigger::EndOfBattle
                | Trigger::AnyStandby
                | Trigger::AttackedFaceDown
                | Trigger::Drawn
                | Trigger::TributedForSummon
                | Trigger::AfterDamageCalc
                | Trigger::DiscardedByOpponent
                | Trigger::MilledByOpponent
                | Trigger::FlippedToGrave
                | Trigger::ControlChanged
                | Trigger::MonsterSummoned
                | Trigger::DamageStepEnd
                | Trigger::AttackEnd
                | Trigger::FlipSummoned
                | Trigger::MonsterFlipSummoned
                | Trigger::Banished
                | Trigger::AnyBattleDamage
                | Trigger::AnyMonsterSummoned
                | Trigger::SpellResolved
                | Trigger::RevivedFromGrave
                | Trigger::EquippedDestroysByBattle
                | Trigger::EquippedBattleDamage
                | Trigger::DirectDamage
                | Trigger::AttacksFaceDown
                | Trigger::NormalOrSpecialSummoned
                | Trigger::DestroyedFaceDown
                | Trigger::BeforeDraw
                | Trigger::ReturnedToDeck
                | Trigger::AttackEnded
                | Trigger::TrapResolved
                | Trigger::BothDestroyed { .. }
                | Trigger::Raised { .. }
                | Trigger::TargetedBySpell
                | Trigger::CoinsResolved
                | Trigger::CounterNegated
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "if", rename_all = "snake_case")]
pub enum Condition {
    /// At least `min` (and at most `max`) cards match the filter.
    Count {
        filter: CardFilter,
        #[serde(default)]
        min: usize,
        #[serde(default)]
        max: Option<usize>,
    },
    /// Any one of these holds.
    Any { any: Vec<Condition> },
    /// Every one of these holds (inside `any`: Ultimate Offering's "your
    /// Main Phase or your opponent's Battle Phase").
    All { all: Vec<Condition> },
    /// That player's LP are at most `lp`.
    LpAtMost { who: Controller, lp: i32 },
    /// The user has at least `lp` LP.
    LpAtLeast { lp: i32 },
    /// It is one of these phases.
    Phase { phases: Vec<Phase> },
    /// It is the start of Main Phase 1: its player hasn't done anything in
    /// it yet.
    StartOfMain1,
    /// The opponent controls at least `by` more monsters than the user.
    MoreMonsters { by: usize },
    /// This monster declared an attack this turn.
    AttackedThisTurn,
    /// The opponent's last chain link activated a Spell/Trap Card that
    /// targets exactly one card, and it matches the filter.
    ChainLastTargetsOne { filter: CardFilter },
    /// The current attack targets a monster matching the filter.
    AttackTarget { filter: CardFilter },
    /// Declaration `decision` was given `value` (inside `if` operations).
    Declared { decision: usize, value: u32 },
    /// The user has at least `min` unused Main Monster Zones.
    FreeZones { min: usize },
    /// The card that caused the trigger (a summoned or attacking monster)
    /// matches the filter.
    TriggerCard { filter: CardFilter },
    /// The owner's hand also holds every card in `cards`.
    HandHas { cards: Vec<CardId> },
    /// The last link of the chain is the opponent's and its card matches
    /// (kind, subtype, race, ids; not where it is).
    ChainLast { filter: CardFilter },
    /// The last link of the chain is a Spell/Trap Card's activation (not a
    /// monster's effect or a mandatory effect), by either player, and its
    /// card matches.
    ChainLastActivation { filter: CardFilter },
    /// The last link of the chain would destroy a card matching the filter.
    ChainLastDestroys { filter: CardFilter },
    /// The current attack targets this card.
    AttackTargetIsSelf,
    /// It is the opponent's turn.
    OpponentsTurn,
    /// The user would take battle damage from the current battle as things
    /// stand (EDOPro's `Duel.GetBattleDamage(tp) > 0`).
    WouldTakeBattleDamage,
    /// The card using the effect matches the filter (where it is now).
    This { filter: CardFilter },
    /// It is the user's turn.
    YourTurn,
    /// The user has more LP than the opponent.
    LpHigher,
    /// The card that caused the trigger (the monster this one battled) is
    /// still on the field with less ATK than this card's DEF (Two Thousand
    /// Needles, Des Kangaroo).
    TriggerAtkBelowDef,
    /// The card that caused the trigger (a monster that inflicted battle
    /// damage) did so attacking directly (Des Counterblow).
    TriggerAttackedDirectly,
    /// The monster this card just destroyed by battle was face-down when it
    /// was attacked (Legacy Hunter).
    KilledFaceDown,
    /// At least as many cards match `filter` as match `than` (Beckoning
    /// Light: LIGHT monsters in the GY and cards in the hand).
    NotFewer { filter: CardFilter, than: CardFilter },
    /// The last link of the chain targets exactly 1 monster on the field and
    /// no other card (Riryoku Field).
    ChainLastTargetsOneMonster,
    /// The opponent's last chain link (a card's activation or a monster's
    /// effect) targets this card, still where it was (Arcana Knight Joker).
    ChainLastTargetsThis,
    /// The opponent's attacking monster has less ATK than the DEF of the
    /// user's Defense Position monster it attacks (Destruction Punch).
    AttackerWeakerThanDefender,
    /// It is not one of these phases (Invader of the Throne).
    NotInPhase { phases: Vec<Phase> },
    /// The user's LP are at least `by` lower than the opponent's (Frozen
    /// Soul, Self-Destruct Button).
    LpBehind { by: i32 },
    /// This monster was Normal, Flip or Special Summoned this turn (Dark
    /// Magician of Chaos); with `flipped`, being flipped face-up counts too
    /// (Tsukuyomi).
    SummonedThisTurn {
        #[serde(default)]
        flipped: bool,
    },
    /// This monster battled this turn (Mirage Knight).
    BattledThisTurn,
    /// The monster this one destroyed by battle in the last damage
    /// calculation was in Defense Position (Shinato).
    KilledDefender,
    /// This card was face-up on the field when the Spell that started the
    /// last chain was activated (Legendary Flame Lord's counters).
    SawSpell,
    /// This card has been flipped face-up since it was placed (Jigen
    /// Bakudan).
    ThisFlipped,
    /// A monster went from the user's Monster Zone (under their control) to
    /// their GY this turn (Last Will's flag on EVENT_TO_GRAVE).
    MonsterToGraveThisTurn,
    /// Not every one of these holds (Chaos Sorcerer: it hasn't attacked).
    Not { not: Vec<Condition> },
    /// The user hasn't activated a card or effect this turn (Chaos Emperor
    /// Dragon).
    NoActivationsThisTurn,
    /// This monster's once-per-turn effects weren't used this turn (Black
    /// Luster Soldier's "activate 1 of these effects").
    NotUsedThisTurn,
    /// The user hasn't Summoned a monster this turn (Stray Lambs).
    NoSummonsThisTurn,
    /// The cards matching the filter hold at least `min` Spell Counters
    /// between them (Mega Ton Magical Cannon).
    Counters { filter: CardFilter, min: u32 },
    /// This monster was Tribute Summoned by Tributing at least `min`
    /// monsters. A card whose `min` is more than it needs may also be
    /// summoned with that many (Moisture Creature).
    TributeSummoned { min: u32 },
    /// The opponent's last chain link would make `who` discard (ygopro's
    /// CATEGORY_HANDES operation info: Gravekeeper's Watcher).
    ChainLastDiscards { who: Controller },
    /// The last link of the chain would inflict effect damage to `who`
    /// (Barrel Behind the Door, Trap of Board Eraser).
    ChainLastDamages { who: Controller },
    /// The last chain link is the activation of a Spell Card whose effect
    /// targets 1 player: it chooses no cards and only inflicts damage,
    /// gives LP, draws or discards at random, all for the same one player
    /// (Mystical Refpanel; see `engine::tlm`).
    ChainLastTargetsPlayer,
    /// The user hasn't Special Summoned a monster this turn (Card of
    /// Demise).
    NoSpecialSummonsThisTurn,
    /// The battle damage the user last took was at least `min` (Inferno
    /// Tempest, as it is taken).
    DamageTakenAtLeast { min: i32 },
    /// The user hasn't Normal Summoned or Set a monster this turn (Lava
    /// Golem).
    NormalSummonUnused,
    /// A battle is going on and one of the user's monsters matching the
    /// filter is in it, against a monster (Bark of Dark Ruler).
    Battling { filter: CardFilter },
    /// The user would take at least this much battle damage now (Nutrient
    /// Z).
    BattleDamageAtLeast { min: i32 },
    /// The last chain link is a card or effect that Special Summons (Royal
    /// Oppression).
    ChainLastSummons,
    /// One of the cards the previous operation acted on matches (in an
    /// `if`: the card Ominous Fortunetelling picked).
    LastIs { filter: CardFilter },
    /// This monster destroyed a monster by battle this turn (the "LV"
    /// monsters' End Phase effects: Horus the Black Flame Dragon LV4).
    KilledThisTurn,
    /// This card was Special Summoned by the effect of one of these cards
    /// (Dark Mimic LV3, also once it has left the field).
    SummonedBy { ids: Vec<CardId> },
    /// The last chain link is an effect that draws cards (Muko).
    ChainLastDraws,
    /// This Equip Card went to the GY this turn because the monster it
    /// equipped was destroyed (by battle, with `battle`; a monster its own
    /// controller controlled, with `own`: Flint, Necklace of Command), or,
    /// with `to_hand`, was returned to the hand (Orb of Yasaka).
    EquipLost {
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        own: bool,
        #[serde(default)]
        to_hand: bool,
    },
    /// The card that caused the trigger is the card using the effect (an
    /// Equip Card equipped to it: Gearfried the Swordmaster).
    TriggerIsThis,
    /// This monster inflicted battle damage to the opponent by a direct
    /// attack in its controller's previous turn (Silent Swordsman LV5).
    DirectHitLastTurn,
    /// The user declared an attack this turn (Quiet Library: with `not`).
    YouDeclaredAttack,
    /// The card that caused the trigger (a monster that destroyed one by
    /// battle) destroyed, in its last battle, a monster matching the
    /// filter: the card as printed, with its owner as its controller (Rogue
    /// sigil Riptide: a WATER monster of the user's).
    TriggerKilled { filter: CardFilter },
    /// The card that caused the trigger (a monster that destroyed one by
    /// battle) destroyed, in its last battle, a monster this sigil had
    /// marked (`mark`: Rogue sigil Apex Predator).
    TriggerKilledMarked,
    /// The card that caused the trigger (an Equip Card) could equip a card
    /// matching the filter (Rogue sigil Legacy of the Sword).
    TriggerCanEquip { filter: CardFilter },
    /// The face-up monster whose destruction triggered the effect
    /// (`monster_destroyed_face_up`) matched the filter as it was on the
    /// field (Rogue sigil Eternal Garden).
    TriggerLeft { filter: CardFilter },
    /// The monster that caused the trigger is face-up on its controller's
    /// field, which has a free Spell & Trap Zone, and a Union monster in
    /// the user's hand or Deck could equip it by its own Union effect
    /// (Rogue sigil Union Buster).
    TriggerUnionEquippable,
    /// At least one card matches the filter, and every card that does has
    /// the same Level, 1 or more (Stars Aligned).
    SameLevel { filter: CardFilter },
    /// It is the user's first turn of the Duel (Twin Eyes, Dark Lotus).
    FirstTurn,
    /// The user has paid LP as a cost only once this Duel: the payment that
    /// set this off is their first (Rogue sigil Solar Covenant).
    FirstLpPayment,
    /// The cards matching the filter have at least `min` different names
    /// between them (Rogue sigil Jin Trio: 2 of "Sanga of the Thunder",
    /// "Kazejin" and "Suijin").
    Names { filter: CardFilter, min: usize },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Controller {
    You,
    Opponent,
    #[default]
    Any,
}

fn you() -> Controller {
    Controller::You
}

fn opp() -> Controller {
    Controller::Opponent
}

fn is_you(c: &Controller) -> bool {
    *c == Controller::You
}

/// A monster's battle position, for filters and position changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BattlePosition {
    Attack,
    /// Face-up or face-down Defense Position.
    Defense,
}

/// Where a card is, for filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Monster,
    SpellTrap,
    /// The Field Spell zone.
    Field,
    Hand,
    Grave,
    Extra,
    Banished,
    Deck,
    /// A Rogue sigil's effects (`Location::Sigil`).
    Sigil,
}

/// An equip card a monster must carry, for filters.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EquippedWith {
    pub ids: Vec<CardId>,
    /// The equip card has counted at least this many of its controller's
    /// Standby Phases.
    pub counter_min: u32,
}

/// Which cards something applies to: every field that is set must hold.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CardFilter {
    /// Where to look (when choosing: Monster zones if empty; when testing
    /// a card: anywhere).
    pub zone: Vec<Zone>,
    pub controller: Controller,
    pub kind: Option<CardKind>,
    pub kind_not: Option<CardKind>,
    pub subtype: Option<Subtype>,
    pub race: Option<String>,
    pub race_not: Option<String>,
    pub attribute: Option<String>,
    /// Exactly one of these cards.
    pub ids: Vec<CardId>,
    pub face_up: Option<bool>,
    pub position: Option<BattlePosition>,
    pub atk_min: Option<i32>,
    pub atk_max: Option<i32>,
    pub def_max: Option<i32>,
    pub def_min: Option<i32>,
    /// None of these cards ("You cannot select Desertapir"; Lord Poison: a
    /// Plant except "Lord Poison").
    pub ids_not: Vec<CardId>,
    /// Its name contains this (an archetype: "Ninja").
    pub name_contains: Option<String>,
    /// The monster declared an attack this turn (or didn't).
    pub attacked: Option<bool>,
    /// No Equip Card with one of these ids is equipped to it.
    pub not_equipped_with: Vec<CardId>,
    /// Its controller has at least this many face-up monsters with its name
    /// (itself included: Delta Attacker).
    pub namesakes_min: Option<usize>,
    /// There are at least this many face-up monsters with its name on the
    /// field, on either side (itself included: Aqua Chorus).
    #[serde(default)]
    pub namesakes_field_min: Option<usize>,
    /// The LP amount given to this declaration (replaced by `atk_max`).
    pub declared_atk_max: Option<usize>,
    pub level: Option<u8>,
    pub level_min: Option<u8>,
    pub level_max: Option<u8>,
    pub subtype_not: Option<Subtype>,
    /// The Type given to this declaration (replaced by `race` as the
    /// effect resolves).
    pub declared_race: Option<usize>,
    /// The Attribute given to this declaration.
    pub declared_attribute: Option<usize>,
    /// The card name given to this declaration (replaced by `ids`).
    pub declared_name: Option<usize>,
    /// The number given to this declaration (replaced by `top`).
    pub declared_top: Option<usize>,
    /// Monsters (in a GY) this monster destroyed by battle this Battle
    /// Phase.
    pub killed_by_this: bool,
    /// Cards equipped to the card using the effect.
    pub equipped_to_this: bool,
    /// Not a card the last chain link targets.
    pub not_chain_target: bool,
    /// Not the current attack's target.
    pub not_attack_target: bool,
    /// The current attack's target (Prepare to Strike Back).
    pub attack_target: bool,
    /// Only the top this many cards of a Deck.
    pub top: Option<usize>,
    pub equipped_with: Option<EquippedWith>,
    /// The card using the effect can match too (otherwise never).
    pub include_self: bool,
    /// Fusion and Ritual Monsters in a GY only count if they were properly
    /// summoned.
    pub summonable: bool,
    /// The monster was (or wasn't) Special Summoned.
    pub special_summoned: Option<bool>,
    /// How the card came to be in the GY.
    pub grave: Option<GraveFilter>,
    /// When choosing or picking: never the card that caused the trigger (the
    /// attacker).
    pub exclude_trigger: bool,
    /// aux.SpElimFilter: a monster in the GY, or, while its controller is
    /// under Spirit Elimination, one in their Monster Zone instead (`true`:
    /// face-up only).
    pub sp_elim: Option<bool>,
    /// Only monsters that can be Normal Summoned (not Fusion or Special
    /// Summon-only ones: ygopro's `IsSummonableCard`).
    pub normal_summonable: bool,
    /// A monster Tribute Summoned with at least this many Tributes (1:
    /// Tribute Summoned at all: Zaborg the Thunder Monarch).
    pub tributes_min: Option<usize>,
    /// An Equip Card equipped to a monster (Tailor of the Fickle).
    pub equipping: bool,
    /// The card also matches at least one of these (where it is, seen from
    /// the same player): "a face-up Spell, or a Set card" (De-Spell).
    pub any_of: Vec<CardFilter>,
    /// A face-up monster with more ATK than the card using the effect
    /// (Freed the Brave Wanderer).
    pub atk_above_this: bool,
    /// It has at least this many counters (Tower of Babel; Legendary Flame
    /// Lord's Spell Counters).
    pub counter_min: Option<u32>,
    /// The card holds at least this many Spell Counters.
    pub counters_min: Option<u32>,
    /// A face-up card a Spell Counter can be placed on now (it can hold
    /// them and isn't full).
    pub can_hold_counter: bool,
    /// The monster is (or isn't) equipped with a Union monster.
    pub has_union: Option<bool>,
    /// A monster card equipped by its own Union effect (in a Spell & Trap
    /// Zone).
    pub union: bool,
    /// The card's name contains this (an archetype: "Amazoness").
    pub name_has: Option<String>,
    /// The card's text contains this (cards that mention "Dark Magician").
    pub text_has: Option<String>,
    /// A card the last chain link targets.
    pub chain_target: bool,
    /// Not the monster the card using the effect is equipped to.
    pub not_equipped_by_this: bool,
    /// When picking (`pick`): the Level is one of the dice this effect
    /// rolled (`roll_dice`).
    pub rolled_level: bool,
    /// None of these cards ("except Gravekeeper's Cannonholder").
    pub not_ids: Vec<CardId>,
    /// Its ATK is at most its controller's LP (Ring of Destruction).
    pub atk_max_lp: bool,
    /// A monster that has destroyed at least this many monsters by battle
    /// since it came to the field (Great Dezard).
    pub kills_min: Option<u32>,
    /// With `killed_by_this`: only a monster that was in face-up Attack
    /// Position when this monster destroyed it (Winged Sage Falcos).
    pub killed_in_attack_position: bool,
    /// Chosen for an effect Necrovalley doesn't stop (Rite of Spirit).
    pub ignore_grave_lock: bool,
    pub attribute_not: Option<String>,
    /// DEF at most the ATK of the card using the effect (Throwstone Unit).
    pub def_max_this_atk: bool,
    /// DEF at most the ATK the monsters paid as a cost had (Burst Breath).
    pub def_max_cost_atk: bool,
    /// In `all`: DEF at most the current ATK of the effect's (first)
    /// target (Makiu, the Magical Mist).
    pub def_max_target_atk: bool,
    /// It battled this turn (After the Struggle).
    pub battled_this_turn: bool,
    /// It was Summoned (or placed) this turn (or not).
    pub summoned_this_turn: Option<bool>,
    /// It is in the battle going on now (attacker or attack target).
    pub battling: bool,
    /// A Normal Spell or Normal Trap (no Spell/Trap subtype).
    pub normal_card: bool,
    /// The monster the card using the effect is equipped to.
    pub equipped_by_this: bool,
    /// The card the card using the effect is bound to (its `bind`:
    /// Ninjitsu Art of Decoy).
    pub bound_by_this: bool,
    /// In `all`: not the cards picked for this choice (Last Turn).
    pub except_chosen: Option<String>,
    /// An "LV" monster: its name ends in "LV" and a number (Level Up!).
    pub lv: bool,
    /// In `pick`: a monster the "LV" monster chosen for the effect lists
    /// (its `levels_up_to`: Level Up!).
    pub listed_by_chosen: bool,
    /// In `pick`: the face-up monster(s) with the highest ATK among those
    /// matching (Hammer Shot: a tie is the picker's choice).
    pub highest_atk: bool,
    /// ATK at most the ATK the cards paid as a cost had (Armed Dragon LV7).
    pub atk_max_cost_atk: bool,
    /// A monster that declared an attack this turn (Inferno Fire Blast).
    pub attacked_this_turn: bool,
    /// In `pick`: a card with the same name as the effect's (first) target
    /// (Machine Duplication).
    pub same_name_as_target: bool,
    /// Owned by this player (relative to the effect's user), whoever
    /// controls it now.
    pub owner: Option<Controller>,
    /// One of the face-up monsters with the highest ATK on the field, as
    /// last worked out between actions (Pole Position's EVENT_ADJUST).
    pub top_atk: bool,
    /// When choosing: a monster the Fusion Monster that caused the trigger
    /// lists by name as a Fusion Material (Centrifugal Field).
    pub material_of_trigger: bool,
    /// In `pick`: a monster with the Level the effect's first target had
    /// (Beast Soul Swap).
    pub same_level_as_target: bool,
    /// In `pick`: a monster whose Level is at most the effect's first
    /// target's, as it is now (Toon Mask).
    pub level_max_target: bool,
    /// ATK at most this much for each Spell Counter on the card using the
    /// effect, which has at least 1 (Blast Magician).
    pub atk_max_counters: Option<i32>,
    /// ATK at most the battle damage the user last took (Damage Condenser).
    pub atk_max_damage_taken: bool,
    /// Special Summoned by the effect of one of these cards (Call of
    /// Darkness: Monster Reborn).
    pub summoned_by: Vec<CardId>,
    /// A monster with the Type of another face-up monster on the field
    /// (The Selection).
    pub same_race_on_field: bool,
    /// A monster Tributed for its summon with at most this many Tributes
    /// (a Normal Summon; Mist Archfiend summoned without Tributing).
    pub tributes_max: Option<u32>,
    /// Level at most the Level of the card that caused the trigger
    /// (Amazoness Village).
    pub level_max_trigger: bool,
    /// The lowest ATK among its controller's face-up monsters (The Seal of
    /// Orichalcos).
    pub lowest_atk: bool,
    /// A Normal Trap whose activation could be applied now: its effect
    /// used in the open (`quick`), with its conditions met and its choices
    /// fillable, costs aside (Trap of Darkness).
    pub trap_usable_now: bool,
    /// A monster with at least this many Equip Spell Cards equipped to it
    /// (Rogue sigil Ultimate Armory).
    pub equip_spells_min: Option<usize>,
    /// An Equip Card in a GY that went there this turn because the monster
    /// it equipped, which its controller controlled, was destroyed (Rogue
    /// sigil Inherited Blade).
    pub lost_equip: bool,
    /// The Level shared by every card matching this filter (seen from the
    /// same player): none if they don't all have the same Level (Stars
    /// Aligned).
    pub same_level_as: Option<Box<CardFilter>>,
    /// A monster that a Fusion Monster in its controller's Extra Deck lists
    /// by name as a Fusion Material (Dragon Blood Fusion's cost).
    pub listed_in_extra: bool,
    /// In `pick`: a Fusion Monster that lists the effect's first target (as
    /// it was when chosen) by name as a Fusion Material (Dragon Blood
    /// Fusion).
    pub lists_target_as_material: bool,
    /// A monster with a Summoning condition of its own (`summon_condition`)
    /// that holds for its controller now (Rogue sigil Guardian's Call: a
    /// Guardian whose Equip Spell they control face-up).
    pub summon_condition_met: bool,
    /// In `pick`: a card with a different name from the card that caused
    /// the trigger (Rogue sigils Field of Attraction, Gate Calling).
    pub other_name_than_trigger: bool,
    /// In `pick`: a card with a different name from the effect's first
    /// target, as it was when chosen (Rogue sigil Substitution Jutsu).
    pub other_name_than_target: bool,
    /// In `pick`: a card with a different name from those already picked
    /// under the same name (Rogue sigil Gadget Gadget).
    pub other_name_than_picked: bool,
    /// A Fusion Monster whose Fusion Materials are exactly this many cards,
    /// each named (Rogue sigil Tainted Goddess Blessing).
    pub named_materials: Option<usize>,
    /// A face-up Spirit monster that returns to the hand this End Phase: it
    /// was Normal Summoned or flipped face-up this turn (Rogue sigil Good
    /// Spirits).
    pub spirit_returning: bool,
    /// A monster that hasn't used the effect a Rogue sigil gives it this
    /// turn (`use_sigil_effect`: Maelstrom), counted for each sigil.
    pub sigil_unused: bool,
    /// In `pick`: a monster the trigger card (an Equip Card) could equip
    /// (Rogue sigil Legacy of the Sword).
    pub equippable_by_trigger: bool,
    /// A Fusion Monster that can be Fusion Summoned by an effect: it lists
    /// Fusion Materials, and no procedure of its own is its only way to the
    /// field (Rogue sigil Fusion Gate).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fusion_summonable: bool,
    /// In `pick`: one of the Fusion Materials of the Fusion Summoned
    /// monster whose leaving the field triggered the effect
    /// (`fusion_monster_left`: Rogue sigil Oblivion Fusion Destruction).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub trigger_materials: bool,
    /// In `pick`: a Union monster that could equip the monster that caused
    /// the trigger (Rogue sigil Union Buster).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub union_for_trigger: bool,
}

/// How a card got to its GY, for filters: every flag that is set must hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraveFilter {
    /// It went there this turn.
    pub this_turn: bool,
    /// Destroyed by battle.
    pub battle: bool,
    /// Destroyed (by battle or a card effect).
    pub destroyed: bool,
    /// Not destroyed by battle.
    pub not_battle: bool,
    /// Sent there by an opponent's card (their effect, or their monster in
    /// battle).
    pub by_opponent: bool,
    /// It was in a Monster Zone.
    pub from_monster_zone: bool,
    /// Sent there as a Fusion Material for a Fusion Summon.
    pub fusion_material: bool,
    /// Sent there from the field by the effect of a Continuous Spell Card
    /// (Malice Doll of Demise).
    pub by_continuous_spell: bool,
}

/// One pick made when using an effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    /// How operations refer to the pick (`{"select": "chosen", "name": ..}`).
    #[serde(default)]
    pub name: String,
    pub filter: CardFilter,
    #[serde(default = "one")]
    pub min: usize,
    /// At most this many (default: `min`).
    #[serde(default)]
    pub max: Option<usize>,
    /// The order of the picks matters (e.g. the new order of cards).
    #[serde(default)]
    pub ordered: bool,
    /// Shown while picking, e.g. "Choose 2 of your monsters".
    #[serde(default)]
    pub prompt: String,
    /// An optional choice (`min` 0): the Yes / No question asked before
    /// picking, e.g. "Would you like to Set a Spell/Trap card?".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ask: String,
    /// Take exactly as many cards as the Level of the card picked for the
    /// earlier choice of this name (Skull Lair).
    #[serde(default)]
    pub count_level_of: Option<String>,
    /// Each pick's Level is the previous pick's Level plus this (Insect
    /// Imitation).
    #[serde(default)]
    pub level_plus: Option<i32>,
    /// The picks' Levels must add up to the Level of the card picked for
    /// the earlier choice of this name (The Puppet Magic of Dark Ruler).
    #[serde(default)]
    pub level_sum_of: Option<String>,
    /// Each pick's ATK is at most the original ATK of the card picked for
    /// the earlier choice of this name (Armed Dragon LV5).
    #[serde(default)]
    pub atk_max_of: Option<String>,
    /// Each pick's Level is lower than the Level of the card picked for the
    /// earlier choice of this name (Vampire Genesis).
    #[serde(default)]
    pub level_below_of: Option<String>,
    /// Take exactly as many cards as this card was Tribute Summoned with
    /// (Behemoth the King of All Animals).
    #[serde(default)]
    pub count_tributes: bool,
    /// At most as many as the cards that match this (Infernal Flame
    /// Emperor: the Spells/Traps on the field).
    #[serde(default)]
    pub max_count: Option<CardFilter>,
    /// At most as many as the user's free Monster Zones (Rogue sigil
    /// Agents of Heaven).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub max_free_zones: bool,
    /// The player picks even when there is only one choice (YGOScript
    /// `target(..., select = true)`: an Equip Spell's monster), instead of
    /// it being picked for them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub select: bool,
}

fn one() -> usize {
    1
}

/// The cards an `activation_lock` stops.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockedCards {
    /// Every card and effect.
    #[default]
    All,
    /// Spell Cards' activations.
    Spells,
    /// Spell and Trap Cards' activations.
    SpellTraps,
    /// Trap Cards' activations (Triangle Ecstasy Spark).
    Traps,
    /// Monster effects (Judgment of the Pharaoh).
    Monsters,
}

fn one_amount() -> Amount {
    Amount::Fixed(1)
}

impl Choice {
    pub fn max(&self) -> usize {
        self.max.unwrap_or(self.min).max(self.min)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "select", rename_all = "snake_case")]
pub enum Selector {
    /// Every chosen card.
    Targets,
    /// The cards picked for the choice `name`.
    Chosen { name: String },
    /// Every card matching the filter.
    All { filter: CardFilter },
    /// The face-up monster matching the filter with the lowest ATK (ties:
    /// the first zone).
    LowestAtk { filter: CardFilter },
    /// The card that caused the trigger.
    TriggerCard,
    /// The card using the effect.
    This,
    /// The monster this card is equipped to, or the card it is bound to.
    Attached,
    /// The monsters this effect Special Summoned so far.
    Summoned,
    /// The cards this card remembers (the monsters Tributed for its Tribute
    /// Summon, or those `remember` noted) that are now in that `zone` of
    /// `controller`'s, even after this card left the field.
    Materials {
        zone: Zone,
        #[serde(default)]
        controller: Controller,
    },
    /// The card whose activation this effect answered, wherever it is now.
    Answered,
    /// The monster the card using the effect is equipped to.
    Equipped,
    /// `count` random cards matching the filter.
    Random {
        filter: CardFilter,
        #[serde(default = "one")]
        count: usize,
    },
    /// The cards the last operation drew that are still in the hand and
    /// match the filter (Hiro's Shadow Scout).
    Last {
        #[serde(default)]
        filter: Option<CardFilter>,
    },
    /// The face-up monster matching the filter with the highest DEF (ties:
    /// the first zone; Smashing Ground).
    HighestDef { filter: CardFilter },
    /// The face-up monsters matching the filter with the highest ATK (all
    /// of them on a tie: Bottomless Shifting Sand).
    HighestAtk { filter: CardFilter },
    /// The first card matching the filter: the top of a Deck, the bottom of
    /// a GY (Question), the first zone.
    First { filter: CardFilter },
}

/// A number of Life Points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
pub enum Amount {
    Fixed(i32),
    /// `countdown`, less `step` for every `every` turns: those of this duel
    /// and `base` more, from earlier duels (Ominous Clock; the run sets
    /// `base`). Below 0 it is negative: damage that heals.
    Countdown {
        countdown: i32,
        step: i32,
        every: u32,
        #[serde(default)]
        base: u32,
    },
    /// `each` for every card matching `per`.
    Per { per: CardFilter, each: i32 },
    /// Half the Life Points of that player (rounded down).
    HalfLp { half_lp: Controller },
    /// Half the cards in that player's Deck (rounded down; Miller's
    /// amplified curse).
    HalfDeck { half_deck: Controller },
    /// Half the ATK the monsters paid as a cost had on the field.
    HalfCostAtk { half_cost_atk: bool },
    /// The original ATK of the (first) card `base_atk_of` selects, wherever
    /// it is (Guardian Angel Joan).
    BaseAtk { base_atk_of: Selector },
    /// The ATK the monsters paid as a cost had on the field (Mystik Wok).
    CostAtk { cost_atk: bool },
    /// The DEF the monsters paid as a cost had on the field.
    CostDef { cost_def: bool },
    /// How many more LP the user has than the opponent (0 if not more).
    LpDiff { lp_diff: bool },
    /// `each` for every Level of the monsters `level_of` selects (KA-2 Des
    /// Scissors).
    LevelOf { level_of: Selector, each: i32 },
    /// The current ATK of the card that caused the trigger (an attacker).
    TriggerAtk { trigger_atk: bool },
    /// The original ATK of the monster the card that caused the trigger
    /// last destroyed by battle (Rogue sigil Overwhelming Power).
    KilledBaseAtk { killed_base_atk: bool },
    /// The current ATK of the (first) monster `atk_of` selects, halved
    /// (rounded down) with `half`.
    Def {
        def_of: Selector,
        #[serde(default)]
        half: bool,
    },
    Atk {
        atk_of: Selector,
        #[serde(default)]
        half: bool,
    },
    /// This much for each card the event that triggered the effect involved.
    EventCount { event_count: i32 },
    /// The ATK (at least 0) the face-up monster whose destruction triggered
    /// the effect had on the field (`monster_destroyed_face_up`: Rogue sigil
    /// Eternal Garden).
    LeftAtk { left_atk: bool },
    /// How many of the cards the previous operation moved belong to that
    /// player (Major Riot: the monsters returned to their hand).
    Last { last: Controller },
    /// That player's unused Main Monster Zones (Cyber Jar).
    FreeZones { free_zones: Controller },
    /// The smallest of these (The Flute of Summoning Dragon: 2, or fewer
    /// with fewer free zones).
    Least { least: Vec<Amount> },
    /// `each` for every card the previous operation moved that belongs to
    /// that player (Chaos Emperor Dragon, Thunder Crash).
    LastEach { last_each: Controller, each: i32 },
    /// `left_counter` for each counter this card had when it left the field
    /// (Balloon Lizard).
    LeftCounter { left_counter: i32 },
    /// These added up (Pineapple Blast: the opponent's monsters minus the
    /// user's).
    Sum { sum: Vec<Amount> },
    /// This much for each Standby Phase the card using the effect counted
    /// (`counts_standbys`: Wave-Motion Cannon).
    Counted { counted: i32 },
    /// The original ATK of the monsters the previous operation acted on
    /// (Ring of Destruction: the destroyed monster's).
    LastAtk { last_atk: bool },
    /// Half the original ATK of the monsters the previous operation acted
    /// on (Ectoplasmer).
    HalfLastAtk { half_last_atk: bool },
    /// How many cards the previous operation acted on (Big Wave Small
    /// Wave: the monsters it destroyed).
    Done { done: bool },
    /// This much, doubled for each time this card has counted (`count_up`:
    /// Dark Snake Syndrome).
    Doubling { doubling: i32 },
    /// The number given to that declaration, times `times` (default 1;
    /// Wall of Revealing Light, Bark of Dark Ruler).
    Declared {
        declared: usize,
        #[serde(default = "one_i32")]
        times: i32,
    },
    /// Half (rounded up) of each payment of Life Points the user made as a
    /// cost in their previous turn, added up (Life Absorbing Machine).
    PaidLastTurn { paid_last_turn: bool },
    /// The battle damage the user's monster just dealt (Fushi No Tori).
    BattleDamage { battle_damage: bool },
    /// The battle damage the user's monsters dealt to the opponent this
    /// turn, added up (Rogue sigil Labyrinth Bastion).
    BattleDamageThisTurn { battle_damage_this_turn: bool },
    /// How many cards matching `excess` there are beyond `over` (Bubble
    /// Crash).
    Excess { excess: CardFilter, over: i32 },
    /// `each` for every card picked for the choice `chosen` (Emergency
    /// Provisions).
    Chosen { chosen: String, each: i32 },
    /// How many cards matching the filter the user Tributed or discarded
    /// this turn (Super Rejuvenation).
    GivenUp { given_up: CardFilter },
    /// `last_level` for each Level of the monsters the previous operation
    /// acted on (their original Level: Thestalos the Firestorm Monarch).
    LastLevel { last_level: i32 },
    /// The combined original DEF of the face-up monsters matching the
    /// filter (Unity).
    SumBaseDef { sum_base_def: CardFilter },
    /// The original DEF of the (first) card selected (Copycat).
    BaseDef { base_def_of: Selector },
    /// What the user has above this many LP (0 if not more: The Winged
    /// Dragon of Ra).
    LpAbove { lp_above: i32 },
    /// `percent` per cent of `of`, rounded down (Rogue sigil Sun's
    /// Judgment: half the LP paid).
    Percent { percent: i32, of: Box<Amount> },
    /// The LP the face-up monsters matching the filter cost their controller
    /// in their own Standby Phase effects (the first fixed `pay_lp` of each
    /// one's `standby` effect), added up (Rogue sigil Demonic Pact: the
    /// Archfiends' costs Pandemonium spares).
    StandbyCost { standby_cost: CardFilter },
}

/// How long a change lasts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Duration {
    /// Until the end of this turn.
    #[default]
    Turn,
    /// Until the end of the next turn (the opponent's, when used in your own).
    NextTurn,
    Forever,
    /// Until the end of this Damage Step (Injection Fairy Lily).
    Battle,
    /// Until the end of this Battle Phase (Spirit Ryu).
    BattlePhase,
}

/// When a delayed operation (`later`) happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaterAt {
    /// The End Phase of this turn.
    EndPhase,
    /// The user's next Standby Phase.
    NextStandby,
    /// The user's next Draw Phase, before they draw (Maharaghi).
    NextDraw,
    /// The opponent's next Draw Phase, after they draw (Hino-Kagu-Tsuchi).
    OpponentsNextDraw,
    /// The end of this Battle Phase (After the Struggle).
    EndBattlePhase,
    /// The opponent's next End Phase (Sinister Serpent's banish).
    OpponentsNextEnd,
    /// The user's next End Phase, in a later turn (Hourglass of Courage).
    NextEnd,
    /// The user's next End Phase: this turn's if it is their turn and its
    /// End Phase hasn't come yet, otherwise in a later turn (Electromagnetic
    /// Bagworm's "until your next End Phase").
    OwnEnd,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum Operation {
    /// Destroy the cards. With `only`, a card that doesn't match it is
    /// revealed instead (if set) and stays where it is. With
    /// `damage_half_atk`, the user takes half the ATK the destroyed face-up
    /// monsters had.
    Destroy {
        what: Selector,
        #[serde(default)]
        only: Option<CardFilter>,
        #[serde(default)]
        damage_half_atk: bool,
        /// The destroyed cards are banished instead of going to the GY.
        #[serde(default)]
        banish: bool,
        /// The destroyed cards are placed on top of their owner's Deck
        /// instead of going to the GY (Mystic Swordsman LV6).
        #[serde(default)]
        to_deck_top: bool,
        /// Who takes the `damage_half_atk` damage (default: the user).
        #[serde(default)]
        damage_to: Option<Controller>,
    },
    SendToGrave { what: Selector },
    Banish { what: Selector },
    /// Return cards on the field to their owner's hand (Fusion Monsters to
    /// the Extra Deck).
    ReturnToHand { what: Selector },
    /// Add cards from a GY or Deck to their owner's hand. With
    /// `lock_name`, that player can't activate cards of that name for the
    /// rest of the turn.
    AddToHand {
        what: Selector,
        #[serde(default)]
        lock_name: bool,
        /// To this player's hand instead of the owner's.
        #[serde(default)]
        to: Option<Controller>,
        /// Borrowed (Graverobber): using it costs 2000 LP, and if it is
        /// still in the hand at the end of the turn it goes back to its
        /// owner's GY.
        #[serde(default)]
        borrow: bool,
        /// The other cards picked under these names go to the GY at the
        /// same time (Painful Choice).
        #[serde(default)]
        rest_to_grave: Vec<String>,
    },
    /// Discard the cards (from a hand) to the GY.
    Discard { what: Selector },
    /// The player discards `count` random cards.
    DiscardRandom { to: Controller, count: Amount },
    /// Tribute the monsters (to the GY); as a cost, their ATK is kept for
    /// `half_cost_atk`.
    Tribute { what: Selector },
    /// The user pays Life Points.
    PayLp { amount: Amount },
    /// Change monsters to face-up `to` position (a set monster flips, and
    /// its flip effect triggers).
    /// With `no_flip_effect`, flip effects don't trigger.
    ChangePosition {
        what: Selector,
        to: BattlePosition,
        #[serde(default)]
        no_flip_effect: bool,
        /// They can't change position again this turn (Dark Zebra).
        #[serde(default)]
        lock: bool,
    },
    /// Flip set monsters face-up in Defense Position (their flip effects
    /// trigger, unless `no_flip_effect`).
    Flip {
        what: Selector,
        #[serde(default)]
        no_flip_effect: bool,
    },
    /// Switch face-up monsters between Attack and Defense Position.
    TogglePosition { what: Selector },
    /// Special Summon the cards to the user's field (from a GY, hand or
    /// Deck), in face-up Attack Position unless `position` says otherwise.
    SpecialSummon {
        what: Selector,
        #[serde(default)]
        position: SummonPosition,
        /// To this player's field instead of the user's.
        #[serde(default)]
        to: Option<Controller>,
        /// This is the monster's proper summon (it can be revived later).
        #[serde(default)]
        proper: bool,
        /// The monsters picked under these names are summoned face-down
        /// instead (each player's choice: Spear Cretin).
        #[serde(default)]
        face_down: Vec<String>,
        /// It is a Fusion Summon (and its proper summon: Rogue sigil Fusion
        /// Gate).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fusion: bool,
        /// Ignoring its Summoning conditions: who may Special Summon it and
        /// from where (Rogue sigil Chimera Sphinx).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ignore_conditions: bool,
    },
    /// Equip this card to the first target; it gains ATK/DEF while equipped.
    /// `base_atk`/`base_def` replace the monster's original values;
    /// `per_standby_atk` is added for each Standby Phase counted; `only`:
    /// the changes apply to monsters matching it.
    Equip {
        atk: i32,
        def: i32,
        #[serde(default)]
        base_atk: Option<i32>,
        #[serde(default)]
        base_def: Option<i32>,
        #[serde(default)]
        per_standby_atk: i32,
        #[serde(default)]
        only: Option<CardFilter>,
        /// `atk`/`def` are gained for each card matching this (seen from
        /// the equip card's controller).
        #[serde(default)]
        per: Option<CardFilter>,
        /// The monster is also treated as this Type.
        #[serde(default)]
        race: Option<String>,
        /// The monster's Attribute becomes the one announced (`announce`).
        #[serde(default)]
        announced_attribute: bool,
        /// The monster to equip (default: the first target).
        #[serde(default)]
        to: Option<Selector>,
        /// [ATK, DEF] gained for each value of the effect's first
        /// declaration (7 Completed's choice), added to `atk`/`def`.
        #[serde(default)]
        by_declared: Vec<[i32; 2]>,
        /// Megamorph: the monster's ATK becomes double its original ATK
        /// while the equip's controller has less LP, half while more.
        #[serde(default)]
        lp_scale: bool,
        /// The monster's Level changes by this much (Demotion).
        #[serde(default)]
        level: i32,
    },
    Damage { to: Controller, amount: Amount },
    Recover { to: Controller, amount: Amount },
    /// A player draws `count` cards.
    /// With `until`, draw until the hand holds `count` cards; with
    /// `done`, draw as many as the previous operation affected.
    Draw {
        #[serde(default)]
        count: usize,
        #[serde(default = "you")]
        to: Controller,
        #[serde(default)]
        until: bool,
        #[serde(default)]
        done: bool,
        /// The drawn cards are shown to both players (they are the `last`
        /// selector's cards).
        #[serde(default)]
        reveal: bool,
        /// Each player draws as many cards as the previous operation acted on
        /// of the cards they own (Card Destruction: those they discarded).
        #[serde(default)]
        per_last: bool,
        /// Draw this many instead of `count` (Super Rejuvenation).
        #[serde(default)]
        amount: Option<Amount>,
    },
    /// While this Field Spell is face-up in a field zone, face-up monsters of
    /// these races (or matching `filter`; on both sides) gain (or lose)
    /// ATK/DEF.
    FieldBoost {
        #[serde(default)]
        races: Vec<String>,
        #[serde(default)]
        filter: Option<CardFilter>,
        #[serde(default)]
        atk: i32,
        #[serde(default)]
        def: i32,
    },
    /// Fusion Summon: the targets are a Fusion Monster in the Extra Deck,
    /// then its materials (from the hand or field), which go to the GY (are
    /// banished, with `banish`).
    FusionSummon {
        #[serde(default)]
        banish: bool,
        /// The Hex-Sealed Fusions: the materials are monsters on the user's
        /// field, this card among them, Tributed as the cost (`cost`
        /// Tributes the choice "materials"); the Fusion Monster is Special
        /// Summoned, not Fusion Summoned.
        #[serde(default)]
        tribute: bool,
        /// The Fusion Monster must also match this.
        #[serde(default)]
        fusion: Option<CardFilter>,
        /// Where the materials come from (default: the hand or field; Rogue
        /// sigils Fusion Time, Soul Fusion).
        #[serde(default)]
        from: Vec<Zone>,
        /// The materials all come from one of the zones in `from`, and each
        /// of them can be used once per Duel (Rogue sigil Oblivion Fusion
        /// Destruction: the Deck once, the GY once). A Deck is shuffled.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        each_zone_once: bool,
    },
    /// Ritual Summon: the targets are the Ritual Monster in the hand (the
    /// effect's first choice), then monsters from the hand or field whose
    /// Levels add up to its Level or more, which are tributed.
    RitualSummon,
    /// The user wins the duel.
    Win,
    /// Toss a coin `times` times (at most `MAX_COIN_COUNT`, like
    /// ygopro's `Duel.TossCoin`): with at least `need` heads, `then` runs,
    /// otherwise `else`. With `call`, the user calls heads or tails first
    /// (`Duel.AnnounceCoin`) and one coin is tossed: `then` runs if the
    /// call was right, `else` if not. With `by` opponent, the user's
    /// opponent tosses (The Paths of Destiny's second coin): their luck
    /// and their Second Coin Toss count.
    Coin {
        #[serde(default = "one_u32")]
        times: u32,
        #[serde(default = "you", skip_serializing_if = "is_you")]
        by: Controller,
        #[serde(default)]
        call: bool,
        #[serde(default = "one_u32")]
        need: u32,
        #[serde(default)]
        then: Vec<Operation>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Operation>,
    },
    /// Runs `then` if the previous operation did something, otherwise
    /// `else`.
    IfDone {
        #[serde(default)]
        then: Vec<Operation>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Operation>,
    },
    /// For the rest of the turn, the first time every condition holds while
    /// nothing is going on (no chain, nothing waiting), `then` runs once for
    /// the user, outside any chain (an EDOPro FIELD+CONTINUOUS
    /// EVENT_FREE_CHAIN effect with a count limit of 1: Last Will). Picks
    /// are made with `follow_up`.
    Watch { cond: Vec<Condition>, then: Vec<Operation> },
    /// That player's hand is shuffled (after a card in it was looked at).
    ShuffleHand { of: Controller },
    /// Negate what this card answered (the activation it was chained to, or
    /// the summon of the trigger monster) and destroy that card.
    Negate,
    /// Fake Trap: if this card is still on the field, it stays there until
    /// the chain ends, and when the activation it answered would destroy the
    /// user's Traps flagged on activation, this card is destroyed instead.
    ProtectTraps,
    /// Take control of monsters (until the End Phase with `until_end`).
    TakeControl {
        what: Selector,
        #[serde(default)]
        until_end: bool,
        /// Only while this card stays equipped (just equipped by this
        /// effect): then the monster goes back.
        #[serde(default)]
        while_equipped: bool,
    },
    /// Give control of monsters to the opponent.
    GiveControl { what: Selector },
    /// Monsters gain ATK/DEF until the end of the turn (or `lasts`): once,
    /// or for each card matching `per`, or for each card picked for the
    /// choice `per_chosen`; with `double`, also as much ATK as they have.
    BoostUntilEnd {
        what: Selector,
        #[serde(default)]
        atk: i32,
        #[serde(default)]
        def: i32,
        #[serde(default)]
        per: Option<CardFilter>,
        #[serde(default)]
        per_chosen: Option<String>,
        /// Times the number given to this declaration (Bark of Dark Ruler).
        #[serde(default)]
        per_declared: Option<usize>,
        #[serde(default)]
        lasts: Duration,
        #[serde(default)]
        double: bool,
        /// Halve its current ATK instead (Riryoku, Goddess of Whim).
        #[serde(default)]
        half: bool,
        /// Once for each card the previous operation acted on (Gandora the
        /// Dragon of Destruction: the cards it destroyed).
        #[serde(default)]
        per_done: bool,
        /// This many times (Rogue sigil Heavenly Court: `atk` 1 times the
        /// LP gained).
        #[serde(default)]
        times: Option<Amount>,
        /// It ends if the monster is turned face-down (Rogue sigil Spring
        /// Growth: "while it stays face-up").
        #[serde(default)]
        while_face_up: bool,
    },
    /// Switch the original ATK and DEF of monsters until the end of the turn.
    SwapAtkDef { what: Selector },
    /// Put cards on top of (or under) their owner's Deck (`into`: that
    /// player's Deck instead). `shuffle_before` shuffles that Deck before
    /// the cards go on top, `shuffle` after. `plant`: the card goes in
    /// face-up and its `drawn` effect triggers when it is drawn.
    ToDeck {
        what: Selector,
        #[serde(default)]
        bottom: bool,
        #[serde(default)]
        into: Option<Controller>,
        #[serde(default)]
        shuffle: bool,
        #[serde(default)]
        shuffle_before: bool,
        #[serde(default)]
        plant: bool,
    },
    /// Put the chosen Deck cards on top of the Deck in the order chosen
    /// (first chosen on top).
    OrderTop { what: Selector },
    /// The user shuffles their Deck; with `if_from`, only if a card picked
    /// under that name came from it (Rogue sigil Union Buster).
    ShuffleDeck {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        if_from: Option<String>,
    },
    /// That player (`to`) can't activate these cards (or effects) for a
    /// while: Spell Cards until the end of the next turn (Sonic Jammer),
    /// Spell and Trap Cards this turn (Sasuke Samurai #2), any card or
    /// effect this turn (Chaos Emperor Dragon).
    ActivationLock {
        to: Controller,
        #[serde(default)]
        cards: LockedCards,
        #[serde(default)]
        lasts: Duration,
        /// Instead: until the end of that player's `their_turns`th turn
        /// from now (The Wicked Avatar).
        #[serde(default)]
        their_turns: u32,
    },
    /// Switch the monsters' current ATK and DEF for a while (Weapon Change).
    SwapAtkDefFor {
        what: Selector,
        #[serde(default)]
        lasts: Duration,
    },
    /// The monsters' ATK and/or DEF become these values until the end of
    /// the turn (Micro Ray, Curse of Anubis, Unity).
    SetStatUntilEnd {
        what: Selector,
        #[serde(default)]
        atk: Option<Amount>,
        #[serde(default)]
        def: Option<Amount>,
    },
    /// Toss `times` coins; run the operations of the case with that many
    /// heads (Sand Gambler).
    CoinCount { times: u32, cases: Vec<CoinCase> },
    /// This Equip Card also gives `atk` for each card the previous
    /// operation acted on (Sword of the Soul-Eater).
    EquipBoostPerDone { atk: i32 },
    /// Run `then` with each `pick` limited to Levels up to the Level of the
    /// monster tributed as the cost plus `plus` (Ninjitsu Art of
    /// Transformation).
    LevelFromCost { plus: i32, then: Vec<Operation> },
    /// When this card leaves the field, the monsters are destroyed
    /// (Ninjitsu Art of Transformation).
    TieMonster { what: Selector },
    /// In the user's next turn, when they Normal Summon a monster 1 Level
    /// lower than the selected one, the opponent takes its Level x `each`
    /// damage (Dora of Fate).
    SummonLevelBurn { what: Selector, each: i32 },
    /// The Battle Phase ends after this battle.
    EndBattlePhase,
    /// The monsters are destroyed in the End Phase of their controller's
    /// `turns`th turn from now (0: this turn). With `equip_to_hand`, this
    /// card (equipped to them) goes back to its owner's hand then.
    Doom {
        what: Selector,
        turns: u32,
        #[serde(default)]
        equip_to_hand: bool,
        /// Count every turn, not only its controller's: the End Phase of
        /// the `turns`th turn, this one included (Zone Eater).
        #[serde(default)]
        every_turn: bool,
    },
    /// The monsters can't attack in their controller's next turn.
    NoAttackNextTurn { what: Selector },
    /// The monsters' ATK is 0 for the current battle (`battle_phase`: until
    /// the end of the Battle Phase).
    ZeroAtkThisBattle {
        what: Selector,
        #[serde(default)]
        battle_phase: bool,
    },
    /// The player takes no battle damage from the current battle (with
    /// `this_turn`: for the rest of the turn, Waboku).
    NoBattleDamage {
        #[serde(default = "you")]
        to: Controller,
        #[serde(default)]
        this_turn: bool,
    },
    /// That player's monsters can't be destroyed by battle for the rest of
    /// the turn (Waboku).
    NoBattleDestruction {
        #[serde(default = "you")]
        to: Controller,
    },
    /// Until the end of the turn, effects that add or subtract ATK/DEF are
    /// reversed; changes to the original values, multiplications and halving
    /// are not (Reverse Trap, EDOPro's EFFECT_REVERSE_UPDATE).
    ReverseBoosts,
    /// That player can't conduct their Battle Phase this turn (as a cost:
    /// Soul Exchange).
    NoBattlePhase {
        #[serde(default = "you")]
        to: Controller,
    },
    /// This turn the user may Tribute the monsters (the opponent's) for a
    /// Tribute Summon as if they controlled them; a Tribute Summon of theirs
    /// must then Tribute one of them (Soul Exchange, EFFECT_EXTRA_RELEASE).
    TributeAsOwn { what: Selector },
    /// The user may Normal Summon or Set 1 monster now, as this resolves
    /// (`PromptKind::Idle` with only summons and `Pass`), even outside their
    /// Main Phase; it doesn't use up their Normal Summon (Ultimate Offering,
    /// `Duel.SummonOrSet`). An effect with it can be on the chain at most
    /// once for each monster its user could summon.
    ExtraSummon,
    /// The player makes the effect's `follow_up` picks, and it resolves.
    FollowUp { player: Controller },
    /// Runs `then` with a 1 in `one_in` chance, otherwise `else`.
    Chance {
        one_in: u32,
        #[serde(default)]
        then: Vec<Operation>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Operation>,
    },
    /// Runs `then` if every condition holds, otherwise `else`.
    If {
        cond: Vec<Condition>,
        #[serde(default)]
        then: Vec<Operation>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Operation>,
    },
    /// Runs `then` later, with this effect's picks.
    Later { at: LaterAt, then: Vec<Operation> },
    /// Raise the event `event` for the user's cards in their hand and Deck
    /// (`Trigger::Raised`; Duel.RaiseEvent with EVENT_CUSTOM+id: Time
    /// Wizard's right call, for Dark Sage).
    RaiseEvent { event: CardId },
    /// Special Summon `count` Tokens (card `id`, as many as fit) to `to`'s
    /// field (default: the user's; Ojama Trio: the opponent's), in Defense
    /// Position with `defense`.
    Token {
        id: CardId,
        #[serde(default = "one")]
        count: usize,
        #[serde(default = "you")]
        to: Controller,
        #[serde(default)]
        defense: bool,
        /// The Token takes the Level, Type, Attribute, ATK and DEF the first
        /// monster this selects has now (Physical Double).
        #[serde(default)]
        copy: Option<Selector>,
        /// With `copy`: the copied ATK and DEF are halved, rounded this way
        /// (Moth Brood: up; Machine Duplication: down).
        #[serde(default)]
        half: Option<Rounding>,
        /// With `copy`: the Token keeps its own Attribute (Moth Brood).
        #[serde(default)]
        own_attribute: bool,
        /// The Token's ATK and DEF are these instead of its card's
        /// (Pollinator).
        #[serde(default)]
        stats: Option<[i32; 2]>,
        /// With `copy`: the copied monster's original ATK and DEF, not its
        /// current ones (Machine King's Coating).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        original: bool,
        /// The Token's ATK and DEF are the sum of the current ATK and DEF
        /// (each at least 0) of the face-up monsters matching this (Insect
        /// Swarm).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sum_of: Option<CardFilter>,
        /// The Token's Level, Type and Attribute are these instead (Insect
        /// Swarm: Level 3; Machine King's Coating: a Machine).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        race: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attribute: Option<String>,
        /// The Token has none of its card's effects (Scapegoat Pasture: a
        /// Sheep Token without Scapegoat's Tribute rule, as upstream's).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        plain: bool,
        /// As many Tokens as cards match this, instead of `count` (Tricky
        /// Spell 4: the opponent's monsters).
        #[serde(default)]
        per: Option<CardFilter>,
        /// Each Token's controller takes this much damage when it leaves the
        /// field, for any reason, instead of its own `destroy_damage`
        /// (Shadow Duel curse Ojamagic).
        #[serde(default)]
        leave_damage: Option<i32>,
    },
    /// Equip the first Equip Spell `what` selects (from a GY, the hand or
    /// the field) to the first monster `to` selects, under the user's
    /// control, if it could equip it (Guardian Elma, Cyber Raider, The Kick
    /// Man, Chopman the Desperate Outlaw).
    EquipCard { what: Selector, to: Selector },
    /// This card notes the cards (by name), for `{"select": "materials"}`
    /// (Different Dimension Gate).
    Remember { what: Selector },
    /// Put `count` counters (default 1; take them off, if negative) on each
    /// card `what` selects (default: this card).
    AddCounters {
        #[serde(default)]
        what: Option<Selector>,
        #[serde(default = "one_amount")]
        count: Amount,
    },
    /// Roll a six-sided die: the first case listing the result runs.
    RollDie { cases: Vec<DieCase> },
    /// The first die rolled by either player for the rest of this turn is
    /// rolled again (Dice Re-Roll).
    RerollDie,
    /// The monsters are destroyed at the end of this Damage Step (Reflect
    /// Bounder).
    DestroyAfterBattle { what: Selector },
    /// For the rest of this turn the user's opponent can only attack the
    /// (first) selected monster (Staunch Defender).
    ForceAttackTarget { what: Selector },
    /// For the rest of this turn the monsters can attack directly (Gear
    /// Golem, Delta Attacker); with `damage`, the battle damage of those
    /// direct attacks becomes that (Dark Scorpion Combination).
    DirectAttackThisTurn {
        what: Selector,
        #[serde(default)]
        damage: Option<i32>,
    },
    /// The user wins at the end of the `turns`th turn, counting this one
    /// (Final Countdown).
    WinAfterTurns { turns: u32 },
    /// That player skips their next Battle Phase (this turn's if it is
    /// their turn: Frozen Soul).
    SkipBattlePhase { to: Controller },
    /// For the rest of the turn, monsters in the user's hand count `by`
    /// Levels lower for their Tribute Summons (Cost Down).
    LevelDown { by: u8 },
    /// This monster card, equipped to a monster as an Equip Card (a Union),
    /// is Special Summoned in Attack Position (Metallizing Parasite -
    /// Lunatite).
    Unequip,
    /// The user banishes `count` random cards from their hand.
    BanishRandom { count: usize },
    /// This card stays on the field bound to the first target: when that
    /// card leaves the field, this card is destroyed.
    Bind,
    /// The controller of each card takes damage.
    DamageController { what: Selector, amount: Amount },
    /// Change face-up monsters' battle positions (Attack <-> Defense); they
    /// stay in it for the rest of the turn.
    SwitchPosition { what: Selector },
    /// The attack is negated and the first selected monster attacks the
    /// same target instead (in Attack Position).
    ChangeAttacker { what: Selector },
    /// Negate the current attack.
    NegateAttack,
    /// The attacking monster is destroyed at the end of the Damage Step.
    DestroyAttackerAfterBattle,
    /// Roll a die: destroy all monsters of that Level (6: Level 6 or more).
    DieDestroyLevel,
    /// Every Equip Card on the field is equipped to the first target; one
    /// that can't equip it is destroyed.
    MoveEquips { what: Selector },
    /// Return Fusion Monsters to the Extra Deck, then Special Summon their
    /// Fusion Materials from the user's GY if they are all there.
    DeFuse { what: Selector },
    /// Place the first of `ids` the user doesn't have face-up on the field,
    /// from their hand or Deck, face-up in a Spell & Trap Zone, bound to
    /// this card.
    PlaceInOrder { ids: Vec<CardId> },
    /// The user wins if they control all of `ids` face-up.
    WinIfControls { ids: Vec<CardId> },
    /// For the rest of the turn, when monsters in the user's GY would be
    /// banished, monsters they control are banished instead.
    ShieldGrave,
    /// For the rest of the turn, the user can activate 1 Trap Card from
    /// their hand (Makyura the Destructor).
    HandTrap,
    /// A set card is revealed: a Trap is activated if it can be (it resolves
    /// at once), otherwise destroyed; any other card is set again.
    ForceActivate { what: Selector },
    /// Spell/Trap Cards matching the filter have their effects negated for
    /// the rest of the turn.
    NegateUntilEnd { filter: CardFilter },
    /// That player skips their next `phase` (Draw or Standby).
    SkipPhase { to: Controller, phase: Phase },
    /// That player skips their next turn.
    SkipTurn { to: Controller },
    /// Neither player can activate or Set Spell/Trap Cards until the user's
    /// next turn.
    SpellTrapLock,
    /// Banish the cards (face-down with `face_down`) until `of`'s
    /// `standbys`th Standby Phase from now: then they come back where they
    /// were (a monster to the same zone, which can't be used meanwhile; a
    /// card from the hand to the hand).
    BanishFor {
        what: Selector,
        standbys: u32,
        of: Controller,
        #[serde(default)]
        face_down: bool,
    },
    /// Set the cards (Spells/Traps from the user's hand) face-down.
    SetCard { what: Selector },
    /// Every card with the name of a card the previous operation acted on
    /// (or `of`'s), in those zones of that controller's: destroyed, or
    /// banished with `banish`. With `only`, just for names of cards
    /// matching it.
    Namesakes {
        #[serde(default)]
        of: Option<Selector>,
        zones: Vec<Zone>,
        controller: Controller,
        #[serde(default)]
        only: Option<CardFilter>,
        #[serde(default)]
        banish: bool,
        /// Those of the player controlling `of`'s card instead of
        /// `controller`'s (Chain Destruction).
        #[serde(default)]
        of_controller: bool,
    },
    /// The cards (monsters, from the field or a GY) become Equip Cards in the
    /// user's Spell & Trap Zones, equipped to the first card `to` selects,
    /// which gains `atk`/`def` for each.
    BecomeEquip {
        what: Selector,
        to: Selector,
        #[serde(default)]
        atk: i32,
        #[serde(default)]
        def: i32,
        /// As a Union: its effects as an Equip Card apply, and it can be
        /// Special Summoned back (`summon_equip`). Moved by another card
        /// (Formation Union), it equips only what its own Union effect could,
        /// with the ATK/DEF that gives.
        #[serde(default)]
        union: bool,
    },
    /// The monsters' ATK is halved while this card stays face-up (Mirror
    /// Wall).
    Halve { what: Selector },
    /// The monsters can't attack while this card stays face-up (with
    /// `lock_position`, they can't change their battle position either:
    /// Spellbinding Circle).
    NoAttackWhile {
        what: Selector,
        #[serde(default)]
        lock_position: bool,
    },
    /// The monsters can't change their battle position until the end of
    /// their controller's next turn.
    LockPosition { what: Selector },
    /// Show `controller`'s random hand card to the user.
    RevealRandom { controller: Controller },
    /// The last chain link (that this effect answered) now targets the
    /// chosen card instead, if it could have chosen it.
    Retarget,
    /// The current attack now targets the chosen monster.
    RedirectAttack,
    /// The current attack becomes a direct attack (Rogue sigil Cyclone
    /// Crown).
    AttackDirectly,
    /// Morphing Jar #2: every monster on the field is shuffled into its
    /// owner's Deck; each player excavates until as many monsters as they
    /// shuffled in, Special Summons the Level 4 or lower ones face-down,
    /// and sends the rest to the GY.
    ReshuffleMonsters,
    /// `by` picks `count` cards matching `filter` (all of them if fewer)
    /// while the effect resolves, like ygopro's `Duel.SelectMatchingCard` in
    /// an operation: they are the choice `name` for the operations after
    /// it. `good`: the cards picked are good for the player picking (the AI
    /// picks its best, otherwise its worst). Only in an effect that
    /// resolves on the chain.
    Pick {
        name: String,
        #[serde(default = "you")]
        by: Controller,
        filter: CardFilter,
        #[serde(default = "one_amount")]
        count: Amount,
        #[serde(default)]
        good: bool,
        #[serde(default)]
        prompt: String,
        /// The player may stop before `count` (`Action::Pass`): "any
        /// number of" (Cyber Jar's face-down monsters).
        #[serde(default)]
        up_to: bool,
        /// Only cards already picked under this name.
        #[serde(default)]
        among: Option<String>,
        /// Nothing is asked when every card that could be picked fits in
        /// `count`: they are all picked (ygopro selects only when there are
        /// more: Cyber Jar's free zones).
        #[serde(default)]
        all_if_fit: bool,
        /// With `up_to`, the player may stop only once this many are picked
        /// (or nothing is left to pick).
        #[serde(default)]
        at_least: usize,
    },
    /// Change face-up monsters to face-down Defense Position (Darkness
    /// Approaches).
    SetFaceDown { what: Selector },
    /// Move the first target (an Equip Card) to the second (a monster it
    /// could equip); if that can't be done, nothing happens (Tailor of the
    /// Fickle).
    MoveEquip,
    /// Switch control of this monster and the target (Invader of the
    /// Throne).
    SwapControl { what: Selector },
    /// Both players (the turn player first) show the top `count` cards of
    /// their Decks (Cyber Jar, before its picks).
    RevealTop { count: usize },
    /// Both players take the top `count` cards of their Decks, Special
    /// Summon those matching `summon` at the same time and add the rest to
    /// their hand (Cyber Jar). Only the monsters picked under the `keep`
    /// names are summoned (others that could have been go to the GY); those
    /// picked under the `face_down` names in face-down Defense Position,
    /// the others in face-up Attack Position.
    ExcavateTop {
        count: usize,
        summon: CardFilter,
        #[serde(default)]
        keep: Vec<String>,
        #[serde(default)]
        face_down: Vec<String>,
    },
    /// Show a player's hand to their opponent (Confiscation).
    RevealHand { of: Controller },
    /// Show the cards to both players.
    Reveal { what: Selector },
    /// Change the battle positions of the monsters: Attack to Defense,
    /// Defense (also face-down) to face-up Attack (Curse of Fiend).
    SwapPosition { what: Selector },
    /// No monster can change its battle position for the rest of the turn
    /// (Curse of Fiend).
    LockAllPositions,
    /// The user can conduct a second Battle Phase this turn (or in their
    /// next turn, if this isn't before their Battle Phase: Weather Report).
    ExtraBattlePhase,
    /// The monsters' original ATK is doubled until the end of the turn
    /// (Karate Man).
    DoubleBaseAtk { what: Selector },
    /// Magical Hats: the picked Spells/Traps ("deck") become 0/0
    /// face-down monsters (destroyed at the end of the Battle Phase), the
    /// picked monster ("monster") is Set, and the three are shuffled among
    /// their zones.
    MagicalHats,
    /// This monster can attack once more this Battle Phase (and its
    /// once-per-turn effects count as used: Black Luster Soldier).
    AttackAgain,
    /// The monsters can't attack this turn (Chaos Sorcerer, Burst Stream of
    /// Destruction).
    NoAttackThisTurn { what: Selector },
    /// The monsters gain ATK equal to their current DEF until the end of
    /// the turn (Wild Nature's Release).
    GainDefAsAtk { what: Selector },
    /// The player whose activation this card answered can't activate cards
    /// with that name for the rest of the Duel (Cursed Seal of the
    /// Forbidden Spell).
    SealName,
    /// The user can't Summon monsters for the rest of the turn (they can
    /// still Set: Stray Lambs).
    NoSummonThisTurn,
    /// Each card: a monster that can be Special Summoned is, in face-up
    /// Attack Position; anything else goes to the GY (A Hero Emerges).
    SummonElseGrave { what: Selector },
    /// Both players' LP become 0: the Duel is a draw (Self-Destruct Button).
    BothLpZero,
    /// A Ritual Summon like `ritual_summon`, but the tributes' Levels must
    /// add up exactly to the Ritual Monster's (Earth Chant).
    RitualSummonExact,
    /// Remove `count` Spell Counters from among the cards (from the first
    /// ones first), or all of them. A card that dies without counters
    /// (`spell_counter`'s `destroy_at_zero`) is destroyed once emptied.
    RemoveCounters {
        what: Selector,
        #[serde(default)]
        count: Option<u32>,
        /// Remove 1 for each this much ATK of the effect's first target
        /// (rounded up, at least 1: Blast Magician).
        #[serde(default)]
        per_target_atk: Option<i32>,
    },
    /// Special Summon monster cards that are Equip Cards (a Union's own
    /// "unequip"), from the Spell & Trap Zone they are in; for a monster,
    /// the Union equipping it.
    SummonEquip {
        what: Selector,
        #[serde(default)]
        position: SummonPosition,
    },
    /// Roll `count` dice; a later `pick` with `rolled_level` takes a monster
    /// whose Level is one of the results (Roulette Barrel).
    RollDice {
        #[serde(default = "one_u32")]
        count: u32,
    },
    /// The monsters' original ATK is halved for as long as they stay
    /// (Adhesion Trap Hole), or with `until_end` until the end of the turn
    /// (Shrink).
    HalveBaseAtk {
        what: Selector,
        #[serde(default)]
        until_end: bool,
    },
    /// The first two chosen monsters switch their original ATK until the
    /// end of the turn (Amazoness Spellcaster).
    SwapBaseAtk,
    /// The monsters must attack this turn, if able (Amazoness Archers).
    MustAttack { what: Selector },
    /// Once this turn, the user's Fusion Summon of a monster matching
    /// `fusion` can also use monsters in their GY as materials, and then
    /// banishes all its materials (Cybernetic Fusion Support).
    FusionBanishThisTurn { fusion: CardFilter },
    /// The monsters inflict piercing battle damage this turn (Exarion
    /// Universe).
    PiercingUntilEnd { what: Selector },
    /// This turn, the monsters can't be targeted by monster effects and
    /// can't be destroyed by card effects (Amazoness Scouts).
    ShieldUntilEnd { what: Selector },
    /// That player's monsters inflict piercing battle damage this turn
    /// (Meteorain).
    PiercingThisTurn {
        #[serde(default = "you")]
        to: Controller,
    },
    /// The cards picked as `first` and `second` are compared: the one with
    /// the lower Level (non-monsters: 0) goes to the GY and its owner takes
    /// `damage` (Ante).
    CompareLevels { first: String, second: String, damage: i32 },
    /// The monsters go back to the hand (a Fusion Monster to the Extra
    /// Deck) in this turn's End Phase.
    ReturnAtEnd { what: Selector },
    /// The monsters can't attack directly while they stay on the field.
    NoDirectAttack { what: Selector },
    /// The first monster can attack each of the opponent's monsters once
    /// this turn (not directly); the user's other monsters can't attack
    /// (Diffusion Wave-Motion).
    AttackAll { what: Selector },
    /// It becomes the End Phase of this turn (Neko Mane King).
    SkipToEndPhase,
    /// The first card (a Spell in a GY) is placed on the user's field and
    /// its activation's effect is applied as theirs (Double Spell); it then
    /// goes to its owner's GY unless it stays on the field.
    UseSpell { what: Selector },
    /// The user's face-down Defense Position monsters are shuffled among
    /// their zones (Wandering Mummy).
    ShuffleSetMonsters,
    /// Both players roll a die (again on a tie): the lower roller takes 500
    /// times the other's roll, or 6000 if the other rolled a 6 (Dice Jar).
    DiceDuel,
    /// Neither player can destroy Set Spells/Traps until the end of the
    /// opponent's next turn (Timidity).
    ProtectSetCards,
    /// The user's monsters can't be destroyed by the effect of the link
    /// this one answered (White Hole against Dark Hole).
    SpareMonsters,
    /// The first selected card is shown to both players: `then` runs if it
    /// is what declaration `decision` called (its kind, the option's index:
    /// 0 Monster, 1 Spell, 2 Trap; with `name`, the declared card name),
    /// otherwise `else`. The card is the pick named "called".
    Call {
        what: Selector,
        #[serde(default)]
        decision: usize,
        #[serde(default)]
        name: bool,
        #[serde(default)]
        then: Vec<Operation>,
        #[serde(default, rename = "else")]
        otherwise: Vec<Operation>,
    },
    /// The players exchange their Life Points (Reversal Quiz).
    SwapLp,
    /// Roll a die (again on a 6): the monster in the opponent's Main Monster
    /// Zone of that number (1-5, counting from the user's right) is
    /// destroyed (Needle Wall).
    DieDestroyZone,
    /// Turn counts move forward by one turn: lasting cards count an End
    /// Phase, cards banished for a while a Standby Phase (Pyro Clock of
    /// Destiny).
    AdvanceTurnCount,
    /// The user's hand size limit becomes `size` for the rest of the Duel
    /// (Hieroglyph Lithograph).
    HandLimit { size: usize },
    /// The player takes no damage from the opponent's cards and effects for
    /// the rest of the turn (Hallowed Life Barrier).
    NoDamageThisTurn {
        #[serde(default = "you")]
        to: Controller,
    },
    /// The player's attacks this turn are direct attacks, whatever they
    /// target (Absolute End).
    AttacksDirectThisTurn {
        #[serde(default = "opp")]
        of: Controller,
    },
    /// The cards the last chain link drew are shown and sent to the GY as
    /// they are drawn (Muko).
    DrawsToGrave,
    /// Until the end of the turn, the effects of monsters in Defense
    /// Position are negated (Gorgon's Eye).
    NegateDefenseUntilEnd,
    /// For the rest of the turn, no monster with one of these ids can
    /// attack, on either field, whenever it arrives (Inferno Fire Blast).
    /// The monsters can't be Tributed this turn (Mind Control).
    NoTributeThisTurn { what: Selector },
    NoAttackThisTurnNamed { ids: Vec<CardId> },
    /// That player's Deck is shuffled (Card Shuffle).
    ShuffleDeckOf { of: Controller },
    /// Excavate the user's Deck from the top until a card matching the
    /// filter: it is added to the hand (Magical Merchant) or, with `summon`,
    /// Special Summoned (with `unless_declared`, unless its Level is that
    /// declaration's number: then it goes too: Reasoning). The other
    /// excavated cards go to the GY.
    ExcavateUntil {
        filter: CardFilter,
        #[serde(default)]
        summon: bool,
        #[serde(default)]
        unless_declared: Option<usize>,
    },
    /// The damage the link this card answered would inflict to the user is
    /// inflicted to the opponent instead (`reflect`), or not at all (Barrel
    /// Behind the Door, Trap of Board Eraser).
    ChangeDamage {
        #[serde(default)]
        reflect: bool,
    },
    /// That player can't Normal Summon, Set or Special Summon monsters in
    /// their next turn (Non Aggression Area).
    NoSummonNextTurn { to: Controller },
    /// That player can't Normal Summon or Flip Summon (they can still Set)
    /// for the rest of this turn, or with `next_turn` in their next turn
    /// (Tour of Doom).
    NoNormalOrFlipSummon {
        to: Controller,
        #[serde(default)]
        next_turn: bool,
    },
    /// The monsters become this Type until the end of the turn (D. Tribe).
    SetRaceUntilEnd { what: Selector, race: String },
    /// The user can't Normal Summon or Set for the rest of the turn (Lava
    /// Golem).
    UseNormalSummon,
    /// This card counts one more (Dark Snake Syndrome's damage doubles).
    CountUp,
    /// Monsters matching the filter (seen from the user) can't be destroyed
    /// by battle this turn (Charm of Shabti).
    BattleSafeUntilEnd {
        filter: CardFilter,
        /// Nor by card effects (Aegis of the Ocean Dragon Lord).
        #[serde(default)]
        effect: bool,
    },
    /// The user skips this Draw Phase's normal draw (Freed the Matchless
    /// General).
    SkipDraw,
    /// The user (with `of`, those players) sends this many cards from the
    /// top of their Deck to the GY (Goblin Zombie, Rogue sigil Hot Deck: the
    /// opponent).
    Mill {
        count: Amount,
        #[serde(default = "you")]
        of: Controller,
    },
    /// The turn player sends this many cards from the top of their Deck to
    /// the GY (Sands of Time).
    MillTurnPlayer { count: Amount },
    /// The user loses this many LP: not damage, not a cost (Poison of the
    /// Old Man's tails).
    LoseLp { amount: Amount },
    /// Jester's Coin's toss: its holder's monsters gain (heads) or lose 300
    /// ATK/DEF until it is tossed again.
    Jester { heads: bool },
    /// The monsters can attack once more this turn (Gray Wing); with
    /// `again`, as many more times as they have attacked (Combination
    /// Attack). Like EFFECT_EXTRA_ATTACK, extra attacks don't add up: the
    /// largest counts.
    ExtraAttackThisTurn {
        what: Selector,
        #[serde(default)]
        again: bool,
    },
    /// The user's opponent can't attack monsters matching the filter
    /// (relative to the user) this turn (A Feint Plan).
    ProtectFromAttacks { filter: CardFilter },
    /// The cards survive their next destruction (a Magic Reflector
    /// counter).
    DestroyShield { what: Selector },
    /// Both Decks are turned upside down (Convulsion of Nature).
    ReverseDecks,
    /// That player loses the Duel.
    Lose {
        #[serde(default = "you")]
        who: Controller,
    },
    /// The Duel ends in a draw.
    DrawDuel,
    /// `attacker` battles `target` at once, as in damage calculation, but
    /// no one takes battle damage (Last Turn); with `damage`, the losing
    /// side's controller takes it as in battle, even when one player
    /// controls both (Roulette Spider's 4).
    Battle {
        attacker: Selector,
        target: Selector,
        #[serde(default)]
        damage: bool,
    },
    /// The two monsters switch control (Creature Swap); with
    /// `lock_position`, neither can change its battle position this turn.
    ExchangeControl {
        what: Selector,
        with: Selector,
        #[serde(default)]
        lock_position: bool,
    },
    /// This turn, when one of the monsters inflicts battle damage on the
    /// user's opponent, `then` runs for the user (The Secret of the
    /// Bandit).
    OnBattleDamage { what: Selector, then: Vec<Operation> },
    /// The current attack on a monster becomes a direct attack (Astral
    /// Barrier).
    DirectAttackNow,
    /// The player takes no damage from card effects for the rest of the
    /// turn (Pikeru's Circle of Enchantment).
    NoEffectDamageThisTurn {
        #[serde(default = "you")]
        to: Controller,
    },
    /// The monsters can't declare an attack during their controller's next
    /// `turns` turns (Harpie Lady 3).
    NoAttackTurns { what: Selector, turns: u32 },
    /// This monster's Attribute becomes the one given to declaration
    /// `declared` while it stays face-up (Homunculus the Alchemic Being).
    ChangeAttribute { declared: usize },
    /// Marks an effect that becomes the activation effect of the Normal
    /// Spell it answers (choices, declarations, operations), from its
    /// activation on (Serial Spell).
    CopyAnswered,
    /// The monsters gain ATK equal to the current ATK of the (first) card
    /// `of` selects, for a while (Covering Fire: the Damage Step).
    BoostByAtk {
        what: Selector,
        of: Selector,
        #[serde(default)]
        lasts: Duration,
    },
    /// The chosen cards can't be activated while this card stays face-up
    /// (Xing Zhen Hu; with the `lock_targets` static).
    LockTargets,
    /// The effects of that player's Trap Cards on the field are negated for
    /// the rest of the turn (Triangle Ecstasy Spark).
    NegateTrapsUntilEnd {
        #[serde(default = "opp")]
        of: Controller,
        /// Their Spell Cards too (Judgment of the Pharaoh).
        #[serde(default)]
        spells: bool,
    },
    /// The monsters' effects are negated while they stay on the field
    /// (Rescue Cat).
    NegateEffects { what: Selector },
    /// The battle damage the user's monster in the current battle inflicts
    /// on the opponent is doubled (Cross Counter).
    DoubleBattleDamageNow,
    /// That player can't declare an attack for the rest of the turn
    /// (Threatening Roar).
    NoAttacksThisTurn {
        #[serde(default = "opp")]
        to: Controller,
    },
    /// That player can't draw during their next Draw Phase (Penalty Game!).
    NoDrawNextDrawPhase {
        #[serde(default = "opp")]
        to: Controller,
    },
    /// Until the end of `to`'s `turns`th turn from now (this one counts if
    /// it is theirs), the cards they draw are shown to the user and those
    /// matching the filter destroyed (Deck Devastation Virus).
    DestroyDraws {
        #[serde(default = "opp")]
        to: Controller,
        turns: u32,
        filter: CardFilter,
    },
    // The Lost Millennium to Duelist Pack 2 (2005-2006, see `engine::tlm`).
    /// The monsters' original ATK and DEF become these for as long as they
    /// stay on the field (Megarock Dragon, Sand Moth).
    SetBaseStats { what: Selector, atk: Amount, def: Amount },
    /// The ATK and DEF the monsters gained for good (`lasts: forever`
    /// boosts) are lost (Satellite Cannon).
    ResetBoosts { what: Selector },
    /// This Trap Card is Special Summoned from its zone as a Normal Monster
    /// with these stats; it is still a Trap Card (Embodiment of Apophis).
    TrapMonster {
        atk: i32,
        def: i32,
        level: u8,
        race: String,
        attribute: String,
        /// In Defense Position (Metal Reflect Slime, Zoma the Spirit).
        #[serde(default)]
        defense: bool,
        /// It can't attack (Metal Reflect Slime).
        #[serde(default)]
        no_attack: bool,
        /// Its Type and Attribute are the ones declared, a Type then an
        /// Attribute (`race`/`attribute` left empty: Swamp Mirrorer).
        #[serde(default)]
        declared: bool,
    },
    /// Each player's LP become half the combined LP of both players
    /// (Yu-Jo Friendship).
    AverageLp,
    /// Each player (`to`) swaps the cards in their GY with the cards in
    /// their Deck, then shuffles it (Exchange of the Spirit).
    SwapDeckAndGrave {
        #[serde(default)]
        to: Controller,
    },
    /// That player can't Normal Summon, Set, Flip Summon or Special Summon
    /// for the rest of the turn (Judgment of the Pharaoh).
    NoMonstersThisTurn {
        #[serde(default = "opp")]
        to: Controller,
    },
    // Hobby League 5 to Crossroads of Chaos (2007-2008).
    /// The monsters can't attack for as long as they stay on the field
    /// (Silent Doom).
    NoAttackForGood { what: Selector },
    /// The monsters' Levels go up by `by` while they stay face-up on the
    /// field (Ancient Dragon).
    LevelUp { what: Selector, by: i32 },
    /// Every monster on the field goes back to its owner's control (Owner's
    /// Seal).
    ReturnToOwners,
    /// The first card `what` selects (The Mask of Remnants, from the Deck)
    /// goes face-up to the user's Spell & Trap Zone as an Equip Card,
    /// equipped to the first monster `to` selects, and the user takes
    /// control of that monster while it stays equipped (Masked Beast Des
    /// Gardius).
    EquipTaking { what: Selector, to: Selector },
    /// The monsters can't be destroyed by card effects until the end of the
    /// user's next Standby Phase (Rogue sigil Seal of the Sun).
    EffectProofUntilStandby { what: Selector },
    /// The monsters are marked by the sigil using this effect, for the
    /// `trigger_killed_marked` condition (Rogue sigil Apex Predator).
    Mark { what: Selector },
    /// The monsters use the effect a Rogue sigil gives them, for this turn
    /// (the `sigil_unused` filter: Maelstrom's "WATER monsters you control
    /// gain this effect").
    UseSigilEffect { what: Selector },
    /// The monsters (in a hand) count `by` Levels lower until the end of
    /// the turn, for their Tribute Summons too (Waning Star).
    HandLevelDown { what: Selector, by: u8 },
    /// The monsters (in a hand) are this Level until the end of the turn
    /// (Level Conversion Lab).
    HandLevelBecomes { what: Selector, level: u8 },
    /// A new copy of each card (by name, from outside the Duel) is added to
    /// the user's hand (Echo Glass).
    AddCopyToHand { what: Selector },
    /// The monsters are unaffected by the effects of other cards for a
    /// while; their own and Rogue sigils' still apply (Blue-Eyes Radiance).
    UnaffectedFor {
        what: Selector,
        #[serde(default)]
        lasts: Duration,
    },
    /// Inflict `base` damage to the opponent, `step` more for each earlier
    /// strike of the user's that took LP from them this Duel, plus the
    /// damage `absorb_first_effect_damage` stopped since the last strike
    /// (Rogue sigil Doomsday Clock).
    ClockStrike { base: i32, step: i32 },
    /// Special Summon a copy of the first card `what` selects (its printed
    /// card, a Token's too), from outside the Duel, to the user's field in
    /// Attack Position, ignoring its Summoning conditions: not properly
    /// Summoned (Rogue sigil Copycat Mirror).
    SummonCopy { what: Selector },
    /// The monsters inflict piercing battle damage (`piercing`) or can't be
    /// destroyed by battle (`battle_proof`) while they stay on the field
    /// (Rogue sigil Pure Chaos).
    Grant {
        what: Selector,
        #[serde(default)]
        piercing: bool,
        #[serde(default)]
        battle_proof: bool,
    },
    /// Tribute Summon the monster in the hand chosen first (as its user's
    /// Normal Summon for the turn), banishing the other chosen cards
    /// (monsters in the GY, as many as it needs Tributes) as the Tributes
    /// (Rogue sigil Spiritual Retribution).
    BanishTributeSummon,
    /// Until the end of the turn, the monsters are also treated as the
    /// Fusion Materials the (first) Fusion Monster `of` selects names: the
    /// first monster as its first material, and so on (Rogue sigil Tainted
    /// Goddess Blessing).
    TreatAsMaterials { what: Selector, of: Selector },
    /// Until the end of the turn, the monsters' names and original ATK/DEF
    /// become those of the (first) card `of` selects (Rogue sigil Mimicry).
    ///
    /// With `level`, `race` or `attribute` they take its current Level,
    /// Type or Attribute too, and the original ATK/DEF it has where it is
    /// (Scapegoat Pasture); with `forever` this lasts while they stay
    /// face-up, not to the end of the turn (Perfect Adaptation).
    CopyNameAndStats {
        what: Selector,
        of: Selector,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        level: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        race: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        attribute: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        forever: bool,
    },
    // From 2009 on (Storm of Ragnarok to Alliance Insight, see `engine::tlm`).
    /// Runs `then` if the coins the effect this one follows tossed showed
    /// at least `min` heads (`Trigger::CoinsResolved`: Proton Blast).
    IfHeads {
        min: u32,
        #[serde(default)]
        then: Vec<Operation>,
    },
    /// The Continuous Traps (in a GY or banished) are Special Summoned as
    /// Normal Monsters with these stats that aren't Trap Cards, each named
    /// as the card using the effect, even face-down (Tiki Peace).
    TrapAsNormal {
        what: Selector,
        atk: i32,
        def: i32,
        level: u8,
        race: String,
        attribute: String,
    },
    /// The operations for each kind of card the Counter Trap that set off
    /// this `counter_negated` effect negated, in this order: a Spell Card,
    /// a Trap Card, a monster effect (Van'Dalgyon the Dark Dragon Lord).
    PerNegatedKind {
        #[serde(default)]
        spell: Vec<Operation>,
        #[serde(default)]
        trap: Vec<Operation>,
        #[serde(default)]
        monster: Vec<Operation>,
    },
    /// The first card (a Normal Trap in the user's GY) is banished, then
    /// its activation's effect is applied as this card's: its choices are
    /// made as it resolves (Trap of Darkness).
    UseGraveTrap { what: Selector },
    /// The monsters gain the combined ATK of the face-up monsters `of`
    /// selects, worked out now, for a while (Union Attack: during the
    /// Battle Phase, with `lasts: battle_phase`).
    BoostBySumAtk {
        what: Selector,
        of: Selector,
        #[serde(default)]
        lasts: Duration,
    },
    /// The monsters inflict no battle damage to the user's opponent for the
    /// rest of the turn (Union Attack).
    NoBattleDamageFrom { what: Selector },
    /// The effect of the Spell this card answered is applied to the other
    /// player: "you" and "your opponent" swap as it resolves (Mystical
    /// Refpanel; see the `chain_last_targets_player` condition).
    ReflectPlayer,
    /// The user can't Special Summon for the rest of the turn (Card of
    /// Demise).
    NoSpecialSummonThisTurn,
}

/// The position a monster is Special Summoned in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummonPosition {
    #[default]
    Attack,
    Defense,
    FaceDown,
}

/// Which way a halved number is rounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rounding {
    Down,
    Up,
}

/// What a die roll (`roll_die`) does for some results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DieCase {
    pub on: Vec<u8>,
    #[serde(default)]
    pub then: Vec<Operation>,
}

/// The most coins one toss can use (ygopro-core's `MAX_COIN_COUNT`).
pub const MAX_COIN_COUNT: u32 = 20;

/// One outcome of `Operation::CoinCount`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoinCase {
    pub heads: u32,
    #[serde(default)]
    pub then: Vec<Operation>,
}

/// Whether the operations (or any branch of them) call a coin toss.
pub fn calls_coin(ops: &[Operation]) -> bool {
    ops.iter().any(|op| match op {
        Operation::Coin { call, then, otherwise, .. } => *call || calls_coin(then) || calls_coin(otherwise),
        Operation::IfDone { then, otherwise } => calls_coin(then) || calls_coin(otherwise),
        Operation::If { then, otherwise, .. } | Operation::Chance { then, otherwise, .. } => {
            calls_coin(then) || calls_coin(otherwise)
        }
        Operation::Call { then, otherwise, .. } => calls_coin(then) || calls_coin(otherwise),
        _ => false,
    })
}

/// Whether the operations (or any branch of them) keep the Spell/Trap
/// that resolves them on the field: it equips, ties or binds itself to a
/// card, or guards the chain (Fake Trap).
pub fn keeps_card(ops: &[Operation]) -> bool {
    ops.iter().any(|op| match op {
        Operation::Equip { .. } | Operation::TieMonster { .. } | Operation::Bind | Operation::ProtectTraps => true,
        Operation::Coin { then, otherwise, .. }
        | Operation::IfDone { then, otherwise }
        | Operation::If { then, otherwise, .. }
        | Operation::Chance { then, otherwise, .. }
        | Operation::Call { then, otherwise, .. } => keeps_card(then) || keeps_card(otherwise),
        _ => false,
    })
}

fn one_i32() -> i32 {
    1
}

fn one_u32() -> u32 {
    1
}

/// Something a face-up card keeps doing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "static", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum Static {
    /// Monsters of `controller` (those matching `filter`) can't attack.
    NoAttack {
        #[serde(default)]
        controller: Controller,
        #[serde(default)]
        filter: Option<Box<CardFilter>>,
    },
    /// Monsters matching the filter can't change their battle positions.
    NoPositionChange { filter: Box<CardFilter> },
    /// This monster (with `equipped`: the monster this card equips)
    /// inflicts piercing battle damage.
    Piercing {
        #[serde(default)]
        equipped: bool,
    },
    /// This monster can attack twice each Battle Phase (Hayabusa Knight);
    /// with `needs`, only while it matches a card (Tyrant Dragon).
    ExtraAttack {
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
    },
    /// This monster can't be targeted for attacks while a card matches
    /// `needs` (its controller can still be attacked directly).
    CannotBeAttacked {
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
    },
    /// This monster is unaffected by Spell effects while a card matches
    /// `needs`.
    UnaffectedBySpells {
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
    },
    /// Equip Cards equipped to this monster are destroyed.
    DestroyEquips,
    /// Face-up monsters matching the filter become this Type
    /// (`declared_race`: the declared one).
    SetRace {
        #[serde(default)]
        filter: Box<CardFilter>,
        #[serde(default)]
        race: Option<String>,
        #[serde(default)]
        declared_race: Option<usize>,
    },
    /// Spell/Trap Cards matching the filter have their effects negated on
    /// the field (and, with `no_activate`, can't be activated).
    Negate {
        filter: Box<CardFilter>,
        #[serde(default)]
        no_activate: bool,
    },
    /// Cards with these names (or the declared one) can't be activated,
    /// Summoned or Set from the hand.
    Prohibit {
        #[serde(default)]
        ids: Vec<CardId>,
        #[serde(default)]
        declared_name: Option<usize>,
    },
    /// Monsters can't be Set: a Set is a Normal Summon in face-up Defense
    /// Position, and face-down Special Summons are face-up Defense.
    NoSet,
    /// `controller`'s hand is revealed (with `turn_player_only`, only the
    /// turn player's).
    RevealHand {
        #[serde(default)]
        controller: Controller,
        #[serde(default)]
        turn_player_only: bool,
    },
    /// Monsters matching the filter Normal or Flip Summoned this turn are
    /// destroyed in the End Phase.
    EndPhaseDestroy { filter: Box<CardFilter> },
    /// The opponent's monsters that attack have their ATK halved while
    /// this card stays face-up.
    HalveAttackers,
    /// This monster's ATK/DEF become those of the monster equipped to it.
    CopyEquippedStats,
    /// If this monster would be destroyed by battle, the monster equipped
    /// to it is destroyed instead.
    EquipSubstitute,
    /// The Main Monster Zones declared for this card can't be used.
    LockZones,
    /// When this card leaves the field, the monster it is attached to is
    /// destroyed (Call of the Haunted, Premature Burial).
    BindsMonster,
    /// Face-up monsters matching the filter go to `to` position and can't
    /// change it.
    LockPosition { filter: Box<CardFilter>, to: BattlePosition },
    /// Face-up monsters matching `filter` (or only this card, with
    /// `this`) gain ATK/DEF: once, or for each card matching `per`; only
    /// while a card matches `needs`; plus `grows` more for each Standby
    /// Phase counted (at most `grow_max`); with `after_flip`, only once this
    /// card has been flipped face-up.
    Boost {
        #[serde(default)]
        filter: Box<CardFilter>,
        #[serde(default)]
        this: bool,
        #[serde(default)]
        atk: i32,
        #[serde(default)]
        def: i32,
        #[serde(default)]
        per: Option<Box<CardFilter>>,
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
        #[serde(default)]
        grows: i32,
        #[serde(default)]
        grow_max: u32,
        #[serde(default)]
        after_flip: bool,
        /// Only during the Battle Phase of these players' turns.
        #[serde(default)]
        battle_phase: Option<Controller>,
        /// `atk`/`def` for each Spell Counter on the card (Breaker the
        /// Magical Warrior).
        #[serde(default)]
        per_counter: bool,
    },
    /// This monster can attack directly.
    DirectAttack,
    /// Monsters matching the filter can attack directly (Reckless Spear).
    DirectAttackFor { filter: Box<CardFilter> },
    /// Its controller takes `pct`% of all damage, battle and effect,
    /// rounded down (Hollow Chalice: 150).
    DamageTakenPct { pct: u32 },
    /// Its controller can't gain LP (Zombie's Bargain).
    NoLpGain,
    /// LP its controller gains are halved, rounded down (Rogue sigil
    /// Undying Legion).
    HalveLpGain,
    /// Battle damage the `of` player(s) take is `pct`% (Duelist's Wager:
    /// 150 to both; Defense Proficiency: 50 to both). With Hollow Chalice
    /// they multiply, rounded down once.
    BattleDamagePct { pct: u32, of: Controller },
    /// Effect damage its controller takes is `pct`% (Defense Proficiency).
    EffectDamageTakenPct { pct: u32 },
    /// Battle damage the opponent would take is halved and dealt as effect
    /// damage instead, which no LP-gain reversal turns around; no battle
    /// damage changes apply to it (Scorching Strikes).
    BattleDamageToBurn,
    /// Both players: effect damage and LP costs give LP instead, and LP
    /// gained by an effect is taken as damage (Reversed Remedy).
    ReversedRemedy,
    /// Each monster its controller destroys by battle gains them 500 LP;
    /// each of theirs destroyed by battle loses them LP equal to its ATK
    /// (Vampiric Contact; a loss, not damage).
    VampiricContact,
    /// Each monster of the opponent's its controller destroys by a card
    /// effect deals the opponent half its ATK (Anime Rule #2).
    EffectKillBurn,
    /// Monsters matching the filter can't attack directly (Anime Rule #2).
    NoDirectAttackFor { filter: Box<CardFilter> },
    /// Each time its controller gains LP, their face-up monsters gain ATK
    /// and DEF equal to half; each time they lose LP (damage or a cost),
    /// they lose half (Heartstrings).
    Heartstrings,
    /// The monsters matching the filter have these statics as their own
    /// (Rogue sigils: Barbarian's Rage's MustAttack).
    Grant { filter: Box<CardFilter>, statics: Vec<Static> },
    /// This monster can make 1 more attack each Battle Phase than it
    /// otherwise could (Berserker's Pact, granted).
    BonusAttack,
    /// Its controller must conduct their Battle Phase, if able: no End
    /// Phase from Main Phase 1 while a monster could attack (Berserker's
    /// Pact).
    MustBattle,
    /// Its controller can't Set monsters (Berserker's Pact).
    NoMonsterSet,
    /// Its controller's Special Summons are in face-up Attack Position
    /// (Berserker's Pact).
    AttackSummonsOnly,
    /// This face-up Defense Position monster can attack, using its DEF for
    /// damage calculation (Shield Bash, granted), or with `use_atk` its ATK
    /// (Total Defense Shogun).
    DefenseAttack {
        #[serde(default)]
        use_atk: bool,
    },
    /// Each player's first and last Main Monster Zone and Spell & Trap Zone
    /// can't be used (Narrow Gate).
    NarrowGate,
    /// Its controller's Set Spells can be activated in either player's
    /// turn and in chains (not the turn they were Set); their Spells can't
    /// be activated unless Set first (Spell Sanctuary).
    SpellSanctuary,
    /// Its controller can Normal Summon or Set 1 more monster each turn
    /// (Conscription Drum).
    ExtraNormalSummon,
    /// Its controller's monsters can't attack the turn they are Normal
    /// Summoned (Conscription Drum).
    NoAttackNormalSummonTurn,
    /// Its controller pays `lp` LP to activate each Spell Card (Trapbound
    /// Idol).
    SpellLpCost { lp: i32 },
    /// Its controller's face-up monsters have their effects negated, and
    /// their monsters' activated effects are negated wherever they are
    /// (Iron Silence).
    SilenceOwnMonsters,
    /// Its controller can't Tribute Summon or Tribute Set (Fusion Fever).
    NoTributeSummon,
    /// Its controller Normal Summons or Sets Level 5 or higher monsters
    /// without Tributing (Anime Rule #3).
    NoTributesNeeded,
    /// The first die its controller rolls each turn gives them its result
    /// x100 LP and their face-up monsters lose that much ATK until the end
    /// of the turn (Graceful & Skull Dice).
    GracefulDice,
    /// Its controller draws this many more for the normal draw (Starving
    /// Library).
    ExtraDraw { count: usize },
    /// Nothing goes from its controller's Deck to their hand except by
    /// drawing (Mulligan's Offer).
    NoDeckToHand,
    /// These statics are in force while every condition holds (seen from
    /// the card's controller; conditions mustn't look at ATK, DEF or Types).
    While { cond: Vec<Condition>, statics: Vec<Static> },
    /// This monster gains ATK/DEF equal to how many more LP its controller
    /// has than the opponent (The Agent of Force - Mars).
    LpDiffBoost,
    /// Battle damage from this monster's battles is doubled: when it attacks
    /// directly (`direct`), or that the attacker's controller takes when it
    /// is attacked (Piranha Army, Stone Statue of the Aztecs).
    DoubleBattleDamage {
        #[serde(default)]
        direct: bool,
        /// Instead: the attacker's controller takes double battle damage
        /// when it attacks a monster matching this, seen from this card's
        /// controller (Canyon).
        #[serde(default)]
        defender: Option<Box<CardFilter>>,
    },
    /// A player takes no battle damage from battles involving a monster
    /// they control that matches the filter (The Sanctuary in the Sky; no
    /// filter: this monster, Dark Flare Knight).
    NoBattleDamageWith {
        #[serde(default)]
        filter: Option<Box<CardFilter>>,
    },
    /// Monsters that battled this one while it was in face-up Attack
    /// Position can't attack or change position while it stays so.
    PinsBattled,
    /// When this monster attacks one matching `vs`, that monster is
    /// destroyed before damage calculation (Disc Fighter).
    DestroyBeforeDamage { vs: Box<CardFilter> },
    /// These players can't draw except in the Draw Phase (Protector of the
    /// Sanctuary).
    NoDrawOutsideDrawPhase { controller: Controller },
    /// Monsters destroyed by battle are shuffled into the Deck instead of
    /// going to the GY (Grave Protector).
    BattleDestroyedToDeck,
    /// From the hand or field, this card can substitute for 1 Fusion
    /// Material named on a Fusion Monster (King of the Swamp).
    FusionSubstitute,
    /// Effects that activate in a GY or target a card in a GY are negated
    /// (The End of Anubis).
    NegateGraveEffects,
    /// The monster this card is equipped to doesn't negate its
    /// controller's Traps (Amplifier).
    ExemptOwnTraps,
    /// Its controller pays no LP to activate Spell Cards (Spell Economics).
    NoSpellLpCost,
    /// Monsters flipped face-up while this card is face-up can't change
    /// their battle positions while it stays (Judgment of the Desert).
    LockFlipped,
    /// This monster counts as 2 Tributes for the Tribute Summon of a
    /// monster matching the filter (Double Coston).
    DoubleTribute { filter: Box<CardFilter> },
    /// This monster's controller pays LP to attack with it.
    AttackCost {
        #[serde(default)]
        lp: i32,
        /// It can't declare an attack unless its controller has another
        /// monster to Tribute (Insect Queen; its `attack_declared` effect
        /// Tributes it).
        #[serde(default)]
        tribute: bool,
    },
    /// Spells must be Set before they are activated, and can't be activated
    /// until their controller's next turn after Setting them (Anti-Spell
    /// Fragrance).
    SpellsMustBeSet,
    /// When this monster attacks one matching `vs`, it gains ATK for the
    /// damage calculation.
    BattleBoost {
        vs: Box<CardFilter>,
        atk: i32,
        /// Also while it is attacked (damage calculation only).
        #[serde(default)]
        defending: bool,
        /// On an Equip Card: for the monster it equips, attacking or
        /// attacked (Buster Rancher).
        #[serde(default)]
        equipped: bool,
        /// DEF it gains too, in Defense Position while attacked (Cipher
        /// Soldier; with `defending`).
        #[serde(default)]
        def: i32,
        /// With `equipped`: attacking, it gains half the attack target's
        /// ATK on top of `atk` (Metalmorph).
        #[serde(default)]
        half_foe_atk: bool,
        /// With `defending`: its DEF is halved, in Defense Position while
        /// attacked (Dark Artist, by a LIGHT monster).
        #[serde(default)]
        halve_def: bool,
    },
    /// The monster this card is equipped to can't attack (if it matches
    /// `only`).
    EquippedNoAttack {
        #[serde(default)]
        only: Option<Box<CardFilter>>,
    },
    /// The opponent's monsters can only attack the monster this card is
    /// equipped to.
    MustAttackThis,
    /// Neither player can Tribute.
    NoTribute,
    /// Monsters can't be Summoned by these players (Normal, Flip or
    /// Special; Setting is allowed): only Special Summons with
    /// `special_only`; never the cards in `except`.
    NoSummon {
        controller: Controller,
        #[serde(default)]
        special_only: bool,
        #[serde(default)]
        except: Vec<CardId>,
    },
    /// There is no hand size limit.
    NoHandLimit,
    /// Its controller takes no battle damage from the opponent's attacks.
    NoBattleDamage,
    /// This card is destroyed while no card matches the filter.
    NeedsCard { filter: Box<CardFilter> },
    /// This monster can't attack directly.
    NoDirectAttack,
    /// When the opponent resolves a card effect that targets a monster
    /// matching `filter` (default: this card) under this card's
    /// controller's control, they roll a die: on one of `rolls` the effect
    /// is negated and that card destroyed (the Archfiends).
    TargetDieNegate {
        rolls: Vec<u8>,
        #[serde(default)]
        filter: Option<Box<CardFilter>>,
    },
    /// Effects of Spell/Trap Cards (`spells_only`: Spells) that target this
    /// face-up monster (`equipped`: the monster this card is equipped to)
    /// are negated and those cards destroyed: only the opponent's with
    /// `opponent` (Gora Turtle of Illusion, Rod of Silence - Kay'est).
    ShieldFromTargeting {
        #[serde(default)]
        equipped: bool,
        #[serde(default)]
        spells_only: bool,
        #[serde(default)]
        opponent: bool,
    },
    /// The battle damage this monster inflicts is halved (Shadowknight
    /// Archfiend).
    HalfBattleDamage,
    /// The battle damage the monster this card is equipped to inflicts
    /// becomes `amount` (Rod of the Mind's Eye).
    EquippedBattleDamage { amount: i32 },
    /// When the monster this card is equipped to inflicts battle damage, its
    /// controller gains that much LP (Cestus of Dagla).
    EquippedDrain,
    /// The monster this card is equipped to can attack directly
    /// (Opti-Camouflage Armor, Shooting Star Bow - Ceal).
    EquippedDirectAttack,
    /// The monster this card is equipped to can attack twice each Battle
    /// Phase.
    EquippedExtraAttack,
    /// The effects of monsters this one (with `equipped`: the monster this
    /// card is equipped to) destroys by battle are negated: their effects
    /// in the GY don't start (Guardian Baou, Terrorking Archfiend).
    NegateBattleVictims {
        #[serde(default)]
        equipped: bool,
    },
    /// Cards matching `filter` (default: this card) can't be destroyed: by
    /// battle (with a monster matching `vs`, or with the same ATK), or by
    /// card effects (only Spells/Traps', only the opponent's, only those
    /// that don't target it).
    Indestructible {
        #[serde(default)]
        filter: Option<Box<CardFilter>>,
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        vs: Option<Box<CardFilter>>,
        #[serde(default)]
        same_atk: bool,
        #[serde(default)]
        effect: bool,
        #[serde(default)]
        spell_trap: bool,
        #[serde(default)]
        opponent: bool,
        #[serde(default)]
        untargeted: bool,
    },
    /// During damage calculation this monster gains the original ATK of
    /// the monster it battles (Mirage Knight).
    GainOpponentBaseAtk,
    /// This monster can attack each of the opponent's monsters once each
    /// Battle Phase (Berserk Dragon).
    AttackAll,
    /// Control of this monster can't switch (Blindly Loyal Goblin, Mataza
    /// the Zapper).
    NoControlChange,
    /// Control of this monster can't switch while a card `needs` matches is
    /// on the field (Element Valkyrie with a WATER monster). Checked only
    /// when control would switch: a `While` would be read on every look at
    /// the statics.
    NoControlChangeWhile { needs: Box<CardFilter> },
    /// The effects of all face-up monsters on the field are negated (Skill
    /// Drain).
    NegateMonsterEffects,
    /// Effects can't be activated by discarding cards as a cost (Goblin of
    /// Greed).
    NoDiscardCost,
    /// Face-up monsters matching the filter are unaffected by other Spell
    /// effects (Non-Spellcasting Area); with `opponent`, only by the
    /// opponent's (Dust Barrier).
    SpellImmune {
        filter: Box<CardFilter>,
        #[serde(default)]
        opponent: bool,
    },
    /// While this monster card is equipped to a monster (a Union), that
    /// monster is unaffected by Spell effects (Metallizing Parasite -
    /// Lunatite).
    UnionSpellImmunity,
    /// This monster's ATK becomes the total original ATK of the monsters
    /// Tributed for its Tribute Summon (with `double`: twice the highest:
    /// Maju Garzett, Great Maju Garzett).
    AtkFromTributes {
        #[serde(default)]
        double: bool,
    },
    /// This monster can't be Tributed for a Tribute Summon (Ojama Token).
    NotTributeSummon,
    /// When this monster is destroyed, its controller takes `amount`
    /// damage (Ojama Token).
    DestroyDamage { amount: i32 },
    /// Flip monsters' effects are negated.
    NegateFlipEffects,
    /// A monster matching the filter that is Flip Summoned is destroyed at
    /// once, before its effects could activate (Goblin Fan).
    DestroyFlipSummoned { filter: Box<CardFilter> },
    /// Equip Cards' effects are negated.
    NegateEquips,
    /// Only 1 monster can attack each Battle Phase.
    OneAttackPerBattlePhase,
    /// Monsters can't attack the turn they are Summoned.
    NoAttackOnSummonTurn,
    /// These players can't banish cards from either GY.
    NoBanishFromGrave { controller: Controller },
    /// When the cards bound to this one (`place_in_order`) leave the field,
    /// this card and all of them go to the GY.
    KeepsGroup,
    /// Monsters of `controller` cost their controller `lp` LP and the top
    /// `mill` cards of their Deck to attack with (Toll, Gravekeeper's
    /// Servant).
    AttackTax {
        controller: Controller,
        #[serde(default)]
        lp: i32,
        #[serde(default)]
        mill: usize,
    },
    /// This monster can't attack in the turn it was Special Summoned (Toons).
    NoAttackSummonTurn,
    /// Toon: it can attack directly unless the opponent controls a face-up
    /// Toon monster; then it can only attack face-up Toon monsters.
    ToonAttack,
    /// This monster is destroyed when a face-up card of its controller's
    /// with one of these ids is destroyed on the field (Toon World).
    DiesWith { ids: Vec<CardId> },
    /// Cards sent to the GY are banished instead (Banisher of the Light).
    BanishInsteadOfGrave,
    /// Face-up monsters with the same name are destroyed, the newest ones
    /// (Kotodama).
    UniqueNames,
    /// Each player pays `lp` per copy to summon, Set or activate cards from
    /// their hand (Chain Energy).
    HandCost { lp: i32 },
    /// While a monster card is equipped to it, battle damage its controller
    /// takes from its battles is also dealt to the opponent (Relinquished).
    ReflectBattleDamage,
    /// Neither player can target cards matching the filter with card effects
    /// (Lord of D.: Dragon monsters on the field). Picks named "cost" are
    /// not targets. With `by`, only those players can't (Metalsilver Armor:
    /// the opponent). With `spell_trap`, only Spell/Trap effects can't
    /// (Rogue sigil Invincible).
    NoTarget {
        filter: Box<CardFilter>,
        #[serde(default)]
        by: Controller,
        #[serde(default)]
        spell_trap: bool,
    },
    /// This monster must attack if able (Berserk Gorilla).
    MustAttack,
    /// This monster is destroyed while in face-up Defense Position
    /// (Berserk Gorilla).
    DestroyedInDefense,
    /// This monster can attack directly while a card matches `needs` (if
    /// set) and no card matches any of `unless` (Drillago, Black Tyranno,
    /// Amphibious Bugroth MK-3, Rocket Jumper).
    DirectAttackWhile {
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
        #[serde(default)]
        unless: Vec<CardFilter>,
    },
    /// The opponent can't attack monsters matching the filter (Prickle
    /// Fairy: face-up Insects, itself included with `include_self`; Vilepawn
    /// Archfiend: the other Archfiends).
    Unattackable { filter: Box<CardFilter> },
    /// Monsters matching the filter inflict piercing battle damage (Enraged
    /// Battle Ox).
    PiercingFor { filter: Box<CardFilter> },
    /// Neither player can conduct their Battle Phase while no card matches
    /// `needs` (D.D. Borderline: a Spell in your GY).
    NoBattlePhaseUnless { needs: Box<CardFilter> },
    /// Face-up monsters matching the filter become this Attribute
    /// (`declared_attribute`: the declared one; DNA Transplant).
    SetAttribute {
        #[serde(default)]
        filter: Box<CardFilter>,
        #[serde(default)]
        attribute: Option<String>,
        #[serde(default)]
        declared_attribute: Option<usize>,
    },
    /// If this face-up monster would leave the field, it is banished
    /// instead (Dark Magician of Chaos).
    BanishWhenLeaving,
    /// Each player can have at most `max` cards on the field: they can't
    /// Summon, Set or activate cards from the hand past it (Spatial
    /// Collapse).
    FieldLimit { max: usize },
    /// `controller`'s cards matching the filter can't be activated (Invader
    /// of Darkness: the opponent's Quick-Play Spells).
    CantActivate { controller: Controller, filter: Box<CardFilter> },
    /// This card can hold Spell Counters (at most `max`); with
    /// `from_spells`, it gets one each time a Spell Card's activation
    /// resolves; with `destroy_at_zero`, it is destroyed when its last one
    /// is removed (Pitch-Black Power Stone).
    SpellCounter {
        #[serde(default)]
        max: Option<u32>,
        #[serde(default)]
        from_spells: bool,
        #[serde(default)]
        destroy_at_zero: bool,
    },
    /// This monster can't attack in the turn it was Normal, Flip or Special
    /// Summoned (Armor Exe).
    NoAttackWhenSummoned,
    /// A Union: if the monster it equips would be destroyed by battle (or,
    /// with `effects`, by a card effect), this card is destroyed instead.
    DestroyInstead {
        #[serde(default)]
        effects: bool,
    },
    /// While its controller has a monster, the opponent can't have more
    /// monsters than they do (Kaiser Colosseum).
    MonsterCap,
    /// Its controller chooses the targets of the opponent's attacks on
    /// monsters (Patrician of Darkness, EFFECT_PATRICIAN_OF_DARKNESS).
    ChoosesAttackTargets,
    /// At the end of the Damage Step, the opponent's attacker is destroyed
    /// if its ATK is less than the DEF of the Defense Position monster it
    /// battled (Continuous Destruction Punch).
    DestroyWeakerAttackers,
    /// Each player can control face-up monsters of only 1 Type: the others
    /// are sent to the GY, and other Types can't be Summoned face-up
    /// (Rivalry of Warlords).
    OneRace,
    /// Its controller's monsters can't be destroyed by a battle with a
    /// monster of equal ATK (Kishido Spirit).
    SurviveTies,
    /// During the opponent's turn, the original ATK of the monster that
    /// attacks this one is `atk` in the Damage Step (Cat's Ear Tribe).
    BattlerBaseAtk { atk: i32 },
    /// This monster can attack only while every condition holds (Ultimate
    /// Obedient Fiend).
    AttackOnlyIf { cond: Vec<Condition> },
    /// Its controller takes no battle damage from battles involving this
    /// monster; with `redirect`, the opponent takes it instead (Amazoness
    /// Fighter, Amazoness Swords Woman).
    NoOwnBattleDamage {
        #[serde(default)]
        redirect: bool,
    },
    /// When this card leaves the field, the monster it equips is banished
    /// (Big Bang Shot).
    BanishesEquipped,
    /// Monsters are controlled by their owners (Remove Brainwashing).
    ReturnControl,
    /// This card counts its controller's Standby Phases (Wave-Motion
    /// Cannon).
    CountsStandbys,
    /// This monster's original ATK/DEF become these while no card matches
    /// the filter (Arsenal Bug without another Insect).
    StatsWithout { atk: i32, def: i32, filter: Box<CardFilter> },
    /// While no Field Spell is face-up, the field counts as this Field Spell
    /// for cards that look for it, without its own effects (Maiden of the
    /// Aqua: "Umi").
    TreatAsField { id: CardId },
    /// This monster can't be destroyed by battle.
    BattleIndestructible,
    /// After a card effect that targeted this face-up monster resolves, it
    /// is destroyed (Spirit Reaper).
    DiesWhenTargeted,
    /// The battle damage this monster inflicts is effect damage instead
    /// (Gravekeeper's Vassal).
    BattleDamageAsEffect,
    /// The activation of a Spell/Trap Card that targets this monster is
    /// negated and the card destroyed, once this monster has destroyed
    /// `kills_min` monsters by battle (Great Dezard, Fushioh Richie).
    NegateTargetingSpellTraps {
        #[serde(default)]
        kills_min: u32,
    },
    /// Its controller can control only 1 face-up monster of this name
    /// (SetUniqueOnField: Gravekeeper's Chief, Amazoness Tiger). Another can
    /// be Set but not Summoned face-up; one flipped face-up by an effect is
    /// destroyed.
    UniqueOnField,
    /// Cards in a GY can't be moved (or have their Types or Attributes
    /// changed) by card effects (Necrovalley).
    GraveLock,
    /// The GY of this card's controller is unaffected by `grave_lock`
    /// (Gravekeeper's Chief).
    IgnoreGraveLock,
    /// Each player can Normal Summon or Set only `count` more monsters
    /// while this card stays face-up (Narrow Pass).
    SummonLimit { count: u32 },
    /// A marker read wherever the card is (on a `passive` effect): this
    /// card can't be Special Summoned (only from these zones, if any: Dark
    /// Dust Spirit, Helpoemer).
    CannotBeSpecialSummoned {
        #[serde(default)]
        from: Vec<Zone>,
    },
    /// A marker read wherever the card is (on a `passive` effect): this card
    /// can be Special Summoned only by its own summoning procedure or by the
    /// effect of one of these cards ("cannot be Special Summoned by other
    /// ways": Dark Magician Knight, by Knight's Title).
    OnlySummonedBy {
        #[serde(default)]
        ids: Vec<CardId>,
    },
    /// When this monster attacks a face-down Defense Position monster, its
    /// ATK becomes `atk` during damage calculation (8-Claws Scorpion).
    AtkVsFaceDown { atk: i32 },
    /// At the start of the Damage Step, if this monster attacks a face-down
    /// Defense Position monster, that monster is destroyed (Sasuke Samurai).
    DestroysFaceDownTarget,
    /// An effect of a card of `kind` that targets this card is negated as
    /// it resolves (EVENT_CHAIN_SOLVING), and (with `destroy`) that card
    /// destroyed: Spells (Freed the Matchless General), Traps (Tyrant
    /// Dragon), monsters targeting `only` this card (Chaos Command
    /// Magician).
    NegateTargeting {
        kind: CardKind,
        #[serde(default)]
        only: bool,
        #[serde(default)]
        destroy: bool,
        /// The monsters it shields, seen from its controller, instead of
        /// itself (Frontier Wiseman: the Warriors they control).
        #[serde(default)]
        protects: Option<Box<CardFilter>>,
        /// Only the opponent's effects (Silent Swordsman LV3).
        #[serde(default)]
        opponent: bool,
        /// Only once while this card stays face-up (Rare Metalmorph).
        #[serde(default)]
        once: bool,
    },
    /// The effects of monsters (matching `victim`) destroyed by battle with
    /// a monster matching `killer` (default: this card) are negated, while
    /// `needs` matches a card (Dark Ruler Ha Des, Twin-Headed Wolf, Ultimate
    /// Obedient Fiend).
    NegateBattleKills {
        #[serde(default)]
        killer: Option<Box<CardFilter>>,
        #[serde(default)]
        victim: Option<Box<CardFilter>>,
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
    },
    /// Monsters this card destroys by battle are banished (Lesser Fiend,
    /// D.D. Crazy Beast).
    BanishBattleKills,
    /// Monsters this card destroys by battle go to the bottom of their
    /// owner's Deck instead of the GY (Amazoness Trainee).
    BattleKillsToDeckBottom,
    /// Battle damage this card inflicts on the opponent is halved (Susa
    /// Soldier).
    HalveBattleDamage,
    /// This card is destroyed while `needs` matches a card (Thunder Nyan
    /// Nyan, Heart of the Clear Water).
    /// With `unless`: while nothing matches (Archfiend General without
    /// Pandemonium).
    DestroyedIf {
        needs: Box<CardFilter>,
        #[serde(default)]
        unless: bool,
    },
    /// The monster this card is equipped to can't be destroyed by battle
    /// (`battle`) or by card effects that target it (`targeting`).
    EquippedIndestructible {
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        targeting: bool,
    },
    /// This card can't be destroyed by card effects (Fusion Sword Murasame
    /// Blade).
    NoEffectDestruction,
    /// An effect that would make that player gain Life Points inflicts the
    /// same damage instead (Bad Reaction to Simochi).
    ReverseRecover { controller: Controller },
    /// This card's name is also treated as this card's (A Legendary Ocean
    /// is "Umi").
    TreatedAs { id: CardId },
    /// The Levels of monsters matching the filter in the hand and on the
    /// field change by `by` (A Legendary Ocean).
    LevelChange { filter: Box<CardFilter>, by: i32 },
    /// The opponent can't attack monsters matching the filter (other than
    /// this card: Marauding Captain, Amazoness Tiger). They still stop
    /// direct attacks.
    ProtectFromAttack { filter: Box<CardFilter> },
    /// Read from the card in the hand: it can't be Normal Summoned while
    /// `needs` matches a card (Cave Dragon).
    NoNormalSummonIf { needs: Box<CardFilter> },
    /// Spirit monsters don't return to the hand (Spiritual Energy Settle
    /// Machine).
    SpiritsStay,
    /// Once per turn, a coin toss of its controller that went wrong is
    /// tossed again (Second Coin Toss).
    RedoCoin,
    /// This monster's ATK and DEF are those of the monster it is bound to,
    /// and it is destroyed when that monster leaves (Gradius' Option).
    CopyTargetStats,
    /// This card gains ATK while attacking directly (Super Robolady).
    DirectAttackBoost { atk: i32 },
    /// An "LV" monster's text lists these monsters: Level Up! summons one
    /// of them when this card is sent. Read wherever the card is.
    LevelsUpTo { ids: Vec<CardId> },
    /// Read from the card in the hand: it can't be Normal Summoned, but can
    /// be Set (Mystic Swordsman LV4).
    NoNormalSummon,
    /// The hand size limit of `of` becomes `size` (Enervating Mist).
    HandLimit {
        size: usize,
        #[serde(default = "opp")]
        of: Controller,
    },
    /// Each time a player draws cards with a card effect, they take
    /// `damage` for each in the End Phase (Greed).
    DrawPenalty { damage: i32 },
    /// When this monster is Normal Summoned, no Trap Cards can be activated
    /// in response, until that chain ends (Eagle Eye).
    NoTrapsOnNormalSummon,
    /// Read from the card in the hand: it can be Normal Summoned or Set
    /// without Tributing, its original ATK and DEF then halved (Fusilier
    /// Dragon, the Dual-Mode Beast).
    NoTributeHalved,
    /// When the monster this card is equipped to attacks a face-down Defense
    /// Position monster, it gains `atk` during damage calculation (Ballista
    /// of Rampart Smashing).
    EquippedVsFaceDown { atk: i32 },
    /// The cards `lock_targets` chose for this card can't be activated
    /// while it stays face-up (Xing Zhen Hu).
    LockTargets,
    /// This monster can attack once more each Battle Phase for each Equip
    /// Card equipped to it (Armed Samurai - Ben Kei).
    ExtraAttackPerEquip,
    /// Read from the card in the hand: it can also be Normal Summoned or
    /// Set with `tributes` Tributes, its original ATK then `base_atk`
    /// (Behemoth the King of All Animals).
    ReducedTributes { tributes: usize, base_atk: i32 },
    /// When this face-up card leaves the field, unless its effects are
    /// negated, the face-up monsters with the highest ATK on the field are
    /// destroyed (Pole Position).
    DestroyTopAtkOnLeaving,
    /// When this card is destroyed, the monster it equips is banished
    /// (Re-Fusion, Fulfillment of the Contract).
    BanishesEquippedIfDestroyed,
    // Hobby League 5 to Crossroads of Chaos (2007-2008, see `engine::tlm`).
    /// Read from the card in the hand: it is Normal Summoned or Set only
    /// with this many Tributes (the Wicked Gods), each matching `filter` if
    /// given (Victory Dragon: 3 Dragons).
    TributesRequired {
        count: usize,
        #[serde(default)]
        filter: Option<Box<CardFilter>>,
    },
    /// Its original ATK and DEF are each `each` for every card matching
    /// `per` (The Wicked Eraser).
    StatsPer { per: Box<CardFilter>, each: i32 },
    /// Its original ATK and DEF are each `by` more than the highest ATK
    /// among the other face-up monsters, except those with this static
    /// (The Wicked Avatar).
    AboveTopAtk { by: i32 },
    /// The ATK and DEF of every other monster on the field are halved (The
    /// Wicked Dreadroot).
    HalveOthers,
    /// Its controller can't Special Summon Fusion Monsters (The Seal of
    /// Orichalcos: none from the Extra Deck).
    NoExtraDeckSummons,
    /// Its controller can activate Trap Cards the turn they were Set
    /// (Temple of the Kings).
    TrapsTheTurnSet,
    /// While this Trap Card is a monster, the opponent's monsters its
    /// controller's other Trap Monsters battle are destroyed after the
    /// battle (Tiki Curse).
    TrapMonstersDestroyFoes,
    /// Once per Chain, when a monster effect that tosses one coin resolves,
    /// its controller calls that toss too; a right call draws them 1 card
    /// right after it resolves (Lucky Chance).
    CallsMonsterCoins,
    /// Read from the card in its owner's GY: when an effect of theirs
    /// tosses 2 or more coins, it is banished and every result is heads
    /// (Proton Blast).
    AllHeadsFromGrave,
    /// Read from the card in the hand: it can be Normal Summoned (not Set)
    /// without Tributing while it is the only card in its owner's hand
    /// (Swift Gaia the Fierce Knight).
    NoTributeIfAlone,
    /// During either Main Phase, the turn player can Normal Summon or Set a
    /// monster that needs Tributes without Tributing, paying `each` LP for
    /// each Tribute it needs, at most `max` (`Action::LpSummon`; it is their
    /// Normal Summon or Set for the turn, not a Tribute Summon: Mausoleum
    /// of the Emperor).
    LpForTributes { each: i32, max: i32 },
    /// Effect damage its controller takes is `amount` less, at least 0
    /// (Rogue sigil Life Shield); with `reflect`, the opponent takes what it
    /// took off (Retribution Ward).
    ReduceEffectDamage {
        amount: i32,
        #[serde(default)]
        reflect: bool,
    },
    /// Once per turn, the first effect damage its controller would take from
    /// a card is 0; sigils' damage doesn't count (Rogue sigil Fire
    /// Extinguisher).
    NegateFirstEffectDamage,
    /// Once per duel, if its controller's LP would reach 0 they become `lp`
    /// instead (Rogue sigil Phoenix Feather).
    SurviveAt { lp: i32 },
    /// Monsters matching `filter` gain again whatever raises their ATK/DEF,
    /// once per copy (Rogue sigil Token Resonance).
    DoubleGains { filter: Box<CardFilter> },
    /// What face-up Field Spells its controller controls add to a monster's
    /// ATK/DEF (either side's monster) is added again, once per copy;
    /// losses aren't (Rogue sigil Field Amplifier).
    DoubleFieldGains,
    /// The ATK/DEF of monsters matching `filter` can't be lowered (Rogue
    /// sigil Almighty).
    NoStatLoss { filter: Box<CardFilter> },
    /// What lowers the ATK/DEF of monsters matching `filter` is halved
    /// (rounded in their favour), however many copies there are (Rogue
    /// sigil Stand Tall).
    HalveStatLoss { filter: Box<CardFilter> },
    /// The original ATK and DEF of every monster on the field are switched,
    /// however many copies there are (Rogue sigil Sword and Shield).
    SwapBaseStats,
    /// The original ATK and DEF of the monsters `controller` controls are
    /// switched (Shadow Duel curse Reversed Might, amplified).
    SwapBaseStatsOf { controller: Controller },
    /// Damage the `of` player(s) take is multiplied by `num`/`den`: battle
    /// damage (`battle`), effect damage (`effect`). They multiply together,
    /// rounded down once, after every other change to that damage (Shadow
    /// Duel curses Dulled Edge, Open Wound, Fireproof Vest).
    DamageScale {
        num: u32,
        den: u32,
        of: Controller,
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        effect: bool,
    },
    /// Its controller pays `lp` LP to activate each Spell Card (`spell`),
    /// Trap Card (`trap`) or monster effect (`monster`), and can't activate
    /// one without the LP (Shadow Duel curses Spell, Trap and Monster
    /// Jammer).
    ActivationLpCost {
        lp: i32,
        #[serde(default)]
        spell: bool,
        #[serde(default)]
        trap: bool,
        #[serde(default)]
        monster: bool,
    },
    /// Effect damage to the `to` player(s) is gained as LP instead, and LP
    /// they would gain by an effect are taken as damage, when it is the
    /// `by` player(s)' doing. LP costs are left alone; with Reversed Remedy
    /// the two cancel out (Shadow Duel curse Effect Reverser).
    ReverseEffects {
        #[serde(default)]
        to: Controller,
        #[serde(default)]
        by: Controller,
    },
    /// Its controller's Tribute Summons and Tribute Sets need `count` more
    /// Tributes (those that need none are left alone) (Shadow Duel curse
    /// Tribute Payment).
    ExtraTributes { count: usize },
    /// Nothing goes to its controller's hand by an effect except from the
    /// field (Shadow Duel curse Ashen Droll, amplified).
    NoAddToHand,
    /// Its controller draws only their normal draw, 1 card, whatever would
    /// add to it: no draws by effects (Shadow Duel curse Ashen Droll,
    /// amplified).
    OnlyNormalDraw,
    /// LP its controller gains by an effect are multiplied by `num`/`den`,
    /// rounded down (Shadow Duel curse Withered Hope: not LP from effect
    /// damage turned around).
    RecoverScale { num: u32, den: u32 },
    /// Its controller can't activate the effects of these cards that
    /// Special Summon, and their Special Summons that can only be in Defense
    /// Position don't happen (Shadow Duel curse Shield Breaker, amplified).
    DefenseSummonBan { ids: Vec<CardId> },
    /// Monsters matching `filter` are also each Type a face-up Field Spell
    /// raises the ATK/DEF of, for every effect (Rogue sigil Cold Blood).
    FieldSpellTypes { filter: Box<CardFilter> },
    /// Battle damage the opponent of its controller takes is `percent` per
    /// cent (rounded down); with `with`, only from battles involving a
    /// monster its controller controls that matches (Rogue sigils Battle
    /// Proficiency, Bedrock).
    ScaleOpponentBattleDamage {
        percent: i32,
        #[serde(default)]
        with: Option<Box<CardFilter>>,
    },
    /// Effect damage its controller's cards and effects inflict on the
    /// opponent is `percent` per cent (rounded down; Rogue sigil Burn
    /// Proficiency).
    ScaleEffectDamage { percent: i32 },
    /// Each time its controller's cards or effects inflict effect damage on
    /// the opponent, they take `amount` more (which doesn't set this off
    /// again; Rogue sigil Damage Echo).
    EchoEffectDamage { amount: i32 },
    /// Once per turn (only in the opponent's turns, with `opponents_turn`),
    /// the first battle damage its controller would take is 0 (Rogue sigil
    /// Straw Doll).
    NegateFirstBattleDamage {
        #[serde(default)]
        opponents_turn: bool,
    },
    /// While its controller controls 2 or more monsters, their face-up
    /// monster with the lowest ATK (the highest, with `highest`; a tie: the
    /// first zone) can't be chosen as an attack target (Rogue sigils Protect
    /// the Weak, Sacrifice the Weak).
    GuardByAtk {
        #[serde(default)]
        highest: bool,
    },
    /// Monsters matching the filter (seen from its controller) can't change
    /// control (Rogue sigil Loyalty: the monsters they control and own).
    NoControlChangeFor { filter: Box<CardFilter> },
    /// Once per Duel (once per turn with `per_turn`), when the opponent's
    /// card or effect (of any kind) that targets a monster matching
    /// `protects` (seen from its controller) resolves, it is negated, with
    /// `destroy` that card destroyed, then the targeted monsters it
    /// protects gain `atk` ATK (Rogue sigils Boss Monster, Overwhelming
    /// Power).
    NegateTargetingOnce {
        protects: Box<CardFilter>,
        #[serde(default)]
        destroy: bool,
        #[serde(default)]
        per_turn: bool,
        #[serde(default)]
        atk: i32,
    },
    /// When its controller pays LP for a card matching the filter (an
    /// effect's cost or an attack's), they gain `percent` per cent of it
    /// back, rounded down (Rogue sigil Demonic Pact).
    RefundLpCost { filter: Box<CardFilter>, percent: i32 },
    /// Once per turn, after its controller tosses a coin or rolls a die
    /// for an effect, they may toss or roll again; the new result counts
    /// (Rogue sigil Let's Go Gambling).
    RetryToss,
    /// Monsters its controller controls matching `filter` can make a second
    /// attack during each Battle Phase (Rogue sigil Pure Chaos).
    ExtraAttackFor { filter: Box<CardFilter> },
    /// Once per turn, after its controller's Normal Summon or Set, they can
    /// Normal Summon 1 monster matching `filter` (not Set it; EDOPro's
    /// EFFECT_EXTRA_SUMMON_COUNT: Rogue sigil Pure Chaos).
    ExtraNormalSummonOf { filter: Box<CardFilter> },
    /// Once per turn, its controller can Normal Summon (not Set) 1 monster
    /// matching `filter` without Tributing (Rogue sigil Court Audience).
    NoTributeOnceFor { filter: Box<CardFilter> },
    /// Once per turn, when the effect of a monster matching `source` would
    /// add 1 monster matching `filter` (not itself) to its controller's
    /// hand, it is Special Summoned in face-up Attack Position instead, if
    /// it can be (Rogue sigil Gadget Call).
    SummonInsteadOfAdd { source: Box<CardFilter>, filter: Box<CardFilter> },
    /// Once per turn, the first time 1 or more of its controller's monsters
    /// matching the filter would be destroyed (by battle with `battle`, by
    /// card effects with `effect`), they are not destroyed (Rogue sigils
    /// Gaia Plate, Harpie Lady Sisters' Nest).
    SurviveDestructionOnce {
        filter: Box<CardFilter>,
        #[serde(default)]
        battle: bool,
        #[serde(default)]
        effect: bool,
    },
    /// Its controller's monsters matching the filter can attack the turn
    /// they are Special Summoned, whatever their own rules say (Rogue sigil
    /// Toon Kingdom).
    SummonTurnAttack { filter: Box<CardFilter> },
    /// Face-up monsters matching the filter are unaffected by monster
    /// effects; with `opponent`, only by the opponent's (Rogue sigil Level
    /// Up Chain).
    UnaffectedByMonsterEffects {
        filter: Box<CardFilter>,
        #[serde(default)]
        opponent: bool,
    },
    /// Monsters matching the filter (in the hand or on the field) are this
    /// Level, while `needs` matches a card (Rogue sigil Shadow of Anubis).
    LevelBecomes {
        filter: Box<CardFilter>,
        level: u8,
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
    },
    /// Face-up monsters matching the filter are unaffected by Spell and
    /// Trap Cards other than `except`, while `needs` matches a card (Rogue
    /// sigil Blessing of Mars). Lasting changes from cards whose name isn't
    /// known (an Equip Spell's ATK) don't reach them either.
    UnaffectedBySpellTraps {
        filter: Box<CardFilter>,
        #[serde(default)]
        needs: Option<Box<CardFilter>>,
        #[serde(default)]
        except: Vec<CardId>,
        /// Only the opponent's Spells and Traps (Agents of Heaven).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        opponent: bool,
    },
    /// When a monster matching the filter attacks an opponent's monster,
    /// that monster's ATK becomes 0 at the start of the Damage Step, until
    /// the end of the turn (Rogue sigil Jin Trio).
    ZeroTargetAtk { filter: Box<CardFilter> },
    /// Its controller's monsters of Level `level_min` or higher need `by`
    /// fewer Tributes for a Tribute Summon or Set (Rogue sigil Tribute
    /// Free).
    FewerTributes { level_min: u8, by: u8 },
    /// Once per Duel, its controller can Tribute Spells/Traps they control
    /// for a Tribute Summon or Set, in place of monsters (Rogue sigil
    /// Illusionary Tribute).
    SpellTrapTributes,
    /// Its controller's Ritual Summons can also use monsters in their GY as
    /// material, which are banished (Rogue sigil Corpse Ritual).
    RitualGraveMaterial,
    /// The Ritual Spells its controller activates can Ritual Summon from
    /// the Deck too (Rogue sigil Ritual Archive).
    RitualFromDeck,
    /// Activated effects of cards matching the filter are negated as they
    /// resolve, wherever the card is (with `negate` for the ones on the
    /// field: Rogue sigils Traps No More, Spells No More). Sigils' own
    /// effects aren't.
    NegateActivated { filter: Box<CardFilter> },
    /// Once per Duel, the opponent's first activation of a card or effect
    /// that can be negated is negated (a Spell/Trap Card's goes to the GY;
    /// Rogue sigil Solemn Relic).
    NegateFirstActivation,
    /// When its controller Normal Summons a monster, no Trap Cards can be
    /// activated in response, until that chain ends (Rogue sigil Tactical
    /// Espionage; Eagle Eye's `no_traps_on_normal_summon` for every
    /// monster).
    NoTrapsOnNormalSummons,
    /// Its controller can Normal Summon monsters in face-up Defense Position
    /// (`Action::SummonDefense`; Rogue sigil Anime Rule #1).
    SummonInDefense,
    /// Its controller's hand size limit is `by` more (Rogue sigil Deep
    /// Pockets).
    HandLimitUp { by: usize },
    /// Every `nth` non-Token card that would be sent to a GY (either
    /// player's, counted from the start of the Duel) is banished instead,
    /// however many copies there are (Rogue sigil The Third Gate).
    BanishEveryNth { nth: u32 },
    /// Once per turn, a monster matching the filter (seen from its
    /// controller) can change its battle position, or be Flip Summoned, in
    /// the turn it was Summoned or Set (Rogue sigil Restless Stone); with
    /// `unlimited`, every one of them can (Living Monolith).
    FreshPositionChange {
        filter: Box<CardFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        unlimited: bool,
    },
    /// Its controller's Spirit monsters don't return to the hand by the rule
    /// in the End Phase (a sigil effect asks which do: Rogue sigil Good
    /// Spirits).
    SpiritsMayStay,
    /// Its controller's opening hand has `by` more cards (Rogue sigil
    /// Millennium Eye).
    OpeningHandUp { by: usize },
    /// Both players' opening hands have `size` cards, whatever else changes
    /// them (Rogue sigil Broke Man's Rulebook).
    OpeningHandSize { size: usize },
    /// Its controller's monsters in the hand, Deck and GY and on the field
    /// have this Attribute instead of their own; with several, each of them
    /// (Rogue sigils Light/Dark/Fire/Water/Wind/Earth Transplant).
    TransplantAttribute { attribute: String },
    /// Its controller's monsters matching the filter, wherever they are,
    /// have every Type and every Attribute, Divine-Beast and DIVINE
    /// included (Rogue sigils Perfect Adaptation, Genetic Override).
    AllTypesAndAttributes { filter: Box<CardFilter> },
    /// `of`'s monsters, wherever they are (Extra Deck and banished
    /// included), become the Type and Attribute its sigil declared as the
    /// Duel started (Rogue sigils Unstable DNA: both players'; Genetic
    /// Override: the opponent's).
    SetTypesEverywhere {
        of: Controller,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        race: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attribute: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        declared_race: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        declared_attribute: Option<usize>,
    },
    /// Any monster can be used as any Fusion Material for its controller's
    /// Fusion Summons of their own Fusion Monsters; the number of materials
    /// is unchanged (Rogue sigil Fusion Gate).
    AnyFusionMaterial,
    /// Its controller's Ritual Monsters are in the Extra Deck, not the Main
    /// Deck, from before the opening hands and at the start of each Draw
    /// Phase; Ritual Spells can summon them from there, banishing monsters
    /// from the hand or GY (and Tributing ones on the field) as material
    /// (Rogue sigil Thousand-Hand Rite).
    RitualsInExtra,
    /// The Ritual Spells its controller activates can Ritual Summon any
    /// Ritual Monster from the hand, Deck or Extra Deck, Tributing nothing
    /// (Rogue sigil Unbound Rite).
    RitualSpellsFree,
    /// As `negate_first_activation`, and for the rest of the Duel the
    /// opponent can't activate cards or effects with the negated card's
    /// name (Rogue sigil Royal Guard).
    NegateFirstActivationLockName,
    /// Its controller's Set Spells can be activated during the opponent's
    /// turn, even the turn they were Set; once per turn, one so activated
    /// that would go to the GY as it resolves returns to the hand instead
    /// (Rogue sigil Spell Ambush).
    SpellAmbush,
    /// Once per turn, the first effect damage its controller would take
    /// (from any card, sigils included) is 0 instead; the amount is added
    /// to the next `clock_strike` (Rogue sigil Doomsday Clock).
    AbsorbFirstEffectDamage,
    /// Its controller chooses the results of their coin tosses and dice
    /// rolls (Rogue sigil Divine Gambler).
    ChooseTosses,
    // From 2009 on (Storm of Ragnarok to Alliance Insight, see `engine::tlm`).
    /// While this Trap Card is a monster, its controller's other Trap
    /// Monsters destroyed by the opponent's card (by battle or card effect)
    /// that would go to their GY are Set in their Spell & Trap Zone instead
    /// (Tiki Soul).
    SetsDestroyedTrapMonsters,
}

/// A lasting card is destroyed after `end_phases` End Phases of `of` (with
/// `standby`, in the `end_phases`th Standby Phase of `of` after its
/// activation: Swords of Concealing Light).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lasts {
    pub end_phases: u32,
    pub of: Controller,
    #[serde(default)]
    pub standby: bool,
}
