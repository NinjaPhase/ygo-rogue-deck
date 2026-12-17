//! Pharaoh's Servant card effects, against the real card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const HYOSUBE: CardId = 2118022; // WATER aqua 1500/900
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200
const OVERDRIVE: CardId = 2311603; // machine 1600/1500, Level 4
const KUMOOTOKO: CardId = 56283725; // insect 700/1400, Level 3
const KILLER_NEEDLE: CardId = 88979991; // insect 1200/1000, Level 4
const MAN_EATER: CardId = 54652250; // Flip insect 450/600
const HANE_HANE: CardId = 7089711; // Flip: return a monster to the hand
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const TRAP_HOLE: CardId = 4206964;
const UMI: CardId = 22702055;
const DRAGON_TREASURE: CardId = 1435851; // Dragon equip +300/+300
const HEAVY_STORM: CardId = 19613556;
const LEGENDARY_SWORD: CardId = 61854111; // Warrior equip +300/+300

// Pharaoh's Servant.
const JINZO: CardId = 77585513;
const PARACIDE: CardId = 27911549;
const SEVEN_COMPLETED: CardId = 86198326;
const LIGHTFORCE: CardId = 49587034;
const CHAIN_DESTRUCTION: CardId = 1248895;
const TIME_SEAL: CardId = 35316708;
const GRAVEROBBER: CardId = 61705417;
const GIFT_OF_ELF: CardId = 98299011;
const EYE_OF_TRUTH: CardId = 34694160;
const DUST_TORNADO: CardId = 60082869;
const COTH: CardId = 97077563;
const LAWBOOK: CardId = 23471572;
const EARTHSHAKER: CardId = 60866277;
const JAVELIN: CardId = 96355986;
const MIRROR_WALL: CardId = 22359980;
const GUST: CardId = 73079365;
const DRIVING_SNOW: CardId = 473469;
const ARMORED_GLASS: CardId = 36868108;
const WORLD_SUPPRESSION: CardId = 12253117;
const MYSTIC_PROBE: CardId = 49251811;
const METAL_DETECTOR: CardId = 75646520;
const HEALER: CardId = 2130625;
const APPROPRIATE: CardId = 48539234;
const REQUISITION: CardId = 74923978;
const DNA_SURGERY: CardId = 74701381;
const REGULATION: CardId = 296499;
const BACKUP_SOLDIER: CardId = 36280194;
const MAJOR_RIOT: CardId = 9074847;
const CEASEFIRE: CardId = 36468556;
const INTERVENTION: CardId = 62867251;
const RESPECT_PLAY: CardId = 8951260;
const MAGICAL_HATS: CardId = 81210420;
const CROSSOUT: CardId = 71044499;
const EXTERMINATION: CardId = 17449108;
const SHALLOW_GRAVE: CardId = 43434803;
const PREMATURE: CardId = 70828912;
const INSPECTION: CardId = 16227556;
const PROHIBITION: CardId = 43711255;
const MORPHING_JAR_2: CardId = 79106360;
const KISEITAI: CardId = 4266839;
const BUSTER_BLADER: CardId = 78193831;
const MICHIZURE: CardId = 37580756;
const GOBLIN_OFFICIAL: CardId = 1918087;
const GAMBLE: CardId = 37313786;
const ATTACK_RECEIVE: CardId = 63689843;
const SOLEMN_WISHES: CardId = 35346968;
const SKULL_INVITATION: CardId = 98139712;
const BUBONIC: CardId = 6104968;
const BURNING_LAND: CardId = 24294108;
const COLD_WAVE: CardId = 60682203;
const FAIRY_METEOR: CardId = 97687912;
const LIMITER: CardId = 23171610;
const RAIN_OF_MERCY: CardId = 66719324;
const MONSTER_RECOVERY: CardId = 93108433;
const SHIFT: CardId = 59560625;
const INSECT_IMITATION: CardId = 96965364;
const DIMENSIONHOLE: CardId = 22959079;
const GROUND_COLLAPSE: CardId = 90502999;
const MAGIC_DRAIN: CardId = 59344077;
const DISMISSAL: CardId = 54109233;
const GRAVITY_BIND: CardId = 85742772;
const TYPE_ZERO: CardId = 21237481;
const SHADOW_OF_EYES: CardId = 58621589;
const FISHERMAN: CardId = 3643300;
const SWORD_HUNTER: CardId = 51345461;
const DRILL_BUG: CardId = 88733579;
const DEEPSEA: CardId = 24128274;
const BITE_SHOES: CardId = 50122883;
const DARK_SLEEP: CardId = 52675689;
const TEIDOL: CardId = 27125110;
const TER: CardId = 63519819;
const HAYABUSA: CardId = 21015833;
const BOMBARDMENT: CardId = 57409948;
const LADYBUG: CardId = 83994646;
const VAMPIRE_BABY: CardId = 56387350;
const MAD_SWORD: CardId = 79870141;
const GOBLIN_FORCE: CardId = 78658564;
const MEGACYBER: CardId = 66362965;
const GEARFRIED: CardId = 423705;
const INSECT_BARRIER: CardId = 23615409;
const IMPERIAL_ORDER: CardId = 61740673;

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

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A lasting Spell/Trap already face-up (its declarations, if any, made).
fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, declared: &[u32]) {
    let mut fc = FieldCard::new(id, Position::FaceUpAttack, 0);
    fc.declared = declared.to_vec();
    d.players[p].spell_traps[zone] = Some(fc);
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

fn activate_set(d: &mut Duel, p: PlayerId, zone: usize, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source: CardRef::spell_trap(p, zone), targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

/// Pass every response window (both players) until something else is asked.
fn pass(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) {
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap();
}

/// Take the first legal action (the first choice offered).
fn first(d: &mut Duel) {
    let a = d.legal_actions()[0].clone();
    d.apply(a).unwrap();
}

/// Play on (passing every window, ending every turn) until `stop` holds.
/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) {
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "not picking: {:?}", d.prompt().kind);
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap();
}

fn picking(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. })
}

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

/// Player 1's Battle Phase on turn 2, ready to attack.
fn to_opponent_battle(d: &mut Duel) {
    play_until(d, |d| d.turn == 2 && d.phase == Phase::Battle && idle(d));
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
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

#[test]
fn every_pharaohs_servant_effect_card_has_effects() {
    let db = db();
    let psv = db.set("PSV").expect("PSV is in the database");
    assert_eq!(psv.cards.len(), 105);
    for (id, _) in &psv.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
    }
}

