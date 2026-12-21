//! OCG Booster 6 as YGOScript: `core/scripts/series1/booster6/booster6.ygo`.
//! Beyond Booster 5: Fusion substitutes (`substitute: fusion_material;`),
//! the `fusion` filter test and Special Summons / sends from the Extra
//! Deck (Cyber-Stein, Gale Dogra), and a face-up Trap answering the
//! opponent's discards (Magical Thorn).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const GODDESS_WITH_THE_THIRD_EYE: CardId = 53493204;
const BEASTKING_OF_THE_SWAMPS: CardId = 99426834;
const VERSAGO_THE_DESTROYER: CardId = 50259460;
const MYSTICAL_SHEEP_1: CardId = 30451366;
const MONSTER_EYE: CardId = 84133008;
const CYBER_STEIN: CardId = 69015963;
const GALE_DOGRA: CardId = 16229315;
const GREENKAPPA: CardId = 61831093;
const PENGUIN_SOLDIER: CardId = 93920745;
const LAST_DAY_OF_WITCH: CardId = 90330453;
const EXILE_OF_THE_WICKED: CardId = 26725158;
const RESTRUCTER_REVOLUTION: CardId = 99518961;
const FUSION_SAGE: CardId = 26902560;
const MAGICAL_THORN: CardId = 53119267;

const KAISER_DRAGON: CardId = 94566432;
const CRIMSON_SUNBIRD: CardId = 46696593;
const MYSTICAL_SAND: CardId = 32751480;
const SKELGON: CardId = 32355828;
const AMPHIBIOUS_BUGROTH: CardId = 40173854;
const FAIRY_DRAGON: CardId = 20315854;

const POLYMERIZATION: CardId = 24094653;
const FLAME_SWORDSMAN: CardId = 45231177;
const FLAME_MANIPULATOR: CardId = 34460851;
const MASAKI: CardId = 44287299;
const SILVER_FANG: CardId = 90357090; // beast
const SUMMONED_SKULL: CardId = 70781052; // Fiend
const FERAL_IMP: CardId = 41392891; // Fiend
const MYSTICAL_ELF: CardId = 15025844; // Spellcaster
const MAGICIAN_OF_FAITH: CardId = 31560081; // Spellcaster
const TRAP_HOLE: CardId = 4206964;
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const DELINQUENT_DUO: CardId = 44763025;

