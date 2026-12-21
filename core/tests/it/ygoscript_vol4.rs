//! OCG Vol.4 as YGOScript: `core/scripts/series1/vol4/vol4.ygo`. Beyond Vol.3:
//! `add_to_hand`, `when(attacked(this))`, `destroy_at`,
//! `cannot_attack_next_turn`, `from: hand;` with `equip(..., original =
//! true)`, `summon_condition: special_only(by = ...)`, the `name` property
//! and `special_summon(filter, count, zones)`.

use duel_core::engine::{PromptKind, Timer};
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const HARPIE_LADY: CardId = 76812113;
const HARPIE_LADY_SISTERS: CardId = 12206212;
const ELEGANT_EGOTIST: CardId = 90219263;
const COCOON_OF_EVOLUTION: CardId = 40240595;
const PETIT_MOTH: CardId = 58192742;
const MASK_OF_DARKNESS: CardId = 28933734;
const MAGICIAN_OF_FAITH: CardId = 31560081;
const STEEL_SCORPION: CardId = 13599884;
const ELECTRIC_LIZARD: CardId = 55875323;
const DEEPSEA_SHARK: CardId = 28593363;
const BOTTOM_DWELLER: CardId = 81386177;
const TONGYO: CardId = 69572024;
const KAMINARI_ATTACK: CardId = 9653271;
const OCUBEAM: CardId = 86088138;
const MEGA_THUNDERBALL: CardId = 21817254;

const KAGEMUSHA: CardId = 15401633; // warrior, 800 ATK
const DARK_ASSAILANT: CardId = 41949033; // zombie
const BUGROTH: CardId = 58314394; // machine
const SILVER_FANG: CardId = 90357090;
const POT_OF_GREED: CardId = 55144522;
const TRAP_HOLE: CardId = 4206964;
const MONSTER_REBORN: CardId = 83764718;
const POLYMERIZATION: CardId = 24094653;
const TWO_PRONGED_ATTACK: CardId = 83887306;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty (no hand size limit to discard down to).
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

/// Pass every open window.
fn pass_windows(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Go on to the next turn's Main Phase 1 (or its Battle Phase).
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        pass_windows(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != to {
        pass_windows(d);
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// Player 1's `attacker` (zone 0) attacks player 0's monster in zone 0 on
/// turn 2, and the `attacked` effect that follows activates.
fn attacked(lizard: CardId, attacker: CardId, pos: Position) -> Duel {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, lizard, pos);
    place(&mut d, 1, 0, attacker, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(d.turn, 2);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    d
}

/// The mandatory trigger waiting, if any: activate it.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    pass_windows(d);
    true
}

#[test]
fn vol4s_cards_load() {
    let db = db();
    for id in [MAGICIAN_OF_FAITH, MASK_OF_DARKNESS, ELECTRIC_LIZARD, STEEL_SCORPION, COCOON_OF_EVOLUTION, ELEGANT_EGOTIST] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert!(db.get(HARPIE_LADY_SISTERS).unwrap().effects.is_empty());
    assert_eq!(db.script(HARPIE_LADY_SISTERS).unwrap().special_only, vec![ELEGANT_EGOTIST]);
    assert_eq!(db.script(DEEPSEA_SHARK).unwrap().materials, vec![BOTTOM_DWELLER, TONGYO]);
    assert_eq!(db.script(KAMINARI_ATTACK).unwrap().materials, vec![OCUBEAM, MEGA_THUNDERBALL]);
    for id in [ELECTRIC_LIZARD, STEEL_SCORPION] {
        assert_eq!(db.get(id).unwrap().effects[0].trigger, duel_core::effects::Trigger::Attacked);
    }
    assert!(db.get(COCOON_OF_EVOLUTION).unwrap().effects[0].from_hand);
}

#[test]
fn magician_of_faith_and_mask_of_darkness_add_their_kind_from_the_gy() {
    for (flipper, wants, other) in [(MAGICIAN_OF_FAITH, POT_OF_GREED, TRAP_HOLE), (MASK_OF_DARKNESS, TRAP_HOLE, POT_OF_GREED)] {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, flipper, Position::FaceDownDefense);
        d.players[0].graveyard = vec![other, wants, KAGEMUSHA].into();
        d.players[1].graveyard = vec![wants].into();
        d.apply(Action::FlipSummon { zone: 0 }).unwrap();
        let opts: Vec<Vec<CardRef>> = d
            .legal_actions()
            .into_iter()
            .filter_map(|a| match a {
                Action::Activate { targets, .. } => Some(targets),
                _ => None,
            })
            .collect();
        // Only that kind, only from our own GY.
        assert_eq!(opts, vec![vec![CardRef::new(0, Location::Grave, 1)]], "{flipper}");
        d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: opts[0].clone() }).unwrap();
        pass_windows(&mut d);
        assert!(d.players[0].hand.contains(&wants), "{flipper}");
        assert_eq!(d.players[0].graveyard, vec![other, KAGEMUSHA]);
    }
}

