//! Ancient Sanctuary card effects, against the real card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8, Normal
const DARK_MAGICIAN: CardId = 36996508; // DARK spellcaster 2500/2100, Level 7
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const POT: CardId = 55144522;
const UMI: CardId = 22702055;
const DARK_HOLE: CardId = 53129443;
const TRAP_HOLE: CardId = 4206964;
const MONSTER_REBORN: CardId = 83764718;
const POLYMERIZATION: CardId = 24094653;
const JINZO: CardId = 77585513;
const HANE_HANE: CardId = 7089711; // Flip: return a monster to the hand
const SOLEMN_WISHES: CardId = 35346968; // Continuous Trap
const GAIA: CardId = 6368038; // Gaia The Fierce Knight 2300/2100, Level 7
const GAIA_DRAGON: CardId = 66889139; // Gaia + Curse of Dragon
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000, Level 4
const FERAL_IMP: CardId = 41392891; // DARK fiend 1300/1400, Level 4

// Ancient Sanctuary.
const END_OF_ANUBIS: CardId = 65403020;
const ZERA: CardId = 66073051;
const MEISEI: CardId = 2468169;
const SHINE_BALL: CardId = 39552864;
const SATURN: CardId = 91345518;
const MERCURY: CardId = 38730226;
const VENUS: CardId = 64734921;
const MARS: CardId = 91123920;
const UNHAPPY_GIRL: CardId = 27618634;
const BONE_TOWER: CardId = 63012333;
const KICK_MAN: CardId = 90407382;
const VAMPIRE_LADY: CardId = 26495087;
const AZTECS: CardId = 31812496;
const ROCKET_JUMPER: CardId = 53890795;
const AVATAR_POT: CardId = 99284890;
const JUJITSU: CardId = 25773409;
const GEAR_GOLEM: CardId = 30190809;
const KA2: CardId = 52768103;
const NEEDLE_BURROWER: CardId = 98162242;
const SONIC_JAMMER: CardId = 84550200;
const BLOWBACK: CardId = 25551951;
const ZABORG: CardId = 51945556;
const ATOMIC_FIREFLY: CardId = 87340664;
const MERMAID_KNIGHT: CardId = 24435369;
const PIRANHA: CardId = 50823978;
const NEEDLES: CardId = 83228073;
const DISC_FIGHTER: CardId = 19612721;
const ARCANE_ARCHER: CardId = 55001420;
const YAE: CardId = 82005435;
const GOBLIN_KING: CardId = 18590133;
const SOLAR_FLARE: CardId = 45985838;
const PIKERU: CardId = 81383947;
const ZERATO: CardId = 18378582;
const OPTI: CardId = 44762290;
const MYSTIK_WOK: CardId = 80161395;
const ENEMY_CONTROLLER: CardId = 98045062;
const BURST_STREAM: CardId = 17655904;
const MONSTER_GATE: CardId = 43040603;
const AMPLIFIER: CardId = 303660;
const WEAPON_CHANGE: CardId = 10035717;
const SANCTUARY: CardId = 56433456;
const EARTHQUAKE: CardId = 82828051;
const TALISMAN_TRAP: CardId = 19312169;
const GOBLIN_THIEF: CardId = 45311864;
const BACKFIRE: CardId = 82705573;
const MICRO_RAY: CardId = 18190572;
const LIGHT_OF_JUDGMENT: CardId = 44595286;
const TALISMAN_SPELL: CardId = 71983925;
const WALL_OF_LIGHT: CardId = 17078030;
const SOLAR_RAY: CardId = 44472639;
const NINJITSU: CardId = 70861343;
const BECKONING_LIGHT: CardId = 16255442;
const DRAINING_SHIELD: CardId = 43250041;
const ARMOR_BREAK: CardId = 79649195;
const MOKEY_MOKEY: CardId = 27288416; // LIGHT fairy 300/100, Level 1, Normal
const KOZAKY: CardId = 99171160; // DARK fiend 400/400, Level 1, Normal
const FIEND_SCORPION: CardId = 26566878; // EARTH insect 900/200, Level 2, Normal
const PHARAOHS_SERVANT: CardId = 52550973; // DARK zombie 900/0, Level 2, Normal
const PHARAONIC_PROTECTOR: CardId = 89959682; // EARTH zombie 900/0, Level 2, Normal
const SPIRIT_OF_PHARAOH: CardId = 25343280;
const THEBAN: CardId = 51838385;
const ASWAN: CardId = 88236094;
const PROTECTOR: CardId = 24221739;
const NUBIAN: CardId = 51616747;
const LEGACY_HUNTER: CardId = 87010442;
const DESERTAPIR: CardId = 13409151;
const SAND_GAMBLER: CardId = 50593156;
const LACOODA: CardId = 86988864;
const GHOST_KNIGHT: CardId = 13386503;
const ABSORBING_KID: CardId = 49771608;
const ELEPHANT_BLESSING: CardId = 85166216;
const ELEPHANT_DISASTER: CardId = 12160911;
const SPIRIT_CALLER: CardId = 48659020;
const EMISSARY_AFTERLIFE: CardId = 75043725;
const GRAVE_PROTECTOR: CardId = 11448373;
const DOUBLE_COSTON: CardId = 44436472;
const REGENERATING_MUMMY: CardId = 70821187;
const NIGHT_ASSAILANT: CardId = 16226786;
const MAN_THRO_TRO: CardId = 43714890;
const KING_OF_SWAMP: CardId = 79109599;
const EMISSARY_OASIS: CardId = 6103294;
const SPECIAL_HURRICANE: CardId = 42598242;
const ORDER_TO_CHARGE: CardId = 78986941;
const SOUL_EATER: CardId = 5371656;
const DUST_BARRIER: CardId = 31476755;
const SOUL_REVERSAL: CardId = 78864369;
const SPELL_ECONOMICS: CardId = 4259068;
const BLESSINGS_NILE: CardId = 30653113;
const SEVEN: CardId = 67048711;
const LEVEL_LIMIT_B: CardId = 3136426;
const FITTING_ROOM: CardId = 30531525;
const LAW_OF_NORMAL: CardId = 66926224;
const DARK_MAGIC_ATTACK: CardId = 2314238;
const DELTA_ATTACKER: CardId = 39719977;
const THOUSAND_ENERGY: CardId = 5703682;
const TRIANGLE_POWER: CardId = 32298781;
const THIRD_SARCOPHAGUS: CardId = 78697395;
const SECOND_SARCOPHAGUS: CardId = 4081094;
const FIRST_SARCOPHAGUS: CardId = 31076103;
const DORA_OF_FATE: CardId = 67464807;
const JUDGMENT_DESERT: CardId = 4869446;
const HUMAN_WAVE: CardId = 30353551;
const CURSE_OF_ANUBIS: CardId = 66742250;
const DESERT_SUNLIGHT: CardId = 93747864;
const DES_COUNTERBLOW: CardId = 39131963;
const LABYRINTH: CardId = 66526672;
const SOUL_RESURRECTION: CardId = 92924317;
const ORDER_TO_SMASH: CardId = 39019325;
const MAZERA: CardId = 6133894;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// A face-up Spell/Trap (activated before this turn).
fn place_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// A face-up Field Spell.
fn place_field(d: &mut Duel, p: PlayerId, id: CardId) {
    d.players[p].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn grave_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::grave(p, d.players[p].graveyard.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn activate_at(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// The targets offered for activating `source`.
fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Answer the current pick prompt with `targets`.
fn pick(d: &mut Duel, targets: Vec<CardRef>) {
    match d.prompt().kind {
        PromptKind::ChooseTargets { source } => {
            d.apply(Action::Activate { source, targets }).unwrap();
        }
        PromptKind::Pick { .. } => {
            for card in targets {
                d.apply(Action::Pick { card }).unwrap();
            }
        }
        _ => panic!("not choosing: {:?}", d.prompt()),
    }
}

/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) {
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "not picking: {:?}", d.prompt().kind);
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap();
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) {
    assert!(declaring(d), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap();
}

/// Pass every window (but not a pick or declaration) until something else
/// is asked.
fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || declaring(d) || d.prompt().kind == PromptKind::Idle {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
}

/// Play on (passing every window and pick, ending every turn) until `stop`
/// holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) {
    for _ in 0..500 {
        if stop(d) {
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        d.apply(a).unwrap();
    }
    panic!("never got there");
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 1's Main Phase 1 of turn 2.
fn to_opponent_main(d: &mut Duel) {
    play_until(d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
}

/// Player 1's Battle Phase on turn 2, ready to attack.
fn to_opponent_battle(d: &mut Duel) {
    play_until(d, |d| d.turn == 2 && d.phase == Phase::Battle && idle(d));
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

fn can_attack_directly(d: &Duel, zone: usize) -> bool {
    d.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::Attack { attacker, target: AttackTarget::Direct } if *attacker == zone))
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn summon(d: &mut Duel, id: CardId, tributes: Vec<usize>) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

fn pos(d: &Duel, r: CardRef) -> Position {
    d.players[r.player].monsters[r.idx].as_ref().unwrap().position
}

/// Pass windows until player `p` may answer with the card at `r`.
fn until_can_activate(d: &mut Duel, r: CardRef) {
    for _ in 0..50 {
        if has_activation(d, r) {
            return;
        }
        assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "no window for {r:?}: {:?}", d.prompt().kind);
        d.apply(Action::Pass).unwrap();
    }
    panic!("never offered {r:?}");
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);

#[test]
fn every_ancient_sanctuary_effect_card_has_effects() {
    let db = db();
    let ast = db.set("AST").expect("AST is in the database");
    assert_eq!(ast.cards.len(), 112);
    for (id, _) in &ast.cards {
        let c = db.get(*id).unwrap();
        let plain = c.kind == CardKind::Monster && !c.subtypes.contains(&Subtype::Effect);
        assert!(plain || !c.effects.is_empty(), "{} has no effects", c.name);
    }
}

// ------------------------------------------------------- the Agents

#[test]
fn saturn_burns_the_lp_difference_with_the_sanctuary() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SATURN, Position::FaceUpAttack);
    place_field(&mut d, 0, SANCTUARY);
    d.players[1].lp = 6000;
    assert!(has_activation(&d, M0(0)));
    activate_at(&mut d, M0(0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 4000, "8000 - 6000 = 2000 damage");
    assert!(d.players[0].graveyard.contains(&SATURN), "tributed itself");
    // No Battle Phase this turn.
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);

    // Not without more LP, nor without the Sanctuary.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SATURN, Position::FaceUpAttack);
    place_field(&mut d, 0, SANCTUARY);
    assert!(!has_activation(&d, M0(0)), "equal LP");
    d.players[1].lp = 6000;
    d.players[0].field_zone = None;
    assert!(!has_activation(&d, M0(0)), "no Sanctuary");
}

#[test]
fn mercury_draws_in_the_next_standby_with_an_empty_hand() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MERCURY, Position::FaceUpAttack);
    to_opponent_main(&mut d);
    d.players[0].hand.clear();
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    assert_eq!(d.players[0].hand.len(), 2, "the normal draw and Mercury's");

    // Not with a card in hand at the End Phase.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MERCURY, Position::FaceUpAttack);
    to_opponent_main(&mut d);
    d.players[0].hand = vec![POT];
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    assert_eq!(d.players[0].hand.len(), 2, "Pot and the normal draw");
}

