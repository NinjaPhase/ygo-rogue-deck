//! Rise of Destiny card effects (and the Soul of the Duelist level-ups it
//! brings), against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const DARKFIRE_SOLDIER: CardId = 5388481; // FIRE pyro 1700/1150
const HYOSUBE: CardId = 2118022; // WATER aqua 1500/900
const FLYING_KAMAKIRI_2: CardId = 3134241; // WIND insect 1500/800
const MECHANICALCHASER: CardId = 7359741; // DARK machine 1850/800
const UFO_TURTLE: CardId = 60806437; // FIRE machine 1400/1200
const MAN_EATER_BUG: CardId = 54652250; // Flip: destroy a monster
const HARPIE_LADY: CardId = 76812113; // WIND winged 1300/1400
const HARPIE_SISTERS: CardId = 12206212; // 1950/2100
const ELEGANT_EGOTIST: CardId = 90219263;
const MOKEY_MOKEY: CardId = 27288416; // LIGHT fairy 300/100
const MONSTER_REBORN: CardId = 83764718;
const CHANGE_OF_HEART: CardId = 4031928;
const AXE_OF_DESPAIR: CardId = 40619825;
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const HINOTAMA: CardId = 46130346; // 500 damage
const SWORDS: CardId = 72302403; // Swords of Revealing Light
const TRAP_HOLE: CardId = 4206964;
const MIRROR_FORCE: CardId = 44095762;
const WABOKU: CardId = 12607053;
const DUST_TORNADO: CardId = 60082869;
const CALL_OF_THE_HAUNTED: CardId = 97077563;
const SPELLBINDING_CIRCLE: CardId = 18807108;
const COMPULSORY_EVACUATION: CardId = 94192409;
const BOOK_OF_MOON: CardId = 14087893;

// Soul of the Duelist.
const ULTIMATE_INSECT_LV1: CardId = 49441499;
const MYSTIC_SWORDSMAN_LV4: CardId = 74591968; // 1900/1600

