use duel_core::card::{CardKind, Subtype};
use duel_core::effects::EffectDecl;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const AI_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json");

fn mon(id: CardId, level: u8, atk: i32, def: i32, race: &str) -> CardData {
    CardData {
        id,
        name: format!("Test Monster {id}"),
        kind: CardKind::Monster,
        subtypes: vec![Subtype::Normal],
        attribute: None,
        race: Some(race.into()),
        level,
        atk,
        def,
        text: String::new(),
        effects: vec![],
        set_code: String::new(),
    }
}

fn spell(id: CardId, kind: CardKind, effects: &str) -> CardData {
    CardData {
        id,
        name: format!("Test Card {id}"),
        kind,
        subtypes: vec![],
        attribute: None,
        race: None,
        level: 0,
        atk: 0,
        def: 0,
        text: String::new(),
        effects: serde_json::from_str::<Vec<EffectDecl>>(effects).unwrap(),
        set_code: String::new(),
    }
}

/// Generic fixture cards (not real cards).
fn fixture_db() -> CardDb {
    CardDb::from_cards([
        mon(1, 4, 1500, 1000, "warrior"),
        mon(2, 3, 900, 1500, "beast"),
        mon(3, 6, 2200, 1800, "dragon"),
        spell(10, CardKind::Spell, r#"[{"trigger":{"on":"activate"},"choose":[{"filter":{"face_up":true,"race":"warrior"}}],"operation":[{"op":"equip","atk":300,"def":300}]}]"#),
        spell(11, CardKind::Spell, r#"[{"trigger":{"on":"activate"},"operation":[{"op":"destroy","what":{"select":"all","filter":{}}}]}]"#),
        spell(12, CardKind::Spell, r#"[{"trigger":{"on":"activate"},"operation":[{"op":"destroy","what":{"select":"lowest_atk","filter":{"controller":"opponent"}}}]}]"#),
        spell(13, CardKind::Spell, r#"[{"trigger":{"on":"activate"},"operation":[{"op":"damage","to":"opponent","amount":200}]}]"#),
        spell(14, CardKind::Spell, r#"[{"trigger":{"on":"activate"},"operation":[{"op":"recover","to":"you","amount":500}]}]"#),
        spell(20, CardKind::Trap, r#"[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"trigger_card","filter":{"atk_min":1000}}],"operation":[{"op":"destroy","what":{"select":"trigger_card"}}]}]"#),
    ])
}

fn monster_deck() -> Vec<CardId> {
    (0..40).map(|i| [1, 2, 3][i % 3]).collect()
}

fn new_duel(seed: u64, max_turns: Option<u32>) -> (Duel, Vec<Event>) {
    let cfg = DuelConfig {
        seed,
        max_turns,
        ..Default::default()
    };
    Duel::new(fixture_db(), [monster_deck(), monster_deck()], cfg).unwrap()
}

/// A duel where each player's opening hand is exactly `hands[p]`.
fn scripted_duel(hands: [&[CardId]; 2]) -> Duel {
    let decks = hands.map(|h| {
        let mut d: Vec<CardId> = vec![2; 30];
        d.extend(h.iter().rev());
        d
    });
    let (mut duel, _) = Duel::new(fixture_db(), decks.clone(), DuelConfig::default()).unwrap();
    // Undo the shuffle: replace decks/hands with the scripted order.
    for p in 0..2 {
        let pl = &mut duel.players[p];
        pl.deck = decks[p].clone();
        pl.hand.clear();
        for _ in 0..5 {
            pl.hand.push(pl.deck.pop().unwrap());
        }
    }
    duel
}

fn hand_idx(duel: &Duel, p: PlayerId, id: CardId) -> usize {
    duel.players[p].hand.iter().position(|&c| c == id).unwrap()
}

fn to_phase(duel: &mut Duel, phase: Phase) {
    while duel.phase != phase {
        duel.apply(Action::NextPhase).unwrap();
    }
}

fn pass_turn(duel: &mut Duel) {
    if duel.phase != Phase::End {
        if duel.legal_actions().contains(&Action::ToEndPhase) {
            duel.apply(Action::ToEndPhase).unwrap();
        } else {
            to_phase(duel, Phase::End);
        }
    }
    duel.apply(Action::EndTurn).unwrap();
    // Over the hand size limit: discard the first cards left.
    while let PromptKind::Pick { .. } = duel.prompt().kind {
        let a = duel.legal_actions().into_iter().next().unwrap();
        duel.apply(a).unwrap();
    }
}

fn summon(duel: &mut Duel, id: CardId) {
    let p = duel.turn_player;
    let hand_idx = hand_idx(duel, p, id);
    duel.apply(Action::NormalSummon {
        hand_idx,
        tributes: vec![],
    })
    .unwrap();
}

#[test]
fn vol1_card_data_loads() {
    let db = CardDb::load(DB_PATH).unwrap();
    assert_eq!(db.ids_in_set("vol1").len(), 40, "Vol.1 has 40 cards");
    for id in db.ids_in_set("vol1") {
        let c = db.get(id).unwrap();
        if c.kind != CardKind::Monster {
            assert!(!c.effects.is_empty(), "{} has no effect", c.name);
        }
    }
    let deck = db.random_deck(40, 3, 1);
    assert_eq!(deck.len(), 40);
    assert!(deck.iter().all(|&id| deck.iter().filter(|&&x| x == id).count() <= 3));
    assert_eq!(deck, db.random_deck(40, 3, 1), "seeded deck building is stable");
}

#[test]
fn opening_hands_and_first_turn_draw_skip() {
    let (duel, ev) = new_duel(1, None);
    assert_eq!(duel.turn, 1);
    assert_eq!(duel.phase, Phase::Draw);
    assert_eq!(duel.players[0].hand.len(), 5);
    assert_eq!(duel.players[1].hand.len(), 5);
    assert_eq!(duel.players[0].deck.len(), 35);
    let draws = ev.iter().filter(|e| matches!(e, Event::Draw { .. })).count();
    assert_eq!(draws, 10, "only opening hands are drawn on turn 1");
}

#[test]
fn first_turn_has_no_battle_phase() {
    let (mut duel, _) = new_duel(1, None);
    to_phase(&mut duel, Phase::Main1);
    duel.apply(Action::NextPhase).unwrap();
    assert_eq!(duel.phase, Phase::End);
}

#[test]
fn phases_cycle_in_order_and_turn_passes() {
    let (mut duel, _) = new_duel(1, None);
    pass_turn(&mut duel);
    assert_eq!(duel.turn, 2);
    assert_eq!(duel.turn_player, 1);
    assert_eq!(duel.players[1].hand.len(), 6);
    let mut seen = vec![duel.phase];
    while duel.phase != Phase::End {
        duel.apply(Action::NextPhase).unwrap();
        seen.push(duel.phase);
    }
    assert_eq!(seen, Phase::ALL.to_vec());
    assert!(duel.apply(Action::NextPhase).is_err());
}

#[test]
fn same_seed_same_shuffle() {
    let (a, _) = new_duel(42, None);
    let (b, _) = new_duel(42, None);
    let (c, _) = new_duel(43, None);
    assert_eq!(a.players[0].deck, b.players[0].deck);
    assert_ne!(a.players[0].deck, c.players[0].deck);
}

fn run_duel(duel: &mut Duel, agents: &mut [Box<dyn Agent>; 2]) {
    let mut steps = 0;
    while !duel.is_over() {
        let legal = duel.legal_actions();
        let p = duel.prompt().player;
        let a = agents[p].choose(duel, &legal);
        duel.apply(a).unwrap();
        steps += 1;
        assert!(steps < 20_000, "duel did not finish");
    }
}

#[test]
fn pass_agents_end_by_deck_out() {
    let (mut duel, _) = new_duel(7, None);
    run_duel(&mut duel, &mut [Box::new(PassAgent), Box::new(PassAgent)]);
    // 35 cards left after opening hands: P1 draws turns 2..=70, P0 turns 3..=71.
    assert_eq!(duel.turn, 72);
    assert_eq!(
        duel.result,
        Some(DuelResult::Win {
            winner: 0,
            reason: WinReason::DeckOut
        })
    );
}

#[test]
fn turn_limit_ends_in_draw_when_lp_equal() {
    let (mut duel, _) = new_duel(7, Some(10));
    run_duel(&mut duel, &mut [Box::new(PassAgent), Box::new(PassAgent)]);
    assert_eq!(duel.turn, 10);
    assert_eq!(duel.result, Some(DuelResult::Draw));
}

#[test]
fn summon_and_direct_attack_once() {
    let mut duel = scripted_duel([&[1, 2, 2, 2, 2], &[2; 5]]);
    to_phase(&mut duel, Phase::Main1);
    summon(&mut duel, 1);
    pass_turn(&mut duel);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Battle);
    let attack = Action::Attack {
        attacker: 2,
        target: AttackTarget::Direct,
    };
    duel.apply(attack.clone()).unwrap();
    assert_eq!(duel.players[1].lp, 8000 - 1500);
    assert!(duel.apply(attack).is_err(), "can't attack twice");
}

#[test]
fn flip_summon_and_position_rules() {
    let mut duel = scripted_duel([&[1, 2, 2, 2, 2], &[2; 5]]);
    to_phase(&mut duel, Phase::Main1);
    let h = hand_idx(&duel, 0, 1);
    duel.apply(Action::SetMonster {
        hand_idx: h,
        tributes: vec![],
    })
    .unwrap();
    assert!(
        !duel.legal_actions().contains(&Action::FlipSummon { zone: 2 }),
        "no flip summon the turn it was set"
    );
    pass_turn(&mut duel);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Main1);
    duel.apply(Action::FlipSummon { zone: 2 }).unwrap();
    assert_eq!(
        duel.players[0].monsters[2].as_ref().unwrap().position,
        Position::FaceUpAttack
    );
    assert!(
        !duel.legal_actions().contains(&Action::ChangePosition { zone: 2 }),
        "one position change per turn"
    );
    pass_turn(&mut duel);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Main1);
    duel.apply(Action::ChangePosition { zone: 2 }).unwrap();
    assert_eq!(
        duel.players[0].monsters[2].as_ref().unwrap().position,
        Position::FaceUpDefense
    );
}

#[test]
fn trap_hole_destroys_1000_atk_summon_only() {
    // P0 sets the trap turn 1; P1 summons on later turns.
    let mut duel = scripted_duel([&[20, 2, 2, 2, 2], &[1, 2, 2, 2, 2]]);
    to_phase(&mut duel, Phase::Main1);
    let h = hand_idx(&duel, 0, 20);
    duel.apply(Action::SetSpellTrap { hand_idx: h }).unwrap();
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Main1);

    // A 900 ATK monster does not open a response window.
    let h2 = hand_idx(&duel, 1, 2);
    duel.apply(Action::NormalSummon {
        hand_idx: h2,
        tributes: vec![],
    })
    .unwrap();
    assert_eq!(duel.prompt().kind, PromptKind::Idle);
    pass_turn(&mut duel);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Main1);

    summon(&mut duel, 1);
    let prompt = duel.prompt();
    assert_eq!(prompt.player, 0);
    assert!(matches!(prompt.kind, PromptKind::Window { .. }));
    let act = duel
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { .. }))
        .expect("trap is activatable");
    duel.apply(act).unwrap();
    assert_eq!(duel.players[1].monster_count(), 1, "only the 900 ATK monster is left");
    assert!(duel.players[0].graveyard.contains(&20));
    assert_eq!(duel.prompt().player, 1, "back to the turn player");
}

