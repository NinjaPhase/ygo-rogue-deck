//! OCG Booster 4 as YGOScript: `core/scripts/series1/booster4/booster4.ygo`
//! (The Wicked Worm Beast, Cockroach Knight, Graceful Charity, Call of the
//! Grave, Zone Eater, Swordsman from a Distant Land, Karakuri Spider, the
//! 5 destroy-by-Type Spells, White Hole and 2 Fusion Monsters). Zone Eater
//! needed `attacked_monster(this)` and `destroy_at` counting both players'
//! End Phases; White Hole `cannot_be_destroyed_by_answered(players)`.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const THE_WICKED_WORM_BEAST: CardId = 6285791;
const COCKROACH_KNIGHT: CardId = 33413638;
const GRACEFUL_CHARITY: CardId = 79571449;
const WHITE_HOLE: CardId = 43487744;
const CALL_OF_THE_GRAVE: CardId = 16970158;

const SILVER_FANG: CardId = 90357090; // beast, 1200/800
const SUMMONED_SKULL: CardId = 70781052;
const MONSTER_REBORN: CardId = 83764718;
const DARK_HOLE: CardId = 53129443;
const ZONE_EATER: CardId = 86100785;
const SWORDSMAN_FROM_A_DISTANT_LAND: CardId = 85255550;
const KARAKURI_SPIDER: CardId = 45688586;
const AQUA_DRAGON: CardId = 86164529;
const MAN_EATING_BLACK_SHARK: CardId = 80727036;
const WARRIOR_ELIMINATION: CardId = 90873992;
const ACID_RAIN: CardId = 21323861;
const ERADICATING_AEROSOL: CardId = 94716515;
const BREATH_OF_LIGHT: CardId = 20101223;
const ETERNAL_DROUGHT: CardId = 56606928;
const POLYMERIZATION: CardId = 24094653;
const FAIRY_DRAGON: CardId = 20315854;
const AMAZON_OF_THE_SEAS: CardId = 17968114;
const SEA_KAMEN: CardId = 71746462;
const GRUESOME_GOO: CardId = 65623423;
const DORON: CardId = 756652; // EARTH Warrior 900/500
const BAT: CardId = 72076281; // WIND Machine 300/350
const PETIT_MOTH: CardId = 58192742; // EARTH Insect 300/200
const HANIWA: CardId = 84285623; // EARTH Rock 500/500
const WHITE_DOLPHIN: CardId = 92409659; // WATER Fish 500/400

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

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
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

/// Pass every open window; a pick takes its first card.
fn pass_windows(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

/// On to the End Phase of this turn, using every trigger on the way.
fn to_end_phase(d: &mut Duel) {
    while d.phase != Phase::End {
        pass_windows(d);
        while use_trigger(d) {}
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// Over to the next turn's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        pass_windows(d);
        while use_trigger(d) {}
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        pass_windows(d);
        while use_trigger(d) {}
        d.apply(Action::NextPhase).unwrap();
    }
}

#[test]
fn booster4s_cards_load() {
    let db = db();
    for id in [
        THE_WICKED_WORM_BEAST, COCKROACH_KNIGHT, GRACEFUL_CHARITY, CALL_OF_THE_GRAVE, ZONE_EATER, SWORDSMAN_FROM_A_DISTANT_LAND,
        KARAKURI_SPIDER, WARRIOR_ELIMINATION, ACID_RAIN, ERADICATING_AEROSOL, BREATH_OF_LIGHT, ETERNAL_DROUGHT, WHITE_HOLE,
    ] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    // The Fusion Monsters only name their materials.
    for id in [AQUA_DRAGON, MAN_EATING_BLACK_SHARK] {
        assert!(db.get(id).unwrap().effects.is_empty() && !db.get(id).unwrap().unimplemented, "{id}");
    }
    assert!(!db.get(WHITE_HOLE).unwrap().unimplemented);
}

#[test]
fn the_wicked_worm_beast_returns_to_its_owners_hand_in_its_controllers_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THE_WICKED_WORM_BEAST, Position::FaceUpAttack);
    to_end_phase(&mut d);
    assert!(use_trigger(&mut d), "its mandatory trigger");
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == THE_WICKED_WORM_BEAST).count(), 1);
}

#[test]
fn the_wicked_worm_beast_stays_through_the_opponents_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, THE_WICKED_WORM_BEAST, Position::FaceUpAttack);
    // Their copy isn't returned in my End Phase.
    to_end_phase(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(THE_WICKED_WORM_BEAST));
    next_turn(&mut d);
    // It is in theirs.
    to_end_phase(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].hand.contains(&THE_WICKED_WORM_BEAST));
}

#[test]
fn the_wicked_worm_beast_set_face_down_is_not_returned() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THE_WICKED_WORM_BEAST, Position::FaceDownDefense);
    to_end_phase(&mut d);
    while use_trigger(&mut d) {}
    assert_eq!(monster(&d, 0, 0), Some(THE_WICKED_WORM_BEAST));
}

