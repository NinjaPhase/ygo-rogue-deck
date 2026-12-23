//! What the engine keeps of a card's effects. Every effect is YGOScript:
//! `crate::script::load::shells` makes one [`EffectDecl`] per scripted
//! effect (when it can be used, what it asks), and the VM runs its code
//! (`crate::engine::script`). A card without a script has no effects; the
//! database marks it Unimplemented.

use serde::{Deserialize, Serialize};

/// One scripted effect, as the engine sees it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectDecl {
    pub trigger: Trigger,
    /// `Trigger::MonsterSummoned`: only these summons (`None`: any;
    /// `Some(true)`: Special Summons; `Some(false)`: Normal and Flip).
    pub special_summon: Option<bool>,
    /// `Trigger::Summoned`: the kinds of summon (`op::summon` bits).
    pub summon_kinds: u16,
    /// The card destroys itself after this many End Phases.
    pub lasts: Option<Lasts>,
    /// What it keeps doing while its card is face-up on the field.
    pub continuous: Vec<Continuous>,
    /// A triggered effect its controller may decline ("you can").
    pub optional: bool,
    /// The question asked before an optional effect is used.
    pub ask: Option<String>,
    /// Its activation targets a player (Pot of Greed, Hinotama).
    pub player_target: bool,
    /// It affects 1 player (Mystical Refpanel; rule `affects-one-player`).
    pub one_player: bool,
    /// Where its code is in the card's script.
    pub script: ScriptRef,
    /// A monster's effect activated from the hand (`from: hand;`), not
    /// the field (Cocoon of Evolution).
    pub from_hand: bool,
    /// A summon procedure from the Deck (`summon { from: deck; ... }`:
    /// Metalzoa), used by picking the monster it Tributes.
    pub from_deck: bool,
    /// `during(phase(...))`: only in that step of whose turn.
    pub during: Option<During>,
    /// `limit: once_while_face_up;` (Sanga of the Thunder).
    pub once_while_face_up: bool,
    /// `when(attack_declared($user | $opp))`: an attack by either player's
    /// monster (Attack Guidance Armor).
    pub any_attacker: bool,
    /// `limit: once_per_turn_by_name;`: once a turn for its player, by the
    /// card's name (Sangan).
    pub once_per_turn_by_name: bool,
    /// `limit: once_per_duel_by_name;`: once a duel for its player, by the
    /// card's name (Twin-Headed Behemoth).
    pub once_per_duel_by_name: bool,
    /// `limit: once_per_battle;`: once in each battle, each copy
    /// (Injection Fairy Lily).
    pub once_per_battle: bool,
    /// `limit: once_per_turn;`: once a turn, each copy on the field ("Once
    /// per turn:": Time Wizard).
    pub once_per_turn: bool,
    /// `Trigger::WouldSummon`, `Trigger::MonsterSummoned`,
    /// `Trigger::CardActivated`: whose summon or activation it answers,
    /// from its controller's side.
    pub whose: Controller,
    /// `Trigger::Happened`: what happened (`script::op::event`), by whose
    /// effect (`destroyed(..., by = $opp)`), and from the field only
    /// (`sent_to_graveyard($user, from = field)`).
    pub event: u16,
    /// `Trigger::Event`: the event's third number (`op::event`).
    pub event_kinds: u16,
    /// `limit: once_per_duel;`: a sigil's, each copy its own.
    pub once_per_duel: bool,
    /// `limit: twice_per_turn;`: a sigil's, each copy its own.
    pub twice_per_turn: bool,
    pub event_by: Controller,
    pub from_field: bool,
    /// `from: field;` on a Spell/Trap: the effect of the face-up card, not
    /// its activation (Type Zero Magic Crusher, Ultimate Offering).
    pub field_effect: bool,
    /// `from: graveyard;`: its Standby or End Phase effect works while the
    /// card is in the GY (Darklord Marie).
    pub from_grave: bool,
    /// `from: face_down;` on a monster: it can use this effect while
    /// face-down too (Big Shield Gardna). Without it, only face-up.
    pub face_down_too: bool,
    /// Its resolution has its player Normal Summon or Set a monster
    /// (`normal_summon_or_set`: Ultimate Offering).
    pub summons: bool,
    /// `smart: opponent;`: under Smart Activation (neither FULL CHAIN nor
    /// NO CHAIN held) it is meant for the opponent's cards: it stops its
    /// player at a window only when it can target one of them, and offers
    /// only those targets when it can (Mystical Space Typhoon).
    pub smart_opponent: bool,
    /// `cannot_be_negated: true;`: its activation and effect can't be
    /// negated (Spiritualism).
    pub unnegatable: bool,
    /// `limit: once_per_chain;`: not twice in one chain, each copy (Skull
    /// Lair).
    pub once_per_chain: bool,
    /// `either_player: true;`: the turn player uses it, whoever controls
    /// the card (Fusion Gate).
    pub either_player: bool,
    /// `both_players: true;`: either player uses this face-up card's
    /// effect, whoever controls it (Royal Oppression).
    pub both_players: bool,
    /// `when(drew($opp, normal = true))`: only the normal draw, the card
    /// drawn the event's card (Drop Off).
    pub normal_draw_only: bool,
    /// `maintenance: true;`: a phase effect that applies with no chain
    /// (Spirit's Invitation's upkeep).
    pub maintenance: bool,
    /// `from: extra_deck;`: a summon procedure from the Extra Deck
    /// (XY-Dragon Cannon).
    pub from_extra: bool,
    /// `from: union;`: a Union Monster's effect as an Equip Card.
    pub from_union: bool,
    /// `from: banished;`: a phase effect that works while the card is
    /// banished (D.D. Scout Plane).
    pub from_banished: bool,
    /// `destroyed_to_graveyard(..., by = effect)`: not by battle
    /// (Pandemonium).
    pub not_by_battle: bool,
    /// `damage_step: true;`: in damage calculation's window too.
    pub damage_step_too: bool,
    /// `to_opponent: true;`: the procedure summons to the opponent's field
    /// (Lava Golem).
    pub to_opponent: bool,
    /// `limit: once_per_turn_as_union;`.
    pub once_as_union: bool,
    /// `ignores_graveyard_lock: true;`: Necrovalley doesn't negate it (Rite
    /// of Spirit).
    pub ignores_graveyard_lock: bool,
}