// Rise of Destiny.
const BOKOICHI: CardId = 8715625; // DARK machine 500/500, Normal
const MIGHTY_GUARD: CardId = 62327910; // EARTH machine 500/1200, Normal
const THE_CREATOR: CardId = 61505339; // 2300/3000, Level 8
const CREATOR_INCARNATE: CardId = 97093037;
const ULTIMATE_INSECT_LV3: CardId = 34088136; // 1400/900
const MYSTIC_SWORDSMAN_LV6: CardId = 60482781; // 2300/1700
const SILENT_SWORDSMAN_LV3: CardId = 1995985; // 1000/1000
const NIGHTMARE_PENGUIN: CardId = 81306586; // WATER 900/1800
const HEAVY_MECH: CardId = 23265594; // Heavy Mech Support Platform
const PERFECT_MACHINE_KING: CardId = 18891691; // 2700/1500
const ELEMENT_MAGICIAN: CardId = 65260293; // 1500/1200
const ELEMENT_SAURUS: CardId = 92755808; // 1500/1200
const ROC: CardId = 28143906; // Roc from the Valley of Haze
const SASUKE_4: CardId = 64538655; // Sasuke Samurai #4, 1200/1200
const HARPIE_LADY_1: CardId = 91932350; // 1300/1400
const HARPIE_LADY_2: CardId = 27927359;
const HARPIE_LADY_3: CardId = 54415063;
const RAGING_FLAME_SPRITE: CardId = 90810762; // 100/200
const THESTALOS: CardId = 26205777; // 2400/1000, Level 6
const EAGLE_EYE: CardId = 53693416; // 1300/1200
const TACTICAL_ESPIONAGE: CardId = 89698120;
const INVASION_OF_FLAMES: CardId = 26082229;
const CREEPING_DOOM_MANTA: CardId = 52571838;
const PITCH_BLACK_WARWOLF: CardId = 88975532; // 1600/600
const MIRAGE_DRAGON: CardId = 15960641;
const GAIA_SOUL: CardId = 51355346; // FIRE pyro 2000/0
const FOX_FIRE: CardId = 88753985; // FIRE pyro 300/200
const BIG_CORE: CardId = 14148099; // B.E.S. Big Core, 2300/1100, Level 6
const FUSILIER: CardId = 51632798; // 2800/2000, Level 7
const DEKOICHI: CardId = 87621407;
const A_TEAM: CardId = 13026402; // A-Team: Trap Disposal Unit
const HOMUNCULUS: CardId = 40410110; // LIGHT 1800/1600
const DARK_BLADE_DRAGON_KNIGHT: CardId = 86805855; // 2200/1500
const MOKEY_MOKEY_KING: CardId = 13803864;
const SERIAL_SPELL: CardId = 49398568;
const HUNTING_GROUND: CardId = 75782277; // Harpies' Hunting Ground
const TRIANGLE_ECSTASY_SPARK: CardId = 12181376;
const NECKLACE_OF_COMMAND: CardId = 48576971;
const MACHINE_DUPLICATION: CardId = 63995093;
const FLINT: CardId = 75560629;
const MOKEY_SMACKDOWN: CardId = 1965724;
const BACK_TO_SQUARE_ONE: CardId = 47453433;
const MONSTER_REINCARNATION: CardId = 74848038;
const BALLISTA: CardId = 242146; // Ballista of Rampart Smashing
const LIGHTEN_THE_LOAD: CardId = 37231841;
const MALICE_DISPERSION: CardId = 13626450;
const TRAGEDY: CardId = 35686188;
const DIVINE_WRATH: CardId = 49010598;
const XING_ZHEN_HU: CardId = 76515293;
const RARE_METALMORPH: CardId = 12503902;
const FRUITS_OF_KOZAKY: CardId = 49998907;
const MIND_HAXORZ: CardId = 75392615;
const FUH_RIN_KA_ZAN: CardId = 1781310;
const CHAIN_BURST: CardId = 48276469;
const PIKERU: CardId = 74270067; // Pikeru's Circle of Enchantment
const SPELL_PURIFICATION: CardId = 1669772;
const ASTRAL_BARRIER: CardId = 37053871;
const COVERING_FIRE: CardId = 74458486;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang
/// with `deck` (player 0's) at the bottom.
fn duel_with(hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut mine = deck.to_vec();
    mine.extend(vec![SILVER_FANG; 40 - deck.len()]);
    let (mut d, _) = Duel::new(db(), [mine, vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up card in a Spell & Trap Zone (activated before this turn).
fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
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

/// Use the first way offered to activate `source`.
fn use_at(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
        .unwrap_or_else(|| panic!("{source:?} can't be used: {:?}", d.legal_actions()));
    d.apply(a).unwrap()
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

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

/// The cards offered by the pick asked now.
fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect()
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) -> Vec<Event> {
    assert!(declaring(d), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap()
}

/// Pass every window (but not a pick, declaration or coin call) until
/// something else is asked.
fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || declaring(d) || idle(d) || matches!(d.prompt().kind, PromptKind::CallCoin { .. }) {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
}

/// Resolve what is going on: pass every window, take the first pick and
/// declaration offered, until the duel is idle.
fn resolve(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if idle(d) {
            return ev;
        }
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => Action::Pick { card: picks(d)[0] },
            PromptKind::Declare { .. } => d.legal_actions()[0].clone(),
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: true },
            _ => Action::Pass,
        };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

/// Play on to `phase` of turn `turn`, with its turn player to act.
fn to(d: &mut Duel, turn: u32, phase: Phase) {
    play_until(d, |d| d.turn == turn && d.phase == phase && d.prompt().player == d.turn_player);
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn summon(d: &mut Duel, id: CardId, tributes: Vec<usize>) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

fn can_summon(d: &Duel, id: CardId, tributes: Vec<usize>) -> bool {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions().contains(&Action::NormalSummon { hand_idx, tributes })
}

fn spell_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().map(|s| s.card).collect()
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);
const ST0: fn(usize) -> CardRef = |z| CardRef::spell_trap(0, z);
const ST1: fn(usize) -> CardRef = |z| CardRef::spell_trap(1, z);

#[test]
fn every_rise_of_destiny_effect_card_has_effects() {
    let db = db();
    let normals = [35322812, MIGHTY_GUARD, BOKOICHI, 34100324];
    let mut n = 0;
    for c in db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.set_code == "rds") {
        n += 1;
        assert_eq!(c.effects.is_empty(), normals.contains(&c.id), "{}", c.name);
    }
    assert_eq!(n, 60);
}

// ------------------------------------------------------------ The Creator

#[test]
fn the_creator_trades_a_hand_card_for_a_monster_in_the_gy() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, THE_CREATOR);
    d.players[0].graveyard = vec![BEWD];
    activate_at(&mut d, M0(0), vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![THE_CREATOR, BEWD]);
    assert_eq!(d.players[0].graveyard, vec![CELTIC]);
    // Not with an empty hand.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_CREATOR);
    d.players[0].graveyard = vec![BEWD];
    assert!(!has_activation(&d, M0(0)));
}

#[test]
fn the_creator_cant_be_special_summoned_from_the_gy() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![THE_CREATOR, BEWD];
    assert_eq!(options(&d, hand_ref(&d, 0, MONSTER_REBORN)), vec![vec![CardRef::grave(0, 1)]]);
}

#[test]
fn the_creator_incarnate_tributes_itself_for_the_creator() {
    let mut d = duel(&[THE_CREATOR]);
    up(&mut d, 0, 0, CREATOR_INCARNATE);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![THE_CREATOR]);
    assert!(d.players[0].graveyard.contains(&CREATOR_INCARNATE));
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, CREATOR_INCARNATE);
    assert!(!has_activation(&d, M0(0)), "not without The Creator in the hand");
}

// ------------------------------------------------------------ LV monsters

#[test]
fn ultimate_insect_lv1_levels_up_to_lv3_which_weakens_the_opponent() {
    let mut d = duel_with(&[], &[ULTIMATE_INSECT_LV3]);
    place(&mut d, 0, 0, ULTIMATE_INSECT_LV1, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 3 && has_activation(d, M0(0)));
    assert_eq!(d.phase, Phase::Standby);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ULTIMATE_INSECT_LV3]);
    assert_eq!(d.atk(M1(0)), 1400 - 300);
    // Summoned another way: no weakening.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ULTIMATE_INSECT_LV3);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(M1(0)), 1400);
}

