//! The duel engine: a request/response loop.
//!
//! The engine asks one player at a time for a decision ([`Duel::prompt`]).
//! Callers read [`Duel::legal_actions`], pick one, and pass it to
//! [`Duel::apply`], which returns the [`Event`]s it caused.
//!
//! The engine knows the rules of the game; every card effect is YGOScript,
//! run by the VM in `script`. A card without a script has no effects.
//!
//! Activating a card starts (or adds to) a **chain**: each activation is a
//! link, and the other player gets a window to respond. Once both players
//! pass in a row the chain resolves, last link first. Windows also open on
//! summons, attack declarations, damage calculation and the turn player
//! entering the Battle or End Phase. A window is only shown to a player who
//! has something to activate in it, unless they asked to stop at every
//! window ([`Duel::set_full_chain`]).
//!
//! A battle follows the damage step: a face-down attack target is flipped
//! face-up, a window opens at damage calculation, then damage is
//! calculated.

use std::cmp::Ordering;
use std::collections::VecDeque;

use rand::SeedableRng;

use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::action::{Action, AttackTarget};
use crate::card::{CardData, CardDb, CardId, CardKind, Subtype};
use crate::effects::{Choice, Continuous, Controller, During, EffectDecl, Trigger};
use crate::event::Event;
use crate::state::*;
use crate::{DuelError, Phase};

mod types;
mod ctx;
mod util;
pub use types::*;
use ctx::Ctx;
use sigils::News;
pub use sigil_marks::SigilStats;
pub use sigils::{SigilManner, SigilUse};

/// Why LP change: battle damage, effect damage, or anything else (a gain,
/// LP paid or lost).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LpCause {
    Battle,
    Burn,
    Other,
}
pub use util::*;

// Queries: what the duel looks like and what may be done.
mod stats;
mod lasting;
mod marks;
pub use marks::{Marks, Timer};
mod legal;

// Running the duel.
mod apply;
mod turn;
mod chain;
mod battle;
mod zones;
mod script;
mod last_turn;
mod counters;
mod returns;
mod luck;
mod restrict;
mod sigils;
mod spirit;
mod dragons;
mod spelleater;
mod riders;
mod champions;
mod graves;
pub use dragons::OwnTurn;
pub use spirit::{PLACES_COUNTERS, TOP_RANK, beats};
mod sigil_damage;
mod sigil_rituals;
mod sigil_start;
mod foresee;
mod sigil_marks;
mod sigil_uses;
mod sigil_shield;