/// `during(phase(<whose>, <step>))`: when an effect can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct During {
    /// Damage calculation (else the Standby Phase).
    pub damage_calculation: bool,
    /// In whose turn, from the effect's controller's side.
    pub whose: Controller,
}

impl EffectDecl {
    /// A `limit:` that a sigil's or curse's effect can have.
    pub fn limited(&self) -> bool {
        self.once_per_turn || self.twice_per_turn || self.once_per_duel || self.once_per_turn_by_name || self.once_per_duel_by_name
    }

    /// Whether this effect equips its card to a monster.
    pub fn is_equip(&self) -> bool {
        self.script.category & crate::script::op::category::EQUIP != 0
    }

    /// Whether the card stays on the field after resolving.
    pub fn is_lasting(&self) -> bool {
        // Trap of Darkness's marker isn't one: it goes to the GY.
        self.continuous.iter().any(|c| *c != Continuous::BorrowsGraveyardTrap) || self.lasts.is_some()
    }

    /// Polymerization: a Fusion Summon, its targets the Fusion Monster and
    /// its materials.
    pub fn is_fusion(&self) -> bool {
        self.script.category & crate::script::op::category::FUSION != 0
    }
}

/// Where a scripted effect's code is: the card's script, its effect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptRef {
    /// Which of the card script's effects.
    pub effect: u16,
    /// What it does, for the AI (`script::op::category`).
    pub category: u16,
}