#[test]
fn venus_pays_500_for_a_shine_ball() {
    let mut d = duel(&[SHINE_BALL]);
    d.players[0].deck.push(SHINE_BALL);
    place(&mut d, 0, 0, VENUS, Position::FaceUpAttack);
    activate_at(&mut d, M0(0), vec![]);
    settle(&mut d);
    if choosing(&d) {
        pick_card(&mut d, SHINE_BALL);
        settle(&mut d);
    }
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == SHINE_BALL).count(), 1);
    // Again, from the other place.
    activate_at(&mut d, M0(0), vec![]);
    settle(&mut d);
    if choosing(&d) {
        pick_card(&mut d, SHINE_BALL);
        settle(&mut d);
    }
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == SHINE_BALL).count(), 2);
}

#[test]
fn mars_gains_the_lp_difference_and_ignores_spells() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MARS, Position::FaceUpAttack);
    d.players[1].lp = 5000;
    assert_eq!(d.atk(M0(0)), 0, "no Sanctuary");
    place_field(&mut d, 0, SANCTUARY);
    assert_eq!(d.atk(M0(0)), 3000);
    assert_eq!(d.def(M0(0)), 3000);
    d.players[1].lp = 9000;
    assert_eq!(d.atk(M0(0)), 0, "only while ahead");
    // Unaffected by Spells: Dark Hole leaves it.
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, MARS, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![MARS]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn sanctuary_stops_battle_damage_with_fairies() {
    let mut d = duel(&[]);
    place_field(&mut d, 0, SANCTUARY);
    place(&mut d, 0, 0, MOKEY_MOKEY, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000, "Fairy's controller takes no battle damage");
    assert!(monsters(&d, 0).is_empty(), "it is still destroyed");

    // Non-fairies take damage as usual.
    let mut d = duel(&[]);
    place_field(&mut d, 0, SANCTUARY);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7800);
}

#[test]
fn zerato_is_summoned_from_zera_and_wipes_the_opponent() {
    let mut d = duel(&[ZERATO, SHINE_BALL]);
    place(&mut d, 0, 0, ZERA, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let zerato = hand_ref(&d, 0, ZERATO);
    assert!(!has_activation(&d, zerato), "needs the Sanctuary");
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
    place_field(&mut d, 0, SANCTUARY);
    activate_at(&mut d, zerato, vec![M0(0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![ZERATO]);
    let z = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.is_some()).unwrap());
    let ball = hand_ref(&d, 0, SHINE_BALL);
    activate_at(&mut d, z, vec![ball]);
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[0].graveyard.contains(&SHINE_BALL));
}

