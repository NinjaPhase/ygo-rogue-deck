//! The New Ruler (OCG, 2002-05-16) and the promos up to Advent of Union:
//! V Jump (Blade Knight), Limited Edition 4 (King's Knight, Relieve
//! Monster, Hidden Soldiers), Duel Monsters 7 (Viser Des, Dragon Master
//! Knight, Spell Shattering Arrow, Five-Headed Dragon) and its guide (Spell
//! of Pain). New here: Necrovalley's `graveyard_locked`, the effects that
//! answer what a link would do (`would_discard`, `would_damage`), summons
//! to the opponent's field, `banish_face_down`, `this_turn(...)`,
//! `declare_name` and `declare_number`. The helpers are shared with
//! `ygoscript_advent_of_union`.
#![allow(dead_code)]
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

pub const DARK_JEROID: CardId = 90980792; // fiend dark L4 1200/1500
pub const NEWDORIA: CardId = 4335645; // fiend dark L4 1200/800
pub const HELPOEMER: CardId = 76052811; // fiend dark L5 2000/1400
pub const GRAVEKEEPERS_SPY: CardId = 24317029; // spellcaster dark L4 1200/2000
pub const GRAVEKEEPERS_CURSE: CardId = 50712728; // spellcaster dark L3 800/800
pub const GRAVEKEEPERS_GUARD: CardId = 37101832; // spellcaster dark L4 1000/1900
pub const GRAVEKEEPERS_SPEAR_SOLDIER: CardId = 63695531; // spellcaster dark L4 1500/1000
pub const GRAVEKEEPERS_VASSAL: CardId = 99690140; // spellcaster dark L3 700/500
pub const GRAVEKEEPERS_WATCHER: CardId = 26084285; // spellcaster dark L4 1000/1000
pub const GRAVEKEEPERS_CHIEF: CardId = 62473983; // spellcaster dark L5 1900/1200
pub const GRAVEKEEPERS_CANNONHOLDER: CardId = 99877698; // spellcaster dark L4 1400/1200
pub const GRAVEKEEPERS_ASSAILANT: CardId = 25262697; // spellcaster dark L4 1500/1500
pub const A_MAN_WITH_WDJAT: CardId = 51351302; // spellcaster dark L4 1600/1600
pub const MYSTICAL_KNIGHT_OF_JACKAL: CardId = 98745000; // beast-warrior light L7 2700/1200
pub const A_CAT_OF_ILL_OMEN: CardId = 24140059; // beast dark L2 500/300
pub const YOMI_SHIP: CardId = 51534754; // aqua water L3 800/1400
pub const WINGED_SAGE_FALCOS: CardId = 87523462; // winged wind L4 1700/1200
pub const AN_OWL_OF_LUCK: CardId = 23927567; // winged wind L2 300/500
pub const CHARM_OF_SHABTI: CardId = 50412166; // rock earth L1 100/100
pub const COBRA_JAR: CardId = 86801871; // reptile earth L2 600/300
pub const POISONOUS_SNAKE_TOKEN: CardId = 86801872; // reptile earth L3 1200/1200
pub const SPIRIT_REAPER: CardId = 23205979; // zombie dark L3 300/200
pub const NIGHTMARE_HORSE: CardId = 59290628; // zombie dark L2 500/400
pub const REAPER_ON_THE_NIGHTMARE: CardId = 85684223; // zombie dark L5 800/600
pub const DARK_DESIGNATOR: CardId = 78053598;
pub const CARD_SHUFFLE: CardId = 12183332;
pub const REASONING: CardId = 58577036;
pub const DARK_ROOM_OF_NIGHTMARE: CardId = 85562745;
pub const DIFFERENT_DIMENSION_CAPSULE: CardId = 11961740;
pub const NECROVALLEY: CardId = 47355498;
pub const BUSTER_RANCHER: CardId = 84740193;
pub const HIEROGLYPH_LITHOGRAPH: CardId = 10248192;
pub const DARK_SNAKE_SYNDROME: CardId = 47233801;
pub const TERRAFORMING: CardId = 73628505;
pub const BANNER_OF_COURAGE: CardId = 10012614;
pub const METAMORPHOSIS: CardId = 46411259;
pub const ROYAL_TRIBUTE: CardId = 72405967;
pub const REVERSAL_QUIZ: CardId = 5990062;
pub const COFFIN_SELLER: CardId = 65830223;
pub const CURSE_OF_AGING: CardId = 41398771;
pub const BARREL_BEHIND_THE_DOOR: CardId = 78783370;
pub const RAIGEKI_BREAK: CardId = 4178474;
pub const NARROW_PASS: CardId = 40172183;
pub const DISTURBANCE_STRATEGY: CardId = 77561728;
pub const TRAP_OF_BOARD_ERASER: CardId = 3055837;
pub const RITE_OF_SPIRIT: CardId = 30450531;
pub const NON_AGGRESSION_AREA: CardId = 76848240;
pub const D_TRIBE: CardId = 2833249;
pub const LAVA_GOLEM: CardId = 102380; // fiend fire L8 3000/2500
pub const BYSER_SHOCK: CardId = 17597059; // fiend dark L5 800/600
pub const QUESTION: CardId = 38723936;
pub const ROPE_OF_LIFE: CardId = 93382620;
pub const NIGHTMARE_WHEEL: CardId = 54704216;
pub const BLADE_KNIGHT: CardId = 39507162; // warrior light L4 1600/1000
pub const KINGS_KNIGHT: CardId = 64788463; // warrior light L4 1600/1400
pub const QUEENS_KNIGHT: CardId = 25652259; // warrior light L4 1500/1600
pub const JACKS_KNIGHT: CardId = 90876561; // warrior light L5 1900/1000
pub const RELIEVE_MONSTER: CardId = 37507488;
pub const HIDDEN_SOLDIERS: CardId = 2047519;
pub const VISER_DES: CardId = 56043446; // fiend dark L4 500/1200
pub const DRAGON_MASTER_KNIGHT: CardId = 62873545; // dragon light L12 5000/5000
pub const SPELL_SHATTERING_ARROW: CardId = 93260132;
pub const FIVE_HEADED_DRAGON: CardId = 99267150; // dragon dark L12 5000/5000
pub const SPELL_OF_PAIN: CardId = 76714458;
pub const SILVER_FANG: CardId = 90357090; // beast earth L3 1200/800
pub const MONSTER_REBORN: CardId = 83764718;
pub const POT_OF_GREED: CardId = 55144522;
pub const OOKAZI: CardId = 19523799;
pub const GRACEFUL_CHARITY: CardId = 79571449;
pub const MORPHING_JAR: CardId = 33508719; // rock earth L2 700/600
pub const BATTLE_OX: CardId = 5053103; // beast-warrior earth L4 1700/1000
pub const CELTIC_GUARDIAN: CardId = 91152256; // warrior earth L4 1400/1200
pub const SUMMONED_SKULL: CardId = 70781052; // fiend dark L6 2500/1200
pub const GIANT_SOLDIER_OF_STONE: CardId = 13039848; // rock earth L3 1300/2000
pub const DARK_HOLE: CardId = 53129443;
pub const POLYMERIZATION: CardId = 24094653;
pub const FLAME_SWORDSMAN: CardId = 45231177; // warrior fire L5 1800/1600
pub const AXE_OF_DESPAIR: CardId = 40619825;
pub const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
pub const MAN_EATER_BUG: CardId = 54652250; // insect earth L2 450/600
pub const YATA_GARASU: CardId = 3078576; // fiend wind L2 200/100
pub const UMI: CardId = 22702055;
pub const TRAP_HOLE: CardId = 4206964;
pub const KYCOO_THE_GHOST_DESTROYER: CardId = 88240808; // spellcaster dark L4 1800/700
pub const SOUL_RELEASE: CardId = 5758500;
pub const MYSTIC_TOMATO: CardId = 83011277; // plant dark L4 1400/1100
pub const BLUE_EYES_WHITE_DRAGON: CardId = 89631139; // dragon light L8 3000/2500
pub const KOUMORI_DRAGON: CardId = 67724379; // dragon dark L4 1500/1200
pub const BLACKLAND_FIRE_DRAGON: CardId = 87564352; // dragon dark L4 1500/800
pub const TYRANT_DRAGON: CardId = 94568601; // dragon fire L8 2900/2500
pub const SINISTER_SERPENT: CardId = 8131171; // reptile water L1 300/250
pub const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
pub const THE_UNHAPPY_MAIDEN: CardId = 51275027; // spellcaster light L1 0/100
pub const BEAUTIFUL_HEADHUNTRESS: CardId = 16899564; // warrior earth L4 1600/800
pub const ANCIENT_TOOL: CardId = 49587396; // machine dark L5 1700/1400
pub const IMPERIAL_ORDER: CardId = 61740673;
pub const TREMENDOUS_FIRE: CardId = 46918794;