#[derive(Debug, Clone)]
pub struct Duel {
    /// Shared: a copy of the Duel (the AI trying something) is cheap.
    db: std::sync::Arc<CardDb>,
    cfg: DuelConfig,
    pub players: [Player; 2],
    pub turn: u32,
    pub turn_player: PlayerId,
    pub phase: Phase,
    pub result: Option<DuelResult>,
    chain: Vec<Link>,
    window: Option<Window>,
    /// A triggered effect choosing its targets (or whether to activate).
    choosing: Option<Pending>,
    /// Bait Doll's Trap: activated once the link resolving now is done
    /// (`force_activate`).
    forced: Option<Pending>,
    /// `choosing` is that forced activation: no Pass, and it resolves
    /// with no response.
    forcing: bool,
    /// Double Spell's copied Spell: its user chooses its targets once the
    /// link resolving now is done, and it resolves with no chain.
    copied: Option<Pending>,
    /// Serial Spell: the Spell being copied resolves with no cost, its
    /// conditions not checked (rule `serial-spell`).
    serial_copy: bool,
    /// `choosing` is that copied Spell: no Pass, resolved unchained.
    copying: bool,
    todo: VecDeque<Todo>,
    /// Things caused while resolving, run before what was already waiting.
    spawned: Vec<Todo>,
    stop_always: [bool; 2],
    rng: ChaCha8Rng,
    /// The decks as given (before shuffling), for the record.
    decks: [Vec<CardId>; 2],
    steps: Vec<Step>,
    /// The attack being made: the attacker and its target.
    attack: Option<(CardRef, AttackTarget, Tracked)>,
    /// The attack's target is a monster of the attacker's controller's
    /// own (Ancient Lamp), till the attack ends.
    pub(super) attack_on_own: bool,
    /// The Special Summon under way ignores Summoning conditions (Level
    /// Up!).
    pub(super) free_summon: bool,
    /// The monster that attacked this Battle Phase, while only one may
    /// (The Dark Door): its uid.
    pub(super) bp_attacker: Option<u32>,
    /// Each Fusion Summoned monster (as it is on the field) and the
    /// materials used for it (as they are in the GY): De-Fusion, Supply.
    pub(super) fusion_mats: Vec<(Tracked, Vec<Tracked>)>,
    /// The groups `leave_together` makes: their player, and the cards, the
    /// card with the rule first (Destiny Board).
    pub(super) together: Vec<(PlayerId, Vec<Tracked>)>,
    /// Damage calculation is underway.
    in_damage_calc: bool,
    /// The last battle damage each player took (Sebek's Blessing).
    last_battle_damage: [i32; 2],
    /// Monsters destroyed as the Battle Phase ends (Sword of Dragon's
    /// Soul).
    doomed_at_battle_end: Vec<Tracked>,
    /// Monsters destroyed at the end of this Damage Step (Destruction
    /// Punch).
    pub(super) doomed_at_damage_end: Vec<Tracked>,
    /// Monsters whose control goes back as the Battle Phase ends (Magical
    /// Arm Shield).
    control_back_at_battle_end: Vec<Tracked>,
    /// The chain stopped resolving at its last link until this player
    /// picks a card.
    picking: Option<Picking>,
    /// A scripted link's VM, stopped for a player's answer (see `script`).
    vm_suspended: Option<(script::VmState, Ctx)>,
    /// A `special_summon` waits for the player to choose a monster's
    /// position: (who, the resolving card, the monster).
    choosing_position: Option<(PlayerId, CardId, CardId)>,
    /// A `choose_player()` waits for this player to choose (for this card).
    choosing_player: Option<(PlayerId, CardId)>,
    /// A `normal_summon_or_set` waits for this player to Normal Summon or
    /// Set a monster (for this card's effect).
    choosing_summon: Option<(PlayerId, CardId)>,
    /// With `choosing_summon`: a `normal_summon_untributed` (Mausoleum of
    /// the Emperor): a monster that needs this many Tributes, summoned
    /// without them, as the turn's Normal Summon/Set. 0: any summon.
    choosing_untributed: u8,
    /// A `call_coin()` waits for this player's call (for this card).
    calling_coin: Option<(PlayerId, CardId)>,
    /// An `ask(...)` waits for this player's yes or no (for this card,
    /// the question).
    asking: Option<(PlayerId, CardId, String)>,
    /// A `declare(...)` waiting on a player: (player, card, what, the
    /// options).
    declaring: Option<(PlayerId, CardId, DeclareKind, Vec<String>, Vec<u16>)>,
    /// `special_summon(..., position = attack_or_set)` waits on the
    /// player's choice: face-down Defense instead of face-up.
    choosing_set: bool,
    /// Banished cards coming back (Dimensionhole, Lightforce Sword).
    pub(super) returns: Vec<TimedReturn>,
    /// Cards that went to a GY this turn and why (Lady Panther, Fairy
    /// Guardian).
    pub(super) grave_log: Vec<GraveLog>,
    /// Effects granted for the rest of a turn, not used yet (Last Will).
    pub(super) grants: Vec<Grant>,
    /// Effects scheduled for an End Phase to come (Sinister Serpent).
    pub(super) laters: Vec<Later>,
    /// Monsters destroyed by battle this turn, now in their owner's GY:
    /// (owner, card, controller, position), the latest last (Time
    /// Machine's `special_summon(..., to = before)`).
    pub(super) battle_graves: Vec<(PlayerId, CardId, PlayerId, Position)>,
    /// Players who take no battle damage this turn, by turn (Waboku).
    pub(super) no_damage_turn: Vec<(PlayerId, u32)>,
    /// Players who take no damage at all, through that turn (Crush Card
    /// Virus).
    pub(super) no_damage_until: Vec<(PlayerId, u32)>,
    /// Chain links (by place on the chain) applied to the other player
    /// as they resolve (Mystical Refpanel); cleared with the chain.
    pub(super) to_other_player: Vec<usize>,
    /// Players whose monsters can't be destroyed by battle this turn
    /// (Waboku).
    pub(super) battle_proof_turn: Vec<(PlayerId, u32)>,
    /// Monsters leaving a Monster Zone now, and whose zone (Last Will).
    leaving_monsters: Vec<(CardId, PlayerId)>,
    /// Face-up monsters leaving a Monster Zone now that are the Type on the
    /// field that they are in the GY (Gigantic Cephalotus).
    leaving_same_type: Vec<CardId>,
    /// The Types face-up monsters had on the field as they went to a GY this
    /// turn (The World Tree: "a face-up Plant-Type monster").
    left_races: Vec<(CardId, Vec<String>)>,
    /// Equip Cards sent to the GY with their monster, which may go to the
    /// hand: the monster's uid, the Equip Card, and whose it was (Orb of
    /// Yasaka).
    lost_equips: Vec<(crate::pile::Uid, CardId, PlayerId)>,
    /// Cards in a GY coming back at a Standby Phase (Revival Jam).
    pub(super) timed_summons: Vec<TimedSummon>,
    /// Cards an effect of the opponent's took from their owner's Deck in
    /// this step (Penguin Knight).
    opp_milled: Vec<CardId>,
    /// The face-up monsters Kotodama saw last (a newcomer with one's name
    /// is destroyed).
    kotodama_seen: Vec<Tracked>,
    /// Face-up cards destroyed on the field since the last state check
    /// (the Toons go with Toon World).
    destroyed_up: Vec<CardId>,
    /// A second Battle Phase for this player in this turn (Weather
    /// Report).
    pub(super) second_battle: Option<(PlayerId, u32)>,
    /// Cards in another player's Deck or hand, and their owners (Parasite
    /// Paracide).
    pub(super) foreign: Vec<(Uid, PlayerId)>,
    /// Cards a player took from the opponent's GY to use (Graverobber):
    /// (card, who has it).
    pub(super) borrowed: Vec<(Uid, PlayerId)>,
    /// The last discards from a hand: whose, how many together, and the
    /// happenings they started at (Forced Requisition's activation).
    pub(super) last_discard: Option<(PlayerId, u32, usize)>,
    /// Field cards that left the field during this step, and the ATK each
    /// had there (see `Left`): `sum(atk, ...)` of destroyed monsters (Time
    /// Wizard's damage), and `count(card, $out.1)` of the cards a
    /// `destroy` took ("if you do").
    pub(super) left_atk: Vec<Left>,
    /// Phases a player skips the next time they come (`skip_next`: Time
    /// Seal's Draw Phase, Solomon's Lawbook's Standby Phase).
    pub(super) skips: Vec<(PlayerId, Phase)>,
    /// Marked monsters (`mark`) that left the field, still marked till
    /// they are placed on it again: The Immortal of Thunder's trigger in
    /// the GY (it may wait past this step).
    pub(super) marked_left: Vec<Uid>,
    /// The players who take no battle damage from the battle being fought
    /// (Kuriboh).
    pub(super) no_battle_damage: [bool; 2],
    /// The Battle Phase of that turn was ended by an effect (The Unhappy
    /// Maiden): no more attacks, on to Main Phase 2.
    pub(super) battle_ended: Option<u32>,
    /// What the first link of the chain answered: chained cards can still
    /// answer it.
    chain_cause: Option<WindowCause>,
    /// The opponent's monsters when the current attack was declared.
    attack_field: Vec<Tracked>,
    /// The turn player decides whether the attack of the monster in this
    /// zone is replayed.
    replaying: Option<usize>,
    /// The attacker whose target the opponent is picking (Patrician of
    /// Darkness).
    choosing_attack_target: Option<usize>,
    /// The player whose card effect is resolving.
    effect_player: Option<PlayerId>,
    /// Triggered effects are going on one chain together: no one answers
    /// it until the last is on.
    building: bool,
    /// Cards destroyed instead of Traps by the link they answered (Fake
    /// Trap), till the chain is resolved.
    decoys: Vec<Decoy>,
    /// Players whose monsters a link on the chain doesn't destroy (White
    /// Hole), till the chain is resolved.
    spared: Vec<Spared>,
    /// The effects used this turn that can be once a turn (`limit:
    /// once_per_turn`): their player, card name and effect.
    used_this_turn: Vec<(PlayerId, String, u16)>,
    /// Likewise for the duel (`limit: once_per_duel_by_name`: Twin-Headed
    /// Behemoth).
    used_this_duel: Vec<(PlayerId, String, u16)>,
    /// Second Coin Toss used this turn, by player.
    coin_redos: Vec<(PlayerId, u32)>,
    /// Attacks declared so far in the duel: each starts a new battle.
    battles: u32,
    /// The effects used in a battle (`limit: once_per_battle`: Injection
    /// Fairy Lily): the card's uid, the effect and the battle.
    used_this_battle: Vec<(u32, u16, u32)>,
    /// `from: registered;` effects waiting this turn (The Secret of the
    /// Bandit).
    registered: Vec<Registered>,
    /// After the Struggle: (the turn, its player).
    struggles: Vec<(u32, PlayerId)>,
    /// The monsters that battled while After the Struggle applied.
    struggle_marks: Vec<Tracked>,
    /// The resolving effect: its card and its targets (Heart of Clear
    /// Water, Magic Reflector).
    effect_link: Option<(Option<Tracked>, Vec<Tracked>)>,
    /// The player whose activations are being listed (Royal Oppression's
    /// effect is whoever's asks).
    asking_for: std::cell::Cell<Option<PlayerId>>,
    /// Planning an effect whose cost isn't paid (Spelleater's Rank III).
    waived: std::cell::Cell<bool>,
    /// A sigil's filter is being read for "every Type and Attribute": the
    /// Types are the monster's without it.
    reading_types: std::cell::Cell<bool>,
    /// A filter is read as if no monster was Summoned this turn
    /// (`can_attack_when_summoned`).
    summon_turn_unseen: std::cell::Cell<bool>,
    /// The cards a sigil's cost would take, while it is asked whether it
    /// could still do what it must: no zone has them.
    paying_with: std::cell::RefCell<Vec<CardRef>>,
    /// Monsters whose attacks pierce, or can be direct, this turn.
    turn_grants: Vec<TurnGrant>,
    /// Players who may activate a Trap Card from the hand, each once, and in
    /// which turn (Makyura the Destructor).
    hand_traps: Vec<(PlayerId, u32)>,
    /// Timidity's.
    set_shields: Vec<SetShield>,
    /// The Draw Phases each player still skips (Reckless Greed).
    skip_draws: [u32; 2],
    /// The turn each player was told they can't draw in their next Draw
    /// Phase (Penalty Game!).
    draw_locks: [Option<u32>; 2],
    /// The player whose battle damage is doubled in this battle (Cross
    /// Counter): the other player's monster inflicts it.
    double_damage: [bool; 2],
    /// Union Attack: the monster (uid), its controller, the turn, and the
    /// ATK it gained at the start of that turn's Battle Phase.
    union_attacks: Vec<(crate::pile::Uid, PlayerId, u32, Option<i32>)>,
    /// Vampire Lord's.
    avenged: Vec<Avenged>,
    /// Monsters sent from the field to the GY by a Continuous Spell Card's
    /// effect, till their owner's next Standby Phase is over (Malice Doll
    /// of Demise).
    spell_sent: Vec<Avenged>,
    /// Monsters destroyed by a card effect, from anywhere, and sent to the
    /// GY, till their owner's next Standby Phase is over (Sacred Phoenix of
    /// Nephthys).
    effect_destroyed: Vec<Avenged>,
    /// Continuous Destruction Punch's attackers to destroy at the end of
    /// the Damage Step, with the card whose effect it is.
    punched: Vec<(Tracked, CardId, PlayerId)>,
    /// Cards face-up in a Deck, and those drawn face-up, still in the hand
    /// (Pharaoh's Treasure).
    deck_face_up: Vec<crate::pile::Uid>,
    drawn_face_up: Vec<crate::pile::Uid>,
    /// The attack's target, turned face-up by the attack (Giant Axe Mummy,
    /// 8-Claws Scorpion).
    attack_flipped: Option<Tracked>,
    /// Last Turn resolved this turn, and what it still does.
    last_turn: Option<LastTurn>,
    /// Card names a player can't activate (cards or effects) for the rest
    /// of the turn (Sangan's search).
    name_locks: Vec<(PlayerId, String)>,
    /// Triggers of monsters Tributed for the summon under way (Sangan):
    /// they start once it succeeds (or is negated), in its window.
    summon_triggers: Vec<Todo>,
    /// The monsters of the last summon, if more than one were summoned at
    /// the same time (Multiply, Valkyrion): one summon, one window
    /// (`$event.cards`).
    summon_group: Vec<CardRef>,
    /// Monsters taken off the field, not yet put anywhere: one put in the
    /// GY next is "sent from the field to the GY" (Sangan).
    leaving_field: Vec<CardId>,
    /// What happened this turn that Set Traps answer (`Trigger::Happened`),
    /// and how many of them windows were opened for.
    happenings: Vec<Happening>,
    happenings_open: usize,
    /// A card is being destroyed: by an effect of whose card (`Some(None)`:
    /// by battle or the rules).
    destroying: Option<Option<PlayerId>>,
    /// Players who can't activate or Set Spell/Trap Cards before this
    /// turn (Cold Wave): (the player, the turn it ends).
    no_spell_traps: Vec<(PlayerId, u32)>,
    /// Players who can't change their monsters' battle positions during
    /// one turn of theirs (Mesmeric Control): (the player, that turn).
    position_locks: Vec<(PlayerId, u32)>,
    /// Players who can't Normal, Flip or Special Summon for one turn (Dark
    /// Magic Curtain): (the player, that turn, the card that may still
    /// Special Summon).
    summon_locks: Vec<(PlayerId, u32, CardId)>,
    /// `graveyard_banish_from_field`: (player, turn) (Spirit
    /// Elimination).
    pub(crate) grave_field_locks: Vec<(PlayerId, u32)>,
    /// Turns in which no face-down monster can be attacked (A Feint Plan).
    pub(super) face_down_safe: Vec<u32>,
    /// Monsters destroyed by battle whose effects are negated, as the
    /// card on the field and as the card in the GY (Dark Ruler Ha Des):
    /// a card that leaves the GY is a new card, no longer negated.
    pub(super) battle_negated: Vec<Tracked>,
    /// While a monster destroyed by battle goes: the monster that
    /// destroyed it, its `destroyed_by_battle` effect's `$event.card`.
    pub(super) battle_killer: Option<CardRef>,
    /// The monster destroyed by battle that `destroy_as` is moving is
    /// shuffled into its owner's Deck, not sent to the GY (Grave Protector).
    pub(super) battle_shuffle: bool,
    /// The same, placed on the bottom of its owner's Deck (Amazoness
    /// Trainee).
    pub(super) battle_bottom: bool,
    /// The monster `destroy_as` is moving goes on top of its owner's Deck, not
    /// to the GY (Mystic Swordsman LV6).
    pub(super) destroy_to_top: bool,
    /// GY monsters whose Tribute to be Special Summoned was just paid
    /// (Tyrant Dragon), for the summon under way.
    pub(super) grave_tribute_paid: Vec<CardRef>,
    /// The LP amount chosen for the cost being paid (`lp_amount`: Bark of
    /// Dark Ruler).
    pub(super) lp_amount_answer: Option<i32>,
    /// The link whose `lp_amount` is being chosen: its cost is paid once
    /// the player declares it.
    pub(super) lp_amount_link: Option<usize>,
    /// The link whose `target(..., by = $opp)` the opponent is choosing
    /// (Soul Demolition).
    pub(super) opp_target_link: Option<usize>,
    /// That link's cost is paid already: its own player chooses, for the
    /// effect they said it is (`choose_effect`).
    pub(super) targets_after_cost: bool,
    /// The turn a `normal_draw` effect was activated in (the normal draw is
    /// given up), and the turn one resolved in (no other then).
    pub(super) normal_draw_given_up: Option<u32>,
    pub(super) normal_draw_used: Option<u32>,
    /// What the next Trap Card Special Summoned is (`as_trap_monster`).
    pub(super) trap_monster_next: Option<crate::state::TrapMonster>,
    /// What the Tokens an effect Summons next are given.
    pub(super) token_next: Option<TokenNext>,
    /// The link whose cost's `declare` is being answered, and the answer,
    /// for its cost (Array of Revealing Light).
    pub(super) cost_declare_link: Option<usize>,
    pub(super) cost_declared: Vec<u16>,
    /// The LP each player paid as costs during their own turns: (the
    /// turn, the LP), each payment (Life Absorbing Machine).
    pub(super) lp_paid: [Vec<(u32, i32)>; 2],
    /// Monsters discarded or Tributed: (the turn, whose hand or field it
    /// left, its Types there) (Super Rejuvenation).
    pub(super) discarded_tributed: Vec<(u32, PlayerId, Vec<String>)>,
    /// Monsters that may attack once more this turn (Gray Wing): (the
    /// monster, the turn).
    pub(super) extra_attacks: Vec<(Tracked, u32)>,
    /// The opponent's monsters a player may, and must, Tribute as their
    /// own (Soul Exchange): (the player, the monster, that turn).
    tribute_as_own: Vec<(PlayerId, Tracked, u32)>,
    /// Players who can't conduct their Battle Phase (Soul Exchange): (the
    /// player, that turn).
    no_battle_phase: Vec<(PlayerId, u32, CardId)>,
    /// Monsters that can't be Tributed for a Tribute Summon (Multiply's
    /// Kuriboh Tokens).
    untributable: Vec<crate::pile::Uid>,
    /// Monsters that can't be Tributed for a Tribute Summon in the turn
    /// (second) they were summoned (Dandylion's Fluff Tokens).
    untributable_turn: Vec<(crate::pile::Uid, u32)>,
    /// Deck Devastation Virus: whose draws are watched, by whom, the ATK
    /// that destroys a monster drawn, and the last turn it lasts.
    deck_viruses: Vec<(PlayerId, PlayerId, i32, u32)>,
    /// Monsters just Special Summoned from a GY, till their summon is
    /// done: (the monster, whose GY, whether a chain still had links to
    /// resolve, so an optional "when" missed its timing).
    from_grave: Vec<(crate::pile::Uid, PlayerId, bool)>,
    /// ATK set till the Battle Phase ends (Fairy Box).
    battle_atk: Vec<(Tracked, i32)>,
    /// The turn Reverse Trap was activated: effects that add or subtract
    /// ATK or DEF are reversed in it until the End Phase.
    reversed_turn: Option<u32>,
    /// The turn player did something in this phase (Cold Wave's "at the
    /// start of Main Phase 1").
    phase_acted: bool,
    /// Cards banished instead of going to the GY (Banisher of the Light),
    /// not yet shown: (owner, card).
    banished_instead: Vec<(PlayerId, CardId)>,
    /// What The Third Gate counted since the last step (`Event::Counted`).
    counted: Vec<Event>,
    /// Players whose next turn is skipped (Gamble).
    skip_turns: Vec<PlayerId>,
    /// Cards taken out of a hand, Deck, GY or banished pile by the step
    /// running now, so the step's slots that point further along the pile
    /// can move up (Painful Choice's pick after the rest left the Deck).
    pile_taken: Vec<CardRef>,
    /// Damage for cards sent to a GY, dealt at the next state check
    /// (Skull Invitation): (the owner, the damage).
    grave_damage: Vec<(PlayerId, i32, PlayerId, Option<Tracked>)>,
    /// What effects leave behind past their card (`lasting.rs`).
    lasting: lasting::Lasting,
    /// The link whose cost removes Spell Counters from its player's field,
    /// and the cards picked so far, one for each counter (Mega Ton Magical
    /// Cannon).
    pub(super) counter_cost_link: Option<usize>,
    pub(super) counter_picks: Vec<CardRef>,
}