// ---------------------------------------------------------------- negation

#[test]
fn jinzo_stops_traps_and_negates_face_up_ones() {
    let mut d = duel(&[CELTIC]);
    place(&mut d, 0, 0, JINZO, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)), "Traps can't be activated");

    // Gravity Bind stops Level 4+ monsters, but not under Jinzo.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    face_up(&mut d, 1, 0, GRAVITY_BIND, &[]);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0), "Level 8 is bound");
    assert!(can_attack(&d, 1), "Level 3 is free");
    place(&mut d, 0, 2, JINZO, Position::FaceUpAttack);
    assert!(can_attack(&d, 0), "Jinzo negates Gravity Bind");
}

#[test]
fn imperial_order_negates_spells_and_costs_700_a_turn() {
    let mut d = duel(&[POT]);
    face_up(&mut d, 1, 0, IMPERIAL_ORDER, &[]);
    activate(&mut d, POT, vec![]);
    pass(&mut d);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed drew nothing");
    assert!(d.players[0].graveyard.contains(&POT));
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 7300, "paid in its controller's Standby Phase");
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 7300, "not in the opponent's");
    // Without the LP it's destroyed.
    d.players[1].lp = 500;
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1);
    assert!(d.players[1].spell_traps[0].is_none());
    assert_eq!(d.players[1].lp, 500);
}

#[test]
fn armored_glass_negates_equips_for_the_turn() {
    let mut d = duel(&[DRAGON_TREASURE]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, ARMORED_GLASS);
    let bewd = CardRef::monster(0, 0);
    activate(&mut d, DRAGON_TREASURE, vec![bewd]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.equips_of(bewd).len(), 1, "still equipped");
    assert_eq!(d.atk(bewd), 3000, "but negated");
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.atk(bewd), 3300, "only for that turn");
}

#[test]
fn world_suppression_negates_a_field_spell() {
    let mut d = duel(&[UMI]);
    place(&mut d, 0, 0, HYOSUBE, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, WORLD_SUPPRESSION);
    activate(&mut d, UMI, vec![]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500, "Umi is negated");
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700, "only this turn");
}

#[test]
fn mystic_probe_negates_a_continuous_spell() {
    let mut d = duel(&[PROHIBITION, POT]);
    set_card(&mut d, 1, 0, MYSTIC_PROBE);
    activate(&mut d, PROHIBITION, vec![]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    assert!(idle(&d), "Prohibition declares nothing: {:?}", d.prompt().kind);
    let pot = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == POT).unwrap());
    assert!(has_activation(&d, pot));
}

#[test]
fn metal_detector_negates_a_continuous_trap() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(BEWD);
    set_card(&mut d, 0, 0, COTH);
    set_card(&mut d, 1, 0, METAL_DETECTOR);
    activate_set(&mut d, 0, 0, vec![CardRef::grave(0, 0)]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    assert!(d.players[0].monsters.iter().all(Option::is_none), "Call of the Haunted summoned nothing");
    assert!(d.players[0].graveyard.contains(&BEWD));
}

#[test]
fn magic_drain_negates_unless_a_spell_is_discarded() {
    // No Spell to discard: Pot of Greed is negated.
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, MAGIC_DRAIN);
    activate(&mut d, POT, vec![]);
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    if matches!(d.prompt().kind, PromptKind::Declare { .. }) {
        declare(&mut d, "Don't discard");
    }
    pass(&mut d);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed negated");

    // Discarding Dark Hole saves it.
    let mut d = duel(&[POT, DARK_HOLE]);
    set_card(&mut d, 1, 0, MAGIC_DRAIN);
    activate(&mut d, POT, vec![]);
    activate_set(&mut d, 1, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.prompt().player, 0, "the Pot's player decides");
    declare(&mut d, "Discard a Spell to negate Magic Drain");
    first(&mut d);
    pass(&mut d);
    assert!(d.players[0].graveyard.contains(&DARK_HOLE));
    assert_eq!(d.players[0].hand.len(), 2, "Pot of Greed resolved");
}

// ---------------------------------------------------------------- declarations

#[test]
fn dna_surgery_changes_every_monster_type() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BUSTER_BLADER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    let blader = CardRef::monster(0, 0);
    assert_eq!(d.atk(blader), 2600);
    set_card(&mut d, 0, 0, DNA_SURGERY);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    declare(&mut d, "Dragon");
    pass(&mut d);
    assert_eq!(d.atk(blader), 2600 + 2 * 500, "two opponent's Dragons now");
}

#[test]
fn the_regulation_of_tribe_stops_the_declared_type() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, REGULATION);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    declare(&mut d, "Warrior");
    pass(&mut d);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0), "Warriors can't attack");
    assert!(can_attack(&d, 1));
}

#[test]
fn the_regulation_of_tribe_needs_a_tribute_each_standby() {
    let mut d = duel(&[]);
    face_up(&mut d, 1, 0, REGULATION, &[0]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }) || d.turn == 3);
    assert_eq!(d.turn, 2);
    declare(&mut d, "Tribute a monster to keep The Regulation of Tribe");
    first(&mut d);
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert!(d.players[1].spell_traps[0].is_some());
    // Nothing left to tribute: it's destroyed.
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }) || d.turn == 5);
    assert_eq!(d.turn, 4);
    declare(&mut d, "Destroy The Regulation of Tribe");
    pass(&mut d);
    assert!(d.players[1].spell_traps[0].is_none());
}

#[test]
fn earthshaker_destroys_the_attribute_the_opponent_picks() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack); // DARK
    set_card(&mut d, 0, 0, EARTHSHAKER);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    declare(&mut d, "EARTH");
    declare(&mut d, "LIGHT");
    assert_eq!(d.prompt().player, 1, "the opponent picks");
    assert_eq!(d.declare_options().len(), 2);
    declare(&mut d, "LIGHT");
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert!(d.players[1].monsters[1].is_some(), "EARTH stays");
    assert!(d.players[0].monsters[0].is_some());
}

#[test]
fn prohibition_stops_the_declared_card() {
    let mut d = duel(&[PROHIBITION, POT]);
    activate(&mut d, PROHIBITION, vec![]);
    pass(&mut d);
    declare(&mut d, "Pot of Greed");
    pass(&mut d);
    let pot = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == POT).unwrap());
    assert!(!has_activation(&d, pot));
}