pub fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
pub fn duel(hand: &[CardId]) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// Player 1's turn 2, Main Phase 1, with these hands.
pub fn theirs(mine: &[CardId], their: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = mine.to_vec().into();
    d.players[1].hand = their.to_vec().into();
    d
}

/// Player 0's turn 3, Main Phase 1 (so they can attack); player 1's hand is
/// empty.
pub fn third(hand: &[CardId]) -> Duel {
    let mut d = theirs(&[], &[]);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

pub fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// Face-up in Attack Position.
pub fn atk_pos(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

pub fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

pub fn up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

pub fn field_spell(d: &mut Duel, p: PlayerId, id: CardId) {
    d.players[p].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

pub fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).expect("it is in the hand"))
}

pub fn m(p: PlayerId, z: usize) -> CardRef {
    CardRef::monster(p, z)
}

pub fn st(p: PlayerId, z: usize) -> CardRef {
    CardRef::spell_trap(p, z)
}

pub fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Pass windows; a pick takes its first card, a question is answered yes,
/// a coin is Heads. Stops at anything else.
pub fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap_or(Action::Pass);
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
            PromptKind::ChoosePlayer { .. } => ev.extend(d.apply(Action::ChoosePlayer { opponent: false }).unwrap()),
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            PromptKind::Declare { .. } if d.declare_options().is_some_and(|(_, o)| !o.is_empty()) => ev.extend(d.apply(Action::Declare { index: 0 }).unwrap()),
            _ => return ev,
        }
    }
}

/// [`pass_windows`], using every trigger with its first choice.
pub fn run(d: &mut Duel) -> Vec<Event> {
    let mut ev = pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(d));
    }
    ev
}

pub fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// On to the next turn's phase `to`, using every trigger on the way.
pub fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