#[test]
fn ultimate_insect_lv1_cant_level_up_the_turn_it_is_summoned() {
    let mut d = duel_with(&[ULTIMATE_INSECT_LV1], &[ULTIMATE_INSECT_LV3]);
    to(&mut d, 3, Phase::Main1);
    let hand_idx = d.players[0].hand.iter().position(|&c| c == ULTIMATE_INSECT_LV1).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
    resolve(&mut d);
    assert!(!has_activation(&d, M0(0)));
}

#[test]
fn mystic_swordsman_lv4_levels_up_to_lv6_after_a_battle_kill() {
    let mut d = duel_with(&[], &[MYSTIC_SWORDSMAN_LV6]);
    to(&mut d, 3, Phase::Main1);
    place(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV4, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    play_until(&mut d, |d| d.turn > 3 || has_activation(d, M0(0)));
    assert_eq!(d.turn, 3);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_SWORDSMAN_LV6]);
}

#[test]
fn mystic_swordsman_lv6_can_be_set_but_not_summoned() {
    let d = duel(&[MYSTIC_SWORDSMAN_LV6, CELTIC]);
    let legal = d.legal_actions();
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
}

#[test]
fn mystic_swordsman_lv6_puts_a_face_down_monster_on_top_of_the_deck() {
    for top in [true, false] {
        let mut d = duel(&[]);
        up(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV6);
        place(&mut d, 1, 0, BEWD, Position::FaceDownDefense);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        settle(&mut d);
        let mut ev = declare(&mut d, if top { "Destroy it, placing it on top of the Deck" } else { "Destroy it (to the GY)" });
        ev.extend(resolve(&mut d));
        assert!(ev.iter().any(|e| matches!(e, Event::Destroyed { card: BEWD, .. })), "destroyed either way");
        assert!(monsters(&d, 1).is_empty());
        assert_eq!(d.players[1].deck.last() == Some(&BEWD), top);
        assert_eq!(d.players[1].graveyard.contains(&BEWD), !top);
    }
}

#[test]
fn mystic_swordsman_lv6_puts_only_the_opponents_cards_on_the_deck() {
    // Player 0's own monster, under player 1's control.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV6);
    place(&mut d, 1, 0, BEWD, Position::FaceDownDefense);
    d.players[1].monsters[0].as_mut().unwrap().owner = Some(0);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    if declaring(&d) {
        let labels: Vec<String> = d.declare_options().into_iter().map(|(_, l)| l).collect();
        assert_eq!(labels, ["Destroy it (to the GY)"]);
    }
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&BEWD));
}

#[test]
fn silent_swordsman_lv3_negates_the_opponents_spells_that_target_it() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    up(&mut d, 1, 0, SILENT_SWORDSMAN_LV3);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILENT_SWORDSMAN_LV3], "negated");
    // Its own controller's Spells work.
    let mut d = duel(&[AXE_OF_DESPAIR]);
    up(&mut d, 0, 0, SILENT_SWORDSMAN_LV3);
    activate(&mut d, AXE_OF_DESPAIR, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2000);
}

// --------------------------------------------------------- other monsters

#[test]
fn nightmare_penguin_boosts_water_and_bounces_when_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, NIGHTMARE_PENGUIN, Position::FaceDownDefense);
    up(&mut d, 0, 1, HYOSUBE);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(M0(1)), 1500, "not while face-down");
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    activate_at(&mut d, M0(0), vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[1].hand.contains(&CELTIC));
    assert_eq!(d.atk(M0(1)), 1700);
    assert_eq!(d.atk(M0(0)), 1100, "itself too");
}

#[test]
fn heavy_mech_support_platform_equips_a_machine() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, HEAVY_MECH);
    up(&mut d, 0, 1, MECHANICALCHASER);
    up(&mut d, 0, 2, CELTIC);
    assert_eq!(options(&d, M0(0)), vec![vec![M0(1)]], "only a Machine");
    activate_at(&mut d, M0(0), vec![M0(1)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(1)), 2350);
    assert_eq!(d.def(M0(1)), 1300);
    // It is destroyed instead of the Machine.
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 1, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MECHANICALCHASER, CELTIC]);
    assert!(d.players[0].graveyard.contains(&HEAVY_MECH));
    assert_eq!(d.players[0].lp, 8000 - 650);
}

#[test]
fn perfect_machine_king_grows_with_other_machines() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, PERFECT_MACHINE_KING);
    assert_eq!(d.atk(M0(0)), 2700);
    up(&mut d, 0, 1, MECHANICALCHASER);
    up(&mut d, 1, 0, UFO_TURTLE);
    place(&mut d, 1, 1, MIGHTY_GUARD, Position::FaceDownDefense);
    assert_eq!(d.atk(M0(0)), 3700);
}

#[test]
fn element_magician_attacks_again_with_wind_and_stays_with_water() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_MAGICIAN);
    up(&mut d, 0, 1, FLYING_KAMAKIRI_2);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    assert!(can_attack(&d, 0), "a second attack");
    // WATER: control can't switch.
    let mut d = duel(&[CHANGE_OF_HEART]);
    up(&mut d, 1, 0, ELEMENT_MAGICIAN);
    up(&mut d, 1, 1, HYOSUBE);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![ELEMENT_MAGICIAN, HYOSUBE]);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn element_saurus_gains_500_with_fire() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_SAURUS);
    assert_eq!(d.atk(M0(0)), 1500);
    up(&mut d, 1, 0, DARKFIRE_SOLDIER);
    assert_eq!(d.atk(M0(0)), 2000);
}