impl Duel {
    /// Create a duel, shuffle both decks, deal opening hands and enter the
    /// first turn's Draw Phase. Returns the duel and the opening events.
    pub fn new(mut db: CardDb, decks: [Vec<CardId>; 2], cfg: DuelConfig) -> Result<(Self, Vec<Event>), DuelError> {
        for deck in decks.iter().chain(cfg.extra.iter()) {
            if let Some(&id) = deck.iter().find(|&&id| db.get(id).is_none()) {
                return Err(DuelError::UnknownCard(id));
            }
        }
        // Each sigil and curse, a copy too, stands in the card list as an
        // entry of its own.
        let mut sigil_ids: [Vec<CardId>; 2] = Default::default();
        for (n, (p, s)) in cfg.sigils.iter().enumerate().flat_map(|(p, l)| l.iter().map(move |s| (p, s))).enumerate() {
            let id = SIGIL_ID_BASE + n as CardId;
            if let Some(src) = &s.script {
                db.insert_sigil_source(id, src, &s.name).map_err(DuelError::Scripts)?;
            } else if !db.insert_sigil(id, &s.id, &s.name) {
                return Err(DuelError::UnknownSigil(s.id.clone()));
            }
            sigil_ids[p].push(id);
        }
        let mut rng = ChaCha8Rng::seed_from_u64(cfg.seed);
        let given = decks.clone();
        // Each card is its own (rule `targets-are-cards`): its owner and
        // its place in the decklist as given, Extra Deck after Main.
        let dealt = |p: PlayerId, ids: &[CardId], from: usize| -> Vec<Card> { ids.iter().enumerate().map(|(i, &id)| Card::dealt(p, from + i, id)).collect() };
        let [d0, d1] = &decks;
        let (mut d0, mut d1) = (Pile::from_cards(dealt(0, d0, 0)), Pile::from_cards(dealt(1, d1, 0)));
        d0.shuffle(&mut rng);
        d1.shuffle(&mut rng);
        let mut duel = Duel {
            db: std::sync::Arc::new(db),
            players: [Player::with_deck(d0), Player::with_deck(d1)],
            turn: 0,
            turn_player: cfg.first_player,
            phase: Phase::Draw,
            result: None,
            chain: Vec::new(),
            window: None,
            choosing: None,
            forced: None,
            forcing: false,
            copied: None,
            serial_copy: false,
            copying: false,
            todo: VecDeque::new(),
            spawned: Vec::new(),
            stop_always: [false; 2],
            rng,
            cfg,
            decks: given,
            steps: Vec::new(),
            attack: None,
            attack_on_own: false,
            free_summon: false,
            bp_attacker: None,
            fusion_mats: Vec::new(),
            together: Vec::new(),
            in_damage_calc: false,
            last_battle_damage: [0; 2],
            doomed_at_battle_end: Vec::new(),
            doomed_at_damage_end: Vec::new(),
            control_back_at_battle_end: Vec::new(),
            picking: None,
            vm_suspended: None,
            choosing_position: None,
            choosing_player: None,
            choosing_summon: None,
            choosing_untributed: 0,
            calling_coin: None,
            asking: None,
            declaring: None,
            choosing_set: false,
            returns: Vec::new(),
            grave_log: Vec::new(),
            grants: Vec::new(),
            laters: Vec::new(),
            battle_graves: Vec::new(),
            no_damage_turn: Vec::new(),
            no_damage_until: Vec::new(),
            to_other_player: Vec::new(),
            battle_proof_turn: Vec::new(),
            leaving_monsters: Vec::new(),
            leaving_same_type: Vec::new(),
            left_races: Vec::new(),
            lost_equips: Vec::new(),
            timed_summons: Vec::new(),
            opp_milled: Vec::new(),
            kotodama_seen: Vec::new(),
            destroyed_up: Vec::new(),
            second_battle: None,
            foreign: Vec::new(),
            borrowed: Vec::new(),
            last_discard: None,
            left_atk: Vec::new(),
            skips: Vec::new(),
            no_battle_damage: [false; 2],
            marked_left: Vec::new(),
            battle_ended: None,
            chain_cause: None,
            attack_field: Vec::new(),
            replaying: None,
            choosing_attack_target: None,
            effect_player: None,
            building: false,
            decoys: Vec::new(),
            spared: Vec::new(),
            used_this_turn: Vec::new(),
            used_this_duel: Vec::new(),
            turn_grants: Vec::new(),
            hand_traps: Vec::new(),
            set_shields: Vec::new(),
            skip_draws: [0; 2],
            draw_locks: [None; 2],
            double_damage: [false; 2],
            union_attacks: Vec::new(),
            avenged: Vec::new(),
            spell_sent: Vec::new(),
            effect_destroyed: Vec::new(),
            punched: Vec::new(),
            deck_face_up: Vec::new(),
            drawn_face_up: Vec::new(),
            attack_flipped: None,
            coin_redos: Vec::new(),
            battles: 0,
            used_this_battle: Vec::new(),
            registered: Vec::new(),
            struggles: Vec::new(),
            struggle_marks: Vec::new(),
            effect_link: None,
            asking_for: std::cell::Cell::new(None),
            waived: std::cell::Cell::new(false),
            reading_types: std::cell::Cell::new(false),
            summon_turn_unseen: std::cell::Cell::new(false),
            paying_with: std::cell::RefCell::new(Vec::new()),
            last_turn: None,
            name_locks: Vec::new(),
            summon_triggers: Vec::new(),
            summon_group: Vec::new(),
            leaving_field: Vec::new(),
            happenings: Vec::new(),
            happenings_open: 0,
            destroying: None,
            no_spell_traps: Vec::new(),
            position_locks: Vec::new(),
            summon_locks: Vec::new(),
            grave_field_locks: Vec::new(),
            face_down_safe: Vec::new(),
            battle_negated: Vec::new(),
            battle_killer: None,
            battle_shuffle: false,
            battle_bottom: false,
            destroy_to_top: false,
            grave_tribute_paid: Vec::new(),
            lp_amount_answer: None,
            lp_amount_link: None,
            opp_target_link: None,
            targets_after_cost: false,
            normal_draw_given_up: None,
            normal_draw_used: None,
            trap_monster_next: None,
            token_next: None,
            cost_declare_link: None,
            cost_declared: Vec::new(),
            lp_paid: [Vec::new(), Vec::new()],
            discarded_tributed: Vec::new(),
            extra_attacks: Vec::new(),
            tribute_as_own: Vec::new(),
            no_battle_phase: Vec::new(),
            untributable: Vec::new(),
            untributable_turn: Vec::new(),
            deck_viruses: Vec::new(),
            from_grave: Vec::new(),
            battle_atk: Vec::new(),
            reversed_turn: None,
            phase_acted: false,
            banished_instead: Vec::new(),
            counted: Vec::new(),
            skip_turns: Vec::new(),
            pile_taken: Vec::new(),
            grave_damage: Vec::new(),
            lasting: lasting::Lasting::default(),
            counter_cost_link: None,
            counter_picks: Vec::new(),
        };
        for p in 0..2 {
            let main = duel.decks[p].len();
            duel.players[p].extra = Pile::from_cards(dealt(p, &duel.cfg.extra[p], main));
            duel.players[p].sigils = dealt(p, &sigil_ids[p], main + duel.cfg.extra[p].len());
            if let Some(lp) = duel.cfg.starting_lp {
                duel.players[p].lp = lp[p];
            }
        }
        let mut ev = vec![Event::DuelStart { first_player: duel.cfg.first_player }];
        duel.rituals_to_extra();
        duel.sync_locks();
        for p in [duel.cfg.first_player, opponent(duel.cfg.first_player)] {
            for _ in 0..duel.opening_hand(p) {
                duel.draw(p, &mut ev);
            }
        }
        duel.start_turn(duel.cfg.first_player, &mut ev);
        duel.settle(&mut ev);
        Ok((duel, ev))
    }

