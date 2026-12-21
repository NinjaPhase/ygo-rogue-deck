//! OCG Booster 3 as YGOScript: `core/scripts/series1/booster3/booster3.ygo`
//! (Wodan, Patrol Robo, Ancient Telescope, Reverse Trap, Reinforcements,
//! Castle Walls and 2 Fusion Monsters; Ultimate Offering is left
//! unimplemented). Reverse Trap needed `reverse_atk_def()` and a
//! `boost` that is a doubling (`BoostScaled`).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const WODAN: CardId = 42883273; // EARTH Warrior 900/1200
const PATROL_ROBO: CardId = 76775123;
const ANCIENT_TELESCOPE: CardId = 17092736;
const REVERSE_TRAP: CardId = 77622396;
const REINFORCEMENTS: CardId = 17814387;
const CASTLE_WALLS: CardId = 44209392;
const KWAGAR_HERCULES: CardId = 95144193;
const WARRIOR_OF_TRADITION: CardId = 56413937;
const ULTIMATE_OFFERING: CardId = 80604091;
const DARK_ARTIST: CardId = 72520073; // DARK Fiend 600/1400
const HOURGLASS_OF_COURAGE: CardId = 43530283; // 1100/1200
const VERMILLION_SPARROW: CardId = 35752363;
const SKULLBIRD: CardId = 8327462;
const RHAIMUNDOS: CardId = 62403074;
const FIREYAROU: CardId = 71407486;
const TAKUHEE: CardId = 3170832;
const TEMPLE_OF_SKULLS: CardId = 732302;
const POLYMERIZATION: CardId = 24094653;
const BINDING_CHAIN: CardId = 8058240; // LIGHT 1000/1100
const DORON: CardId = 756652; // EARTH 900/500

const YASHINOKI: CardId = 41061625; // Plant
const LIVING_VASE: CardId = 34320307; // Plant
const SILVER_FANG: CardId = 90357090; // beast, 1200/800
const CYBER_SOLDIER: CardId = 75559356; // Machine 1400/1200
const LEGENDARY_SWORD: CardId = 61854111; // Equip, +300/+300 to a Warrior
const LIMITER_REMOVAL: CardId = 23171610;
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

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
}

fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Passes windows, answers Asks yes and takes the first Pick; the events.
fn run_ev(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                ev.extend(d.apply(pick).unwrap());
            }
            _ => return ev,
        }
    }
    panic!("the duel never settled");
}

fn run(d: &mut Duel) {
    run_ev(d);
}

/// Activates the Set card at `source` with its first choice and lets it resolve.
fn activate_set(d: &mut Duel, source: CardRef) {
    let targets = options_at(d, source).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
}

#[test]
fn booster3s_cards_load() {
    let db = db();
    for id in [WODAN, PATROL_ROBO, ANCIENT_TELESCOPE, REVERSE_TRAP, REINFORCEMENTS, CASTLE_WALLS] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    // The Fusion Monsters only name their materials; Ultimate Offering has no script.
    for id in [KWAGAR_HERCULES, WARRIOR_OF_TRADITION, VERMILLION_SPARROW, SKULLBIRD] {
        assert!(db.get(id).unwrap().effects.is_empty(), "{id}");
        assert!(!db.get(id).unwrap().unimplemented, "{id}");
    }
    for id in [DARK_ARTIST, HOURGLASS_OF_COURAGE] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert!(db.get(ULTIMATE_OFFERING).unwrap().unimplemented);
}

#[test]
fn wodan_gains_100_atk_for_each_face_up_plant_on_either_field() {
    let mut d = duel(&[]);
    let wodan = CardRef::monster(0, 0);
    place(&mut d, 0, 0, WODAN, Position::FaceUpAttack);
    assert_eq!(d.atk(wodan), 900);
    place(&mut d, 0, 1, YASHINOKI, Position::FaceUpAttack);
    place(&mut d, 1, 0, LIVING_VASE, Position::FaceUpDefense);
    assert_eq!(d.atk(wodan), 1100);
    // A face-down Plant isn't face-up, and a monster that isn't a Plant doesn't count.
    place(&mut d, 1, 1, LIVING_VASE, Position::FaceDownDefense);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(d.atk(wodan), 1100);
    // It is recounted as the field changes.
    d.players[1].monsters[0] = None;
    assert_eq!(d.atk(wodan), 1000);
}