#[test]
fn seven_completed_adds_700_atk_or_def_to_a_machine() {
    let mut d = duel(&[SEVEN_COMPLETED]);
    place(&mut d, 0, 0, OVERDRIVE, Position::FaceUpAttack);
    let m = CardRef::monster(0, 0);
    activate(&mut d, SEVEN_COMPLETED, vec![m]);
    pass(&mut d);
    declare(&mut d, "DEF +700");
    pass(&mut d);
    assert_eq!((d.atk(m), d.def(m)), (1600, 2200));
}

#[test]
fn ground_collapse_locks_two_zones() {
    let mut d = duel(&[GROUND_COLLAPSE]);
    activate(&mut d, GROUND_COLLAPSE, vec![]);
    pass(&mut d);
    declare(&mut d, "Opponent's Monster Zone 1");
    declare(&mut d, "Opponent's Monster Zone 2");
    pass(&mut d);
    assert_eq!(d.players[1].free_monster_zones(), 3);
    assert_eq!(d.players[0].free_monster_zones(), 5);
    // Gone, they open again.
    let zone = d.players[0].spell_traps.iter().position(|s| s.is_some()).unwrap();
    d.players[0].spell_traps[zone] = None;
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].free_monster_zones(), 5);
}

// ---------------------------------------------------------------- lasting cards

#[test]
fn insect_barrier_stops_the_opponents_insects() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KUMOOTOKO, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    face_up(&mut d, 1, 0, INSECT_BARRIER, &[]);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0));
    assert!(can_attack(&d, 1));
}

#[test]
fn light_of_intervention_turns_sets_into_face_up_defense() {
    let mut d = duel(&[CELTIC]);
    face_up(&mut d, 1, 0, INTERVENTION, &[]);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    pass(&mut d);
    let m = d.players[0].monsters.iter().flatten().next().unwrap();
    assert_eq!(m.position, Position::FaceUpDefense);
}

#[test]
fn eye_of_truth_and_respect_play_reveal_hands() {
    let mut d = duel(&[]);
    assert!(!d.hand_revealed(1));
    face_up(&mut d, 0, 0, EYE_OF_TRUTH, &[]);
    assert!(d.hand_revealed(1));
    assert!(!d.hand_revealed(0));
    // The opponent gains 1000 in their Standby Phase while holding a Spell.
    d.players[1].deck.push(SILVER_FANG);
    d.players[1].hand = vec![POT];
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 9000);

    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, RESPECT_PLAY, &[]);
    assert!(d.hand_revealed(0), "the turn player's hand");
    assert!(!d.hand_revealed(1));
}

#[test]
fn infinite_dismissal_destroys_small_monsters_summoned_this_turn() {
    let mut d = duel(&[SILVER_FANG]);
    face_up(&mut d, 1, 0, DISMISSAL, &[]);
    place(&mut d, 0, 1, KUMOOTOKO, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
    assert!(d.players[0].monsters[1].is_some(), "not summoned this turn");
}

#[test]
fn minor_goblin_official_burns_500_each_opponent_standby() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, GOBLIN_OFFICIAL);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "needs the opponent at 3000 or less");
    d.players[1].lp = 3000;
    assert!(has_activation(&d, CardRef::spell_trap(0, 0)));
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 2500);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 2500);
}

#[test]
fn solemn_wishes_gains_500_per_draw() {
    let mut d = duel(&[POT]);
    face_up(&mut d, 0, 0, SOLEMN_WISHES, &[]);
    activate(&mut d, POT, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 8500, "two cards in one draw: one gain");
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn skull_invitation_burns_300_per_card_sent_to_the_graveyard() {
    let mut d = duel(&[DARK_HOLE]);
    face_up(&mut d, 1, 0, SKULL_INVITATION, &[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    // Celtic and Dark Hole itself for player 0, two monsters for player 1.
    assert_eq!(d.players[0].lp, 8000 - 600);
    assert_eq!(d.players[1].lp, 8000 - 600);
}

#[test]
fn appropriate_draws_two_when_the_opponent_draws_outside_the_draw_phase() {
    let mut d = duel(&[POT]);
    face_up(&mut d, 1, 0, APPROPRIATE, &[]);
    d.players[1].hand.clear();
    let before = 0;
    activate(&mut d, POT, vec![]);
    pass(&mut d);
    assert_eq!(d.players[1].hand.len(), before + 2);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].hand.len(), before + 3, "the Draw Phase draw doesn't count");
}

#[test]
fn type_zero_discards_a_spell_to_burn_and_forced_requisition_matches_it() {
    let mut d = duel(&[POT]);
    d.players[1].hand = vec![CELTIC, SILVER_FANG];
    face_up(&mut d, 0, 0, TYPE_ZERO, &[]);
    face_up(&mut d, 0, 1, REQUISITION, &[]);
    activate_set(&mut d, 0, 0, vec![CardRef::hand(0, 0)]);
    pass(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert!(d.players[0].graveyard.contains(&POT));
    // Forced Requisition: the opponent discards a card of their choice.
    play_until(&mut d, picking);
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, SILVER_FANG);
    play_until(&mut d, idle);
    assert_eq!(d.players[1].hand, vec![CELTIC]);
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
}

#[test]
fn the_ai_discards_its_weakest_card() {
    let mut ai = duel_core::RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let mut d = duel(&[POT]);
    d.players[1].hand = vec![BEWD, SILVER_FANG, CELTIC];
    face_up(&mut d, 0, 0, TYPE_ZERO, &[]);
    face_up(&mut d, 0, 1, REQUISITION, &[]);
    activate_set(&mut d, 0, 0, vec![CardRef::hand(0, 0)]);
    pass(&mut d);
    play_until(&mut d, picking);
    let legal = d.legal_actions();
    let a = ai.choose(&d, &legal);
    d.apply(a).unwrap();
    assert!(d.players[1].graveyard.contains(&SILVER_FANG), "the weakest goes: {:?}", d.players[1].graveyard);
}

#[test]
fn mirror_wall_halves_attackers_and_costs_2000_to_keep() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 0, BUSTER_BLADER, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, MIRROR_WALL);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    // Buster Blader is 2600 + 500 for the Dragon: BEWD at 1500 loses.
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[1].lp, 8000 - 1600);
    // Player 0's Standby Phase: pay 2000 or lose it.
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    assert_eq!(d.turn, 3);
    declare(&mut d, "Pay 2000 LP to keep Mirror Wall");
    pass(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert!(d.players[0].spell_traps[0].is_some());
}