#[test]
fn roc_goes_back_into_the_deck_when_discarded() {
    let mut d = duel(&[MONSTER_REINCARNATION, ROC]);
    d.players[0].graveyard = vec![CELTIC];
    let deck = d.players[0].deck.len();
    activate(&mut d, MONSTER_REINCARNATION, vec![CardRef::hand(0, 1), CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert!(!d.players[0].graveyard.contains(&ROC));
    assert_eq!(d.players[0].deck.len(), deck + 1);
    assert!(d.players[0].hand.contains(&CELTIC));
}

#[test]
fn sasuke_samurai_4_tosses_a_coin_to_destroy_what_it_battles() {
    let mut destroyed = 0;
    for seed in 0..12 {
        let (mut d, _) = Duel::new(
            db(),
            [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]],
            DuelConfig { seed, ..DuelConfig::default() },
        )
        .unwrap();
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        up(&mut d, 0, 0, SASUKE_4);
        up(&mut d, 1, 0, BEWD);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        play_until(&mut d, |d| has_activation(d, M0(0)) || idle(d));
        assert!(has_activation(&d, M0(0)), "offered at damage calculation");
        use_at(&mut d, M0(0));
        resolve(&mut d);
        if monsters(&d, 1).is_empty() {
            destroyed += 1;
            assert_eq!(monsters(&d, 0), vec![SASUKE_4], "no battle after");
        }
    }
    assert!(destroyed > 0 && destroyed < 12, "{destroyed}");
}

#[test]
fn harpie_lady_1_boosts_wind_and_is_harpie_lady() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, HARPIE_LADY_1);
    up(&mut d, 1, 0, FLYING_KAMAKIRI_2);
    assert_eq!(d.atk(M0(0)), 1600);
    assert_eq!(d.atk(M1(0)), 1800);
    // Elegant Egotist: it counts as Harpie Lady, in the Deck too.
    let mut d = duel_with(&[ELEGANT_EGOTIST], &[HARPIE_LADY_2]);
    up(&mut d, 0, 0, HARPIE_LADY_1);
    let deck = (d.players[0].deck.iter().position(|&c| c == HARPIE_LADY_2)).unwrap();
    let opts = options(&d, hand_ref(&d, 0, ELEGANT_EGOTIST));
    assert!(opts.contains(&vec![CardRef::new(0, Location::Deck, deck)]), "{opts:?}");
}

#[test]
fn harpie_lady_2_negates_flip_monsters_it_destroys() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, HARPIE_LADY_2);
    up(&mut d, 0, 1, CELTIC);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(monsters(&d, 0), vec![HARPIE_LADY_2, CELTIC], "Man-Eater Bug's flip didn't start");
}

#[test]
fn harpie_lady_3_stops_what_it_battled_for_two_turns() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    up(&mut d, 0, 0, HARPIE_LADY_3);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    let elf = d.players[1].monsters[0].as_ref().unwrap();
    assert_eq!(elf.no_attack_until, Some(6), "turns 4 and 6");
}

#[test]
fn raging_flame_sprite_attacks_directly_and_grows() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, RAGING_FLAME_SPRITE);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7900);
    assert_eq!(d.atk(M0(0)), 1100);
}