/// Activate the card at `source` with the first targets `pick` takes, and
/// leave the windows open.
pub fn start(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) {
    let targets = options_at(d, source).into_iter().find(|t| pick(t)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// [`start`], then resolve it all.
pub fn play(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) -> Vec<Event> {
    start(d, source, pick);
    run(d)
}

pub fn any(_: &[CardRef]) -> bool {
    true
}

/// Pass windows until `source` can be activated, then activate it. Whether
/// it was.
pub fn respond(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) -> bool {
    for _ in 0..20 {
        if let Some(targets) = options_at(d, source).into_iter().find(|t| pick(t)) {
            d.apply(Action::Activate { source, targets }).unwrap();
            return true;
        }
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => return false,
        }
    }
    false
}

/// Pass windows until a name is asked for, and declare this one.
pub fn name(d: &mut Duel, card: CardId) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::DeclareName { card }).unwrap();
}

pub fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// The monsters a player controls.
pub fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

/// Where a player controls this monster.
pub fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("they control it")
}

pub fn atk(d: &Duel, p: PlayerId, z: usize) -> i32 {
    d.atk(m(p, z))
}

pub fn lp(d: &Duel) -> [i32; 2] {
    [d.players[0].lp, d.players[1].lp]
}

pub fn in_grave(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].graveyard.iter().any(|&c| c == id)
}

pub fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    if d.phase != Phase::Battle {
        to_phase(d, Phase::Battle);
    }
    d.apply(Action::Attack { attacker, target }).unwrap();
}

/// Attack the monster in their zone `z`, or directly, and resolve it all.
pub fn fight(d: &mut Duel, attacker: usize, z: usize) {
    attack(d, attacker, AttackTarget::Monster(z));
    run(d);
}

pub fn direct(d: &mut Duel, attacker: usize) {
    attack(d, attacker, AttackTarget::Direct);
    run(d);
}

/// Normal Summon the first card of player `d.turn_player`'s hand.
pub fn summon(d: &mut Duel, tributes: Vec<usize>) {
    d.apply(Action::NormalSummon { hand_idx: 0, tributes }).unwrap();
}

/// Flip Summon the monster in this zone and resolve its effect.
pub fn flip(d: &mut Duel, zone: usize) {
    d.apply(Action::FlipSummon { zone }).unwrap();
    run(d);
}

// Monsters.

#[test]
fn dark_jeroid_takes_800_atk() {
    let mut d = duel(&[DARK_JEROID]);
    atk_pos(&mut d, 1, 0, BATTLE_OX);
    summon(&mut d, vec![]);
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert_eq!(options_at(&d, source).len(), 2, "itself or Battle Ox");
    play(&mut d, source, |t| t == [m(1, 0)]);
    assert_eq!(atk(&d, 1, 0), 900);
}

#[test]
fn newdoria_and_yomi_ship_destroy_from_the_graveyard() {
    for (card, hit) in [(NEWDORIA, true), (YOMI_SHIP, true)] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
        atk_pos(&mut d, 1, 0, card);
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, card));
        assert_eq!(in_grave(&d, 0, SUMMONED_SKULL), hit);
    }
}

#[test]
fn helpoemer_discards_at_the_end_of_each_opposing_battle_phase() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, HELPOEMER);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, HELPOEMER));
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[1].hand.len(), 1);
    next_turn(&mut d, Phase::Main2);
    assert_eq!(d.players[1].hand.len(), 1, "not its own player's");
    next_turn(&mut d, Phase::Main2);
    assert_eq!(d.players[1].hand.len(), 1, "one drawn, one discarded");
}

#[test]
fn helpoemer_is_never_revived_and_does_nothing_unless_battle_destroyed_it() {
    let mut d = theirs(&[], &[MONSTER_REBORN, POT_OF_GREED]);
    d.players[0].graveyard = vec![HELPOEMER].into();
    assert!(options_at(&d, hand_ref(&d, 1, MONSTER_REBORN)).is_empty());
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn gravekeepers_spy_and_guard() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![SILVER_FANG, GRAVEKEEPERS_CHIEF, GRAVEKEEPERS_CURSE].into();
    place(&mut d, 0, 0, GRAVEKEEPERS_SPY, Position::FaceDownDefense);
    flip(&mut d, 0);
    assert!(monsters(&d, 0).contains(&GRAVEKEEPERS_CURSE), "Chief has 1900 ATK");
    assert_eq!(lp(&d), [8000, 7500], "Gravekeeper's Curse was Summoned");

    let mut d = duel(&[]);
    place(&mut d, 0, 0, GRAVEKEEPERS_GUARD, Position::FaceDownDefense);
    place(&mut d, 1, 3, BATTLE_OX, Position::FaceDownDefense);
    flip(&mut d, 0);
    assert_eq!(d.players[1].hand.to_vec(), vec![BATTLE_OX]);
}

#[test]
fn gravekeepers_vassal_deals_effect_damage() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_VASSAL);
    up_st(&mut d, 0, 0, DARK_ROOM_OF_NIGHTMARE);
    direct(&mut d, 0);
    assert_eq!(lp(&d), [8000, 8000 - 700 - 300], "Dark Room of Nightmare answers effect damage");

    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    up_st(&mut d, 0, 0, DARK_ROOM_OF_NIGHTMARE);
    direct(&mut d, 0);
    assert_eq!(lp(&d), [8000, 6800], "not battle damage");
}

#[test]
fn gravekeepers_watcher_answers_what_makes_its_opponent_discard() {
    // Graceful Charity: its user discards 2.
    let mut d = theirs(&[GRAVEKEEPERS_WATCHER], &[GRACEFUL_CHARITY]);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, CardRef::hand(0, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 1, GRACEFUL_CHARITY) && in_grave(&d, 0, GRAVEKEEPERS_WATCHER));
    assert_eq!(d.players[1].hand.len(), 0, "negated");
    // Pot of Greed discards nothing.
    let mut d = theirs(&[GRAVEKEEPERS_WATCHER], &[POT_OF_GREED]);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(!respond(&mut d, CardRef::hand(0, 0), any));
}