    /// Who took the first turn.
    /// The top card of `p`'s Deck, if the Decks are upside down
    /// (Convulsion of Nature): both players see it.
    pub fn deck_top_shown(&self, p: PlayerId) -> Option<CardId> {
        if !self.continuous().into_iter().any(|(_, _, c)| matches!(c, Continuous::DeckTopRevealed)) {
            return None;
        }
        self.players[p].deck.last().copied()
    }

    /// The player to act now: the window's responder, else the turn
    /// player.
    pub(super) fn acting_player(&self) -> PlayerId {
        self.window.map_or(self.turn_player, |w| w.responder)
    }

    /// The cards `p` brought to the duel: Main Deck, then Extra Deck.
    pub fn deck_list(&self, p: PlayerId) -> impl Iterator<Item = CardId> + Clone + '_ {
        self.decks[p].iter().chain(&self.cfg.extra[p]).copied()
    }

    pub fn first_player(&self) -> PlayerId {
        self.cfg.first_player
    }

    pub fn db(&self) -> &CardDb {
        &self.db
    }

    pub fn is_over(&self) -> bool {
        self.result.is_some()
    }

    /// Stop at every response window for `player`, even with nothing to
    /// activate ("full chain"); off: only when there is something.
    pub fn set_full_chain(&mut self, player: PlayerId, on: bool) {
        if self.stop_always[player] != on {
            self.stop_always[player] = on;
            self.steps.push(Step::FullChain { player, on });
        }
    }

    /// The duel's inputs and every step so far.
    pub fn record(&self) -> DuelRecord {
        DuelRecord { decks: self.decks.clone(), cfg: self.cfg.clone(), steps: self.steps.clone() }
    }

    /// Steps taken so far.
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Rebuild a duel from its record. Returns it and every event since the
    /// start.
    pub fn replay(db: CardDb, record: &DuelRecord) -> Result<(Self, Vec<Event>), DuelError> {
        let (mut duel, mut events) = Self::new(db, record.decks.clone(), record.cfg.clone())?;
        for step in &record.steps {
            match step {
                Step::Act(a) => events.extend(duel.apply(a.clone())?),
                &Step::FullChain { player, on } => duel.set_full_chain(player, on),
                &Step::Surrender(player) => events.extend(duel.surrender(player)),
            }
        }
        Ok((duel, events))
    }

    /// The chain being built or resolved, first link first.
    pub fn chain(&self) -> &[Link] {
        &self.chain
    }

    /// What a `WindowCause::Happened` window answers.
    pub fn happenings(&self, from: u16, to: u16) -> &[Happening] {
        self.happenings.get(from as usize..to as usize).unwrap_or_default()
    }

    /// The monster whose summon the open window (or the chain started in
    /// it) answers.
    pub fn answering_summon(&self) -> Option<CardRef> {
        match self.window.map(|w| w.cause)? {
            WindowCause::Summon(r) | WindowCause::WouldSummon(r) => Some(r),
            WindowCause::Chain => match self.chain_cause {
                Some(WindowCause::Summon(r) | WindowCause::WouldSummon(r)) => Some(r),
                _ => None,
            },
            _ => None,
        }
    }

    /// The monster the open window (or the chain started in it) is about:
    /// the one summoned, or the attacker. An effect whose only target is
    /// that monster (Trap Hole, Magic Cylinder) has nothing to pick.
    pub fn window_card(&self) -> Option<CardRef> {
        self.answering_card(self.window.map(|w| w.cause))
    }

    /// `player` gives up: the opponent wins.
    pub fn surrender(&mut self, player: PlayerId) -> Vec<Event> {
        let mut ev = Vec::new();
        if self.is_over() {
            return ev;
        }
        self.steps.push(Step::Surrender(player));
        self.finish(DuelResult::Win { winner: opponent(player), reason: WinReason::Surrender }, &mut ev);
        ev
    }

    /// Who must decide what now.
    /// The question an `ask(...)` waits on (`PromptKind::Ask`).
    pub fn ask_text(&self) -> Option<&str> {
        self.asking.as_ref().map(|(_, _, q)| q.as_str())
    }

    pub fn prompt(&self) -> Prompt {
        if self.lasting.sigils.positioned.is_some()
            && let Some((player, card, monster)) = self.choosing_position
        {
            return Prompt { player, kind: PromptKind::ChoosePosition { card, monster } };
        }
        if let Some(p) = &self.picking {
            return Prompt { player: p.player, kind: PromptKind::Pick { card: p.card } };
        }
        if let Some((player, card)) = self.choosing_player {
            return Prompt { player, kind: PromptKind::ChoosePlayer { card } };
        }
        if let Some((player, card)) = self.calling_coin {
            return Prompt { player, kind: PromptKind::CallCoin { card } };
        }
        if let Some((player, card)) = self.choosing_summon {
            return Prompt { player, kind: PromptKind::SummonOrSet { card } };
        }
        if let Some((player, card, _, _, _)) = &self.declaring {
            return Prompt { player: *player, kind: PromptKind::Declare { card: *card } };
        }
        if let Some((player, card, _)) = &self.asking {
            return Prompt { player: *player, kind: PromptKind::Ask { card: *card } };
        }
        if let Some((player, card, monster)) = self.choosing_position {
            return Prompt { player, kind: PromptKind::ChoosePosition { card, monster } };
        }
        if let Some(attacker) = self.replaying {
            return Prompt { player: self.turn_player, kind: PromptKind::Replay { attacker } };
        }
        if let Some(c) = self.choosing {
            return Prompt { player: c.player, kind: PromptKind::ChooseTargets { source: c.source } };
        }
        match self.window {
            Some(w) => Prompt { player: w.responder, kind: PromptKind::Window { cause: w.cause } },
            None => Prompt { player: self.turn_player, kind: PromptKind::Idle },
        }
    }

    /// Whether player `p`'s hand is shown to their opponent: for now, or
    /// kept revealed by a face-up card (The Eye of Truth, Ceremonial Bell,
    /// Respect Play in their turn).
    pub fn hand_revealed(&self, p: PlayerId) -> bool {
        self.players[p].hand_shown
            || self.continuous().into_iter().any(|(c, _, e)| match e {
                Continuous::RevealHand { whose } => players_for(whose, c).contains(&p),
                Continuous::RevealTurnHand => p == self.turn_player,
                _ => false,
            })
    }

    /// The card whose triggered effect is choosing its targets, and
    /// whether it is a FLIP effect.

    pub fn choosing_card(&self) -> Option<(CardId, bool)> {
        self.choosing.map(|c| (c.card, c.trigger == Trigger::Flip))
    }

    /// What the triggered effect being chosen asks its player ("You can":
    /// `prompt` in its script), if its script says.
    pub fn choosing_prompt(&self) -> Option<&str> {
        let c = self.choosing?;
        self.db.script(c.card)?.effects.get(c.effect)?.prompt.as_deref()
    }

    /// The id in the game's data of the sigil or curse whose card is `card`.
    pub fn sigil_id(&self, card: CardId) -> Option<&str> {
        let n = card.checked_sub(SIGIL_ID_BASE)? as usize;
        self.cfg.sigils.iter().flatten().nth(n).map(|s| s.id.as_str())
    }

    pub fn card(&self, id: CardId) -> Option<&CardData> {
        self.db.get(id)
    }

    pub fn field_card(&self, r: CardRef) -> Option<&FieldCard> {
        let p = &self.players[r.player];
        match r.loc {
            Location::Monster => p.monsters.get(r.idx)?.as_ref(),
            Location::SpellTrap => p.spell_traps.get(r.idx)?.as_ref(),
            Location::FieldZone => p.field_zone.as_ref(),
            _ => None,
        }
    }

    fn field_card_mut(&mut self, r: CardRef) -> Option<&mut FieldCard> {
        let p = &mut self.players[r.player];
        match r.loc {
            Location::Monster => p.monsters.get_mut(r.idx)?.as_mut(),
            Location::SpellTrap => p.spell_traps.get_mut(r.idx)?.as_mut(),
            Location::FieldZone => p.field_zone.as_mut(),
            _ => None,
        }
    }

    /// The card at `r`, if any.
    pub fn card_at(&self, r: CardRef) -> Option<CardId> {
        let p = &self.players[r.player];
        match r.loc {
            Location::Hand => p.hand.get(r.idx).copied(),
            Location::Grave => p.graveyard.get(r.idx).copied(),
            Location::Deck => p.deck.get(r.idx).copied(),
            Location::Banished => p.banished.get(r.idx).copied(),
            Location::Extra => p.extra.get(r.idx).copied(),
            Location::Sigil => p.sigils.get(r.idx).map(|c| c.id),
            Location::Monster | Location::SpellTrap | Location::FieldZone => self.field_card(r).map(|f| f.card),
        }
    }

    /// The card at `r` as itself, not its code (rule
    /// `targets-are-cards`): what to keep to find it again.
    pub fn tracked(&self, r: CardRef) -> Option<Tracked> {
        let p = &self.players[r.player];
        let card = match r.loc {
            Location::Hand => p.hand.card(r.idx),
            Location::Grave => p.graveyard.card(r.idx),
            Location::Deck => p.deck.card(r.idx),
            Location::Banished => p.banished.card(r.idx),
            Location::Extra => p.extra.card(r.idx),
            Location::Sigil => p.sigils.get(r.idx).copied(),
            Location::Monster | Location::SpellTrap | Location::FieldZone => return self.field_card(r).map(FieldCard::tracked),
        };
        card.map(Card::tracked)
    }

    /// Where the card `t` is now: `None` once it is a new card (it left
    /// the field, or the pile it was in, or was turned face-down). A move
    /// within the field (a control change, a zone shuffle) keeps it.
    pub fn find(&self, t: Tracked) -> Option<CardRef> {
        for (q, p) in self.players.iter().enumerate() {
            if let Some(z) = p.monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.tracked() == t)) {
                return Some(CardRef::monster(q, z));
            }
            if let Some(z) = p.spell_traps.iter().position(|m| m.as_ref().is_some_and(|m| m.tracked() == t)) {
                return Some(CardRef::spell_trap(q, z));
            }
            if p.field_zone.as_ref().is_some_and(|m| m.tracked() == t) {
                return Some(CardRef::field_zone(q));
            }
            let piles = [(Location::Hand, &p.hand), (Location::Grave, &p.graveyard), (Location::Banished, &p.banished), (Location::Deck, &p.deck), (Location::Extra, &p.extra)];
            for (loc, pile) in piles {
                if let Some(i) = pile.find(t) {
                    return Some(CardRef::new(q, loc, i));
                }
            }
            if let Some(i) = p.sigils.iter().position(|c| c.tracked() == t) {
                return Some(CardRef::sigil(q, i));
            }
        }
        None
    }

    /// Whether the card at `r` is `t`.
    pub fn is(&self, r: CardRef, t: Tracked) -> bool {
        self.tracked(r) == Some(t)
    }

    /// The monster the card at `at` is equipped to (or linked with), where
    /// it is now.
    pub fn equipped_monster(&self, at: CardRef) -> Option<CardRef> {
        self.field_card(at)?.equipped_to.and_then(|t| self.find(t))
    }

    /// Whether the card at `at` is equipped to (or linked with) the
    /// monster at `r`.
    pub fn is_equipped_to(&self, at: CardRef, r: CardRef) -> bool {
        self.field_card(at).and_then(|f| f.equipped_to).is_some_and(|t| self.is(r, t))
    }

    /// `id`'s first effect with this trigger.
    pub fn effect(&self, id: CardId, trigger: Trigger) -> Option<&EffectDecl> {
        self.card(id)?.effects.iter().find(|e| e.trigger == trigger)
    }

    /// The effect a chain link is using.
    fn link_effect(&self, l: &Link) -> Option<&EffectDecl> {
        self.card(l.card)?.effects.get(l.effect)
    }

    /// Whether the Spell/Trap at `r` leaves the field once its link on the
    /// chain resolves (a Normal Spell/Trap, not a lasting one).
    pub fn leaves_after_resolving(&self, r: CardRef) -> bool {
        if r.loc != Location::SpellTrap {
            return false;
        }
        let Some(card) = self.card_at(r).and_then(|id| self.card(id)) else { return false };
        if card.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field)) {
            return false;
        }
        self.chain
            .iter()
            .any(|l| l.card_activation && l.source == r && crate::ridden::same(l.card, card.id) && self.link_effect(l).is_some_and(|e| !e.is_lasting()))
    }

    /// The picks the effect of the card at `source` asks for when it is
    /// activated (or the triggered effect choosing now), for the prompt.
    pub fn choices(&self, source: CardRef) -> Vec<Choice> {
        let (id, eff) = match self.choosing.filter(|c| c.source == source) {
            Some(c) => (c.card, self.card(c.card).and_then(|d| d.effects.get(c.effect))),
            None => match self.card_at(source) {
                Some(id) => (id, self.usable_effect(source, id).map(|(_, e)| e)),
                None => return Vec::new(),
            },
        };
        let Some(eff) = eff else { return Vec::new() };
        if self.spits(source, eff) {
            return self.spit_choices(source.player);
        }
        if eff.is_fusion() {
            // Always picked by the player, even with only one way to fuse.
            let choice = |name: &str, prompt: &str| Choice { name: name.into(), min: 1, max: None, prompt: prompt.into(), select: true };
            let mut materials = choice("materials", "Choose its Fusion Materials");
            materials.max = Some(MONSTER_ZONES + self.players[source.player].hand.len());
            return vec![choice("fusion", "Choose a Fusion Monster to summon"), materials];
        }
        let mut out = self.script_choices(eff, id);
        // A count from a set (Skull Lair): up to the most a legal choice
        // takes.
        if out.iter().any(|c| c.max == Some(usize::MAX)) {
            let most = self
                .legal_actions()
                .into_iter()
                .filter_map(|a| match a {
                    Action::Activate { source: s, targets } if s == source => Some(targets.len()),
                    _ => None,
                })
                .max()
                .unwrap_or(1);
            for c in out.iter_mut().filter(|c| c.max == Some(usize::MAX)) {
                c.max = Some(most);
            }
        }
        // A sigil's two targets do different things (Mimicry; Tainted
        // Goddess' Blessing, whose first is the first Fusion Material).
        if self.is_sigil(source) {
            let targets = out.iter_mut().filter(|c| c.name.starts_with("target") && c.prompt.is_empty());
            let targets: Vec<&mut Choice> = targets.collect();
            if targets.len() == 2 {
                for (c, n) in targets.into_iter().zip(["first", "second"]) {
                    c.prompt = format!("Choose the {n} target");
                }
            }
        }
        // A cost that may be nothing (Spell Shield Type-8), but not now.
        if let [c] = out.as_mut_slice()
            && c.min == 0
            && c.name.starts_with("cost")
            && !self.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, targets } if *s == source && targets.is_empty()))
        {
            c.min = 1;
        }
        out
    }

    /// Whether the card at `source` can be Special Summoned now by its own
    /// summon procedure (Larvae Moth): its `Activate` action does that, not
    /// an activation.
    pub fn is_summon_procedure(&self, source: CardRef) -> bool {
        self.card_at(source).and_then(|id| self.usable_effect(source, id)).is_some_and(|(_, e)| e.trigger == Trigger::Procedure)
    }

    /// What "a card with that name" compares: the card's name (a card
    /// with several ids, alternate art, is one).
    /// Every zone on `p`'s field: Main Monster, Spell & Trap and Field
    /// Zones (empty ones too).
    pub(super) fn field_refs(&self, p: PlayerId) -> Vec<CardRef> {
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z))).chain([CardRef::field_zone(p)]).collect()
    }

    /// The name `id` goes by (A Legendary Ocean: "Umi"): what "a card with
    /// that name", once per turn by name and declared names compare.
    pub(super) fn name_key(&self, id: CardId) -> String {
        let id = self.db.alt_art(id);
        self.card(id).map_or_else(|| id.to_string(), |c| c.name.clone())
    }

    /// The player who owns the card at `r` (its controller, unless it was
    /// taken: Change of Heart).
    pub fn owner_of(&self, r: CardRef) -> PlayerId {
        if let Some(o) = self.field_card(r).and_then(|f| f.owner) {
            return o;
        }
        // In another player's Deck or hand (Parasite Paracide).
        if matches!(r.loc, Location::Deck | Location::Hand)
            && !self.foreign.is_empty()
            && let Some(uid) = self.tracked(r).map(|t| t.uid)
            && let Some(&(_, o)) = self.foreign.iter().find(|(c, o)| *c == uid && *o != r.player)
        {
            return o;
        }
        r.player
    }

    /// `p` puts the card `uid` from their hand on the field: whose it is
    /// (another player's: Graverobber's, Parasite Paracide's).
    pub(super) fn hand_owner(&mut self, p: PlayerId, uid: Uid) -> Option<PlayerId> {
        let i = self.foreign.iter().position(|&(c, o)| c == uid && o != p)?;
        Some(self.foreign.remove(i).1)
    }

    /// `p` discarded from the hand: Forced Requisition answers it (each
    /// face-up one counts it, its effect once for what it hasn't answered),
    /// and a Set one may be activated.
    pub(super) fn note_discard(&mut self, p: PlayerId, card: CardId, by: Option<PlayerId>) {
        // Super Rejuvenation counts the monsters discarded.
        if self.card(card).is_some_and(|c| c.is_monster()) {
            let races = self.races_in(p, Location::Hand, card);
            self.discarded_tributed.push((self.turn, p, races));
        }
        self.last_discard = match self.last_discard {
            Some((q, n, at)) if q == p && at == self.happenings_open => Some((p, n + 1, at)),
            _ => Some((p, 1, self.happenings_open)),
        };
        let h = Happening::HandDiscard { player: p };
        if !self.happenings[self.happenings_open..].contains(&h) {
            self.happenings.push(h);
        }
        // Every face-up card of either player whose effect answers the
        // discard of `p`'s (Forced Requisition: its own controller's;
        // Magical Thorn: the opponent's).
        for q in [0, 1] {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(q, z);
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up() && !self.unresolved_card(f)) else { continue };
                let card = f.card;
                let answers = self
                    .card(card)
                    .is_some_and(|c| {
                        c.effects.iter().any(|e| {
                            e.trigger == Trigger::Discards
                                && util::players_for(e.whose, q).contains(&p)
                                // Blessings of the Nile: by the opponent's card effect.
                                && (e.event_by == Controller::Any || by.is_some_and(|b| util::players_for(e.event_by, q).contains(&b)))
                        })
                    });
                if !answers {
                    continue;
                }
                let first = f.counter == 0;
                if let Some(f) = self.field_card_mut(r) {
                    f.counter += 1;
                }
                if first {
                    self.spawn_trigger(r, card, Trigger::Discards, None);
                }
            }
        }
    }

    /// The pick waiting is a script's `select` (not the hand size limit).
    pub fn script_pick(&self) -> bool {
        self.picking.as_ref().is_some_and(|p| !p.hand_limit)
    }

    /// The cards the player may pick now.
    pub fn pick_options(&self) -> Vec<CardRef> {
        self.picking.as_ref().map(|p| p.options.clone()).unwrap_or_default()
    }

    /// A Ritual Summon's Tributes being picked: the Level their Levels must
    /// make.
    pub fn pick_ritual(&self) -> Option<i32> {
        self.picking.as_ref().and_then(|p| p.ritual)
    }

    /// Whether each card picked narrows what may be picked next: a Ritual
    /// Summon's Tributes, or a Fusion Summon's materials.
    pub fn pick_narrows(&self) -> bool {
        self.picking.as_ref().is_some_and(|p| p.ritual.is_some() || p.fusion.is_some())
    }

    /// The cards that may be picked after `picked` (the UI's picks, before
    /// they are sent): for a Ritual Summon, only those that still leave a
    /// way to finish; otherwise every option not picked.
    pub fn pick_allowed(&self, picked: &[CardRef]) -> Vec<CardRef> {
        let Some(p) = &self.picking else { return Vec::new() };
        let rest = p.options.iter().copied().filter(|r| !picked.contains(r));
        match p.ritual {
            Some(level) => rest
                .filter(|&r| {
                    let mut with = picked.to_vec();
                    with.push(r);
                    if p.sum_exact { self.level_sum_completes(&p.options, &with, level) } else { self.ritual_completes(p.player, &p.options, &with, level) }
                })
                .collect(),
            None if p.fusion.is_some() => {
                let id = p.fusion.unwrap_or_default();
                rest.filter(|&r| self.fusion_completes(p.player, id, &p.options, &[&p.picked[..], picked, &[r]].concat())).collect()
            }
            None if p.distinct => {
                let name = |r: CardRef| self.card_at(r).map(|id| self.name_key(id));
                rest.filter(|&r| picked.iter().all(|&q| name(q) != name(r))).collect()
            }
            None => rest.collect(),
        }
    }

    /// Whether `picked` would do (Done may be pressed): a Ritual Summon's
    /// Levels made with none more than needed, else the pick's minimum.
    pub fn pick_complete(&self, picked: &[CardRef]) -> bool {
        match &self.picking {
            Some(p) => match p.ritual {
                Some(level) if p.sum_exact => self.level_sum_fine(picked, level),
                Some(level) => self.ritual_fine(p.player, picked, level),
                None => picked.len() >= p.min,
            },
            None => false,
        }
    }

    /// What the pick asks, and whether the cards picked are the picker's
    /// own (good for them).
    /// The card whose effect asks for the pick waiting.
    pub(crate) fn pick_card(&self) -> Option<CardId> {
        self.picking.as_ref().map(|p| p.card)
    }

    pub fn pick_prompt(&self) -> Option<(&str, bool)> {
        self.picking.as_ref().map(|p| (p.prompt.as_str(), p.good))
    }

    /// The pick's order matters (Big Eye's Deck order: the first picked
    /// goes on top).
    /// The pick's cards are shown to the picker though another player's
    /// (Painful Choice: the opponent picks from the user's Deck).
    /// A `declare(...)`'s options and what they are, while it waits.
    pub fn declare_options(&self) -> Option<(DeclareKind, &[String])> {
        self.declaring.as_ref().map(|(_, _, k, o, _)| (*k, o.as_slice()))
    }

    /// The position choice waiting is face-up Attack or face-down Defense
    /// (Spear Cretin, Cyber Jar): `defense` sets it.
    pub fn choosing_set(&self) -> bool {
        self.choosing_set
    }

    /// The AI's declaration: for a Type, the one most of the opponent's
    /// face-up monsters have (The Regulation of Tribe); else the first.
    pub fn ai_declare(&self) -> Action {
        let Some((p, card, kind, options, values)) = &self.declaring else { return Action::Declare { index: 0 } };
        // Prohibition: the name the opponent has shown most (their GY,
        // banished and face-up cards), else their most common one.
        if *kind == DeclareKind::Name {
            let o = opponent(*p);
            let mut seen: Vec<CardId> = self.players[o].graveyard.iter().chain(&self.players[o].banished).copied().collect();
            for r in self.field_refs(o) {
                if self.field_card(r).is_some_and(|f| f.position.is_face_up()) {
                    seen.extend(self.card_at(r));
                }
            }
            let names = self.declarable_names();
            let best = seen
                .iter()
                .filter(|&&id| !self.prohibited_name(id))
                .max_by_key(|&&id| seen.iter().filter(|&&s| self.name_key(s) == self.name_key(id)).count())
                .and_then(|&id| names.iter().copied().find(|&n| self.name_key(n) == self.name_key(id)));
            return Action::DeclareName { card: best.or(names.first().copied()).unwrap_or(0) };
        }
        // Its effects in the order they triggered.
        if *kind == DeclareKind::Order {
            return Action::Declare { index: 0 };
        }
        if *kind == DeclareKind::Option {
            // Divine Gambler's die: 6 is the best for most cards (Heads is
            // first, as the AI calls it).
            if self.lasting.rolling.is_some() && options.len() == 6 {
                return Action::Declare { index: 5 };
            }
            // Reasoning: the Level most monsters have.
            let index = if options.len() == 12 && options[0] == "Level 1" { 3 } else { 0 };
            return Action::Declare { index };
        }
        // Ground Collapse: the opponent's zones first.
        if *kind == DeclareKind::Zone {
            let i = values.iter().position(|&v| v as usize / MONSTER_ZONES != *p).unwrap_or(0);
            return Action::Declare { index: i as u8 };
        }
        // Each: the opponent's face-up monsters it hits, less their own.
        let mut score = vec![0i32; options.len()];
        // A sigil's, for the whole Duel: what most monsters of theirs are.
        if *card >= SIGIL_ID_BASE {
            for c in self.players[*p].deck.iter().chain(&self.players[*p].hand).filter_map(|&id| self.card(id)) {
                let have = if *kind == DeclareKind::Race { &c.race } else { &c.attribute };
                if let Some(i) = have.as_ref().and_then(|h| options.iter().position(|o| o.eq_ignore_ascii_case(h))) {
                    score[i] += 1;
                }
            }
        }
        for (who, sign) in [(opponent(*p), 1), (*p, -1)] {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(who, z);
                if !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                    continue;
                }
                let have = if *kind == DeclareKind::Race { self.races_of(r) } else { self.attributes_of(r) };
                for h in have {
                    if let Some(i) = options.iter().position(|o| o.eq_ignore_ascii_case(&h)) {
                        score[i] += sign;
                    }
                }
            }
        }
        let best = (0..options.len()).max_by_key(|&i| (score[i], std::cmp::Reverse(i))).unwrap_or(0);
        Action::Declare { index: best as u8 }
    }

    pub fn pick_shown(&self) -> bool {
        self.picking.as_ref().is_some_and(|p| p.shown)
    }

    pub fn pick_ordered(&self) -> bool {
        self.picking.as_ref().is_some_and(|p| p.ordered)
    }

    /// How many cards the pick still takes.
    pub fn pick_progress(&self) -> Option<PickProgress> {
        self.picking.as_ref().map(|p| PickProgress { min: p.min, max: p.max })
    }
}
