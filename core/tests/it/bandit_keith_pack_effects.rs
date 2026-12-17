//! Effects of the cards in Bandit Keith's booster
//! (`assets/data/cards/packs/BANDIT-KEITH.json`) that no other test file
//! covers, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139; // LIGHT Dragon, 3000/2500
const MECHANICALCHASER: CardId = 7359741; // DARK Machine, 1850/800
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend, 2500/1200
const POT_OF_GREED: CardId = 55144522;

// The booster cards.
const MACHINE_CONVERSION_FACTORY: CardId = 25769732;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const GIANT_RAT: CardId = 97017120; // 1400/1450
const JINZO_7: CardId = 32809211; // 500/400
const TWIN_BARREL_DRAGON: CardId = 70050374;
const STEEL_SCORPION: CardId = 13599884; // Machine, 250/300

/// Every coin result of the events.
fn coins(ev: &[Event]) -> Vec<bool> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn duel_seeded(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

// ------------------------------------------------------------------ monsters

#[test]
fn giant_rat_summons_an_earth_monster_with_1500_or_less_atk_from_the_deck() {
    let mut d = duel_with(&[], &[MECHANICALCHASER, CELTIC]);
    // Only EARTH monsters with 1500 or less ATK in the Deck.
    d.players[0].deck.retain(|&c| c != SILVER_FANG);
    up(&mut d, 0, 0, GIANT_RAT);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    let offered: Vec<CardId> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { targets, .. } if targets.len() == 1 => d.card_at(targets[0]),
            _ => None,
        })
        .collect();
    assert_eq!(offered, vec![CELTIC], "not the DARK Mechanicalchaser");
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&GIANT_RAT));
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn jinzo_7_attacks_directly_past_monsters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, JINZO_7);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 500);
}

#[test]
fn twin_barrel_dragon_destroys_a_card_on_two_heads() {
    let mut seen = [false; 2];
    for seed in 0..60 {
        let mut d = duel_seeded(&[TWIN_BARREL_DRAGON], seed);
        up(&mut d, 1, 0, BEWD);
        summon(&mut d, TWIN_BARREL_DRAGON, vec![]);
        settle(&mut d);
        let source = match d.prompt().kind {
            PromptKind::ChooseTargets { source } => source,
            _ => panic!("not choosing"),
        };
        let mut ev = d.apply(Action::Activate { source, targets: vec![M1(0)] }).unwrap();
        ev.extend(resolve(&mut d));
        let c = coins(&ev);
        assert_eq!(c.len(), 2, "{ev:?}");
        let both = c.iter().all(|&h| h);
        assert_eq!(monsters(&d, 1).is_empty(), both, "{c:?}");
        seen[both as usize] = true;
        if seen == [true, true] {
            return;
        }
    }
    panic!("never saw both outcomes: {seen:?}");
}

#[test]
fn twin_barrel_dragon_also_tosses_when_flip_summoned() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, TWIN_BARREL_DRAGON);
    set_card(&mut d, 1, 0, POT_OF_GREED);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert!(choosing(&d), "{:?}", d.prompt().kind);
    let ev = resolve(&mut d);
    assert_eq!(coins(&ev).len(), 2, "{ev:?}");
}

#[test]
fn steel_scorpion_dooms_a_non_machine_attacker_at_its_controllers_second_end_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MECHANICALCHASER);
    up(&mut d, 1, 0, STEEL_SCORPION);
    up(&mut d, 1, 1, STEEL_SCORPION);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    attack(&mut d, 1, AttackTarget::Monster(1));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty(), "both Scorpions lost the battle");
    // Upstream counts the End Phase of the attack's turn (turn 3), then
    // destroys it at the End Phase of the attacker's controller's 2nd
    // turn after it (turn 7).
    to(&mut d, 6, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![CELTIC, MECHANICALCHASER], "still there after turn 5");
    to(&mut d, 8, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![MECHANICALCHASER], "a Machine is spared");
    assert!(grave(&d, 0).contains(&CELTIC));
}

// ------------------------------------------------------------------ spells

#[test]
fn machine_conversion_factory_powers_up_a_machine_only() {
    let mut d = duel(&[MACHINE_CONVERSION_FACTORY]);
    up(&mut d, 0, 0, MECHANICALCHASER);
    up(&mut d, 0, 1, CELTIC);
    let src = hand_ref(&d, 0, MACHINE_CONVERSION_FACTORY);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "Machine only");
    activate(&mut d, MACHINE_CONVERSION_FACTORY, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2150, 1100));
}

#[test]
fn tribute_to_the_doomed_discards_to_destroy_a_monster() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, CELTIC]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate(&mut d, TRIBUTE_TO_THE_DOOMED, vec![CardRef::hand(0, 1), M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(grave(&d, 1).contains(&SUMMONED_SKULL));
    assert!(grave(&d, 0).contains(&CELTIC), "discarded");
    assert!(hand(&d, 0).is_empty());
}

#[test]
fn tribute_to_the_doomed_needs_a_card_to_discard() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    let src = hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED);
    assert!(!has_activation(&d, src));
    assert!(matches!(d.prompt().kind, PromptKind::Idle));
}