#[test]
fn gravekeepers_watcher_negates_morphing_jar() {
    let mut d = theirs(&[GRAVEKEEPERS_WATCHER], &[POT_OF_GREED]);
    place(&mut d, 1, 0, MORPHING_JAR, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    start(&mut d, m(1, 0), any);
    assert!(respond(&mut d, CardRef::hand(0, 0), any));
    run(&mut d);
    assert_eq!(d.players[1].hand.to_vec(), vec![POT_OF_GREED]);
    assert!(in_grave(&d, 1, MORPHING_JAR), "destroyed");
}

#[test]
fn gravekeepers_chief_revives_and_is_the_only_one() {
    let mut d = duel(&[GRAVEKEEPERS_CHIEF]);
    field_spell(&mut d, 0, NECROVALLEY);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_SPY);
    summon(&mut d, vec![0]);
    run(&mut d);
    let mine = monsters(&d, 0);
    assert!(mine.contains(&GRAVEKEEPERS_CHIEF) && mine.contains(&GRAVEKEEPERS_SPY), "Necrovalley doesn't touch their GY: {mine:?}");
    assert_eq!(atk(&d, 0, zone_of(&d, 0, GRAVEKEEPERS_CHIEF)), 2400);
    // A second one can't be Summoned; flipped face-up, it is destroyed.
    d.players[0].graveyard = vec![GRAVEKEEPERS_CHIEF].into();
    d.players[0].hand = vec![MONSTER_REBORN].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
}

#[test]
fn gravekeepers_cannonholder_tributes_another_gravekeeper() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_CANNONHOLDER);
    assert!(options_at(&d, m(0, 0)).is_empty());
    atk_pos(&mut d, 0, 1, GRAVEKEEPERS_SPY);
    play(&mut d, m(0, 0), any);
    assert_eq!(lp(&d), [8000, 7300]);
    assert!(in_grave(&d, 0, GRAVEKEEPERS_SPY));
}

#[test]
fn gravekeepers_assailant_changes_a_position_under_necrovalley() {
    for valley in [true, false] {
        let mut d = third(&[]);
        if valley {
            field_spell(&mut d, 1, NECROVALLEY);
        }
        atk_pos(&mut d, 0, 0, GRAVEKEEPERS_ASSAILANT);
        atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
        fight(&mut d, 0, 0);
        assert_eq!(in_grave(&d, 1, SUMMONED_SKULL), valley, "2000 against 1200 DEF");
    }
}

#[test]
fn mystical_knight_of_jackal_and_winged_sage_falcos() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MYSTICAL_KNIGHT_OF_JACKAL);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpDefense);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[1].deck.last(), Some(&BATTLE_OX));

    for pos in [Position::FaceUpAttack, Position::FaceUpDefense] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, WINGED_SAGE_FALCOS);
        place(&mut d, 1, 0, CELTIC_GUARDIAN, pos);
        fight(&mut d, 0, 0);
        assert_eq!(d.players[1].deck.last() == Some(&CELTIC_GUARDIAN), pos == Position::FaceUpAttack, "{pos:?}");
    }
}

#[test]
fn a_cat_of_ill_omen_and_an_owl_of_luck() {
    for (card, found) in [(A_CAT_OF_ILL_OMEN, TRAP_HOLE), (AN_OWL_OF_LUCK, UMI)] {
        for valley in [true, false] {
            let mut d = duel(&[]);
            if valley {
                field_spell(&mut d, 1, NECROVALLEY);
            }
            d.players[0].deck = vec![SILVER_FANG, found, SILVER_FANG].into();
            place(&mut d, 0, 0, card, Position::FaceDownDefense);
            flip(&mut d, 0);
            if valley {
                assert_eq!(d.players[0].hand.to_vec(), vec![found]);
            } else {
                assert_eq!(d.players[0].deck.last(), Some(&found));
            }
        }
    }
}

#[test]
fn charm_of_shabti_protects_gravekeepers_till_the_end_phase() {
    let mut d = theirs(&[CHARM_OF_SHABTI], &[]);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_CURSE);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(respond(&mut d, CardRef::hand(0, 0), any));
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(GRAVEKEEPERS_CURSE));
    assert_eq!(lp(&d), [8000 - 1700, 8000], "the damage is still dealt");
}

#[test]
fn cobra_jars_token_burns_its_makers_opponent() {
    let mut d = theirs(&[], &[]);
    place(&mut d, 1, 0, COBRA_JAR, Position::FaceDownDefense);
    flip(&mut d, 0);
    let z = zone_of(&d, 1, POISONOUS_SNAKE_TOKEN);
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    next_turn(&mut d, Phase::Main1);
    fight(&mut d, 0, z);
    assert_eq!(lp(&d), [7500, 8000 - 1300]);
}

#[test]
fn spirit_reaper_survives_battle_but_not_a_target() {
    let mut d = third(&[AXE_OF_DESPAIR]);
    atk_pos(&mut d, 1, 0, SPIRIT_REAPER);
    atk_pos(&mut d, 0, 0, BATTLE_OX);
    fight(&mut d, 0, 0);
    assert_eq!(monster(&d, 1, 0), Some(SPIRIT_REAPER));
    to_phase(&mut d, Phase::Main2);
    let axe = hand_ref(&d, 0, AXE_OF_DESPAIR);
    play(&mut d, axe, |t| t == [m(1, 0)]);
    assert!(in_grave(&d, 1, SPIRIT_REAPER));
}