#[test]
fn cockroach_knight_returns_to_the_top_of_the_deck_when_sent_to_the_graveyard() {
    // Graceful Charity draws 3, then discards 2: the first pick is the Knight.
    let mut d = duel(&[GRACEFUL_CHARITY, COCKROACH_KNIGHT]);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    while use_trigger(&mut d) {}
    assert!(!d.players[0].graveyard.contains(&COCKROACH_KNIGHT));
    assert_eq!(d.players[0].deck.last(), Some(&COCKROACH_KNIGHT));
    assert!(d.players[0].graveyard.contains(&GRACEFUL_CHARITY));
}

#[test]
fn cockroach_knight_destroyed_on_the_field_returns_to_the_top_of_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, COCKROACH_KNIGHT, Position::FaceUpAttack);
    d.players[0].hand = vec![DARK_HOLE].into();
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    while use_trigger(&mut d) {}
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].deck.last(), Some(&COCKROACH_KNIGHT));
    assert!(!d.players[0].graveyard.contains(&COCKROACH_KNIGHT));
}

#[test]
fn graceful_charity_draws_3_then_discards_2() {
    let mut d = duel(&[GRACEFUL_CHARITY, SUMMONED_SKULL]);
    let deck = d.players[0].deck.len();
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].deck.len(), deck - 3);
    // Hand: Summoned Skull + 3 drawn, minus the 2 discarded.
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].graveyard.len(), 3, "Graceful Charity and 2 discards");
}

#[test]
fn call_of_the_grave_negates_their_monster_reborn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_GRAVE);
    d.players[1].graveyard.push(SUMMONED_SKULL.into());
    next_turn(&mut d);
    d.players[1].hand = vec![MONSTER_REBORN].into();
    let trap = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, trap).is_empty(), "nothing to answer yet");
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![CardRef::grave(1, 0)] }).unwrap();
    assert_eq!(options_at(&d, trap), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: trap, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!((0..5).all(|z| monster(&d, 1, z).is_none()), "Monster Reborn did nothing");
    assert!(d.players[1].graveyard.contains(&SUMMONED_SKULL));
    assert!(d.players[1].graveyard.contains(&MONSTER_REBORN));
}

#[test]
fn call_of_the_grave_answers_only_monster_reborn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_GRAVE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d);
    d.players[1].hand = vec![DARK_HOLE].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
}

#[test]
fn white_hole_saves_your_monsters_from_their_dark_hole() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, WHITE_HOLE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, DORON, Position::FaceDownDefense);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d);
    d.players[1].hand = vec![DARK_HOLE, DARK_HOLE].into();
    let trap = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, trap).is_empty(), "nothing to answer yet");
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    assert_eq!(options_at(&d, trap), vec![Vec::<CardRef>::new()], "no target");
    d.apply(Action::Activate { source: trap, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
    assert_eq!(monster(&d, 0, 1), Some(DORON), "face-down too");
    assert_eq!(monster(&d, 1, 0), None, "theirs are destroyed");
    assert!(d.players[0].graveyard.contains(&WHITE_HOLE));
    // Only that Dark Hole: the next one destroys them.
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!((0..5).all(|z| monster(&d, 0, z).is_none()));
}

#[test]
fn white_hole_answers_only_their_dark_hole() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, WHITE_HOLE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    d.players[1].graveyard.push(SUMMONED_SKULL.into());
    next_turn(&mut d);
    d.players[1].hand = vec![MONSTER_REBORN].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![CardRef::grave(1, 0)] }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
}

#[test]
fn each_type_spell_destroys_its_type_on_both_fields_and_nothing_else() {
    for (spell, hit, other) in [
        (WARRIOR_ELIMINATION, DORON, BAT),
        (ACID_RAIN, BAT, DORON),
        (ERADICATING_AEROSOL, PETIT_MOTH, DORON),
        (BREATH_OF_LIGHT, HANIWA, DORON),
        (ETERNAL_DROUGHT, WHITE_DOLPHIN, DORON),
    ] {
        // None of its Type face-up on the field: it can't be activated.
        let mut d = duel(&[spell]);
        place(&mut d, 0, 0, other, Position::FaceUpAttack);
        place(&mut d, 1, 0, hit, Position::FaceDownDefense);
        assert!(options_at(&d, hand_ref(&d, spell)).is_empty(), "{spell}: a Set monster has no Type");

        let mut d = duel(&[spell]);
        place(&mut d, 0, 0, hit, Position::FaceUpAttack);
        place(&mut d, 0, 1, other, Position::FaceUpAttack);
        place(&mut d, 1, 0, hit, Position::FaceUpDefense);
        place(&mut d, 1, 1, hit, Position::FaceDownDefense);
        place(&mut d, 1, 2, other, Position::FaceUpAttack);
        assert_eq!(options_at(&d, hand_ref(&d, spell)).len(), 1, "{spell}");
        d.apply(Action::Activate { source: hand_ref(&d, spell), targets: vec![] }).unwrap();
        pass_windows(&mut d);
        assert_eq!(monster(&d, 0, 0), None, "{spell}: mine goes too");
        assert_eq!(monster(&d, 0, 1), Some(other), "{spell}");
        assert_eq!(monster(&d, 1, 0), None, "{spell}");
        assert_eq!(monster(&d, 1, 1), Some(hit), "{spell}: the Set monster is left");
        assert_eq!(monster(&d, 1, 2), Some(other), "{spell}");
        assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == hit).count(), 1, "{spell}");
        assert!(d.players[0].graveyard.contains(&spell));
    }
}