#[test]
fn light_of_judgment_sends_a_card_from_the_hand_or_field() {
    let mut d = duel(&[SHINE_BALL]);
    place_field(&mut d, 0, SANCTUARY);
    set_card(&mut d, 0, 0, LIGHT_OF_JUDGMENT);
    d.players[1].hand = vec![POT, CELTIC];
    let src = CardRef::spell_trap(0, 0);
    let ball = hand_ref(&d, 0, SHINE_BALL);
    activate_at(&mut d, src, vec![ball]);
    settle(&mut d);
    declare(&mut d, "Look at their hand and send 1 card to the GY");
    settle(&mut d);
    pick_card(&mut d, POT);
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![CELTIC]);
    assert!(d.players[1].graveyard.contains(&POT));

    let mut d = duel(&[SHINE_BALL]);
    place_field(&mut d, 0, SANCTUARY);
    set_card(&mut d, 0, 0, LIGHT_OF_JUDGMENT);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let ball = hand_ref(&d, 0, SHINE_BALL);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![ball]);
    settle(&mut d);
    declare(&mut d, "Send 1 card they control to the GY");
    settle(&mut d);
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));

    // Not without the Sanctuary.
    let mut d = duel(&[SHINE_BALL]);
    set_card(&mut d, 0, 0, LIGHT_OF_JUDGMENT);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn spirit_of_the_pharaoh_revives_zombies_after_its_summon() {
    let mut d = duel(&[SPIRIT_OF_PHARAOH]);
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::NormalSummon { .. })), "Special Summon only");
    d.players[0].graveyard = vec![PHARAOHS_SERVANT, PHARAONIC_PROTECTOR, CELTIC];
    // Properly summoned by The First Sarcophagus.
    place_st(&mut d, 0, 0, FIRST_SARCOPHAGUS);
    place_st(&mut d, 0, 1, SECOND_SARCOPHAGUS);
    place_st(&mut d, 0, 2, THIRD_SARCOPHAGUS);
    to_opponent_main(&mut d);
    play_until(&mut d, |d| choosing(d) || d.turn == 3);
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        pick_card(&mut d, SPIRIT_OF_PHARAOH);
    }
    play_until(&mut d, |d| choosing(d) || d.turn == 3);
    assert!(monsters(&d, 0).contains(&SPIRIT_OF_PHARAOH));
    assert!(choosing(&d), "its optional effect");
    let opts: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    assert!(opts.iter().all(|t| t.iter().all(|r| d.card_at(*r) != Some(CELTIC))), "only Zombies");
    pick(&mut d, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    settle(&mut d);
    let mine = monsters(&d, 0);
    assert!(mine.contains(&PHARAOHS_SERVANT) && mine.contains(&PHARAONIC_PROTECTOR));
}

#[test]
fn the_sarcophagi_are_placed_in_order() {
    let mut d = duel(&[SECOND_SARCOPHAGUS, THIRD_SARCOPHAGUS]);
    let second = hand_ref(&d, 0, SECOND_SARCOPHAGUS);
    assert!(!has_activation(&d, second), "placed only by The First Sarcophagus");
    set_card(&mut d, 0, 0, FIRST_SARCOPHAGUS);
    d.players[0].deck.push(SPIRIT_OF_PHARAOH);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    // End of the opponent's turn: The Second Sarcophagus.
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    let sts: Vec<CardId> = d.players[0].spell_traps.iter().flatten().map(|c| c.card).collect();
    assert!(sts.contains(&SECOND_SARCOPHAGUS) && !sts.contains(&THIRD_SARCOPHAGUS), "{sts:?}");
    // The next: The Third, then all three go and the Spirit comes.
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Main1 && idle(d));
    assert!(monsters(&d, 0).contains(&SPIRIT_OF_PHARAOH));
    assert!(d.players[0].graveyard.contains(&THIRD_SARCOPHAGUS));
    assert!(d.players[0].spell_traps.iter().all(Option::is_none), "all three sent to the GY");
}

#[test]
fn end_of_anubis_negates_graveyard_effects() {
    // Monster Reborn targets a card in the GY: negated.
    let mut d = duel(&[MONSTER_REBORN]);
    place(&mut d, 1, 0, END_OF_ANUBIS, Position::FaceUpAttack);
    d.players[0].graveyard = vec![BEWD];
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(d.players[0].graveyard.contains(&BEWD));

    // Without it, Monster Reborn works.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BEWD];
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
}

const AXE: CardId = 40619825; // equip +1000
const RAIGEKI: CardId = 12580477;
const MST: CardId = 5318639;
const CARD_DESTRUCTION: CardId = 72892473;
const GREEN_PHANTOM: CardId = 22910685; // plant 500/1600, Level 3, Normal

fn spell_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().map(|c| c.card).collect()
}

/// Every coin result of the events.
fn coins(ev: &[Event]) -> Vec<bool> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Apply an action and pass on, gathering the events.
fn apply_all(d: &mut Duel, a: Action) -> Vec<Event> {
    let mut ev = d.apply(a).unwrap();
    for _ in 0..100 {
        if choosing(d) || declaring(d) || idle(d) {
            break;
        }
        ev.extend(d.apply(Action::Pass).unwrap());
    }
    ev
}

// ------------------------------------------------------------ monsters

#[test]
fn unhappy_girl_survives_battle_and_pins_the_attacker() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, UNHAPPY_GIRL, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![UNHAPPY_GIRL], "not destroyed by battle in Attack Position");
    assert_eq!(d.players[1].lp, 7000, "its controller still takes damage");
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Battle && idle(d));
    assert!(!can_attack(&d, 0), "Celtic can't attack while she stays");
    d.players[1].monsters[0] = None;
    assert!(can_attack(&d, 0));
}

#[test]
fn bone_tower_mills_two_when_a_zombie_is_special_summoned() {
    let mut d = duel(&[MONSTER_REBORN]);
    place(&mut d, 0, 0, BONE_TOWER, Position::FaceUpAttack);
    d.players[0].graveyard = vec![PHARAOHS_SERVANT];
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].graveyard.len(), 2, "the top 2 cards of their Deck");
    // Another Zombie face-up: Bone Tower can't be attacked.
    d.players[1].monsters[0] = Some(FieldCard::new(BEWD, Position::FaceUpAttack, 0));
    to_opponent_battle(&mut d);
    let targets: Vec<AttackTarget> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { target, .. } => Some(target),
            _ => None,
        })
        .collect();
    assert!(!targets.contains(&AttackTarget::Monster(0)), "{targets:?}");
    assert!(!targets.is_empty());

    // A non-Zombie: nothing.
    let mut d = duel(&[MONSTER_REBORN]);
    place(&mut d, 0, 0, BONE_TOWER, Position::FaceUpAttack);
    d.players[0].graveyard = vec![CELTIC];
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.is_empty());
}

#[test]
fn kick_man_equips_an_equip_spell_from_the_grave() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![KICK_MAN, AXE];
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(choosing(&d), "its optional effect");
    let axe = grave_ref(&d, 0, AXE);
    pick(&mut d, vec![axe]);
    settle(&mut d);
    let k = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.is_some()).unwrap());
    assert_eq!(d.atk(k), 2300);
    assert!(spell_traps(&d, 0).contains(&AXE));
}

#[test]
fn vampire_lady_makes_them_send_a_declared_type_to_the_grave() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, VAMPIRE_LADY, Position::FaceUpAttack);
    d.players[1].deck.push(POT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    declare(&mut d, "Spell");
    settle(&mut d);
    assert_eq!(d.prompt().player, 1, "they choose");
    pick_card(&mut d, POT);
    settle(&mut d);
    assert_eq!(d.players[1].graveyard, vec![POT]);
}

#[test]
fn aztecs_doubles_damage_to_its_attacker() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, AZTECS, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1600);
}