#[test]
fn spirit_reaper_discards_on_a_direct_attack() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SPIRIT_REAPER);
    d.players[1].hand = vec![POT_OF_GREED].into();
    direct(&mut d, 0);
    assert!(d.players[1].hand.is_empty());
}

#[test]
fn reaper_on_the_nightmare_attacks_past_monsters() {
    let mut d = third(&[POLYMERIZATION, SPIRIT_REAPER, NIGHTMARE_HORSE]);
    d.players[0].extra = vec![REAPER_ON_THE_NIGHTMARE].into();
    play(&mut d, CardRef::hand(0, 0), any);
    let z = zone_of(&d, 0, REAPER_ON_THE_NIGHTMARE);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    d.players[1].hand = vec![POT_OF_GREED].into();
    direct(&mut d, z);
    assert_eq!(lp(&d), [8000, 7200]);
    assert!(d.players[1].hand.is_empty());
}

#[test]
fn lava_golem_eats_two_of_theirs_and_burns_them() {
    let mut d = duel(&[LAVA_GOLEM, SILVER_FANG]);
    atk_pos(&mut d, 1, 0, BATTLE_OX);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "it takes 2");
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceDownDefense);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 1), vec![LAVA_GOLEM]);
    assert!(monsters(&d, 0).is_empty());
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [8000, 7000]);
}

#[test]
fn lava_golem_not_after_a_normal_summon() {
    let mut d = duel(&[SILVER_FANG, LAVA_GOLEM]);
    atk_pos(&mut d, 1, 0, BATTLE_OX);
    atk_pos(&mut d, 1, 1, BATTLE_OX);
    summon(&mut d, vec![]);
    run(&mut d);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
}

#[test]
fn byser_shock_returns_every_set_card() {
    let mut d = duel(&[BYSER_SHOCK]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_st(&mut d, 0, 0, TRAP_HOLE);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceDownDefense);
    summon(&mut d, vec![0]);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), vec![TRAP_HOLE]);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn a_man_with_wdjat_looks_at_a_set_card() {
    let mut d = duel(&[A_MAN_WITH_WDJAT]);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, vec![]);
    run(&mut d);
    assert!(d.players[1].spell_traps[0].as_ref().is_some_and(|f| !f.position.is_face_up()), "back as it was");
}

// Spells.

#[test]
fn dark_designator_gives_them_the_monster() {
    let mut d = duel(&[DARK_DESIGNATOR]);
    d.players[1].deck = vec![SILVER_FANG, SUMMONED_SKULL].into();
    start(&mut d, CardRef::hand(0, 0), any);
    name(&mut d, SUMMONED_SKULL);
    run(&mut d);
    assert_eq!(d.players[1].hand.to_vec(), vec![SUMMONED_SKULL]);
}

#[test]
fn card_shuffle_once_a_turn() {
    let mut d = duel(&[]);
    up_st(&mut d, 0, 0, CARD_SHUFFLE);
    play(&mut d, st(0, 0), any);
    assert_eq!(lp(&d), [7700, 8000]);
    assert!(options_at(&d, st(0, 0)).is_empty());
}

#[test]
fn reasoning_summons_unless_the_level_was_named() {
    for (level, summoned) in [(6u8, false), (4, true)] {
        let mut d = duel(&[REASONING]);
        // From the bottom to the top.
        d.players[0].deck = vec![SILVER_FANG, SUMMONED_SKULL, POT_OF_GREED].into();
        start(&mut d, CardRef::hand(0, 0), any);
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert_eq!(d.prompt().player, 1, "the opponent declares");
        d.apply(Action::Declare { index: level - 1 }).unwrap();
        run(&mut d);
        assert_eq!(monsters(&d, 0).contains(&SUMMONED_SKULL), summoned);
        assert_eq!(in_grave(&d, 0, SUMMONED_SKULL), !summoned);
        assert!(in_grave(&d, 0, POT_OF_GREED));
        assert_eq!(d.players[0].deck.to_vec(), vec![SILVER_FANG]);
    }
}

#[test]
fn dark_room_of_nightmare_adds_300() {
    let mut d = duel(&[OOKAZI]);
    up_st(&mut d, 0, 0, DARK_ROOM_OF_NIGHTMARE);
    up_st(&mut d, 0, 1, DARK_ROOM_OF_NIGHTMARE);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [8000, 8000 - 800 - 600], "not each other's");
}

#[test]
fn different_dimension_capsule_gives_its_card_two_standby_phases_later() {
    let mut d = duel(&[DIFFERENT_DIMENSION_CAPSULE]);
    d.players[0].deck = vec![SILVER_FANG, SILVER_FANG, SILVER_FANG, RAIGEKI_BREAK].into();
    start(&mut d, CardRef::hand(0, 0), any);
    while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let card = d.pick_options().into_iter().find(|&r| d.players[0].deck[r.idx] == RAIGEKI_BREAK).unwrap();
    let ev = d.apply(Action::Pick { card }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::BanishedFaceDown { player: 0 })), "{ev:?}");
    run(&mut d);
    let banished = CardRef::new(0, Location::Banished, 0);
    assert_eq!(d.players[0].banished.to_vec(), vec![RAIGEKI_BREAK]);
    assert!(d.banished_face_down(banished));
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == DIFFERENT_DIMENSION_CAPSULE), "it stays");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.players[0].hand.iter().any(|&c| c == RAIGEKI_BREAK));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].hand.iter().any(|&c| c == RAIGEKI_BREAK));
    assert!(in_grave(&d, 0, DIFFERENT_DIMENSION_CAPSULE));
}

