//! The cards of the duel-polish pass: Time Machine, Kunai with Chain,
//! Crush Card Virus, Metalmorph, Metalzoa, Red-Eyes Black Metal Dragon,
//! Blast Sphere, Mystical Refpanel and Ancient Lamp; Smart Activation for
//! Mystical Space Typhoon. New here: `destroyed_by_battle(<whose>)` and
//! `special_summon(..., to = before)`, `target(..., optional = "...")` and
//! the `controlled` test, `attack_half_target(equipped)`, `summon { from:
//! deck; }`, `no_damage(...)` and `hand_revealed(...)`,
//! `attacked_face_down(this)` and `free_spell_trap_zones(...)`, the
//! `affects_one_player` test and `apply_to_other_player(...)`,
//! `battle_own_monster(...)`, `smart: opponent;`.
#![allow(dead_code)]
use crate::common::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::*;


const SILVER_FANG: CardId = 90357090; // 1200/800
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const BLUE_EYES: CardId = 89631139; // 3000/2500 Dragon
const KURIBOH: CardId = 40640057; // 300/200


/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
fn duel(hand: &[CardId]) -> Duel {
    seeded(hand, DuelConfig::default().seed)
}

/// Player 0's turn 3, Main Phase 1 (so they can attack).
fn third_turn(hand: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d
}



const TIME_MACHINE: CardId = 80987696;
const KUNAI: CardId = 37390589;
const CRUSH_CARD_VIRUS: CardId = 57728570;
const METALMORPH: CardId = 68540058;
const METALZOA: CardId = 50705071;
const ZOA: CardId = 24311372; // 2600/1900
const BLAST_SPHERE: CardId = 26302522; // 1400/1400
const REFPANEL: CardId = 35563539;
const ANCIENT_LAMP: CardId = 54912977; // 900/1400
const HINOTAMA: CardId = 46130346;
const MST: CardId = 5318639;

#[test]
fn time_machine_brings_back_a_battle_destroyed_monster_as_it_was() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, TIME_MACHINE);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), "Time Machine answers the battle destruction");
    run(&mut d);
    let back = d.players[1].monsters.iter().flatten().find(|m| m.card == SILVER_FANG).expect("back on its field");
    assert_eq!(back.position, Position::FaceUpAttack);
    assert!(!d.players[1].graveyard.contains(&SILVER_FANG));
}

#[test]
fn time_machine_returns_a_flipped_monster_in_defense_position() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, TIME_MACHINE);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    run(&mut d);
    let back = d.players[1].monsters.iter().flatten().find(|m| m.card == SILVER_FANG).expect("back");
    assert_eq!(back.position, Position::FaceUpDefense);
}

#[test]
fn kunai_with_chain_offers_1_or_both() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, KUNAI);
    let kunai = CardRef::spell_trap(1, 0);
    let skull = CardRef::monster(0, 0);
    let fang = CardRef::monster(1, 0);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    while d.prompt().player != 1 {
        d.apply(Action::Pass).unwrap();
    }
    let opts = options_at(&d, kunai);
    assert_eq!(opts.len(), 3);
    for want in [vec![skull], vec![skull, fang], vec![fang]] {
        assert!(opts.contains(&want), "{want:?} in {opts:?}");
    }
    d.apply(Action::Activate { source: kunai, targets: vec![skull, fang] }).unwrap();
    run(&mut d);
    assert!(!d.field_card(skull).unwrap().position.is_attack(), "the attacker went to Defense Position");
    assert_eq!(d.atk(fang), 1700);
    assert!(d.field_card(kunai).is_some_and(|f| f.equipped_to.is_some()));
}

#[test]
fn kunai_with_chain_only_equips_with_no_attack() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, KUNAI);
    let kunai = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, kunai), vec![vec![CardRef::monster(0, 0)]]);
    d.apply(Action::Activate { source: kunai, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
}

#[test]
fn metalmorph_adds_half_the_attack_target_in_damage_calculation() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, METALMORPH);
    let fang = CardRef::monster(0, 0);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![fang] }).unwrap();
    run(&mut d);
    assert_eq!((d.atk(fang), d.def(fang)), (1500, 1100));
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    // 1500 + 1250 beats 2500.
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].lp, 8000 - 250);
    assert_eq!(d.atk(fang), 1500, "only during damage calculation");
}

