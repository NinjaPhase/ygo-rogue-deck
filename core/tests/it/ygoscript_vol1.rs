//! OCG Vol.1 as YGOScript: `core/scripts/series1/vol1/vol1.ygo`, compiled to
//! `cards.dat`, run by the engine's VM. Each card does what its JSON
//! effect did.

use duel_core::engine::PromptKind;
use duel_core::script::{self, Idents};
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");
const SCRIPTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts");

const LEGENDARY_SWORD: CardId = 61854111;
const BEAST_FANGS: CardId = 46009906;
const VIOLET_CRYSTAL: CardId = 15052462;
const BOOK_OF_SECRET_ARTS: CardId = 91595718;
const POWER_OF_KAISHIN: CardId = 77027445;
const DARK_HOLE: CardId = 53129443;
const FISSURE: CardId = 66788016;
const RED_MEDICINE: CardId = 38199696;
const SPARKS: CardId = 76103675;
const TRAP_HOLE: CardId = 4206964;

const KAGEMUSHA: CardId = 15401633; // warrior 800/400
const SILVER_FANG: CardId = 90357090; // beast 1200/800
const FIRE_REAPER: CardId = 53581214; // zombie 700/500
const NEMURIKO: CardId = 90963488; // spellcaster 800/700
const SEA_KING: CardId = 18710707; // aqua 800/700
const PETIT_DRAGON: CardId = 75356564; // dragon 600/700
const THUNDER_KID: CardId = 15510988; // thunder 700/130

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

/// The target lists the card in hand can be activated with.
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

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

#[test]
fn the_compiled_files_are_up_to_date() {
    let db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    let sources = script::read_sources(std::path::Path::new(SCRIPTS)).unwrap();
    let (dat, idx) = script::compile_sources(&sources, &Idents::from_db(&db)).unwrap_or_else(|e| panic!("{e:?}"));
    let committed = |n: &str| std::fs::read(format!("{DIR}/{n}")).unwrap();
    assert!(
        dat == committed("cards.dat") && idx == committed("cards.idx"),
        "cards.dat / cards.idx are stale: run `cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards`"
    );
}

#[test]
fn scripted_cards_load_as_shells() {
    let db = db();
    for id in [LEGENDARY_SWORD, BEAST_FANGS, VIOLET_CRYSTAL, BOOK_OF_SECRET_ARTS, POWER_OF_KAISHIN, DARK_HOLE, FISSURE, RED_MEDICINE, SPARKS, TRAP_HOLE] {
        let c = db.get(id).unwrap();
        assert_eq!(c.effects.len(), 1, "{}", c.name);
        let e = &c.effects[0];
        assert_eq!(e.script.effect, 0, "{}", c.name);
        assert!(db.script(id).is_some());
    }
    assert!(db.get(KAGEMUSHA).unwrap().effects.is_empty());
}

#[test]
fn the_disassembler_shows_the_lifted_target() {
    let db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    let idents = Idents::from_db(&db);
    let read = |n: &str| std::fs::read(format!("{DIR}/{n}")).unwrap();
    let f = script::file::DatFile::read(read("cards.dat"), read("cards.idx"), script::file::game_version()).unwrap();
    let text = script::disasm::disasm(&f, LEGENDARY_SWORD, &idents).unwrap();
    assert!(text.contains("card 61854111 (legendary_sword)"), "{text}");
    assert!(text.contains("target 1"), "{text}");
    assert!(text.contains("equip"), "{text}");
    assert!(text.contains("vol1/vol1.ygo:"), "{text}");
}

#[test]
fn each_equip_gives_300_to_its_own_type_only() {
    for (equip, fits, other) in [
        (LEGENDARY_SWORD, KAGEMUSHA, SILVER_FANG),
        (BEAST_FANGS, SILVER_FANG, KAGEMUSHA),
        (VIOLET_CRYSTAL, FIRE_REAPER, KAGEMUSHA),
        (BOOK_OF_SECRET_ARTS, NEMURIKO, KAGEMUSHA),
        (POWER_OF_KAISHIN, SEA_KING, KAGEMUSHA),
    ] {
        let mut d = duel(&[equip]);
        place(&mut d, 0, 0, fits, Position::FaceUpAttack);
        place(&mut d, 0, 1, other, Position::FaceUpAttack);
        place(&mut d, 1, 0, fits, Position::FaceUpAttack);
        place(&mut d, 1, 1, fits, Position::FaceDownDefense);
        let (mine, theirs) = (CardRef::monster(0, 0), CardRef::monster(1, 0));
        // A face-up monster of its Type, on either field.
        let opts = options(&d, equip);
        assert!(opts.len() == 2 && opts.contains(&vec![mine]) && opts.contains(&vec![theirs]), "{equip}: {opts:?}");
        let (atk, def) = (d.atk(mine), d.def(mine));
        activate(&mut d, equip, vec![mine]);
        assert_eq!((d.atk(mine), d.def(mine)), (atk + 300, def + 300), "{equip}");
        assert_eq!(d.players[0].spell_traps.iter().flatten().find(|s| s.card == equip).and_then(|s| s.equipped_to), d.tracked(mine));
        assert_eq!(d.atk(CardRef::monster(0, 1)), d.card(other).unwrap().atk);
        // It leaves with the monster, and the gain with it.
        d.players[0].monsters[0] = None;
        assert_eq!(d.atk(theirs), d.card(fits).unwrap().atk);
    }
    // Nothing to equip: it can't be activated.
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, KAGEMUSHA, Position::FaceDownDefense);
    assert!(options(&d, LEGENDARY_SWORD).is_empty());
}