#[test]
fn necrovalley_negates_what_moves_a_card_in_a_graveyard() {
    let mut d = duel(&[MONSTER_REBORN, SOUL_RELEASE, RITE_OF_SPIRIT]);
    field_spell(&mut d, 1, NECROVALLEY);
    d.players[0].graveyard = vec![SUMMONED_SKULL, GRAVEKEEPERS_CURSE].into();
    assert!(options_at(&d, hand_ref(&d, 0, SOUL_RELEASE)).is_empty(), "nothing is banished from a GY");
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(monsters(&d, 0).is_empty(), "Monster Reborn is negated");
    set_st(&mut d, 0, 0, RITE_OF_SPIRIT);
    play(&mut d, st(0, 0), any);
    let z = zone_of(&d, 0, GRAVEKEEPERS_CURSE);
    assert_eq!(atk(&d, 0, z), 1300);
}

#[test]
fn gravekeepers_chief_keeps_its_controllers_graveyard_open() {
    let mut d = duel(&[MONSTER_REBORN]);
    field_spell(&mut d, 1, NECROVALLEY);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_CHIEF);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(monsters(&d, 0).contains(&SUMMONED_SKULL));
}

#[test]
fn buster_rancher_for_a_big_opponent_only() {
    let mut d = third(&[BUSTER_RANCHER]);
    atk_pos(&mut d, 0, 0, GRAVEKEEPERS_CURSE);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    let opts = options_at(&d, CardRef::hand(0, 0));
    assert_eq!(opts, vec![vec![m(0, 0)]], "1000 ATK or less");
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(atk(&d, 0, 0), 800);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SUMMONED_SKULL));
    assert_eq!(lp(&d), [8000, 8000 - 800]);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == BUSTER_RANCHER), "its own ATK doesn't destroy it");
    to_phase(&mut d, Phase::Main2);
    d.players[0].hand = vec![AXE_OF_DESPAIR].into();
    play(&mut d, CardRef::hand(0, 0), |t| t == [m(0, 0)]);
    assert!(in_grave(&d, 0, BUSTER_RANCHER), "1800 ATK");
}

#[test]
fn hieroglyph_lithograph_and_banner_of_courage() {
    let mut d = duel(&[HIEROGLYPH_LITHOGRAPH]);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [7000, 8000]);
    assert_eq!((d.hand_limit_of(0), d.hand_limit_of(1)), (Some(7), Some(6)));

    let mut d = third(&[]);
    up_st(&mut d, 0, 0, BANNER_OF_COURAGE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(atk(&d, 0, 0), 1200);
    to_phase(&mut d, Phase::Battle);
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1400, 1200));
}

#[test]
fn dark_snake_syndrome_doubles() {
    let mut d = duel(&[DARK_SNAKE_SYNDROME]);
    play(&mut d, CardRef::hand(0, 0), any);
    for total in [200, 600, 1400] {
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(lp(&d), [8000 - total; 2]);
    }
}

#[test]
fn metamorphosis_by_level() {
    let mut d = duel(&[METAMORPHOSIS]);
    d.players[0].extra = vec![FLAME_SWORDSMAN, FIVE_HEADED_DRAGON].into();
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "no Level 3 Fusion Monster");
    atk_pos(&mut d, 0, 1, ANCIENT_TOOL);
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(monsters(&d, 0).contains(&FLAME_SWORDSMAN));
    assert!(in_grave(&d, 0, ANCIENT_TOOL));
}

#[test]
fn metamorphosis_with_a_full_field() {
    let mut d = duel(&[METAMORPHOSIS]);
    d.players[0].extra = vec![FLAME_SWORDSMAN].into();
    for z in 0..5 {
        atk_pos(&mut d, 0, z, ANCIENT_TOOL);
    }
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(monsters(&d, 0).contains(&FLAME_SWORDSMAN));
}

#[test]
fn royal_tribute_needs_necrovalley() {
    let mut d = duel(&[ROYAL_TRIBUTE, SILVER_FANG, POT_OF_GREED]);
    d.players[1].hand = vec![BATTLE_OX, POT_OF_GREED].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    field_spell(&mut d, 0, NECROVALLEY);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[0].hand.to_vec(), vec![POT_OF_GREED]);
    assert_eq!(d.players[1].hand.to_vec(), vec![POT_OF_GREED]);
}

#[test]
fn reversal_quiz_swaps_lp_on_a_right_call() {
    for (top, swapped) in [(SILVER_FANG, true), (POT_OF_GREED, false)] {
        let mut d = duel(&[REVERSAL_QUIZ]);
        assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "nothing to send");
        atk_pos(&mut d, 0, 0, BATTLE_OX);
        d.players[0].lp = 1000;
        d.players[0].deck = vec![top].into();
        play(&mut d, CardRef::hand(0, 0), any);
        assert!(in_grave(&d, 0, BATTLE_OX));
        assert_eq!(lp(&d), if swapped { [8000, 1000] } else { [1000, 8000] });
    }
}