#[test]
fn thestalos_discards_and_burns_the_level() {
    let mut d = duel(&[THESTALOS]);
    up(&mut d, 0, 0, SILVER_FANG);
    d.players[1].hand = vec![CELTIC];
    summon(&mut d, THESTALOS, vec![0]);
    resolve(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[1].lp, 8000 - 400);
    // A Spell: no damage.
    let mut d = duel(&[THESTALOS]);
    up(&mut d, 0, 0, SILVER_FANG);
    d.players[1].hand = vec![POT];
    summon(&mut d, THESTALOS, vec![0]);
    resolve(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn eagle_eye_and_friends_cant_be_answered_by_traps_when_normal_summoned() {
    for id in [EAGLE_EYE, TACTICAL_ESPIONAGE, INVASION_OF_FLAMES, CREEPING_DOOM_MANTA] {
        let mut d = duel(&[id]);
        set_card(&mut d, 1, 0, TRAP_HOLE);
        summon(&mut d, id, vec![]);
        settle(&mut d);
        assert!(idle(&d), "no Trap Hole");
        assert_eq!(monsters(&d, 0), vec![id]);
    }
    // Another monster can be.
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(has_activation(&d, ST1(0)));
}

#[test]
fn eagle_eye_stops_traps_for_the_whole_chain_answering_its_summon() {
    // The opponent answers with a Quick-Play: still no Traps in that chain.
    let mut d = duel(&[EAGLE_EYE]);
    set_card(&mut d, 1, 0, BOOK_OF_MOON);
    set_card(&mut d, 0, 0, WABOKU);
    // Stopping at every window: player 0 gets to answer Book of Moon.
    d.set_full_chain(0, true);
    summon(&mut d, EAGLE_EYE, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    activate_at(&mut d, ST1(0), vec![M0(2)]);
    play_until(&mut d, |d| d.prompt().player == 0 || idle(d));
    assert!(!idle(&d) && !d.chain().is_empty(), "answering Book of Moon");
    assert!(!has_activation(&d, ST0(0)), "no Waboku");
    d.set_full_chain(0, false);
    resolve(&mut d);
    // Later on, Traps are back.
    assert!(has_activation(&d, ST0(0)));
}

#[test]
fn pitch_black_warwolf_and_mirage_dragon_stop_traps_in_the_battle_phase() {
    for id in [PITCH_BLACK_WARWOLF, MIRAGE_DRAGON] {
        let mut d = duel(&[]);
        up(&mut d, 0, 0, id);
        set_card(&mut d, 1, 0, MIRROR_FORCE);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Direct);
        resolve(&mut d);
        assert_eq!(d.players[1].lp, 8000 - 1600, "no Mirror Force");
    }
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(has_activation(&d, ST1(0)));
}

#[test]
fn gaia_soul_tributes_pyros_pierces_and_burns_out() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    up(&mut d, 0, 0, GAIA_SOUL);
    up(&mut d, 0, 1, DARKFIRE_SOLDIER);
    up(&mut d, 0, 2, FOX_FIRE);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    activate_at(&mut d, M0(0), vec![M0(1), M0(2)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 4000);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2000, "piercing");
    play_until(&mut d, |d| d.turn == 4);
    assert!(monsters(&d, 0).is_empty(), "destroyed in the End Phase");
}

#[test]
fn fox_fire_comes_back_in_the_end_phase_and_cant_be_tributed() {
    let mut d = duel(&[THESTALOS]);
    up(&mut d, 1, 0, FOX_FIRE);
    up(&mut d, 0, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    play_until(&mut d, |d| d.turn == 4);
    assert_eq!(monsters(&d, 1), vec![FOX_FIRE]);
    // Not a Tribute.
    let mut d = duel(&[THESTALOS]);
    up(&mut d, 0, 0, FOX_FIRE);
    assert!(!can_summon(&d, THESTALOS, vec![0]));
}

#[test]
fn big_core_loses_a_counter_each_battle_and_then_dies() {
    let mut d = duel(&[BIG_CORE]);
    up(&mut d, 0, 0, CELTIC);
    summon(&mut d, BIG_CORE, vec![0]);
    resolve(&mut d);
    let zone = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == BIG_CORE)).unwrap();
    assert_eq!(d.players[0].monsters[zone].as_ref().unwrap().counter, 3);
    up(&mut d, 1, 0, BEWD);
    d.turn = 3;
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, zone, AttackTarget::Monster(0));
    resolve(&mut d);
    let core = d.players[0].monsters[zone].as_ref().expect("not destroyed by battle");
    assert_eq!(core.counter, 2);
    // No counter left: destroyed.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BIG_CORE);
    up(&mut d, 1, 0, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn fusilier_dragon_can_be_summoned_without_tributes_at_half_strength() {
    let mut d = duel(&[FUSILIER]);
    assert!(can_summon(&d, FUSILIER, vec![]));
    summon(&mut d, FUSILIER, vec![]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(2)), 1400);
    assert_eq!(d.def(M0(2)), 1000);
    // With Tributes, full strength.
    let mut d = duel(&[FUSILIER]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    summon(&mut d, FUSILIER, vec![0, 1]);
    resolve(&mut d);
    let zone = d.players[0].monsters.iter().position(|m| m.is_some()).unwrap();
    assert_eq!(d.atk(M0(zone)), 2800);
}

#[test]
fn dekoichi_draws_more_with_bokoichi() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DEKOICHI, Position::FaceDownDefense);
    up(&mut d, 0, 1, BOKOICHI);
    up(&mut d, 0, 2, BOKOICHI);
    let hand = d.players[0].hand.len();
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 3);
}

#[test]
fn a_team_negates_an_opponents_trap() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 1, A_TEAM);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    use_at(&mut d, ST1(0));
    play_until(&mut d, |d| has_activation(d, M0(1)) || idle(d));
    assert!(has_activation(&d, M0(1)));
    use_at(&mut d, M0(1));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn homunculus_changes_its_attribute() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, HOMUNCULUS);
    use_at(&mut d, M0(0));
    settle(&mut d);
    declare(&mut d, "DARK");
    resolve(&mut d);
    assert_eq!(d.attribute_of(M0(0)).as_deref(), Some("dark"));
    assert!(!has_activation(&d, M0(0)), "once per turn");
}

#[test]
fn dark_blade_the_dragon_knight_banishes_from_the_gy_on_battle_damage() {
    let db = db();
    assert_eq!(db.get(DARK_BLADE_DRAGON_KNIGHT).unwrap().effects[0].materials.len(), 2);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, DARK_BLADE_DRAGON_KNIGHT);
    d.players[1].graveyard = vec![CELTIC, BEWD, SILVER_FANG, MYSTICAL_ELF];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert!(choosing(&d));
    pick(&mut d, vec![CardRef::grave(1, 0), CardRef::grave(1, 1), CardRef::grave(1, 2)]);
    resolve(&mut d);
    assert_eq!(d.players[1].graveyard, vec![MYSTICAL_ELF]);
    assert_eq!(d.players[1].banished.len(), 3);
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

#[test]
fn mokey_mokey_king_brings_back_the_mokey_mokeys() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, MOKEY_MOKEY_KING);
    d.players[0].graveyard = vec![MOKEY_MOKEY, MOKEY_MOKEY, MOKEY_MOKEY];
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| has_activation(d, CardRef::grave(0, 3)) || idle(d));
    use_at(&mut d, CardRef::grave(0, 3));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MOKEY_MOKEY; 3]);
}