#[test]
fn trap_cannot_respond_the_turn_it_is_set() {
    // P0 sets the trap; P1 is not given the trap; P0's own summon never
    // triggers it, and it is not usable the same turn.
    let mut duel = scripted_duel([&[20, 1, 2, 2, 2], &[2; 5]]);
    to_phase(&mut duel, Phase::Main1);
    let h = hand_idx(&duel, 0, 20);
    duel.apply(Action::SetSpellTrap { hand_idx: h }).unwrap();
    summon(&mut duel, 1);
    assert_eq!(duel.prompt().kind, PromptKind::Idle);
}

#[test]
fn equip_gains_300_only_on_matching_race_and_leaves_with_monster() {
    let mut duel = scripted_duel([&[1, 2, 10, 11, 2], &[2; 5]]);
    to_phase(&mut duel, Phase::Main1);
    summon(&mut duel, 1);
    let h = hand_idx(&duel, 0, 10);
    let legal = duel.legal_actions();
    let equips: Vec<_> = legal
        .iter()
        .filter(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, h)))
        .collect();
    assert_eq!(equips.len(), 1, "only the warrior is a valid target");
    duel.apply(equips[0].clone()).unwrap();
    let r = CardRef::monster(0, 2);
    assert_eq!((duel.atk(r), duel.def(r)), (1800, 1300));
    assert_eq!(duel.equips_of(r).len(), 1);

    // Destroy-all: the monster goes, and the equip with it.
    let h = hand_idx(&duel, 0, 11);
    duel.apply(Action::Activate {
        source: CardRef::hand(0, h),
        targets: vec![],
    })
    .unwrap();
    assert_eq!(duel.players[0].monster_count(), 0);
    assert!(duel.players[0].spell_traps.iter().all(Option::is_none));
    for id in [1, 10, 11] {
        assert!(duel.players[0].graveyard.contains(&id));
    }
}