#[test]
fn rocket_jumper_goes_direct_past_defense_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ROCKET_JUMPER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    assert!(can_attack_directly(&d, 0));
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7000);

    let mut d = duel(&[]);
    place(&mut d, 0, 0, ROCKET_JUMPER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    assert!(!can_attack_directly(&d, 0), "not past an Attack Position monster");
}

#[test]
fn avatar_of_the_pot_trades_a_pot_for_three_cards() {
    let mut d = duel(&[POT]);
    place(&mut d, 0, 0, AVATAR_POT, Position::FaceUpAttack);
    let pot = hand_ref(&d, 0, POT);
    activate_at(&mut d, M0(0), vec![pot]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    assert_eq!(d.players[0].graveyard, vec![POT]);

    let d = duel(&[]);
    let mut d = d;
    place(&mut d, 0, 0, AVATAR_POT, Position::FaceUpAttack);
    assert!(!has_activation(&d, M0(0)), "needs a Pot of Greed");
}

#[test]
fn jujitsu_master_returns_its_attacker_to_the_deck_top() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, JUJITSU, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].deck.last(), Some(&CELTIC));

    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, JUJITSU, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC], "only in Defense Position");
}

#[test]
fn gear_golem_pays_800_to_attack_directly() {
    let mut d = duel(&[]);
    d.turn = 3;
    place(&mut d, 0, 0, GEAR_GOLEM, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate_at(&mut d, M0(0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    assert!(!has_activation(&d, M0(0)), "once per turn");
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(can_attack_directly(&d, 0));
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
}

#[test]
fn des_scissors_and_needle_burrower_burn_by_level() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KA2, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1500, "Level 3 x 500");

    let mut d = duel(&[]);
    place(&mut d, 0, 0, NEEDLE_BURROWER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2000, "Level 4 x 500");
}

#[test]
fn sonic_jammer_stops_spells_until_the_end_of_the_next_turn() {
    let mut d = duel(&[POT]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SONIC_JAMMER, Position::FaceDownDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert_eq!(d.phase, Phase::Main2);
    assert!(!has_activation(&d, hand_ref(&d, 0, POT)), "no Spells");
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Main1 && idle(d));
    let pot = hand_ref(&d, 0, POT);
    assert!(has_activation(&d, pot), "until the end of the next turn");
}

#[test]
fn blowback_dragon_destroys_on_two_heads() {
    for _ in 0..6 {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, BLOWBACK, Position::FaceUpAttack);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        let ev = apply_all(&mut d, Action::Activate { source: M0(0), targets: vec![M1(0)] });
        let c = coins(&ev);
        assert_eq!(c.len(), 3);
        let heads = c.iter().filter(|&&h| h).count();
        assert_eq!(monsters(&d, 1).is_empty(), heads >= 2, "{c:?}");
        assert!(!has_activation(&d, M0(0)), "once per turn");
    }
}

#[test]
fn zaborg_destroys_a_monster_when_tribute_summoned() {
    let mut d = duel(&[ZABORG]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    summon(&mut d, ZABORG, vec![0]);
    settle(&mut d);
    assert!(choosing(&d));
    pick(&mut d, vec![M1(0)]);
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());

    // Special Summoned: no effect.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![ZABORG];
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(!choosing(&d));
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn atomic_firefly_burns_its_destroyer() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, ATOMIC_FIREFLY, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 8000 - 1300);
}

#[test]
fn mermaid_knight_attacks_twice_with_umi() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MERMAID_KNIGHT, Position::FaceUpAttack);
    place_field(&mut d, 0, UMI);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert!(can_attack(&d, 0), "a second attack");

    let mut d = duel(&[]);
    place(&mut d, 0, 0, MERMAID_KNIGHT, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert!(!can_attack(&d, 0), "only with Umi");
}

#[test]
fn piranha_army_doubles_direct_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PIRANHA, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1600);
    // Not when attacking a monster.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PIRANHA, Position::FaceUpAttack);
    place(&mut d, 1, 0, KOZAKY, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 400);
}

#[test]
fn two_thousand_needles_destroys_weaker_attackers() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, NEEDLES, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());

    let mut d = duel(&[]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, NEEDLES, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD], "stronger attackers are safe");
}

#[test]
fn disc_fighter_destroys_big_defenders_before_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DISC_FIGHTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[0].lp, 8000, "no damage calculation");
    assert_eq!(monsters(&d, 0), vec![DISC_FIGHTER]);

    let mut d = duel(&[]);
    place(&mut d, 0, 0, DISC_FIGHTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC], "DEF under 2000");
    assert_eq!(d.players[0].lp, 7800);
}

#[test]
fn arcane_archer_tributes_a_plant_to_destroy_a_spell() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ARCANE_ARCHER, Position::FaceUpAttack);
    place(&mut d, 0, 1, GREEN_PHANTOM, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    // Can't be attacked while another Plant is face-up.
    let mut e = d.clone();
    place(&mut e, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut e);
    assert!(!e.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
    activate_at(&mut d, M0(0), vec![M0(1), CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert_eq!(monsters(&d, 0), vec![ARCANE_ARCHER]);
}

#[test]
fn lady_ninja_yae_returns_their_spells_and_traps() {
    let mut d = duel(&[SONIC_JAMMER]);
    place(&mut d, 0, 0, YAE, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    place_st(&mut d, 1, 1, SOLEMN_WISHES);
    let jammer = hand_ref(&d, 0, SONIC_JAMMER);
    activate_at(&mut d, M0(0), vec![jammer]);
    settle(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert!(d.players[1].hand.contains(&TRAP_HOLE) && d.players[1].hand.contains(&SOLEMN_WISHES));
}

#[test]
fn goblin_king_grows_with_other_fiends() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GOBLIN_KING, Position::FaceUpAttack);
    assert_eq!(d.atk(M0(0)), 0);
    place(&mut d, 0, 1, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 1, 0, FERAL_IMP, Position::FaceUpAttack);
    assert_eq!(d.atk(M0(0)), 2000);
    assert_eq!(d.def(M0(0)), 2000);
    to_opponent_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }), "Kozaky guards it");
}

#[test]
fn solar_flare_dragon_burns_500_in_its_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SOLAR_FLARE, Position::FaceUpAttack);
    to_opponent_main(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    play_until(&mut d, |d| d.turn == 3);
    assert_eq!(d.players[1].lp, 7500, "only in its controller's End Phase");
}

#[test]
fn pikeru_gains_400_per_monster_each_standby() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PIKERU, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    assert_eq!(d.players[0].lp, 8800);
}

// ---------------------------------------------------------------- spells