#[test]
fn metalzoa_comes_from_the_deck_by_tributing_zoa_with_metalmorph() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, ZOA, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, METALMORPH);
    d.players[0].deck.push(METALZOA.into());
    let zoa = CardRef::monster(0, 0);
    let deck_procedure = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Deck))
    };
    assert!(deck_procedure(&d).is_none(), "not without Metalmorph");
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![zoa] }).unwrap();
    run(&mut d);
    let Some(Action::Activate { targets, .. }) = deck_procedure(&d) else { panic!("Metalzoa's procedure") };
    assert_eq!(targets, vec![zoa]);
    d.apply(deck_procedure(&d).unwrap()).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == METALZOA));
    assert!(d.players[0].graveyard.contains(&ZOA));
    assert!(!d.players[0].deck.contains(&METALZOA));
}

#[test]
fn crush_card_virus_destroys_1500_or_more_and_stops_damage() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, KURIBOH, Position::FaceUpAttack);
    place(&mut d, 0, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, CRUSH_CARD_VIRUS);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    d.players[1].hand = vec![BLUE_EYES, SILVER_FANG].into();
    d.players[1].deck.push(BLUE_EYES.into());
    let virus = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, virus), vec![vec![CardRef::monster(0, 0)]], "only the DARK monster with 1000 or less ATK");
    d.apply(Action::Activate { source: virus, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].hand.iter().collect::<Vec<_>>(), vec![&SILVER_FANG]);
    assert!(!d.players[1].deck.contains(&BLUE_EYES), "they chose to destroy it from the Deck");
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000, "no damage");
}

#[test]
fn blast_sphere_equips_to_its_attacker_and_blows_up_later() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLAST_SPHERE, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 0, 0), Some(SUMMONED_SKULL), "no damage calculation");
    let sphere = d.players[1].spell_traps.iter().flatten().find(|f| f.card == BLAST_SPHERE).expect("equipped");
    assert!(sphere.equipped_to.is_some());
    assert_eq!(d.players[0].lp, 8000);
    // The opponent's next Standby Phase.
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, 0), Some(SUMMONED_SKULL));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].lp, 8000 - 2500);
}

#[test]
fn mystical_refpanel_turns_hinotama_back() {
    let mut d = third_turn(&[HINOTAMA]);
    set_trap(&mut d, 1, 0, REFPANEL);
    activate(&mut d, HINOTAMA, vec![]);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), "Refpanel answers Hinotama");
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 500);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn mystical_refpanel_ignores_a_card_targeting_spell() {
    let mut d = third_turn(&[MST]);
    set_trap(&mut d, 1, 0, REFPANEL);
    set_trap(&mut d, 1, 1, KUNAI);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 1)]);
    assert!(!respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
}

#[test]
fn ancient_lamp_makes_the_attacker_battle_its_own_monster() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, ANCIENT_LAMP, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    // The Lamp's trigger, then its chain resolving.
    let mut ev = pass_windows(&mut d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(&mut d));
    }
    assert!(
        ev.contains(&Event::AttackChanged { player: 0, attacker: 0, target: AttackTarget::Monster(1), own: true }),
        "the duel screen is told the new target: {ev:?}"
    );
    assert_eq!(monster(&d, 0, 1), None, "Silver Fang lost to its own side's Summoned Skull");
    assert_eq!(monster(&d, 1, 0), Some(ANCIENT_LAMP));
    assert_eq!(d.players[0].lp, 8000 - 1300);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn smart_activation_still_lets_mst_target_its_users_own_cards() {
    let mut d = third_turn(&[MST]);
    set_trap(&mut d, 0, 0, KUNAI);
    set_trap(&mut d, 1, 0, KUNAI);
    let mst = hand_ref(&d, 0, MST);
    let all: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if *source == mst)).collect();
    // Both: the opponent's Set card and its user's own.
    assert_eq!(all.len(), 2);
    assert!(all.contains(&Action::Activate { source: mst, targets: vec![CardRef::spell_trap(0, 0)] }));
}