#[test]
fn electric_lizard_stops_a_non_zombie_attacker_next_turn() {
    let mut d = attacked(ELECTRIC_LIZARD, KAGEMUSHA, Position::FaceUpDefense);
    assert!(use_trigger(&mut d), "the effect starts");
    let m = d.players[1].monsters[0].as_ref().unwrap();
    assert_eq!(m.no_attack_turn, Some(4));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(d.turn, 4);
    assert!(!d.may_attack(CardRef::monster(1, 0)), "it can't attack on its following turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert!(d.may_attack(CardRef::monster(1, 0)), "only that turn");
    // A Zombie attacker is not stopped.
    let mut d = attacked(ELECTRIC_LIZARD, DARK_ASSAILANT, Position::FaceUpDefense);
    assert!(!use_trigger(&mut d));
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().no_attack_turn, None);
}

#[test]
fn steel_scorpion_dooms_a_non_machine_attacker_even_from_the_gy() {
    // 250 ATK in Attack Position: destroyed by the attack, it stays on
    // the field till the end of the Damage Step, its effect first.
    let mut d = attacked(STEEL_SCORPION, KAGEMUSHA, Position::FaceUpAttack);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.card), Some(STEEL_SCORPION));
    assert!(use_trigger(&mut d), "the effect starts");
    assert!(d.players[0].monsters[0].is_none() && d.players[0].graveyard.contains(&STEEL_SCORPION), "then to the GY");
    let doom = d.players[1].monsters[0].as_ref().unwrap().doom.unwrap();
    assert_eq!((doom.left, doom.of), (2, 2));
    assert_eq!(d.marks(CardRef::monster(1, 0)).doom, Some(Timer { left: 2, of: 2 }));
    // Turn 2's End Phase (the attack's own) doesn't count; turn 4's does.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn, 4);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().doom.unwrap().left, 2);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().doom.unwrap().left, 1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn, 7);
    assert!(d.players[1].monsters[0].is_none(), "destroyed in turn 6's End Phase");
    assert!(d.players[1].graveyard.contains(&KAGEMUSHA));
    // A Machine attacker isn't.
    let mut d = attacked(STEEL_SCORPION, BUGROTH, Position::FaceUpAttack);
    assert!(!use_trigger(&mut d));
}

#[test]
fn cocoon_of_evolution_equips_from_the_hand_and_sets_petit_moths_stats() {
    let mut d = duel(&[COCOON_OF_EVOLUTION]);
    assert!(options(&d, COCOON_OF_EVOLUTION).is_empty(), "no Petit Moth");
    place(&mut d, 1, 0, PETIT_MOTH, Position::FaceUpAttack);
    assert!(options(&d, COCOON_OF_EVOLUTION).is_empty(), "not their Petit Moth");
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
    place(&mut d, 0, 1, KAGEMUSHA, Position::FaceUpAttack);
    let moth = CardRef::monster(0, 0);
    assert_eq!(options(&d, COCOON_OF_EVOLUTION), vec![vec![moth]]);
    activate(&mut d, COCOON_OF_EVOLUTION, vec![moth]);
    pass_windows(&mut d);
    assert!(!d.players[0].hand.contains(&COCOON_OF_EVOLUTION));
    let st = d.players[0].spell_traps.iter().flatten().find(|f| f.card == COCOON_OF_EVOLUTION).expect("in a Spell & Trap Zone");
    assert_eq!(st.equipped_to, d.tracked(moth));
    assert_eq!((d.atk(moth), d.def(moth)), (0, 2000));
    assert_eq!(d.atk(CardRef::monster(0, 1)), 800, "only the Moth");
}