#[test]
fn opti_camouflage_armor_lets_a_level_1_attack_directly() {
    let mut d = duel(&[OPTI]);
    d.turn = 3;
    place(&mut d, 0, 0, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let src = hand_ref(&d, 0, OPTI);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "Level 1 only");
    activate(&mut d, OPTI, vec![M0(0)]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(can_attack_directly(&d, 0));
    assert!(!can_attack_directly(&d, 1));
}

#[test]
fn mystik_wok_gains_the_tributes_atk_or_def() {
    let mut d = duel(&[MYSTIK_WOK]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    activate(&mut d, MYSTIK_WOK, vec![M0(0)]);
    settle(&mut d);
    declare(&mut d, "Gain its DEF");
    settle(&mut d);
    assert_eq!(d.players[0].lp, 10000);

    let mut d = duel(&[MYSTIK_WOK]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    activate(&mut d, MYSTIK_WOK, vec![M0(0)]);
    settle(&mut d);
    declare(&mut d, "Gain its ATK");
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8800);
}

#[test]
fn enemy_controller_changes_position_or_takes_control() {
    let mut d = duel(&[ENEMY_CONTROLLER]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, ENEMY_CONTROLLER, vec![M1(0)]);
    settle(&mut d);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpDefense);

    let mut d = duel(&[ENEMY_CONTROLLER]);
    place(&mut d, 0, 0, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, ENEMY_CONTROLLER, vec![M0(0), M1(0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(monsters(&d, 1), vec![BEWD], "back at the end of the turn");
}

#[test]
fn burst_stream_destroys_their_monsters_but_bewd_cant_attack() {
    let mut d = duel(&[BURST_STREAM]);
    d.turn = 3;
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpDefense);
    activate(&mut d, BURST_STREAM, vec![]);
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(!can_attack(&d, 0));

    let d = duel(&[BURST_STREAM]);
    assert!(!has_activation(&d, hand_ref(&d, 0, BURST_STREAM)), "needs Blue-Eyes");
}

#[test]
fn monster_gate_summons_the_first_normal_summonable_monster() {
    let mut d = duel(&[MONSTER_GATE]);
    place(&mut d, 0, 0, KOZAKY, Position::FaceUpAttack);
    d.players[0].deck.extend([CELTIC, POT, DARK_HOLE]);
    activate(&mut d, MONSTER_GATE, vec![M0(0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(d.players[0].graveyard.contains(&POT) && d.players[0].graveyard.contains(&DARK_HOLE));
    assert!(d.players[0].graveyard.contains(&KOZAKY));
}

#[test]
fn amplifier_lets_jinzo_controller_use_traps() {
    let mut d = duel(&[AMPLIFIER]);
    place(&mut d, 0, 0, JINZO, Position::FaceUpAttack);
    set_card(&mut d, 0, 1, DRAINING_SHIELD);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    activate(&mut d, AMPLIFIER, vec![M0(0)]);
    settle(&mut d);
    // The opponent's Traps are still stopped; ours are not.
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(0) }).unwrap();
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    activate_at(&mut d, CardRef::spell_trap(0, 1), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 9400, "Draining Shield worked");
    // Amplifier gone: Jinzo is destroyed.
    let mut d = duel(&[AMPLIFIER, MST]);
    place(&mut d, 0, 0, JINZO, Position::FaceUpAttack);
    activate(&mut d, AMPLIFIER, vec![M0(0)]);
    settle(&mut d);
    let amp = CardRef::spell_trap(0, d.players[0].spell_traps.iter().position(|c| c.is_some()).unwrap());
    activate(&mut d, MST, vec![amp]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty(), "Jinzo goes with it");
}

#[test]
fn weapon_change_swaps_atk_and_def_for_700() {
    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, WEAPON_CHANGE);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    to_opponent_main(&mut d);
    play_until(&mut d, |d| d.turn == 3 && (choosing(d) || d.phase == Phase::Main1));
    assert!(choosing(&d), "its Standby Phase effect");
    pick(&mut d, vec![M0(1)]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7300);
    assert_eq!((d.atk(M0(1)), d.def(M0(1))), (1200, 1400));
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Draw);
    assert_eq!((d.atk(M0(1)), d.def(M0(1))), (1400, 1200), "until the end of the opponent's next turn");
}

#[test]
fn earthquake_puts_attack_position_monsters_in_defense() {
    let mut d = duel(&[EARTHQUAKE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, EARTHQUAKE, vec![]);
    settle(&mut d);
    assert_eq!(pos(&d, M0(0)), Position::FaceUpDefense);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpDefense);
}

#[test]
fn talismans_seal_traps_or_spells_with_meisei() {
    let mut d = duel(&[TALISMAN_TRAP]);
    assert!(!has_activation(&d, hand_ref(&d, 0, TALISMAN_TRAP)), "needs Sealmaster Meisei");
    place(&mut d, 0, 0, MEISEI, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    activate(&mut d, TALISMAN_TRAP, vec![]);
    settle(&mut d);
    d.players[0].hand = vec![CELTIC];
    summon(&mut d, CELTIC, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)), "Traps can't be activated");

    let mut d = duel(&[POT]);
    place(&mut d, 1, 0, MEISEI, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TALISMAN_SPELL);
    to_opponent_main(&mut d);
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    assert!(!has_activation(&d, hand_ref(&d, 0, POT)), "Spells can't be activated");
    // Meisei leaves: the Talisman is destroyed.
    d.players[0].hand.push(RAIGEKI);
    place(&mut d, 1, 0, MEISEI, Position::FaceUpAttack);
    d.players[1].spell_traps[0] = None;
    let raigeki = hand_ref(&d, 0, RAIGEKI);
    place_st(&mut d, 1, 0, TALISMAN_SPELL);
    assert!(!has_activation(&d, raigeki));
    let mut d = duel(&[RAIGEKI, POT]);
    place(&mut d, 1, 0, MEISEI, Position::FaceUpAttack);
    place_st(&mut d, 1, 1, TALISMAN_TRAP);
    activate(&mut d, RAIGEKI, vec![]);
    settle(&mut d);
    assert!(spell_traps(&d, 1).is_empty(), "Talisman of Trap Sealing goes with Meisei");
}

#[test]
fn goblin_thief_steals_500() {
    let mut d = duel(&[GOBLIN_THIEF]);
    activate(&mut d, GOBLIN_THIEF, vec![]);
    settle(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (8500, 7500));
}

#[test]
fn sanctuary_stops_battle_damage_with_fairies_both_ways() {
    let mut d = duel(&[]);
    place_field(&mut d, 1, SANCTUARY);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, MOKEY_MOKEY, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}

// ----------------------------------------------------------------- traps

#[test]
fn backfire_burns_when_a_fire_monster_is_destroyed() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, BACKFIRE);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, SOLAR_FLARE, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7500);

    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, BACKFIRE);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000, "only FIRE monsters");
}

#[test]
fn micro_ray_makes_def_zero_for_the_turn() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, MICRO_RAY);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![M1(0)]);
    settle(&mut d);
    assert_eq!(d.def(M1(0)), 0);
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.def(M1(0)), 2000);
}

#[test]
fn wall_of_revealing_light_stops_weaker_attackers() {
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, WALL_OF_LIGHT);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    declare(&mut d, "2000 LP");
    settle(&mut d);
    assert_eq!(d.players[1].lp, 6000);
    assert!(!can_attack(&d, 0), "1400 ATK can't attack");
    assert!(can_attack(&d, 1), "3000 ATK can");
}

#[test]
fn solar_ray_burns_600_per_light_monster() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SOLAR_RAY);
    place(&mut d, 0, 0, MOKEY_MOKEY, Position::FaceUpAttack);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 2, CELTIC, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 6800);
}