// ---------------------------------------------------------------- revival

#[test]
fn call_of_the_haunted_revives_and_takes_the_monster_with_it() {
    let mut d = duel(&[HEAVY_STORM]);
    d.players[0].graveyard.push(BEWD);
    set_card(&mut d, 0, 0, COTH);
    activate_set(&mut d, 0, 0, vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| m.card), Some(BEWD));
    activate(&mut d, HEAVY_STORM, vec![]);
    pass(&mut d);
    assert!(d.players[0].monsters[2].is_none(), "destroyed with Call of the Haunted");
    assert!(d.players[0].graveyard.contains(&BEWD) && d.players[0].graveyard.contains(&COTH));
}

#[test]
fn premature_burial_costs_800_and_is_linked_both_ways() {
    let mut d = duel(&[PREMATURE, HEAVY_STORM]);
    d.players[0].graveyard.push(BEWD);
    activate(&mut d, PREMATURE, vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    let bewd = CardRef::monster(0, 2);
    assert_eq!(d.card_at(bewd), Some(BEWD));
    assert_eq!(d.equips_of(bewd).len(), 1);
    activate(&mut d, HEAVY_STORM, vec![]);
    pass(&mut d);
    assert!(d.players[0].monsters[2].is_none());
}

#[test]
fn the_shallow_grave_sets_a_monster_for_each_player() {
    let mut d = duel(&[SHALLOW_GRAVE]);
    d.players[0].graveyard.push(BEWD);
    d.players[1].graveyard.push(CELTIC);
    activate(&mut d, SHALLOW_GRAVE, vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    if !idle(&d) {
        assert_eq!(d.prompt().player, 1);
        first(&mut d);
        pass(&mut d);
    }
    let m0 = d.players[0].monsters.iter().flatten().next().unwrap();
    let m1 = d.players[1].monsters.iter().flatten().next().unwrap();
    assert_eq!((m0.card, m0.position), (BEWD, Position::FaceDownDefense));
    assert_eq!((m1.card, m1.position), (CELTIC, Position::FaceDownDefense));
}

#[test]
fn backup_soldier_returns_small_normal_monsters() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SILVER_FANG, CELTIC, KUMOOTOKO, BEWD, JINZO];
    set_card(&mut d, 0, 0, BACKUP_SOLDIER);
    activate_set(&mut d, 0, 0, vec![CardRef::grave(0, 0), CardRef::grave(0, 1), CardRef::grave(0, 2)]);
    pass(&mut d);
    let mut hand = d.players[0].hand.clone();
    hand.sort_unstable();
    let mut want = vec![SILVER_FANG, CELTIC, KUMOOTOKO];
    want.sort_unstable();
    assert_eq!(hand, want);
    // It needs 5 monsters in the GY, and only Normal ones of 1500 or less.
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SILVER_FANG, CELTIC, BEWD, JINZO];
    set_card(&mut d, 0, 0, BACKUP_SOLDIER);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn insect_imitation_trades_up_one_level() {
    let mut d = duel(&[INSECT_IMITATION]);
    place(&mut d, 0, 0, KUMOOTOKO, Position::FaceUpAttack);
    d.players[0].deck.insert(0, KILLER_NEEDLE);
    d.players[0].deck.insert(0, BEWD);
    let needle = CardRef::new(0, Location::Deck, 1);
    let ok = d.legal_actions().iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&needle)));
    assert!(ok, "Killer Needle is Level 4");
    activate(&mut d, INSECT_IMITATION, vec![CardRef::monster(0, 0), needle]);
    pass(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == KILLER_NEEDLE));
    assert!(d.players[0].graveyard.contains(&KUMOOTOKO));
}

#[test]
fn monster_recovery_shuffles_back_and_redraws() {
    let mut d = duel(&[MONSTER_RECOVERY, POT, DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    let deck = d.players[0].deck.len();
    activate(&mut d, MONSTER_RECOVERY, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.players[0].hand.len(), 3, "a monster and two cards went back");
    assert_eq!(d.players[0].deck.len(), deck);
}

// ---------------------------------------------------------------- answering what happens

/// Player 1's BEWD attacks player 0 directly on turn 2.
fn direct_attack_on_0(d: &mut Duel) {
    place(d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(d);
    attack(d, 0, AttackTarget::Direct);
}

#[test]
fn numinous_healer_answers_damage() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, HEALER);
    set_card(&mut d, 0, 1, ATTACK_RECEIVE);
    d.players[0].graveyard.push(HEALER);
    direct_attack_on_0(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    assert!(has_activation(&d, CardRef::spell_trap(0, 1)), "either can answer");
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000 - 3000 + 1000 + 500, "500 more per Healer in the GY");
}

#[test]
fn when_traps_chain_to_each_other_answering_the_same_damage() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, HEALER);
    set_card(&mut d, 0, 1, ATTACK_RECEIVE);
    direct_attack_on_0(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    // Player 1 passes; player 0 chains Attack and Receive to the Healer.
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    assert_eq!(d.chain().len(), 1);
    activate_set(&mut d, 0, 1, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000 - 3000 + 1000);
    assert_eq!(d.players[1].lp, 8000 - 700);
}

#[test]
fn full_chain_stops_after_your_own_summon_for_any_quick_effect() {
    for full in [false, true] {
        let mut d = duel(&[CELTIC]);
        set_card(&mut d, 0, 0, DUST_TORNADO);
        set_card(&mut d, 1, 0, DUST_TORNADO);
        d.set_full_chain(0, full);
        d.turn = 3;
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        let hand_idx = d.players[0].hand.iter().position(|&c| c == CELTIC).unwrap();
        d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
        let p = d.prompt();
        let own = p.player == 0 && matches!(p.kind, PromptKind::Window { cause: duel_core::engine::WindowCause::Summon(_) });
        assert_eq!(own, full, "full chain: {full}");
        if full {
            assert!(has_activation(&d, CardRef::spell_trap(0, 0)), "Dust Tornado is offered");
        }
    }
}

