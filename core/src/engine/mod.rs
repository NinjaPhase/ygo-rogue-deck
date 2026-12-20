//! The duel engine: a request/response loop.
//!
//! The engine asks one player at a time for a decision ([`Duel::prompt`]).
//! Callers read [`Duel::legal_actions`], pick one, and pass it to
//! [`Duel::apply`], which returns the [`Event`]s it caused.
//!
//! Activating a card starts (or adds to) a **chain**: each activation is a
//! link, and the other player gets a window to respond. Once both players
//! pass in a row the chain resolves, last link first. Windows also open on
//! summons, attack declarations, damage calculation and the turn player
//! entering the Battle or End Phase. Before a Normal or Flip Summon (or a
//! summoning procedure) succeeds, each player may negate it (Solemn
//! Judgment); the summon's own window opens only once it has succeeded. A
//! window is only shown to a player who has something to activate in it,
//! unless they asked to stop at every window ([`Duel::set_full_chain`]);
//! summon negation is offered only to a player who can negate.
//!
//! A battle follows ygopro-core's damage step: a face-down attack target is
//! flipped face-up, then a window opens at damage calculation (turn player
//! first) where only `damage_calc` effects can be activated or chained
//! (Kuriboh, Sanga of the Thunder), then damage is calculated.

use std::cmp::Ordering;
use std::collections::VecDeque;

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::action::{Action, AttackTarget};
use crate::card::{CardData, CardDb, CardId, CardKind, Subtype};
use crate::effects::{
    ATTRIBUTES, Amount, BattlePosition, CardFilter, Choice, Condition, Controller, DeclareKind, Duration, EffectDecl,
    EventKind, LaterAt, MAX_COIN_COUNT, Operation, RACES, Selector, Static, SummonPosition, Trigger, Zone, calls_coin,
};
use crate::event::Event;
use crate::rogue::StatBoost;
use crate::state::*;
use crate::{DuelError, Phase};

mod types;
mod ctx;
mod util;
pub use types::*;
use ctx::Ctx;
pub use util::*;

// Queries: what the duel looks like and what may be done.
mod stats;
mod marks;
pub use marks::{Marks, Timer};
mod filters;
mod legal;
mod conditions;
mod summon_options;
mod statics;
mod attack_rules;

// Running the duel.
mod apply;
mod flow;
mod turn;
mod chain;
mod select;
mod ops;
mod effect_helpers;
mod battle;
mod zones;

// Rules added by later sets.
mod dcr;
use dcr::DcrState;
mod ioc;
mod ast;
mod sod;
mod rds;
mod fet;
mod tlm;
// Rogue sigils' duel-start ops.
mod start;
// Rogue sigils' battle, damage and protection rules.
mod sigil_battle;
// Rogue sigils' Type and archetype changes (DNA Rewrite, Name Changer).
mod treat_as;
mod sigil_phases;
mod luck;
// Rogue sigil Pure Chaos's rules.
mod sigil_chaos;
mod sigil_fusions;
mod sigil_archetypes;
mod sigil_summon;
// Rogue sigils' rules for the whole duel.
mod sigil_rules;
mod script;

