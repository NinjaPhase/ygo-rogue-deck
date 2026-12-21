//! OCG Vol.3 as YGOScript: `core/scripts/series1/vol3/vol3.ygo`. Beyond Vol.2:
//! FLIP effects (`when(flipped(this))`), `draw`, `return_to_hand`,
//! `banish`, `change_position`, `defense_position`, and `up_to` targets.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const MAN_EATER_BUG: CardId = 54652250;
const HANE_HANE: CardId = 7089711;
const SKELENGEL: CardId = 60694662;
const ARMED_NINJA: CardId = 9076207;
const REAPER_OF_THE_CARDS: CardId = 33066139;
const SILVER_BOW_AND_ARROW: CardId = 1557499;
const DRAGON_TREASURE: CardId = 1435851;
const ELECTRO_WHIP: CardId = 37820550;
const MYSTICAL_MOON: CardId = 36607978;
const FOLLOW_WIND: CardId = 98252586;
const STOP_DEFENSE: CardId = 63102017;
const POT_OF_GREED: CardId = 55144522;
const GRAVEDIGGER_GHOUL: CardId = 82542267;

const SPIRIT_OF_THE_HARP: CardId = 80770678; // fairy
const CURSE_OF_DRAGON: CardId = 28279543; // dragon
const THUNDER_KID: CardId = 15510988; // thunder
const SOLITUDE: CardId = 84794011; // beast-warrior
const TYHONE: CardId = 72842870; // winged beast
const KAGEMUSHA: CardId = 15401633; // warrior
const TRAP_HOLE: CardId = 4206964;
const FINAL_FLAME: CardId = 73134081;
const SILVER_FANG: CardId = 90357090;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
}

fn options(d: &Duel, id: CardId) -> Vec<Vec<CardRef>> {
    let source = hand_ref(d, id);
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Flip Summon player 0's Set monster in zone 0: its FLIP effect asks for
/// targets. Returns the target lists it offers.
fn flip(d: &mut Duel) -> Vec<Vec<CardRef>> {
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if source == CardRef::monster(0, 0) => Some(targets),
            _ => None,
        })
        .collect()
}

fn use_flip(d: &mut Duel, targets: Vec<CardRef>) {
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets }).unwrap();
    // The opponent may answer (a Set Trap Hole answers the Flip Summon):
    // they don't.
    while matches!(d.prompt().kind, duel_core::engine::PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn vol3s_cards_load_as_shells() {
    let db = db();
    let all = [
        MAN_EATER_BUG, HANE_HANE, SKELENGEL, ARMED_NINJA, REAPER_OF_THE_CARDS, SILVER_BOW_AND_ARROW, DRAGON_TREASURE, ELECTRO_WHIP,
        MYSTICAL_MOON, FOLLOW_WIND, STOP_DEFENSE, POT_OF_GREED, GRAVEDIGGER_GHOUL,
    ];
    for id in all {
        let c = db.get(id).unwrap();
        assert_eq!(c.effects.len(), 1, "{}", c.name);
        assert!(db.script(id).is_some(), "{}", c.name);
    }
    // `when(flipped(this))` is the engine's FLIP trigger.
    for id in [MAN_EATER_BUG, HANE_HANE, SKELENGEL, ARMED_NINJA, REAPER_OF_THE_CARDS] {
        assert_eq!(db.get(id).unwrap().effects[0].trigger, duel_core::effects::Trigger::Flip);
    }
}

#[test]
fn man_eater_bug_destroys_any_monster_even_itself() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    let opts = flip(&mut d);
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: CardRef::monster(0, 0) });
    assert!(opts.contains(&vec![CardRef::monster(1, 0)]) && opts.contains(&vec![CardRef::monster(0, 0)]), "{opts:?}");
    use_flip(&mut d, vec![CardRef::monster(1, 0)]);
    assert!(d.players[1].monsters[0].is_none() && d.players[1].graveyard.contains(&KAGEMUSHA));
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn hane_hane_returns_a_monster_to_its_owners_hand() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HANE_HANE, Position::FaceDownDefense);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    flip(&mut d);
    let hand = d.players[1].hand.len();
    use_flip(&mut d, vec![CardRef::monster(1, 0)]);
    assert!(d.players[1].monsters[0].is_none());
    assert_eq!(d.players[1].hand.len(), hand + 1);
    assert!(d.players[1].hand.contains(&KAGEMUSHA));
}

#[test]
fn skelengel_and_pot_of_greed_draw() {
    let mut d = duel(&[POT_OF_GREED]);
    place(&mut d, 0, 0, SKELENGEL, Position::FaceDownDefense);
    let hand = d.players[0].hand.len();
    assert_eq!(flip(&mut d), vec![Vec::<CardRef>::new()]);
    use_flip(&mut d, vec![]);
    assert_eq!(d.players[0].hand.len(), hand + 1);
    activate(&mut d, POT_OF_GREED, vec![]);
    assert_eq!(d.players[0].hand.len(), hand + 1 - 1 + 2);
}