#[test]
fn trap_hole_chains_to_another_card_answering_the_summon() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, CHAIN_DESTRUCTION);
    set_card(&mut d, 0, 1, TRAP_HOLE);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    d.players[1].hand = vec![CELTIC];
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    activate_set(&mut d, 0, 1, vec![]);
    play_until(&mut d, idle);
    assert!(d.players[1].graveyard.contains(&CELTIC), "Trap Hole resolved");
    assert_eq!(d.players[0].graveyard.len(), 2);
}

#[test]
fn attack_and_receive_answers_damage() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 1, ATTACK_RECEIVE);
    d.players[0].graveyard.push(ATTACK_RECEIVE);
    direct_attack_on_0(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    activate_set(&mut d, 0, 1, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[1].lp, 8000 - 700 - 300);
}

#[test]
fn gust_answers_a_spell_destroyed_by_the_opponent() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, INSPECTION, &[]);
    set_card(&mut d, 0, 1, GUST);
    set_card(&mut d, 1, 0, DUST_TORNADO);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    activate_set(&mut d, 1, 0, vec![CardRef::spell_trap(0, 0)]);
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    activate_set(&mut d, 0, 1, vec![CardRef::spell_trap(1, 1)]);
    play_until(&mut d, idle);
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn driving_snow_answers_a_trap_destroyed_by_the_opponent() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, SOLEMN_WISHES, &[]);
    set_card(&mut d, 0, 1, DRIVING_SNOW);
    set_card(&mut d, 1, 0, DUST_TORNADO);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    activate_set(&mut d, 1, 0, vec![CardRef::spell_trap(0, 0)]);
    until_can_activate(&mut d, CardRef::spell_trap(0, 1));
    activate_set(&mut d, 0, 1, vec![CardRef::spell_trap(1, 1)]);
    play_until(&mut d, idle);
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn dust_tornado_destroys_then_sets_from_the_hand() {
    let mut d = duel(&[]);
    face_up(&mut d, 1, 0, INSPECTION, &[]);
    set_card(&mut d, 0, 0, DUST_TORNADO);
    d.players[0].hand = vec![TRAP_HOLE];
    activate_set(&mut d, 0, 0, vec![CardRef::spell_trap(1, 0), CardRef::hand(0, 0)]);
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&INSPECTION));
    assert!(d.players[0].spell_traps.iter().flatten().any(|s| s.card == TRAP_HOLE && !s.position.is_face_up()));
}

#[test]
fn michizure_destroys_a_monster_when_yours_goes_to_the_graveyard() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, MICHIZURE);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
    activate_set(&mut d, 0, 0, vec![CardRef::monster(1, 0)]);
    play_until(&mut d, idle);
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn shadow_of_eyes_flips_a_set_monster_to_attack() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SHADOW_OF_EYES);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    d.players[1].hand = vec![MAN_EATER];
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    let m = d.players[1].monsters.iter().flatten().next().unwrap();
    assert_eq!(m.position, Position::FaceUpAttack);
    assert!(d.players[0].monsters.iter().all(Option::is_none) && d.prompt().player == 1, "no flip effect");
}

#[test]
fn major_riot_resummons_after_a_bounce() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, HANE_HANE, Position::FaceDownDefense);
    set_card(&mut d, 0, 0, MAJOR_RIOT);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    // Hane-Hane's flip effect: return Celtic Guardian.
    for _ in 0..10 {
        if d.players[0].hand.contains(&CELTIC) {
            break;
        }
        let legal = d.legal_actions();
        let pick = legal
            .iter()
            .find(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&CardRef::monster(0, 0))))
            .cloned()
            .unwrap_or(Action::Pass);
        d.apply(pick).unwrap();
    }
    assert!(d.players[0].hand.contains(&CELTIC));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    // Silver Fang went back too: player 0 picks 1 of their 2.
    play_until(&mut d, picking);
    assert_eq!(d.prompt().player, 0);
    assert_eq!(d.pick_options().len(), 2);
    pick_card(&mut d, SILVER_FANG);
    // Then player 1 picks for Hane-Hane.
    assert!(picking(&d));
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, HANE_HANE);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 1, "one went back, one comes out");
    let m = d.players[0].monsters.iter().flatten().next().unwrap();
    assert_eq!((m.card, m.position), (SILVER_FANG, Position::FaceDownDefense), "the one picked");
    assert!(d.players[0].hand.contains(&CELTIC));
    let theirs: Vec<CardId> = d.players[1].monsters.iter().flatten().map(|m| m.card).collect();
    assert_eq!(theirs, vec![HANE_HANE]);
}

// ---------------------------------------------------------------- other traps

#[test]
fn lightforce_sword_banishes_a_card_until_the_fourth_standby() {
    let mut d = duel(&[]);
    d.players[1].hand = vec![CELTIC];
    set_card(&mut d, 0, 0, LIGHTFORCE);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
    play_until(&mut d, |d| d.turn == 6 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].banished, vec![CELTIC], "after 3 standbys");
    play_until(&mut d, |d| d.turn == 8 && d.phase == Phase::Main1);
    assert!(d.players[1].banished.is_empty());
    assert!(d.players[1].hand.contains(&CELTIC) || d.players[1].graveyard.contains(&CELTIC));
}

#[test]
fn chain_destruction_destroys_the_summoned_monsters_copies() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, CHAIN_DESTRUCTION);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    d.players[1].hand = vec![CELTIC, CELTIC, POT];
    d.players[1].deck.insert(0, CELTIC);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[1].hand, vec![POT]);
    assert!(!d.players[1].deck.contains(&CELTIC));
    assert_eq!(d.players[1].graveyard.iter().filter(|&&c| c == CELTIC).count(), 2);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == CELTIC), "the summoned one stays");
}

#[test]
fn chain_destruction_answers_your_own_summon_too() {
    let mut d = duel(&[CELTIC]);
    d.players[0].deck.insert(0, CELTIC);
    d.players[0].deck.insert(0, CELTIC);
    set_card(&mut d, 0, 0, CHAIN_DESTRUCTION);
    d.turn = 3;
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    let hand_idx = d.players[0].hand.iter().position(|&c| c == CELTIC).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    assert_eq!(d.prompt().player, 0);
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    assert!(!d.players[0].deck.contains(&CELTIC), "its copies in your own Deck are destroyed");
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == CELTIC).count(), 2);
}