#[test]
fn mokey_mokey_king_answers_leaving_the_field_any_way_while_face_up() {
    // Returned to the Extra Deck.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MOKEY_MOKEY_KING);
    set_card(&mut d, 0, 0, COMPULSORY_EVACUATION);
    d.players[0].graveyard = vec![MOKEY_MOKEY, MOKEY_MOKEY];
    let king = CardRef::extra(0, d.players[0].extra.len());
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    play_until(&mut d, |d| has_activation(d, king) || idle(d));
    assert_eq!(d.players[0].extra.last(), Some(&MOKEY_MOKEY_KING));
    use_at(&mut d, king);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MOKEY_MOKEY; 2]);
    // Face-down: nothing.
    let mut d = duel(&[BOOK_OF_MOON, DARK_HOLE]);
    up(&mut d, 0, 0, MOKEY_MOKEY_KING);
    d.players[0].graveyard = vec![MOKEY_MOKEY];
    activate(&mut d, BOOK_OF_MOON, vec![M0(0)]);
    resolve(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

// ------------------------------------------------------------------ Spells

#[test]
fn serial_spell_copies_your_normal_spell() {
    let mut d = duel(&[POT, CELTIC]);
    set_card(&mut d, 0, 0, SERIAL_SPELL);
    let deck = d.players[0].deck.len();
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| has_activation(d, ST0(0)) || idle(d));
    assert!(has_activation(&d, ST0(0)));
    use_at(&mut d, ST0(0));
    resolve(&mut d);
    assert_eq!(d.players[0].deck.len(), deck - 4, "two Pots' worth");
    assert!(d.players[0].graveyard.contains(&CELTIC), "the hand was discarded");
}

#[test]
fn serial_spell_targets_like_the_spell_it_copies() {
    let mut d = duel(&[CHANGE_OF_HEART, CELTIC]);
    set_card(&mut d, 0, 0, SERIAL_SPELL);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, SILVER_FANG);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    play_until(&mut d, |d| has_activation(d, ST0(0)) || idle(d));
    assert_eq!(options(&d, ST0(0)), vec![vec![M1(0)], vec![M1(1)]], "chosen when activated");
    activate_at(&mut d, ST0(0), vec![M1(1)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(monsters(&d, 0).len(), 2);
}

#[test]
fn serial_spell_doesnt_answer_the_opponents_spell() {
    let mut d = duel(&[POT, CELTIC]);
    set_card(&mut d, 1, 0, SERIAL_SPELL);
    d.players[1].hand = vec![CELTIC];
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(idle(&d));
}

#[test]
fn harpies_hunting_ground_boosts_winged_and_breaks_a_spell_trap() {
    let mut d = duel(&[HUNTING_GROUND, HARPIE_LADY]);
    up(&mut d, 1, 0, HARPIE_LADY_1);
    up(&mut d, 1, 1, FLYING_KAMAKIRI_2);
    set_card(&mut d, 1, 0, WABOKU);
    activate(&mut d, HUNTING_GROUND, vec![]);
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 1300 + 300 + 200);
    assert_eq!(d.atk(M1(1)), 1500 + 300, "Harpie Lady 1 only");
    summon(&mut d, HARPIE_LADY, vec![]);
    settle(&mut d);
    assert!(choosing(&d));
    assert_eq!(d.prompt().player, 0, "the summoning player");
    pick(&mut d, vec![ST1(0)]);
    resolve(&mut d);
    assert!(d.players[1].graveyard.contains(&WABOKU));
    assert_eq!(d.atk(M0(2)), 1300 + 300 + 200);
}

#[test]
fn harpies_hunting_ground_is_used_by_whoever_summoned_the_harpie() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, WABOKU);
    d.players[0].field_zone = Some(FieldCard::new(HUNTING_GROUND, Position::FaceUpAttack, 0));
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    to(&mut d, 2, Phase::Main1);
    d.players[1].hand = vec![HARPIE_LADY];
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert!(choosing(&d));
    assert_eq!(d.prompt().player, 1);
    pick(&mut d, vec![ST0(0)]);
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&WABOKU));
}

#[test]
fn triangle_ecstasy_spark_powers_the_sisters_and_stops_traps() {
    let mut d = duel(&[TRIANGLE_ECSTASY_SPARK]);
    d.turn = 3;
    up(&mut d, 0, 0, HARPIE_SISTERS);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    face_up(&mut d, 1, 1, SPELLBINDING_CIRCLE);
    activate(&mut d, TRIANGLE_ECSTASY_SPARK, vec![]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2700);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2700, "no Mirror Force");
    assert!(!d.players[0].hand.contains(&TRIANGLE_ECSTASY_SPARK));
    // Not without the Sisters.
    let d = duel(&[TRIANGLE_ECSTASY_SPARK]);
    assert!(!has_activation(&d, hand_ref(&d, 0, TRIANGLE_ECSTASY_SPARK)));
}

#[test]
fn machine_duplication_summons_two_more_of_a_weak_machine() {
    let mut d = duel_with(&[MACHINE_DUPLICATION], &[BOKOICHI, BOKOICHI, BOKOICHI]);
    up(&mut d, 0, 0, BOKOICHI);
    up(&mut d, 0, 1, MECHANICALCHASER);
    assert_eq!(options(&d, hand_ref(&d, 0, MACHINE_DUPLICATION)), vec![vec![M0(0)]]);
    activate(&mut d, MACHINE_DUPLICATION, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == BOKOICHI).count(), 3);
}