/// When an effect can be used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Trigger {
    /// A Spell Card's activation (Spell Speed 1).
    #[default]
    Activate,
    /// A Trap Card's activation, or a Quick-Play's (Spell Speed 2).
    Quick,
    /// A monster's ignition effect, in a Main Phase.
    Ignition,
    /// A monster of `whose` was summoned (Trap Hole: the opponent's;
    /// Chain Destruction: either player's).
    MonsterSummoned,
    /// The monster is flipped face-up (FLIP).
    Flip,
    /// A monster attacked this card: after damage calculation (Electric
    /// Lizard). The attacker is the trigger's card.
    Attacked,
    /// Attacked while face-down in Defense Position: at the start of the
    /// Damage Step, before it is flipped (Blast Sphere). The attacker is
    /// the trigger's card.
    AttackedFaceDown,
    /// It destroyed a monster by battle (`destroys_by_battle(this)`:
    /// Zombyra the Dark), as that monster reaches the GY. The destroyed
    /// monster is the trigger's card.
    BattleDestroying,
    /// The monster this card equips destroyed a monster by battle
    /// (`destroys_by_battle(equipped)`: Zombie Tiger), which is the
    /// trigger's card.
    EquippedDestroys,
    /// The monster this card equips inflicted battle damage to its
    /// controller's opponent (`battle_damage(equipped, $opp)`).
    EquippedDamage,
    /// `took_effect_damage(who)` (Dark Room of Nightmare).
    EffectDamage,
    /// Monsters were sent to a GY together (`monsters_sent_to_graveyard`:
    /// Coffin Seller).
    MonstersToGrave,
    /// A face-up monster went from a Monster Zone to a GY, once for those
    /// sent together: a face-up monster's own trigger
    /// (`monsters_left_field`: Gigantic Cephalotus).
    MonstersLeftField,
    /// Another Trap Card that is a monster battled an opponent's monster,
    /// after damage calculation: a face-up monster's own trigger
    /// (`trap_monster_battled`: Tiki Curse). The trigger's card is the
    /// opponent's monster.
    TrapMonsterBattled,
    /// The end of the Damage Step in which this monster was attacked, still
    /// on the field (Des Kangaroo).
    DamageStepEndAttacked,
    /// A Spell Card finished resolving, its activation not negated; used by
    /// the player who activated it (Spirit of the Pot of Greed).
    SpellResolved,
    /// Cards were banished, once for those banished together (Soul
    /// Absorption).
    CardsBanished,
    /// This card was destroyed, from anywhere, and sent to the GY
    /// (Granadora).
    DestroyedToGrave,
    /// This monster was destroyed on the field by a card effect, not by
    /// battle, and sent to the GY (Mecha-Dog Marron).
    DestroyedToGraveByEffect,
    /// A monster of `whose` was destroyed on the field and sent to the GY
    /// (Pandemonium; Desrook Archfiend in the hand).
    MonsterDestroyed,
    /// `counts_spells` put a counter on this card (Tower of Babel).
    SpellCounted,
    /// The end of the Damage Step of this monster's attack, if damage
    /// calculation was performed and it is still on the field
    /// (`damage_step_end(this)`: Spear Dragon).
    DamageStepEnd,
    /// Its controller, the turn player, is about to conduct their normal
    /// draw (Freed the Matchless General): activating it gives the draw up.
    NormalDraw,
    /// Damage calculation of a battle it is in starts
    /// (`damage_calculation(this)`: Cipher Soldier).
    DamageCalcStart,
    /// It was Tributed for its player's Tribute Summon or Set, and is in
    /// the GY; the monster summoned is the trigger's card
    /// (`tributed_for_summon(this)`: Skull Knight #2).
    TributedForSummon,
    /// This card inflicted battle damage to the opponent: after damage
    /// calculation (Masked Sorcerer).
    BattleDamage,
    /// The opponent activated a card or effect: a response to it (Anti
    /// Raigeki). The trigger's card is the one activated.
    OpponentActivates,
    /// As the Standby Phase of `EffectDecl::during`'s player starts (Blast
    /// Juggler).
    Standby,
    /// As the Draw Phase of `EffectDecl::during`'s player starts, before
    /// their normal draw (Cyber Archfiend).
    DrawPhase,
    /// The card's summon procedure from the hand, with no chain (Larvae
    /// Moth).
    Procedure,
    /// A monster's lasting effect: nothing to activate (Mystic Lamp).
    Continuous,
    /// A monster is being summoned (Normal, Flip, or Special by a summon
    /// procedure), not yet successfully: its summon can be negated
    /// (Solemn Judgment, Horn of Heaven). The trigger's card is it.
    WouldSummon,
    /// A Spell or Trap Card was activated (not a monster's effect): a
    /// response to it (Magic Jammer). The trigger's card is it.
    CardActivated,
    /// This card was sent from the field to the GY (Sangan): it activates
    /// there.
    LeftFieldToGrave,
    /// This card was sent from its owner's Deck to the GY by an effect of
    /// the opponent's (Penguin Knight).
    MilledByOpp,
    /// Sent from its owner's hand or Deck to the GY by an effect of the
    /// opponent's (Despair from the Dark).
    HandOrDeckByOpp,
    /// Sent from its owner's hand to the GY by an effect of the opponent's
    /// (Elephant Statue of Blessing, Regenerating Mummy).
    HandByOpp,
    /// Sent from its owner's hand to the GY, by anything (Night Assailant).
    HandToGrave,
    /// An Equip Card of whose was equipped to a monster (Morale Boost).
    EquipCardEquipped,
    /// An Equip Card of whose that was equipped left the field (Morale
    /// Boost).
    EquipCardLeft,
    /// This card was drawn (Parasite Paracide).
    Drawn,
    /// This card was added from the Deck to the hand by a card effect
    /// (Watapon).
    AddedFromDeck,
    /// This card, face-up on the field, was returned to the Deck: it
    /// activates there (Serpentine Princess).
    ReturnedToDeck,
    /// This card, face-up, left the field: its effect applies at once,
    /// with no chain (Spiritual Energy Settle Machine).
    LeftField,
    /// This Equip Card was destroyed by a card effect while equipped: it
    /// activates in the GY (Smoke Grenade of the Thief).
    DestroyedWhileEquipped,
    /// This card was banished, from anywhere: it activates in the banished
    /// zone (Giant Rex).
    BanishedSelf,
    /// The monster this Equip Card equipped, its controller's, was returned
    /// to the hand and this card went to the GY with it: it activates there
    /// (Orb of Yasaka).
    EquippedReturned,
    /// The monster this Equip Card equipped was destroyed by battle and this
    /// card went to the GY with it: it activates there (Necklace of Command).
    EquippedDiedByBattle,
    /// The monster this Equip Card equipped was destroyed, by battle or an
    /// effect, and this card went to the GY with it: it activates there
    /// (Flint).
    EquippedDied,
    /// Face-up, monsters of `whose` (their owner) on the field were
    /// returned to the hand: once each time (Spring of Rebirth).
    MonsterReturned,
    /// `from: registered;`: the effect `register_battle_damage(...)`
    /// activates each time its monster inflicts battle damage on the
    /// user's opponent that turn (The Secret of the Bandit).
    Registered,
    /// Face-up, its controller discarded from the hand (Forced
    /// Requisition, after its activation).
    Discards,
    /// This card was sent to the GY from anywhere (Sword of Deep-Seated):
    /// it activates there.
    SentToGrave,
    /// The opponent's monster declared an attack: a response to it (Mirror
    /// Force). The trigger's card is the attacker.
    OpponentAttack,
    /// After damage calculation, this card battled a monster (D.D.
    /// Warrior). The trigger's card is that monster.
    AfterDamageCalc,
    /// After damage calculation, this card attacked a monster (Zone Eater).
    /// The trigger's card is that monster.
    AfterAttacking,
    /// This card was destroyed by battle and sent to the GY (The Unhappy
    /// Maiden).
    DestroyedByBattle,
    /// This card was destroyed, by battle or by an effect, on the field and
    /// went to the GY (or was banished instead): it activates there
    /// (Chimera the Flying Mythical Beast).
    Destroyed,
    /// A monster was Special Summoned from its controller's GY (`whose`:
    /// whose GY), and not while a chain still had links to resolve: a
    /// face-up card's optional "when" (Card of Safe Return).
    SummonedFromGrave,
    /// `from: granted;`: an effect its card's resolution granted its
    /// player for the rest of the turn (`grant_this_turn()`), used once
    /// from wherever the card is now, with no chain (Last Will).
    Granted,
    /// `from: later;`: an effect its card's resolution schedules with
    /// `at_end_phase(<player>)`: it resolves at the start of that player's
    /// next End Phase, mandatory, with no chain (Sinister Serpent).
    Later,
    /// A face-up Spell/Trap's "when an opponent's monster declares an
    /// attack" (`from: field;`: Fairy Box, Jam Defender), a trigger; the
    /// trigger card is the attacker.
    OpponentAttackFaceUp,
    /// A monster its controller controls inflicted battle damage to the
    /// opponent (Robbin' Goblin, a face-up card). The trigger's card is
    /// that monster.
    AnyBattleDamage,
    /// As the End Phase of `EffectDecl::during`'s player starts (Mushroom
    /// Man #2).
    EndPhase,
    /// At the end of the Battle Phase (`during(phase($user,
    /// battle_phase_end))`: Vampire Baby, Sword Hunter).
    BattleEnd,
    /// As the Battle Phase of `EffectDecl::during`'s player starts: a
    /// sigil's.
    BattleStart,
    /// As the Main Phase 1 of `EffectDecl::during`'s player starts: a
    /// sigil's.
    MainStart,
    /// A sigil's or curse's `when(...)`: `EffectDecl::event` happened to
    /// `EffectDecl::whose`, of `EffectDecl::event_kinds`. Its conditions
    /// were checked as it happened (`engine/sigils.rs`).
    Event,
    /// This card was summoned successfully, by one of the kinds in
    /// `EffectDecl::summon_kinds` (Senju of the Thousand Hands).
    Summoned,
    /// Something just happened that a Set Trap answers once the duel is
    /// open again (`EffectDecl::event`: Numinous Healer's damage,
    /// Michizure's monster sent to the GY). The trigger's card is the
    /// card it happened to, if any.
    Happened,
    /// This card was discarded from the hand to the GY by an effect of a
    /// card the opponent controls (Electric Snake): it activates there.
    Discarded,
    /// Control of this face-up monster went to its owner's opponent
    /// (Ameba); its owner uses the effect.
    ControlChanged,
    /// A player of `EffectDecl::whose` drew, while this card is face-up
    /// (Solemn Wishes).
    Drew,
    /// An Equip Card was equipped to this monster (Gearfried the Iron
    /// Knight). The trigger's card is the Equip Card.
    Equipped,
    /// This monster's battle position changed from Defense to face-up
    /// Attack (Crass Clown).
    ChangedToAttack,
    /// This monster's battle position changed from Attack to face-up
    /// Defense (Dream Clown, Yado Karu).
    ChangedToDefense,
    /// This monster declared an attack (Jirai Gumo).
    Declares,
    /// This monster was turned face-up, by a Flip Summon, an attack (after
    /// damage calculation) or a card effect (Royal Keeper).
    TurnedFaceUp,
    /// It destroyed a monster by battle, wherever that monster went and
    /// even if both were destroyed (Timeater, Mystical Beast of Serket). The
    /// trigger's card is where that monster is now.
    Defeats,
    /// The start of the Damage Step of its attack on a face-down monster,
    /// not flipped yet (Sasuke Samurai, Paladin of White Dragon). The trigger's card is that monster.
    AttacksFaceDown,
    /// The end of the Damage Step of an attack on this monster while it was
    /// face-down, if damage was calculated and it is still on the field
    /// (Giant Axe Mummy). The trigger's card is the attacker.
    DamageStepEndFlipped,
    /// The end of the Damage Step of this monster's battle, if damage was
    /// calculated and the other monster is still on the field, wherever
    /// this one is (Hyper Hammerhead). The trigger's card is the other.
    DamageStepEndBattled,
    /// This monster attacks one in Defense Position: before damage
    /// calculation, after that is flipped (Disc Fighter).
    AttacksDefense,
    /// The start of the Damage Step of its attack on a face-up Defense
    /// Position monster (Ninja Grandmaster Sasuke). The trigger's card is
    /// that monster.
    AttacksFaceUpDefense,
    /// This monster became face-up on the field; applied with no chain
    /// (Ojama King).
    BecomesFaceUp,
    /// Any monster inflicted battle damage to either player (Begone,
    /// Knave!). The trigger's card is the monster.
    AnyPlayerBattleDamage,
    /// This card was destroyed while face-down on the field and sent to the
    /// GY (Statue of the Wicked): it activates there.
    DestroyedWhileSet,
    /// This card was sent from a Monster Zone to the GY (Makyura the
    /// Destructor).
    MonsterZoneToGrave,
    /// After damage calculation, the monster this card equips battled a
    /// monster (Sword of Dragon's Soul). The trigger's card is that
    /// monster.
    EquippedBattled,
}