#[derive(Debug, Clone)]
pub struct Duel {
    db: CardDb,
    cfg: DuelConfig,
    pub players: [Player; 2],
    pub turn: u32,
    pub turn_player: PlayerId,
    pub phase: Phase,
    pub result: Option<DuelResult>,
    chain: Vec<Link>,
    window: Option<Window>,
    choosing: Option<Pending>,
    todo: VecDeque<Todo>,
    /// Things caused while resolving, run before what was already waiting.
    spawned: Vec<Todo>,
    stop_always: [bool; 2],
    rng: ChaCha8Rng,
    /// The decks as given (before shuffling), for the record.
    decks: [Vec<CardId>; 2],
    steps: Vec<Step>,
    /// The attack being made: the attacker and its target.
    attack: Option<(CardRef, AttackTarget)>,
    /// Monsters whose ATK is 0 for the current battle.
    zero_atk: Vec<CardRef>,
    /// Players who take no battle damage from the current battle.
    no_damage: [bool; 2],
    /// Damage calculation is underway: only `damage_calc` effects can be
    /// activated.
    in_damage_calc: bool,
    /// Cards going to the GY now are destroyed by battle.
    by_battle: bool,
    /// The Battle Phase ends once nothing is left to do.
    end_battle: bool,
    /// The monster that would be summoned, while its summon can still be
    /// negated.
    summoning: Option<(CardRef, CardId)>,
    /// Destroy replacements for the current chain.
    replacements: Vec<DestroyReplace>,
    /// Resolved cards that stay on the field until the chain ends.
    leave_at_chain_end: Vec<(CardRef, CardId)>,
    /// (link, player) for the current chain: that link's effect can't
    /// destroy the player's monsters (White Hole).
    spared: Vec<(usize, PlayerId)>,
    /// `field_stand_ins` is running: a lasting effect's condition it
    /// evaluates sees no stand-ins (no endless recursion through statics).
    finding_stand_ins: std::cell::Cell<bool>,
    /// A `While` static's condition is being checked (`ast_expand`).
    checking_while: std::cell::Cell<bool>,
    /// Statics kept while the duel can't change (`Duel::steady`).
    statics_cache: statics::StaticsCache,
    /// The chain stopped resolving at its last link until this player
    /// calls that link's coin toss.
    calling: Option<PlayerId>,
    /// The chain stopped resolving at its last link until this player
    /// makes its next declaration.
    declaring: Option<PlayerId>,
    /// Spell/Trap Cards negated until the end of the given turn.
    negations: Vec<(CardFilter, u32)>,
    /// No Spell/Trap Card can be activated or Set before this turn.
    spell_trap_lock: Option<u32>,
    /// Cards banished for a while.
    returns: Vec<TimedReturn>,
    /// Things that happened that `when`/`whenever` effects wait to answer.
    happened: Vec<Happening>,
    /// The player whose card effect is resolving.
    effect_player: Option<PlayerId>,
    /// Actions taken by the turn player in the current phase.
    phase_actions: u32,
    /// LP lost now are a cost, not damage.
    paying: bool,
    /// LP being lost, not as damage or a cost (Heartstrings ignores it).
    losing: bool,
    /// Destroyed cards are banished instead of going to the GY.
    banish_destroyed: bool,
    /// The chain stopped resolving at its last link until this player
    /// picks a card.
    picking: Option<Picking>,
    /// The rest of the resolving link's operations, while it waits.
    suspended: Option<(Vec<Operation>, Ctx)>,
    /// A scripted link's VM, stopped for a pick (see `script`).
    vm_suspended: Option<(script::VmState, Ctx)>,
    /// A YGOScript `special_summon` waits for the player to choose a
    /// monster's position: (who, the resolving card, the monster).
    choosing_position: Option<(PlayerId, CardId, CardId)>,
    /// A script's `choose_player()` waits for this player to choose (for
    /// this card): `Action::ChoosePlayer`.
    choosing_player: Option<(PlayerId, CardId)>,
    /// What the first link of the chain answered: chained cards can still
    /// answer it (ygopro keeps the event open while the chain builds).
    chain_cause: Option<WindowCause>,
    /// Triggers that happened together are going on one chain (SEGOC, as
    /// ygopro's PointEvent): no one answers it until the last is on.
    building: bool,
    /// The opponent's monsters when the current attack was declared.
    attack_field: Vec<CardId>,
    /// The turn player decides whether the attack of the monster in this
    /// zone is replayed.
    replaying: Option<usize>,
    /// Patrician of Darkness: its controller chooses what the turn player's
    /// monster in this zone attacks.
    attack_picker: Option<usize>,
    /// The current attack was replayed: it wasn't declared again.
    replayed: bool,
    /// Bait Doll is resolving: this player picks what their forced trap
    /// (at this card ref) chooses.
    forcing: Option<(PlayerId, CardRef)>,
    /// Operations waiting for a later time.
    later: Vec<LaterOp>,
    /// The attacker is destroyed at the end of the Damage Step.
    punch: bool,
    /// The player whose effect is resolving (or being paid for).
    acting: Option<PlayerId>,
    /// The turn no monster can change its battle position (Curse of Fiend).
    positions_locked_turn: Option<u32>,
    /// Cards being discarded (for "discarded by the opponent" triggers).
    discarding: bool,
    /// Whether cards going to the GY are banished instead (Banisher of the
    /// Light), fixed for each operation before anything moves.
    banishing: Option<bool>,
    /// The monster being destroyed by battle now goes to the bottom of its
    /// owner's Deck instead of the GY (Amazoness Trainee).
    deck_bottoming: bool,
    /// Monsters that left the field after being flipped face-up (Spear
    /// Cretin), until they reach the GY.
    flipped_out: Vec<CardId>,
    /// Face-up monsters seen at the last Kotodama check.
    face_up_before: Vec<(CardRef, CardId)>,
    /// Cards going to the GY now are destroyed.
    destroying: bool,
    /// Cards going to the GY now are Fusion Materials.
    fusion_mats: bool,
    /// What Ancient Sanctuary cards keep track of (see `engine::ast`).
    ast: ast::AstState,
    sod: sod::SodState,
    rds: rds::RdsState,
    /// What Flaming Eternity cards keep track of (see `fet.rs`).
    fet: fet::FetState,
    /// What the 2005-2006 cards keep track of (see `tlm.rs`).
    tlm: tlm::TlmState,
    /// What the Rogue battle sigils keep track of (see `sigil_battle.rs`).
    sigb: sigil_battle::SigilBattleState,
    /// What Rogue sigil Pure Chaos keeps track of (see `sigil_chaos.rs`).
    sigc: sigil_chaos::SigilChaosState,
    /// What the Rogue fused sigils keep track of (see `sigil_fusions.rs`).
    sigf: sigil_fusions::SigilFusionState,
    /// What the Rogue archetype sigils keep track of (see `sigil_archetypes.rs`).
    arc: sigil_archetypes::SigilArchetypeState,
    /// What the Rogue summoning sigils keep track of (see
    /// `sigil_summon.rs`).
    sigs: sigil_summon::SigilSummonState,
    /// What the Rogue rule sigils keep track of (see `sigil_rules.rs`).
    sigr: sigil_rules::SigilRulesState,
    /// The turn each player takes no battle damage in, to its end (Waboku).
    no_damage_turn: [Option<u32>; 2],
    /// The turn each player's monsters can't be destroyed by battle in, to
    /// its end (Waboku).
    battle_safe_turn: [Option<u32>; 2],
    /// The turn ATK/DEF gains and losses are reversed in (Reverse Trap).
    reverse_turn: Option<u32>,
    /// The turn each player can't conduct their Battle Phase in (Soul
    /// Exchange).
    no_bp_turn: [Option<u32>; 2],
    /// The turn a monster last went from that player's Monster Zone to their
    /// GY (Last Will's flag).
    to_grave_turn: [Option<u32>; 2],
    /// Effects waiting for their conditions this turn (`Operation::Watch`).
    watches: Vec<Watch>,
    /// What Dark Crisis's cards keep track of (see `dcr.rs`).
    dcr: DcrState,
    /// Monsters a player may Tribute for a Tribute Summon as if they
    /// controlled them: (that player, where it is, the card, the turn) (Soul
    /// Exchange).
    extra_tributes: Vec<(PlayerId, CardRef, CardId, u32)>,
    /// This player may Normal Summon or Set a monster now, an extra summon
    /// (Ultimate Offering): they are prompted (`PromptKind::Idle`) once the
    /// chain has resolved.
    extra_summon: Option<PlayerId>,
    /// What Invasion of Chaos cards keep track of.
    ioc: ioc::IocState,
    /// The turn each player's monsters inflict piercing damage in
    /// (Meteorain).
    piercing_turn: [Option<u32>; 2],
    /// It becomes the End Phase of this turn once nothing is going on (Neko
    /// Mane King).
    skip_to_end: Option<u32>,
    /// Cards going to the GY now have their effects negated there (a
    /// monster destroyed by Ultimate Obedient Fiend).
    /// Set Spells/Traps can't be destroyed until the end of this turn
    /// (Timidity).
    set_safe_until: Option<u32>,
    /// Monsters (matching the filter, seen from that player) that can't be
    /// destroyed by battle in that turn (Charm of Shabti).
    battle_safe_filters: Vec<(PlayerId, CardFilter, u32)>,
    /// Effect damage of a chain link to a player that is changed: (the
    /// link, the player, dealt to the opponent instead) (Barrel Behind the
    /// Door).
    damage_changes: Vec<(usize, PlayerId, bool)>,
    /// The monster that battled the one being destroyed by battle now.
    battle_foe: Option<CardRef>,
    /// Damage dealt now doesn't count as an `EffectDamage` event.
    quiet_damage: bool,
    /// The current attack's target was face-down at the start of the
    /// Damage Step.
    attack_flipped: bool,
    /// The turn player skips this Draw Phase's normal draw (Freed).
    skip_draw: bool,
    /// Monsters the opponent of a player can't attack this turn: (turn,
    /// that player, filter seen from them: A Feint Plan).
    attack_shields: Vec<(u32, PlayerId, CardFilter)>,
    /// The battle damage each player's monster dealt last (Fushi No Tori).
    last_battle_damage: [i32; 2],
    /// Monsters destroyed by battle whose effects are negated, with the turn
    /// (Dark Ruler Ha Des): (owner, card, turn).
    battle_negated: Vec<(PlayerId, CardId, u32)>,
    /// Monsters are being Tributed (Super Rejuvenation).
    tributing: bool,
    /// The Secret of the Bandit: (turn, user, monster, its card, source
    /// card, what runs when it inflicts battle damage on the user's
    /// opponent).
    battle_watches: Vec<(u32, PlayerId, CardRef, CardId, CardId, Vec<Operation>)>,
    /// The monsters just Tributed for a Tribute Summon: (owner, card).
    tributed_for: Vec<(PlayerId, CardId)>,
    /// A player may toss or roll again (Let's Go Gambling): the resolving
    /// effect waits for their answer (`Action::Retry`); the card is the
    /// effect's.
    gambling: Option<(PlayerId, CardId)>,
    /// The chain link last announced as resolving (`Event::ChainLink`):
    /// (link number, card), so a link resumed after a coin call or a
    /// chosen die isn't announced twice.
    announced_link: Option<(usize, CardId)>,
    /// The turn each player last tossed or rolled again (Let's Go
    /// Gambling: once per turn).
    retried: [Option<u32>; 2],
}