#[test]
fn destroy_lowest_burn_and_recover() {
    let mut duel = scripted_duel([&[2, 2, 2, 2, 2], &[12, 13, 14, 2, 2]]);
    to_phase(&mut duel, Phase::Main1);
    summon(&mut duel, 2);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Main1);
    for id in [12, 13, 14] {
        let h = hand_idx(&duel, 1, id);
        duel.apply(Action::Activate {
            source: CardRef::hand(1, h),
            targets: vec![],
        })
        .unwrap();
    }
    assert_eq!(duel.players[0].monster_count(), 0, "lowest-ATK monster destroyed");
    assert_eq!(duel.players[0].lp, 7800);
    assert_eq!(duel.players[1].lp, 8500);
}

#[test]
fn battle_damage_reaches_zero_and_wins() {
    let mut duel = scripted_duel([&[1, 2, 2, 2, 2], &[2; 5]]);
    duel.players[1].lp = 1000;
    to_phase(&mut duel, Phase::Main1);
    summon(&mut duel, 1);
    pass_turn(&mut duel);
    pass_turn(&mut duel);
    to_phase(&mut duel, Phase::Battle);
    duel.apply(Action::Attack {
        attacker: 2,
        target: AttackTarget::Direct,
    })
    .unwrap();
    assert_eq!(
        duel.result,
        Some(DuelResult::Win {
            winner: 0,
            reason: WinReason::LifePoints
        })
    );
}

#[test]
fn rule_agents_finish_vol1_duels() {
    let db = CardDb::load(DB_PATH).unwrap();
    for seed in 0..20 {
        let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 100)];
        let cfg = DuelConfig {
            seed,
            ..Default::default()
        };
        let (mut duel, _) = Duel::new(db.clone(), decks, cfg).unwrap();
        let mut agents: [Box<dyn Agent>; 2] = [
            Box::new(RuleAgent::load(AI_PATH).unwrap()),
            Box::new(RuleAgent::load(AI_PATH).unwrap()),
        ];
        run_duel(&mut duel, &mut agents);
        assert!(duel.result.is_some());
    }
}

#[test]
fn surrender_ends_the_duel_for_the_opponent() {
    let (mut duel, _) = new_duel(3, None);
    let ev = duel.surrender(0);
    let want = DuelResult::Win { winner: 1, reason: WinReason::Surrender };
    assert_eq!(duel.result, Some(want));
    assert!(matches!(ev.as_slice(), [Event::DuelEnd { result }] if *result == want));
    // Once over, nothing more happens.
    assert!(duel.surrender(1).is_empty());
    assert_eq!(duel.result, Some(want));
}