#[test]
fn ninjitsu_turns_a_ninja_into_a_beast_that_dies_with_it() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, NINJITSU);
    place(&mut d, 0, 0, YAE, Position::FaceUpAttack);
    d.players[0].deck.extend([HANE_HANE, LACOODA]);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![M0(0)]);
    settle(&mut d);
    // Level 3 + 3: up to Level 6.
    pick_card(&mut d, LACOODA);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![LACOODA]);
    assert_eq!(spell_traps(&d, 0), vec![NINJITSU]);
    d.players[0].hand = vec![MST];
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty(), "destroyed when Ninjitsu leaves");
}

#[test]
fn beckoning_light_trades_the_hand_for_light_monsters() {
    let mut d = duel(&[CELTIC, POT]);
    d.players[0].graveyard = vec![MOKEY_MOKEY, BEWD, MYSTICAL_ELF];
    set_card(&mut d, 0, 0, BECKONING_LIGHT);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    pick_card(&mut d, BEWD);
    pick_card(&mut d, MYSTICAL_ELF);
    settle(&mut d);
    let mut hand = d.players[0].hand.clone();
    hand.sort();
    let mut want = vec![BEWD, MYSTICAL_ELF];
    want.sort();
    assert_eq!(hand, want);

    let mut d = duel(&[CELTIC, POT]);
    d.players[0].graveyard = vec![MOKEY_MOKEY];
    set_card(&mut d, 0, 0, BECKONING_LIGHT);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "needs as many LIGHT monsters as cards in hand");
}

#[test]
fn draining_shield_negates_an_attack_and_gains_its_atk() {
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, DRAINING_SHIELD);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 11000);
}

#[test]
fn armor_break_negates_an_equip_spell() {
    let mut d = duel(&[AXE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, ARMOR_BREAK);
    activate(&mut d, AXE, vec![M0(0)]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.atk(M0(0)), 1400);
    assert!(d.players[0].graveyard.contains(&AXE));
}

// ------------------------------------------------------- more monsters

#[test]
fn theban_nightmare_gains_1500_with_nothing_else() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THEBAN, Position::FaceUpAttack);
    assert_eq!(d.atk(M0(0)), 3000);
    d.players[0].hand = vec![POT];
    assert_eq!(d.atk(M0(0)), 1500, "a card in hand");
    d.players[0].hand.clear();
    set_card(&mut d, 0, 0, TRAP_HOLE);
    assert_eq!(d.atk(M0(0)), 1500, "a Spell/Trap");
}

#[test]
fn aswan_and_nubian_put_a_card_back_on_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ASWAN, Position::FaceUpAttack);
    d.players[0].graveyard = vec![TRAP_HOLE, POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert!(choosing(&d));
    assert_eq!(options(&d, M0(0)), vec![vec![CardRef::grave(0, 0)]], "a Trap only");
    pick(&mut d, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&TRAP_HOLE));

    let mut d = duel(&[]);
    place(&mut d, 0, 0, NUBIAN, Position::FaceUpAttack);
    d.players[0].graveyard = vec![TRAP_HOLE, SPELL_ECONOMICS, POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(options(&d, M0(0)), vec![vec![CardRef::grave(0, 1)]], "a Continuous Spell only");
    pick(&mut d, vec![CardRef::grave(0, 1)]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&SPELL_ECONOMICS));
}

#[test]
fn protector_of_the_sanctuary_stops_extra_draws() {
    let mut d = duel(&[POT]);
    place(&mut d, 1, 0, PROTECTOR, Position::FaceUpAttack);
    activate(&mut d, POT, vec![]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 1, "the normal draw still happens");
}

#[test]
fn legacy_hunter_returns_a_random_card_after_killing_a_set_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LEGACY_HUNTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, KOZAKY, Position::FaceDownDefense);
    d.players[1].hand = vec![POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert!(d.players[1].deck.contains(&POT));

    let mut d = duel(&[]);
    place(&mut d, 0, 0, LEGACY_HUNTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, KOZAKY, Position::FaceUpDefense);
    d.players[1].hand = vec![POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![POT], "only face-down Defense Position monsters");
}

#[test]
fn desertapir_flips_a_monster_face_down() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, DESERTAPIR, Position::FaceDownDefense);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    play_until(&mut d, choosing);
    pick(&mut d, vec![M1(1)]);
    settle(&mut d);
    assert_eq!(pos(&d, M1(1)), Position::FaceDownDefense);
}

#[test]
fn sand_gambler_bets_on_three_coins() {
    for _ in 0..8 {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, SAND_GAMBLER, Position::FaceUpAttack);
        place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        let ev = apply_all(&mut d, Action::Activate { source: M0(0), targets: vec![] });
        let c = coins(&ev);
        let heads = c.iter().filter(|&&h| h).count();
        assert_eq!(c.len(), 3);
        assert_eq!(monsters(&d, 1).is_empty(), heads == 3, "{c:?}");
        assert_eq!(monsters(&d, 0).is_empty(), heads == 0, "{c:?}");
    }
}

#[test]
fn three_hump_lacooda_draws_three() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LACOODA, Position::FaceUpAttack);
    place(&mut d, 0, 1, LACOODA, Position::FaceUpAttack);
    assert!(!has_activation(&d, M0(0)), "needs 3");
    place(&mut d, 0, 2, LACOODA, Position::FaceUpAttack);
    activate_at(&mut d, M0(0), vec![M0(1), M0(2)]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    assert_eq!(monsters(&d, 0), vec![LACOODA]);
}

#[test]
fn ghost_knight_summons_what_it_destroyed() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GHOST_KNIGHT, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(choosing(&d));
    pick(&mut d, vec![CardRef::grave(1, 0)]);
    settle(&mut d);
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == CELTIC).expect("summoned to my side");
    assert_eq!(m.position, Position::FaceUpDefense);
}

#[test]
fn absorbing_kid_gains_300_per_level() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ABSORBING_KID, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8900);
}

#[test]
fn elephant_statues_trigger_when_discarded_by_the_opponent() {
    let mut d = duel(&[CARD_DESTRUCTION, POT]);
    d.players[1].hand = vec![ELEPHANT_BLESSING, ELEPHANT_DISASTER];
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 10000, "Blessing");
    assert_eq!(d.players[0].lp, 6000, "Disaster");

    // Discarded by their own card: nothing.
    let mut d = duel(&[CARD_DESTRUCTION, ELEPHANT_BLESSING]);
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn spirit_caller_revives_a_low_level_normal_monster() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![BEWD, SILVER_FANG];
    place(&mut d, 0, 0, SPIRIT_CALLER, Position::FaceDownDefense);
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert!(choosing(&d));
    let opts = options(&d, M0(0));
    assert_eq!(opts, vec![vec![CardRef::grave(0, 1)]], "Level 3 or lower");
    pick(&mut d, vec![CardRef::grave(0, 1)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![SPIRIT_CALLER, SILVER_FANG]);
}

#[test]
fn emissary_of_the_afterlife_lets_both_players_search() {
    let mut d = duel(&[RAIGEKI]);
    d.players[1].hand.clear();
    place(&mut d, 1, 0, EMISSARY_AFTERLIFE, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    settle(&mut d);
    // Player 1 (its controller) and player 0 each add a Silver Fang.
    assert!(picking_by(&d, 1));
    pick_card(&mut d, SILVER_FANG);
    assert!(picking_by(&d, 0));
    pick_card(&mut d, SILVER_FANG);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
    assert_eq!(d.players[1].hand, vec![SILVER_FANG]);
}

fn picking_by(d: &Duel, p: PlayerId) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. }) && d.prompt().player == p
}