#[test]
fn question_banishes_or_summons_the_bottom_monster() {
    for (guess, right) in [(SUMMONED_SKULL, true), (BATTLE_OX, false)] {
        let mut d = duel(&[QUESTION]);
        d.players[0].graveyard = vec![POT_OF_GREED, SUMMONED_SKULL, BATTLE_OX].into();
        assert!(!d.grave_hidden(0));
        start(&mut d, CardRef::hand(0, 0), any);
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert!(d.grave_hidden(0) && !d.grave_hidden(1), "they can't look at it now");
        name(&mut d, guess);
        run(&mut d);
        assert_eq!(d.players[0].banished.iter().any(|&c| c == SUMMONED_SKULL), right);
        assert_eq!(monsters(&d, 0).contains(&SUMMONED_SKULL), !right);
    }
}

#[test]
fn terraforming_finds_a_field_spell() {
    let mut d = duel(&[TERRAFORMING]);
    d.players[0].deck = vec![SILVER_FANG, NECROVALLEY].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[0].hand.to_vec(), vec![NECROVALLEY]);
}

// Traps.

#[test]
fn coffin_seller_once_for_monsters_sent_together() {
    let mut d = duel(&[DARK_HOLE]);
    up_st(&mut d, 0, 0, COFFIN_SELLER);
    for z in 0..3 {
        atk_pos(&mut d, 1, z, SILVER_FANG);
    }
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [8000, 7700]);
}

#[test]
fn curse_of_aging_and_raigeki_break_discard_a_card() {
    let mut d = duel(&[SILVER_FANG]);
    set_st(&mut d, 0, 0, CURSE_OF_AGING);
    atk_pos(&mut d, 1, 0, BATTLE_OX);
    play(&mut d, st(0, 0), any);
    assert_eq!(atk(&d, 1, 0), 1200);
    assert!(in_grave(&d, 0, SILVER_FANG));

    let mut d = duel(&[SILVER_FANG]);
    set_st(&mut d, 0, 0, RAIGEKI_BREAK);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    play(&mut d, st(0, 0), |t| t.last() == Some(&st(1, 0)));
    assert!(in_grave(&d, 1, TRAP_HOLE));
    d.players[0].hand.clear();
    set_st(&mut d, 0, 0, RAIGEKI_BREAK);
    assert!(options_at(&d, st(0, 0)).is_empty(), "nothing to discard");
}

#[test]
fn barrel_behind_the_door_turns_the_damage_around() {
    let mut d = theirs(&[], &[OOKAZI]);
    set_st(&mut d, 0, 0, BARREL_BEHIND_THE_DOOR);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d), [8000, 7200]);
    // Tremendous Fire: 1000 to them, 500 to its user, who takes both.
    let mut d = theirs(&[], &[TREMENDOUS_FIRE]);
    set_st(&mut d, 0, 0, BARREL_BEHIND_THE_DOOR);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d), [8000, 6500]);
    // Not against a card that deals none.
    let mut d = theirs(&[], &[POT_OF_GREED]);
    set_st(&mut d, 0, 0, BARREL_BEHIND_THE_DOOR);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(!respond(&mut d, st(0, 0), any));
}

#[test]
fn trap_of_board_eraser_needs_a_hand_to_discard_from() {
    for hand in [true, false] {
        let mut d = theirs(&[], &[OOKAZI]);
        if hand {
            d.players[1].hand = vec![OOKAZI, POT_OF_GREED].into();
        }
        set_st(&mut d, 0, 0, TRAP_OF_BOARD_ERASER);
        start(&mut d, CardRef::hand(1, 0), any);
        assert_eq!(respond(&mut d, st(0, 0), any), hand);
        run(&mut d);
        assert_eq!(lp(&d), [if hand { 8000 } else { 7200 }, 8000]);
        assert!(d.players[1].hand.is_empty());
    }
}

#[test]
fn spell_of_pain_from_the_field() {
    let mut d = theirs(&[], &[OOKAZI]);
    set_st(&mut d, 0, 0, SPELL_OF_PAIN);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d), [8000, 7200]);
}

#[test]
fn narrow_pass_lets_each_summon_twice_more() {
    let mut d = duel(&[SILVER_FANG]);
    up_st(&mut d, 0, 0, NARROW_PASS);
    for _ in 0..2 {
        d.players[0].hand = vec![SILVER_FANG].into();
        summon(&mut d, vec![]);
        run(&mut d);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
    }
    d.players[0].hand = vec![SILVER_FANG].into();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    // Destroyed, it holds no one back.
    d.players[0].spell_traps[0] = None;
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

#[test]
fn disturbance_strategy_redraws_their_hand() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, DISTURBANCE_STRATEGY);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    let deck = d.players[1].deck.len();
    play(&mut d, st(0, 0), any);
    assert_eq!((d.players[1].hand.len(), d.players[1].deck.len()), (2, deck));
}

#[test]
fn non_aggression_area_stops_their_next_turn() {
    let mut d = theirs(&[SILVER_FANG], &[]);
    set_st(&mut d, 0, 0, NON_AGGRESSION_AREA);
    assert!(options_at(&d, st(0, 0)).is_empty());
    while d.turn_player == 1 {
        let a = match d.prompt().kind {
            PromptKind::Window { .. } => Action::Pass,
            _ if d.phase == Phase::End => Action::EndTurn,
            _ => Action::NextPhase,
        };
        d.apply(a).unwrap();
    }
    while options_at(&d, st(0, 0)).is_empty() {
        assert!(d.phase != Phase::Main1, "in the Standby Phase");
        let a = if matches!(d.prompt().kind, PromptKind::Window { .. }) { Action::Pass } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    play(&mut d, st(0, 0), any);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SILVER_FANG, MONSTER_REBORN].into();
    d.players[1].graveyard = vec![SILVER_FANG].into();
    let acts = d.legal_actions();
    assert!(!acts.iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. } | Action::Activate { .. })), "{acts:?}");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), "one turn only");
}