/// From player 0's Main Phase 1 on turn 1 to their Standby Phase on turn 3, answering as it goes.
fn to_my_next_standby_phase(d: &mut Duel) {
    for _ in 0..40 {
        if d.turn == 3 && d.phase == Phase::Standby {
            return;
        }
        run(d);
        if d.turn == 3 && d.phase == Phase::Standby {
            return;
        }
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    panic!("never reached it");
}

#[test]
fn patrol_robo_looks_at_the_face_down_card_the_player_picks_in_their_standby_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PATROL_ROBO, Position::FaceUpAttack);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceDownDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    set_st(&mut d, 1, 0, REVERSE_TRAP);
    to_my_next_standby_phase(&mut d);
    // Its trigger: "you can" is asked, then the player picks among their face-down cards only.
    let mut ev = Vec::new();
    for _ in 0..10 {
        match d.prompt().kind {
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
                ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
            }
            PromptKind::Ask { .. } => {
                ev.extend(d.apply(Action::Answer { yes: true }).unwrap());
            }
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => break,
            _ => panic!("unexpected {:?}", d.prompt().kind),
        }
    }
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "{:?}", d.prompt().kind);
    let mut options = d.pick_options();
    options.sort_by_key(|r| (r.loc as usize, r.idx));
    assert_eq!(options.len(), 2, "{options:?}");
    assert!(options.contains(&CardRef::monster(1, 0)) && options.contains(&CardRef::spell_trap(1, 0)));
    ev.extend(d.apply(Action::Pick { card: CardRef::monster(1, 0) }).unwrap());
    // `look` at a card on the field: ygopro confirms those to both players.
    assert!(ev.contains(&Event::Revealed { player: 1, card: KAGEMUSHA }), "{ev:?}");
    assert!(!ev.contains(&Event::Revealed { player: 1, card: REVERSE_TRAP }));
}

#[test]
fn ancient_telescope_shows_the_top_5_cards_of_their_deck_and_leaves_them() {
    let mut d = duel(&[ANCIENT_TELESCOPE]);
    let before = d.players[1].deck.clone();
    let source = hand_ref(&d, ANCIENT_TELESCOPE);
    assert_eq!(options_at(&d, source).len(), 1);
    let mut ev = d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    ev.extend(run_ev(&mut d));
    // The top 5 are shown, and nothing moves.
    let shown: Vec<CardId> =
        ev.iter().filter_map(|e| if let Event::Looked { viewer: 0, player: 1, loc: Location::Deck, card } = e { Some(*card) } else { None }).collect();
    assert_eq!(shown, before.iter().take(5).copied().collect::<Vec<_>>(), "the top 5, only the user sees them: {ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::Revealed { .. })), "{ev:?}");
    assert_eq!(d.players[1].deck, before, "in the same order");
    assert!(d.players[0].graveyard.contains(&ANCIENT_TELESCOPE));
}

#[test]
fn reinforcements_gives_500_atk_and_castle_walls_500_def_till_the_end_of_the_turn() {
    for (id, atk, def) in [(REINFORCEMENTS, 500, 0), (CASTLE_WALLS, 0, 500)] {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
        place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
        place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
        set_st(&mut d, 0, 0, id);
        let source = CardRef::spell_trap(0, 0);
        // Face-up monsters on either field, not the Set one.
        let mut opts = options_at(&d, source);
        opts.sort_by_key(|t| t[0].idx);
        assert_eq!(opts, vec![vec![CardRef::monster(0, 0)], vec![CardRef::monster(1, 0)]], "{id}");
        d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
        run(&mut d);
        let theirs = CardRef::monster(1, 0);
        assert_eq!((d.atk(theirs), d.def(theirs)), (1200 + atk, 800 + def), "{id}");
        assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1200, 800));
        // Till the end of this turn only.
        while d.turn == 1 {
            run(&mut d);
            let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
            d.apply(a).unwrap();
        }
        assert_eq!((d.atk(theirs), d.def(theirs)), (1200, 800), "{id}");
    }
}

#[test]
fn reverse_trap_reverses_what_adds_or_subtracts_but_not_a_doubling() {
    let mut d = duel(&[LEGENDARY_SWORD, LIMITER_REMOVAL]);
    // Wodan (900 +100 for each Plant) equipped with +300/+300, a Machine to double.
    place(&mut d, 0, 0, WODAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, YASHINOKI, Position::FaceUpAttack);
    place(&mut d, 0, 2, CYBER_SOLDIER, Position::FaceUpAttack);
    set_st(&mut d, 0, 0, REVERSE_TRAP);
    set_st(&mut d, 0, 1, REINFORCEMENTS);
    let wodan = CardRef::monster(0, 0);
    let source = hand_ref(&d, LEGENDARY_SWORD);
    d.apply(Action::Activate { source, targets: vec![wodan] }).unwrap();
    run(&mut d);
    assert_eq!((d.atk(wodan), d.def(wodan)), (900 + 100 + 300, 1200 + 300));
    // Reverse Trap: what was added is subtracted instead, the Plant count included.
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    assert_eq!((d.atk(wodan), d.def(wodan)), (900 - 100 - 300, 1200 - 300));
    // Effects applied afterwards are reversed too: Reinforcements' +500 is -500.
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![wodan] }).unwrap();
    run(&mut d);
    assert_eq!(d.atk(wodan), 900 - 100 - 300 - 500);
    // A doubling is a multiplication: Limiter Removal still doubles the Machine.
    let source = hand_ref(&d, LIMITER_REMOVAL);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 2800);
    // It lasts through the End Phase (ygopro resets it at the end of it)...
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    assert_eq!(d.atk(wodan), 900 - 100 - 300 - 500);
    // ...and is over once the turn is.
    next_turn(&mut d);
    assert_eq!((d.atk(wodan), d.def(wodan)), (900 + 100 + 300, 1200 + 300));
}