#[test]
fn grave_protector_shuffles_battle_casualties_into_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, GRAVE_PROTECTOR, Position::FaceUpDefense);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, KOZAKY, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert!(d.players[1].graveyard.is_empty());
    assert!(d.players[1].deck.contains(&KOZAKY));
}

#[test]
fn double_coston_counts_as_two_tributes_for_dark_monsters() {
    let mut d = duel(&[SUMMONED_SKULL, DARK_MAGICIAN, BEWD]);
    place(&mut d, 0, 0, DOUBLE_COSTON, Position::FaceUpAttack);
    let dm = d.players[0].hand.iter().position(|&c| c == DARK_MAGICIAN).unwrap();
    let bewd = d.players[0].hand.iter().position(|&c| c == BEWD).unwrap();
    let legal = d.legal_actions();
    assert!(legal.contains(&Action::NormalSummon { hand_idx: dm, tributes: vec![0] }));
    assert!(!legal.contains(&Action::NormalSummon { hand_idx: bewd, tributes: vec![0] }), "DARK only");
    d.apply(Action::NormalSummon { hand_idx: dm, tributes: vec![0] }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![DARK_MAGICIAN]);
}

#[test]
fn regenerating_mummy_returns_when_discarded_by_the_opponent() {
    let mut d = duel(&[CARD_DESTRUCTION, POT]);
    d.players[1].hand = vec![REGENERATING_MUMMY];
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    settle(&mut d);
    assert!(d.players[1].hand.contains(&REGENERATING_MUMMY));
}

#[test]
fn night_assailant_destroys_on_flip_and_recycles_from_the_hand() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, NIGHT_ASSAILANT, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());

    let mut d = duel(&[CARD_DESTRUCTION, NIGHT_ASSAILANT]);
    d.players[0].graveyard = vec![HANE_HANE];
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    settle(&mut d);
    assert!(choosing(&d));
    let hane = grave_ref(&d, 0, HANE_HANE);
    pick(&mut d, vec![hane]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&HANE_HANE));
}

#[test]
fn man_thro_tro_tributes_a_normal_monster_for_800() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_THRO_TRO, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    activate_at(&mut d, M0(0), vec![M0(1)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
}

#[test]
fn king_of_the_swamp_searches_polymerization_and_substitutes() {
    let mut d = duel(&[KING_OF_SWAMP]);
    d.players[0].deck.push(POLYMERIZATION);
    activate_at(&mut d, CardRef::hand(0, 0), vec![]);
    settle(&mut d);
    if choosing(&d) {
        pick_card(&mut d, POLYMERIZATION);
        settle(&mut d);
    }
    assert_eq!(d.players[0].hand, vec![POLYMERIZATION]);
    assert_eq!(d.players[0].graveyard, vec![KING_OF_SWAMP]);

    // Gaia the Dragon Champion from Gaia + King of the Swamp.
    let mut d = duel(&[POLYMERIZATION, GAIA, KING_OF_SWAMP]);
    d.players[0].extra = vec![GAIA_DRAGON];
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    assert!(d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: fusion.clone() }));
    activate_at(&mut d, CardRef::hand(0, 0), fusion);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![GAIA_DRAGON]);
}

#[test]
fn emissary_of_the_oasis_protects_low_level_normal_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, EMISSARY_OASIS, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000, "no damage from the Normal Monster's battle");
}

#[test]
fn mazera_deville_needs_pandemonium() {
    let mut d = duel(&[MAZERA]);
    place(&mut d, 0, 0, ZERA, Position::FaceUpAttack);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "no Pandemonium");
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::NormalSummon { .. })));
    // With Pandemonium (Dark Crisis): Tribute Warrior of Zera, and the
    // opponent discards 3 at random.
    const PANDEMONIUM: CardId = 94585852;
    place_field(&mut d, 0, PANDEMONIUM);
    d.players[1].hand = vec![SILVER_FANG; 4];
    activate_at(&mut d, CardRef::hand(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![MAZERA]);
    assert_eq!(d.players[1].hand.len(), 1, "3 discarded");
}

// ------------------------------------------------------- more spells

#[test]
fn special_hurricane_destroys_special_summoned_monsters() {
    let mut d = duel(&[MONSTER_REBORN, SPECIAL_HURRICANE, POT]);
    d.players[0].graveyard = vec![BEWD];
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    let pot = hand_ref(&d, 0, POT);
    activate(&mut d, SPECIAL_HURRICANE, vec![pot]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![CELTIC], "Normal Summoned monsters stay");
}

#[test]
fn order_to_charge_trades_a_normal_monster_for_theirs() {
    let mut d = duel(&[ORDER_TO_CHARGE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, ORDER_TO_CHARGE, vec![M0(0)]);
    settle(&mut d);
    if choosing(&d) {
        pick_card(&mut d, BEWD);
        settle(&mut d);
    }
    assert!(monsters(&d, 0).is_empty());
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn sword_of_the_soul_eater_feeds_on_normal_monsters() {
    let mut d = duel(&[SOUL_EATER]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 2, MOKEY_MOKEY, Position::FaceUpAttack);
    place(&mut d, 0, 3, KICK_MAN, Position::FaceUpAttack);
    let src = hand_ref(&d, 0, SOUL_EATER);
    let opts = options(&d, src);
    assert!(opts.contains(&vec![M0(0)]) && !opts.contains(&vec![M0(1)]), "Level 3 or lower Normal");
    activate(&mut d, SOUL_EATER, vec![M0(0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, KICK_MAN]);
    assert_eq!(d.atk(M0(0)), 1200 + 2000);
}

#[test]
fn dust_barrier_shields_normal_monsters_from_their_spells() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, DUST_BARRIER);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, ZABORG, Position::FaceUpAttack);
    d.players[0].hand = vec![RAIGEKI];
    activate(&mut d, RAIGEKI, vec![]);
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}

#[test]
fn soul_reversal_puts_a_flip_monster_on_top() {
    let mut d = duel(&[SOUL_REVERSAL]);
    d.players[0].graveyard = vec![CELTIC, HANE_HANE];
    let src = hand_ref(&d, 0, SOUL_REVERSAL);
    assert_eq!(options(&d, src), vec![vec![CardRef::grave(0, 1)]]);
    activate(&mut d, SOUL_REVERSAL, vec![CardRef::grave(0, 1)]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&HANE_HANE));
}