fn id_of(name: &str) -> CardId {
    let db = db();
    let mut ids: Vec<CardId> = db.ids().into_iter().filter(|&i| db.get(i).unwrap().name == name).collect();
    ids.sort();
    *ids.first().unwrap_or_else(|| panic!("no card named {name}"))
}

#[test]
fn mokey_mokey_smackdown_answers_a_fairy_destroyed() {
    let mut d = duel(&[]);
    face_up(&mut d, 1, 0, MOKEY_SMACKDOWN);
    up(&mut d, 1, 0, MOKEY_MOKEY);
    up(&mut d, 1, 1, MOKEY_MOKEY);
    up(&mut d, 0, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![MOKEY_MOKEY]);
    assert_eq!(d.atk(M1(1)), 3000);
}

#[test]
fn back_to_square_one_puts_a_monster_on_top_of_the_deck() {
    let mut d = duel(&[BACK_TO_SQUARE_ONE, CELTIC]);
    up(&mut d, 1, 0, BEWD);
    let h = hand_ref(&d, 0, CELTIC);
    activate(&mut d, BACK_TO_SQUARE_ONE, vec![h, M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].deck.last(), Some(&BEWD));
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn monster_reincarnation_trades_a_card_for_a_monster_in_the_gy() {
    let mut d = duel(&[MONSTER_REINCARNATION, POT]);
    d.players[0].graveyard = vec![BEWD];
    let h = hand_ref(&d, 0, POT);
    activate(&mut d, MONSTER_REINCARNATION, vec![h, CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].hand, vec![BEWD]);
    assert!(d.players[0].graveyard.contains(&POT));
}

#[test]
fn lighten_the_load_swaps_a_big_monster_for_a_draw() {
    let mut d = duel(&[BEWD, CELTIC]);
    face_up(&mut d, 0, 0, LIGHTEN_THE_LOAD);
    assert_eq!(options(&d, ST0(0)), vec![vec![CardRef::hand(0, 0)]], "Level 7 or more");
    let deck = d.players[0].deck.len();
    activate_at(&mut d, ST0(0), vec![CardRef::hand(0, 0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].deck.len(), deck, "one in, one drawn");
    assert_eq!(d.players[0].hand.len(), 2);
    assert!(!has_activation(&d, ST0(0)), "once per turn");
}

#[test]
fn malice_dispersion_and_spell_purification_clear_continuous_cards() {
    let mut d = duel(&[MALICE_DISPERSION, CELTIC]);
    face_up(&mut d, 1, 0, CALL_OF_THE_HAUNTED);
    face_up(&mut d, 1, 1, SPELLBINDING_CIRCLE);
    face_up(&mut d, 1, 2, SWORDS);
    let h = hand_ref(&d, 0, CELTIC);
    activate(&mut d, MALICE_DISPERSION, vec![h]);
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![SWORDS]);
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, SPELL_PURIFICATION);
    face_up(&mut d, 1, 0, CALL_OF_THE_HAUNTED);
    face_up(&mut d, 1, 1, id_of("Level Limit - Area B"));
    activate_at(&mut d, ST0(0), vec![CardRef::hand(0, 0)]);
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![CALL_OF_THE_HAUNTED]);
}

// ------------------------------------------------------------ Equip Spells

#[test]
fn necklace_of_command_draws_when_its_monster_dies_in_battle() {
    // Player 0's equipped monster is destroyed by battle on player 1's turn.
    let mut d = duel(&[]);
    to(&mut d, 2, Phase::Main1);
    up(&mut d, 0, 0, CELTIC);
    {
        let mut st = FieldCard::new(NECKLACE_OF_COMMAND, Position::FaceUpAttack, 0);
        st.equipped_to = Some(M0(0));
        d.players[0].spell_traps[0] = Some(st);
    }
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    play_until(&mut d, |d| has_activation(d, CardRef::grave(0, 0)) || idle(d));
    assert!(d.players[0].graveyard.contains(&NECKLACE_OF_COMMAND));
    use_at(&mut d, CardRef::grave(0, 0));
    settle(&mut d);
    let hand = d.players[0].hand.len();
    declare(&mut d, "Draw 1 card");
    resolve(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 1);
}

#[test]
fn flint_stops_its_monster_and_moves_on_when_it_dies() {
    let mut d = duel(&[FLINT, DARK_HOLE]);
    up(&mut d, 1, 0, CELTIC);
    activate(&mut d, FLINT, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 1100);
    assert!(!d.may_attack(M1(0)));
    // Its monster destroyed: Flint goes to another.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, SILVER_FANG);
    {
        let mut st = FieldCard::new(FLINT, Position::FaceUpAttack, 0);
        st.equipped_to = Some(M1(1));
        d.players[0].spell_traps[0] = Some(st);
    }
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert!(choosing(&d));
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 2700);
}

#[test]
fn ballista_gains_1500_attacking_a_face_down_monster() {
    let mut d = duel(&[BALLISTA]);
    d.turn = 3;
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceDownDefense);
    activate(&mut d, BALLISTA, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty(), "2900 beats 2000 DEF");
}