#[test]
fn d_tribe_makes_dragons_for_the_turn() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, D_TRIBE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, st(0, 0), any);
    let is = |d: &Duel, r| d.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("dragon"));
    assert!(is(&d, m(0, 0)) && !is(&d, m(1, 0)));
    next_turn(&mut d, Phase::Main1);
    assert!(!is(&d, m(0, 0)));
}

#[test]
fn rope_of_life_brings_a_monster_back_stronger() {
    let mut d = theirs(&[POT_OF_GREED, POT_OF_GREED], &[]);
    set_st(&mut d, 0, 0, ROPE_OF_LIFE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    let z = zone_of(&d, 0, SILVER_FANG);
    assert_eq!(atk(&d, 0, z), 2000);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn nightmare_wheel_holds_a_monster_and_burns() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, NIGHTMARE_WHEEL);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    play(&mut d, st(0, 0), any);
    next_turn(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [8000, 7500]);
    d.players[0].hand = vec![DARK_HOLE].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, NIGHTMARE_WHEEL));
}

// The promos.

#[test]
fn blade_knight_alone_with_a_small_hand() {
    let mut d = third(&[POT_OF_GREED]);
    atk_pos(&mut d, 0, 0, BLADE_KNIGHT);
    assert_eq!(atk(&d, 0, 0), 2000);
    d.players[0].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    assert_eq!(atk(&d, 0, 0), 1600);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    fight(&mut d, 0, 0);
    assert_eq!(monster(&d, 0, 0), Some(BLADE_KNIGHT), "the FLIP effect is negated");
}

#[test]
fn kings_knight_brings_jacks_knight() {
    let mut d = duel(&[KINGS_KNIGHT]);
    d.players[0].deck = vec![JACKS_KNIGHT].into();
    atk_pos(&mut d, 0, 0, QUEENS_KNIGHT);
    summon(&mut d, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&JACKS_KNIGHT));
}

#[test]
fn relieve_monster_with_a_full_field() {
    let mut d = theirs(&[BATTLE_OX], &[]);
    set_st(&mut d, 0, 0, RELIEVE_MONSTER);
    for z in 0..5 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(monsters(&d, 0).contains(&BATTLE_OX));
    assert_eq!(d.players[0].hand.to_vec(), vec![SILVER_FANG]);
}

#[test]
fn hidden_soldiers_answers_a_normal_summon() {
    let mut d = theirs(&[MYSTIC_TOMATO], &[SILVER_FANG]);
    set_st(&mut d, 0, 0, HIDDEN_SOLDIERS);
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_TOMATO]);
}

#[test]
fn viser_des_crushes_its_target_in_the_third_standby_phase() {
    let mut d = duel(&[VISER_DES]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    summon(&mut d, vec![]);
    run(&mut d);
    let z = zone_of(&d, 0, VISER_DES);
    next_turn(&mut d, Phase::Main1);
    fight(&mut d, 0, z);
    assert_eq!(monster(&d, 0, z), Some(VISER_DES), "not destroyed by battle");
    d.players[0].lp = 8000;
    for left in [true, true, false] {
        while d.turn_player == 1 || d.phase != Phase::Main1 {
            next_turn(&mut d, Phase::Main1);
        }
        assert_eq!(monster(&d, 1, 0).is_some(), left);
        next_turn(&mut d, Phase::Main1);
    }
}

#[test]
fn spell_shattering_arrow_and_dragon_master_knight() {
    let mut d = duel(&[SPELL_SHATTERING_ARROW]);
    up_st(&mut d, 1, 0, DARK_ROOM_OF_NIGHTMARE);
    up_st(&mut d, 1, 1, BANNER_OF_COURAGE);
    set_st(&mut d, 1, 2, POT_OF_GREED);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [8000, 7000]);
    assert!(d.players[1].spell_traps[2].is_some());

    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, DRAGON_MASTER_KNIGHT);
    atk_pos(&mut d, 0, 1, KOUMORI_DRAGON);
    assert_eq!(atk(&d, 0, 0), 5500);
}

#[test]
fn five_headed_dragon_fuses_five_dragons() {
    let mut d = third(&[POLYMERIZATION, KOUMORI_DRAGON, KOUMORI_DRAGON, BLACKLAND_FIRE_DRAGON, BLUE_EYES_WHITE_DRAGON]);
    d.players[0].extra = vec![FIVE_HEADED_DRAGON].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "4 Dragons");
    atk_pos(&mut d, 0, 0, KOUMORI_DRAGON);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![FIVE_HEADED_DRAGON]);
    // Battle with a LIGHT monster can destroy it; a DARK one can't.
    let z = zone_of(&d, 0, FIVE_HEADED_DRAGON);
    for (other, survives) in [(SUMMONED_SKULL, true), (BLUE_EYES_WHITE_DRAGON, false)] {
        let mut e = d.clone();
        atk_pos(&mut e, 1, 0, other);
        e.players[1].monsters[0].as_mut().unwrap().boosts.push((6000, 0, 99));
        fight(&mut e, z, 0);
        assert_eq!(monster(&e, 0, z).is_some(), survives);
    }
}