#[test]
fn harpie_lady_sisters_come_only_from_elegant_egotist() {
    let mut d = duel(&[HARPIE_LADY_SISTERS, ELEGANT_EGOTIST]);
    assert!(
        !d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. } | Action::SetMonster { hand_idx: 0, .. })),
        "can't be Normal Summoned or Set"
    );
    assert!(options(&d, ELEGANT_EGOTIST).is_empty(), "no Harpie Lady on the field");
    place(&mut d, 1, 0, HARPIE_LADY, Position::FaceUpAttack);
    assert_eq!(options(&d, ELEGANT_EGOTIST), vec![Vec::<CardRef>::new()], "theirs counts too");
    activate(&mut d, ELEGANT_EGOTIST, vec![]);
    pass_windows(&mut d);
    // The only one, from the hand: still the player's pick (rule `pick-by-default`), then
    // its position.
    assert!(matches!(d.prompt().kind, PromptKind::Pick { card: ELEGANT_EGOTIST }), "{:?}", d.prompt());
    let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
    d.apply(pick).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { monster: HARPIE_LADY_SISTERS, .. }), "{:?}", d.prompt());
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == HARPIE_LADY_SISTERS).expect("summoned");
    assert!(m.proper && m.special, "properly summoned");
    assert!(d.players[0].graveyard.contains(&ELEGANT_EGOTIST));
}

#[test]
fn elegant_egotist_asks_which_when_there_is_a_choice() {
    let mut d = duel(&[ELEGANT_EGOTIST, HARPIE_LADY]);
    place(&mut d, 0, 0, HARPIE_LADY, Position::FaceUpAttack);
    d.players[0].deck.push(duel_core::pile::Card::from(HARPIE_LADY_SISTERS));
    activate(&mut d, ELEGANT_EGOTIST, vec![]);
    pass_windows(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Pick { card: ELEGANT_EGOTIST }), "{:?}", d.prompt());
    let opts = d.pick_options();
    assert_eq!(opts.len(), 2, "{opts:?}");
    let sisters = *opts.iter().find(|r| r.loc == Location::Deck).unwrap();
    d.apply(Action::Pick { card: sisters }).unwrap();
    d.apply(Action::ChoosePosition { defense: true }).unwrap();
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == HARPIE_LADY_SISTERS && m.position == Position::FaceUpDefense));
    assert!(d.players[0].hand.contains(&HARPIE_LADY));
}

#[test]
fn harpie_lady_sisters_never_properly_summoned_cant_be_revived() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![HARPIE_LADY_SISTERS].into();
    assert!(options(&d, MONSTER_REBORN).is_empty());
    d.players[0].grave_proper = vec![HARPIE_LADY_SISTERS];
    assert_eq!(options(&d, MONSTER_REBORN).len(), 1);
}

#[test]
fn a_set_flip_monster_destroyed_by_an_attack_resolves_its_effect_before_the_gy() {
    // Kagemusha (800) attacks the Set Mask of Darkness (DEF 400): flipped,
    // destroyed by battle, still on the field while its FLIP effect is
    // chosen and resolves; then it goes to the GY.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MASK_OF_DARKNESS, Position::FaceDownDefense);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    d.players[0].graveyard = vec![TRAP_HOLE].into();
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: CardRef::monster(0, 0) });
    let mask = d.players[0].monsters[0].as_ref().expect("still on the field");
    assert_eq!((mask.card, mask.position), (MASK_OF_DARKNESS, Position::FaceUpDefense));
    let events = d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::new(0, Location::Grave, 0)] }).unwrap();
    let mut events = events;
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        events.extend(d.apply(Action::Pass).unwrap());
    }
    assert!(d.players[0].hand.contains(&TRAP_HOLE));
    assert!(d.players[0].monsters[0].is_none() && d.players[0].graveyard == vec![MASK_OF_DARKNESS]);
    let added = events.iter().position(|e| matches!(e, Event::AddedToHand { card: TRAP_HOLE, .. })).unwrap();
    let gone = events.iter().position(|e| matches!(e, Event::Destroyed { card: MASK_OF_DARKNESS, battle: true, .. })).unwrap();
    assert!(added < gone, "the card comes back before the Mask goes: {events:?}");
}