const SUBSTITUTES: [CardId; 4] = [GODDESS_WITH_THE_THIRD_EYE, BEASTKING_OF_THE_SWAMPS, VERSAGO_THE_DESTROYER, MYSTICAL_SHEEP_1];

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand` with `extra` in their
/// Extra Deck; both Decks are Silver Fangs; player 1's hand is empty.
fn duel_with(hand: &[CardId], extra: &[CardId]) -> Duel {
    let cfg = DuelConfig { extra: [extra.to_vec(), vec![]], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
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

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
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

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window, answer yes to a question, take the first of a
/// pick; stop at anything else (a trigger waiting).
fn run(d: &mut Duel) {
    for _ in 0..200 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Ask { .. } => {
                d.apply(Action::Answer { yes: true }).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
    panic!("the duel never settled");
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
    true
}

#[test]
fn booster6s_cards_load() {
    let db = db();
    for id in SUBSTITUTES {
        assert!(db.script(id).is_some_and(|s| s.substitute), "{id}");
        assert!(db.get(id).unwrap().effects.is_empty(), "{id}: nothing to activate");
    }
    for id in [MONSTER_EYE, CYBER_STEIN, GALE_DOGRA, GREENKAPPA, PENGUIN_SOLDIER, LAST_DAY_OF_WITCH, EXILE_OF_THE_WICKED, RESTRUCTER_REVOLUTION, FUSION_SAGE] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert_eq!(db.get(MAGICAL_THORN).unwrap().effects.len(), 2);
    for id in [KAISER_DRAGON, CRIMSON_SUNBIRD, MYSTICAL_SAND, SKELGON, AMPHIBIOUS_BUGROTH] {
        assert_eq!(db.script(id).map(|s| s.materials.len()), Some(2), "{id}");
    }
    assert!(!db.script(FLAME_SWORDSMAN).unwrap().substitute);
}

// Fusion substitutes.

#[test]
fn a_substitute_stands_in_for_either_material() {
    for sub in SUBSTITUTES {
        // For the second material, from the hand.
        let mut d = duel_with(&[POLYMERIZATION, FLAME_MANIPULATOR, sub], &[FLAME_SWORDSMAN]);
        let poly = hand_ref(&d, 0, POLYMERIZATION);
        let options = options_at(&d, poly);
        assert_eq!(options.len(), 1, "{sub}: Flame Manipulator and the substitute");
        assert_eq!(options[0][0], CardRef::extra(0, 0));
        assert!(options[0].contains(&hand_ref(&d, 0, FLAME_MANIPULATOR)) && options[0].contains(&hand_ref(&d, 0, sub)));
        let ev = d.apply(Action::Activate { source: poly, targets: options[0].clone() }).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Event::FusionSummon { card: FLAME_SWORDSMAN, .. })), "{sub}");
        assert!(d.players[0].graveyard.contains(&sub), "{sub} is a Fusion Material like the other");
        assert!(d.players[0].graveyard.contains(&FLAME_MANIPULATOR));

        // For the first material, from the field.
        let mut d = duel_with(&[POLYMERIZATION, MASAKI], &[FLAME_SWORDSMAN]);
        place(&mut d, 0, 0, sub, Position::FaceUpAttack);
        let poly = hand_ref(&d, 0, POLYMERIZATION);
        let options = options_at(&d, poly);
        assert_eq!(options.len(), 1, "{sub} on the field");
        assert!(options[0].contains(&CardRef::monster(0, 0)) && options[0].contains(&hand_ref(&d, 0, MASAKI)));
    }
}

#[test]
fn a_substitute_stands_in_for_a_material_of_another_fusion() {
    let mut d = duel_with(&[POLYMERIZATION, FAIRY_DRAGON, GODDESS_WITH_THE_THIRD_EYE], &[KAISER_DRAGON]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    let options = options_at(&d, poly);
    assert_eq!(options.len(), 1);
    d.apply(Action::Activate { source: poly, targets: options[0].clone() }).unwrap();
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == KAISER_DRAGON && m.proper));
    assert!(d.players[0].graveyard.contains(&GODDESS_WITH_THE_THIRD_EYE), "it took the place of the Winged Dragon");
}

#[test]
fn a_substitute_cannot_replace_both_materials() {
    // Two substitutes, no correct material.
    let d = duel_with(&[POLYMERIZATION, GODDESS_WITH_THE_THIRD_EYE, BEASTKING_OF_THE_SWAMPS], &[FLAME_SWORDSMAN]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(options_at(&d, poly).is_empty());
    // One substitute alone.
    let d = duel_with(&[POLYMERIZATION, VERSAGO_THE_DESTROYER], &[FLAME_SWORDSMAN]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(options_at(&d, poly).is_empty());
    // Two on the field and a third in the hand.
    let mut d = duel_with(&[POLYMERIZATION, MYSTICAL_SHEEP_1], &[FLAME_SWORDSMAN]);
    place(&mut d, 0, 0, GODDESS_WITH_THE_THIRD_EYE, Position::FaceUpAttack);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(options_at(&d, poly).is_empty());
    // A wrong card besides the substitute doesn't make it a pair.
    let d = duel_with(&[POLYMERIZATION, SILVER_FANG, GODDESS_WITH_THE_THIRD_EYE], &[FLAME_SWORDSMAN]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(options_at(&d, poly).is_empty());
}

#[test]
fn a_substitute_is_a_choice_beside_the_correct_material() {
    // The right card and a substitute are both there: the player picks.
    let d = duel_with(&[POLYMERIZATION, FLAME_MANIPULATOR, MASAKI, MYSTICAL_SHEEP_1], &[FLAME_SWORDSMAN]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    let options = options_at(&d, poly);
    let sheep = hand_ref(&d, 0, MYSTICAL_SHEEP_1);
    let (manip, masaki) = (hand_ref(&d, 0, FLAME_MANIPULATOR), hand_ref(&d, 0, MASAKI));
    let has = |a: CardRef, b: CardRef| options.iter().any(|t| t[1..].contains(&a) && t[1..].contains(&b));
    assert!(has(manip, masaki), "the correct ones");
    assert!(has(manip, sheep), "the sheep for Masaki");
    assert!(has(masaki, sheep), "the sheep for the Manipulator");
    assert_eq!(options.len(), 3);
}

// Monsters.

#[test]
fn monster_eye_pays_1000_lp_to_add_polymerization_from_the_gy() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MONSTER_EYE, Position::FaceUpAttack);
    let eye = CardRef::monster(0, 0);
    assert!(options_at(&d, eye).is_empty(), "no Polymerization in the GY");
    d.players[0].graveyard = vec![DARK_HOLE, POLYMERIZATION].into();
    d.apply(Action::Activate { source: eye, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[0].hand, vec![POLYMERIZATION]);
    assert_eq!(d.players[0].graveyard, vec![DARK_HOLE]);
}

#[test]
fn monster_eye_cannot_be_paid_for_with_too_little_lp() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MONSTER_EYE, Position::FaceUpAttack);
    d.players[0].graveyard = vec![POLYMERIZATION].into();
    d.players[0].lp = 900;
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
}

#[test]
fn cyber_stein_special_summons_a_fusion_monster_without_a_fusion_summon() {
    let mut d = duel_with(&[], &[KAISER_DRAGON, CRIMSON_SUNBIRD]);
    place(&mut d, 0, 0, CYBER_STEIN, Position::FaceUpAttack);
    let stein = CardRef::monster(0, 0);
    assert_eq!(options_at(&d, stein).len(), 1);
    let ev = d.apply(Action::Activate { source: stein, targets: vec![] }).unwrap();
    assert!(!ev.iter().any(|e| matches!(e, Event::FusionSummon { .. })));
    run(&mut d);
    assert_eq!(d.players[0].lp, 3000);
    // The player picked from the Extra Deck (the first, here).
    let summoned: Vec<_> = d.players[0].monsters.iter().flatten().filter(|m| m.card != CYBER_STEIN).collect();
    assert_eq!(summoned.len(), 1);
    assert!(summoned[0].special && !summoned[0].proper, "not properly summoned");
    assert!(summoned[0].position.is_attack());
    assert_eq!(d.players[0].extra.len(), 1);
}

#[test]
fn cyber_stein_needs_5000_lp_a_fusion_monster_and_a_free_zone() {
    // 4000 LP.
    let mut d = duel_with(&[], &[KAISER_DRAGON]);
    place(&mut d, 0, 0, CYBER_STEIN, Position::FaceUpAttack);
    d.players[0].lp = 4000;
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
    // An empty Extra Deck.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CYBER_STEIN, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
    // Five monsters.
    let mut d = duel_with(&[], &[KAISER_DRAGON]);
    for z in 0..5 {
        place(&mut d, 0, z, if z == 0 { CYBER_STEIN } else { SILVER_FANG }, Position::FaceUpAttack);
    }
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
}

#[test]
fn a_fusion_monster_cyber_stein_summoned_cannot_be_revived() {
    let mut d = duel_with(&[], &[KAISER_DRAGON]);
    place(&mut d, 0, 0, CYBER_STEIN, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    let zone = (0..5).find(|&z| monster(&d, 0, z) == Some(KAISER_DRAGON)).expect("summoned");
    assert!(!d.players[0].monsters[zone].as_ref().unwrap().proper);
}

#[test]
fn gale_dogra_pays_3000_lp_to_send_a_monster_from_the_extra_deck() {
    let mut d = duel_with(&[], &[KAISER_DRAGON]);
    place(&mut d, 0, 0, GALE_DOGRA, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 5000);
    assert!(d.players[0].extra.is_empty());
    assert!(d.players[0].graveyard.contains(&KAISER_DRAGON));
}

#[test]
fn gale_dogra_needs_a_monster_in_the_extra_deck_and_3000_lp() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GALE_DOGRA, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "empty Extra Deck");
    let mut d = duel_with(&[], &[KAISER_DRAGON]);
    place(&mut d, 0, 0, GALE_DOGRA, Position::FaceUpAttack);
    d.players[0].lp = 2900;
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "2900 LP");
}

// FLIP effects.

#[test]
fn greenkappa_destroys_the_2_set_spell_traps_it_targets() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GREENKAPPA, Position::FaceDownDefense);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    set_st(&mut d, 1, 1, POT_OF_GREED);
    set_st(&mut d, 0, 0, DARK_HOLE);
    face_up_st(&mut d, 1, 2, DARK_HOLE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    let options = options_at(&d, source);
    assert_eq!(options.len(), 3, "pairs of the 3 Set cards, never the face-up one");
    assert!(options.iter().all(|t| t.len() == 2 && !t.contains(&CardRef::spell_trap(1, 2))));
    d.apply(Action::Activate { source, targets: vec![CardRef::spell_trap(1, 0), CardRef::spell_trap(1, 1)] }).unwrap();
    run(&mut d);
    assert!(d.players[1].spell_traps[0].is_none() && d.players[1].spell_traps[1].is_none());
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE) && d.players[1].graveyard.contains(&POT_OF_GREED));
    assert!(d.players[0].spell_traps[0].is_some() && d.players[1].spell_traps[2].is_some());
}

#[test]
fn greenkappa_needs_2_set_spell_traps() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GREENKAPPA, Position::FaceDownDefense);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    face_up_st(&mut d, 1, 1, POT_OF_GREED);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "only 1 Set card: no effect");
    assert!(d.players[1].spell_traps[0].is_some());
}

#[test]
fn penguin_soldier_returns_up_to_2_monsters_if_the_player_wants() {
    let setup = || {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, PENGUIN_SOLDIER, Position::FaceDownDefense);
        place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
        place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
        d.apply(Action::FlipSummon { zone: 0 }).unwrap();
        run(&mut d);
        d
    };
    let mut d = setup();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    let options = options_at(&d, source);
    assert!(options.iter().any(|t| t.len() == 1) && options.iter().any(|t| t.len() == 2));
    assert!(options.iter().all(|t| !t.is_empty() && t.len() <= 2));
    assert!(d.legal_actions().contains(&Action::Pass), "\"You can\": it can be declined");
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 1), CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[0].hand.contains(&SILVER_FANG));
    assert_eq!(d.players[1].hand, vec![SUMMONED_SKULL]);

    // Only 1, and declined.
    let mut d = setup();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
    let mut d = setup();
    d.apply(Action::Pass).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(SUMMONED_SKULL));
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
}

// Spells.

#[test]
fn last_day_of_witch_destroys_every_face_up_spellcaster() {
    let mut d = duel(&[LAST_DAY_OF_WITCH]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAGICIAN_OF_FAITH, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceDownDefense);
    place(&mut d, 1, 2, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, LAST_DAY_OF_WITCH, vec![]);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
    assert_eq!(monster(&d, 1, 1), Some(MYSTICAL_ELF), "face-down: not destroyed");
    assert_eq!(monster(&d, 1, 2), Some(SUMMONED_SKULL));
}

#[test]
fn last_day_of_witch_needs_a_face_up_spellcaster() {
    let mut d = duel(&[LAST_DAY_OF_WITCH]);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceDownDefense);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    let spell = hand_ref(&d, 0, LAST_DAY_OF_WITCH);
    assert!(options_at(&d, spell).is_empty());
}

#[test]
fn exile_of_the_wicked_destroys_every_fiend() {
    let mut d = duel(&[EXILE_OF_THE_WICKED]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, FERAL_IMP, Position::FaceDownDefense);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    activate(&mut d, EXILE_OF_THE_WICKED, vec![]);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), Some(FERAL_IMP), "a Set monster has no Type: it stays");
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
    assert_eq!(monster(&d, 1, 1), Some(MYSTICAL_ELF));
    assert!(d.players[0].graveyard.contains(&SUMMONED_SKULL));
}

#[test]
fn exile_of_the_wicked_needs_a_fiend() {
    let mut d = duel(&[EXILE_OF_THE_WICKED]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    let spell = hand_ref(&d, 0, EXILE_OF_THE_WICKED);
    assert!(options_at(&d, spell).is_empty());
}

#[test]
fn restructer_revolution_deals_200_for_each_card_in_their_hand() {
    let mut d = duel(&[RESTRUCTER_REVOLUTION, SILVER_FANG]);
    d.players[1].hand = vec![SILVER_FANG, DARK_HOLE, POT_OF_GREED].into();
    activate(&mut d, RESTRUCTER_REVOLUTION, vec![]);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 600);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn restructer_revolution_needs_a_card_in_their_hand() {
    let d = duel(&[RESTRUCTER_REVOLUTION]);
    let spell = hand_ref(&d, 0, RESTRUCTER_REVOLUTION);
    assert!(options_at(&d, spell).is_empty());
}

#[test]
fn fusion_sage_adds_polymerization_from_the_deck() {
    let mut d = duel(&[FUSION_SAGE]);
    d.players[0].deck = vec![SILVER_FANG, POLYMERIZATION, SILVER_FANG].into();
    activate(&mut d, FUSION_SAGE, vec![]);
    run(&mut d);
    assert!(d.players[0].hand.contains(&POLYMERIZATION));
    assert_eq!(d.players[0].deck.len(), 2);
    assert!(!d.players[0].deck.contains(&POLYMERIZATION));
}

#[test]
fn fusion_sage_needs_polymerization_in_the_deck() {
    let d = duel(&[FUSION_SAGE]);
    let spell = hand_ref(&d, 0, FUSION_SAGE);
    assert!(options_at(&d, spell).is_empty());
}

// Traps.

#[test]
fn magical_thorn_deals_500_for_each_card_the_opponent_discards() {
    let mut d = duel(&[DELINQUENT_DUO]);
    d.players[1].hand = vec![SILVER_FANG, DARK_HOLE, POT_OF_GREED].into();
    set_st(&mut d, 0, 0, MAGICAL_THORN);
    let thorn = CardRef::spell_trap(0, 0);
    d.apply(Action::Activate { source: thorn, targets: options_at(&d, thorn).remove(0) }).unwrap();
    run(&mut d);
    assert!(d.players[0].spell_traps[0].as_ref().is_some_and(|f| f.position.is_face_up()), "Continuous: it stays");
    assert_eq!(d.players[1].lp, 8000, "nothing discarded yet");
    // Delinquent Duo: 2 discards at once, 1000 damage.
    activate(&mut d, DELINQUENT_DUO, vec![]);
    run(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[1].lp, 8000 - 1000);
    assert_eq!(d.players[0].lp, 8000 - 1000, "Duo's cost");
}

#[test]
fn magical_thorn_answers_only_the_opponents_discards() {
    // Their Thorn, and they are the ones discarding: no damage.
    let mut d = duel(&[DELINQUENT_DUO]);
    d.players[1].hand = vec![SILVER_FANG, DARK_HOLE, POT_OF_GREED].into();
    face_up_st(&mut d, 1, 0, MAGICAL_THORN);
    activate(&mut d, DELINQUENT_DUO, vec![]);
    run(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "their own discards are not answered");
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(d.players[1].hand.len(), 1);
}