/// A player, from the effect's user's side.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Controller {
    You,
    Opponent,
    #[default]
    Any,
}

/// A lasting card is destroyed after `end_phases` End Phases of `of`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lasts {
    pub end_phases: u32,
    pub of: Controller,
}

/// A lasting effect of a face-up card (YGOScript `continuous:`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Continuous {
    /// `cannot_attack(who)`: their monsters can't attack.
    CannotAttack { who: Controller },
    /// `boost(race == A | race == B, atk, def)`: every face-up monster of
    /// these Types (on either field) gains (or loses) ATK and DEF.
    Boost { races: Vec<String>, atk: i32, def: i32 },
    /// `lock_position(race == X, attack | defense)`: face-up monsters of
    /// that Type are in that position and can't change it.
    LockPosition { race: String, defense: bool },
    /// `direct_attack(this)`: this monster can attack directly.
    DirectAttack,
    /// `attack_in_defense(this)`: it can attack while in face-up Defense
    /// Position, applying its ATK (Total Defense Shogun).
    AttackInDefense,
    /// `attack_half_target(equipped)` (Metalmorph).
    EquippedAttackHalfTarget,
    /// `boost(attribute == A | attribute == B, atk, def)`: every face-up
    /// monster of these Attributes (on either field) gains (or loses) ATK
    /// and DEF (Hoshiningen).
    BoostAttribute { attributes: Vec<String>, atk: i32, def: i32 },
    /// `boost(this, atk, def, per = <n>)`: this monster gains `atk` and
    /// `def` for each of the number its script's code at `per` counts
    /// (Shadow Ghoul, Muka Muka).
    Gains { atk: i32, def: i32, per: u16 },
    /// `boost(equipped, atk, def, per = <n>)` (an equip card): the monster
    /// it equips gains `atk` and `def` for each of the number its script's
    /// code at `per` counts, `this` being the equip card (Germ Infection).
    EquippedGains { atk: i32, def: i32, per: u16 },
    /// `cannot_attack(equipped)` (an equip card): the monster it equips
    /// can't attack (Paralyzing Potion).
    EquippedCannotAttack,
    /// `only_attacked(equipped)` (an equip card): the opponent's monsters
    /// can attack only the monster it equips (Ring of Magnetism).
    OnlyAttackedEquipped,
    /// `attack_cost(this, lp)`: this monster's controller pays `lp` LP to
    /// declare its attack, and it can't attack without them (Dark Elf).
    AttackCost { lp: i32 },
    /// `attack_tribute(this)`: this monster can't declare an attack unless
    /// its controller Tributes 1 other monster (Panther Warrior).
    AttackTribute,
    /// `cannot_attack(<filter>[, <who>])`: those players' monsters the
    /// predicate (code at `pred` in the card's script) holds for can't
    /// declare an attack (Gravity Bind, Insect Barrier).
    CannotAttackIf { who: Controller, pred: u16 },
    /// `boost(<filter>, atk, def)` with any filter: face-up monsters on the
    /// field it holds for (Chorus of Sanctuary).
    BoostIf { atk: i32, def: i32, pred: u16 },
    /// `boost(<filter>, atk, def, per = <n>)`: as `BoostIf`, each times
    /// the number the code at `per` gives as it is now (Castle of Dark
    /// Illusions: by its counters).
    BoostIfPer { atk: i32, def: i32, pred: u16, per: u16 },
    /// `attack_cost(<who>, lp)`: those players pay `lp` to declare an
    /// attack with any monster (Toll).
    AttackCostAll { who: Controller, lp: i32 },
    /// `attack_cost(<whose>, deck = n)`: their attacks each send the top
    /// `n` cards of their Deck to the GY (Gravekeeper's Servant).
    AttackMill { who: Controller, n: i32 },
    /// `attacks(this, n)`: `n` attacks each Battle Phase (Hayabusa Knight).
    Attacks { n: i32 },
    /// One more attack each Battle Phase for each Equip Card on it
    /// (Armed Samurai - Ben Kei).
    AttacksPerEquip,
    /// `lock_position(equipped)`: the attached monster keeps its battle
    /// position (Spellbinding Circle).
    EquippedLockPosition,
    /// `piercing(this)` (Mad Sword Beast).
    Piercing,
    /// `piercing(equipped)` (Fairy Meteor Crush).
    EquippedPiercing,
    /// `cannot_set()`: monsters can't be Set or turned face-down (Light
    /// of Intervention).
    NoSets,
    /// `banish_instead()`: cards sent to the GY are banished instead
    /// (Banisher of the Light).
    BanishInstead,
    /// `reveal_hand(<who>)`: those players keep their hands revealed (The
    /// Eye of Truth, Ceremonial Bell).
    RevealHand { whose: Controller },
    /// `reveal_hand(turn_player())`: the turn player's hand is revealed
    /// (Respect Play).
    RevealTurnHand,
    /// `battle_substitute(equipped_monster)` (Relinquished).
    BattleSubstitute,
    /// `reflect_battle_damage(this)` (Relinquished).
    ReflectBattleDamage,
    /// `race_becomes(declared())`: face-up monsters are the Type this card
    /// declared (DNA Surgery).
    RaceDeclared,
    /// `damage_calculation_boost(equipped, atk, def, against = <filter>)`
    /// (Buster Rancher).
    CalcBoost { atk: i32, def: i32, pred: u16 },
    /// `megamorph(equipped)` (Megamorph).
    EquippedLpScaledAtk,
    /// `grave_damage(n)`: each card sent to a GY deals its owner n damage
    /// (Skull Invitation).
    GraveDamage { n: i32, monsters: bool },
    /// A rule of `op::rule::*` kind `kind` with its predicate: every one that
    /// needs nothing else (`negate(<filter>)`, `cannot_be_targeted(...)`).
    Rule { kind: u16, pred: u16 },
    /// `no_tributes()`: neither player can Tribute (Mask of Restrict).
    NoTributes,
    /// `no_special_summons()`: neither player can Special Summon (Jowgen
    /// the Spiritualist).
    NoSpecialSummons,
    /// `no_summons()`: neither player can Summon; Sets still can (The Last
    /// Warrior from Another Planet).
    NoSummons,
    /// `no_direct_attack(this)`: it can't attack directly (Zombyra the
    /// Dark).
    NoDirectAttack,
    /// `one_attacker()`: one monster attacks each Battle Phase (The Dark
    /// Door).
    OneAttacker,
    /// `redo_coin_toss()`: once per turn, its controller may toss their
    /// coin(s) again (Second Coin Toss).
    RedoCoinToss,
    /// `deck_top_revealed()`: the top card of each Deck is face-up
    /// (Convulsion of Nature).
    DeckTopRevealed,
    /// `gains_become_damage($opp)`: LP those players would gain is damage
    /// instead (Bad Reaction to Simochi).
    GainsBecomeDamage { who: Controller },
    /// `no_grave_banish(who)`: those players can't banish cards from either
    /// GY (Kycoo the Ghost Destroyer).
    NoGraveBanish { who: Controller },
    /// `summon_without_tributes_alone()`: Normal Summoned without
    /// Tributing while it is the only card in the hand (Swift Gaia the
    /// Fierce Knight).
    NoTributeAlone,
    /// It can be Normal Summoned (not Set) without Tributing (Mist
    /// Archfiend).
    NoTributeSummon,
    /// Its controller can't Special Summon from the Extra Deck (The Seal of
    /// Orichalcos).
    NoExtraDeckSummons,
    /// A Gemini monster: a Normal Monster face-up on the field or in the
    /// GY, its other effects off, until it is Gemini Summoned (Gigaplant).
    Gemini,
    /// Its `from: later;` effect resolves before each effect of the
    /// opponent's activated while it was face-up (Ms. Judge).
    JudgesOpponentEffects,
    /// Its `from: later;` effect resolves after each effect that tossed
    /// coins, activated while it was face-up (Proton Blast).
    AfterCoinEffects,
    /// Its `from: later;` effect is activated in chain to each monster
    /// effect that tosses 1 coin, once per chain (Lucky Chance).
    CallsOneCoinMonsterEffects,
    /// Its controller may Set their other Trap Monsters an opponent's card
    /// would destroy and send to the GY instead (Tiki Soul).
    SetsDestroyedTrapMonsters,
    /// Its activation targets a Normal Trap in its player's GY and that
    /// Trap's targets; it resolves that Trap's effect, then its own (Trap of
    /// Darkness).
    BorrowsGraveyardTrap,
    /// Once per turn it isn't destroyed by a card effect (The Seal of
    /// Orichalcos).
    IndestructibleOncePerTurn,
    /// `fewer_tributes(n[, original_atk = a])`: Normal Summoned or Set with
    /// `n` Tributes; with fewer than its Level needs its original ATK
    /// becomes `atk` (0: its original ATK and DEF are halved) while it is
    /// face-up (Fusilier Dragon, Behemoth the King of All Animals).
    FewerTributes { n: u8, atk: i32 },
    /// `gains_per_spell(this, n)`: ATK till the end of the turn each time a
    /// Normal or Quick-Play Spell Card resolves (Des Volstgalph).
    GainsPerSpell { atk: i32 },
    /// `spell_counters(max)`: it can hold Spell Counters, no more than
    /// `max` (0: no limit), and with `per_spell` gains 1 as each Spell Card
    /// activated while it was face-up resolves (Royal Magical Library; rule
    /// `spell-counters`).
    SpellCounters { max: u32, per_spell: bool },
    /// `atk_becomes(this, <number>)`: its ATK becomes the number, counted
    /// as it is read, over its original ATK; boosts still apply (Maju
    /// Garzett).
    AtkBecomes { per: u16 },
    /// `battle_damage_becomes(equipped, n)` (Rod of the Mind's Eye).
    EquippedBattleDamage { n: i32 },
    /// `attacks(equipped, n)` (Twin Swords of Flashing Light - Tryce).
    EquippedAttacks { n: i32 },
    /// `field_treated_as(umi)`: while no Field Spell is face-up, the field
    /// is treated as that card (Maiden of the Aqua).
    FieldTreatedAs { card: u32 },
    /// `name_becomes(umi)`: while face-up on the field, this card's name is
    /// that card's (Forgotten Temple of the Deep).
    NameBecomes { card: u32 },
    /// `trap_same_turn()`: 1 Trap Card a turn can be activated the turn it
    /// was Set (Temple of the Kings).
    TrapSameTurn,
    /// `destroyed_with(toon_world)`: destroyed when that card on the field
    /// is (Toon Gemini Elf).
    DestroyedWith { card: u32 },
    /// The numbers of `original_stats_while` (Arsenal Bug).
    OriginalStats { atk: i32, def: i32 },
    /// `no_hand_limit()`: no player has a hand size limit (Infinite
    /// Cards).
    NoHandLimit,
    /// `gain_damage(n)`: each time its controller gains LP, the opponent
    /// takes n damage at once, no chain (Fire Princess).
    GainDamage { n: i32 },
    /// `attribute_becomes(declared())` on an equip: its monster is the
    /// Attribute this card declared (Scroll of Bewitchment).
    AttributeDeclared,
    /// `no_summons_except(<card>)`: its controller can't Normal, Flip or
    /// Special Summon a monster other than that card, but can Set (Jam
    /// Breeding Machine's "Slime Token").
    SummonsOnly { card: u32 },
    /// `spell_activation_damage(n)`: a Spell Card's player takes n after it
    /// resolves (Curse of Darkness).
    SpellActivationDamage { n: i32 },
    /// `trap_activation_damage(n)`: a Trap Card's player takes n after it
    /// resolves (Chain Burst).
    TrapActivationDamage { n: i32 },
    /// `all_attributes_become(declared())`: every face-up monster is the
    /// Attribute this card declared (DNA Transplant).
    AllAttributesDeclared,
    /// `opponent_hand_limit(n)`: the opponent's hand size limit is n
    /// (Enervating Mist).
    OpponentHandLimit { n: i32 },
    /// `halve_attackers()` (Mirror Wall).
    HalveAttackers,
    /// `halve_def_against(attribute == LIGHT)`: attacked by a monster of
    /// one of these Attributes, its DEF is halved in damage calculation
    /// (Dark Artist).
    HalveDefAgainst { attributes: Vec<String> },
    /// `hand_cost(n)` (Chain Energy).
    HandCost { n: i32 },
    /// `unique_names()` (Kotodama).
    UniqueNames,
    /// `toon(name)`: a Toon, destroyed with a face-up `name` (Toon World).
    Toon { world: u32 },
    /// `parasite()` (Kiseitai).
    Parasite,
    /// `race_becomes(<Type>)`: its controller's monsters are that Type
    /// (an index in `RACES`: Parasite Paracide).
    RaceSide { race: u16 },
    /// A sigil's `race_everywhere(...)`, `attribute_everywhere(...)` or
    /// `archetype_everywhere(...)` (the numbers: `op::everywhere`).
    /// `main_only`: not in the Extra Deck or banished.
    Everywhere { whose: Controller, kind: i32, what: i32, main_only: bool },
    /// What a sigil or curse changes for its player: the opening hand, the
    /// hand size limit, the normal draw (`kind`: `op::players_rule`).
    PlayersRule { kind: i32, n: i32 },
    /// A sigil's or curse's `effect_damage_taken($user, 1 / 2)` and the like:
    /// damage those players take, or LP they gain, times `num / den` (`kind`:
    /// `op::times`).
    Times { who: Controller, kind: i32, num: i32, den: i32 },
    /// What a sigil or curse changes about those players' damage and LP
    /// (`kind`: `op::lp_rule`, which says what `n` and `more` are).
    LpRule { who: Controller, kind: i32, n: i32, more: i32 },
    /// `set_spells_first()` (Anti-Spell Fragrance).
    SpellsSetFirst,
}

/// One pick an effect asks for, as the UI shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub min: usize,
    /// At most this many (default: `min`).
    pub max: Option<usize>,
    /// Shown while picking, e.g. "Choose 2 of your monsters".
    pub prompt: String,
    /// The player picks even when there is only one choice.
    pub select: bool,
}

impl Choice {
    pub fn max(&self) -> usize {
        self.max.unwrap_or(self.min).max(self.min)
    }
}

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