impl Duel {
    /// Who took the first turn.
    pub fn first_player(&self) -> PlayerId {
        self.cfg.first_player
    }
}

impl Duel {
    /// Create a duel, shuffle both decks, deal opening hands and enter the
    /// first turn's Draw Phase. Returns the duel and the opening events.
    pub fn new(db: CardDb, decks: [Vec<CardId>; 2], cfg: DuelConfig) -> Result<(Self, Vec<Event>), DuelError> {
        for deck in decks.iter().chain(cfg.extra.iter()) {
            if let Some(&id) = deck.iter().find(|&&id| db.get(id).is_none()) {
                return Err(DuelError::UnknownCard(id));
            }
        }
        let mut db = db;
        // Custom Tokens the sigils summon.
        for t in cfg.sigils.iter().flatten().flat_map(|s| &s.tokens) {
            db.insert(t.clone());
        }
        // Cards sigils bring from outside the Duel.
        let created = cfg.sigils.iter().flatten().flat_map(|s| &s.start).flat_map(StartOp::created);
        if let Some(id) = created.into_iter().find(|&id| db.get(id).is_none()) {
            return Err(DuelError::UnknownCard(id));
        }
        let mut next_sigil = SIGIL_ID_BASE;
        let mut sigil_ids: [Vec<CardId>; 2] = Default::default();
        for (p, sigils) in cfg.sigils.iter().enumerate() {
            for s in sigils {
                db.insert(CardData {
                    id: next_sigil,
                    name: s.name.clone(),
                    kind: CardKind::Spell,
                    subtypes: Vec::new(),
                    attribute: None,
                    race: None,
                    level: 0,
                    atk: 0,
                    def: 0,
                    text: s.text.clone(),
                    effects: s.effects.clone(),
                    set_code: String::new(),
                });
                sigil_ids[p].push(next_sigil);
                next_sigil += 1;
            }
        }
        let mut rng = ChaCha8Rng::seed_from_u64(cfg.seed);
        let given = decks.clone();
        let [mut d0, mut d1] = decks;
        d0.shuffle(&mut rng);
        d1.shuffle(&mut rng);

        let mut duel = Duel {
            db,
            players: [Player::new(d0), Player::new(d1)],
            turn: 0,
            turn_player: cfg.first_player,
            phase: Phase::Draw,
            result: None,
            chain: Vec::new(),
            window: None,
            choosing: None,
            todo: VecDeque::new(),
            spawned: Vec::new(),
            stop_always: [false; 2],
            rng,
            cfg,
            decks: given,
            steps: Vec::new(),
            attack: None,
            zero_atk: Vec::new(),
            no_damage: [false; 2],
            in_damage_calc: false,
            by_battle: false,
            end_battle: false,
            summoning: None,
            replacements: Vec::new(),
            leave_at_chain_end: Vec::new(),
            spared: Vec::new(),
            finding_stand_ins: std::cell::Cell::new(false),
            checking_while: std::cell::Cell::new(false),
            statics_cache: Default::default(),
            calling: None,
            declaring: None,
            negations: Vec::new(),
            spell_trap_lock: None,
            returns: Vec::new(),
            happened: Vec::new(),
            effect_player: None,
            phase_actions: 0,
            paying: false,
            losing: false,
            banish_destroyed: false,
            picking: None,
            suspended: None,
            vm_suspended: None,
            choosing_position: None,
            choosing_player: None,
            chain_cause: None,
            building: false,
            attack_field: Vec::new(),
            replaying: None,
            attack_picker: None,
            replayed: false,
            forcing: None,
            later: Vec::new(),
            punch: false,
            acting: None,
            positions_locked_turn: None,
            discarding: false,
            banishing: None,
            deck_bottoming: false,
            flipped_out: Vec::new(),
            face_up_before: Vec::new(),
            destroying: false,
            fusion_mats: false,
            ast: Default::default(),
            sod: Default::default(),
            rds: Default::default(),
            fet: Default::default(),
            tlm: Default::default(),
            sigb: Default::default(),
            sigc: Default::default(),
            sigf: Default::default(),
            arc: Default::default(),
            sigs: Default::default(),
            sigr: Default::default(),
            no_damage_turn: [None; 2],
            battle_safe_turn: [None; 2],
            reverse_turn: None,
            no_bp_turn: [None; 2],
            to_grave_turn: [None; 2],
            watches: Vec::new(),
            dcr: DcrState::default(),
            extra_tributes: Vec::new(),
            extra_summon: None,
            ioc: Default::default(),
            piercing_turn: [None; 2],
            skip_to_end: None,
            set_safe_until: None,
            battle_safe_filters: Vec::new(),
            damage_changes: Vec::new(),
            battle_foe: None,
            quiet_damage: false,
            attack_flipped: false,
            skip_draw: false,
            attack_shields: Vec::new(),
            last_battle_damage: [0; 2],
            battle_negated: Vec::new(),
            tributing: false,
            battle_watches: Vec::new(),
            tributed_for: Vec::new(),
            gambling: None,
            announced_link: None,
            retried: [None; 2],
        };
        for p in 0..2 {
            duel.players[p].extra = duel.cfg.extra[p].clone();
            duel.players[p].sigils = std::mem::take(&mut sigil_ids[p]);
            if let Some(lp) = duel.cfg.starting_lp {
                duel.players[p].lp = lp[p];
            }
            duel.players[p].hand_limit = duel.cfg.hand_limit[p];
        }
        let mut ev = vec![Event::DuelStart { first_player: duel.cfg.first_player }];
        // Rogue sigil Thousand-Hand Rite: before anything is drawn.
        duel.ss_rituals_to_extra();
        duel.run_start_ops(false, &mut ev);
        for p in [duel.cfg.first_player, opponent(duel.cfg.first_player)] {
            // Set It Up: its card first.
            for card in duel.cfg.in_hand[p].clone() {
                if let Some(i) = duel.players[p].deck.iter().position(|&c| c == card) {
                    duel.players[p].deck.remove(i);
                    duel.put_in_hand(p, card, true, &mut ev);
                }
            }
            for _ in 0..duel.opening_hand_size(p) {
                duel.draw_by(p, true, &mut ev);
            }
        }
        duel.run_start_ops(true, &mut ev);
        duel.start_turn(duel.cfg.first_player, &mut ev);
        // Sigils' "at the start of the Duel" effects (My Pride and Soul):
        // the first player's first.
        for p in [duel.cfg.first_player, opponent(duel.cfg.first_player)] {
            for (r, card) in duel.sigil_cards(p) {
                if duel.effect(card, Trigger::DuelStart).is_some() {
                    duel.spawn_trigger(r, card, Trigger::DuelStart, None);
                }
            }
        }
        duel.settle(&mut ev);
        Ok((duel, ev))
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

    /// The chain being built, first link first.
    pub fn chain(&self) -> &[Link] {
        &self.chain
    }

    /// The summoned monster the open response window answers: a summon's
    /// window, or a chain started in it (by the summon's triggers too, as
    /// Torrential Tribute chains to King's Knight).
    pub fn answering_summon(&self) -> Option<CardRef> {
        match self.window.map(|w| w.cause)? {
            WindowCause::Summon(r) => Some(r),
            WindowCause::Chain => match self.chain_cause {
                Some(WindowCause::Summon(r)) => Some(r),
                _ => None,
            },
            _ => None,
        }
    }

    /// `player` gives up: the opponent wins. Allowed at any time until the
    /// duel is over (then it does nothing).
    pub fn surrender(&mut self, player: PlayerId) -> Vec<Event> {
        let mut ev = Vec::new();
        if self.is_over() {
            return ev;
        }
        self.steps.push(Step::Surrender(player));
        self.finish(DuelResult::Win { winner: opponent(player), reason: WinReason::Surrender }, &mut ev);
        ev
    }

    /// Who must decide next, and what kind of decision it is.
    pub fn prompt(&self) -> Prompt {
        if let Some(player) = self.calling {
            let card = self.chain.last().map_or(0, |l| l.card);
            return Prompt { player, kind: PromptKind::CallCoin { card } };
        }
        if let Some(player) = self.declaring {
            let (card, index) = self.chain.last().map_or((0, 0), |l| (l.card, l.declared.len()));
            return Prompt { player, kind: PromptKind::Declare { card, index } };
        }
        if let Some(p) = &self.picking {
            return Prompt { player: p.player, kind: PromptKind::Pick { card: p.card } };
        }
        if let Some((player, card)) = self.choosing_player {
            return Prompt { player, kind: PromptKind::ChoosePlayer { card } };
        }
        if let Some((player, card, monster)) = self.choosing_position {
            return Prompt { player, kind: PromptKind::ChoosePosition { card, monster } };
        }
        if let Some((player, card)) = self.gambling {
            if let Some(die) = self.choosing_toss() {
                return Prompt { player, kind: PromptKind::ChooseToss { card, die } };
            }
            return Prompt { player, kind: PromptKind::Retry { card } };
        }
        if let Some(attacker) = self.attack_picker {
            return Prompt { player: opponent(self.turn_player), kind: PromptKind::AttackTarget { attacker } };
        }
        if let Some(attacker) = self.replaying {
            return Prompt { player: self.turn_player, kind: PromptKind::Replay { attacker } };
        }
        if let Some((player, source)) = self.forcing {
            return Prompt { player, kind: PromptKind::ChooseTargets { source } };
        }
        if let Some(c) = self.choosing {
            return Prompt { player: c.player, kind: PromptKind::ChooseTargets { source: c.source } };
        }
        // An extra Normal Summon (Ultimate Offering): its player acts as in
        // their Main Phase, with only summons (or `Pass`) to choose.
        if let Some(player) = self.extra_summoner() {
            return Prompt { player, kind: PromptKind::Idle };
        }
        match self.window {
            Some(w) => Prompt { player: w.responder, kind: PromptKind::Window { cause: w.cause } },
            None => Prompt { player: self.turn_player, kind: PromptKind::Idle },
        }
    }

    /// The card whose mandatory effect is picking its targets, and whether
    /// it is a flip effect.
    pub fn choosing_card(&self) -> Option<(CardId, bool)> {
        self.choosing.map(|c| (c.card, c.trigger == Trigger::Flip))
    }

    pub fn card(&self, id: CardId) -> Option<&CardData> {
        self.db.get(id)
    }

    /// The field card at a monster or spell/trap zone.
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

    /// The card id at any location.
    pub fn card_at(&self, r: CardRef) -> Option<CardId> {
        let p = &self.players[r.player];
        match r.loc {
            Location::Hand => p.hand.get(r.idx).copied(),
            Location::Grave => p.graveyard.get(r.idx).copied(),
            Location::Deck => p.deck.get(r.idx).copied(),
            Location::Banished => p.banished.get(r.idx).copied(),
            Location::Extra => p.extra.get(r.idx).copied(),
            Location::Sigil => p.sigils.get(r.idx).copied(),
            Location::Monster | Location::SpellTrap | Location::FieldZone => self.field_card(r).map(|f| f.card),
        }
    }

    /// `p`'s sigils with duel effects, where they are.
    pub(super) fn sigil_cards(&self, p: PlayerId) -> Vec<(CardRef, CardId)> {
        self.players[p].sigils.iter().enumerate().map(|(i, &id)| (CardRef::sigil(p, i), id)).collect()
    }

    /// The first effect of `id` with the given trigger.
    pub fn effect(&self, id: CardId, trigger: Trigger) -> Option<&EffectDecl> {
        self.card(id)?.effects.iter().find(|e| e.trigger == trigger)
    }

    /// Which of `id`'s effects is the first with the given trigger.
    fn effect_idx(&self, id: CardId, trigger: Trigger) -> usize {
        self.card(id).and_then(|c| c.effects.iter().position(|e| e.trigger == trigger)).unwrap_or(0)
    }

    /// Whether the face-up Spell/Trap at `r` is only there while its
    /// activation is on the chain: once that resolves it goes to the GY
    /// (Goblin's Secret Remedy; not an Equip or Continuous card, Swords of
    /// Revealing Light or anything else that stays). Destroying it in
    /// response wastes the destroyer: its effect still resolves.
    pub fn leaves_after_resolving(&self, r: CardRef) -> bool {
        if r.loc != Location::SpellTrap {
            return false;
        }
        let Some(card) = self.card_at(r).and_then(|id| self.card(id)) else { return false };
        if card.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field)) {
            return false;
        }
        self.chain.iter().any(|l| {
            l.card_activation
                && l.source == r
                && l.card == card.id
                && self.link_effect(l).is_some_and(|e| !e.is_lasting() && !crate::effects::keeps_card(&e.operation))
        })
    }

    /// The effect a chain link uses.
    fn link_effect(&self, l: &Link) -> Option<&EffectDecl> {
        self.card(l.card)?.effects.get(l.effect).filter(|e| e.trigger == l.trigger)
    }

    /// What the card at `source` asks its user to pick when activated now,
    /// in order (for showing each pick's prompt).
    pub fn choices(&self, source: CardRef) -> Vec<Choice> {
        if let Some(c) = self.choosing.filter(|c| c.source == source) {
            return self.effect(c.card, c.trigger).map(|e| e.choose.clone()).unwrap_or_default();
        }
        let Some(id) = self.card_at(source) else { return Vec::new() };
        let Some(card) = self.card(id) else { return Vec::new() };
        let usable = |e: &&EffectDecl| !e.trigger.is_marker() && !e.trigger.is_mandatory();
        let Some(eff) = card
            .effects
            .iter()
            .filter(usable)
            .find(|e| self.usable(e, card, source))
            .or_else(|| card.effects.iter().filter(usable).find(|e| self.source_ok(e, card, source)))
            .or_else(|| card.effects.iter().find(usable))
        else {
            return Vec::new();
        };
        if let Some(copied) = self.rds_copied(eff, self.chain.len().checked_sub(1)) {
            return copied.choose;
        }
        let fusion = eff.operation.iter().any(|o| matches!(o, Operation::FusionSummon { .. }));
        if eff.script.is_some() && !fusion {
            return self.script_choices(eff, id);
        }
        if let Some(Operation::FusionSummon { from, .. }) =
            eff.operation.iter().find(|o| matches!(o, Operation::FusionSummon { .. }))
        {
            return fusion_choices(from);
        }
        if eff.operation.iter().any(|o| matches!(o, Operation::RitualSummon | Operation::RitualSummonExact)) {
            let mut out = eff.choose.iter().take(1).cloned().collect::<Vec<_>>();
            out.push(Choice {
                name: "tributes".into(),
                filter: CardFilter { zone: self.ss_ritual_material_zones(source.player), controller: Controller::You, ..Default::default() },
                // Unbound Rite: none.
                min: if self.ss_ritual_free(source.player, source) { 0 } else { 1 },
                max: Some(MONSTER_ZONES + HAND_LIMIT * 2 + self.players[source.player].graveyard.len()),
                ordered: false,
                prompt: "Choose monsters to tribute (their Levels must add up to its Level)".into(),
                ask: String::new(),
                count_level_of: None,
                level_plus: None,
                level_sum_of: None,
                atk_max_of: None,
                level_below_of: None,
                count_tributes: false,
                max_count: None,
                max_free_zones: false,
                select: false,
            });
            return out;
        }
        eff.choose.clone()
    }

    /// The declarations that can be made now, while an effect asks for one:
    /// (the value for `Action::Declare`, its label).
    /// What is being declared now, if anything.
    /// The pick asked for is a YGOScript `select`'s (Fissure's tie).
    pub fn script_pick(&self) -> bool {
        self.picking.is_some() && self.vm_suspended.is_some()
    }

    /// The cards the player picking can pick (see `PromptKind::Pick`).
    pub fn pick_options(&self) -> Vec<CardRef> {
        self.picking.as_ref().map(|p| p.options.clone()).unwrap_or_default()
    }

    /// What the pick is for, and whether the cards picked are good for the
    /// player picking (a summon) or not (a discard).
    pub fn pick_prompt(&self) -> Option<(&str, bool)> {
        self.picking.as_ref().map(|p| (p.prompt.as_str(), p.good))
    }

    /// How many cards the pick in progress still takes.
    pub fn pick_progress(&self) -> Option<PickProgress> {
        self.picking.as_ref().map(|p| PickProgress { min: p.min, max: p.max })
    }

    pub fn declaring_kind(&self) -> Option<DeclareKind> {
        self.declaring?;
        let l = self.chain.last()?;
        let eff = self.effect(l.card, l.trigger)?;
        let d = eff.declare.get(l.declared.len())?;
        match &d.kind {
            // Choosing among earlier declarations: of the kind they were.
            DeclareKind::OneOf { decisions } => decisions.first().and_then(|&i| eff.declare.get(i)).map(|d| d.kind.clone()),
            kind => Some(kind.clone()),
        }
    }

    pub fn declare_options(&self) -> Vec<(u32, String)> {
        let Some(p) = self.declaring else { return Vec::new() };
        let Some(l) = self.chain.last() else { return Vec::new() };
        let Some(eff) = self.effect(l.card, l.trigger) else { return Vec::new() };
        let Some(d) = eff.declare.get(l.declared.len()) else { return Vec::new() };
        let used = |v: u32| eff.declare.iter().zip(&l.declared).any(|(e, &x)| e.kind == d.kind && x == v);
        let label = |kind: &DeclareKind, v: u32| self.declaration_label(kind, v, p);
        match &d.kind {
            DeclareKind::Option { options } => options
                .iter()
                .enumerate()
                .filter(|(_, o)| o.needs.as_ref().is_none_or(|f| !self.candidates(f, p, Some(l.source)).is_empty()))
                .filter(|(_, o)| {
                    o.needs_trigger_card
                        .as_ref()
                        .is_none_or(|f| l.trigger_card.is_some_and(|t| self.matches(f, l.player, t, Some(l.source))))
                })
                .map(|(i, o)| (i as u32, o.label.clone()))
                .collect(),
            DeclareKind::OneOf { decisions } => decisions
                .iter()
                .filter_map(|&i| {
                    let v = *l.declared.get(i)?;
                    Some((v, label(&eff.declare.get(i)?.kind, v)))
                })
                .collect(),
            DeclareKind::TheirZone => {
                let mine: Vec<u32> = eff.declare.iter().zip(&l.declared).filter(|(e, _)| e.kind == d.kind).map(|(_, &v)| v).collect();
                self.their_zones(p, &mine)
            }
            DeclareKind::LpMultiple { step } => {
                let step = (*step).max(1);
                let lp = self.players[p].lp.max(0) as u32;
                (1..=lp / step).map(|k| (k * step, format!("{} LP", k * step))).collect()
            }
            DeclareKind::Number { max, deck_of } => {
                let max = deck_of
                    .and_then(|c| players_for(c, l.player).first().map(|&q| self.players[q].deck.len() as u32))
                    .map_or(*max, |n| n.min(*max));
                // Two numbers declared for one effect differ (Sixth Sense).
                (1..=max).filter(|&v| !used(v)).map(|v| (v, v.to_string())).collect()
            }
            kind => {
                let values: Vec<u32> = match kind {
                    DeclareKind::Race => (0..RACES.len() as u32).collect(),
                    DeclareKind::Attribute => (0..ATTRIBUTES.len() as u32).collect(),
                    DeclareKind::AnyAttribute => (0..crate::effects::ALL_ATTRIBUTES.len() as u32).collect(),
                    DeclareKind::CardName => {
                        let mut ids = self.db.ids();
                        ids.sort_by_key(|&id| self.card(id).map(|c| c.name.clone()));
                        ids
                    }
                    _ => [p, opponent(p)]
                        .into_iter()
                        .flat_map(|q| (0..MONSTER_ZONES).map(move |z| (q, z)))
                        .filter(|&(q, z)| self.players[q].monsters[z].is_none() && !self.players[q].locked_zones.contains(&z))
                        .map(|(q, z)| (q * MONSTER_ZONES + z) as u32)
                        .collect(),
                };
                values.into_iter().filter(|&v| !used(v)).map(|v| (v, label(kind, v))).collect()
            }
        }
    }

    /// How a declared value reads to `viewer`.
    pub fn declaration_label(&self, kind: &DeclareKind, v: u32, viewer: PlayerId) -> String {
        let title = |s: &str| {
            let sep = if s.contains('-') { "-" } else { " " };
            s.split(['-', ' '])
                .map(|w| {
                    let mut c = w.chars();
                    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
                })
                .collect::<Vec<_>>()
                .join(sep)
        };
        match kind {
            DeclareKind::Race => RACES.get(v as usize).map(|r| if *r == "winged" { "Winged Beast".into() } else { title(r) }),
            DeclareKind::Attribute | DeclareKind::AnyAttribute => {
                crate::effects::ALL_ATTRIBUTES.get(v as usize).map(|a| a.to_uppercase())
            }
            DeclareKind::CardName => self.card(v).map(|c| c.name.clone()),
            DeclareKind::TheirZone if v == crate::effects::NO_ZONE => Some("No more zones".into()),
            DeclareKind::EmptyZone | DeclareKind::TheirZone => {
                let (q, z) = (v as usize / MONSTER_ZONES, v as usize % MONSTER_ZONES + 1);
                Some(if q == viewer { format!("Your Monster Zone {z}") } else { format!("Opponent's Monster Zone {z}") })
            }
            DeclareKind::Option { options } => options.get(v as usize).map(|o| o.label.clone()),
            DeclareKind::LpMultiple { .. } => Some(format!("{v} LP")),
            DeclareKind::OneOf { .. } | DeclareKind::Number { .. } => None,
        }
        .unwrap_or_else(|| v.to_string())
    }
}
