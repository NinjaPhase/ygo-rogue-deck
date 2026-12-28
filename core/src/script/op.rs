//! The instruction set: one table of every opcode, its name and operands
//! (rule `one-instruction-per-action`: one instruction per action). Opcodes are smart shorts; Yu-Gi-Oh's
//! start at 0, `0x4000..=0x7FFF` is for Rogue Mode's sigils and curses (rule
//! `rogue-opcodes`) and refused in a card.

/// The first opcode of the Rogue range.
pub const ROGUE_BASE: u16 = 0x4000;

/// What follows an opcode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    /// A smart short.
    Smart,
    /// A card code (`u32`, little end first).
    Code,
    /// A signed 32-bit number (`i32`).
    Int32,
    /// A string (smart length, UTF-8).
    Str,
    /// A code address in the card's entry (`u16`).
    Addr,
}

macro_rules! ops {
    ($($(#[$m:meta])* $name:ident = $code:literal, $text:literal, [$($operand:ident),*];)*) => {
        /// An instruction's opcode.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(u16)]
        pub enum Op {
            $($(#[$m])* $name = $code,)*
        }

        impl Op {
            pub fn from_u16(v: u16) -> Option<Self> {
                match v {
                    $($code => Some(Op::$name),)*
                    _ => None,
                }
            }

            /// The name the disassembler shows.
            pub fn name(self) -> &'static str {
                match self {
                    $(Op::$name => $text,)*
                }
            }

            pub fn operands(self) -> &'static [Operand] {
                match self {
                    $(Op::$name => &[$(Operand::$operand),*],)*
                }
            }
        }
    };
}

ops! {
    // Header: what the card and its effects are (run once, at load).
    Card = 0x01, "card", [Code];
    CardEnd = 0x02, "card_end", [];
    /// A card the card lists, and what for (`ListKind`).
    List = 0x03, "list", [Code, Smart];
    EffectBegin = 0x04, "effect_begin", [];
    EffectEnd = 0x05, "effect_end", [];
    Label = 0x06, "label", [Str];
    Optional = 0x07, "optional", [];
    Prompt = 0x08, "prompt", [Str];
    /// Spell Speed (`speed:`): 1 normal, 2 quick, 3 counter.
    Speed = 0x09, "speed", [Smart];
    /// `when(...)`: the event (`Event`), whose (`Who`), which kinds (bits).
    Trigger = 0x0A, "trigger", [Smart, Smart, Smart];
    /// A condition the effect needs, beyond its trigger (a predicate).
    Condition = 0x0B, "condition", [Addr];
    /// Something its resolution needs to do anything (engine-derived, rule `requirements`).
    Requires = 0x0C, "requires", [Addr];
    /// What the effect does, for the AI (`category` bits).
    Category = 0x0D, "category", [Smart];
    Activation = 0x0E, "activation", [Addr];
    Resolution = 0x0F, "resolution", [Addr];
    /// `lasts: end_phases(N, <who>)`: the card stays on the field and is
    /// destroyed in the N-th End Phase of those players (Swords of
    /// Revealing Light).
    Lasts = 0x10, "lasts", [Smart, Smart];
    /// `continuous: [...]`: a lasting effect while the card is face-up
    /// (`continuous::*`), whose monsters it applies to, the races it
    /// applies to (bit `i` for `effects::RACES[i]`; 0: any), and two
    /// numbers for the kind (`boost`: ATK, DEF; `lock_position`: the
    /// position).
    Continuous = 0x11, "continuous", [Smart, Smart, Int32, Int32, Int32];
    /// A Fusion Monster's Fusion Material: one card (`materials:`).
    Material = 0x12, "material", [Code];
    /// `summon_condition: special_only(by = <card>)`: it can't be Normal
    /// Summoned or Set, and is properly summoned only by that card's
    /// effect (Harpie Lady Sisters, by Elegant Egotist).
    SpecialOnly = 0x13, "special_only", [Code];
    /// `from: hand;`: the effect is activated from that zone (`ZONES`)
    /// rather than the field (Cocoon of Evolution).
    From = 0x14, "from", [Smart];
    /// `during(phase(<whose>, <step>))`: the step it is used in
    /// (`step::*`), in whose turn (`who` mask). Without `speed: quick`, a
    /// trigger as that phase starts (Blast Juggler's Standby Phase); with
    /// it, a Quick Effect only then (Sanga's damage calculation).
    During = 0x15, "during", [Smart, Smart];
    /// `limit: once_while_face_up;` (`limit::*`): how often it can be used.
    Limit = 0x16, "limit", [Smart];
    /// A `summon { ... }` block: the card's own summon procedure, from the
    /// hand, with no chain (Larvae Moth). Its cost is the procedure's.
    Procedure = 0x17, "procedure", [];
    /// `continuous: [ boost(this, <atk>, <def>, per = <n>) ]`: this
    /// monster gains ATK and DEF, each times the number the code at `Addr`
    /// gives as it is now (Shadow Ghoul: 100 for each monster in your GY).
    Gains = 0x18, "gains", [Int32, Int32, Addr];
    /// `continuous: [ win(<condition>) ]` (from the hand): its player wins
    /// the Duel when the condition at `Addr` holds (Exodia).
    WinIf = 0x19, "win_if", [Addr];
    /// `ritual_summon(<card>)`: the effect Ritual Summons that monster; it
    /// can't be activated without it in the hand and the Levels to Tribute
    /// (Black Luster Ritual).
    Ritual = 0x1A, "ritual", [Code];
    /// `continuous: [ boost(equipped, <atk>, <def>, per = <n>) ]` (an equip
    /// card): the monster it equips gains ATK and DEF, each times the
    /// number the code at `Addr` gives as it is now, `this` being the
    /// equip card (Germ Infection: -300 for each of its Standby Phases).
    EquipGains = 0x1B, "equip_gains", [Int32, Int32, Addr];
    /// `continuous: [ cannot_attack(<filter>[, <who>]) ]`: those players'
    /// monsters the predicate at `Addr` holds for can't declare an attack
    /// (Gravity Bind: `level >= 4`); `who` 0: both.
    AttackBan = 0x1C, "attack_ban", [Smart, Addr];
    /// `continuous: [ boost(<filter>, <atk>, <def>) ]` with any filter
    /// (not only Types or Attributes): face-up monsters on the field it
    /// holds for gain that much (Chorus of Sanctuary: `defense_position`).
    BoostIf = 0x1D, "boost_if", [Int32, Int32, Addr];
    /// A rule on the cards a filter (the predicate's address) holds for,
    /// while this card is face-up (`rule::*`): `negate(trap)` (Jinzo),
    /// `cannot_activate(trap)`.
    Rule = 0x1E, "rule", [Smart, Addr];
    /// `substitute: fusion_material;`: the card can stand in for any 1
    /// Fusion Material of a Fusion Summon, the others being the correct
    /// ones (Goddess with the Third Eye, Mystical Sheep #1).
    Substitute = 0x1F, "substitute", [];

    // Code.
    /// End of a block; a predicate returns the top of the stack.
    Ret = 0x20, "ret", [];
    PushInt = 0x21, "push_int", [Smart];
    PushNeg = 0x22, "push_neg", [Smart];
    PushInt32 = 0x23, "push_int32", [Int32];
    /// Players, a `who` mask: `$user` (1), `$opp` (2), both (3, as
    /// `$user | $opp` folds to).
    Player = 0x24, "player", [Smart];
    /// Players → their zones of one kind (`ZoneKind`).
    Zone = 0x25, "zone", [Smart];
    /// Two player, zone or card lists → both.
    Union = 0x26, "union", [];
    This = 0x27, "this", [];
    /// `$event.card`: the card that caused the trigger.
    EventCard = 0x28, "event_card", [];
    /// The card a predicate is testing.
    It = 0x29, "it", [];
    /// The card the enclosing filter tests (`outer.level`).
    Outer = 0x8B, "outer", [];
    /// `ask(..., by = $opp)`: the opponent answers.
    AskOpp = 0x8C, "ask_opp", [Str];
    /// Players, n → the top n cards of each's Deck (Cyber Jar).
    TopOfDeck = 0x8D, "top_of_deck", [];
    /// Cards, the player, n → the cards banished, back at that player's
    /// n-th Standby Phase from now: a monster to its zone (kept free till
    /// then: Dimensionhole), another card to its owner's hand (Lightforce
    /// Sword).
    BanishUntil = 0x8E, "banish_until", [];
    /// Cards (chain links' cards)[, cards or zones if the flag is 1] → the
    /// cards those links target (there).
    TargetsOf = 0x8F, "targets_of", [Smart];
    /// The same → the cards the link could target instead, for a link
    /// with a single target (Fairy's Hand Mirror, Shift).
    OtherTargets = 0x90, "other_targets", [Smart];
    /// → the monster attacked now (Shift).
    AttackTargetOf = 0x91, "attack_target", [];
    /// → the monsters the attacking monster could attack now (Shift's
    /// appropriate targets).
    AttackOptions = 0xA0, "attack_options", [];
    /// Cards (a link's card), cards → its target is now those cards.
    Retarget = 0x92, "retarget", [];
    /// Cards → the attack goes on to that monster (Shift).
    RedirectAttack = 0x93, "redirect_attack", [];
    /// Equip cards, a monster → they are equipped to it (Tailor of the
    /// Fickle).
    MoveEquip = 0x94, "move_equip", [];
    /// Equip cards → the monsters they are equipped to.
    EquippedToOf = 0x95, "equipped_to", [];
    /// The player, n → their Deck's cards from the top down to the n-th
    /// monster (all of it if fewer: Morphing Jar #2).
    Excavate = 0x96, "excavate", [];
    /// This turn's Battle Phase (the next turn's, in the opponent's) is
    /// had twice (Weather Report).
    SecondBattlePhase = 0x97, "second_battle_phase", [];
    /// → how many Main Monster Zones are empty and usable, both sides.
    /// [Smart 1: players popped] → empty usable Main Monster Zones, on
    /// both sides or those players' (Magical Hats: `free_zones($user)`).
    FreeZones = 0x98, "free_zones", [Smart];
    /// The player picks n empty Main Monster Zones (either side): unusable
    /// while this card is face-up (Ground Collapse).
    /// How many (the low byte), whose zones (`op::who` from bit 8: none
    /// is either player's) and `up_to = true` (bit 12).
    LockZones = 0x99, "lock_zones", [Smart];
    /// Cards → put into their owner's opponent's Deck, shuffled (Parasite
    /// Paracide); still their owner's.
    ToOppDeck = 0x9A, "to_opp_deck", [];
    /// → how many cards this card's controller discarded that it hasn't
    /// answered yet (Forced Requisition).
    Discarded = 0x9B, "discarded", [];
    /// This card has answered them.
    ResetDiscarded = 0x9C, "reset_discarded", [];
    /// Cards (the opponent's GY) → into the player's hand till the end of
    /// the turn, still the owner's; using one deals them 2000 damage
    /// (Graverobber).
    Borrow = 0x9D, "borrow", [];
    /// Spells/Traps → Special Summoned to the player's field as Normal
    /// Monsters (ATK 0/DEF 0) in face-down Defense Position, kept only
    /// during this Battle Phase (Magical Hats).
    SummonAsMonsters = 0x9E, "summon_as_monsters", [];
    /// Face-down monsters → shuffled among their zones (Magical Hats).
    ShuffleZones = 0x9F, "shuffle_zones", [];
    LoadTarget = 0x2A, "load_target", [Smart];
    LoadOut = 0x2B, "load_out", [Smart];
    StoreOut = 0x2C, "store_out", [Smart];
    Pop = 0x2D, "pop", [];
    /// Zones or cards → the cards the predicate at `addr` holds for.
    Filter = 0x2E, "filter", [Addr];
    /// A card's code (`card_ident`).
    CardCode = 0x2F, "card_code", [Code];
    Count = 0x30, "count", [];
    /// Zones or cards → whether the predicate at `addr` holds for any of
    /// them; stops at the first (`count(f, z) > 0`, compiled).
    Exists = 0xA1, "exists", [Addr];
    /// Cards → the least of a property (`Prop`) among them.
    Min = 0x31, "min", [Smart];
    Max = 0x32, "max", [Smart];
    /// A card → its property (`Prop`).
    Prop = 0x33, "prop", [Smart];
    /// A card → whether it is something (`Test`).
    Is = 0x34, "is", [Smart];
    Eq = 0x35, "eq", [];
    Ne = 0x36, "ne", [];
    Lt = 0x37, "lt", [];
    Le = 0x38, "le", [];
    Gt = 0x39, "gt", [];
    Ge = 0x3A, "ge", [];
    And = 0x3B, "and", [];
    Or = 0x3C, "or", [];
    Not = 0x3D, "not", [];
    /// A condition in `resolve:` → the resolution ends here unless it
    /// holds (Two-Pronged Attack: all 3 targets still there).
    StopUnless = 0x3E, "stop_unless", [];
    /// Cards, zones or cards → the first cards that are in the second
    /// (`$event.destroys & $user.spell_trap_zone`).
    Intersect = 0x3F, "intersect", [];
    /// `$event.destroys`: the cards the chain link answered would destroy
    /// as things stand (Fake Trap).
    EventDestroys = 0x40, "event_destroys", [];
    /// The tested monster → the most of its controller's turns an equipped
    /// card of that name has been on it (`turns_equipped(cocoon_of_evolution)`;
    /// -1: none).
    TurnsEquipped = 0x41, "turns_equipped", [Code];
    /// A property, cards → the total of it (`sum(atk, $out.1)`; a monster
    /// destroyed by this effect counts the ATK it had face-up on the field).
    Sum = 0x42, "sum", [Smart];
    /// Two numbers → their product, their quotient (rounded down; 0 for
    /// a division by 0).
    Mul = 0x43, "mul", [];
    Div = 0x44, "div", [];
    Add = 0x4B, "add", [];
    Sub = 0x4C, "sub", [];
    /// A truth: unless it holds, go on at `Addr` (`if`'s else branch).
    JumpUnless = 0x45, "jump_unless", [Addr];
    /// Go on at `Addr` (past `if`'s else branch).
    Jump = 0x46, "jump", [Addr];
    /// → how many Standby Phases of its monster's controller this equip
    /// card has been on it (`standby_phases_equipped()`: Germ Infection).
    StandbyPhasesEquipped = 0x47, "standby_phases_equipped", [];
    /// Cards → whether one is marked (`marked(this)`), on the field or
    /// just sent from it (The Immortal of Thunder).
    Marked = 0x48, "marked", [];
    /// Players → whether one would take battle damage from the battle
    /// being fought, as things stand (Kuriboh).
    TakesBattleDamage = 0x49, "takes_battle_damage", [];
    /// Players → the first one's LP (`lp($user)`).
    Lp = 0x4A, "lp", [];

    // Actions.
    /// Count, candidates → the targets in slot N (activation only). Flags:
    /// `TARGET_SELECT` (the player always picks, even from one).
    Target = 0x50, "target", [Smart, Smart];
    /// Count, candidates → the cards chosen (the player picks if needed).
    /// Flags: `TARGET_UP_TO` (from 1 to the count). In `cost:`, the pick is
    /// made with the targets, on activation.
    Select = 0x51, "select", [Smart];
    /// Cards → the cards destroyed.
    Destroy = 0x52, "destroy", [Smart];
    /// Card, ATK, DEF: equip this card to it (from the hand, a monster
    /// card goes to a Spell & Trap Zone first). Flags: `EQUIP_ORIGINAL`.
    Equip = 0x53, "equip", [Smart];
    /// Players, amount.
    GainLp = 0x54, "gain_lp", [];
    /// Players, amount.
    Damage = 0x55, "damage", [];
    /// Cards → the cards sent.
    SendToGraveyard = 0x56, "send_to_graveyard", [];
    /// Cards → the cards Special Summoned (to the user's field), in a
    /// position (`position::*`: the player's choice, Attack or Defense).
    SpecialSummon = 0x57, "special_summon", [Smart];
    /// Cards → the face-down ones turned face-up (FLIP effects activate).
    Flip = 0x58, "flip", [Smart];
    /// Cards: shown to both players (a Set card a De-Spell targets).
    Reveal = 0x59, "reveal", [];
    /// Players, count: they draw.
    Draw = 0x5A, "draw", [];
    /// Cards on the field → the cards returned to their owners' hands.
    ReturnToHand = 0x5B, "return_to_hand", [];
    /// Cards → the cards banished (face-up).
    Banish = 0x5C, "banish", [];
    /// Cards → the cards changed to `position::ATTACK` or `DEFENSE`.
    ChangePosition = 0x5D, "change_position", [Smart];
    /// Fusion Summon with the effect's targets: a Fusion Monster in the
    /// Extra Deck, then its materials (Polymerization). The engine offers
    /// them (category `FUSION`).
    FusionSummon = 0x5E, "fusion_summon", [];
    /// → a player the user chooses, as it resolves (Mooyan Curry: "Choose
    /// 1 player").
    ChoosePlayer = 0x5F, "choose_player", [];
    /// Cards in a GY or Deck → the cards added to their owners' hands
    /// (Magician of Faith).
    AddToHand = 0x60, "add_to_hand", [];
    /// Cards on the field: each is destroyed in the N-th End Phase of
    /// those players (`who` mask) after this turn (Steel Scorpion).
    DestroyAt = 0x61, "destroy_at", [Smart, Smart];
    /// Monsters: they can't attack during their controller's next turn
    /// (Electric Lizard).
    CannotAttackNextTurn = 0x62, "cannot_attack_next_turn", [];
    /// Cards in a hand → the cards discarded to the GY.
    Discard = 0x63, "discard", [];
    /// Monsters on the field → the monsters Tributed (a cost: Blast
    /// Juggler, Larvae Moth's procedure).
    Tribute = 0x64, "tribute", [];
    /// Count, candidates → that many of them at random (White Magical Hat).
    Random = 0x65, "random", [];
    /// Players, count: they look at that many cards from the top of their
    /// Deck and put them back in any order (Big Eye).
    ReorderDeckTop = 0x66, "reorder_deck_top", [];
    /// Monsters, ATK: their ATK becomes that until the end of damage
    /// calculation (`until = damage_calculation`: Sanga of the Thunder).
    SetAtk = 0x67, "set_atk", [];
    /// Monsters → the ones the user took control of, until the End Phase
    /// (`until = end_phase`: Change of Heart).
    TakeControl = 0x68, "take_control", [];
    /// Cards → those whose effect on the chain was negated (Anti Raigeki).
    NegateEffect = 0x69, "negate_effect", [];
    /// This card: when the link it answered would destroy Trap Cards its
    /// controller controls, this card is destroyed instead (Fake Trap).
    DestroyInstead = 0x6A, "destroy_instead", [];
    /// Cards → those whose card activation on the chain was negated
    /// (Magic Jammer: a Spell Card's).
    NegateActivation = 0x6B, "negate_activation", [];
    /// Monsters → those whose summon (now under way) was negated: they are
    /// not summoned (Solemn Judgment, Horn of Heaven).
    NegateSummon = 0x6C, "negate_summon", [];
    /// Players, cards: those players can't activate cards, or the effects
    /// of cards, with those cards' names for the rest of the turn
    /// (Sangan's search).
    CannotActivate = 0x6D, "cannot_activate", [];
    /// A player, a number: they pay that much LP as a cost; can't be
    /// activated without it (Seven Tools of the Bandit). Flag
    /// `PAY_LP_HALF`: half their LP, the number ignored (Solemn Judgment).
    PayLp = 0x6E, "pay_lp", [Smart];
    /// → 1 if the player called the coin toss right, else 0: the effect's
    /// player calls Heads or Tails, then the coin is tossed (Time Wizard).
    CallCoin = 0x6F, "call_coin", [];
    /// A Ritual Monster's code: its Ritual Summon. The player picks it in
    /// the hand, then monsters from their hand or field to Tribute whose
    /// Levels make its Level or more (none more than needed); they go to
    /// the GY and it is Special Summoned properly. → it, on the field.
    RitualSummon = 0x70, "ritual_summon", [];
    /// Monsters, an ATK: it is their ATK until the end of this turn
    /// (`set_atk(..., until = end_of_turn)`: Goddess of Whim).
    SetAtkTurn = 0x71, "set_atk_turn", [];
    /// Players, amount: they lose that much LP (not damage: The Immortal
    /// of Thunder, Mushroom Man #2).
    LoseLp = 0x72, "lose_lp", [];
    /// Count → how many came up Heads: the effect's player tosses that
    /// many coins (Barrel Dragon).
    TossCoins = 0x73, "toss_coins", [];
    /// Players: they take no battle damage from the battle now being
    /// fought (Kuriboh).
    NoBattleDamage = 0x74, "no_battle_damage", [];
    /// The Battle Phase ends: no more attacks, on to Main Phase 2 (The
    /// Unhappy Maiden).
    EndBattlePhase = 0x75, "end_battle_phase", [];
    /// Monsters → the ones whose control went to their controller's
    /// opponent, for good (Mushroom Man #2).
    GiveControl = 0x76, "give_control", [];
    /// Monsters: their original ATK and DEF are switched until the end of
    /// this turn (`until = end_of_turn`: Shield & Sword).
    SwapAtkDef = 0x77, "swap_atk_def", [];
    /// Cards → the ones put on top of their owners' Decks (Sword of
    /// Deep-Seated).
    ToDeckTop = 0x78, "to_deck_top", [];
    /// Cards on the field: they are marked while they stay there (The
    /// Immortal of Thunder's FLIP effect, for its other effect's
    /// `marked(this)`).
    Mark = 0x79, "mark", [];
    /// → whether the effect's player answers yes to the question
    /// (`ask("Pay 100 LP to keep Messenger of Peace?")`).
    Ask = 0x7A, "ask", [Str];
    /// Cards, ATK, DEF: face-up monsters gain that much till the end of
    /// the turn (`boost(cards, atk, def, until = end_of_turn)`: Rush
    /// Recklessly).
    BoostTurn = 0x7B, "boost_turn", [Addr, Addr];
    /// Cards → cards: into their owners' Decks, which are shuffled (The
    /// Forceful Sentry).
    ToDeck = 0x7C, "to_deck", [];
    /// Cards → the players who control them (or own them, off the field):
    /// `$target.1.controller.hand` (Chain Destruction).
    Controller = 0x4D, "controller", [];
    /// → the turn player (Burning Land's damage).
    TurnPlayer = 0x4E, "turn_player", [];
    /// Cards → the monsters they are equipped or linked to:
    /// `this.equipped` (Magical Labyrinth).
    AttachedTo = 0x4F, "attached_to", [];
    /// Cards in the hand → Set: Spells/Traps from the user's hand, face-down
    /// in their zones (Dust Tornado).
    SetCard = 0x7D, "set_card", [];
    /// Players → nothing: they skip that phase the next time it comes
    /// (`op::phase`: Time Seal).
    SkipNext = 0x7E, "skip_next", [Smart];
    /// Monsters: their controller can't change their battle position for
    /// the rest of this turn (`keep_position(this, until = end_of_turn)`:
    /// Dark Zebra).
    KeepPosition = 0x7F, "keep_position", [];
    /// Cards on the field: their effects are negated for the rest of this
    /// turn (`negate(cards, until = end_of_turn)`: Mystic Probe).
    NegateTurn = 0x80, "negate_turn", [];
    /// Players: they can't activate or Set Spell/Trap Cards until the
    /// user's next turn (`no_spell_traps($user | $opp)`: Cold Wave).
    NoSpellTraps = 0x81, "no_spell_traps", [];
    /// → 1 in Main Phase 1 while nothing was done yet in it (Cold Wave:
    /// `start_of_main_phase_1()`).
    PhaseStart = 0x82, "start_of_main_phase_1", [];
    /// Cards, cards → the first without the second (`$out.1 - $out.2`:
    /// Painful Choice's rest).
    Except = 0x83, "except", [];
    /// Two monsters of different players: each goes to the other's zone,
    /// under the other's control (`switch_control(this, $out.1)`: Invader
    /// of the Throne).
    SwitchControl = 0x84, "switch_control", [];
    /// → 1 in the Battle Phase (`battle_phase()`).
    /// [Smart 1: players popped] → in the Battle Phase (those players'
    /// own: Magical Hats' `battle_phase($opp)`).
    InBattlePhase = 0x85, "battle_phase", [Smart];
    /// Cards (monsters on the field or in a GY), a monster, ATK, DEF: each
    /// card goes to the user's Spell & Trap Zone as an Equip Card on the
    /// monster, giving it that much (`equip_monster(cards, this, 200, 0)`:
    /// Sword Hunter), or, with `original`, the card's own ATK/DEF as the
    /// monster's (Relinquished).
    EquipMonster = 0x86, "equip_monster", [Smart];
    /// A monster → the monsters it destroyed by battle this turn that are
    /// still in a GY (Vampire Baby, Sword Hunter).
    BattleKills = 0x87, "destroyed_by_battle", [];
    /// A monster → the cards equipped to it (Relinquished's "max. 1").
    EquipsOf = 0x88, "equips_of", [];
    /// The player declares (`declare::*`; the options, `|`-joined, for
    /// `OPTION`) → the index declared (a Type's in `effects::RACES`, an
    /// Attribute's in `effects::ATTRIBUTES`). This card on the field keeps
    /// it (`declared()`: DNA Surgery).
    Declare = 0x89, "declare", [Smart, Str];
    /// → what this card declared, or -1.
    Declared = 0x8A, "declared", [];
    /// Players: their monsters' controllers can't change battle positions
    /// during that player's next turn (`no_position_changes($opp)`:
    /// Mesmeric Control). Card effects still can.
    NoPositionChanges = 0xA2, "no_position_changes", [];
    /// Players → whether it is one of their turns (`turn_of($opp)`: Ring
    /// of Destruction's "During your opponent's turn").
    TurnOf = 0xA3, "turn_of", [];
    /// Every effect that adds or subtracts ATK or DEF is reversed until the
    /// end of the turn (`reverse_atk_def()`: Reverse Trap).
    ReverseAtkDef = 0xA4, "reverse_atk_def", [];
    /// Cards, ATK, DEF: like `boost_turn`, but the numbers are worked out
    /// from the card's own ATK or DEF (a doubling: Limiter Removal), so
    /// Reverse Trap leaves them alone.
    BoostScaled = 0xA5, "boost_scaled", [Addr, Addr];
    /// Monsters: their original ATK and DEF are halved until the End Phase
    /// of their controller's next turn, and doubled after that (Hourglass
    /// of Courage).
    HalveThenDouble = 0xA6, "halve_then_double_original", [];
    /// Cards: only the user sees them (ygopro's `Duel.ConfirmCards(tp,
    /// cards)`). Cards on the field are shown to both, as ygopro does.
    Look = 0xA7, "look", [];
    /// Whether it is the Main Phase (of the players given, if any):
    /// `main_phase($user)` (Ultimate Offering).
    InMainPhase = 0xA8, "main_phase", [Smart];
    /// Players → whether one of them has a monster in hand to Normal Summon
    /// or Set (the turn's Normal Summon not counted), beyond those their
    /// effects on the chain are already to summon: `can_normal_summon($user)`.
    CanNormalSummon = 0xA9, "can_normal_summon", [];
    /// Players: each Normal Summons or Sets 1 monster from their hand
    /// right after the chain resolves, not using up their Normal Summon
    /// for the turn (ygopro's `Duel.SummonOrSet(tp, tc, true, nil)`).
    NormalSummonOrSet = 0xAA, "normal_summon_or_set", [];
    /// The effect's player rolls a six-sided die; the resolution keeps the
    /// result for `rolled()` (Skull Dice, Graceful Dice).
    RollDie = 0xAB, "roll_die", [];
    /// → the result of this resolution's last `roll_die()`, or 0.
    Rolled = 0xAC, "rolled", [];
    /// Cards on the field each get a counter, kept while they stay
    /// (Castle of Dark Illusions' Standby Phases).
    AddCounter = 0xAD, "add_counter", [];
    /// Cards → how many counters they have.
    Counters = 0xAE, "counters", [];
    /// `continuous: [ boost(<filter>, <atk>, <def>, per = <n>) ]`: face-up
    /// monsters the predicate at the first `Addr` holds for gain ATK and
    /// DEF, each times the number the code at the second gives, `this`
    /// being this card (Castle of Dark Illusions' Zombies).
    BoostIfPer = 0xAF, "boost_if_per", [Int32, Int32, Addr, Addr];
    /// → whether a battle is in its Damage Step, up to damage calculation
    /// (Insect Soldiers of the Sky).
    DamageStep = 0xB0, "damage_step", [];
    /// Players: their Decks are shuffled (Tainted Wisdom).
    ShuffleDeck = 0xB1, "shuffle_deck", [];
    /// Cards from the hand go to the bottom of their owners' Decks, the
    /// first given lowest (Yado Karu).
    ToDeckBottom = 0xB2, "to_deck_bottom", [];
    /// Players → the last battle damage the first took (Sebek's Blessing).
    LastBattleDamage = 0xB3, "last_battle_damage", [];
    /// Monsters on the field are destroyed as this Battle Phase ends, if
    /// they are still there (Sword of Dragon's Soul).
    DestroyAtBattleEnd = 0xB4, "destroy_at_battle_end", [];
    /// The attack being declared is negated: no damage step (Negate
    /// Attack).
    NegateAttack = 0xB5, "negate_attack", [];
    /// Monsters → the ones the user took control of, until the end of the
    /// Battle Phase (`until = battle_phase_end`: Magical Arm Shield).
    TakeControlBattle = 0xB6, "take_control_battle", [];
    /// Cards in a hand go to the other player's hand, still their owners'
    /// (Exchange).
    ToOtherHand = 0xB7, "to_other_hand", [];
    /// Players: the chain link this card answered destroys none of the
    /// monsters they control as it resolves (White Hole on Dark Hole).
    NotDestroyedByAnswered = 0xB8, "cannot_be_destroyed_by_answered", [];
    /// Players: for the rest of this turn they can't Normal, Flip or
    /// Special Summon, but can Normal Set; the effect's own card may still
    /// Special Summon (Dark Magic Curtain: `no_summons($user)`).
    NoSummons = 0xB9, "no_summons", [];
    /// Players → whether one of them Normal, Flip or Special Summoned this
    /// turn, a Set not counting, a negated summon counting
    /// (`has_summoned($user)`).
    HasSummoned = 0xBA, "has_summoned", [];
    /// Players → the cards of theirs destroyed by battle this turn that are
    /// still in their GY (Lady Panther, The Forgiving Maiden).
    DestroyedInBattle = 0xBB, "destroyed_in_battle", [];
    /// Players → the cards of theirs the opponent's card effects sent to
    /// their GY this turn that are still there (Fairy Guardian).
    SentByOpponent = 0xBC, "sent_by_opponent", [];
    /// Cards stop being marked (`mark`): Return of the Doomed's End Phase
    /// effect, once done.
    Unmark = 0xBD, "unmark", [];
    /// Cards in the user's GY come back at the user's next Standby Phase,
    /// face-up in Defense (1) or Attack (0) Position, no chain (Revival
    /// Jam).
    SummonAtStandby = 0xBE, "special_summon_at_standby", [Smart];
    /// The Token card (arg 0), the count (popped): that many Tokens of it
    /// are Special Summoned to the user's field, no more than its free
    /// zones, in the position (arg 1: `position::*`; with
    /// `TOKENS_NO_TRIBUTE_SUMMON`, they can't be Tributed for a Tribute
    /// Summon: Multiply). â†’ the Tokens summoned.
    SummonTokens = 0xBF, "summon_tokens", [Code, Smart];
    /// Cards: the monsters of the opponent's the user may Tribute this
    /// turn as if they controlled them, and must Tribute when they Tribute
    /// (Soul Exchange: `tribute_as_own($target.1)`).
    TributeAsOwn = 0xC0, "tribute_as_own", [];
    /// Players: they can't conduct their Battle Phase this turn (Soul
    /// Exchange's oath, in its cost).
    NoBattlePhase = 0xC1, "no_battle_phase", [];
    /// Players â†’ whether they conducted a Battle Phase this turn.
    HadBattlePhase = 0xC2, "had_battle_phase", [];
    /// Cards, ATK: their ATK becomes it till the end of the Battle Phase
    /// (Fairy Box).
    SetAtkBattle = 0xC3, "set_atk_battle", [];
    /// Header: the effect summons Tokens of this card (`summon_tokens`):
    /// it can't be activated while its player can't summon them (Jam
    /// Breeding Machine, Dark Magic Curtain).
    Tokens = 0xC4, "tokens", [Code];
    /// `$event.cards`: the monsters summoned at the same time as
    /// `$event.card`, it among them (Chain Destruction: "1 of them"); else
    /// `$event.card` alone.
    EventCards = 0xC5, "event_cards", [];
    /// The card's `from: granted;` effect is its user's to use once for the
    /// rest of this turn, with no chain (Last Will).
    Grant = 0xC6, "grant_this_turn", [];
    /// Players → whether a monster on their field went to their GY this
    /// turn (Last Will).
    LostMonster = 0xC7, "monster_sent_to_graveyard", [];
    /// Players: they take no battle damage for the rest of the turn
    /// (Waboku: `no_battle_damage($user, until = end_of_turn)`).
    NoBattleDamageTurn = 0xC8, "no_battle_damage_turn", [];
    /// Players: their monsters can't be destroyed by battle for the rest of
    /// the turn (Waboku).
    BattleProofTurn = 0xC9, "battle_proof_turn", [];
    /// Cards, ATK, DEF: face-up monsters' final ATK and DEF, for as long as
    /// they stay face-up on the field and aren't negated (Copycat).
    SetStats = 0xCA, "set_stats", [];
    /// Players: the card's `from: later;` effect resolves at the start of
    /// that player's next End Phase, no chain (Sinister Serpent).
    Later = 0xCB, "at_end_phase", [];
    /// Header: `smart: opponent;` (Mystical Space Typhoon).
    SmartOpponent = 0xCC, "smart_opponent", [];
    /// `cannot_be_negated: true;`: the effect's activation and effect
    /// can't be negated (Spiritualism).
    Unnegatable = 0xD4, "cannot_be_negated", [];
    /// The question before the `target` after it, `optional = "..."`: the
    /// player may pick none (Kunai with Chain). No effect on the stack.
    TargetAsk = 0xCD, "target_ask", [Str];
    /// Players: whether their hand is shown to their opponent (The Eye of
    /// Truth): `hand_revealed($opp)` (Crush Card Virus).
    HandRevealed = 0xCE, "hand_revealed", [];
    /// Players: they take no damage, battle or effect, until the end of
    /// the next turn (Crush Card Virus): `no_damage($opp, until =
    /// end_of_next_turn)`.
    NoDamageUntil = 0xCF, "no_damage", [];
    /// Cards: the chain link of each card's activation is applied to the
    /// other player as it resolves, `$user` and `$opp` swapped (Mystical
    /// Refpanel).
    ApplyToOther = 0xD0, "apply_to_other_player", [];
    /// Cards: the attack's target becomes that monster of the attacker's
    /// controller's own, and damage calculation goes on with it (Ancient
    /// Lamp). Pushes the monster if it did.
    BattleOwn = 0xD1, "battle_own_monster", [];
    /// Cards: the monsters used as materials for the Fusion Summon of
    /// each Fusion Monster on the field, if every one is in the effect
    /// user's GY; else none (De-Fusion).
    FusionMaterials = 0xD2, "fusion_materials", [];
    /// Int (0: till the end of the opponent's turn, 1: while it stays
    /// face-up on the field), Cards: `boost` past this turn; the ATK and
    /// DEF as code addresses, worked out per card (Bazoo the Soul-Eater,
    /// Zombyra the Dark).
    BoostLasting = 0xD3, "boost_lasting", [Addr, Addr];
    /// Cards: the monster; every face-up Equip Card on the field goes to
    /// it, or is destroyed if it can't (Collected Power).
    CollectEquips = 0xD5, "collect_equips", [];
    /// Cards: that monster of the attacker's controller's attacks instead,
    /// the attack's target the same (Dark Spirit of the Silent).
    ChangeAttacker = 0xD6, "change_attacker", [];
    /// Cards: destroyed at the end of this Damage Step (Destruction
    /// Punch).
    DestroyAtDamageEnd = 0xD7, "destroy_at_damage_step_end", [];
    /// Cards: an Equip Card's count of its monster's controller's End
    /// Phases, since it went on that monster under that controller
    /// (Ekibyo Drakmord).
    HostTurns = 0xD8, "controller_turns_equipped", [];
    /// Players: theirs destroyed this turn in their own Monster Zone by
    /// their opponent's card, battle or effect, still in their GY (Dark
    /// Necrofear).
    DestroyedByOpponent = 0xD9, "destroyed_by_opponent", [];
    /// Cards: Spells/Traps from the hand or Deck put face-up in the user's
    /// Spell & Trap Zones without being activated (Destiny Board).
    PlaceFaceUp = 0xDA, "place_face_up", [];
    /// `fusion_summon(banish = true)`: as `fusion_summon`, the materials
    /// banished instead of sent to the GY (Fusion Gate).
    FusionSummonBanish = 0xDB, "fusion_summon_banish", [];
    /// `fusion_summon(tributed = true)`: the effect's Fusion Monster
    /// Special Summoned from the Extra Deck, its materials already Tributed
    /// as the cost, no Fusion Summon (The Light - Hex-Sealed Fusion).
    FusionSummonTributed = 0x1A0, "fusion_summon_tributed", [];
    /// `either_player: true;`: the turn player, whoever controls this
    /// face-up card, can use this effect in their Main Phase (Fusion Gate).
    EitherPlayer = 0xDC, "either_player", [];
    /// `graveyard_banish_from_field(players)`: for the rest of the turn,
    /// when they would banish monsters from a GY, they banish monsters
    /// they control instead (Spirit Elimination).
    GraveBanishFromField = 0xDD, "graveyard_banish_from_field", [];
    /// `banish_source(zones)`, and inserted for every GY zone in what
    /// `banish(...)` takes: under `graveyard_banish_from_field`, a GY
    /// becomes the user's Monster Zone (Spirit Elimination).
    SwapGraveField = 0xDE, "banish_source", [];
    /// `force_activate(cards)`: a Set card is revealed; a Trap that could
    /// be activated now is, by its controller, resolving next with no
    /// response; one that couldn't is destroyed; another card stays Set
    /// (Bait Doll).
    ForceActivate = 0xDF, "force_activate", [];
    /// `levels_of(cards)`: their Levels, as a set: `select`'s count takes
    /// exactly one of them (Skull Lair).
    LevelsOf = 0xE0, "levels_of", [];
    /// `archetype("Archfiend")` in a filter: the card is an "Archfiend"
    /// card (`CardDb::is_archetype`). Pops the card.
    Archetype = 0xE1, "archetype", [Str];
    /// Monsters → the ones the user took control of, for good (no `until`:
    /// Possessed Dark Soul).
    TakeControlKeep = 0xE2, "take_control_keep", [];
    /// Monsters → the ones the user took control of, until the user's
    /// next End Phase: this turn's if it is the user's turn before its End
    /// Phase (`until = your_end_phase`: Electromagnetic Bagworm).
    TakeControlYours = 0xE3, "take_control_yours", [];
    /// A `summon_condition:` other than `special_only`: its kind
    /// (`summon_rule::*`) and a number for it (a Type's index).
    SummonRule = 0xE4, "summon_rule", [Smart, Code];
    /// `lp_amount(step, a, b, ...)` in a `cost:`: the LP amount the player
    /// chose as the card was activated, a multiple of `step` from `step` up
    /// to the first multiple at or above the largest of the numbers, and no
    /// more than their LP (Bark of Dark Ruler). Pops `count` numbers.
    LpAmount = 0xE5, "lp_amount", [Smart, Smart];
    /// → the LP its card's `lp_amount` cost paid (Bark of Dark Ruler).
    PaidLp = 0xE6, "paid_lp", [];
    /// Players → half of each LP cost the first paid in their last turn,
    /// rounded up, added together (Life Absorbing Machine).
    HalfLpPaid = 0xE7, "half_lp_paid_last_turn", [];
    /// Number, cards → whether some of the cards' Levels make exactly that
    /// number (The Puppet Magic of Dark Ruler).
    LevelSumPossible = 0xE8, "level_sum_possible", [];
    /// Number, cards → the cards the player picks whose Levels make exactly
    /// that number; none if no way (The Puppet Magic of Dark Ruler).
    SelectLevelSum = 0xE9, "select_level_sum", [];
    /// Face-down monsters can't be attacked this turn (A Feint Plan).
    FaceDownSafe = 0xEA, "face_down_cannot_be_attacked", [];
    /// → whether it is the Battle Step: an attack declared, not yet in the
    /// Damage Step (Spirit Ryu).
    BattleStep = 0xEB, "battle_step", [];
    /// Cards → each can attack twice this turn's Battle Phase (Gray Wing).
    ExtraAttack = 0xEC, "extra_attack", [];
    /// Players → the monsters of that Type (an index in `RACES`) the first
    /// discarded or Tributed this turn (Super Rejuvenation).
    DiscardedOrTributed = 0xED, "discarded_or_tributed", [Smart];
    /// Players: the card's `from: later;` effect resolves in this turn's
    /// End Phase (now, if it is the End Phase): Super Rejuvenation.
    LaterThisTurn = 0xEE, "at_end_phase_this_turn", [];
    /// The next Trap Card this effect Special Summons is a Normal Monster
    /// with these: Type, Attribute, Level, ATK, DEF (Embodiment of Apophis).
    AsTrapMonster = 0xEF, "as_trap_monster", [Smart, Smart, Smart, Smart, Smart];
    /// Monsters, an ATK and a DEF: their ATK/DEF become these, as their
    /// original ones, while they stay face-up (Twin-Headed Behemoth).
    SetBaseStats = 0xF0, "set_base_stats", [];
    /// Players: the card's `from: later;` effect resolves at the start of
    /// their next Draw Phase, before the draw, with no chain (Maharaghi).
    LaterDraw = 0xF1, "at_draw_phase", [];
    /// Monsters: each time one inflicts battle damage on the user's
    /// opponent this turn, the card's `from: registered;` effect
    /// activates, once however many copies (The Secret of the Bandit).
    RegisterBattleDamage = 0xF2, "register_battle_damage", [];
    /// The monsters that battle from now on this turn are destroyed at the
    /// end of the Battle Phase (After the Struggle).
    StruggleEnd = 0xF3, "destroy_battled_at_battle_end", [];
    /// Cards: each gets a counter that is removed instead of the card
    /// being destroyed by another card's effect (Magic Reflector).
    AddShield = 0xF4, "add_shield", [];
    /// Players: the battle damage they are about to take in this damage
    /// calculation (Nutrient Z).
    BattleDamageAmount = 0xF5, "battle_damage_amount", [];
    /// Whether it is Main Phase 1 (The Secret of the Bandit).
    InMainPhase1 = 0xF6, "main_phase_1", [];
    /// `both_players: true;`: either player can use this face-up card's
    /// effect, whoever controls it (Royal Oppression).
    BothPlayers = 0xF7, "both_players", [];
    /// `maintenance: true;`: a phase effect that applies with no chain, as
    /// a card's upkeep (Spirit's Invitation's 500 LP).
    Maintenance = 0xF8, "maintenance", [];
    /// `last_turn(kept)`: what Last Turn sets up after it resolves: the
    /// turn player's summon from the Deck, the battle with the monster
    /// kept, the End Phase's decision (rule `last-turn`).
    LastTurn = 0xF9, "last_turn", [];

    // Pharaonic Guardian and the promos before it (0x130 on).
    /// Monsters: their attacks pierce till the end of the turn (Exarion
    /// Universe).
    PiercingTurn = 0x130, "piercing_this_turn", [];
    /// Monsters: they can attack directly till the end of the turn, while
    /// their ATK is no more than this (0: whatever it is) (Secret Pass to
    /// the Treasures, Jowls of Dark Demise).
    DirectTurn = 0x131, "direct_attack_this_turn", [Smart];
    /// Each player's GY and Deck trade places (Exchange of the Spirit).
    SwapDeckGrave = 0x132, "swap_deck_and_graveyard", [];
    /// Players: each may activate 1 Trap Card from the hand this turn
    /// (Makyura the Destructor).
    TrapFromHand = 0x133, "trap_from_hand_this_turn", [];
    /// Monsters: this card destroys them in its controller's n-th Standby
    /// Phase from now, while both stay (Viser Des).
    Condemn = 0x134, "destroy_at_standby", [Smart];
    /// Players: each puts their face-down Defense Position monsters in any
    /// of the zones those are in (Wandering Mummy).
    RearrangeFaceDown = 0x135, "rearrange_face_down", [];
    /// Both players roll a die till one is lower: the player who lost, and
    /// `rolled()` is the winner's roll (Dice Jar).
    RollOff = 0x136, "roll_off", [];
    /// A die, rolled again while it shows this number (Needle Wall).
    RollDieAgain = 0x137, "roll_die_again", [Smart];
    /// A number: this card keeps it for `declared()` (Mirage of Nightmare).
    Remember = 0x138, "remember", [];
    /// The current attack becomes a direct attack (Toon Defense).
    MakeDirect = 0x139, "make_direct_attack", [];
    /// Set Spells and Traps can't be destroyed until the opponent's next
    /// End Phase (Timidity).
    ProtectSet = 0x13A, "protect_set_spell_traps", [];
    /// Cards that count turns: the count goes on by 1 (Pyro Clock of
    /// Destiny).
    AdvanceTurnCount = 0x13B, "advance_turn_count", [];
    /// Players, a number: they skip that many Draw Phases (Reckless Greed).
    SkipDraws = 0x13C, "skip_draw_phases", [];
    /// Cards into their owners' Decks face-up, shuffled (Pharaoh's
    /// Treasure).
    ToDeckFaceUp = 0x13D, "to_deck_face_up", [];
    /// Players: whether a Battle Phase of theirs can still come this turn,
    /// or is on (Secret Pass to the Treasures).
    BattleAhead = 0x13E, "can_battle", [];
    /// In `cost:`: 1 of 2 effects, by their labels, each offered only while
    /// its condition holds; `declared()` is which (0, 1) (Don Zaloog,
    /// Pyramid Energy).
    ChooseEffect = 0x13F, "choose_effect", [Str, Addr, Addr];
    /// A value `calls::QUERIES` names, its operands taken off the stack.
    Query = 0x140, "query", [Smart];
    /// An action `calls::ACTS` names, its operands taken off the stack.
    Act = 0x141, "act", [Smart];
    /// `damage_step: true;`: the effect can be used in damage calculation's
    /// window too, besides wherever it fits (Gravekeeper's Watcher).
    DamageStepToo = 0x142, "damage_step_too", [];
    /// `damage_calculation_boost(equipped, atk, def, if = <filter>)`: as
    /// damage calculation starts, the equipped monster gains it for that
    /// calculation while the filter holds for the monster it battles
    /// (Buster Rancher).
    CalcBoost = 0x143, "calc_boost", [Int32, Int32, Addr];
    /// `this_turn(<rule>(<filter>))`: the rule holds for the rest of the
    /// turn, whatever becomes of its card (Charm of Shabti, Meteorain).
    TurnRule = 0x144, "turn_rule", [Smart, Addr];
    /// `to_opponent: true;`: a summon procedure to the opponent's field
    /// (Lava Golem).
    ToOpponent = 0x145, "to_opponent", [];
    /// `ignores_graveyard_lock: true;`: Necrovalley doesn't negate it (Rite
    /// of Spirit).
    IgnoresGraveyardLock = 0x146, "ignores_graveyard_lock", [];
    /// `needs_zone: false;`: it can be used with no free Monster Zone, its
    /// own targets and conditions seeing to that (Relieve Monster).
    NoZoneNeeded = 0x147, "no_zone_needed", [];

    // Invader of Darkness and The Sanctuary in the Sky (0x160 on).
    /// A Ritual Monster in the hand: Ritual Summoned with Tributes whose
    /// Levels make exactly its Level (Earth Chant).
    /// `roll_die(by = $opp)`: a die the opponent rolls (Sixth Sense).
    RollDieByOpp = 0x161, "roll_die_by_opponent", [];

    // Soul of the Duelist (0x170 on).
    /// The `cost:` starts (1) or ends (0): its picks see monsters a Spell's
    /// effects don't (Level Up! sends Horus the Black Flame Dragon LV6).
    Paying = 0x170, "paying", [Smart];
    /// `$event.by`: the card that did it (the monster that destroyed
    /// `$event.card` by battle, the target of the declared attack), if it is
    /// still there. Only a sigil's or curse's.
    EventBy = 0x4000, "event_by", [];
    /// `$event.amount`: how much LP was paid, gained or lost, or how many
    /// cards were drawn. Only a sigil's or curse's.
    EventAmount = 0x4001, "event_amount", [];
    /// `at_most(n, max)`: pops both, pushes the lower. Only a sigil's or
    /// curse's (a boost's `max =`).
    AtMost = 0x4002, "at_most", [];
    /// `different(<race | attribute | name>, <cards>)`: how many different
    /// Types, Attributes or names those cards have. Only a sigil's or
    /// curse's.
    Different = 0x4003, "different", [Smart];

    // Rogue Mode's later cards (0x180 on).
    /// How many coins the effect tosses (`toss_coins(n)`, each
    /// `call_coin()`): Lucky Chance, Proton Blast answer them.
    Coins = 0x180, "coins", [Smart];
    /// Its resolution reads what its cost did (`$out`, `declared()`):
    /// Trap of Darkness can't use it (Burst Breath).
    CostFeeds = 0x181, "cost_feeds", [];
    /// It would Special Summon from a GY: what, and whose (`raises`).
    /// Will-o'-the-Wisp guards it.
    Raises = 0x182, "raises", [Smart];
}

/// What an effect that Special Summons may take from a GY (`Op::Raises`).
pub mod raises {
    /// A card it finds in its user's GY, or in their opponent's.
    pub const USER: u16 = 1;
    pub const OPP: u16 = 2;
    /// One it targets, the card its event is about, or itself: from the GY
    /// if it is there.
    pub const TARGET: u16 = 4;
    pub const EVENT: u16 = 8;
    pub const THIS: u16 = 16;
    /// In the GY its user's sigils use (`$user.sigil_graveyard`).
    pub const SIGILS: u16 = 32;
}

/// The functions of `Op::Query` and `Op::Act`, by their number: the name,
/// its operands and what it leaves. `p` players, `c` cards, `i` a number,
/// `b` a condition, `k` a card's name, `n` nothing.
pub mod calls {
    pub type Call = (&'static str, &'static str, char);

    /// Values: they change nothing.
    pub const QUERIES: &[Call] = &[
        // The link this card answers would surely make that player discard
        // (Gravekeeper's Watcher).
        ("would_discard", "p", 'b'),
        // ... would surely deal that player effect damage (Barrel Behind
        // the Door).
        ("would_damage", "p", 'b'),
        // How many of its controller's Standby Phases this card has been
        // face-up for, its effects negated or not (Wave-Motion Cannon).
        ("standby_phases", "", 'i'),
        // It is the first Standby Phase of the effect's user this Duel
        // (Twin Eyes).
        ("first_standby_phase", "", 'b'),
        // The Equip Spells of the monster `equip_spells_lost` is about that
        // are in the user's GY and can go to another monster of theirs.
        ("lost_equips", "", 'c'),
        // The card `remember_fallen` kept this turn, still in the GY.
        ("fallen", "", 'c'),
        // The cards a Ritual Spell Card its player activates finds its
        // Ritual Monster among: their hand, and what their sigils add
        // (Ritual Archive, Thousand-Hand Rite).
        ("ritual_sources", "", 'c'),
        // They could Fusion Summon some monster from their Extra Deck with
        // no materials (Fusion Gate).
        ("can_fusion_summon_without_materials", "", 'b'),
        // The battle damage they took this turn, all of it (Labyrinth
        // Bastion).
        ("battle_damage_this_turn", "p", 'i'),
        // What the run counted for this sigil in earlier Duels (Ritual Scar).
        ("carried", "", 'i'),
        // Spirit Mode: the Spell Counters on their Duel Spirit.
        ("spirit_counters", "p", 'i'),
        // How many more it can hold now (Conduit).
        ("spirit_counter_room", "p", 'i'),
        // How many of the Spell Counters a card of theirs removes from their
        // field can come from it (Ley Line; 0 without).
        ("spirit_counters_instead", "p", 'i'),
        // Spirit Mode: the coins they have now (Treasury).
        ("coins", "p", 'i'),
        // In a filter: a monster weak to an Attribute of one of those
        // monsters (Wanted Poster).
        ("weak_to", "cc", 'b'),
        // The Rank now of the group whose effect this is.
        ("rank", "", 'i'),
        // The Ranks of their active groups, added up (Shared Strength).
        ("total_ranks", "p", 'i'),
        // How many Spell Counters fewer their Duel Spirit's passive removes
        // (Quick Recall).
        ("passive_removes_fewer_by", "", 'i'),
        // Their Duel Spirit's passive can Special Summon from their GY too
        // (Second Order).
        ("passive_can_use_graveyard", "", 'b'),
        // Their sigils and groups use the opponent's GY and Deck (Vampire
        // Lord).
        ("sigils_use_opponents_graveyard", "", 'b'),
        // In a filter: an Equip Spell that fits one of those monsters; a
        // monster one of those Equip Spells fits (Armory).
        ("equips_one_of", "cc", 'b'),
        ("can_be_equipped_with", "cc", 'b'),
        // The Ritual Summons they performed this Duel.
        ("ritual_summons", "p", 'i'),
        // The number of this turn, both players' counted.
        ("turn_count", "", 'i'),
        // It is one of those players' turns.
        ("turn_of", "p", 'b'),
        // They can pay that much LP (always under Reversed Remedy).
        ("can_pay_lp", "pi", 'b'),
        // They paid LP for the first time this Duel just now (Solar
        // Covenant).
        ("first_lp_payment", "p", 'b'),
        // They declared an attack this turn (Quiet Library).
        ("declared_attack", "p", 'b'),
        // The first number doubled as many times as the second (Dark Snake
        // Syndrome).
        ("doubled", "ii", 'i'),
        // They Normal Summoned or Set a monster this turn (Lava Golem).
        ("normal_summoned", "p", 'b'),
        // What `declare_name` and `declare_number` declared.
        ("declared_name", "", 'k'),
        ("declared_number", "", 'i'),
        // The top of their Deck down to the first monster that can be
        // Normal Summoned or Set; the whole Deck without one (Reasoning).
        ("excavate_summonable", "p", 'c'),
        // The card `banish_face_down` banished for this card, while it is
        // there (Different Dimension Capsule).
        ("banished_by_this", "", 'c'),
        // The link this card answers targets exactly 1 card, a monster on
        // the field (Spell Shield Type-8).
        ("targets_one_monster", "", 'b'),
        // The monster nearest the bottom of their GY (Question).
        ("bottom_monster", "p", 'c'),
        // The Union Monsters equipped to these monsters by their own
        // effect.
        ("unions_on", "c", 'c'),
        // The cards linked to those (Battle-Scarred, for the Archfiend it is
        // on).
        ("linked_to", "c", 'c'),
        // The monsters this Union Monster could be equipped to now
        // (Formation Union).
        ("union_hosts", "c", 'c'),
        // The monster this card is equipped to, or was before its cost took
        // it away (Kiryu).
        ("host_before", "", 'c'),
        // How many cards the resolving effect targeted as it was activated,
        // gone or not: which of its modes was chosen (Dark Scorpion - Cliff
        // the Trap Remover: 0, the Deck mode).
        ("targets_chosen", "", 'i'),
        // Their Deck from the top down to the first Spell or Trap, or none
        // if it has none (Magical Merchant).
        ("excavate_spell_trap", "p", 'c'),
        // The highest Level among the monsters that went from their
        // Monster Zones to a GY this turn, as printed (A Deal with Dark
        // Ruler: 8 or more).
        ("highest_level_sent_to_graveyard", "p", 'i'),
        // The monsters this card banished with `banish_kept`, still banished
        // (Different Dimension Gate, from the GY too).
        ("kept_by_this", "", 'c'),
        // The monsters Tributed for this card's Tribute Summon, still the
        // cards in the GY they went to, once it left the field (Guardian
        // Tryce).
        ("tribute_materials", "", 'c'),
        // Its last battle damage was a direct attack's (Spirit Reaper).
        ("hit_directly", "", 'b'),
        // The ATK of the monster this card equips, but for this card's own
        // `damage_calculation_boost` (Buster Rancher).
        ("equipped_atk", "", 'i'),
        // They could Special Summon a monster now (Reasoning).
        ("can_special_summon", "p", 'b'),
        // This card is in its GY because their card effect sent it there,
        // from its owner's possession (Neko Mane King).
        ("sent_by_effect_of", "p", 'b'),
        // The battle damage just dealt to that player (Cestus of Dagla).
        ("battle_damage_dealt", "p", 'i'),
        // They activated a card or effect this turn (Chaos Emperor Dragon -
        // Envoy of the End).
        ("has_activated", "p", 'b'),
        // The last Spell Card this card got a counter for was theirs (Tower
        // of Babel).
        ("counted_spell_of", "p", 'b'),
        // How many cards were banished together, for `cards_banished()`
        // (Soul Absorption).
        ("cards_banished_count", "", 'i'),
        // It is their Draw Phase (Heart of the Underdog).
        ("draw_phase", "p", 'b'),
        // The counters this card had when it was destroyed (Balloon
        // Lizard).
        ("counters_when_destroyed", "", 'i'),
        // This card was destroyed by a card of theirs: the effect's, or the
        // monster it battled (Balloon Lizard, Atomic Firefly).
        ("destroyed_by_card_of", "p", 'b'),
        // The attack that destroyed this card found it face-down (Atomic
        // Firefly).
        ("destroyed_after_flip", "", 'b'),
        // The event's card (the monster this one destroyed, in the GY) was
        // found face-down by the attack that destroyed it (Legacy Hunter).
        ("event_destroyed_after_flip", "", 'b'),
        // The cards sent to a GY together, now there, that were destroyed
        // face-up on their side of the field (Backfire).
        ("face_up_destroyed", "p", 'c'),
        // The Equip Spells in their controller's GY that could be equipped
        // to these monsters (The Kick Man).
        ("equips_that_fit", "c", 'c'),
        // In the battle just fought, this card was the attack's target and
        // in Defense Position (Legendary Jujitsu Master).
        ("attacked_in_defense", "", 'b'),
        // The ATK of the attacker and the DEF of its target, as damage was
        // calculated (Two Thousand Needles).
        ("attacker_atk", "", 'i'),
        // A sigil's: the Level of their monster in the battle being fought,
        // until the end of the Damage Step, wherever it is by then; 0 with
        // none, or while it is face-down (Giant Slayers).
        ("battle_level", "p", 'i'),
        // `when(monster_destroyed(...))`: the DEF it had as it was destroyed
        // (Hornet Nest).
        ("event_def", "", 'i'),
        // `when(summoned(..., TRIBUTE))`: the ATK the monsters Tributed for it
        // had by `grow` (Beanstalk).
        ("tributed_growth", "", 'i'),
        ("defender_def", "", 'i'),
        // A monster of that name declared an attack this turn while they
        // controlled it, wherever it is now (Burst Stream of Destruction).
        ("has_attacked", "pk", 'b'),
        // How many cards of the last `discard` went to a GY, not elsewhere
        // (Beckoning Light under Banisher of the Light).
        ("discarded_to_graveyard", "", 'i'),
        // How many Level 2 or lower Normal Monsters of those players' were
        // destroyed by battle this turn (Human-Wave Tactics).
        ("low_normals_lost_in_battle", "p", 'i'),
        // What this card declared with `declare_second` (Abyssal
        // Designator's Type); -1 if nothing.
        ("declared_second", "", 'i'),
        // `listed_by(cards)`, in a filter: the card's name is one those
        // cards' `lists:` give (Level Up!: "listed in the sent monster's
        // text"). Compiled with the filter's card first.
        ("listed_by", "cc", 'b'),
        // A sigil's from here on. The user can Fusion Summon a Fusion
        // Monster with some of those cards (Fusion Time).
        ("can_fusion_summon", "c", 'b'),
        // They can Ritual Summon one of those cards, Tributing from their
        // hand and field (Silent Rite).
        ("can_ritual_summon", "c", 'b'),
        // They can Tribute Summon a Spirit monster from their hand by
        // banishing monsters from their GY as its Tributes, as this turn's
        // Normal Summon (Spirit Sanctuary).
        ("can_summon_spirit", "", 'b'),
        // `lists_as_material(card)`, in a filter: the Fusion Monster lists
        // that card as a Fusion Material (Dragon Blood Fusion). Compiled
        // with the filter's card first.
        ("lists_as_material", "cc", 'b'),
        // The Fusion Materials of the Fusion Summoned monster that just left
        // the field, now in the user's GY or banished (Oblivion Fusion
        // Destruction).
        ("materials_of_the_one_that_left", "", 'c'),
        // The activation that opened this window only draws cards: it does
        // nothing but draw, however it resolves (Muko).
        ("only_draws", "", 'b'),
        // A card's effect drew cards while this card was face-up this
        // turn: how many, for both players (Greed).
        ("effect_draws_counted", "", 'i'),
        // Flaming Eternity and the late 2004 promos: appended here.
        // The battle just fought: its attacker's ATK was higher than the DEF
        // of the Defense Position monster it attacked (Spiral Spear Strike).
        ("pierced", "", 'b'),
        // Its name is one of the Fusion Materials written on those cards
        // (Centrifugal Field). Compiled with the filter's card first.
        ("material_listed_on", "cc", 'b'),
        // One of those cards is in this card's `lists:` (Union Buster's
        // Union monsters). Compiled with the filter's card first.
        ("lists_name_of", "cc", 'b'),
        // The lower of two numbers (Infernal Flame Emperor: up to 5, and no
        // more than the Spells/Traps on the field).
        ("lower_of", "ii", 'i'),
        // Rogue Mode's later cards: appended here.
        // They Special Summoned a monster this turn (Card of Demise).
        ("special_summoned", "p", 'b'),
        // The card, a monster in a GY, was a face-up monster of that Type on
        // the field as it left it this turn (The World Tree: DNA Surgery
        // counts as the Type it declared there). Compiled with the card
        // first, then the Type.
        ("left_as_race", "ci", 'b'),
        // That player could Normal Summon or Set a monster from their hand
        // that needs that many Tributes, without them (Mausoleum of the
        // Emperor).
        ("can_summon_untributed", "pi", 'b'),
        // What the last Counter Trap of that player's that negated the
        // activation of an opponent's card or effect negated: 1 a Spell
        // Card, 2 a Trap Card, 4 a monster effect, added up; 0 once
        // claimed (Van'Dalgyon the Dark Dragon Lord).
        ("counter_negated_types", "p", 'i'),
        // Its player could Gemini Summon the face-up Gemini monster now: a
        // Normal Monster on the field, their Normal Summon unused and
        // allowed (Gigaplant).
        ("can_gemini_summon", "c", 'b'),
        // How many coins the effect of the chain link of that card tosses
        // (Lucky Chance, Proton Blast).
        ("link_coins", "c", 'i'),
        // The card of the chain link right below this one as it resolves,
        // if it is a monster effect that tosses 1 coin (Lucky Chance's
        // activation in answer to it).
        ("one_coin_monster_below", "", 'c'),
        // How many Heads the effect `after_coin_effects` answers tossed
        // (Proton Blast).
        ("coin_heads", "", 'i'),
        // The card of the effect `judges_opponent_effects` is about to let
        // resolve (Ms. Judge).
        ("judged_card", "", 'c'),
        // Spirit Mode's Dragon groups. The user's monsters that could use
        // Breath's effect on those cards, at the group's Rank now: none if
        // it can't destroy them.
        ("breathers", "c", 'c'),
        // The Spell/Trap Cards behind the monsters `monster_burnt` is about,
        // at Rank II those beside them too (Backdraft).
        ("behind_burnt", "", 'c'),
        // Dragonriders' effect can equip a focus monster of the user's to a
        // Dragon of theirs now.
        ("can_mount", "", 'b'),
        // What this sigil counted this Duel with `add_to_tally()`.
        ("tally", "", 'i'),
        // The monster `destroys_by_battle` is about was attacked, in Defense
        // Position.
        ("destroyed_in_defense", "", 'b'),
        // Of those Fusion Monsters in the Extra Deck, the ones the user could
        // Fusion Summon once the other cards have left (Ultimate Fusion).
        ("fusions_by", "cc", 'c'),
        // Those 2 cards, if one is a Dragon monster the user controls and the
        // other a Warrior monster they control or that rides it, with total
        // Levels of that much or more; else none (Gaia the Dragon Champion).
        ("gaia_and_his_mount", "c", 'c'),
        // The Rank of the user's Spelleater now: 0 while it isn't active.
        ("spelleater_rank", "", 'i'),
        // The user can use Spelleater's effect that applies a Spell Card's
        // now: its timing only.
        ("can_apply_swallowed", "", 'b'),
        // Of those Normal Spell Cards in a GY, the ones whose effect the user
        // could apply now, cost and all (Hiccup).
        ("appliable_spells", "c", 'c'),
        // The card activated answers a monster's Special Summon from the
        // user's GY, or an effect that would Special Summon one from there
        // (Will-o'-the-Wisp).
        ("answers_a_raise", "", 'b'),
    ];

    /// Actions: some wait for a player's answer.
    pub const ACTS: &[Call] = &[
        // Both players' LP change places (Reversal Quiz).
        ("swap_lp", "", 'n'),
        // The face-up monster selected: in the user's next turn, the first
        // Normal Summon of a monster 1 Level lower inflicts its Level x 500
        // damage to the opponent (Dora of Fate).
        ("dora_of_fate", "c", 'n'),
        // Face-up monsters' original ATK and DEF go up by these, till the
        // end of the turn (Thousand Energy, Triangle Power).
        ("boost_original_this_turn", "cii", 'n'),
        // Face-up monsters' original DEF becomes this till the end of the
        // turn (Curse of Anubis).
        ("original_def_this_turn", "ci", 'n'),
        // The damage the answered link would deal that player is dealt to
        // the other one (Barrel Behind the Door).
        ("reflect_effect_damage", "p", 'n'),
        // The answered link deals that player no damage (Trap of Board
        // Eraser).
        ("no_effect_damage", "p", 'n'),
        // Their hand size limit for the rest of the duel (Hieroglyph
        // Lithograph).
        ("hand_limit", "pi", 'n'),
        // Their face-up monsters are this Type till the End Phase (D.
        // Tribe).
        ("race_this_turn", "pi", 'n'),
        // They can't Normal Summon or Set for the rest of the turn (Lava
        // Golem).
        ("no_normal_summons", "p", 'n'),
        // They can't Normal Summon, Set or Special Summon in their next
        // turn (Non Aggression Area).
        ("no_summons_next_turn", "p", 'n'),
        // The turn goes on to its End Phase once the chain has resolved
        // (Neko Mane King).
        ("go_to_end_phase", "", 'n'),
        // Those monsters can't attack this turn (Tribute Doll).
        ("cannot_attack_this_turn", "c", 'n'),
        // Their original ATK is halved while they stay face-up (Adhesion
        // Trap Hole).
        ("halve_original_atk", "c", 'n'),
        // Their original ATK is halved till the end of the turn, after every
        // other change to it (Shrink).
        ("halve_original_atk_this_turn", "c", 'n'),
        // Banished face-down, kept for this card (Different Dimension
        // Capsule).
        ("banish_face_down", "c", 'n'),
        // That Union Monster is equipped to that monster, as by its own
        // effect.
        ("union_equip", "cc", 'n'),
        // A Token with the stats of that monster (Physical Double).
        ("summon_copy_token", "kc", 'c'),
        // That many dice, and the player keeps one result (Roulette
        // Barrel): the result kept.
        ("roll_and_choose", "i", 'i'),
        // That player declares a card name; 1: a Monster Card's only (Dark
        // Designator).
        ("declare_name", "pi", 'n'),
        // That player declares a number from the first to the second
        // (Reasoning).
        ("declare_number", "pii", 'n'),
        // As `union_equip`, by the effect of another card: the Union
        // Monster gets none of its own effects (Union Rider).
        ("equip_captive", "cc", 'n'),
        // Place that many Spell Counters on each of those cards, as many as
        // each can hold (Apprentice Magician, Magical Plant Mandragola).
        ("add_spell_counters", "ci", 'n'),
        // Remove that many Spell Counters from each of those cards (Royal
        // Magical Library's cost).
        ("remove_spell_counters", "ci", 'n'),
        // Remove that many Spell Counters from their field, its player
        // choosing from which cards as the card is activated: a cost, the
        // first step of one (Mega Ton Magical Cannon).
        ("remove_field_spell_counters", "pi", 'n'),
        // Place that many Spell Counters on their Duel Spirit, as many as it
        // can hold, or remove them from it (Spirit Mode).
        ("add_spirit_counters", "pi", 'n'),
        ("remove_spirit_counters", "pi", 'n'),
        // In `cost:`: they pay that many coins; with fewer the effect isn't
        // offered (Treasury).
        ("pay_coins", "pi", 'n'),
        // The sigil gives its player that many coins if they win the Duel,
        // no more than the second number in all (Prize Belt).
        ("coins_if_you_win", "ii", 'n'),
        // That Equip Spell in the Deck is equipped to that monster, as
        // `equip_from_graveyard` (Armory).
        ("equip_from_deck", "cc", 'n'),
        // In `cost:`: nothing is paid, but with none of those cards the
        // effect isn't offered (Reflection Mirror's "up to 2").
        ("needs", "c", 'n'),
        // Every Spell Counter on those cards (Exhausting Spell).
        ("clear_spell_counters", "c", 'n'),
        // Those monsters must attack this turn, if able (Amazoness
        // Archers; rule `must-attack`).
        ("must_attack_this_turn", "c", 'n'),
        // This turn the opponent's monsters must all attack, and only that
        // monster while it is on the field (Staunch Defender).
        ("must_attack_only", "c", 'n'),
        // Those monsters can attack each of the opponent's monsters once
        // this turn (Diffusion Wave-Motion).
        ("attack_all_this_turn", "c", 'n'),
        // Their controller's other monsters can't attack this turn
        // (Diffusion Wave-Motion).
        ("only_attacker_this_turn", "c", 'n'),
        // Those two monsters' original ATK switch till the end of the turn
        // (Amazoness Spellcaster).
        ("swap_original_atk", "cc", 'n'),
        // Their DEF becomes the number till the end of the turn (Unity).
        ("set_def_this_turn", "ci", 'n'),
        // Each player's LP become half both players' LP added up (Yu-Jo
        // Friendship): neither damage nor a gain.
        ("share_lp", "", 'n'),
        // The monsters now in their hands are n Levels lower (not below 1)
        // for the rest of the turn, there and once Summoned (Cost Down).
        ("lower_hand_levels_this_turn", "pi", 'n'),
        // Double Spell: that Spell in the opponent's GY goes to the user's
        // field if it stays there, and once this link has resolved, its
        // user uses its effect with no chain.
        ("copy_spell", "c", 'n'),
        // Guardian Elma: that Equip Spell from a GY is equipped to the
        // monster, as its own resolution would (not activated).
        ("equip_from_graveyard", "cc", 'n'),
        // Those cards can't be activated this turn (Fairy of the Spring).
        ("no_activation_this_turn", "c", 'n'),
        // Banish those monsters, kept for this card to return them
        // (Different Dimension Gate).
        ("banish_kept", "c", 'c'),
        // Banish those monsters till the start of this turn's End Phase,
        // when they go back to the field (Interdimensional Matter
        // Transporter).
        ("banish_until_end_phase", "c", 'c'),
        // Those kept monsters go back to the field they left, in the
        // position they had (Different Dimension Gate).
        ("return_to_field", "c", 'n'),
        // Those monsters go back to the Extra Deck at the start of this
        // turn's End Phase, with no chain (Magical Scientist).
        ("to_extra_deck_at_end_phase", "c", 'n'),
        // Those monsters can't attack directly while they stay on the
        // field (Magical Scientist's).
        ("cannot_attack_directly", "c", 'n'),
        // The monsters they destroy by battle this turn have their effects
        // negated, and can't activate them (Diffusion Wave-Motion).
        ("negate_destroyed_this_turn", "c", 'n'),
        // That many counters go from each of those cards; as a cost it
        // can't be paid with fewer (Legendary Flame Lord).
        ("remove_counters", "ci", 'n'),
        // Those monsters can't be Tributed while they stay on the field
        // (Archfiend's Roar).
        ("cannot_be_tributed", "c", 'n'),
        // Those monsters can't attack while they stay face-up on the field
        // (Silent Doom).
        ("cannot_attack_while_face_up", "c", 'n'),
        // Those face-up monsters inflict piercing battle damage, or can't be
        // destroyed by battle, while they stay face-up on the field (Pure
        // Chaos).
        ("piercing_while_face_up", "c", 'n'),
        ("battle_proof_while_face_up", "c", 'n'),
        // They can't activate any other card or effect for the rest of the
        // turn. In `cost:`, an oath (Chaos Emperor Dragon).
        ("no_activations", "p", 'n'),
        // They can't activate monster effects for the rest of the turn
        // (Judgment of the Pharaoh).
        ("no_monster_effects", "p", 'n'),
        // They can't activate Spell or Trap Cards, or the effects of face-up
        // ones, for the rest of the turn; they can still Set them (Sasuke
        // Samurai #2).
        ("no_spell_trap_activations", "p", 'n'),
        // They can't Set Spells or Traps for the rest of the turn (Judgment
        // of the Pharaoh).
        ("no_spell_trap_sets", "p", 'n'),
        // The Spells and Traps they have on the field are negated for the
        // rest of the turn (Judgment of the Pharaoh).
        ("negate_spell_traps_this_turn", "p", 'n'),
        // Their monsters on the field, and monster effects of theirs already
        // on the chain, are negated for the rest of the turn (Judgment of the
        // Pharaoh).
        ("negate_monsters_this_turn", "p", 'n'),
        // They can't activate cards with those cards' names for the rest of
        // the Duel (Cursed Seal of the Forbidden Spell).
        ("forbid_names", "pc", 'n'),
        // They win at the end of the 20th turn, this one the 1st (Final
        // Countdown).
        ("final_countdown", "p", 'n'),
        ("final_countdown_after", "pi", 'n'),
        // Once this turn, they may have a die roll, either player's, rolled
        // again (Dice Re-Roll).
        ("redo_dice_this_turn", "p", 'n'),
        // The battle damage those monsters deal by attacking directly this
        // turn becomes that much (Dark Scorpion Combination).
        ("direct_damage_becomes", "ci", 'n'),
        // The first cards are destroyed when the others are destroyed and
        // sent to the GY (Cloning's Token).
        ("destroyed_along_with", "cc", 'n'),
        // `summon_copy_token(..., original = true)`: with the monster's
        // original Type, Attribute, Level, ATK and DEF (Cloning).
        ("summon_original_token", "kc", 'c'),
        // They can't activate Spell Cards until the end of the next turn
        // (Sonic Jammer).
        ("no_spell_cards", "p", 'n'),
        // Both players' LP become 0 (Self-Destruct Button).
        ("lp_become_zero", "", 'n'),
        // Their ATK and DEF change places until the end of the opponent's
        // next turn, while this card is face-up (Weapon Change).
        ("switch_stats_while_face_up", "c", 'n'),
        // If the opponent's monsters attack this turn, they must attack
        // that monster, while it stays on the field; no monster must attack
        // (Taunt).
        ("attack_only_this_turn", "c", 'n'),
        // Their monsters' attacks become direct attacks this turn, the one
        // under way too (Absolute End).
        ("attacks_become_direct", "p", 'n'),
        // The effects of Defense Position monsters are negated for the rest
        // of the turn (Gorgon's Eye).
        ("negate_defense_position_this_turn", "", 'n'),
        // They take no damage from their opponent's cards for the rest of
        // the turn (Hallowed Life Barrier).
        ("no_damage_from_opponent_this_turn", "p", 'n'),
        // That monster can attack again in a row: once more, if its next
        // attack is the next one declared (Element Dragon).
        ("attack_again", "c", 'n'),
        // The activation this card answers: the cards it would draw are
        // sent from the Deck to the GY instead, not drawn (Muko).
        ("draws_go_to_graveyard", "", 'n'),
        // Each player takes n for each card a card's effect drew them while
        // this card was face-up this turn, at the same time (Greed).
        ("greed_damage", "i", 'n'),
        // A sigil's from here on. Fusion Summon: the player picks the
        // Fusion Monster, then its Fusion Materials among those cards, sent
        // to the GY (Fusion Time) ...
        ("fusion_summon_with", "c", 'c'),
        // ... or banished (Soul Fusion).
        ("fusion_summon_banishing", "c", 'c'),
        // The player picks a Fusion Monster in their Extra Deck and Fusion
        // Summons it with no materials (Fusion Gate).
        ("fusion_summon_without_materials", "", 'n'),
        // Ritual Summon one of those cards: the player picks it, its
        // Tributes from their hand and field, and its position (Silent
        // Rite).
        ("ritual_summon_from", "c", 'c'),
        // Tribute Summon a Spirit monster from the hand: the player picks
        // it and the monsters in their GY banished as its Tributes (Spirit
        // Sanctuary).
        ("tribute_summon_spirit", "", 'n'),
        // Those monsters are unaffected by other cards' effects till the
        // end of the opponent's next turn (Blue-Eyes Radiance).
        ("unaffected_until_opponents_turn_ends", "c", 'n'),
        // Till the end of this turn, the second card's monster is also
        // treated as the first Fusion Material the first card lists, the
        // third's as the second (Tainted Goddess' Blessing).
        ("treat_as_materials", "ccc", 'n'),
        // Those monsters' name and original ATK/DEF become the second
        // card's till the end of this turn (Mimicry).
        ("copy_monster_this_turn", "cc", 'n'),
        // ... and their Level, while they stay face-up (Perfect
        // Adaptation).
        ("copy_monster", "cc", 'n'),
        // Those monsters' name, Types, Attributes, Level and original
        // ATK/DEF become the face-up second one's this turn (Scapegoat
        // Pasture).
        ("become_monster_this_turn", "cc", 'n'),
        // What the next `summon_tokens` gives its Tokens (its options).
        ("next_token_stats", "ii", 'n'),
        ("next_token_level", "i", 'n'),
        ("next_token_race", "c", 'n'),
        ("next_token_attribute", "c", 'n'),
        ("next_token_leave_damage", "i", 'n'),
        // Those monsters used the effect the sigil gives each of them this
        // turn (Jin Trio; the filter `gift_unused`).
        ("use_gift", "c", 'n'),
        // This turn's normal draw isn't conducted (Destiny Draw).
        ("give_up_normal_draw", "", 'n'),
        // One of that card, from outside the Duel, is shuffled into their
        // Deck (Parasite Infestation).
        ("shuffle_in_from_outside", "kp", 'n'),
        // A random "Guardian" monster and the Equip Spell it needs go to
        // their hand (Guardian's Armory).
        ("add_guardian_and_its_card", "p", 'n'),
        // That Field Spell is activated from the Deck, as a chain of its
        // own once this one is done (Heavenly Court).
        ("activate_field_spell", "c", 'n'),
        // The sigil deals them that much damage, the second number more for
        // each time it did, and what it stopped since (Doomsday Clock).
        ("clock_strikes", "pii", 'n'),
        // A copy of each of those cards, from outside the Duel, goes to the
        // user's hand (Echo Glass).
        ("add_copy_from_outside", "c", 'n'),
        // A copy of the first of those monsters, from outside the Duel, is
        // Special Summoned to the user's field, whatever its Summoning
        // conditions; its player chooses the position (Copycat Mirror).
        ("summon_copy_from_outside", "c", 'n'),
        // The user may equip each of those Equip Spells in their GY to a
        // monster they control that it fits, one at a time (Inherited
        // Blade).
        ("carry_equips", "c", 'n'),
        // The first of those cards that is in the user's GY is the turn's
        // fallen one, unless there was one (Undying Legion).
        ("remember_fallen", "c", 'n'),
        // Those players can't activate cards or effects with those cards'
        // names for the rest of the Duel (Royal Guard).
        ("lock_names", "pc", 'n'),
        // Those monsters can't be destroyed by card effects until the end of
        // the user's next Standby Phase (Seal of the Sun).
        ("effect_proof_until_standby_phase_ends", "c", 'n'),
        // "Pandemonium" spares this card's player that much LP
        // (`archfiend_upkeep`).
        ("cost_prevented", "i", 'n'),
        // They can't activate Trap Cards for the rest of the turn; the
        // effects of face-up ones are used still (Forced Ceasefire,
        // Triangle Ecstasy Spark).
        ("no_trap_cards", "p", 'n'),
        // The Traps they have on the field are negated for the rest of the
        // turn, later ones too (Triangle Ecstasy Spark).
        ("negate_traps_this_turn", "p", 'n'),
        // Those monsters can't declare an attack in their controller's next
        // n turns, this one counting first if it is theirs (Harpie Lady 3).
        ("cannot_attack_turns", "ci", 'n'),
        // They can't declare an attack in their next turn (Teva).
        ("no_attacks_next_turn", "p", 'n'),
        // Their monsters with that name, those that come later too, have that
        // ATK until the end of the turn (Mokey Mokey Smackdown).
        ("atk_by_name_this_turn", "pki", 'n'),
        // They take no effect damage for the rest of the turn (Pikeru's Circle
        // of Enchantment).
        ("no_effect_damage_this_turn", "p", 'n'),
        // Those face-up cards can't be activated for as long as this card
        // stays face-up on the field (Xing Zhen Hu).
        ("lock_activation", "c", 'n'),
        ("copy_chained_spell", "p", 'n'),
        // Flaming Eternity and the late 2004 promos: appended here.
        // Control of each of those monsters goes back to its owner, face-up
        // or face-down, once (Owner's Seal).
        ("return_control_to_owners", "c", 'n'),
        // Those players can't draw during their next Draw Phase (Penalty
        // Game!).
        ("no_draw_next_draw_phase", "p", 'n'),
        // The battle damage those players take in this battle is doubled
        // (Cross Counter).
        ("double_battle_damage_to", "p", 'n'),
        // The monster gains the total ATK of the controller's other face-up
        // Attack Position monsters from the start of the Battle Phase, and
        // inflicts no battle damage; those others can't attack (Union
        // Attack).
        ("union_attack", "c", 'n'),
        // Those monsters can't be Tributed for the rest of this turn, even if
        // control of them changes (Mind Control).
        ("cannot_be_tributed_this_turn", "c", 'n'),
        // Later cards Rogue Mode uses (series 3 to 5): appended here.
        // The cards those players draw until the end of their `turns`th turn
        // from now (this one counting first if it is theirs) are looked at by
        // the user, and the monsters among them with that ATK or less are
        // destroyed: players, ATK, turns (Deck Devastation Virus).
        ("watch_draws", "pii", 'n'),
        // The Level of those cards in the hand or face-up on the field is
        // that number until the end of the turn (Level Conversion Lab).
        ("set_level_this_turn", "ci", 'n'),
        // `grow(cards, n, max)`: those face-up monsters gain `n` ATK while
        // they stay face-up, each `max` in all by this (Beanstalk).
        ("grow", "cii", 'n'),
        // Those face-down monsters, if they were Flip Summoned this turn, can
        // be Flip Summoned again (Jack-in-the-Box).
        ("flip_summonable_again", "c", 'n'),
        // Those face-up monsters are banished when they leave the field
        // (Graverise).
        ("banish_when_it_leaves", "c", 'n'),
        // Those face-up monsters are treated as that Type besides their own
        // (Outbreak).
        ("also_treated_as", "ci", 'n'),
        // `no_spell_trap_activations_for(players, n)`: those players can't
        // activate Spell or Trap Cards from now to the end of their n-th
        // turn (this turn too, if it is theirs): The Wicked Avatar.
        ("no_spell_trap_activations_for", "pi", 'n'),
        // Rogue Mode's later cards: appended here.
        // They can't Special Summon for the rest of the turn (Card of Demise).
        ("no_special_summons_this_turn", "p", 'n'),
        // The face-up monsters gain 1 Level, for as long as they stay on the
        // field (Ancient Dragon).
        ("raise_level", "c", 'n'),
        // They take no damage, battle or effect, for the rest of the turn
        // (Card of Demise).
        ("no_damage_this_turn", "p", 'n'),
        // They can't Normal Summon or Flip Summon for the rest of the turn;
        // they can still Normal Set and Special Summon (Tour of Doom).
        ("no_normal_or_flip_summons", "p", 'n'),
        // The same, in each one's next turn (Tour of Doom).
        ("no_normal_or_flip_summons_next_turn", "p", 'n'),
        // As `banish_until_end_phase`; as each comes back its ATK is doubled
        // (what it gains later isn't) and it is destroyed in its
        // controller's next Standby Phase, no chain (Cybernetic Zone).
        ("banish_until_end_phase_doubled", "c", 'c'),
        // Immediately after the effect resolves, that player Normal Summons
        // or Sets a monster from their hand that needs that many Tributes,
        // without Tributing, as their Normal Summon/Set (Mausoleum of the
        // Emperor).
        ("normal_summon_untributed", "pi", 'n'),
        // Only one card uses what that player's Counter Trap negated
        // (Van'Dalgyon the Dark Dragon Lord: one copy, however many).
        ("claim_counter_negation", "p", 'n'),
        // Gemini Summon: the face-up Gemini monster is Normal Summoned
        // again, as its player's Normal Summon, and becomes an Effect
        // Monster (Gigaplant).
        ("gemini_summon", "c", 'n'),
        // Once this turn, their Fusion Summon of a Machine Fusion Monster
        // can take monsters from their GY as materials, all its materials
        // then banished (Cybernetic Fusion Support).
        ("fusion_support", "p", 'n'),
        // The player's call for the 1 coin the effect of the chain link of
        // that card tosses: right, they draw 1 once that effect has
        // resolved (Lucky Chance). The number: 0 Heads, 1 Tails.
        ("lucky_call", "ci", 'n'),
        // Every coin the effect of the chain link of that card tosses is
        // Heads (Proton Blast).
        ("all_heads", "c", 'n'),
        // The next Trap Card this effect Special Summons as a monster is
        // named that, face-down too (Tiki Peace).
        ("name_next_trap_monster", "k", 'n'),
        // Spirit Mode's Dragon groups. The user picks the monsters that use
        // Breath's effect on those targets: the targets it destroys.
        ("breathe", "c", 'c'),
        // The cards behind one of the monsters `monster_burnt` is about: the
        // user says which, if there are several (Backdraft).
        ("burnt_column", "", 'c'),
        // Those cards' zones, or those of the monsters `monster_burnt` is
        // about, can't be used till the end of the opponent's next turn.
        ("close_zones", "c", 'n'),
        ("close_burnt_zones", "", 'n'),
        // That Spell/Trap Card goes to another free zone of its controller's:
        // the user says which (Crosswind).
        ("move_to_another_zone", "c", 'n'),
        // The user picks a Dragon monster of theirs, then the focus monster
        // (with Two-Seat Saddle, monsters) equipped to it.
        ("mount_rider", "", 'n'),
        // The user Fusion Summons one of those Fusion Monsters, with no
        // Fusion Materials (Ultimate Fusion).
        ("fusion_summon_one_of", "c", 'n'),
        // 1 more for `tally()`.
        ("add_to_tally", "", 'n'),
        // The user picks the other Dragon monster that focus monster goes to
        // (Reins).
        ("change_mount", "c", 'n'),
        // The user says which of their Dragons is equipped with the Normal
        // Spell Card that just resolved, or none: it goes to the GY.
        ("swallow_spell", "c", 'n'),
        // That Spell Card is equipped to that monster by Spelleater's effect
        // (Midnight Snack).
        ("equip_swallowed", "cc", 'n'),
        // The user applies the effect of that Normal Spell Card in a GY,
        // cost and all, right after this effect (Hiccup).
        ("apply_spell", "c", 'n'),
    ];

    /// `Op::Query`'s number of `name`.
    pub fn query(name: &str) -> u16 {
        QUERIES.iter().position(|c| c.0 == name).expect("a query") as u16
    }
}

/// `Op::SummonRule`'s kinds.
pub mod summon_rule {
    /// `not_from_graveyard`: it can't be Special Summoned from the GY
    /// (Dark Ruler Ha Des).
    pub const NOT_FROM_GRAVEYARD: u16 = 1;
    /// `tribute_from_graveyard(DRAGON)`: Special Summoning it from the GY,
    /// the summoning player Tributes 1 monster of that Type they control
    /// as it is summoned, or it can't be (Tyrant Dragon).
    pub const TRIBUTE_FROM_GRAVEYARD: u16 = 2;
    /// `no_normal_summon_while_controlling`: it can't be Normal Summoned
    /// while its player controls a monster; it can still be Set (Cave
    /// Dragon).
    pub const NO_NORMAL_SUMMON_WITH_MONSTER: u16 = 3;
    /// `materials_only`: a Fusion Summon of it uses only its listed
    /// materials, no substitute (Dark Balter the Terrible).
    pub const MATERIALS_ONLY: u16 = 4;
    /// `no_special_summon`: it can't be Special Summoned at all (the
    /// Spirit monsters).
    pub const NO_SPECIAL_SUMMON: u16 = 5;
    /// `set_only`: it can't be Normal Summoned face-up, only Normal Set
    /// (Mystic Swordsman LV4).
    pub const SET_ONLY: u16 = 8;
    /// `no_set`: it can't be Normal Set (the Egyptian Gods).
    pub const NO_SET: u16 = 9;
    /// `unnegatable_summon`: its Normal Summon can't be negated (the
    /// Egyptian Gods).
    pub const UNNEGATABLE_SUMMON: u16 = 10;
    /// `no_answers_on_summon`: when it is Normal Summoned, no cards or
    /// effects can be activated; `no_answers_on_summon(own)`: but its own,
    /// and nothing else till that chain ends (The Winged Dragon of Ra).
    pub const NO_ANSWERS_ON_SUMMON: u16 = 11;
    /// `no_summon_without_archfiend`: it can't be Normal or Flip Summoned
    /// unless its player controls a face-up "Archfiend" monster; it can be
    /// Set (Terrorking Archfiend).
    pub const NEEDS_ARCHFIEND: u16 = 6;
    /// `no_revival`: only its own summon procedure (or the card
    /// `special_only(by = ...)` names) Special Summons it, even after that
    /// (Chaos Emperor Dragon, Dark Magician Knight).
    pub const NO_REVIVAL: u16 = 7;
    /// `must_tribute(3, DRAGON)`: Tribute Summoned or Set only by Tributing
    /// that many monsters of the Type (Victory Dragon). The Type's index,
    /// the count from bit 8 up.
    /// `must_tribute(3, monster)`: any monsters, the Type byte 0xFF (The
    /// Wicked Gods).
    pub const MUST_TRIBUTE: u16 = 65;
    pub const ANY_MONSTER: u32 = 0xFF;
    /// `can_tribute(3, monster | spell_trap)`: it may be Tribute Summoned
    /// (not Set) by Tributing that many, while the opponent controls a
    /// monster (`EXTRA_FOR_MONSTERS`) or a Spell or Trap (Gilford the
    /// Lightning, Moisture Creature). The number, then `<< 8` for which.
    pub const EXTRA_TRIBUTES: u16 = 60;
    pub const EXTRA_FOR_MONSTERS: u32 = 0;
    pub const EXTRA_FOR_SPELL_TRAPS: u32 = 1;
    /// `fusion_only`: it must be Fusion Summoned; no other effect summons
    /// it before that (Five-Headed Dragon).
    pub const FUSION_ONLY: u16 = 61;
    /// `material_type(DRAGON, 5)`: its materials are that many monsters of
    /// the Type, no substitute (Five-Headed Dragon). The number is the
    /// Type's index, the count from bit 8 up.
    pub const MATERIAL_TYPE: u16 = 62;
    /// `control_face_up(butterfly_dagger_elma)`: it can't be Normal, Flip or
    /// Special Summoned unless its summoner controls a face-up card of that
    /// name; it can still be Set (the Guardians of Power of the Guardian,
    /// rule `guardian-summons`). The number is the card's code.
    pub const CONTROL_FACE_UP: u16 = 63;
    /// `fusion_summon_only`: it must be Fusion Summoned, and can never be
    /// Special Summoned otherwise, not even after (Dark Paladin).
    pub const FUSION_SUMMON_ONLY: u16 = 64;
    /// `own_procedure_only`: nothing but its own `summon { ... }` summons
    /// it, even once it was (Archlord Zerato: "Cannot be Special Summoned
    /// by other ways").
    pub const OWN_PROCEDURE_ONLY: u16 = 66;
}

/// `Op::Declare`'s kinds.
pub mod declare {
    pub const RACE: u16 = 1;
    pub const ATTRIBUTE: u16 = 2;
    pub const OPTION: u16 = 3;
    /// Any card name (Prohibition): this card keeps it.
    pub const CARD_NAME: u16 = 4;
    /// A Level of a face-up monster on the field, up to a maximum taken
    /// from the stack (Skull Lair: `declare(level, max = n)`).
    pub const LEVEL: u16 = 5;
    /// A number from 1 up to a maximum taken from the stack, the targets
    /// chosen for the card allowing it (Blast Magician: `declare(count, max =
    /// this.spell_counters)`; `declared()` is the number).
    pub const COUNT: u16 = 6;
    /// OR'd in: the player declares 2, and the opponent picks 1 of them
    /// (Earthshaker: `declare(attribute, pick = 2, by = $opp)`).
    pub const PAIR_BY_OPP: u16 = 0x10;
    /// The opponent declares it (Ordeal of a Traveler).
    pub const BY_OPP: u16 = 0x20;
    /// `declare_second(...)`: the card keeps it apart from its first
    /// declaration, for `declared_second()` (Abyssal Designator).
    pub const SECOND: u16 = 0x40;
    /// `declare(any_attribute)`, `declare(any_race)`: DIVINE and
    /// Divine-Beast can be declared too (Abyssal Designator).
    pub const ANY: u16 = 0x80;
}

/// `Op::Rule`'s kinds.
pub mod rule {
    /// `double_tribute(<filter>)`: this monster can be 2 Tributes for the
    /// Tribute Summon or Set of a monster it holds for (Kaiser Sea Horse:
    /// `attribute == LIGHT`).
    pub const DOUBLE_TRIBUTE: u16 = 60;
    /// `original_stats_while(<atk>, <def>, <condition>)`: the condition; the
    /// numbers are in `continuous::ORIGINAL_STATS` (Arsenal Bug).
    pub const ORIGINAL_STATS_WHILE: u16 = 61;
    /// `destroy_in_standby(<condition>)`: this card is destroyed, with no
    /// chain, in its controller's Standby Phase if it holds (Bottomless
    /// Shifting Sand).
    pub const DESTROY_IN_STANDBY: u16 = 62;
    /// `unaffected_by_spells(<condition>)`: while it holds, this monster is
    /// unaffected by Spell effects (Deepsea Warrior with "Umi").
    pub const SPELL_IMMUNE: u16 = 4;
    /// `cannot_be_attacked(<condition>)`: while it holds, this monster
    /// can't be attacked (The Legendary Fisherman with "Umi").
    pub const NOT_ATTACKED: u16 = 5;
    /// `cannot_change_position(<filter>)`: their controllers can't change
    /// their battle positions (Thousand-Eyes Restrict).
    pub const NO_POSITION_CHANGE: u16 = 3;
    /// `negate(<filter>)`: the effects of face-up cards it holds for are
    /// negated (Jinzo's Traps, Imperial Order's Spells).
    pub const NEGATE: u16 = 1;
    /// `cannot_activate(<filter>)`: cards it holds for, and their effects,
    /// can't be activated (Jinzo's Traps).
    pub const NO_ACTIVATION: u16 = 2;
    /// `send_to_graveyard(<filter>)`: monsters it holds for are sent to the
    /// GY whenever the rules are checked (Call of Darkness).
    pub const SEND_TO_GRAVE: u16 = 6;
    /// `keep_counters_while(<condition>)`: this card's counters are
    /// removed whenever the rules are checked and it doesn't hold
    /// (Pumpking the King of Ghosts without "Castle of Dark Illusions").
    pub const KEEP_COUNTERS: u16 = 7;
    /// `direct_attack_if(<condition>)`: while it holds, this monster can
    /// attack directly (Alligator's Sword Dragon).
    pub const DIRECT_ATTACK_IF: u16 = 8;
    /// `cannot_be_destroyed_by_battle(<condition>)`: while it holds, this
    /// monster isn't destroyed by battle (Rocket Warrior during its
    /// controller's Battle Phase).
    pub const BATTLE_PROOF: u16 = 9;
    /// `no_damage_from_battle(<condition>)`: while it holds, this monster's
    /// controller takes no battle damage from battles involving it (Rocket
    /// Warrior).
    pub const NO_DAMAGE_FROM_BATTLE: u16 = 10;
    /// `no_damage_from_attacks(<condition>)`: while it holds, this card's
    /// controller takes no battle damage from the opponent's attacking
    /// monsters (Tornado Wall).
    pub const NO_DAMAGE_FROM_ATTACKS: u16 = 11;
    /// `destroy_unless(<condition>)`: this card is destroyed whenever it
    /// doesn't hold (Tornado Wall without "Umi").
    pub const DESTROY_UNLESS: u16 = 12;
    /// `cannot_be_targeted(<filter>)`: the cards on the field it holds for
    /// can't be targeted by card effects (Lord of D.).
    pub const UNTARGETABLE: u16 = 13;
    /// `destroy_flip_summoned(<filter>)`: a monster it holds for is
    /// destroyed as its Flip Summon succeeds, its effects not started
    /// (Goblin Fan).
    pub const DESTROY_FLIP_SUMMONED: u16 = 14;
    /// `leave_together(<filter>)`: this card and the face-up cards of its
    /// controller's it holds for are one group; when any of them leaves the
    /// field, the rest are sent to the GY, with no chain (Destiny Board
    /// and the "Spirit Message" cards).
    pub const LEAVE_TOGETHER: u16 = 15;
    /// `negate_battle_destroyed(<filter>)`: a monster destroyed by battle
    /// that it holds for (with `$event.card` the monster that destroyed
    /// it) has its effects negated, on the field and in the GY, until it
    /// leaves the GY (Dark Ruler Ha Des, Twin-Headed Wolf, Dark Balter the
    /// Terrible).
    pub const NEGATE_BATTLE_DESTROYED: u16 = 16;
    /// `negate_spells_targeting(<filter>)`: a Spell effect that targets a
    /// face-up monster it holds for is negated as it resolves, and the
    /// Spell Card destroyed (Freed the Matchless General, Frontier
    /// Wiseman, Ryu Senshi).
    pub const NEGATE_SPELLS_TARGETING: u16 = 17;
    /// `negate_traps_targeting(<filter>)`: the same for Trap effects
    /// (Tyrant Dragon, Fiend Skull Dragon).
    pub const NEGATE_TRAPS_TARGETING: u16 = 18;
    /// `piercing(<filter>)`: monsters it holds for inflict piercing battle
    /// damage (Dragon's Rage: `race == DRAGON & controlled`).
    pub const PIERCING_IF: u16 = 19;
    /// `banish_battle_destroyed(<filter>)`: a monster destroyed by battle
    /// with a monster it holds for is banished instead of going to the GY
    /// (Lesser Fiend: `this_card`).
    pub const BANISH_BATTLE_DESTROYED: u16 = 20;
    /// `opponent_cannot_attack(<filter>)`: the controller's opponent can't
    /// target the monsters it holds for with attacks (Marauding Captain:
    /// `face_up & race == WARRIOR & controlled & !this_card`).
    pub const NO_ATTACK_TARGET: u16 = 22;
    /// `second_attack_if_monster(<filter>)`: the monsters it holds for can
    /// attack twice each Battle Phase while the opponent controls a monster
    /// (Tyrant Dragon).
    pub const SECOND_ATTACK_IF_MONSTER: u16 = 23;
    /// `no_spirit_return(<filter>)`: the Spirit monsters it holds for
    /// don't return to the hand in the End Phase (Spiritual Energy Settle
    /// Machine: `spirit`).
    pub const NO_SPIRIT_RETURN: u16 = 24;
    /// `choose_attack_targets(<filter>)`: the controller picks the attack
    /// target of each attack by a monster it holds for (Patrician of
    /// Darkness: `!controlled`).
    pub const CHOOSE_ATTACK_TARGETS: u16 = 25;
    /// `direct_attack_only(<filter>)`: the monsters it holds for can only
    /// attack directly, whatever the opponent controls (Inaba White
    /// Rabbit: `this_card`).
    pub const DIRECT_ATTACK_ONLY: u16 = 26;
    /// `halve_battle_damage(<filter>)`: the battle damage the monsters it
    /// holds for inflict on the opponent is halved, rounded up (Susa
    /// Soldier: `this_card`).
    pub const HALVE_BATTLE_DAMAGE: u16 = 27;
    /// `attack_all(<filter>)`: the monsters it holds for can attack each
    /// monster the opponent controls once each Battle Phase (Asura Priest).
    pub const ATTACK_ALL: u16 = 28;
    /// `cannot_be_destroyed_by_targeting(<filter>)`: the monsters it holds
    /// for aren't destroyed by an effect that targets them (Heart of Clear
    /// Water: `equipped`).
    pub const TARGETED_DESTROY_PROOF: u16 = 29;
    /// `cannot_be_destroyed_by_effects(<filter>)`: the cards it holds for
    /// aren't destroyed by card effects (Fusion Sword Murasame Blade,
    /// while equipped: `this_card & equip_card`).
    pub const EFFECT_DESTROY_PROOF: u16 = 30;
    /// `lower_level(<filter>)`: the monsters it holds for, in the hand and
    /// face-up on the field, are 1 Level lower, to no less than 1 (A
    /// Legendary Ocean). `lower_level(<filter>, 2)` is the rule twice
    /// (Demotion: `equipped`).
    pub const LOWER_LEVEL: u16 = 31;
    /// `copy_linked_stats(<filter>)`: the monsters it holds for have the
    /// ATK and DEF the monster they are linked to has now, whatever else
    /// applies (Gradius' Option: `this_card`).
    pub const COPY_LINKED_STATS: u16 = 32;
    /// `destroyed_when_targeted(<filter>)`: a face-up monster it holds for
    /// is destroyed once an effect that targeted it has resolved, if it is
    /// still face-up (Spirit Reaper).
    pub const DESTROYED_WHEN_TARGETED: u16 = 70;
    /// `battle_damage_as_effect(<filter>)`: the battle damage of a monster
    /// it holds for is effect damage (Gravekeeper's Vassal).
    pub const BATTLE_DAMAGE_AS_EFFECT: u16 = 71;
    /// `control_only_one(<filter>)`: its controller can control only 1
    /// face-up card of this card's name (Gravekeeper's Chief).
    pub const CONTROL_ONLY_ONE: u16 = 72;
    /// `graveyard_unaffected(<filter>)`: `graveyard_locked` doesn't touch
    /// its controller's GY (Gravekeeper's Chief).
    pub const GRAVEYARD_UNAFFECTED: u16 = 73;
    /// `graveyard_locked(<filter>)`: no card is banished from a GY, and an
    /// effect that would move a card there is negated (Necrovalley).
    pub const GRAVEYARD_LOCKED: u16 = 74;
    /// `opponent_monster_limit(<filter>)`: while its controller controls a
    /// monster, the opponent can't place one that would give them more
    /// (Kaiser Colosseum).
    pub const OPPONENT_MONSTER_LIMIT: u16 = 75;
    /// `one_type_each(<filter>)`: each player can control face-up monsters
    /// of 1 Type only (Rivalry of Warlords).
    pub const ONE_TYPE_EACH: u16 = 76;
    /// `two_normal_summons_each(<filter>)`: each player can Normal Summon
    /// or Set only 2 monsters while it is face-up (Narrow Pass).
    pub const TWO_NORMAL_SUMMONS: u16 = 77;
    /// `survives_equal_atk(<filter>)`: a monster it holds for isn't
    /// destroyed by battle with one of equal ATK (Kishido Spirit).
    pub const SURVIVES_EQUAL_ATK: u16 = 78;
    /// `cannot_be_destroyed_by_battle_with(<filter>)`: this monster isn't
    /// destroyed by battle with a monster it holds for (Five-Headed
    /// Dragon).
    pub const BATTLE_PROOF_AGAINST: u16 = 79;
    /// `opponent_cannot_target_one(<filter>)`: the opponent can't use an
    /// effect that targets just 1 monster if it holds for that monster
    /// (Metalsilver Armor).
    pub const OPPONENT_CANNOT_TARGET_ONE: u16 = 80;
    /// `destroyed_instead(<filter>)`, `battle` only or not: this card,
    /// equipped by its own effect, is destroyed instead of its monster (the
    /// Union Monsters).
    pub const DESTROYED_INSTEAD_IN_BATTLE: u16 = 81;
    pub const DESTROYED_INSTEAD: u16 = 82;
    /// `this_turn(cannot_attack(<filter>))` (Paladin of White Dragon).
    pub const CANNOT_ATTACK: u16 = 83;
    /// `stays_on_field(this_card)`: a Normal Spell/Trap that stays on the
    /// field after it resolves (Different Dimension Capsule).
    pub const STAYS_ON_FIELD: u16 = 84;
    /// `negate_effects(<filter>)`: the effects of the face-up cards it holds
    /// for are negated while they are face-up on the field, but can still
    /// be activated: a link of theirs is negated as it resolves if its
    /// card is still face-up on the field, and their upkeep is still paid
    /// (Skill Drain: `monster & effect`, rule `skill-drain`).
    pub const NEGATE_EFFECTS: u16 = 85;
    /// `cannot_be_destroyed_by_spell_traps(<filter>)`: not destroyed by the
    /// effects of Spell or Trap Cards (Exodia Necross: `this_card`).
    pub const SPELL_TRAP_DESTROY_PROOF: u16 = 86;
    /// `cannot_be_destroyed_by_untargeted_spell_traps(<filter>)`: not
    /// destroyed by a Spell or Trap effect that doesn't target it
    /// (Different Dimension Dragon: `this_card`).
    pub const UNTARGETED_SPELL_TRAP_DESTROY_PROOF: u16 = 87;
    /// `negate_monster_effects_targeting_only(<filter>)`: a monster effect
    /// whose only target is a card it holds for is negated as it resolves
    /// (Chaos Command Magician: `this_card`).
    pub const NEGATE_MONSTERS_TARGETING_ONE: u16 = 88;
    /// `control_cannot_switch(<filter>)`: control of a monster it holds for
    /// can't change (Blindly Loyal Goblin: `this_card`).
    pub const CONTROL_LOCKED: u16 = 89;
    /// `control_returns_to_owners(<filter>)`: a monster it holds for goes
    /// back to its owner's control whenever rules are checked (Remove
    /// Brainwashing: `monster`).
    pub const CONTROL_TO_OWNER: u16 = 90;
    /// `to_attack_position(<filter>)`: a face-up monster it holds for is
    /// changed to Attack Position whenever rules are checked (Final Attack
    /// Orders: `face_up`).
    pub const TO_ATTACK_POSITION: u16 = 91;
    /// `battle_damage_to_opponent(<filter>)`: the battle damage its
    /// controller would take from battles involving a monster it holds for
    /// is taken by the opponent instead (Amazoness Swords Woman:
    /// `this_card`).
    pub const BATTLE_DAMAGE_TO_OPPONENT: u16 = 92;
    /// `battlers_original_atk_200(<filter>)`: an opponent's monster that
    /// attacks a monster it holds for, in that opponent's turn, has 200
    /// original ATK during the Damage Step (Cat's Ear Tribe: `this_card`).
    pub const BATTLERS_ORIGINAL_ATK_200: u16 = 93;
    /// `destroy_weaker_attackers(<filter>)`: an opponent's monster that
    /// attacks a Defense Position monster it holds for whose DEF is higher
    /// than its ATK at damage calculation is destroyed at the end of the
    /// Damage Step, with no chain (Continuous Destruction Punch:
    /// `controlled`).
    pub const DESTROY_WEAKER_ATTACKERS: u16 = 94;
    /// `gains_battler_original_atk(<filter>)`: a monster it holds for gains
    /// the original ATK of the opponent's monster it battles, during damage
    /// calculation only (Mirage Knight: `this_card`).
    pub const GAINS_BATTLER_ORIGINAL_ATK: u16 = 95;
    /// `unaffected_by_other_spells(<filter>)`: a monster it holds for is
    /// unaffected by Spell effects, but this card's (Non-Spellcasting Area:
    /// `face_up & !effect`).
    pub const UNAFFECTED_BY_OTHER_SPELLS: u16 = 96;
    /// `cannot_be_destroyed_by_opponents_effects(<filter>)`: the cards it
    /// holds for aren't destroyed by card effects of this card's
    /// controller's opponent (Pandemonium Watchbear).
    pub const OPPONENT_EFFECT_PROOF: u16 = 97;
    /// `unaffected_by_opponents_spells(<filter>)`: the monsters it holds
    /// for are unaffected by the Spell effects of this card's controller's
    /// opponent (Metallizing Parasite - Lunatite).
    pub const OPPONENT_SPELL_IMMUNE: u16 = 98;
    /// `must_attack(<filter>)`: while a monster it holds for can attack,
    /// its controller must enter the Battle Phase and can't leave it
    /// (Berserk Gorilla).
    pub const MUST_ATTACK: u16 = 99;
    /// `no_battle_phases(<filter>)`: while it holds for this card, neither
    /// player can conduct a Battle Phase (D.D. Borderline).
    pub const NO_BATTLE_PHASES: u16 = 100;
    /// `five_cards_each(this_card)`: each player can have 5 cards on the
    /// field (Spatial Collapse).
    pub const FIVE_CARDS_EACH: u16 = 101;
    /// `no_discard_costs(this_card)`: neither player can activate an effect
    /// by discarding (Goblin of Greed).
    pub const NO_DISCARD_COSTS: u16 = 102;
    /// `counts_spells(this_card)`: it gets a counter each time a Spell Card
    /// resolves, no chain (Tower of Babel, Legendary Flame Lord).
    pub const COUNTS_SPELLS: u16 = 103;
    /// `negated_on_a_roll_of_3(<filter>)` and so on: as an effect of a card
    /// the opponent controls that targets a card it holds for resolves, a
    /// die is rolled; on those numbers it is negated and its card destroyed
    /// (the "Archfiend" monsters).
    pub const ROLL_3: u16 = 104;
    pub const ROLL_2_5: u16 = 105;
    pub const ROLL_1_3_6: u16 = 106;
    /// `counters_go_after_attack(this_card)`: its counters are removed after
    /// damage calculation if it attacked (Satellite Cannon).
    pub const COUNTERS_GO_AFTER_ATTACK: u16 = 107;
    /// `tributed_atk_doubled(this_card)`: Tribute Summoned, its ATK is twice
    /// the original ATK of 1 monster Tributed for it (Great Maju Garzett).
    pub const TRIBUTED_ATK_DOUBLED: u16 = 108;
    /// `wins_the_match(this_card)`: a Duel is a whole Match here, so winning
    /// the Duel is all it does (Victory Dragon).
    pub const WINS_THE_MATCH: u16 = 109;
    /// `double_battle_damage(<filter>)`: battle damage a player takes from
    /// a battle with a monster it holds for is doubled, but its
    /// controller's (Stone Statue of the Aztecs, Piranha Army).
    pub const DOUBLE_BATTLE_DAMAGE: u16 = 120;
    /// `no_battle_damage_to_controller(<filter>)`: the controller of a
    /// monster it holds for takes no battle damage from its battles, on
    /// either side (The Sanctuary in the Sky).
    pub const NO_DAMAGE_TO_CONTROLLER: u16 = 121;
    /// `opponent_cannot_activate(<filter>)`: the opponent can't activate
    /// cards it holds for (Invader of Darkness).
    pub const OPPONENT_NO_ACTIVATION: u16 = 122;
    /// `kept_in_attack_position(<filter>)`: monsters it holds for are in
    /// Attack Position and stay so (Insect Princess).
    pub const KEPT_IN_ATTACK: u16 = 123;
    /// `banished_when_it_leaves(this_card)`: leaving the field face-up it
    /// is banished, its effects negated or not (Dark Magician of Chaos).
    pub const BANISHED_LEAVING: u16 = 125;
    /// `negate_opponents_targeting(<filter>)`: the opponent's Spell and Trap
    /// effects that target a monster it holds for are negated, the cards
    /// not destroyed (Gora Turtle of Illusion).
    pub const NEGATE_OPPONENTS_TARGETING: u16 = 126;
    /// `can_attack_directly(<filter>)`: a monster it holds for can attack
    /// directly (Opti-Camouflage Armor: `equipped`).
    pub const CAN_ATTACK_DIRECTLY: u16 = 127;
    /// `second_attack(<filter>)`: a monster it holds for can attack twice
    /// in the Battle Phase (Mermaid Knight).
    pub const SECOND_ATTACK: u16 = 128;
    /// `spares_controllers_traps(<filter>)`: the `negate` and
    /// `cannot_activate` of a monster it holds for don't touch its
    /// controller's Traps (Amplifier).
    pub const SPARES_CONTROLLERS_TRAPS: u16 = 129;
    /// `never_negated(<filter>)`: nothing negates its effects on the field
    /// (Amplifier).
    pub const NEVER_NEGATED: u16 = 130;
    /// `pins_battled_monsters(this_card)`: a monster that battled it can't
    /// attack or change its position while it stays in Attack Position (The
    /// Unhappy Girl).
    pub const PINS_BATTLED: u16 = 131;
    /// `no_direct_attacks(<filter>)`: the monsters it holds for can't
    /// attack directly, even by their own effects (Marshmallon Glasses:
    /// `!controlled & ...`).
    pub const NO_DIRECT_ATTACKS: u16 = 132;
    /// `no_damage_from_battles_with(<filter>)`: its controller takes no
    /// battle damage from a battle involving a monster it holds for, on
    /// either side (Emissary of the Oasis).
    pub const NO_DAMAGE_INVOLVING: u16 = 133;
    /// `shuffle_battle_destroyed(<filter>)`: a monster it holds for that is
    /// destroyed by battle is shuffled into its owner's Deck instead of going
    /// to the GY (Grave Protector: `!this_card`).
    pub const SHUFFLE_BATTLE_DESTROYED: u16 = 134;
    /// `negate_graveyard_effects(this_card)`: effects of Spell, Trap and
    /// Monster Cards that target a card in a GY, or that activate in a GY,
    /// are negated (The End of Anubis).
    pub const NEGATE_GRAVE: u16 = 135;
    /// `to_defense_position(<filter>)`: a face-up Attack Position monster it
    /// holds for is changed to Defense Position whenever rules are checked
    /// (Level Limit - Area B: `level >= 4`).
    pub const TO_DEFENSE_POSITION: u16 = 136;
    /// `spell_economics(this_card)`: its controller pays no LP to activate
    /// Spell Cards (Spell Economics).
    pub const SPELL_ECONOMICS: u16 = 137;
    /// `pins_flipped_monsters(this_card)`: a monster flipped face-up while
    /// this card was face-up on the field can't change its battle position
    /// by its controller, while this card stays (Judgment of the Desert).
    pub const PINS_FLIPPED: u16 = 138;
    /// `opponent_draws_only_in_draw_phase(this_card)`: its controller's
    /// opponent can't draw outside the Draw Phase, and can't activate what
    /// would surely make them draw (Protector of the Sanctuary).
    pub const OPPONENT_DRAWS_IN_DRAW_PHASE: u16 = 139;
    /// `opponent_cannot_target(<filter>)`: its controller's opponent can't
    /// target a card on the field it holds for with card effects (Horus'
    /// Servant).
    pub const OPPONENT_UNTARGETABLE: u16 = 140;
    /// `no_battle_damage_while(this_card & ...)`: its controller takes no
    /// battle damage while it holds for this card (Spirit Barrier).
    pub const NO_BATTLE_DAMAGE_WHILE: u16 = 141;
    /// `counts_effect_draws(this_card)`: while it is face-up, it counts the
    /// cards each player draws by card effects this turn (Greed).
    pub const COUNTS_EFFECT_DRAWS: u16 = 143;
    /// `every_type_and_attribute(<filter>)`: a sigil's; face-up monsters it
    /// holds for are every Type and Attribute (Perfect Adaptation).
    pub const EVERY_TYPE_AND_ATTRIBUTE: u16 = 240;
    /// `attacked_monster_loses_atk(<filter>)`: a sigil's; the ATK of an
    /// opponent's monster attacked by a monster it holds for becomes 0 in
    /// the Damage Step, till the End Phase (Jin Trio).
    pub const ATTACKED_LOSES_ATK: u16 = 241;
    /// `can_change_position_at_once(<filter>)`: a sigil's; monsters it
    /// holds for can change their position (and be Flip Summoned) the turn
    /// they came (Living Monolith).
    pub const CHANGES_POSITION_AT_ONCE: u16 = 242;
    /// `ritual_spells_need_no_tributes(this_card)`: a sigil's; Ritual Spell
    /// Cards its player activates can Ritual Summon any Ritual Monster from
    /// their hand, Deck or Extra Deck with no Tributes (Unbound Rite).
    pub const FREE_RITUAL_SPELLS: u16 = 243;
    /// `may_stay_on_field(<filter>)`: a sigil's; the controller of a Spirit
    /// monster it holds for says whether it returns to the hand in the End
    /// Phase (Spirit Sanctuary).
    pub const MAY_STAY_ON_FIELD: u16 = 244;
    /// `additional_normal_summon(<filter>)`: a sigil's, with a `limit:`; its
    /// player can Normal Summon a monster it holds for in addition to their
    /// Normal Summon or Set (Court Audience).
    pub const ADDITIONAL_NORMAL_SUMMON: u16 = 245;
    /// `normal_summon_without_tributing(<filter>)`: a sigil's, with a
    /// `limit:`; monsters it holds for (Court Audience's Jack's Knight).
    pub const NO_TRIBUTES_FOR: u16 = 246;
    /// `field_spell_types(<filter>)`: a sigil's; face-up monsters it holds
    /// for are also each Type a face-up Field Spell gives ATK/DEF to (Cold
    /// Blood).
    pub const FIELD_SPELL_TYPES: u16 = 247;
    /// `gains_doubled(<filter>)`: a sigil's; monsters it holds for gain
    /// twice the ATK and DEF from any card or sigil (Token Resonance).
    pub const DOUBLE_GAINS: u16 = 251;
    /// `original_stats_swapped(<filter>)`: a curse's; the original ATK and
    /// DEF of face-up monsters it holds for are each other's (Reversed
    /// Might).
    pub const ORIGINAL_STATS_SWAPPED: u16 = 252;
    /// `one_less_tribute(<filter>)`: a sigil's; monsters in the hand it holds
    /// for need 1 less Tribute, for each copy (Tribute Free).
    pub const ONE_LESS_TRIBUTE: u16 = 253;
    /// `unaffected_by_spell_traps(<filter>)`: a sigil's; monsters it holds for
    /// are unaffected by every Spell/Trap but "The Sanctuary in the Sky"
    /// (Blessing of Mars).
    pub const SPELL_TRAP_IMMUNE: u16 = 254;
    /// `unaffected_by_opponents_spell_traps(<filter>)`: a sigil's; by its
    /// player's opponent's (Agents of Heaven).
    pub const OPPONENT_SPELL_TRAP_IMMUNE: u16 = 255;
    /// `cannot_be_targeted_by_opponents_spell_traps(<filter>)`: a sigil's
    /// (Invincible).
    pub const OPPONENT_SPELL_TRAP_UNTARGETABLE: u16 = 256;
    /// `cannot_be_destroyed_by_opponents_spell_traps(<filter>)`: a sigil's
    /// (Invincible).
    pub const OPPONENT_SPELL_TRAP_PROOF: u16 = 257;
    /// `attack_in_defense_with_def(<filter>)`: a sigil's; monsters it holds
    /// for can attack from face-up Defense Position and use their DEF for
    /// damage calculation (Shield Bash).
    pub const ATTACKS_WITH_DEF: u16 = 258;
    /// `summon_or_set_without_tributing(<filter>)`: a sigil's; monsters in
    /// the hand it holds for need no Tribute for a Normal Summon or Set
    /// (Anime Rule #3).
    pub const NO_TRIBUTES_NEEDED: u16 = 259;
    /// `unaffected_by_opponents_monsters(<filter>)`: a sigil's; by its
    /// player's opponent's monster effects (Level Up Chain).
    pub const OPPONENT_MONSTER_IMMUNE: u16 = 260;
    /// `one_more_attack(<filter>)`: a sigil's; 1 more attack each Battle
    /// Phase than those monsters have (Berserker's Pact).
    pub const ONE_MORE_ATTACK: u16 = 261;
    /// `atk_def_cannot_be_reduced(<filter>)`: a sigil's; those monsters lose
    /// no ATK or DEF, and the opponent's effects don't set, halve or switch
    /// them (Almighty).
    pub const NO_STAT_LOSS: u16 = 262;
    /// `atk_def_losses_halved(<filter>)`: a sigil's; the ATK and DEF they
    /// lose, all added up, are halved, whatever the copies (Stand Tall).
    pub const HALF_STAT_LOSS: u16 = 263;
    /// `can_tribute_spell_traps_for(<filter>)`: a sigil's; for the Tribute
    /// Summon or Set of a monster in the hand it holds for, Spells and Traps
    /// can be Tributed as monsters are (Illusionary Tribute). With a limit,
    /// used when one is.
    pub const SPELL_TRAP_TRIBUTES: u16 = 264;
    /// `returns_to_hand_after_resolving(<filter>)`: a sigil's; a Spell Card
    /// its player activated during their opponent's turn goes to the hand,
    /// not the GY, once it resolved (Spell Ambush).
    pub const BACK_AFTER_RESOLVING: u16 = 265;
    /// `summons_gadgets_instead(<filter>)`: a sigil's; a monster it holds
    /// for that the effect of another "Gadget" monster would add to the
    /// hand is Special Summoned, if it can be (Gadget Call).
    pub const SUMMONED_NOT_ADDED: u16 = 266;
    /// `raises_ranks(<filter>)`: a sigil's; while a monster on the field it
    /// holds for is there, its player's active groups are 1 Rank higher, no
    /// more than III (True Form).
    pub const RAISES_RANKS: u16 = 267;
    /// `spirit_holds_six_counters(<condition>)`: a sigil's; the most Spell
    /// Counters its player's Duel Spirit holds is 6 while it is true
    /// (Arcana).
    pub const SPIRIT_HOLDS_SIX: u16 = 268;
    /// `counts_as_two_tributes(<filter>)`: a sigil's, beside a
    /// `double_tribute(<filter>)` in the same effect; a monster of its
    /// player's it holds for can be 2 Tributes for the Tribute Summon or Set
    /// of a monster that one holds for (Baby Dragon).
    pub const TWO_TRIBUTES: u16 = 269;
    /// `can_attack_again_in_a_row(<filter>)`: a sigil's; a monster it holds
    /// for that attacked can attack once more than it could, before any other
    /// monster attacks. With a limit, used by that attack (Baby Dragon).
    pub const ATTACKS_AGAIN: u16 = 270;
    /// `can_attack_twice_in_a_row(<filter>)`: a sigil's; a monster it holds
    /// for that attacked once can attack a second time, before any other
    /// monster attacks (Overwhelming Numbers).
    pub const ATTACKS_TWICE: u16 = 271;
    /// `equip_sent_instead(<filter>)`: a sigil's; if a monster it holds for
    /// would be destroyed, its player can send an Equip Card on it to the GY
    /// instead (Dented Shield).
    pub const EQUIP_SENT_INSTEAD: u16 = 272;
    /// `can_tribute_one_less(<filter>)`: a sigil's; its player can Tribute
    /// Summon a monster in the hand it holds for with 1 less Tribute
    /// (Blue-Eyes White Dragon).
    pub const TRIBUTE_ONE_LESS: u16 = 273;
    /// `spirit_counters_for_tributes(<filter>)`: a sigil's; for the Tribute
    /// Summon of a monster in the hand it holds for, its player can remove 2
    /// Spell Counters from their Duel Spirit in place of each Tribute (Curse
    /// of Dragon).
    pub const COUNTERS_FOR_TRIBUTES: u16 = 274;
    /// `can_breathe_from_hand(<filter>)`: a sigil's; monsters in the hand it
    /// holds for can use Breath's effect, and then aren't Summoned that turn
    /// (Caged Fury).
    pub const BREATHES_FROM_HAND: u16 = 275;
    /// `rider_sent_instead(<filter>)`: a sigil's; as `equip_sent_instead`,
    /// with a focus monster equipped by Dragonriders (Leap Clear).
    pub const RIDER_SENT_INSTEAD: u16 = 276;
    /// `applied_spell_can_stay(<filter>)`: a sigil's; the Spell Card that
    /// Spelleater's effect applies for a monster it holds for can stay
    /// equipped (Never Full).
    pub const APPLIED_SPELL_STAYS: u16 = 277;
    /// `can_attack_when_summoned(<filter>)`: a sigil's; monsters it holds
    /// for can attack the turn they are Summoned, though their own effect
    /// says they can't (Toon Kingdom).
    pub const ATTACKS_WHEN_SUMMONED: u16 = 248;
    /// `level_four_in_hand(<filter>)`: a sigil's; monsters in the hand it
    /// holds for are Level 4 (Shadow of Anubis).
    pub const LEVEL_FOUR_IN_HAND: u16 = 249;
    /// `battle_damage_doubled_with(<filter>)`: a sigil's; the battle damage
    /// its player's opponent takes from battles with a monster it holds for
    /// is doubled (Bedrock).
    pub const BATTLE_DAMAGE_DOUBLED_WITH: u16 = 250;
    /// `sent_to_graveyard_instead_of_banished(<filter>)`: a sigil's; its
    /// player can send a monster it holds for that would be banished, not as
    /// a cost, to the GY instead (Unmarked Grave).
    pub const GRAVE_INSTEAD: u16 = 278;
    /// `can_tribute_from_graveyard_for(<filter>)`: a sigil's; for the Tribute
    /// Summon (not the Set) of a monster in the hand it holds for, monsters
    /// in its player's GY can be banished as Tributes (Family Plot).
    pub const GRAVE_TRIBUTES: u16 = 279;
    /// `can_normal_summon_from_graveyard(<filter>)`: a sigil's; its player can
    /// Normal Summon the monsters in their GY it holds for as if they were in
    /// their hand, but leaving the field banishes them (Skull Servant).
    pub const NORMAL_FROM_GRAVE: u16 = 280;
    /// `refills_empty_deck(true)`: a sigil's; if its player would draw with no
    /// cards in their Deck, their GY and banished cards are shuffled into it
    /// first (Skull Servant).
    pub const REFILLS_DECK: u16 = 281;
    /// The rules a sigil's `limit:` can count the uses of. The others hold
    /// all the time.
    pub const LIMITED: &[&str] = &["equip_sent_instead", "refills_empty_deck", "sent_to_graveyard_instead_of_banished", "applied_spell_can_stay", "cannot_be_destroyed_by_battle", "cannot_be_destroyed_by_effects", "can_change_position_at_once", "additional_normal_summon", "normal_summon_without_tributing", "stops_battle_damage", "stops_effect_damage", "saved_at_zero", "can_tribute_spell_traps_for", "returns_to_hand_after_resolving", "summons_gadgets_instead", "can_attack_again_in_a_row", "can_attack_directly"];
    /// `cannot_be_tributed_for_summon(this_card)`: it can't be Tributed for a
    /// Tribute Summon or Set while face-up (Fox Fire).
    pub const NO_TRIBUTE_SUMMON: u16 = 150;
    /// `no_traps_on_normal_summon(this_card)`: when it is Normal Summoned
    /// successfully, no Trap Cards can be activated in answer to that summon
    /// (Eagle Eye, Tactical Espionage Expert, Invasion of Flames, Creeping
    /// Doom Manta).
    pub const NO_TRAPS_ON_SUMMON: u16 = 151;
    /// `negate_first_spell_targeting(<filter>)`: the first Spell effect that
    /// targets a monster the filter holds for is negated, once for each card
    /// with the rule (Rare Metalmorph).
    pub const NEGATE_FIRST_SPELL_TARGETING: u16 = 152;
    /// `cannot_be_tributed(this_card)`: it can't be Tributed at all, for a
    /// Tribute Summon or Set, a cost or an effect, while it is face-up
    /// (Summoner Monk).
    pub const CANNOT_BE_TRIBUTED: u16 = 200;
    /// `takes_no_effect_damage(this_card)`: while it is face-up, its
    /// controller takes no effect damage (Des Wombat).
    pub const NO_EFFECT_DAMAGE_WHILE: u16 = 201;
    /// `halves_other_monsters(this_card)`: while it is face-up, the ATK and
    /// DEF of every other monster on the field are halved (rounded up) once
    /// the rest of their stats are worked out (The Wicked Dreadroot).
    pub const HALVES_OTHER_MONSTERS: u16 = 202;
    /// `bottom_battle_destroyed(<filter>)`: a monster destroyed by battle
    /// with a monster the filter holds for is placed on the bottom of its
    /// owner's Deck instead of going to the GY (Amazoness Trainee).
    pub const BOTTOM_BATTLE_DESTROYED: u16 = 220;
    /// `optional_spirit_return(<filter>)`: the Spirit monsters it holds for
    /// don't have to be returned to the hand by their own effect: its
    /// controller is asked as it resolves (Mirror of Yata: `equipped`).
    pub const OPTIONAL_SPIRIT_RETURN: u16 = 221;
    /// `equip_destroyed_instead(<filter>)`: a monster it holds for that would
    /// be destroyed by battle leaves this card (an Equip Card on it) to be
    /// destroyed in its place (Mirror of Yata: `equipped`).
    pub const EQUIP_DESTROYED_INSTEAD: u16 = 222;
    /// `this_turn(cannot_be_targeted_by_monster_effects(<filter>))`: the
    /// monsters it holds for can't be targeted by monster effects, of either
    /// player, this turn (Amazoness Scouts).
    pub const UNTARGETABLE_BY_MONSTERS: u16 = 223;
    /// `treated_as_toon(<filter>)`: the monsters it holds for are treated as
    /// Toon monsters (Comic Hand: `equipped`).
    pub const TREATED_AS_TOON: u16 = 224;
    /// `extra_tribute_summon(<filter>)`: its controller can Tribute Summon
    /// 1 monster in their hand the filter holds for, in face-up Attack
    /// Position, in addition to their Normal Summon/Set, once a turn
    /// however many give it (Legion the Fiend Jester).
    pub const EXTRA_TRIBUTE_SUMMON: u16 = 225;
    /// Added to a `this_turn(...)` rule's number: it holds only for the
    /// cards the filter held for as it resolved (`this_turn(<rule>(<filter>),
    /// current)`: Amazoness Scouts), not those that come later.
    pub const THIS_TURN_CURRENT: u16 = 0x1000;
    /// Every rule a card writes as `<name>(<filter>)` in `continuous:`. One
    /// that needs nothing else is added here and read with `rule_holds`,
    /// `live_rules` or `own_rule`.
    pub const NAMED: &[(&str, u16)] = &[
        ("negate", NEGATE),
        ("cannot_activate", NO_ACTIVATION),
        ("send_to_graveyard", SEND_TO_GRAVE),
        ("unaffected_by_spells", SPELL_IMMUNE),
        ("cannot_be_attacked", NOT_ATTACKED),
        ("keep_counters_while", KEEP_COUNTERS),
        ("direct_attack_if", DIRECT_ATTACK_IF),
        ("cannot_be_destroyed_by_battle", BATTLE_PROOF),
        ("no_damage_from_battle", NO_DAMAGE_FROM_BATTLE),
        ("no_damage_from_attacks", NO_DAMAGE_FROM_ATTACKS),
        ("destroy_unless", DESTROY_UNLESS),
        ("cannot_be_targeted", UNTARGETABLE),
        ("destroy_flip_summoned", DESTROY_FLIP_SUMMONED),
        ("leave_together", LEAVE_TOGETHER),
        ("negate_battle_destroyed", NEGATE_BATTLE_DESTROYED),
        ("negate_spells_targeting", NEGATE_SPELLS_TARGETING),
        ("negate_traps_targeting", NEGATE_TRAPS_TARGETING),
        ("banish_battle_destroyed", BANISH_BATTLE_DESTROYED),
        ("opponent_cannot_attack", NO_ATTACK_TARGET),
        ("second_attack_if_monster", SECOND_ATTACK_IF_MONSTER),
        ("piercing", PIERCING_IF),
        ("double_tribute", DOUBLE_TRIBUTE),
        ("destroy_in_standby", DESTROY_IN_STANDBY),
        ("no_spirit_return", NO_SPIRIT_RETURN),
        ("choose_attack_targets", CHOOSE_ATTACK_TARGETS),
        ("direct_attack_only", DIRECT_ATTACK_ONLY),
        ("halve_battle_damage", HALVE_BATTLE_DAMAGE),
        ("attack_all", ATTACK_ALL),
        ("cannot_be_destroyed_by_targeting", TARGETED_DESTROY_PROOF),
        ("cannot_be_destroyed_by_effects", EFFECT_DESTROY_PROOF),
        ("lower_level", LOWER_LEVEL),
        ("copy_linked_stats", COPY_LINKED_STATS),
        ("cannot_change_position", NO_POSITION_CHANGE),
        ("destroyed_when_targeted", DESTROYED_WHEN_TARGETED),
        ("battle_damage_as_effect", BATTLE_DAMAGE_AS_EFFECT),
        ("control_only_one", CONTROL_ONLY_ONE),
        ("graveyard_unaffected", GRAVEYARD_UNAFFECTED),
        ("graveyard_locked", GRAVEYARD_LOCKED),
        ("opponent_monster_limit", OPPONENT_MONSTER_LIMIT),
        ("one_type_each", ONE_TYPE_EACH),
        ("two_normal_summons_each", TWO_NORMAL_SUMMONS),
        ("survives_equal_atk", SURVIVES_EQUAL_ATK),
        ("cannot_be_destroyed_by_battle_with", BATTLE_PROOF_AGAINST),
        ("opponent_cannot_target_one", OPPONENT_CANNOT_TARGET_ONE),
        ("destroyed_instead_in_battle", DESTROYED_INSTEAD_IN_BATTLE),
        ("destroyed_instead", DESTROYED_INSTEAD),
        ("stays_on_field", STAYS_ON_FIELD),
        ("negate_effects", NEGATE_EFFECTS),
        ("cannot_be_destroyed_by_spell_traps", SPELL_TRAP_DESTROY_PROOF),
        ("cannot_be_destroyed_by_untargeted_spell_traps", UNTARGETED_SPELL_TRAP_DESTROY_PROOF),
        ("negate_monster_effects_targeting_only", NEGATE_MONSTERS_TARGETING_ONE),
        ("control_cannot_switch", CONTROL_LOCKED),
        ("control_returns_to_owners", CONTROL_TO_OWNER),
        ("to_attack_position", TO_ATTACK_POSITION),
        ("battle_damage_to_opponent", BATTLE_DAMAGE_TO_OPPONENT),
        ("battlers_original_atk_200", BATTLERS_ORIGINAL_ATK_200),
        ("destroy_weaker_attackers", DESTROY_WEAKER_ATTACKERS),
        ("gains_battler_original_atk", GAINS_BATTLER_ORIGINAL_ATK),
        ("unaffected_by_other_spells", UNAFFECTED_BY_OTHER_SPELLS),
        ("cannot_be_destroyed_by_opponents_effects", OPPONENT_EFFECT_PROOF),
        ("unaffected_by_opponents_spells", OPPONENT_SPELL_IMMUNE),
        ("must_attack", MUST_ATTACK),
        ("no_battle_phases", NO_BATTLE_PHASES),
        ("five_cards_each", FIVE_CARDS_EACH),
        ("no_discard_costs", NO_DISCARD_COSTS),
        ("counts_spells", COUNTS_SPELLS),
        ("negated_on_a_roll_of_3", ROLL_3),
        ("negated_on_a_roll_of_2_5", ROLL_2_5),
        ("negated_on_a_roll_of_1_3_6", ROLL_1_3_6),
        ("counters_go_after_attack", COUNTERS_GO_AFTER_ATTACK),
        ("tributed_atk_doubled", TRIBUTED_ATK_DOUBLED),
        ("wins_the_match", WINS_THE_MATCH),
        ("double_battle_damage", DOUBLE_BATTLE_DAMAGE),
        ("no_battle_damage_to_controller", NO_DAMAGE_TO_CONTROLLER),
        ("opponent_cannot_activate", OPPONENT_NO_ACTIVATION),
        ("kept_in_attack_position", KEPT_IN_ATTACK),
        ("banished_when_it_leaves", BANISHED_LEAVING),
        ("negate_opponents_targeting", NEGATE_OPPONENTS_TARGETING),
        ("can_attack_directly", CAN_ATTACK_DIRECTLY),
        ("second_attack", SECOND_ATTACK),
        ("spares_controllers_traps", SPARES_CONTROLLERS_TRAPS),
        ("never_negated", NEVER_NEGATED),
        ("pins_battled_monsters", PINS_BATTLED),
        ("no_direct_attacks", NO_DIRECT_ATTACKS),
        ("no_damage_from_battles_with", NO_DAMAGE_INVOLVING),
        ("shuffle_battle_destroyed", SHUFFLE_BATTLE_DESTROYED),
        ("negate_graveyard_effects", NEGATE_GRAVE),
        ("to_defense_position", TO_DEFENSE_POSITION),
        ("spell_economics", SPELL_ECONOMICS),
        ("pins_flipped_monsters", PINS_FLIPPED),
        ("opponent_draws_only_in_draw_phase", OPPONENT_DRAWS_IN_DRAW_PHASE),
        ("opponent_cannot_target", OPPONENT_UNTARGETABLE),
        ("no_battle_damage_while", NO_BATTLE_DAMAGE_WHILE),
        ("counts_effect_draws", COUNTS_EFFECT_DRAWS),
        ("every_type_and_attribute", EVERY_TYPE_AND_ATTRIBUTE),
        ("attacked_monster_loses_atk", ATTACKED_LOSES_ATK),
        ("can_change_position_at_once", CHANGES_POSITION_AT_ONCE),
        ("ritual_spells_need_no_tributes", FREE_RITUAL_SPELLS),
        ("may_stay_on_field", MAY_STAY_ON_FIELD),
        ("field_spell_types", FIELD_SPELL_TYPES),
        ("gains_doubled", DOUBLE_GAINS),
        ("original_stats_swapped", ORIGINAL_STATS_SWAPPED),
        ("one_less_tribute", ONE_LESS_TRIBUTE),
        ("unaffected_by_spell_traps", SPELL_TRAP_IMMUNE),
        ("unaffected_by_opponents_spell_traps", OPPONENT_SPELL_TRAP_IMMUNE),
        ("cannot_be_targeted_by_opponents_spell_traps", OPPONENT_SPELL_TRAP_UNTARGETABLE),
        ("cannot_be_destroyed_by_opponents_spell_traps", OPPONENT_SPELL_TRAP_PROOF),
        ("attack_in_defense_with_def", ATTACKS_WITH_DEF),
        ("summon_or_set_without_tributing", NO_TRIBUTES_NEEDED),
        ("unaffected_by_opponents_monsters", OPPONENT_MONSTER_IMMUNE),
        ("one_more_attack", ONE_MORE_ATTACK),
        ("atk_def_cannot_be_reduced", NO_STAT_LOSS),
        ("atk_def_losses_halved", HALF_STAT_LOSS),
        ("can_tribute_spell_traps_for", SPELL_TRAP_TRIBUTES),
        ("can_tribute_from_graveyard_for", GRAVE_TRIBUTES),
        ("can_normal_summon_from_graveyard", NORMAL_FROM_GRAVE),
        ("refills_empty_deck", REFILLS_DECK),
        ("returns_to_hand_after_resolving", BACK_AFTER_RESOLVING),
        ("summons_gadgets_instead", SUMMONED_NOT_ADDED),
        ("raises_ranks", RAISES_RANKS),
        ("spirit_holds_six_counters", SPIRIT_HOLDS_SIX),
        ("counts_as_two_tributes", TWO_TRIBUTES),
        ("can_attack_again_in_a_row", ATTACKS_AGAIN),
        ("can_attack_twice_in_a_row", ATTACKS_TWICE),
        ("equip_sent_instead", EQUIP_SENT_INSTEAD),
        ("sent_to_graveyard_instead_of_banished", GRAVE_INSTEAD),
        ("can_tribute_one_less", TRIBUTE_ONE_LESS),
        ("spirit_counters_for_tributes", COUNTERS_FOR_TRIBUTES),
        ("can_breathe_from_hand", BREATHES_FROM_HAND),
        ("rider_sent_instead", RIDER_SENT_INSTEAD),
        ("applied_spell_can_stay", APPLIED_SPELL_STAYS),
        ("can_attack_when_summoned", ATTACKS_WHEN_SUMMONED),
        ("level_four_in_hand", LEVEL_FOUR_IN_HAND),
        ("battle_damage_doubled_with", BATTLE_DAMAGE_DOUBLED_WITH),
        ("additional_normal_summon", ADDITIONAL_NORMAL_SUMMON),
        ("normal_summon_without_tributing", NO_TRIBUTES_FOR),
        ("cannot_be_tributed_for_summon", NO_TRIBUTE_SUMMON),
        ("no_traps_on_normal_summon", NO_TRAPS_ON_SUMMON),
        ("negate_first_spell_targeting", NEGATE_FIRST_SPELL_TARGETING),
        ("cannot_be_tributed", CANNOT_BE_TRIBUTED),
        ("takes_no_effect_damage", NO_EFFECT_DAMAGE_WHILE),
        ("halves_other_monsters", HALVES_OTHER_MONSTERS),
        ("bottom_battle_destroyed", BOTTOM_BATTLE_DESTROYED),
        ("optional_spirit_return", OPTIONAL_SPIRIT_RETURN),
        ("equip_destroyed_instead", EQUIP_DESTROYED_INSTEAD),
        ("treated_as_toon", TREATED_AS_TOON),
        ("extra_tribute_summon", EXTRA_TRIBUTE_SUMMON),
    ];
    /// What `this_turn(...)` takes.
    pub const THIS_TURN: &[(&str, u16)] =
        &[("cannot_be_destroyed_by_battle", BATTLE_PROOF), ("piercing", PIERCING_IF), ("cannot_attack", CANNOT_ATTACK), ("cannot_be_destroyed_by_effects", EFFECT_DESTROY_PROOF), ("cannot_be_targeted_by_monster_effects", UNTARGETABLE_BY_MONSTERS)];
}

/// `sum`'s flag: `face_up = true`, a card that left the field counts only
/// the ATK it had there face-up (0 if Set: Time Wizard). Without it, a
/// Set one counts its ATK (Catapult Turtle).
pub const SUM_FACE_UP: u16 = 0x100;

/// `destroy(..., banish = true)`: banished instead of going to the GY
/// (Nobleman of Crossout).
pub const DESTROY_BANISH: u16 = 1;

/// `destroy(..., to_deck_top = true)`: a monster its user owns not, put on
/// top of its owner's Deck instead of going to the GY (Mystic Swordsman LV6).
pub const DESTROY_TO_DECK_TOP: u16 = 2;

/// `flip(..., flip_effects = false)`: FLIP effects don't start
/// (Ceasefire).
pub const FLIP_QUIET: u16 = 1;

/// `change_position(..., flip_effects = false)`: added to the position, a
/// face-down monster turned face-up doesn't start its FLIP effect (Shadow
/// of Eyes).
pub const POSITION_QUIET: u16 = 0x100;
/// `equip_monster(..., original = true)`.
pub const EQUIP_MONSTER_ORIGINAL: u16 = 1;
/// `equip_monster(..., control = true)`: its user controls the monster
/// while the card is equipped to it (Dark Necrofear).
pub const EQUIP_MONSTER_CONTROL: u16 = 2;

/// OR'd into `special_summon`'s position: to each card's owner's field
/// (`to = owner`: The Shallow Grave).
pub const SUMMON_TO_OWNER: u16 = 0x200;
/// OR'd into `special_summon`'s position: `to = before`, to the field it
/// was destroyed by battle on, in the position it had (Time Machine).
pub const SUMMON_AS_BEFORE: u16 = 0x400;
/// OR'd into `special_summon`'s position: `ignore_conditions = true`, its
/// Summoning conditions are ignored, and it is properly summoned (Level
/// Up!).
pub const SUMMON_IGNORE_CONDITIONS: u16 = 0x800;

/// `pay_lp(<player>, half)`: half their LP (rounded down).
pub const PAY_LP_HALF: u16 = 1;

/// `equip`'s flags: `original = true`, the numbers become the monster's
/// original ATK/DEF instead of adding to them (Cocoon of Evolution).
pub const EQUIP_ORIGINAL: u16 = 1;
/// `link(card)`: attached to the monster without being an Equip Card
/// (Spellbinding Circle, Call of the Haunted); `atk`/`def` are 0, and the
/// monster may be face-down.
pub const EQUIP_LINK: u16 = 2;
/// `equip(..., control = true)`: its player controls the monster while
/// this card is attached (Snatch Steal).
pub const EQUIP_CONTROL: u16 = 4;
/// `destroy_when = leaves`: the monster is destroyed when this card leaves
/// the field (Call of the Haunted).
pub const EQUIP_BOUND_LEAVES: u16 = 8;
/// `destroy_when = destroyed`: ... when this card is destroyed (Premature
/// Burial).
pub const EQUIP_BOUND_DESTROYED: u16 = 16;
/// `link(card, destroyed_with = leaves)`: this card is destroyed when the
/// card it is linked to leaves the field (Mask of Dispel). A link with
/// it may be to any face-up card on the field.
pub const LINK_ENDS_WITH: u16 = 32;
/// `banish_when = destroyed`: the monster is banished when this card is
/// destroyed (Fulfillment of the Contract, Re-Fusion).
pub const EQUIP_BANISH_BOUND: u16 = 64;

/// `special_summon`'s `position =`.
pub mod position {
    /// Left out: the player chooses, face-up Attack or Defense.
    pub const CHOOSE: u16 = 0;
    pub const ATTACK: u16 = 1;
    pub const DEFENSE: u16 = 2;
    /// Face-down Defense Position (`special_summon`, `change_position`).
    pub const SET: u16 = 3;
    /// `change_position` only: Attack to Defense and back (face-up).
    pub const OTHER: u16 = 4;
    /// `special_summon` only: its controller chooses face-up Attack or
    /// face-down Defense (Spear Cretin, Cyber Jar).
    pub const ATTACK_OR_SET: u16 = 5;
    /// `summon_tokens` only: its player chooses for each (Cobra Jar).
    pub const TOKEN_CHOICE: u16 = 6;
    pub const NAMES: [&str; 7] = ["choose", "attack", "defense", "set", "other", "attack_or_set", "token_choice"];
}

/// The lasting effects `continuous:` names.
pub mod continuous {
    /// `race_everywhere(<whose>, <what>)`, `attribute_everywhere`,
    /// `archetype_everywhere`: a sigil's; what those players' monsters are,
    /// wherever they are. The numbers: which of the three (`everywhere`),
    /// what (an index, or `everywhere::DECLARED`...), and 1 when not in the
    /// Extra Deck or banished.
    pub const EVERYWHERE: u16 = 123;
    /// `opening_hand(n)`, `hand_limit(n)`, `hand_limit_change(n)`,
    /// `extra_normal_draw(n)`, `only_draws_from_deck()`: a sigil's or
    /// curse's; what they change for its player. The numbers: which of them
    /// (`players_rule`), and `n`.
    pub const PLAYERS_RULE: u16 = 124;
    /// `battle_damage_taken(<whose>, 3 / 2)`, `effect_damage_taken`,
    /// `damage_taken`, `effect_damage_inflicted`, `lp_gains`: a sigil's or
    /// curse's; that damage, or those LP, times a number. The numbers: which
    /// (`times`), and the fraction.
    pub const TIMES: u16 = 126;
    /// The other rules of a sigil or curse about damage and LP: which
    /// (`lp_rule`), and its two numbers.
    pub const LP_RULE: u16 = 127;
    // Later cards Rogue Mode uses (170 to 184).
    /// `summon_without_tributes()`: it can be Normal Summoned (not Set)
    /// without Tributing (Mist Archfiend).
    pub const NO_TRIBUTE_SUMMON: u16 = 170;
    /// `no_extra_deck_summons()`: its controller can't Special Summon from
    /// the Extra Deck (The Seal of Orichalcos).
    pub const NO_EXTRA_DECK_SUMMONS: u16 = 171;
    /// `indestructible_once_per_turn()`: once per turn, it isn't destroyed
    /// by a card effect (The Seal of Orichalcos).
    pub const INDESTRUCTIBLE_ONCE_PER_TURN: u16 = 172;
    /// `gemini()`: a Gemini monster (Gigaplant): a Normal Monster while
    /// face-up on the field or in the GY, its other effects applying only
    /// once it is Gemini Summoned (`gemini_summon(this)`).
    pub const GEMINI: u16 = 173;
    /// `judges_opponent_effects()`: before each effect of the opponent's
    /// activated while this card was face-up resolves, its `from: later;`
    /// effect resolves first, with no chain (Ms. Judge).
    pub const JUDGES_OPPONENT_EFFECTS: u16 = 174;
    /// `after_coin_effects()`: right after an effect that tossed coins,
    /// activated while this card was face-up, resolves, its `from: later;`
    /// effect resolves, with no chain; `coin_heads()` is how many Heads
    /// (Proton Blast).
    pub const AFTER_COIN_EFFECTS: u16 = 175;
    /// `calls_one_coin_monster_effects()`: when a monster effect that
    /// tosses 1 coin is activated, its `from: later;` effect is activated
    /// in chain to it, once per chain, Damage Step too (Lucky Chance).
    pub const CALLS_ONE_COIN_MONSTER_EFFECTS: u16 = 176;
    /// `sets_destroyed_trap_monsters()`: while it is a Trap Monster, its
    /// controller may Set their other Trap Monsters an opponent's card
    /// would destroy and send to the GY instead (Tiki Soul).
    pub const SETS_DESTROYED_TRAP_MONSTERS: u16 = 177;
    /// `borrows_graveyard_trap()`: its activation targets a Normal Trap in
    /// its player's GY, with that Trap's targets; it resolves that Trap's
    /// effect, then its own (Trap of Darkness).
    pub const BORROWS_GRAVEYARD_TRAP: u16 = 178;
    // Flaming Eternity and the late 2004 promos (145 to 159).
    /// `attacks_per_equip(this)`: it can attack once more each Battle Phase
    /// for each Equip Card equipped to it (Armed Samurai - Ben Kei).
    pub const ATTACKS_PER_EQUIP: u16 = 145;
    /// `gains_per_spell(this, n)`: it gains `n` ATK till the end of the turn
    /// each time a Normal or Quick-Play Spell Card resolves (Des
    /// Volstgalph).
    pub const GAINS_PER_SPELL: u16 = 60;
    /// `field_treated_as(umi)`: the field is treated as that card while no
    /// Field Spell is face-up (Maiden of the Aqua).
    pub const FIELD_TREATED_AS: u16 = 61;
    /// `name_becomes(umi)`: while this card is face-up on the field, its name
    /// is that card's (Forgotten Temple of the Deep).
    pub const NAME_BECOMES: u16 = 185;
    /// `trap_same_turn()`: its controller can activate 1 Trap Card each turn
    /// the turn it was Set (Temple of the Kings).
    pub const TRAP_SAME_TURN: u16 = 62;
    /// `destroyed_with(toon_world)`: it is destroyed when that card on the
    /// field is (the Toons of Pegasus's Structure Deck).
    pub const DESTROYED_WITH: u16 = 63;
    /// The numbers of `original_stats_while` (`rule::ORIGINAL_STATS_WHILE`).
    pub const ORIGINAL_STATS: u16 = 64;
    /// `spell_counters(max)`, `spell_counters(max, per_spell = false)`: it
    /// can hold Spell Counters (rule `spell-counters`).
    pub const SPELL_COUNTERS: u16 = 65;
    /// `battle_damage_becomes(equipped, 1000)`: the battle damage its
    /// monster inflicts on its controller's opponent becomes that number
    /// (Rod of the Mind's Eye).
    pub const BATTLE_DAMAGE_BECOMES: u16 = 66;
    /// `attacks(equipped, 2)`: the monster it equips can attack that many
    /// times each Battle Phase (Twin Swords of Flashing Light - Tryce).
    pub const ATTACKS_EQUIPPED: u16 = 67;
    /// `cannot_attack(<who>)`: their monsters can't declare an attack.
    pub const CANNOT_ATTACK: u16 = 1;
    /// `boost(race == A | race == B, <atk>, <def>)`: face-up monsters of
    /// those races on the field gain (or lose) ATK/DEF (Field Spells).
    pub const BOOST: u16 = 2;
    /// `lock_position(race == A, defense)`: face-up monsters of that race
    /// are changed to that position and can't change it (Dragon Capture
    /// Jar).
    pub const LOCK_POSITION: u16 = 3;
    /// `direct_attack(this)`: this monster can attack directly (Mystic
    /// Lamp).
    pub const DIRECT_ATTACK: u16 = 4;
    /// `boost(attribute == A | attribute == B, <atk>, <def>)`: face-up
    /// monsters of those Attributes on the field (the bits are
    /// `effects::ATTRIBUTES`'s; Hoshiningen's LIGHT and DARK).
    pub const BOOST_ATTRIBUTE: u16 = 5;
    /// `cannot_attack(equipped)` (an equip card): the monster it equips
    /// can't attack (Paralyzing Potion).
    pub const CANNOT_ATTACK_EQUIPPED: u16 = 6;
    /// `piercing(this)`: attacking a Defense Position monster with more
    /// ATK than its DEF, the difference is battle damage (Mad Sword Beast).
    pub const PIERCING: u16 = 8;
    /// `piercing(equipped)` (an equip card): its monster's attacks pierce
    /// (Fairy Meteor Crush).
    pub const PIERCING_EQUIPPED: u16 = 9;
    /// `attack_cost(<who>, <lp>)`: those players pay that much to declare
    /// an attack with any monster (Toll).
    pub const ATTACK_COST_ALL: u16 = 10;
    /// `attack_cost(<whose>, deck = n)`: Gravekeeper's Servant.
    pub const ATTACK_MILL: u16 = 13;
    /// `cannot_set()`: monsters can't be Set or turned face-down; a Set
    /// is a Normal Summon in face-up Defense Position (Light of
    /// Intervention).
    pub const NO_SETS: u16 = 14;
    /// `banish_instead()`: a card sent to the GY is banished instead
    /// (Banisher of the Light).
    pub const BANISH_INSTEAD: u16 = 15;
    /// `reveal_hand(<who>)`: their hands are kept revealed (The Eye of
    /// Truth, Ceremonial Bell).
    pub const REVEAL_HAND: u16 = 16;
    /// `reveal_hand(turn_player())`: the turn player's (Respect Play).
    pub const REVEAL_HAND_TURN: u16 = 17;
    /// `battle_substitute(equipped_monster)`: destroyed by battle, a monster
    /// equipped to it as a card is destroyed instead (Relinquished).
    pub const BATTLE_SUBSTITUTE: u16 = 18;
    /// `reflect_battle_damage(this)`: while a monster is equipped to it,
    /// battle damage its controller takes from its battles is also dealt
    /// to the opponent (Relinquished).
    pub const REFLECT_BATTLE_DAMAGE: u16 = 19;
    /// `race_becomes(declared())`: face-up monsters on the field are the
    /// Type this card declared (DNA Surgery).
    pub const RACE_DECLARED: u16 = 20;
    /// `megamorph(equipped)`: its monster's original ATK is doubled while
    /// the card's controller has less LP than the opponent, halved while
    /// more (Megamorph).
    pub const LP_SCALED_ATK: u16 = 21;
    /// `grave_damage(<n>)`: each card sent to a GY deals its owner n
    /// damage (Skull Invitation).
    pub const GRAVE_DAMAGE: u16 = 22;
    /// `halve_attackers()`: the opponent's monsters that attack while this
    /// card is face-up have their ATK halved while it stays (Mirror Wall).
    pub const HALVE_ATTACKERS: u16 = 23;
    /// `hand_cost(n)`: each player pays n LP for each card they Normal
    /// Summon, Special Summon, Set or activate from the hand (Chain
    /// Energy).
    pub const HAND_COST: u16 = 24;
    /// `unique_names()`: monsters with the same name can't be on the field
    /// together; a newcomer is destroyed (Kotodama).
    pub const UNIQUE_NAMES: u16 = 25;
    /// `toon(toon_world)`: a Toon. It attacks directly unless the
    /// opponent controls a Toon, and then only Toons; it is destroyed when
    /// a face-up card of that name on the field is destroyed.
    pub const TOON: u16 = 26;
    /// `parasite()`: attacked face-down, it becomes an Equip Card on the
    /// attacker, no damage calculation (Kiseitai).
    pub const PARASITE: u16 = 27;
    /// `race_becomes(INSECT)`: the monsters its controller controls are
    /// that Type while it is face-up (Parasite Paracide).
    pub const RACE_SIDE: u16 = 28;
    /// `set_spells_first()`: both players must Set Spell Cards before
    /// activating them, and can't activate one until their next turn
    /// after Setting it (Anti-Spell Fragrance).
    pub const SPELLS_SET_FIRST: u16 = 29;
    /// `halve_def_against(attribute == LIGHT)`: while this monster is being
    /// attacked by a monster of those Attributes, its DEF is halved
    /// during damage calculation (Dark Artist). The Attribute bits are
    /// `effects::ATTRIBUTES`'s.
    pub const HALVE_DEF_AGAINST: u16 = 30;
    /// `only_attacked(equipped)` (an equip card): the opponent's monsters
    /// can attack only the monster it equips (Ring of Magnetism).
    pub const ONLY_ATTACKED_EQUIPPED: u16 = 31;
    /// `attack_tribute(this)`: it declares an attack only by Tributing 1
    /// other monster its controller controls (Panther Warrior).
    pub const ATTACK_TRIBUTE: u16 = 32;
    /// `no_tributes()`: neither player can Tribute (Mask of Restrict).
    pub const NO_TRIBUTES: u16 = 33;
    /// `no_hand_limit()`: no hand size limit (Infinite Cards).
    pub const NO_HAND_LIMIT: u16 = 34;
    /// `gain_damage(n)`: its controller gaining LP deals the opponent n
    /// (Fire Princess).
    pub const GAIN_DAMAGE: u16 = 35;
    /// `attribute_becomes(declared())`: the equipped monster is the
    /// declared Attribute (Scroll of Bewitchment).
    pub const ATTRIBUTE_DECLARED: u16 = 36;
    /// `no_summons_except(<card>)`: its controller summons that card only
    /// (Jam Breeding Machine).
    pub const SUMMONS_ONLY: u16 = 37;
    /// `attack_in_defense(this)`: it can attack while in face-up Defense
    /// Position, with its ATK (Total Defense Shogun).
    pub const ATTACK_IN_DEFENSE: u16 = 38;
    /// `attack_half_target(equipped)`: when its monster attacks a monster,
    /// it gains half that monster's ATK (rounded up) during damage
    /// calculation only (Metalmorph).
    pub const ATTACK_HALF_TARGET: u16 = 39;
    /// `no_special_summons()`: neither player can Special Summon (Jowgen
    /// the Spiritualist).
    pub const NO_SPECIAL_SUMMONS: u16 = 40;
    /// `no_summons()`: neither player can Normal, Flip or Special Summon;
    /// a Normal Set still can (The Last Warrior from Another Planet).
    pub const NO_SUMMONS: u16 = 41;
    /// `no_direct_attack(this)`: it can't attack directly (Zombyra the
    /// Dark).
    pub const NO_DIRECT_ATTACK: u16 = 42;
    /// `one_attacker()`: only 1 monster can attack each Battle Phase (The
    /// Dark Door).
    pub const ONE_ATTACKER: u16 = 43;
    /// `no_grave_banish(who)`: those players can't banish cards from
    /// either GY (Kycoo the Ghost Destroyer).
    pub const NO_GRAVE_BANISH: u16 = 44;
    /// `summon_without_tributes_alone()`: from the hand, if it is the only
    /// card there, it can be Normal Summoned (not Set) without Tributing
    /// (Swift Gaia the Fierce Knight).
    pub const NO_TRIBUTE_ALONE: u16 = 45;
    /// `monster_grave_damage(<n>)`: each Monster Card sent from a Monster
    /// Zone to the GY deals its owner `n` (Fatal Abacus).
    pub const MONSTER_GRAVE_DAMAGE: u16 = 46;
    /// `spell_activation_damage(<n>)`: each time a Spell Card is activated,
    /// its player takes `n` after it resolves (Curse of Darkness).
    pub const SPELL_ACTIVATION_DAMAGE: u16 = 120;
    /// `all_attributes_become(declared())`: every face-up monster is the
    /// declared Attribute (DNA Transplant).
    pub const ALL_ATTRIBUTES_DECLARED: u16 = 121;
    /// `opponent_hand_limit(n)`: its controller's opponent's hand size
    /// limit becomes n; with Infinite Cards, the last to resolve applies
    /// (Enervating Mist).
    pub const OPPONENT_HAND_LIMIT: u16 = 122;
    /// `fewer_tributes(n)` / `fewer_tributes(n, original_atk = a)`: it can be
    /// Normal Summoned or Set with `n` Tributes, whatever its Level; summoned
    /// so with fewer Tributes than its Level needs, its original ATK becomes
    /// `a` (with no `a`, its original ATK and DEF are halved) while it stays
    /// face-up (Fusilier Dragon, the Dual-Mode Beast; Behemoth the King of
    /// All Animals).
    pub const FEWER_TRIBUTES: u16 = 130;
    /// `trap_activation_damage(<n>)`: each time a Trap Card is activated, its
    /// player takes `n` after it resolves (Chain Burst).
    pub const TRAP_ACTIVATION_DAMAGE: u16 = 131;
    /// `redo_coin_toss()`: once per turn, its controller may toss their
    /// coin(s) again (Second Coin Toss).
    pub const REDO_COIN_TOSS: u16 = 47;
    /// `deck_top_revealed()`: both Decks are upside down: the top card of
    /// each is face-up for both players (Convulsion of Nature).
    pub const DECK_TOP_REVEALED: u16 = 48;
    /// `gains_become_damage($opp)`: LP they would gain is damage instead
    /// (Bad Reaction to Simochi).
    pub const GAINS_BECOME_DAMAGE: u16 = 49;
    /// `lock_position(equipped)`: the attached monster can't change its
    /// battle position (Spellbinding Circle).
    pub const LOCK_POSITION_EQUIPPED: u16 = 11;
    /// `attacks(this, n)`: it can attack `n` times each Battle Phase
    /// (Hayabusa Knight).
    pub const ATTACKS: u16 = 12;
    /// `attack_cost(this, <lp>)`: this monster's controller pays that much
    /// LP to declare its attack, and can't without it (Dark Elf).
    pub const ATTACK_COST: u16 = 7;
}

/// The steps `during(phase(<whose>, <step>))` names.
pub mod step {
    pub const STANDBY_PHASE: u16 = 1;
    pub const DAMAGE_CALCULATION: u16 = 2;
    /// A trigger as that player's End Phase starts (Mushroom Man #2).
    pub const END_PHASE: u16 = 3;
    /// A trigger at the end of that player's Battle Phase (Vampire Baby).
    pub const BATTLE_PHASE_END: u16 = 4;
    /// A trigger as that player's Draw Phase starts, before the normal
    /// draw (Cyber Archfiend).
    pub const DRAW_PHASE: u16 = 5;
    /// A sigil's trigger as that player's Battle Phase starts.
    pub const BATTLE_PHASE_START: u16 = 6;
    /// A sigil's trigger as that player's Main Phase 1 starts.
    pub const MAIN_PHASE_1_START: u16 = 7;
    pub const NAMES: [(&str, u16); 7] = [
        ("standby_phase", STANDBY_PHASE),
        ("main_phase_1_start", MAIN_PHASE_1_START),
        ("damage_calculation", DAMAGE_CALCULATION),
        ("end_phase", END_PHASE),
        ("battle_phase_end", BATTLE_PHASE_END),
        ("battle_phase_start", BATTLE_PHASE_START),
        ("draw_phase", DRAW_PHASE),
    ];
}

/// `skip_next`'s phases.
pub mod phase {
    pub const DRAW: u16 = 0;
    pub const STANDBY: u16 = 1;
    pub const BATTLE: u16 = 2;
    /// The whole turn (Gamble).
    pub const TURN: u16 = 3;
    /// Timeater.
    pub const MAIN_1: u16 = 4;
    pub const NAMES: [(&str, u16); 5] = [("draw_phase", DRAW), ("standby_phase", STANDBY), ("main_phase_1", MAIN_1), ("battle_phase", BATTLE), ("turn", TURN)];
}

/// `limit:`'s values.
pub mod limit {
    /// Once while the card is face-up on the field (Sanga of the Thunder).
    pub const ONCE_WHILE_FACE_UP: u16 = 1;
    /// Once per turn for its player, by the card's name ("You can only use
    /// this effect of \"Sangan\" once per turn"): `once_per_turn_by_name`.
    pub const ONCE_PER_TURN_BY_NAME: u16 = 2;
    /// Once per turn, each copy on the field ("Once per turn:": Time
    /// Wizard): `once_per_turn`.
    pub const ONCE_PER_TURN: u16 = 3;
    /// Once per chain, each copy ("not twice in one chain": Skull Lair):
    /// `once_per_chain`.
    pub const ONCE_PER_CHAIN: u16 = 4;
    /// Once per duel for its player, by the card's name (Twin-Headed
    /// Behemoth): `once_per_duel_by_name`.
    pub const ONCE_PER_DUEL_BY_NAME: u16 = 5;
    /// Once in each battle, each copy (Injection Fairy Lily):
    /// `once_per_battle`.
    pub const ONCE_PER_BATTLE: u16 = 6;
    /// `once_per_duel`: a sigil's, each copy its own (rule
    /// `sigil-copies-have-their-own-uses`).
    pub const ONCE_PER_DUEL: u16 = 7;
    /// `twice_per_turn`: a sigil's, each copy its own (Living Monolith).
    pub const TWICE_PER_TURN: u16 = 8;
    /// `once_per_turn_as_union`: a Union Monster's equip and unequip, one
    /// of them each turn, on the monster and as an Equip Card.
    pub const ONCE_PER_TURN_AS_UNION: u16 = 60;
}

/// `target`'s flags: `select = true`, the player picks even when there is
/// only one choice (an Equip Spell's monster).
pub const TARGET_SELECT: u16 = 1;
/// `up_to = true`: from 1 to the count (Gravedigger Ghoul: up to 2). Only
/// an effect's last `target` can be.
pub const TARGET_UP_TO: u16 = 2;
/// `select(..., by = $opp)`: the opponent picks (Delinquent Duo, Painful
/// Choice); the cards are shown to them.
pub const SELECT_BY_OPP: u16 = 4;
/// A `select` in `tribute(...)`: the opponent's monsters the player may
/// Tribute as their own this turn (Soul Exchange) are among its choices,
/// and as many of them as it picks are picked.
pub const SELECT_TRIBUTE: u16 = 8;
/// `target(..., optional = "question")`: none up to the count, the player
/// asked first (Kunai with Chain's "or both"). Only an effect's last
/// `target` can be.
pub const TARGET_OPTIONAL: u16 = 16;
/// `target(..., by = $opp)`: the opponent chooses this target as the card
/// is activated, after its player's (Soul Demolition).
pub const TARGET_BY_OPP: u16 = 32;
/// `summon_tokens(..., tribute_summon = false)` (Multiply).
pub const TOKENS_NO_TRIBUTE_SUMMON: u16 = 0x100;
/// `summon_tokens(..., tribute_summon = not_this_turn)`: they can't be
/// Tributed for a Tribute Summon during the turn they are summoned (Dandylion).
pub const TOKENS_NO_TRIBUTE_SUMMON_THIS_TURN: u16 = 0x400;
/// `summon_tokens(..., to_opponent = true)`: to the opponent's field (Ojama
/// Trio).
pub const TOKENS_TO_OPPONENT: u16 = 0x200;
/// The zone index `$user.monster_zone` has in `tribute(...)`: the player's
/// monsters, and the opponent's they may Tribute as their own (Soul
/// Exchange). Past `ZONES`.
pub const TRIBUTABLE_ZONE: u16 = 8;
/// `$user.sigil_graveyard`: the GY their sigils and groups use for "your
/// GY": theirs, or their opponent's (Vampire Lord's passive).
pub const SIGIL_GRAVEYARD_ZONE: u16 = 9;

/// What a sigil or curse can answer (`Trigger::Event`), always by whose it
/// is: `drew($opp)`, never `this`.
pub const SIGIL_EVENTS: [u16; 38] = [
    event::INFLICTED_DAMAGE,
    event::DESTROYED_OR_TRIBUTED,
    event::RIDER_DISMOUNTED,
    event::NORMAL_SPELL_RESOLVED,
    event::SPELL_LOST_ITS_DRAGON,
    event::MONSTER_BURNT,
    event::SET,
    event::FINISHED_ATTACK,
    event::BATTLES,
    event::BANISHED_FROM_GRAVEYARD,
    event::SPELL_COUNTERS_REMOVED,
    event::COUNTERS_LEFT_FIELD,
    event::FIRST_SPELL_ACTIVATED,
    event::FIRST_SPELL_RESOLVED,
    event::FIELD_MONSTER_TO_GRAVEYARD,
    event::EQUIP_CARD_TO_GRAVEYARD,
    event::DESTROYED_BY_GROUP,
    event::TURNED_FACE_UP,
    event::DUEL_START,
    event::SUMMONED,
    event::ACTIVATED,
    event::CARD_ACTIVATED,
    event::ATTACK_DECLARED,
    event::BATTLE_DAMAGE,
    event::EFFECT_DAMAGE,
    event::DREW,
    event::MONSTER_RETURNED,
    event::TO_GRAVEYARD,
    event::BATTLE_DESTROYING,
    event::MONSTER_DESTROYED,
    event::DESTROYED_TO_GRAVEYARD,
    event::MONSTER_LEFT_FIELD,
    event::LP_PAID,
    event::LP_GAINED,
    event::LP_LOST,
    event::LP_COST_PREVENTED,
    event::EQUIPS_LOST,
    event::ROLLED_DIE,
];

/// What a sigil or curse changes for its player (`continuous::PLAYERS_RULE`).
pub mod players_rule {
    /// Cards more (or fewer) in the opening hand (Millennium Eye).
    pub const OPENING_HAND: i32 = 0;
    /// The hand size limit is `n` (Starving Library, Divine Archive).
    pub const HAND_LIMIT: i32 = 1;
    /// The hand size limit is `n` more, or less (Deep Pockets).
    pub const HAND_LIMIT_CHANGE: i32 = 2;
    /// `n` more cards for the normal draw (Starving Library).
    pub const EXTRA_NORMAL_DRAW: i32 = 3;
    /// Cards of the Deck go to the hand only by being drawn (Mulligan's
    /// Offer).
    pub const ONLY_DRAWS: i32 = 4;
    /// They can't Tribute Summon or Tribute Set (Fusion Fever).
    pub const NO_TRIBUTE_SUMMONS: i32 = 5;
    /// The face chosen for the sigil counts as `n` faces of their coins
    /// (Weighted Coins).
    pub const WEIGHTED_COINS: i32 = 6;
    /// The number chosen for the sigil counts as `n` sides of their dice
    /// (Weighted Dice).
    pub const WEIGHTED_DICE: i32 = 7;
    /// They choose the results of their tosses and rolls (Divine Gambler).
    pub const CHOOSES_RESULTS: i32 = 8;
    /// Once per turn, they can toss or roll again (Let's Go Gambling).
    pub const TOSSES_AGAIN: i32 = 9;
    /// `n` more Tributes for each Tribute Summon or Tribute Set (Tribute
    /// Payment).
    pub const MORE_TRIBUTES: i32 = 10;
    /// They can't Tribute monsters to Normal Summon or Set (Tribute
    /// Payment, amplified): unlike `NO_TRIBUTE_SUMMONS`, what is Summoned
    /// without Tributing still can be.
    pub const NO_TRIBUTING: i32 = 11;
    /// They can't Normal Set monsters (Shield Breaker).
    pub const NO_MONSTER_SETS: i32 = 12;
    /// They can't Summon in Defense Position, nor activate effects that
    /// would (Shield Breaker, amplified).
    pub const NO_DEFENSE_SUMMONS: i32 = 13;
    /// They can't Special Summon (No Specials Allowed, amplified).
    pub const NO_SPECIAL_SUMMONS: i32 = 14;
    /// They draw only their normal draw, 1 card, and add no other card to
    /// their hand (Ashen Droll, amplified).
    pub const ONLY_NORMAL_DRAWS: i32 = 15;
    /// Once the Duel has started, no card of the Deck is added to the hand
    /// (Ashen Droll).
    pub const NO_ADDING_FROM_DECK: i32 = 16;
    /// Every Spell effect activated, by either player, is negated as it
    /// resolves (Spells No More).
    pub const NEGATES_SPELLS: i32 = 17;
    /// And every Trap effect (Traps No More).
    pub const NEGATES_TRAPS: i32 = 18;
    /// They must conduct their Battle Phase, if able (Berserker's Pact).
    pub const MUST_BATTLE: i32 = 19;
    /// The monster effects they activate, from anywhere, are negated as they
    /// resolve (Iron Silence).
    pub const NEGATES_OWN_MONSTERS: i32 = 20;
    /// That many Normal Summons or Sets each turn (Conscription Drum).
    pub const NORMAL_SUMMONS: i32 = 21;
    /// Both players are dealt that many cards before the Duel, whatever adds
    /// to it or takes away (Broke Man's Rulebook).
    pub const OPENING_HANDS_ARE: i32 = 22;
    /// Every so many cards that would go to a GY, one is banished instead
    /// (The Third Gate).
    pub const BANISHES_EVERY: i32 = 23;
    /// They may Normal Summon in face-up Defense Position (Anime Rule #1).
    pub const NORMAL_IN_DEFENSE: i32 = 24;
    /// The ATK and DEF their face-up Field Spell adds count once more for
    /// each copy (Field Amplifier).
    pub const DOUBLE_FIELD: i32 = 25;
    /// The Ritual Spell Cards they activate can Ritual Summon from their
    /// Deck too (Ritual Archive) ...
    pub const RITUALS_FROM_DECK: i32 = 26;
    /// ... or from their Extra Deck, banishing monsters from their hand and
    /// GY, where the Ritual Monsters of their Deck go (Thousand-Hand Rite).
    pub const RITUALS_IN_EXTRA: i32 = 27;
    /// For their Ritual Summons they can also banish monsters from their GY
    /// (Corpse Ritual).
    pub const RITUAL_GRAVE: i32 = 28;
    /// Any monster is any Fusion Material for their Fusion Summons (Fusion
    /// Gate).
    pub const ANY_MATERIAL: i32 = 29;
    /// During the opponent's turn their Set Spell Cards can be activated, as
    /// Quick-Play ones, even the turn they were Set (Spell Ambush).
    pub const SETS_ACT_IN_THEIR_TURN: i32 = 30;
    /// Their Set Spell Cards can be activated as Quick-Play ones, from the
    /// turn after (Spell Sanctuary).
    pub const SETS_ARE_QUICK: i32 = 31;
    /// They activate Spell Cards only Set, from the turn after (Spell
    /// Sanctuary).
    pub const SPELLS_SET_FIRST: i32 = 32;
    /// Neither player can use the leftmost and rightmost Monster Zones and
    /// Spell & Trap Zones (Narrow Gate).
    pub const OUTER_ZONES_CLOSED: i32 = 33;
    /// Their Duel Spirit's passive effect removes `n` Spell Counters fewer
    /// (Quick Recall).
    pub const PASSIVE_REMOVES_FEWER: i32 = 34;
    /// Their Duel Spirit's passive effect can Special Summon from their GY
    /// too (Second Order).
    pub const PASSIVE_REACHES_GRAVEYARD: i32 = 35;
    /// Equip Cards they control that are equipped to a monster can hold
    /// Spell Counters, `n` at most (Inlaid Gem).
    pub const EQUIPS_HOLD_COUNTERS: i32 = 36;
    /// Where a card they control removes Spell Counters from their field,
    /// any can come from their Duel Spirit, and `n` more (Ley Line).
    pub const SPIRIT_COUNTERS_INSTEAD: i32 = 37;
    /// Once per turn, 1 Dragon can attack and use Breath's effect (Second
    /// Wind).
    pub const ONE_BREATHER_ATTACKS: i32 = 38;
    /// A Dragon that did neither in its controller's last turn has twice its
    /// ATK for Breath's effect (Held Breath).
    pub const RESTED_BREATHE_DOUBLE: i32 = 39;
    /// A monster that used Spelleater's effect can use Breath's, and the
    /// other way round (Aftertaste).
    pub const BREATHES_AFTER_SPELL: i32 = 40;
    /// The opponent's Spells and Traps go behind their monsters first
    /// (Chimney).
    pub const OPPONENT_FILLS_BEHIND: i32 = 41;
    /// Spelleater's effect takes the opponent's Normal Spells too (Magpie
    /// Feather).
    pub const OPPONENTS_SPELLS_TOO: i32 = 42;
    /// ... and removes Spell Counters from any of its player's cards and
    /// their Duel Spirit (Deep Gullet).
    pub const COUNTERS_FROM_ANYWHERE: i32 = 43;
    /// Dragonriders' effect equips a monster 1 Level higher than the Dragon
    /// too (Stirrups).
    pub const RIDER_LEVEL_ABOVE: i32 = 44;
    /// ... and up to 2 monsters to the same one (Two-Seat Saddle).
    pub const TWO_RIDERS: i32 = 45;
    /// ... and Level 5 or higher Warrior monsters to any Dragon (Born to
    /// Ride).
    pub const WARRIORS_RIDE_ANY: i32 = 46;
    /// Spelleater's effect equips up to 2 Spell Cards to the same monster
    /// (Second Stomach).
    pub const TWO_SWALLOWED: i32 = 47;
    /// Their sigils and groups use the opponent's GY for "your GY", and send
    /// the top cards of the opponent's Deck instead of cards of theirs
    /// (Vampire Lord). Read by `$user.sigil_graveyard`,
    /// `sigils_use_opponents_graveyard()` and the engine.
    pub const FEEDS_ON_OPPONENT: i32 = 48;
    /// Monsters in the opponent's GY, and those they Special Summon from
    /// there, are also Zombie monsters (Vampire Lord).
    pub const THEIR_GRAVE_IS_ZOMBIE: i32 = 49;
    /// Warrior monsters can't be Summoned: they ride Dragons, from the hand for
    /// a Tribute if their Level is 5 or higher, and in place of a Ritual or
    /// Fusion Summon (Gaia the Dragon Champion). Read by the engine
    /// (riders.rs).
    pub const WARRIORS_ONLY_RIDE: i32 = 50;
    /// Their Dragonriders can't equip Dragon monsters: Dragons carry riders
    /// (Gaia the Dragon Champion).
    pub const DRAGONS_NEVER_RIDE: i32 = 51;
    /// Those written `name(n)`.
    pub const NAMES: [(&str, i32); 11] = [
        ("equip_cards_hold_spell_counters", EQUIPS_HOLD_COUNTERS),
        ("spirit_counters_removed_instead", SPIRIT_COUNTERS_INSTEAD),
        ("passive_removes_fewer", PASSIVE_REMOVES_FEWER),
        ("opening_hands_are", OPENING_HANDS_ARE),
        ("banishes_every", BANISHES_EVERY),
        ("normal_summons_per_turn", NORMAL_SUMMONS),
        ("opening_hand", OPENING_HAND),
        ("hand_limit", HAND_LIMIT),
        ("hand_limit_change", HAND_LIMIT_CHANGE),
        ("extra_normal_draw", EXTRA_NORMAL_DRAW),
        ("more_tributes", MORE_TRIBUTES),
    ];
    /// Those written `name()`.
    pub const PLAIN: [(&str, i32); 36] = [
        ("warriors_only_ride", WARRIORS_ONLY_RIDE),
        ("dragons_never_ride", DRAGONS_NEVER_RIDE),
        ("passive_uses_opponents_graveyard", FEEDS_ON_OPPONENT),
        ("opponents_graveyard_is_zombie", THEIR_GRAVE_IS_ZOMBIE),
        ("strong_warriors_ride_any", WARRIORS_RIDE_ANY),
        ("two_swallowed_spells", TWO_SWALLOWED),
        ("rider_one_level_higher", RIDER_LEVEL_ABOVE),
        ("two_riders", TWO_RIDERS),
        ("swallows_opponents_spells", OPPONENTS_SPELLS_TOO),
        ("swallowed_counters_from_anywhere", COUNTERS_FROM_ANYWHERE),
        ("one_breather_can_attack", ONE_BREATHER_ATTACKS),
        ("rested_breathe_double", RESTED_BREATHE_DOUBLE),
        ("can_breathe_after_spell", BREATHES_AFTER_SPELL),
        ("opponent_fills_behind_monsters", OPPONENT_FILLS_BEHIND),
        ("passive_reaches_graveyard", PASSIVE_REACHES_GRAVEYARD),
        ("set_spells_act_in_opponents_turn", SETS_ACT_IN_THEIR_TURN),
        ("set_spells_act_as_quick_play", SETS_ARE_QUICK),
        ("must_set_spells_first", SPELLS_SET_FIRST),
        ("closes_outer_zones", OUTER_ZONES_CLOSED),
        ("ritual_spells_reach_deck", RITUALS_FROM_DECK),
        ("rituals_wait_in_extra_deck", RITUALS_IN_EXTRA),
        ("ritual_summons_can_banish_from_graveyard", RITUAL_GRAVE),
        ("any_monster_is_any_material", ANY_MATERIAL),
        ("can_normal_summon_in_defense", NORMAL_IN_DEFENSE),
        ("doubles_field_spell_gains", DOUBLE_FIELD),
        ("must_conduct_battle_phase", MUST_BATTLE),
        ("negates_own_monster_effects", NEGATES_OWN_MONSTERS),
        ("cannot_tribute_summon", NO_TRIBUTE_SUMMONS),
        ("cannot_tribute_to_summon", NO_TRIBUTING),
        ("cannot_set_monsters", NO_MONSTER_SETS),
        ("cannot_summon_in_defense", NO_DEFENSE_SUMMONS),
        ("cannot_special_summon", NO_SPECIAL_SUMMONS),
        ("only_normal_draws", ONLY_NORMAL_DRAWS),
        ("cannot_add_from_deck", NO_ADDING_FROM_DECK),
        ("negates_activated_spells", NEGATES_SPELLS),
        ("negates_activated_traps", NEGATES_TRAPS),
    ];
}

/// What a sigil's or curse's multiplier is for (`continuous::TIMES`).
pub mod times {
    /// Battle damage they take.
    pub const BATTLE: i32 = 1;
    /// Effect damage they take.
    pub const EFFECT: i32 = 2;
    /// LP they gain.
    pub const GAIN: i32 = 4;
    /// Only what the sigil's own player inflicts.
    pub const INFLICTED: i32 = 8;
    /// A curse's: after the sigils' (rule `order-of-damage-changes`).
    pub const CURSE: i32 = 16;
    pub const NAMES: [(&str, i32); 5] =
        [("battle_damage_taken", BATTLE), ("effect_damage_taken", EFFECT), ("damage_taken", BATTLE | EFFECT), ("effect_damage_inflicted", EFFECT | INFLICTED), ("lp_gains", GAIN)];
}

/// What a sigil or curse changes about damage and LP (`continuous::LP_RULE`).
pub mod lp_rule {
    /// `cannot_gain_lp(<whose>)`.
    pub const NO_GAIN: i32 = 0;
    /// `effect_damage_less(<whose>, 400[, inflict = true])`: `n` less, and
    /// inflicted on the opponent.
    pub const LESS_EFFECT_DAMAGE: i32 = 1;
    /// `stops_battle_damage($user[, turn = $opp])`: with a `limit:`; `n` is
    /// 0 when only in the opponent's turn.
    pub const STOPS_BATTLE: i32 = 2;
    /// `stops_effect_damage($user[, from = card])`: with a `limit:`; `n` is
    /// 0 when only a card's.
    pub const STOPS_EFFECT: i32 = 3;
    /// `battle_damage_becomes_effect_damage(<whose>, 1 / 2)`: `n` over
    /// `more` of it.
    pub const BATTLE_TO_EFFECT: i32 = 4;
    /// `lp_changes_reversed(<whose>)`: effect damage and LP costs are LP
    /// gained, LP gained are damage (Reversed Remedy).
    pub const ALL_REVERSED: i32 = 5;
    /// `effects_reversed(<whose>[, by = $user])`: the same, not costs; `n`
    /// is 1 when only by the holder's effects (Effect Reverser).
    pub const EFFECTS_REVERSED: i32 = 6;
    /// `activation_cost(spell | trap | monster, 300)`: the LP its player
    /// pays to activate a Spell Card, a Trap Card, a monster's effect.
    pub const SPELL_COST: i32 = 7;
    pub const TRAP_COST: i32 = 8;
    pub const MONSTER_COST: i32 = 9;
    /// `saved_at_zero($user, 1000)`: LP that become 0 become `n` instead
    /// (Phoenix Feather).
    pub const SAVES: i32 = 10;
}

/// What `race_everywhere(...)` and the like make monsters.
pub mod everywhere {
    pub const RACE: i32 = 0;
    pub const ATTRIBUTE: i32 = 1;
    pub const ARCHETYPE: i32 = 2;
    /// `declared()`, `declared_second()`: what the sigil had declared.
    pub const DECLARED: i32 = -1;
    pub const DECLARED_SECOND: i32 = -2;
    /// `chosen()`: what its player chose as they gained the sigil.
    pub const CHOSEN: i32 = -3;
    /// `every`: all of them.
    pub const EVERY: i32 = -4;
}

/// The events `when(...)` names.
pub mod event {
    /// A sigil's `monster_destroyed(<whose>[, by = battle | effect])`: a
    /// monster that player controls was destroyed, a Token too, wherever it
    /// went. Kinds: 1 by battle, 2 by an effect, 3 either.
    pub const MONSTER_DESTROYED: u16 = 80;
    /// Added to its kinds (battle 1, effect 2): once for the monsters
    /// destroyed together.
    pub const TOGETHER: u16 = 0x4000;
    /// A sigil's `monster_left_field(<whose>)`: a monster that player
    /// controls left the field, in any way.
    pub const MONSTER_LEFT_FIELD: u16 = 81;
    /// A sigil's `lp_paid(<whose>)`: `$event.amount` is how much.
    pub const LP_PAID: u16 = 82;
    /// A sigil's `lp_gained(<whose>[, except = echoes])`: `$event.amount` is
    /// how much. Kinds 1: not by a sigil that has such a condition.
    pub const LP_GAINED: u16 = 83;
    /// A sigil's `lp_lost(<whose>)`: LP they lost to damage or a cost
    /// (Heartstrings).
    pub const LP_LOST: u16 = 190;
    /// A sigil's `lp_cost_prevented(<whose>)`: "Pandemonium" spared them the
    /// LP of the monster it is about (Demonic Pact).
    pub const LP_COST_PREVENTED: u16 = 191;
    /// A sigil's `rolled_die(<whose>)`: they rolled a die, and its result
    /// stands (`$event.amount`: the first one's, of dice rolled together).
    pub const ROLLED_DIE: u16 = 192;
    /// A sigil's `equip_spells_lost(<whose>[, by = destroyed])`: a face-up
    /// monster that player controlled, with Equip Spells on it, left the
    /// field, all of them gone now; 1: it was destroyed.
    pub const EQUIPS_LOST: u16 = 193;
    /// A sigil's `spell_counters_removed(<whose>)`: that player removed Spell
    /// Counters, from their Duel Spirit or cards on the field;
    /// `$event.amount` is how many at once (Mana Prism).
    pub const SPELL_COUNTERS_REMOVED: u16 = 194;
    /// A sigil's `spell_counters_left_field(<whose>)`: a card that player
    /// controlled left the field with Spell Counters on it; `$event.amount`
    /// is how many (Moonlit Basin).
    pub const COUNTERS_LEFT_FIELD: u16 = 202;
    /// A sigil's `monster_burnt(<whose>[, by = group])`: a Dragon or focus
    /// monster that player controls destroyed a monster by battle, or an
    /// effect of their groups destroyed monsters, heard once for those
    /// destroyed together. Kinds 1: a group's only. `$event.amount` is their
    /// zones, a bit each (Backdraft, Scorch Mark).
    pub const MONSTER_BURNT: u16 = 203;
    /// A sigil's `normal_spell_resolved($user)`: a Normal Spell Card they
    /// activated resolved (one their opponent did, with Magpie Feather), and
    /// a Dragon of theirs could be equipped with it: `$event.card`, still on
    /// the field.
    pub const NORMAL_SPELL_RESOLVED: u16 = 204;
    /// A sigil's `spell_lost_its_dragon($user)`: a monster equipped with a
    /// Normal Spell Card of theirs left the field; `$event.card` is that
    /// Spell Card, where it went (Hiccup).
    pub const SPELL_LOST_ITS_DRAGON: u16 = 205;
    /// A sigil's `rider_dismounted($user)`: the Dragon a focus monster of
    /// theirs was equipped to is destroyed. `$event.card` is that monster,
    /// still in its Spell & Trap Zone; it goes to the GY if it stays there.
    pub const RIDER_DISMOUNTED: u16 = 206;
    /// A sigil's `first_spell_activated(<whose>)`: that player activated
    /// their first Spell Card this turn, `$event.card`.
    pub const FIRST_SPELL_ACTIVATED: u16 = 195;
    /// A sigil's `first_spell_resolved(<whose>)`: it resolved;
    /// `$event.card` is where it is once the chain is done.
    pub const FIRST_SPELL_RESOLVED: u16 = 196;
    /// A sigil's `field_monster_sent_to_graveyard(<whose>)`: a monster that
    /// player controlled went from the field to a GY, `$event.card` there.
    pub const FIELD_MONSTER_TO_GRAVEYARD: u16 = 197;
    /// A sigil's `equip_card_sent_to_graveyard(<whose>)`: a card that player
    /// controlled, equipped to a monster, went to a GY (Whetstone).
    pub const EQUIP_CARD_TO_GRAVEYARD: u16 = 198;
    /// A sigil's `destroyed_by_group_effect(<whose>)`: an effect of one of
    /// that player's groups destroyed a card, once for each (Knife Storm).
    pub const DESTROYED_BY_GROUP: u16 = 199;
    /// A sigil's `banished_from_graveyard(<whose>[, by = <whose>])`: a card
    /// in that player's GY was banished, once for each, `$event.card` now;
    /// 1: by that player (Pawn Ticket).
    pub const BANISHED_FROM_GRAVEYARD: u16 = 200;
    /// A sigil's `finished_attack(<whose>)`: the end of the Damage Step of an
    /// attack by that player's monster, `$event.card`, still on the field
    /// (Smoke Pellet).
    pub const FINISHED_ATTACK: u16 = 201;
    /// A sigil's `battles(<whose>)`: damage calculation of a battle that
    /// player's face-up monster `$event.card` fights is about to start, an
    /// attack on them directly too; `$event.by` is the monster it battles
    /// (Possession).
    pub const BATTLES: u16 = 207;
    /// A sigil's `inflicted_damage(<whose>)`: that player inflicted damage to
    /// their opponent, by battle or by an effect; `$event.amount` is how much
    /// (Drain the Man).
    pub const INFLICTED_DAMAGE: u16 = 208;
    /// A sigil's `destroyed_or_tributed(<whose>)`: a monster that player
    /// controlled was destroyed or Tributed, Tokens too; `$event.amount` is
    /// the Level it had (Pumpking the King of Ghosts).
    pub const DESTROYED_OR_TRIBUTED: u16 = 209;
    /// A sigil's `duel_start()`: the first turn's Draw Phase starts, the
    /// opening hands dealt. Each sigil hears it for its own player.
    pub const DUEL_START: u16 = 84;
    /// `turned_face_up(this)`: this card was turned face-up, by a Flip
    /// Summon, an attack (after damage calculation) or a card effect
    /// (Royal Keeper).
    pub const TURNED_FACE_UP: u16 = 60;
    /// `defeats(this)`: it destroyed a monster by battle, wherever that
    /// monster went and even if both were destroyed (Timeater, Mystical
    /// Beast of Serket).
    pub const DEFEATS: u16 = 61;
    /// `attacks_face_down(this)`: the start of the Damage Step of its attack
    /// on a face-down monster, before that is flipped (Sasuke Samurai).
    pub const ATTACKS_FACE_DOWN: u16 = 62;
    /// `destroyed_while_set(this)`: this card was destroyed face-down on the
    /// field and sent to the GY (Statue of the Wicked).
    pub const DESTROYED_WHILE_SET: u16 = 63;
    /// `damage_step_end_flipped(this)`: the end of the Damage Step of an
    /// attack that found this card face-down, if damage was calculated and
    /// it is still on the field; `$event.card` is the attacker (Giant Axe
    /// Mummy).
    pub const DAMAGE_STEP_END_FLIPPED: u16 = 64;
    /// `damage_step_end_battled(this)`: the end of the Damage Step of this
    /// monster's battle, if damage was calculated and the monster it
    /// battled is still on the field, wherever this card is now;
    /// `$event.card` is that monster (Hyper Hammerhead, Ryu Kokki).
    pub const DAMAGE_STEP_END_BATTLED: u16 = 120;
    /// `attacks_defense_position(this)`: before damage calculation, this
    /// monster attacking one in Defense Position, already flipped face-up
    /// (Disc Fighter).
    pub const ATTACKS_DEFENSE: u16 = 121;
    /// `attacks_face_up_defense(this)`: the start of the Damage Step of
    /// this monster's attack on a face-up Defense Position monster
    /// (Ninja Grandmaster Sasuke).
    pub const ATTACKS_FACE_UP_DEFENSE: u16 = 123;
    /// `becomes_face_up(this)`: this monster became face-up on the field
    /// (summoned face-up or flipped); its effect applies with no chain
    /// (Ojama King's zones).
    pub const BECOMES_FACE_UP: u16 = 124;
    /// `any_battle_damage($user | $opp)`: a monster of either player
    /// inflicted battle damage to a player (Begone, Knave!).
    pub const ANY_PLAYER_BATTLE_DAMAGE: u16 = 122;
    pub const SUMMONED: u16 = 1;
    /// `flipped(this)`: this card was flipped face-up (a FLIP effect).
    pub const FLIPPED: u16 = 2;
    /// `attacked(this)`: a monster attacked this card (after damage
    /// calculation; `$event.card` is the attacker).
    pub const ATTACKED: u16 = 3;
    /// `battle_damage(this, <whose>)`: this card inflicted battle damage
    /// to that player (after damage calculation: Masked Sorcerer).
    pub const BATTLE_DAMAGE: u16 = 4;
    /// `activated(<whose>)`: that player activated a card or effect (a
    /// response to it: Anti Raigeki). `$event.card` is its card.
    pub const ACTIVATED: u16 = 5;
    /// `would_be_summoned(<whose>)`: a monster is being Normal, Flip or
    /// Special Summoned (by a summon procedure), not yet successfully: its
    /// summon can be negated (Solemn Judgment). `$event.card` is it.
    pub const WOULD_BE_SUMMONED: u16 = 6;
    /// `card_activated(<whose>)`: a Spell or Trap Card was just activated
    /// (not a monster's effect): a response to it (Magic Jammer).
    /// `$event.card` is it.
    pub const CARD_ACTIVATED: u16 = 7;
    /// `sent_to_graveyard(this, from = field)`: this card went from the
    /// field to the GY, by any means (Sangan). Kinds 1: from anywhere
    /// (`sent_to_graveyard(this)`: Sword of Deep-Seated).
    pub const SENT_TO_GRAVEYARD: u16 = 8;
    /// `attack_declared(<whose>)`: that player's monster declared an
    /// attack (Mirror Force). `$event.card` is the attacker.
    pub const ATTACK_DECLARED: u16 = 9;
    /// `battled(this)`: after damage calculation, this card battled a
    /// monster, attacking or attacked (D.D. Warrior). `$event.card` is
    /// that monster. Kinds 1, `battled(equipped)`: the monster this card
    /// equips did (Sword of Dragon's Soul).
    pub const BATTLED: u16 = 10;
    /// `destroyed_by_battle(this)`: this card was destroyed by battle and
    /// went to the GY (The Unhappy Maiden). `destroyed_by_battle(<whose>)`:
    /// the only monster a battle destroyed, that player's, went to the GY
    /// (Time Machine; `$event.card` is it there).
    pub const DESTROYED_BY_BATTLE: u16 = 11;
    /// `took_damage(<whose>)`: that player took damage, battle or effect
    /// (Numinous Healer). A Set Trap answers it once the duel is open
    /// again.
    pub const TOOK_DAMAGE: u16 = 12;
    /// `sent_to_graveyard(<whose>[, from = field])`: a card went to that
    /// player's GY (Michizure: `$event.card` is it). Kinds 1: from the
    /// field only.
    pub const TO_GRAVEYARD: u16 = 13;
    /// `destroyed(<whose>, by = <who>)`: a card of that player's was
    /// destroyed on the field by an effect of that player's card and went
    /// to the GY (Gust). Kinds: the `by` mask.
    pub const DESTROYED: u16 = 14;
    /// `set(<whose>)`: a monster was Set on that player's field (Shadow of
    /// Eyes).
    pub const SET: u16 = 15;
    /// `discarded(this, by = <who>)`: this card was discarded from the
    /// hand to the GY by an effect of that player's card (Electric
    /// Snake). Kinds: the `by` mask.
    pub const DISCARDED: u16 = 16;
    /// `control_changed(this)`: control of this face-up monster went to its
    /// owner's opponent (Ameba); its owner uses the effect.
    pub const CONTROL_CHANGED: u16 = 17;
    /// `drew(<whose>)`: that player drew (once for cards drawn together:
    /// Solemn Wishes).
    pub const DREW: u16 = 18;
    /// `equipped(this)`: an Equip Card was equipped to this monster
    /// (Gearfried the Iron Knight); `$event.card` is it. `equipped(<whose>)`:
    /// a monster of theirs was (Armored Glass, a Set Trap); `$event.card`
    /// is the monster.
    pub const EQUIPPED: u16 = 19;
    /// `returned_to_hand(<whose>, by = <who>)`: a monster of theirs went
    /// from the field to the hand by an effect of that player's (Major
    /// Riot). Kinds: the `by` mask.
    pub const RETURNED: u16 = 20;
    /// `drawn(this)`: this card was drawn (Parasite Paracide).
    pub const DRAWN: u16 = 21;
    /// `discarded_from_hand(<whose>)`: they discarded from the hand: a
    /// Trap's activation (Forced Requisition), or, face-up, each time.
    pub const HAND_DISCARD: u16 = 22;
    /// `attacked_monster(this)`: after damage calculation, this card
    /// attacked a monster (Zone Eater, Karakuri Spider). `$event.card` is
    /// that monster.
    pub const ATTACKED_MONSTER: u16 = 23;
    /// `position_changed(this, to = attack|defense)`: this monster changed
    /// from the other battle position to face-up `to` (`position::*`:
    /// Crass Clown, Dream Clown).
    pub const POSITION_CHANGED: u16 = 24;
    /// `direct_damage(<whose>)`: that player took battle damage from a
    /// direct attack (Sebek's Blessing). A Quick-Play or Set card answers
    /// it once the duel is open again.
    pub const DIRECT_DAMAGE: u16 = 25;
    /// `summoned_from_graveyard(<whose>)`: a monster was Special Summoned
    /// from that player's GY (Card of Safe Return).
    pub const SUMMONED_FROM_GRAVE: u16 = 26;
    /// `attacked_face_down(this)`: this face-down Defense Position monster
    /// was attacked and flipped face-up by it, at the start of the Damage
    /// Step, before damage calculation (Blast Sphere, Ancient Lamp).
    /// `$event.card` is the attacker.
    pub const ATTACKED_FACE_DOWN: u16 = 27;
    /// `destroys_by_battle(this)`: this monster destroyed a monster by
    /// battle, which went to the GY, and is still on the field (Zombyra
    /// the Dark). `$event.card` is the destroyed monster.
    pub const BATTLE_DESTROYING: u16 = 28;
    /// `damage_step_end(this)`: the end of the Damage Step of this
    /// monster's attack, it still on the field after damage calculation
    /// (Spear Dragon).
    pub const DAMAGE_STEP_END: u16 = 29;
    /// `tributed_for_summon(this)`: this monster was Tributed for its
    /// player's Tribute Summon or Set and is in the GY; `$event.card` is
    /// the monster summoned or Set (Skull Knight #2). Its trigger waits
    /// for the summon to succeed.
    pub const TRIBUTED_FOR_SUMMON: u16 = 30;
    /// `normal_draw(this)`: its controller, the turn player, is about to
    /// conduct their normal draw; activating it gives the draw up (Freed
    /// the Matchless General).
    pub const NORMAL_DRAW: u16 = 31;
    /// `damage_calculation(this)`: damage calculation of a battle this
    /// monster is in starts, before the players' window (Cipher Soldier).
    pub const DAMAGE_CALCULATION: u16 = 32;
    /// `returned_to_deck(this)`: this card, face-up on the field, was
    /// returned to the Deck; it activates there (Serpentine Princess).
    pub const RETURNED_TO_DECK: u16 = 33;
    /// `added_from_deck(this)`: this card was added from the Deck to the
    /// hand by a card effect, drawing included; it activates in the hand
    /// (Watapon).
    pub const ADDED_FROM_DECK: u16 = 145;
    /// `left_field(this)`: this card, face-up, left the field; its effect
    /// applies at once, with no chain (Spiritual Energy Settle Machine).
    pub const LEFT_FIELD: u16 = 34;
    /// `destroyed_while_equipped(this)`: this Equip Card was destroyed by a
    /// card effect while equipped; it activates in the GY (Smoke Grenade
    /// of the Thief).
    pub const DESTROYED_WHILE_EQUIPPED: u16 = 35;
    /// `equipped_returned_to_hand(this)`: the monster this Equip Card
    /// equipped, its controller's, was returned to the hand and this card
    /// was sent to the GY with it; it activates in the GY (Orb of Yasaka).
    pub const EQUIPPED_RETURNED: u16 = 186;
    /// `banished(this)`: this card was banished, from anywhere; it
    /// activates there, in the banished zone (Giant Rex).
    pub const BANISHED_SELF: u16 = 187;
    /// `monster_returned_to_hand(<whose>)`: monsters on the field returned
    /// to their owner's hand, `whose` the owners; a trigger of a face-up
    /// card, once each time (Spring of Rebirth). `$event.card` is the
    /// first of them its conditions hold for (Spirit's Invitation).
    pub const MONSTER_RETURNED: u16 = 36;
    /// `equip_card_equipped(<whose>)`: an Equip Card of theirs was
    /// equipped to a monster; a trigger of a face-up card, once each time
    /// (Morale Boost).
    pub const EQUIP_CARD_EQUIPPED: u16 = 37;
    /// `equip_card_left_field(<whose>)`: an Equip Card of theirs that was
    /// equipped left the field; once for those leaving at the same time
    /// (Morale Boost).
    pub const EQUIP_CARD_LEFT: u16 = 38;
    /// `destroys_by_battle(equipped)`: the monster this card equips
    /// destroyed one by battle; `$event.card` is it in the GY (Zombie
    /// Tiger).
    pub const EQUIPPED_DESTROYS: u16 = 70;
    /// `battle_damage(equipped, $opp)` (Burning Beast).
    pub const EQUIPPED_DAMAGE: u16 = 71;
    /// `took_effect_damage(who)`: from a card effect, but not from a card
    /// of this card's name (Dark Room of Nightmare).
    pub const EFFECT_DAMAGE: u16 = 72;
    /// `monsters_sent_to_graveyard(who)`: once for the monsters sent to
    /// their GY at the same time (Coffin Seller).
    pub const MONSTERS_TO_GRAVEYARD: u16 = 73;
    /// `monsters_left_field(who)`: a face-up monster of theirs went from its
    /// Monster Zone to the GY, of the same Type on the field as in the GY
    /// (not one DNA Surgery changed); once for those the card's condition
    /// holds for, sent together; a face-up monster's trigger (Gigantic
    /// Cephalotus). `$event.card` is it in the GY.
    pub const MONSTERS_LEFT_FIELD: u16 = 185;
    /// `trap_monster_battled(<whose>)`: after damage calculation, another
    /// Trap Card that is a monster, controlled by `whose` of this card's
    /// controller, battled an opponent's monster that is still on the
    /// field; a face-up monster's trigger (Tiki Curse). `$event.card` is
    /// that opponent's monster.
    pub const TRAP_MONSTER_BATTLED: u16 = 188;
    /// `counter_negated(<whose>)`: a Counter Trap Card of `whose` negated
    /// the activation of an opponent's card or effect; offered once the
    /// chain has resolved, outside the Damage Step (Van'Dalgyon the Dark
    /// Dragon Lord). `counter_negated_types(player)` says what it negated.
    pub const COUNTER_NEGATED: u16 = 189;
    /// `cards_banished()`: cards were banished, from anywhere: once for
    /// those banished together (Soul Absorption).
    pub const CARDS_BANISHED: u16 = 74;
    /// `destroyed_to_graveyard(this)`: this card was destroyed, wherever it
    /// was, and sent to the GY (Granadora). `destroyed_to_graveyard(<who>)`,
    /// `not_by_battle = true` or not: a monster on their field was
    /// (Desrook Archfiend, Pandemonium).
    pub const DESTROYED_TO_GRAVEYARD: u16 = 75;
    /// `spell_counted(this)`: `counts_spells` put a counter on this card
    /// (Tower of Babel).
    pub const SPELL_COUNTED: u16 = 76;
    /// `damage_step_end_attacked(this)`: as `damage_step_end`, for the
    /// monster attacked; the event's card is the attacker (Des Kangaroo).
    pub const DAMAGE_STEP_END_ATTACKED: u16 = 77;
    /// `spell_resolved($user | $opp)`: a Spell Card whose activation wasn't
    /// negated finished resolving; the player who activated it uses the
    /// effect, `$user` in it (Spirit of the Pot of Greed).
    pub const SPELL_RESOLVED: u16 = 78;
    /// `monster_to_defense($user | $opp)`: a face-up Attack Position monster
    /// of theirs was changed to face-up Defense Position; a Set Trap answers
    /// it once the duel is open again (Tragedy).
    pub const MONSTER_TO_DEFENSE: u16 = 130;
    /// `equipped_destroyed_by_battle(this)`: the monster this Equip Card
    /// equipped was destroyed by battle and this card was sent to the GY
    /// with it (Necklace of Command).
    pub const EQUIPPED_DIED_BY_BATTLE: u16 = 131;
    /// `equipped_destroyed(this)`: the monster this Equip Card equipped was
    /// destroyed, by battle or an effect, and this card was sent to the GY
    /// with it (Flint).
    pub const EQUIPPED_DIED: u16 = 132;
}

/// Which summons (`NORMAL | FLIP`), as bits.
pub mod summon {
    pub const NORMAL: u16 = 1;
    pub const SPECIAL: u16 = 2;
    pub const FLIP: u16 = 4;
    pub const TRIBUTE: u16 = 8;
    /// A sigil's `summoned($user, RITUAL)`: a Ritual Summon, a Special
    /// Summon too.
    pub const RITUAL: u16 = 16;
    /// A Fusion Summon, a Special Summon too.
    pub const FUSION: u16 = 32;
}

/// Players as a bit mask: `$user`, `$opp`, and `$user | $opp` for both.
pub mod who {
    pub const USER: u16 = 1;
    pub const OPP: u16 = 2;
}

/// Zones, as player properties (`$user.monster_zone`).
/// `from: field;`: an effect a face-up Spell/Trap uses there, not its
/// activation (Type Zero Magic Crusher). Past `ZONES`.
pub const FROM_FIELD: u16 = 100;
/// `from: face_down;`: a monster's effect it can use while face-down too
/// (Big Shield Gardna). Past `ZONES`.
pub const FROM_FACE_DOWN: u16 = 101;
/// `from: graveyard;`: its phase effect works from the GY (Darklord Marie).
/// Past `ZONES`.
pub const FROM_GRAVE: u16 = 102;
/// `from: granted;`: the effect `grant_this_turn()` gives its player for
/// the rest of the turn (Last Will).
pub const FROM_GRANTED: u16 = 103;
/// `from: later;`: the effect `at_end_phase(<player>)` schedules (Sinister
/// Serpent).
pub const FROM_LATER: u16 = 104;
/// `from: registered;`: the effect `register_battle_damage(...)` makes
/// activate (The Secret of the Bandit).
pub const FROM_REGISTERED: u16 = 105;
/// `from: extra_deck;` on a `summon { ... }` (XY-Dragon Cannon).
pub const FROM_EXTRA: u16 = 160;
/// `from: union;`: a Union Monster's effect while it is an Equip Card by
/// its own effect.
pub const FROM_UNION: u16 = 161;
/// `from: banished;`: an End Phase effect that works while the card is
/// banished (D.D. Scout Plane).
pub const FROM_BANISHED: u16 = 162;
/// OR'd into `Op::Select`'s flags: the number on top of the stack says
/// whether none may be picked (Spell Shield Type-8).
pub const SELECT_OPTIONAL: u16 = 0x40;
/// `select(..., different_names = true)`: no two cards of the same name
/// (Mustering of the Dark Scorpions).
pub const SELECT_DISTINCT: u16 = 0x80;

pub const ZONES: [&str; 8] = ["hand", "deck", "graveyard", "banished", "monster_zone", "spell_trap_zone", "field_zone", "extra_deck"];

/// Card properties (`atk`, `$out.1.atk`).
/// `name`: the card's code, compared with a card name (`name ==
/// harpie_lady`).
/// `equips`: how many Equip Cards are equipped to it (Maha Vailo).
/// `summoned_by`: the card whose effect Special Summoned it, while it is
/// on the field (`summoned_by == monster_reborn`: Call of Darkness).
/// `tributes`: how many monsters were Tributed for its Tribute Summon;
/// `zone`: its zone, 1 to 5 from its controller's left (its opponent's
/// right); `defeated`: how many monsters it has destroyed by battle.
/// `spell_counters`: the Spell Counters on it; `spell_counter_room`: how many
/// more it can be given now (a large number: no limit; 0: it can't hold
/// them).
/// `tributes_atk`: the printed ATK of the monsters Tributed for its Tribute
/// Summon, added up (Maju Garzett).
pub const PROPS: [&str; 16] = [
    "atk", "def", "level", "race", "attribute", "name", "equips", "original_atk", "original_def", "summoned_by", "tributes", "zone", "defeated",
    "spell_counters", "spell_counter_room", "tributes_atk",
];

/// The number of the property `name`.
pub fn prop(name: &str) -> Option<u16> {
    PROPS.iter().position(|p| *p == name).map(|k| k as u16)
}

/// The number of the test `name`.
pub fn test(name: &str) -> Option<u16> {
    TESTS.iter().position(|p| *p == name).map(|k| k as u16)
}

/// `TESTS`, and each test's number in `card_test`: what the engine matches
/// on, so a test is added in one place and its number written nowhere.
macro_rules! tests {
    ($($n:ident = $s:literal,)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        enum TestNumber { $($n),* }
        pub const TESTS: &[&str] = &[$($s),*];
        /// The number of each of [`TESTS`].
        pub mod card_test {
            $(pub const $n: u16 = super::TestNumber::$n as u16;)*
        }
    };
}

// Card tests (`face_up`).
// `summonable`: it could be Special Summoned now, by this card (not a
// Fusion Monster that wasn't properly summoned, nothing that "cannot be
// Special Summoned").
// `attack_position`, `defense_position`: a monster's battle position
// (face-down monsters are in Defense Position).
// `card`: any card (Soul Release: "Target up to 5 cards").
// `being_attacked`: a monster the current attack targets; `attacking`:
// the attacking monster (Sanga of the Thunder).
tests! {
    FACE_UP = "face_up",
    FACE_DOWN = "face_down",
    MONSTER = "monster",
    SPELL = "spell",
    TRAP = "trap",
    SUMMONABLE = "summonable",
    ATTACK_POSITION = "attack_position",
    DEFENSE_POSITION = "defense_position",
    CARD = "card",
    BEING_ATTACKED = "being_attacked",
    ATTACKING = "attacking",
    // A Ritual Monster or Ritual Spell (Senju, Sonic Bird).
    RITUAL = "ritual",
    // An Effect Monster (Backup Soldier's `!effect`).
    EFFECT = "effect",
    // The card whose effect this is (Giant Trunade's `!this_card`).
    THIS_CARD = "this_card",
    // A FLIP monster (Nobleman of Crossout).
    FLIP = "flip",
    // Owned by the effect's user (Monster Recovery).
    OWNED = "owned",
    // Normal or Flip Summoned this turn (Infinite Dismissal).
    SUMMONED_THIS_TURN = "summoned_this_turn",
    // A Continuous Spell or Trap (Mystic Probe, Metal Detector).
    CONTINUOUS = "continuous",
    // A Field Spell (World Suppression).
    FIELD = "field",
    // An Equip Card: an Equip Spell, or a card equipped to a monster
    // (Armored Glass).
    EQUIP_CARD = "equip_card",
    // Attacked this turn (Goblin Attack Force).
    ATTACKED = "attacked",
    // Not the card with the effect (Thousand-Eyes Restrict's "other
    // monsters").
    OTHER = "other",
    // Special Summoned this turn (a Toon can't attack then).
    SPECIAL_SUMMONED_THIS_TURN = "special_summoned_this_turn",
    // An Equip Card with another correct target on the field (Tailor of
    // the Fickle): `other_targets` of it.
    CAN_MOVE_EQUIP = "can_move_equip",
    // A Fusion Monster (Cyber-Stein's pick from the Extra Deck).
    FUSION = "fusion",
    // On the field, either side (Wall of Illusion's attacker still there).
    ON_FIELD = "on_field",
    // Destroyed by the battle just fought, on its way to the GY at the
    // end of the Damage Step (Wall of Illusion doesn't return it).
    BATTLE_DESTROYED = "battle_destroyed",
    // It destroyed a monster by battle this turn (Insect Queen).
    DESTROYED_BY_IT = "destroyed_by_it",
    // On the field on the effect user's side (Kunai with Chain: "a
    // face-up monster you control").
    CONTROLLED = "controlled",
    // A Spell Card activated on the chain whose effect affects 1 player
    // (Mystical Refpanel, rule `affects-one-player`).
    AFFECTS_ONE_PLAYER = "affects_one_player",
    // In a GY, sent there as a material for a Fusion Summon (Supply).
    FUSION_MATERIAL = "fusion_material",
    // A monster on the field that was Special Summoned, face-down too
    // (Jowgen the Spiritualist).
    SPECIAL_SUMMONED = "special_summoned",
    // A Token (Virus Cannon's "except Tokens").
    TOKEN = "token",
    // On the field, it attacked or was attacked this turn, with damage
    // calculated (Mirage Knight).
    BATTLED_THIS_TURN = "battled_this_turn",
    // A Spell whose card activation the effect's user could make now (its
    // conditions and targets), with a free zone if it stays on the field,
    // not one of this card's name (Double Spell, rule `double-spell`).
    COPYABLE = "copyable",
    // An Equip Spell Card that could be equipped to this monster now: its
    // own equip target would take it (Guardian Elma).
    EQUIPS_THIS = "equips_this",
    // A Normal Monster, Normal Spell or Normal Trap (Dark Balter the
    // Terrible's "Normal Spell Card").
    NORMAL = "normal",
    // A Spirit monster (Fengsheng Mirror).
    SPIRIT = "spirit",
    // On the field, Normal Summoned or flipped face-up this turn (a
    // Spirit returns to the hand).
    SUMMONED_OR_FLIPPED_THIS_TURN = "summoned_or_flipped_this_turn",
    // In the GY, destroyed on the field and sent there this turn
    // (Twin-Headed Behemoth).
    DESTROYED_THIS_TURN = "destroyed_this_turn",
    // A face-up card's `no_spirit_return(<filter>)` holds for it
    // (Spiritual Energy Settle Machine).
    KEPT_ON_FIELD = "kept_on_field",
    // A face-up card's `optional_spirit_return(<filter>)` holds for it
    // (Mirror of Yata).
    OPTIONAL_RETURN = "optional_return",
    // A card whose effect on the chain Special Summons (Royal Oppression).
    SUMMONS_MONSTERS = "summons_monsters",
    // The monster this card equips or is linked to (Heart of Clear
    // Water's `cannot_be_destroyed_by_battle(equipped)`, Raregold Armor).
    EQUIPPED = "equipped",
    // A Toon monster.
    TOON = "toon",
    // The attack's target, that the attack turned face-up (Giant Axe Mummy).
    FLIPPED_BY_ATTACK = "flipped_by_attack",
    // A card whose turns are being counted (Pyro Clock of Destiny).
    COUNTING_TURNS = "counting_turns",
    // The monster it will destroy (`destroy_at_standby`) is still on the
    // field (Viser Des).
    HOLDS_CONDEMNED = "holds_condemned",
    // It inflicted battle damage since its controller's last Standby Phase
    // (Mucus Yolk).
    DEALT_BATTLE_DAMAGE = "dealt_battle_damage",
    // In its owner's GY, destroyed by the opponent's effect while the owner
    // had it, and this is the owner's first Standby Phase since (Vampire
    // Lord).
    AVENGED_THIS_STANDBY = "avenged_this_standby",
    // Its link on the chain would destroy 1 Spell or Trap, and only 1
    // (Curse of Royal).
    DESTROYS_ONE_SPELL_TRAP = "destroys_one_spell_trap",
    // Something keeps it from attacking directly (Zombyra the Dark).
    CANNOT_ATTACK_DIRECTLY = "cannot_attack_directly",
    // A Union Monster.
    UNION = "union",
    // A Union Monster equipped by its own effect (Second Goblin).
    UNION_EQUIPPED = "union_equipped",
    // In a GY because it was destroyed by battle (Helpoemer).
    DIED_IN_BATTLE = "died_in_battle",
    // A monster that can be Normal Summoned or Set (Tribute Doll).
    NORMAL_SUMMONABLE = "normal_summonable",
    // A Fusion Monster an effect may Special Summon from the Extra Deck
    // though it isn't a Fusion Summon (Metamorphosis).
    EXTRA_SUMMONABLE = "extra_summonable",
    // A monster with no Union Monster equipped by its own effect.
    UNION_FREE = "union_free",
    // A monster with a Union Monster equipped by its own effect that could
    // be Special Summoned now (Combination Attack).
    CARRIES_UNION = "carries_union",
    // In a GY, destroyed by battle while in Attack Position (Winged Sage
    // Falcos).
    DIED_IN_ATTACK_POSITION = "died_in_attack_position",
    // In a GY, destroyed by battle and face-up at the start of that Damage
    // Step (not turned face-up by the attack: Fox Fire).
    DIED_FACE_UP = "died_face_up",
    // A face-up Union Monster in a Monster Zone with a monster its own
    // effect could equip it to now (Formation Union).
    CAN_EQUIP_AS_UNION = "can_equip_as_union",
    // On the field, its effects not negated.
    EFFECTIVE = "effective",
    // Banished this turn (D.D. Scout Plane).
    BANISHED_THIS_TURN = "banished_this_turn",
    // As `avenged_this_standby`, and it was face-up (Gernia).
    AVENGED_FACE_UP = "avenged_face_up",
    // A Ritual Monster in its owner's hand that some of their other monsters
    // make exactly the Level of (Contract with the Abyss).
    RITUAL_READY = "ritual_ready",
    // A monster on the field that was Special Summoned from a GY (Molten
    // Zombie).
    CAME_FROM_GRAVEYARD = "came_from_graveyard",
    // On the field, Normal or Special Summoned this turn, not Flip Summoned
    // (Dark Magician of Chaos).
    NORMAL_OR_SPECIAL_SUMMONED_THIS_TURN = "normal_or_special_summoned_this_turn",
    // In a GY, sent there this turn (Manticore of Darkness).
    SENT_TO_GRAVEYARD_THIS_TURN = "sent_to_graveyard_this_turn",
    // In a GY, sent there from its owner's Monster Zones (Pinch Hopper).
    SENT_FROM_OWNERS_FIELD = "sent_from_owners_field",
    // A Quick-Play Spell (Invader of Darkness).
    QUICK_PLAY = "quick_play",
    // The attacking monster, its attack a direct one (Piranha Army).
    ATTACKING_DIRECTLY = "attacking_directly",
    // The monster that last inflicted battle damage by a direct attack
    // (Des Counterblow).
    HIT_DIRECTLY = "hit_directly",
    // Face-up as the last turn ended, its controller, the same as now, with
    // no card in their hand (The Agent of Wisdom - Mercury).
    HELD_WITH_EMPTY_HAND = "held_with_empty_hand",
    // Control of it can switch (Mataza the Zapper's can't).
    CONTROL_CAN_CHANGE = "control_can_change",
    // In its owner's GY, sent there from the field by the effect of a
    // Continuous Spell Card, and this is the owner's first Standby Phase
    // since (Malice Doll of Demise).
    SENT_BY_CONTINUOUS_SPELL = "sent_by_continuous_spell",
    // On the field, it can attack again in a row: it hasn't declared 2
    // attacks this turn (Element Dragon).
    CHAIN_ATTACKABLE = "chain_attackable",
    // It could be Special Summoned now ignoring its Summoning conditions
    // (Level Up!): `summonable` without them.
    FREE_SUMMONABLE = "free_summonable",
    // A Fusion Monster that lists exactly 2 Fusion Materials by name
    // (Tainted Goddess' Blessing).
    TWO_NAMED_MATERIALS = "two_named_materials",
    // A Fusion Monster in the effect's user's Extra Deck lists it as a
    // Fusion Material (Dragon Blood Fusion).
    MATERIAL_OF_YOUR_FUSION = "material_of_your_fusion",
    // Its text says it is Summoned only while its summoner controls a card
    // it names, and they do (Guardian's Call).
    ITS_CARD_IS_FACE_UP = "its_card_is_face_up",
    // A monster on the field that hasn't used the effect a sigil gives it
    // this turn (Jin Trio).
    GIFT_UNUSED = "gift_unused",
    // A Fusion Summoned monster on the field.
    FUSION_SUMMONED = "fusion_summoned",
    // A Counter Trap Card (Jin Trio can't answer one).
    COUNTER_TRAP = "counter_trap",
    // Its latest activation on the chain can be negated (Solemn Relic).
    NEGATABLE = "negatable",
    // An effect could add it to its owner's hand: not while they may only
    // draw from their Deck (Mulligan's Offer).
    ADDABLE = "addable",
    // The card its player chose as they gained the sigil (Set It Up).
    CHOSEN_CARD = "chosen_card",
    // It has none of the names of the monsters destroyed together with
    // `$event.card`, which their player controlled (Grandmaster's Scroll).
    OTHER_NAME_THAN_DESTROYED = "other_name_than_destroyed",
    // In its owner's GY, destroyed by a card effect from anywhere, and this
    // is the owner's first Standby Phase since (Sacred Phoenix of Nephthys).
    EFFECT_DESTROYED_THIS_STANDBY = "effect_destroyed_this_standby",
    // It inflicted battle damage by a direct attack since its controller's
    // last Standby Phase (Silent Swordsman LV5).
    DEALT_DIRECT_DAMAGE = "dealt_direct_damage",
    // In a GY, destroyed by battle, and it had been flipped face-up while on
    // the field, by any means (Batteryman Micro-Cell).
    DIED_FLIPPED = "died_flipped",
    // On the field, Normal Summoned (not Set) without the Tributes its Level
    // needs (Mist Archfiend).
    SUMMONED_WITHOUT_TRIBUTES = "summoned_without_tributes",
    // On the field with the highest ATK, as this card last had it (Pole
    // Position; rule `pole-position`).
    HELD_STRONGEST = "held_strongest",
    // The face-up monster the effect's user controls with the lowest ATK, or
    // the highest: one, the leftmost of those tied (Protect the Weak,
    // Sacrifice the Weak).
    YOUR_WEAKEST = "your_weakest",
    YOUR_STRONGEST = "your_strongest",
    // Normal Summoned this turn, not Set or Flip Summoned, and face-up
    // since (Conscription Drum).
    NORMAL_SUMMONED_THIS_TURN = "normal_summoned_this_turn",
    // On the field as a monster, a Trap Card that Special Summoned itself
    // (Living Traps).
    TRAP_MONSTER = "trap_monster",
    // Of the Types of its player's Duel Spirit's focus (Spirit Mode).
    FOCUS = "focus",
    // With the name of its player's Duel Spirit (Manifest).
    SPIRIT_MONSTER = "spirit_monster",
    // Its player's own, with the name of a card they won from the card
    // roulette this run (Souvenir).
    WON_FROM_ROULETTE = "won_from_roulette",
    // A monster that didn't attack in its controller's last turn (Smoke
    // Ring).
    RESTED = "rested",
    // A monster with no Spell/Trap Card in its column's Spell & Trap Zone
    // (Chimney).
    NOTHING_BEHIND = "nothing_behind",
    // In the Spell & Trap Zone behind the monster being attacked (Fire
    // Blanket).
    BEHIND_ATTACKED = "behind_attacked",
    // A focus monster equipped by Dragonriders' effect that another Dragon of
    // the player's could be equipped with.
    CAN_CHANGE_MOUNT = "can_change_mount",
    // A monster equipped with a Normal Spell Card by Spelleater's effect.
    HOLDS_A_SPELL = "holds_a_spell",
    // A face-up Dragon of the player's that could be.
    CAN_SWALLOW = "can_swallow",
    // A Normal Spell Card: not Quick-Play, Equip, Field, Ritual or Continuous.
    NORMAL_SPELL = "normal_spell",
    // Tribute Summoned by removing Spell Counters from its player's Duel
    // Spirit (Feeding Time).
    SUMMONED_BY_SPIRIT_COUNTERS = "summoned_by_spirit_counters",
    // A monster equipped with a Warrior monster (Spiral Charge).
    EQUIPPED_WITH_WARRIOR = "equipped_with_warrior",
}

/// What a `lists:` entry lists a card for.
pub const LIST_KINDS: [&str; 3] = ["mention", "special_summon", "material"];

/// What an effect does, for the AI.
pub mod category {
    /// Destroys cards of both players without choosing (Dark Hole).
    pub const DESTROY_ALL: u16 = 1;
    /// Destroys only the opponent's cards.
    pub const DESTROY_OPP: u16 = 2;
    pub const EQUIP: u16 = 4;
    /// Damages the opponent.
    pub const DAMAGE: u16 = 8;
    pub const RECOVER: u16 = 16;
    /// Special Summons (Monster Reborn).
    pub const REVIVE: u16 = 32;
    /// Stays on the field with a lasting effect (Swords of Revealing Light).
    pub const LASTING: u16 = 64;
    /// Destroys a Spell or Trap (De-Spell).
    pub const DESTROY_SPELL: u16 = 128;
    pub const DRAW: u16 = 256;
    pub const BANISH: u16 = 512;
    /// Changes battle positions (Stop Defense).
    pub const POSITION: u16 = 1024;
    /// Returns cards to the hand (Hane-Hane).
    pub const BOUNCE: u16 = 2048;
    /// Fusion Summons: its targets are the engine's Fusion choices.
    pub const FUSION: u16 = 4096;
    /// Adds cards from the GY or Deck to the hand (Magician of Faith).
    pub const TO_HAND: u16 = 8192;
    /// Takes control of the opponent's monsters (Change of Heart, Snatch
    /// Steal): like `REVIVE`, it needs a free Monster Zone.
    pub const CONTROL: u16 = 16384;
    // The last: a category is a smart short (bit 15 doesn't fit).
}

#[cfg(test)]
mod tests {
    /// Two branches that each add an event or a rule can pick the same
    /// number, and nothing else would say so: one card then does what the
    /// other says.
    #[test]
    fn no_two_events_rules_or_limits_share_a_number() {
        for module in ["event", "rule", "summon_rule", "continuous", "limit", "position"] {
            let source = include_str!("op.rs").replace('\r', "");
            let start = source.find(&format!("pub mod {module} {{")).expect(module);
            let body = &source[start..start + source[start..].find("\n}\n").expect("its end")];
            let mut seen: Vec<(&str, &str)> = Vec::new();
            for line in body.lines() {
                let Some((name, number)) = line.trim().strip_prefix("pub const ").and_then(|l| l.strip_suffix(';')).and_then(|l| l.split_once(": u16 = ")) else { continue };
                if let Some((other, _)) = seen.iter().find(|(_, n)| *n == number) {
                    panic!("op::{module}: {name} and {other} are both {number}");
                }
                seen.push((name, number));
            }
            assert!(seen.len() > 3, "op::{module}: read {}", seen.len());
        }
    }
}