#[test]
fn armed_ninja_and_reaper_destroy_their_kind_only() {
    for (flipper, hits, misses) in [(ARMED_NINJA, FINAL_FLAME, TRAP_HOLE), (REAPER_OF_THE_CARDS, TRAP_HOLE, FINAL_FLAME)] {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, flipper, Position::FaceDownDefense);
        d.players[1].spell_traps[0] = Some(FieldCard::new(hits, Position::FaceDownDefense, 0));
        d.players[1].spell_traps[1] = Some(FieldCard::new(misses, Position::FaceDownDefense, 0));
        let opts = flip(&mut d);
        assert_eq!(opts.len(), 2, "{flipper}: {opts:?}");
        use_flip(&mut d, vec![CardRef::spell_trap(1, 1)]);
        assert!(d.players[1].spell_traps[1].is_some(), "{flipper}: the other kind stays");
        let mut d = duel(&[]);
        place(&mut d, 0, 0, flipper, Position::FaceDownDefense);
        d.players[1].spell_traps[0] = Some(FieldCard::new(hits, Position::FaceDownDefense, 0));
        flip(&mut d);
        use_flip(&mut d, vec![CardRef::spell_trap(1, 0)]);
        assert!(d.players[1].spell_traps[0].is_none() && d.players[1].graveyard.contains(&hits), "{flipper}");
    }
}

#[test]
fn each_vol3_equip_gives_300_to_its_own_type() {
    for (equip, fits) in [
        (SILVER_BOW_AND_ARROW, SPIRIT_OF_THE_HARP),
        (DRAGON_TREASURE, CURSE_OF_DRAGON),
        (ELECTRO_WHIP, THUNDER_KID),
        (MYSTICAL_MOON, SOLITUDE),
        (FOLLOW_WIND, TYHONE),
    ] {
        let mut d = duel(&[equip]);
        place(&mut d, 0, 0, fits, Position::FaceUpAttack);
        place(&mut d, 0, 1, KAGEMUSHA, Position::FaceUpAttack);
        let mine = CardRef::monster(0, 0);
        assert_eq!(options(&d, equip), vec![vec![mine]], "{equip}");
        let atk = d.atk(mine);
        activate(&mut d, equip, vec![mine]);
        assert_eq!(d.atk(mine), atk + 300, "{equip}");
    }
}

#[test]
fn stop_defense_turns_a_defense_position_monster_to_attack() {
    let mut d = duel(&[STOP_DEFENSE]);
    assert!(options(&d, STOP_DEFENSE).is_empty());
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    place(&mut d, 1, 1, TYHONE, Position::FaceUpDefense);
    place(&mut d, 1, 2, SOLITUDE, Position::FaceDownDefense);
    let opts = options(&d, STOP_DEFENSE);
    assert_eq!(opts.len(), 2, "{opts:?}");
    assert!(!opts.contains(&vec![CardRef::monster(1, 0)]));
    activate(&mut d, STOP_DEFENSE, vec![CardRef::monster(1, 2)]);
    assert_eq!(d.players[1].monsters[2].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn gravedigger_ghoul_banishes_up_to_2_of_their_monsters() {
    let mut d = duel(&[GRAVEDIGGER_GHOUL]);
    assert!(options(&d, GRAVEDIGGER_GHOUL).is_empty(), "nothing in their GY");
    d.players[1].graveyard = vec![KAGEMUSHA, FINAL_FLAME, TYHONE, SOLITUDE].into();
    d.players[0].graveyard = vec![THUNDER_KID].into();
    let g = |i| CardRef::new(1, Location::Grave, i);
    let opts = options(&d, GRAVEDIGGER_GHOUL);
    // 3 monsters: 3 lists of one, 3 of two; never the Spell, never ours.
    assert_eq!(opts.len(), 6, "{opts:?}");
    assert!(opts.contains(&vec![g(0)]) && opts.contains(&vec![g(0), g(2)]));
    assert!(!opts.iter().any(|o| o.contains(&g(1))));
    let choices = d.choices(hand_ref(&d, GRAVEDIGGER_GHOUL));
    assert!(choices[0].min == 1 && choices[0].max == Some(2));
    activate(&mut d, GRAVEDIGGER_GHOUL, vec![g(0), g(3)]);
    assert_eq!(d.players[1].graveyard, vec![FINAL_FLAME, TYHONE]);
    assert!(d.players[1].banished.contains(&KAGEMUSHA) && d.players[1].banished.contains(&SOLITUDE));
}