#[test]
fn the_new_fusion_monsters_need_all_three_materials() {
    for (fusion, materials) in [
        (AQUA_DRAGON, [FAIRY_DRAGON, AMAZON_OF_THE_SEAS, ZONE_EATER]),
        (MAN_EATING_BLACK_SHARK, [SEA_KAMEN, GRUESOME_GOO, AMAZON_OF_THE_SEAS]),
    ] {
        let mut d = duel(&[POLYMERIZATION, materials[0], materials[1]]);
        d.players[0].extra = vec![fusion].into();
        assert!(options_at(&d, hand_ref(&d, POLYMERIZATION)).is_empty(), "two of three");
        d.players[0].hand.push(duel_core::pile::Card::from(materials[2]));
        let options = options_at(&d, hand_ref(&d, POLYMERIZATION));
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].len(), 4, "the Fusion Monster and its 3 materials");
    }
}

/// Over to the turn after next: player 0's Main Phase 1 again, in its Battle Phase.
fn attack_with(d: &mut Duel, attacker: usize, target: AttackTarget) {
    next_turn(d);
    next_turn(d);
    d.apply(Action::NextPhase).unwrap(); // Battle Phase
    d.apply(Action::Attack { attacker, target }).unwrap();
    pass_windows(d);
    while use_trigger(d) {}
}

#[test]
fn zone_eater_destroys_the_monster_it_attacked_in_the_5th_end_phase_counting_the_attack_turn() {
    // Silver Fang 1200/800 in Defense beats Zone Eater's 250 ATK: nothing is destroyed in the battle.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ZONE_EATER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpDefense);
    attack_with(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.turn, 3);
    let doom = d.players[1].monsters[0].as_ref().unwrap().doom.expect("doomed");
    assert_eq!(doom.left, 5);
    assert!(d.players[1].monsters[1].as_ref().unwrap().doom.is_none(), "only the monster it attacked");
    // End Phases of turns 3, 4, 5 and 6 pass; it is still there for turn 7.
    for turn in 4..=7 {
        next_turn(&mut d);
        assert_eq!(d.turn, turn);
        assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG), "turn {turn}");
    }
    // Turn 7's End Phase is the 5th.
    next_turn(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
    assert_eq!(monster(&d, 1, 1), Some(SILVER_FANG));
}

#[test]
fn swordsman_from_a_distant_land_dooms_a_face_down_monster_it_attacked_too() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWORDSMAN_FROM_A_DISTANT_LAND, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    attack_with(&mut d, 0, AttackTarget::Monster(0));
    // The attack flipped it face-up: it is the monster that was attacked.
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().doom.map(|x| x.left), Some(5));
    next_turn(&mut d);
    next_turn(&mut d);
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG));
    next_turn(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
}

#[test]
fn zone_eater_and_swordsman_do_nothing_when_attacked_or_attacking_directly() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ZONE_EATER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    // They attack it: Silver Fang isn't doomed, the Zone Eater is destroyed.
    next_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    while use_trigger(&mut d) {}
    assert!(d.players[1].monsters[0].as_ref().unwrap().doom.is_none());
    assert_eq!(monster(&d, 0, 0), None);

    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWORDSMAN_FROM_A_DISTANT_LAND, Position::FaceUpAttack);
    attack_with(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 8000 - 250);
}

#[test]
fn karakuri_spider_destroys_the_dark_monster_it_attacks_but_not_others() {
    // Summoned Skull (DARK) in Defense is too strong to beat, yet it is destroyed.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KARAKURI_SPIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpDefense);
    attack_with(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].graveyard, vec![SUMMONED_SKULL]);
    assert_eq!(monster(&d, 0, 0), Some(KARAKURI_SPIDER), "it survives: 400 ATK against 1200 DEF only costs LP");
    assert_eq!(d.players[0].lp, 8000 - 800);

    // A face-down DARK monster is flipped by the attack, then destroyed.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KARAKURI_SPIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceDownDefense);
    attack_with(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monster(&d, 1, 0), None);

    // An EARTH monster is not.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KARAKURI_SPIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    attack_with(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG));
}