// ------------------------------------------------------------------- Traps

#[test]
fn tragedy_destroys_defenders_when_one_is_switched_to_defense() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    up(&mut d, 0, 2, BEWD);
    set_card(&mut d, 1, 0, TRAGEDY);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(has_activation(&d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
}

#[test]
fn divine_wrath_negates_a_monster_effect() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CREATOR_INCARNATE);
    d.players[0].hand = vec![THE_CREATOR];
    set_card(&mut d, 1, 0, DIVINE_WRATH);
    d.players[1].hand = vec![CELTIC];
    use_at(&mut d, M0(0));
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(has_activation(&d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty(), "no Creator");
    assert!(d.players[1].graveyard.contains(&CELTIC));
}

#[test]
fn xing_zhen_hu_locks_two_set_cards() {
    let mut d = duel(&[]);
    d.turn = 3;
    set_card(&mut d, 0, 0, XING_ZHEN_HU);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 1, WABOKU);
    set_card(&mut d, 1, 2, DUST_TORNADO);
    activate_at(&mut d, ST0(0), vec![ST1(0), ST1(1)]);
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 0), vec![XING_ZHEN_HU]);
    up(&mut d, 0, 0, CELTIC);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 1 || idle(d));
    assert!(!has_activation(&d, ST1(0)) && !has_activation(&d, ST1(1)));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 6600);
}

#[test]
fn rare_metalmorph_boosts_a_machine_and_shields_it_once() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    set_card(&mut d, 1, 0, RARE_METALMORPH);
    up(&mut d, 1, 0, MECHANICALCHASER);
    d.players[1].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    // Activated by player 1 before: bound to the Machine.
    d.players[1].spell_traps[0].as_mut().unwrap().target = Some((M1(0), MECHANICALCHASER));
    assert_eq!(d.atk(M1(0)), 2350);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![MECHANICALCHASER], "the first one negated");
    assert!(d.players[1].spell_traps[0].as_ref().unwrap().used_once);
}

#[test]
fn rare_metalmorph_is_activated_on_a_machine() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, RARE_METALMORPH);
    up(&mut d, 0, 0, MECHANICALCHASER);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(options(&d, ST0(0)), vec![vec![M0(0)]]);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2350);
    d.players[0].hand = vec![DARK_HOLE];
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(spell_traps(&d, 0).is_empty(), "gone with its monster");
}

#[test]
fn fruits_of_kozakys_studies_reorders_the_top_three() {
    let mut d = duel_with(&[], &[BEWD, CELTIC, POT]);
    set_card(&mut d, 0, 0, FRUITS_OF_KOZAKY);
    let n = d.players[0].deck.len();
    let deck = |i: usize| CardRef::new(0, Location::Deck, i);
    activate_at(&mut d, ST0(0), vec![deck(n - 1), deck(n - 2), deck(n - 3)]);
    resolve(&mut d);
    assert_eq!(d.players[0].deck.len(), n);
}

#[test]
fn mind_haxorz_shows_the_hand_and_set_cards() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, MIND_HAXORZ);
    d.players[1].hand = vec![CELTIC];
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    let mut ev = activate_at(&mut d, ST0(0), vec![]);
    ev.extend(resolve(&mut d));
    assert_eq!(d.players[0].lp, 7500);
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == MIRROR_FORCE)), "{ev:?}");
}

#[test]
fn fuh_rin_ka_zan_needs_four_attributes() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, FUH_RIN_KA_ZAN);
    up(&mut d, 0, 0, FLYING_KAMAKIRI_2);
    up(&mut d, 0, 1, HYOSUBE);
    up(&mut d, 1, 0, DARKFIRE_SOLDIER);
    assert!(!has_activation(&d, ST0(0)));
    up(&mut d, 1, 1, CELTIC);
    assert!(has_activation(&d, ST0(0)));
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    declare(&mut d, "Destroy all monsters your opponent controls");
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(monsters(&d, 0).len(), 2);
}

#[test]
fn chain_burst_burns_whoever_activates_a_trap() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, CHAIN_BURST);
    set_card(&mut d, 0, 1, WABOKU);
    activate_at(&mut d, ST0(1), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn pikerus_circle_stops_effect_damage() {
    let mut d = duel(&[HINOTAMA]);
    set_card(&mut d, 1, 0, PIKERU);
    activate(&mut d, HINOTAMA, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn astral_barrier_turns_an_attack_on_a_monster_into_a_direct_attack() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    face_up(&mut d, 1, 0, ASTRAL_BARRIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d) || choosing(d));
    if has_activation(&d, ST1(0)) {
        use_at(&mut d, ST1(0));
    } else {
        // An optional trigger: say yes.
        let yes = d.legal_actions().into_iter().find(|a| !matches!(a, Action::Pass)).expect("offered");
        d.apply(yes).unwrap();
    }
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1400);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
}

#[test]
fn covering_fire_adds_another_monsters_atk_to_the_defender() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, MECHANICALCHASER);
    set_card(&mut d, 1, 0, COVERING_FIRE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    assert!(has_activation(&d, ST1(0)));
    activate_at(&mut d, ST1(0), vec![M1(1)]);
    resolve(&mut d);
    // 1400 + 1850 = 3250 beats 3000.
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 8000 - 250);
    assert_eq!(d.atk(M1(0)), 1400, "the Damage Step only");
}
