//! OCG Booster 2 as YGOScript: `core/scripts/series1/booster2/booster2.ygo`
//! (6 Equip Spells, Soul of the Pure, Ookazi, The Inexperienced Spy; the rest
//! of the set is Normal Monsters).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const SWORD_OF_DARK_DESTRUCTION: CardId = 37120512;
const ELFS_LIGHT: CardId = 39897277;
const STEEL_SHELL: CardId = 2370081;
const INVIGORATION: CardId = 98374133;
const BURNING_SPEAR: CardId = 18937875;
const GUST_FAN: CardId = 55321970;
const SOUL_OF_THE_PURE: CardId = 47852924;
const OOKAZI: CardId = 19523799;
const THE_INEXPERIENCED_SPY: CardId = 81820689;
const DARK_PIERCING_LIGHT: CardId = 45895206;

const MABARREL: CardId = 98795934; // DARK 1700/1400
const ROGUE_DOLL: CardId = 91939608; // LIGHT 1600/1000
const AKIHIRON: CardId = 36904469; // WATER 1700/1400
const GIANT_FLEA: CardId = 41762634; // EARTH 1500/1200
const RYU_RAN: CardId = 2964201; // FIRE 2200/2600
const BAT: CardId = 72076281; // WIND 300/350
const SILVER_FANG: CardId = 90357090; // EARTH 1200/800
const KAGEMUSHA: CardId = 15401633;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is empty.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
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
fn each_equip_gives_400_atk_and_takes_200_def_from_its_attribute_only() {
    for (equip, fits, other) in [
        (SWORD_OF_DARK_DESTRUCTION, MABARREL, ROGUE_DOLL),
        (ELFS_LIGHT, ROGUE_DOLL, MABARREL),
        (STEEL_SHELL, AKIHIRON, MABARREL),
        (INVIGORATION, GIANT_FLEA, MABARREL),
        (BURNING_SPEAR, RYU_RAN, MABARREL),
        (GUST_FAN, BAT, MABARREL),
    ] {
        assert_eq!(db().get(equip).unwrap().effects.len(), 1, "{equip}");
        let mut d = duel(&[equip]);
        place(&mut d, 0, 0, fits, Position::FaceUpAttack);
        place(&mut d, 0, 1, other, Position::FaceUpAttack);
        place(&mut d, 1, 0, fits, Position::FaceUpAttack);
        place(&mut d, 1, 1, fits, Position::FaceDownDefense);
        let (mine, theirs) = (CardRef::monster(0, 0), CardRef::monster(1, 0));
        // A face-up monster of its Attribute, on either field.
        let opts = options(&d, equip);
        assert!(opts.len() == 2 && opts.contains(&vec![mine]) && opts.contains(&vec![theirs]), "{equip}: {opts:?}");
        let (atk, def) = (d.atk(mine), d.def(mine));
        activate(&mut d, equip, vec![mine]);
        assert_eq!((d.atk(mine), d.def(mine)), (atk + 400, def - 200), "{equip}");
        assert_eq!(d.players[0].spell_traps.iter().flatten().find(|s| s.card == equip).and_then(|s| s.equipped_to), d.tracked(mine));
        assert_eq!(d.atk(CardRef::monster(0, 1)), d.card(other).unwrap().atk);
        // It leaves with the monster, and the change with it.
        d.players[0].monsters[0] = None;
        assert_eq!((d.atk(theirs), d.def(theirs)), (d.card(fits).unwrap().atk, d.card(fits).unwrap().def));
    }
    // Nothing of its Attribute face-up: it can't be activated.
    let mut d = duel(&[GUST_FAN]);
    place(&mut d, 0, 0, MABARREL, Position::FaceUpAttack);
    place(&mut d, 0, 1, BAT, Position::FaceDownDefense);
    assert!(options(&d, GUST_FAN).is_empty());
}

#[test]
fn soul_of_the_pure_gains_800_lp() {
    assert_eq!(db().get(SOUL_OF_THE_PURE).unwrap().effects.len(), 1);
    let mut d = duel(&[SOUL_OF_THE_PURE]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, SOUL_OF_THE_PURE, vec![]);
    assert_eq!(d.players[0].lp, lp0 + 800);
    assert_eq!(d.players[1].lp, lp1);
    assert!(d.players[0].graveyard.contains(&SOUL_OF_THE_PURE));
}

#[test]
fn ookazi_inflicts_800_damage_to_the_opponent() {
    assert_eq!(db().get(OOKAZI).unwrap().effects.len(), 1);
    let mut d = duel(&[OOKAZI]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, lp1 - 800);
    assert_eq!(d.players[0].lp, lp0);
    assert!(d.players[0].graveyard.contains(&OOKAZI));
}

#[test]
fn the_inexperienced_spy_shows_the_card_the_player_picks() {
    assert_eq!(db().get(THE_INEXPERIENCED_SPY).unwrap().effects.len(), 1);
    // An empty opponent's hand: it can't be activated.
    let d = duel(&[THE_INEXPERIENCED_SPY]);
    assert!(options(&d, THE_INEXPERIENCED_SPY).is_empty());

    let mut d = duel(&[THE_INEXPERIENCED_SPY]);
    d.players[1].hand = vec![SILVER_FANG, KAGEMUSHA].into();
    assert_eq!(options(&d, THE_INEXPERIENCED_SPY).len(), 1);
    let mut ev = activate(&mut d, THE_INEXPERIENCED_SPY, vec![]);
    // The player picks, even from 2 cards of their opponent's hand.
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    let mut options = d.pick_options();
    options.sort_by_key(|r| r.idx);
    assert_eq!(options, vec![CardRef::hand(1, 0), CardRef::hand(1, 1)]);
    ev.extend(d.apply(Action::Pick { card: CardRef::hand(1, 1) }).unwrap());
    // Only the user is shown it (ygopro's ConfirmCards): a private look.
    let looked = Event::Looked { viewer: 0, player: 1, loc: Location::Hand, card: KAGEMUSHA };
    assert!(ev.contains(&looked), "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::Revealed { .. })), "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::Looked { card: SILVER_FANG, .. })));
    assert_eq!(d.players[1].hand.to_vec(), vec![SILVER_FANG, KAGEMUSHA], "nothing moved");
    assert_eq!(d.players[1].hand.len(), 2);
    assert!(d.players[0].graveyard.contains(&THE_INEXPERIENCED_SPY));
}

#[test]
fn dark_piercing_light_flips_all_their_face_down_monsters_and_only_theirs() {
    assert_eq!(db().get(DARK_PIERCING_LIGHT).unwrap().effects.len(), 1);
    // Nothing face-down on their side: it can't be activated, whatever I control.
    let mut d = duel(&[DARK_PIERCING_LIGHT]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(options(&d, DARK_PIERCING_LIGHT).is_empty());

    let mut d = duel(&[DARK_PIERCING_LIGHT]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 1, KAGEMUSHA, Position::FaceDownDefense);
    place(&mut d, 1, 2, MABARREL, Position::FaceUpAttack);
    assert_eq!(options(&d, DARK_PIERCING_LIGHT).len(), 1);
    activate(&mut d, DARK_PIERCING_LIGHT, vec![]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.players[1].monsters[2].as_ref().unwrap().position, Position::FaceUpAttack);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense, "mine stays");
    assert!(d.players[0].graveyard.contains(&DARK_PIERCING_LIGHT));
}