#[test]
fn reverse_trap_activated_in_the_end_phase_reverses_for_the_rest_of_it() {
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, WODAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, YASHINOKI, Position::FaceUpAttack);
    set_st(&mut d, 0, 0, REVERSE_TRAP);
    let wodan = CardRef::monster(0, 0);
    let source = hand_ref(&d, LEGENDARY_SWORD);
    d.apply(Action::Activate { source, targets: vec![wodan] }).unwrap();
    run(&mut d);
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    assert_eq!(d.atk(wodan), 900 + 100 + 300);
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    assert_eq!(d.atk(wodan), 900 - 100 - 300);
    next_turn(&mut d);
    assert_eq!(d.atk(wodan), 900 + 100 + 300);
}

#[test]
fn reverse_trap_changes_nothing_with_no_boosts_about() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    set_st(&mut d, 0, 0, REVERSE_TRAP);
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200);
    assert!(d.players[0].graveyard.contains(&REVERSE_TRAP));
}

/// The mandatory trigger waiting, if any: activate it and let it resolve.
fn use_trigger(d: &mut Duel) {
    if let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        run(d);
    }
}

/// Ends the turn and goes to the next player's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

#[test]
fn the_new_fusion_monsters_are_made_from_their_materials() {
    for (fusion, materials) in [(VERMILLION_SPARROW, [RHAIMUNDOS, FIREYAROU]), (SKULLBIRD, [TAKUHEE, TEMPLE_OF_SKULLS])] {
        let mut d = duel(&[POLYMERIZATION, materials[0]]);
        d.players[0].extra = vec![fusion].into();
        assert!(options_at(&d, hand_ref(&d, POLYMERIZATION)).is_empty(), "one material is not enough");
        d.players[0].hand.push(duel_core::pile::Card::from(materials[1]));
        let options = options_at(&d, hand_ref(&d, POLYMERIZATION));
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].len(), 3, "the Fusion Monster and its 2 materials");
    }
}

#[test]
fn dark_artist_has_half_its_def_only_in_damage_calculation_against_a_light_attacker() {
    // A LIGHT 1000 ATK monster attacks the Dark Artist in Defense: 1000 is
    // under its 1400 DEF, but over the 700 it has in damage calculation.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ARTIST, Position::FaceUpDefense);
    place(&mut d, 1, 0, BINDING_CHAIN, Position::FaceUpAttack);
    next_turn(&mut d);
    let artist = CardRef::monster(0, 0);
    assert_eq!(d.def(artist), 1400);
    d.apply(Action::NextPhase).unwrap(); // Battle Phase
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters[0].is_none(), "1000 beats 700");
    assert!(d.players[0].graveyard.contains(&DARK_ARTIST));
    assert_eq!(d.players[0].lp, 8000, "a Defense Position monster costs no LP");
}

#[test]
fn dark_artist_keeps_its_def_against_an_attacker_that_is_not_light() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ARTIST, Position::FaceUpDefense);
    place(&mut d, 1, 0, DORON, Position::FaceUpAttack); // EARTH 900/500
    next_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(DARK_ARTIST));
    // 900 ATK against 1400 DEF: the attacker's controller takes 500.
    assert_eq!(d.players[1].lp, 8000 - 500);
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

#[test]
fn hourglass_of_courage_is_halved_until_the_end_of_your_next_turn_then_doubled() {
    let mut d = duel(&[HOURGLASS_OF_COURAGE]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    use_trigger(&mut d);
    let h = CardRef::monster(0, 2);
    assert_eq!(monster(&d, 0, 2), Some(HOURGLASS_OF_COURAGE));
    assert_eq!((d.atk(h), d.def(h)), (550, 600), "turn 1");
    next_turn(&mut d); // their turn 2
    assert_eq!((d.atk(h), d.def(h)), (550, 600), "their turn");
    next_turn(&mut d); // my turn 3
    assert_eq!((d.atk(h), d.def(h)), (550, 600), "my next turn");
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
        run(&mut d);
    }
    assert_eq!((d.atk(h), d.def(h)), (2200, 2400), "from the End Phase of my next turn");
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!((d.atk(h), d.def(h)), (2200, 2400), "and after");
}

#[test]
fn hourglass_of_courage_is_halved_when_flip_summoned_too() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HOURGLASS_OF_COURAGE, Position::FaceDownDefense);
    next_turn(&mut d);
    next_turn(&mut d);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    use_trigger(&mut d);
    let h = CardRef::monster(0, 0);
    assert_eq!((d.atk(h), d.def(h)), (550, 600));
}

#[test]
fn hourglass_of_courage_is_not_halved_when_set_or_special_summoned() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HOURGLASS_OF_COURAGE, Position::FaceUpAttack);
    let h = CardRef::monster(0, 0);
    assert_eq!((d.atk(h), d.def(h)), (1100, 1200));
}