#[test]
fn dark_hole_destroys_every_monster() {
    let mut d = duel(&[DARK_HOLE]);
    assert!(options(&d, DARK_HOLE).is_empty(), "no monsters: nothing to destroy");
    place(&mut d, 0, 0, KAGEMUSHA, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, FIRE_REAPER, Position::FaceDownDefense);
    assert_eq!(options(&d, DARK_HOLE), vec![Vec::<CardRef>::new()]);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 0);
    assert!(d.players[0].graveyard.contains(&DARK_HOLE) && d.players[0].graveyard.contains(&KAGEMUSHA));
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn fissure_destroys_the_lowest_face_up_atk() {
    let mut d = duel(&[FISSURE]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, PETIT_DRAGON, Position::FaceUpDefense);
    place(&mut d, 1, 2, THUNDER_KID, Position::FaceDownDefense);
    place(&mut d, 0, 0, FIRE_REAPER, Position::FaceUpAttack);
    activate(&mut d, FISSURE, vec![]);
    // Petit Dragon (600): the only one, still the player's pick (rule `pick-by-default`).
    assert_eq!(d.legal_actions(), vec![Action::Pick { card: CardRef::monster(1, 1) }]);
    d.apply(Action::Pick { card: CardRef::monster(1, 1) }).unwrap();
    // The face-down 700 and our own are left.
    assert!(d.players[1].monsters[1].is_none());
    assert_eq!(d.players[1].monster_count(), 2);
    assert_eq!(d.players[0].monster_count(), 1);
}

#[test]
fn fissure_asks_which_on_a_tie() {
    let mut d = duel(&[FISSURE]);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, KAGEMUSHA, Position::FaceUpAttack);
    activate(&mut d, FISSURE, vec![]);
    assert_eq!(d.prompt().player, 0);
    assert!(matches!(d.prompt().kind, PromptKind::Pick { card: FISSURE }), "{:?}", d.prompt());
    let picks: Vec<CardRef> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect();
    assert_eq!(picks, vec![CardRef::monster(1, 0), CardRef::monster(1, 2)]);
    d.apply(Action::Pick { card: CardRef::monster(1, 2) }).unwrap();
    assert!(d.players[1].monsters[2].is_none());
    assert!(d.players[1].monsters[0].is_some() && d.players[1].monsters[1].is_some());
    assert!(d.players[0].graveyard.contains(&FISSURE));
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn red_medicine_and_sparks() {
    let mut d = duel(&[RED_MEDICINE, SPARKS]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, RED_MEDICINE, vec![]);
    assert_eq!(d.players[0].lp, lp0 + 500);
    activate(&mut d, SPARKS, vec![]);
    assert_eq!(d.players[1].lp, lp1 - 200);
    assert_eq!(d.players[0].lp, lp0 + 500);
    assert!(d.players[0].graveyard.contains(&RED_MEDICINE) && d.players[0].graveyard.contains(&SPARKS));
}

#[test]
fn trap_hole_answers_a_summon_of_1000_or_more_atk() {
    for (monster, fires) in [(SILVER_FANG, true), (KAGEMUSHA, false)] {
        let mut d = duel(&[monster]);
        d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        let zone = (0..5).find(|&z| d.players[0].monsters[z].is_some()).unwrap();
        let summoned = CardRef::monster(0, zone);
        let trap = Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![summoned] };
        let offered = d.legal_actions().contains(&trap);
        assert_eq!(offered, fires, "{monster}");
        if fires {
            let ev = d.apply(trap).unwrap();
            assert!(ev.iter().any(|e| matches!(e, Event::Activate { targets, .. } if targets == &vec![summoned])));
            assert_eq!(d.players[0].monster_count(), 0);
            assert!(d.players[0].graveyard.contains(&SILVER_FANG));
            assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
        } else {
            assert!(d.players[0].monsters[zone].is_some());
        }
    }
}

/// `when(summoned($opp, NORMAL | FLIP))`: the engine's summon trigger,
/// kept off Special Summons.
#[test]
fn trap_hole_is_for_normal_and_flip_summons() {
    let db = db();
    let e = &db.get(TRAP_HOLE).unwrap().effects[0];
    assert_eq!(e.trigger, duel_core::effects::Trigger::MonsterSummoned);
    assert_eq!(e.special_summon, Some(false));
}

/// `target(..., select = true)` on the equips: the pick is shown even with
/// one monster to equip (`Choice::select`); Trap Hole's isn't.
#[test]
fn equips_always_ask_for_their_monster() {
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, KAGEMUSHA, Position::FaceUpAttack);
    let choices = d.choices(hand_ref(&d, LEGENDARY_SWORD));
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].min, 1);
    // The lone monster is on the field: the player is always shown it
    // (rule `pick-by-default`), so the script needs no `select = true` (rule `select-flag-for-deck-picks`).
    assert_eq!(options(&d, LEGENDARY_SWORD), vec![vec![CardRef::monster(0, 0)]]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    assert!(d.choices(CardRef::spell_trap(1, 0)).iter().all(|c| !c.select));
}