#[test]
fn time_seal_skips_the_opponents_draw() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, TIME_SEAL);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    let hand = d.players[1].hand.len();
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].hand.len(), hand);
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1);
    assert!(d.players[1].hand.len() > hand, "only once");
}

#[test]
fn solomons_lawbook_skips_your_next_standby() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 1, IMPERIAL_ORDER, &[]);
    set_card(&mut d, 0, 0, LAWBOOK);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "no Standby Phase, no cost");
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].lp, 7300);
}

#[test]
fn graverobber_borrows_a_spell_for_2000() {
    let mut d = duel(&[]);
    d.players[1].graveyard.push(DARK_HOLE);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, GRAVEROBBER);
    activate_set(&mut d, 0, 0, vec![CardRef::grave(1, 0)]);
    pass(&mut d);
    assert_eq!(d.players[0].hand, vec![DARK_HOLE]);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert!(d.players[1].graveyard.contains(&DARK_HOLE), "back to its owner");
}

#[test]
fn gift_of_the_mystical_elf_gains_300_per_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    set_card(&mut d, 0, 0, GIFT_OF_ELF);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 8900);
}

#[test]
fn enchanted_javelin_gains_the_attackers_atk() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JAVELIN);
    direct_attack_on_0(&mut d);
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn ceasefire_flips_without_effects_and_burns_per_effect_monster() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, MAN_EATER, Position::FaceDownDefense);
    place(&mut d, 0, 0, BUSTER_BLADER, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, CEASEFIRE);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert!(idle(&d), "no flip effect: {:?}", d.prompt().kind);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn magical_hats_hides_a_monster_among_two_cards() {
    let mut d = hats_up();
    // The opponent's monsters changed: player 1 replays the attack.
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Replay { .. }) || idle(d));
    assert_eq!(d.prompt(), duel_core::engine::Prompt { player: 1, kind: PromptKind::Replay { attacker: 0 } });
    let hats: Vec<&FieldCard> = d.players[0].monsters.iter().flatten().collect();
    assert_eq!(hats.len(), 3);
    assert!(hats.iter().all(|m| m.position == Position::FaceDownDefense));
    // Attack the Pot of Greed hat: 0 DEF, no damage.
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == POT)).unwrap();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(z) }).unwrap();
    play_until(&mut d, |d| d.phase == Phase::Main2 || d.turn == 3);
    assert_eq!(d.players[0].lp, 8000);
    let left: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert_eq!(left, vec![CELTIC], "the other hat goes at the end of the Battle Phase");
    assert!(d.players[0].graveyard.contains(&POT) && d.players[0].graveyard.contains(&DARK_HOLE));
}

#[test]
fn not_replaying_the_attack_ends_it() {
    let mut d = hats_up();
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Replay { .. }));
    d.apply(Action::Pass).unwrap();
    play_until(&mut d, |d| idle(d) || d.phase != Phase::Battle);
    assert_eq!(d.phase, Phase::Battle);
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 3, "no battle");
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })), "it attacked");
}

/// Player 1's Blue-Eyes attacks Celtic Guardian, and player 0 answers with
/// Magical Hats, picking Celtic Guardian, Dark Hole and Pot of Greed.
fn hats_up() -> Duel {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.players[0].deck.insert(0, POT);
    d.players[0].deck.insert(0, DARK_HOLE);
    set_card(&mut d, 0, 0, MAGICAL_HATS);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, picking);
    pick_card(&mut d, CELTIC);
    pick_card(&mut d, DARK_HOLE);
    pick_card(&mut d, POT);
    d
}

#[test]
fn gamble_draws_to_five_or_skips_a_turn() {
    for heads in [true, false] {
        let mut d = duel(&[]);
        d.players[1].hand = vec![SILVER_FANG; 6];
        set_card(&mut d, 0, 0, GAMBLE);
        activate_set(&mut d, 0, 0, vec![]);
        pass(&mut d);
        d.apply(Action::CallCoin { heads }).unwrap();
        pass(&mut d);
        if d.players[0].hand.len() == 5 {
            continue;
        }
        assert!(d.players[0].hand.is_empty());
        play_until(&mut d, |d| d.turn >= 3);
        assert_eq!((d.turn, d.turn_player), (4, 1), "player 0's turn 3 was skipped");
    }
}

#[test]
fn shift_moves_the_attack_to_another_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, SHIFT);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![CardRef::monster(0, 1)]);
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_some(), "Celtic Guardian was spared");
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
}

// ---------------------------------------------------------------- other spells

#[test]
fn nobleman_of_crossout_banishes_a_flip_monster_and_its_copies() {
    let mut d = duel(&[CROSSOUT]);
    place(&mut d, 1, 0, MAN_EATER, Position::FaceDownDefense);
    d.players[1].deck.insert(0, MAN_EATER);
    d.players[0].deck.insert(0, MAN_EATER);
    activate(&mut d, CROSSOUT, vec![CardRef::monster(1, 0)]);
    pass(&mut d);
    assert_eq!(d.players[1].banished, vec![MAN_EATER, MAN_EATER]);
    assert_eq!(d.players[0].banished, vec![MAN_EATER]);
    // Not a Flip monster: only it is banished.
    let mut d = duel(&[CROSSOUT]);
    place(&mut d, 1, 0, CELTIC, Position::FaceDownDefense);
    d.players[1].deck.insert(0, CELTIC);
    activate(&mut d, CROSSOUT, vec![CardRef::monster(1, 0)]);
    pass(&mut d);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
}

#[test]
fn nobleman_of_extermination_banishes_a_set_trap_and_its_copies() {
    let mut d = duel(&[EXTERMINATION]);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    d.players[1].deck.insert(0, TRAP_HOLE);
    activate(&mut d, EXTERMINATION, vec![CardRef::spell_trap(1, 0)]);
    pass(&mut d);
    assert_eq!(d.players[1].banished, vec![TRAP_HOLE, TRAP_HOLE]);
}