#[test]
fn polymerization_always_shows_its_picks() {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig {
        extra: [vec![DEEPSEA_SHARK], vec![]],
        ..Default::default()
    })
    .unwrap();
    d.players[0].hand = vec![POLYMERIZATION, BOTTOM_DWELLER, TONGYO].into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    assert_eq!(options(&d, POLYMERIZATION).len(), 1, "one way to fuse");
    assert!(d.choices(hand_ref(&d, POLYMERIZATION)).iter().all(|c| c.select));
}

/// Give `p` a Set Two-Pronged Attack and 2 more monsters of theirs, so the
/// chain stops for their answer (a window to change the field in).
fn give_an_answer(d: &mut Duel, p: PlayerId) {
    d.players[p].spell_traps[4] = Some(FieldCard::new(TWO_PRONGED_ATTACK, Position::FaceDownDefense, 0));
    place(d, p, 3, KAGEMUSHA, Position::FaceUpAttack);
    place(d, p, 4, KAGEMUSHA, Position::FaceUpAttack);
}

/// Two-Pronged Attack (as ygopro's script): all 3 targets still there, or
/// none is destroyed.
#[test]
fn two_pronged_attack_destroys_nothing_if_a_target_is_gone() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(TWO_PRONGED_ATTACK, Position::FaceDownDefense, 0));
    place(&mut d, 0, 0, KAGEMUSHA, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BUGROTH, Position::FaceUpAttack);
    give_an_answer(&mut d, 1);
    let pick = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(1, 0)];
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: pick }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "{:?}", d.prompt());
    // One of the 3 leaves before it resolves.
    d.players[0].monsters[1] = None;
    d.players[0].graveyard.push(duel_core::pile::Card::from(SILVER_FANG));
    pass_windows(&mut d);
    assert!(d.players[0].monsters[0].is_some(), "not destroyed");
    assert!(d.players[1].monsters[0].is_some(), "not destroyed");
    assert!(d.players[0].graveyard.contains(&TWO_PRONGED_ATTACK));
}

/// Trap Hole checks again as it resolves: a monster no longer face-up isn't
/// destroyed.
#[test]
fn trap_hole_checks_its_monster_again_as_it_resolves() {
    let mut d = duel(&[SILVER_FANG]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    give_an_answer(&mut d, 0);
    place(&mut d, 1, 0, BUGROTH, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    let zone = (0..3).find(|&z| d.players[0].monsters[z].as_ref().is_some_and(|m| m.card == SILVER_FANG)).unwrap();
    let fang = CardRef::monster(0, zone);
    while d.prompt().player == 0 && matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![fang] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "{:?}", d.prompt());
    d.players[0].monsters[zone].as_mut().unwrap().position = Position::FaceDownDefense;
    pass_windows(&mut d);
    assert!(d.players[0].monsters[zone].is_some(), "face-down: not destroyed");
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

/// Cocoon of Evolution with its Petit Moth gone as it resolves: to the GY
/// (as ygopro's script), not back to the hand.
#[test]
fn cocoon_of_evolution_goes_to_the_gy_if_its_moth_is_gone() {
    let mut d = duel(&[COCOON_OF_EVOLUTION]);
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
    give_an_answer(&mut d, 1);
    activate(&mut d, COCOON_OF_EVOLUTION, vec![CardRef::monster(0, 0)]);
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "{:?}", d.prompt());
    d.players[0].monsters[0] = None;
    d.players[0].graveyard.push(duel_core::pile::Card::from(PETIT_MOTH));
    pass_windows(&mut d);
    assert!(!d.players[0].hand.contains(&COCOON_OF_EVOLUTION));
    assert!(d.players[0].graveyard.contains(&COCOON_OF_EVOLUTION));
    assert!(d.players[0].spell_traps.iter().flatten().all(|f| f.card != COCOON_OF_EVOLUTION));
}