#[test]
fn spell_economics_waives_spell_lp_costs() {
    let mut d = duel(&[FITTING_ROOM]);
    place_st(&mut d, 0, 0, SPELL_ECONOMICS);
    activate(&mut d, FITTING_ROOM, vec![]);
    settle(&mut d);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn blessings_of_the_nile_gains_1000_when_discarded_by_the_opponent() {
    let mut d = duel(&[CARD_DESTRUCTION, POT]);
    place_st(&mut d, 1, 0, BLESSINGS_NILE);
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn seven_draws_three_with_three_and_heals_when_it_goes() {
    let mut d = duel(&[SEVEN]);
    place_st(&mut d, 0, 0, SEVEN);
    place_st(&mut d, 0, 1, SEVEN);
    activate(&mut d, SEVEN, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    assert!(spell_traps(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 8000 + 3 * 700);

    let mut d = duel(&[MST]);
    place_st(&mut d, 1, 0, SEVEN);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8700);
}

#[test]
fn level_limit_b_keeps_level_4_and_up_in_defense() {
    let mut d = duel(&[LEVEL_LIMIT_B]);
    place(&mut d, 0, 0, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, LEVEL_LIMIT_B, vec![]);
    settle(&mut d);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpDefense);
    assert_eq!(pos(&d, M0(0)), Position::FaceUpAttack);
}

#[test]
fn enchanting_fitting_room_summons_normals_from_the_top_four() {
    let mut d = duel(&[FITTING_ROOM]);
    d.players[0].deck.extend([POT, MOKEY_MOKEY, BEWD, KOZAKY]);
    activate(&mut d, FITTING_ROOM, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 7200);
    let mine = monsters(&d, 0);
    assert!(mine.contains(&MOKEY_MOKEY) && mine.contains(&KOZAKY) && !mine.contains(&BEWD), "{mine:?}");
}

#[test]
fn law_of_the_normal_leaves_only_low_level_normals() {
    let mut d = duel(&[LAW_OF_NORMAL, POT]);
    for z in 0..5 {
        place(&mut d, 0, z, MOKEY_MOKEY, Position::FaceUpAttack);
    }
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, KOZAKY, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    activate(&mut d, LAW_OF_NORMAL, vec![]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty() && d.players[1].hand.is_empty());
    assert_eq!(monsters(&d, 0).len(), 5);
    assert!(monsters(&d, 1).is_empty());
    assert!(spell_traps(&d, 1).is_empty());

    let d = duel(&[LAW_OF_NORMAL, POT]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "needs 5 Level 2 or lower Normals");
}

#[test]
fn dark_magic_attack_clears_their_spells_and_traps() {
    let mut d = duel(&[DARK_MAGIC_ATTACK]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    place(&mut d, 0, 0, DARK_MAGICIAN, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    place_st(&mut d, 1, 1, SOLEMN_WISHES);
    activate(&mut d, DARK_MAGIC_ATTACK, vec![]);
    settle(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
}

#[test]
fn delta_attacker_lets_three_namesakes_attack_directly() {
    let mut d = duel(&[DELTA_ATTACKER]);
    d.turn = 3;
    for z in 0..3 {
        place(&mut d, 0, z, KOZAKY, Position::FaceUpAttack);
    }
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, DELTA_ATTACKER, vec![]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(can_attack_directly(&d, 0) && can_attack_directly(&d, 2));

    let mut d = duel(&[DELTA_ATTACKER]);
    place(&mut d, 0, 0, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 0, 1, KOZAKY, Position::FaceUpAttack);
    place(&mut d, 0, 2, MOKEY_MOKEY, Position::FaceUpAttack);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn thousand_energy_and_triangle_power_boost_then_destroy() {
    let mut d = duel(&[THOUSAND_ENERGY]);
    place(&mut d, 0, 0, FIEND_SCORPION, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    activate(&mut d, THOUSAND_ENERGY, vec![]);
    settle(&mut d);
    assert_eq!(d.atk(M0(0)), 1900);
    assert_eq!(d.atk(M0(1)), 1400, "Level 2 only");
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);

    let mut d = duel(&[TRIANGLE_POWER]);
    place(&mut d, 0, 0, MOKEY_MOKEY, Position::FaceUpAttack);
    activate(&mut d, TRIANGLE_POWER, vec![]);
    settle(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2300, 2100));
    play_until(&mut d, |d| d.turn == 2);
    assert!(monsters(&d, 0).is_empty());
}

// ------------------------------------------------------- more traps

#[test]
fn dora_of_fate_burns_when_a_level_lower_monster_is_summoned() {
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, DORA_OF_FATE);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![M0(0)]);
    settle(&mut d);
    // Their next turn: a Level 3 monster Normal Summoned.
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1 && idle(d));
    d.players[1].hand.push(SILVER_FANG);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 2000, "the selected monster's Level x 500");
}

#[test]
fn judgment_of_the_desert_locks_flipped_monsters() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUDGMENT_DESERT);
    place(&mut d, 1, 0, CELTIC, Position::FaceDownDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    to_opponent_main(&mut d);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1 && idle(d));
    let changes: Vec<Action> =
        d.legal_actions().into_iter().filter(|a| matches!(a, Action::ChangePosition { .. })).collect();
    assert_eq!(changes, vec![Action::ChangePosition { zone: 1 }], "only the one not flipped");
}

#[test]
fn human_wave_tactics_replaces_fallen_normals() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, HUMAN_WAVE);
    place(&mut d, 0, 0, FIEND_SCORPION, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.players[0].deck.push(KOZAKY);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    play_until(&mut d, |d| choosing(d) || d.turn == 4);
    pick_card(&mut d, KOZAKY);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![KOZAKY]);
}

#[test]
fn curse_of_anubis_puts_effect_monsters_in_defense_with_zero_def() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, CURSE_OF_ANUBIS);
    place(&mut d, 1, 0, ZABORG, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpDefense);
    assert_eq!(d.def(M1(0)), 0);
    assert_eq!(pos(&d, M1(1)), Position::FaceUpAttack, "Effect Monsters only");
}

#[test]
fn desert_sunlight_puts_your_monsters_in_face_up_defense() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, DESERT_SUNLIGHT);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 1, HANE_HANE, Position::FaceDownDefense);
    place(&mut d, 1, 0, KOZAKY, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(pos(&d, M0(0)), Position::FaceUpDefense);
    assert_eq!(pos(&d, M0(1)), Position::FaceUpDefense);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpAttack, "only yours");
}

#[test]
fn des_counterblow_destroys_a_direct_attacker() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, DES_COUNTERBLOW);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 6600);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn labyrinth_of_nightmare_switches_the_turn_players_monsters() {
    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, LABYRINTH);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(pos(&d, M0(0)), Position::FaceUpDefense);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 3);
    assert_eq!(pos(&d, M1(0)), Position::FaceUpDefense);
}

#[test]
fn soul_resurrection_revives_a_normal_monster_in_defense() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SOUL_RESURRECTION);
    d.players[0].graveyard = vec![CELTIC, ZABORG];
    let src = CardRef::spell_trap(0, 0);
    assert_eq!(options(&d, src), vec![vec![CardRef::grave(0, 0)]], "Normal Monsters only");
    activate_at(&mut d, src, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert_eq!(pos(&d, M0(2)), Position::FaceUpDefense);
    d.players[0].hand = vec![MST];
    activate(&mut d, MST, vec![src]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty(), "destroyed with the trap");
}

#[test]
fn order_to_smash_destroys_up_to_two_spells_and_traps() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ORDER_TO_SMASH);
    place(&mut d, 0, 0, FIEND_SCORPION, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    place_st(&mut d, 1, 1, SOLEMN_WISHES);
    place_st(&mut d, 1, 2, SEVEN);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![M0(0)]);
    settle(&mut d);
    pick_card(&mut d, TRAP_HOLE);
    pick_card(&mut d, SOLEMN_WISHES);
    settle(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![SEVEN]);
    assert!(monsters(&d, 0).is_empty());
}