#[test]
fn cold_wave_locks_spells_and_traps_until_your_next_turn() {
    let mut d = duel(&[COLD_WAVE, POT]);
    set_card(&mut d, 1, 0, TIME_SEAL);
    activate(&mut d, COLD_WAVE, vec![]);
    pass(&mut d);
    let pot = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == POT).unwrap());
    assert!(!has_activation(&d, pot));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetSpellTrap { .. })));
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
    d.players[1].hand = vec![POT];
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetSpellTrap { .. })));
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    let pot = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == POT).unwrap());
    assert!(has_activation(&d, pot));
    // Only at the start of Main Phase 1.
    let mut d = duel(&[COLD_WAVE, CELTIC]);
    d.apply(Action::NormalSummon { hand_idx: 1, tributes: vec![] }).unwrap();
    pass(&mut d);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn fairy_meteor_crush_pierces() {
    let mut d = duel(&[FAIRY_METEOR]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    activate(&mut d, FAIRY_METEOR, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert_eq!(d.players[1].lp, 8000 - 1800);
}

#[test]
fn limiter_removal_doubles_machines_then_destroys_them() {
    let mut d = duel(&[LIMITER]);
    place(&mut d, 0, 0, OVERDRIVE, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    activate(&mut d, LIMITER, vec![]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3200);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1400);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].graveyard.contains(&OVERDRIVE));
    assert!(d.players[0].monsters[1].is_some());
}

#[test]
fn rain_of_mercy_heals_both_players() {
    let mut d = duel(&[RAIN_OF_MERCY]);
    activate(&mut d, RAIN_OF_MERCY, vec![]);
    pass(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (9000, 9000));
}

#[test]
fn dimensionhole_banishes_your_monster_until_your_next_standby() {
    let mut d = duel(&[DIMENSIONHOLE]);
    place(&mut d, 0, 2, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DIMENSIONHOLE, vec![CardRef::monster(0, 2)]);
    pass(&mut d);
    assert_eq!(d.players[0].banished, vec![CELTIC]);
    assert!(d.players[0].locked_zones.contains(&2), "its zone can't be used");
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| m.card), Some(CELTIC));
    assert!(d.players[0].locked_zones.is_empty());
}

#[test]
fn inspection_pays_500_to_see_a_random_card() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, INSPECTION, &[]);
    d.players[1].hand = vec![POT];
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }) || d.turn == 3);
    assert_eq!((d.turn, d.prompt().player), (2, 0));
    let v = d.declare_options()[0].0;
    let ev = d.apply(Action::Declare { value: v }).unwrap();
    assert_eq!(d.players[0].lp, 7500);
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { player: 1, .. })));
}

#[test]
fn burning_land_clears_field_spells_and_burns_each_standby() {
    let mut d = duel(&[BURNING_LAND]);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    activate(&mut d, BURNING_LAND, vec![]);
    pass(&mut d);
    assert!(d.players[1].field_zone.is_none());
    assert!(d.players[1].graveyard.contains(&UMI));
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (8000, 7500));
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7500, 7500));
}

// ---------------------------------------------------------------- effect monsters

fn flip_summon(d: &mut Duel, zone: usize) {
    d.apply(Action::FlipSummon { zone }).unwrap();
}

/// Answer the pending choice with the action that picks `r`.
fn pick(d: &mut Duel, r: CardRef) {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&r)))
        .unwrap_or_else(|| panic!("can't pick {r:?}: {:?}", d.legal_actions()));
    d.apply(a).unwrap();
}

#[test]
fn parasite_paracide_is_planted_in_the_opponents_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PARACIDE, Position::FaceDownDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    flip_summon(&mut d, 0);
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_none());
    assert!(d.players[1].deck.contains(&PARACIDE));
    // Put it on top: player 1 draws it next turn.
    d.players[1].deck.retain(|&c| c != PARACIDE);
    d.players[1].deck.push(PARACIDE);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    let p = d.players[1].monsters.iter().flatten().find(|m| m.card == PARACIDE).expect("summoned when drawn");
    assert_eq!(p.position, Position::FaceUpDefense);
    assert_eq!(d.players[1].lp, 7000);
    // Player 1's monsters are Insects now: Insect Barrier stops them.
    face_up(&mut d, 0, 0, INSECT_BARRIER, &[]);
    play_until(&mut d, |d| d.phase == Phase::Battle && idle(d));
    assert!(!can_attack(&d, 0), "Celtic Guardian is an Insect");
}

#[test]
fn drill_bug_puts_paracide_on_top_after_battle_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DRILL_BUG, Position::FaceUpAttack);
    d.players[0].deck.insert(0, PARACIDE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    for _ in 0..20 {
        if d.players[0].deck.last() == Some(&PARACIDE) {
            break;
        }
        let legal = d.legal_actions();
        let a = legal.iter().find(|a| matches!(a, Action::Activate { .. })).cloned().unwrap_or(Action::Pass);
        d.apply(a).unwrap();
    }
    assert_eq!(d.players[0].deck.last(), Some(&PARACIDE));
}

#[test]
fn morphing_jar_2_reshuffles_every_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MORPHING_JAR_2, Position::FaceDownDefense);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    flip_summon(&mut d, 0);
    play_until(&mut d, idle);
    let mine: Vec<&FieldCard> = d.players[0].monsters.iter().flatten().collect();
    let theirs: Vec<&FieldCard> = d.players[1].monsters.iter().flatten().collect();
    assert!(mine.len() <= 2 && theirs.len() <= 2);
    assert!(mine.iter().chain(&theirs).all(|m| m.position == Position::FaceDownDefense));
    assert!(!theirs.iter().any(|m| m.card == BEWD), "Level 5+ go to the GY");
    assert_eq!(theirs.len(), 2, "player 1's Deck is all Silver Fang");
}

#[test]
fn kiseitai_latches_onto_its_attacker() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KISEITAI, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_none());
    let k = d.players[0].spell_traps.iter().flatten().find(|s| s.card == KISEITAI).expect("an Equip Card now");
    assert_eq!(k.equipped_to, Some(CardRef::monster(1, 0)));
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.card), Some(BEWD), "no damage calculation");
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert_eq!(d.players[0].lp, 9500);
}

#[test]
fn the_legendary_fisherman_and_deepsea_warrior_with_umi() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, FISHERMAN, Position::FaceUpAttack);
    place(&mut d, 1, 1, DEEPSEA, Position::FaceUpAttack);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert!(d.players[1].monsters[0].is_some() && d.players[1].monsters[1].is_some(), "unaffected by Spells");
    assert!(d.players[0].monsters[0].is_none());
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    let legal = d.legal_actions();
    assert!(!legal.contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }), "can't be attacked");
    assert!(legal.contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }));
    // Without Umi, Dark Hole works.
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, FISHERMAN, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert!(d.players[1].monsters[0].is_none());
}

#[test]
fn sword_hunter_wears_what_it_destroys() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWORD_HUNTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.phase == Phase::Main2 && idle(d));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2650);
    assert!(!d.players[1].graveyard.contains(&CELTIC));
}

#[test]
fn bite_shoes_changes_a_monsters_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BITE_SHOES, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    flip_summon(&mut d, 0);
    pass(&mut d);
    if !idle(&d) {
        pick(&mut d, CardRef::monster(1, 0));
    }
    play_until(&mut d, idle);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn invitation_to_a_dark_sleep_stops_a_monster_attacking() {
    let mut d = duel(&[DARK_SLEEP]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass(&mut d);
    if !idle(&d) {
        pick(&mut d, CardRef::monster(1, 0));
    }
    play_until(&mut d, idle);
    to_opponent_battle(&mut d);
    assert!(!can_attack(&d, 0));
    assert!(can_attack(&d, 1));
}

#[test]
fn hayabusa_knight_attacks_twice() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HAYABUSA, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, idle);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, idle);
    assert!(!can_attack(&d, 0));
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn bombardment_beetle_destroys_a_face_down_effect_monster() {
    for (id, gone) in [(MAN_EATER, true), (CELTIC, false)] {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, BOMBARDMENT, Position::FaceDownDefense);
        place(&mut d, 1, 0, id, Position::FaceDownDefense);
        flip_summon(&mut d, 0);
        pass(&mut d);
        if !idle(&d) {
            pick(&mut d, CardRef::monster(1, 0));
        }
        play_until(&mut d, idle);
        assert_eq!(d.players[1].monsters[0].is_none(), gone, "{id}");
        if !gone {
            assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
        }
    }
}

#[test]
fn four_starred_ladybug_destroys_level_4_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LADYBUG, Position::FaceDownDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    flip_summon(&mut d, 0);
    play_until(&mut d, idle);
    assert!(d.players[1].monsters[0].is_none());
    assert!(d.players[1].monsters[1].is_some());
}

#[test]
fn vampire_baby_summons_what_it_destroyed() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, VAMPIRE_BABY, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAN_EATER, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.phase == Phase::Main2 && idle(d));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == MAN_EATER));
}

#[test]
fn mad_sword_beast_pierces() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAD_SWORD, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert_eq!(d.players[1].lp, 8000 - 600);
}

#[test]
fn goblin_attack_force_rests_after_attacking() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GOBLIN_FORCE, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.phase == Phase::Main2 && idle(d));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Main1 && idle(d));
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }), "locked through your next turn");
}

#[test]
fn the_fiend_megacyber_summons_itself_when_outnumbered() {
    let mut d = duel(&[MEGACYBER]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    assert!(has_activation(&d, CardRef::hand(0, 0)));
    activate(&mut d, MEGACYBER, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().next().map(|m| m.card), Some(MEGACYBER));
    assert!(!d.players[0].normal_summoned_this_turn);
}

#[test]
fn gearfried_destroys_equips() {
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, GEARFRIED, Position::FaceUpAttack);
    activate(&mut d, LEGENDARY_SWORD, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].graveyard.contains(&LEGENDARY_SWORD));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800);
}

#[test]
fn bubonic_vermin_sets_another_from_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BUBONIC, Position::FaceDownDefense);
    d.players[0].deck.insert(0, BUBONIC);
    flip_summon(&mut d, 0);
    pass(&mut d);
    if !idle(&d) {
        first(&mut d);
    }
    play_until(&mut d, idle);
    let set: Vec<&FieldCard> = d.players[0].monsters.iter().flatten().filter(|m| m.card == BUBONIC).collect();
    assert_eq!(set.len(), 2);
    assert!(set.iter().any(|m| m.position == Position::FaceDownDefense));
}

#[test]
fn thousand_eyes_restrict_absorbs_a_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TER, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let ter = CardRef::monster(0, 0);
    d.apply(Action::Activate { source: ter, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass(&mut d);
    assert!(d.players[1].monsters[0].is_none());
    assert_eq!((d.atk(ter), d.def(ter)), (3000, 2500));
    assert!(!has_activation(&d, ter), "only while it has none");
    to_battle(&mut d);
    assert!(!can_attack(&d, 1), "other monsters can't attack");
    assert!(can_attack(&d, 0));
}

#[test]
fn thousand_eyes_restrict_loses_its_equip_instead_of_itself() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    let ter = CardRef::monster(0, 0);
    d.apply(Action::Activate { source: ter, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass(&mut d);
    assert_eq!(d.atk(ter), 1200);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    play_until(&mut d, idle);
    assert_eq!(d.card_at(ter), Some(TER), "the equipped monster was destroyed instead");
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    assert_eq!(d.players[0].lp, 8000 - 1800);
}

#[test]
fn thousand_eyes_restrict_fuses_from_relinquished() {
    const POLY: CardId = 24094653;
    const RELINQUISHED: CardId = 64631466;
    let mut d = duel(&[POLY, RELINQUISHED, TEIDOL]);
    d.players[0].extra = vec![TER];
    let idx = d.players[0].hand.iter().position(|&c| c == POLY).unwrap();
    d.apply(Action::Activate {
        source: CardRef::hand(0, idx),
        targets: vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)],
    })
    .unwrap();
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| m.card), Some(TER));
}

#[test]
fn the_ai_declares_what_hurts_the_opponent() {
    use duel_core::ai::{Agent, RuleAgent};
    let mut ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack); // DARK
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack); // LIGHT
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack); // EARTH
    set_card(&mut d, 0, 0, EARTHSHAKER);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    let mut labels = Vec::new();
    while let PromptKind::Declare { .. } = d.prompt().kind {
        let a = ai.choose(&d, &d.legal_actions());
        let Action::Declare { value } = a else { panic!("{a:?}") };
        labels.push(d.declare_options().into_iter().find(|(v, _)| *v == value).unwrap().1);
        d.apply(a).unwrap();
    }
    assert_eq!(labels.len(), 3);
    assert!(!labels[..2].contains(&"DARK".to_string()), "never its own: {labels:?}");
    assert!(labels[..2].contains(&"LIGHT".to_string()) && labels[..2].contains(&"EARTH".to_string()), "{labels:?}");
}
