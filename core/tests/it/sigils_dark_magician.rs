//! Magician's Bond and Immortal Dark Magic
//! (`core/scripts/rogue/*/summons.ygo`).

use crate::common::*;
use duel_core::rogue::RogueRun;
use duel_core::*;

const DARK_MAGICIAN: CardId = 46986414;
const DM_GIRL: CardId = 38033121; // Level 6
const SKILLED: CardId = 73752131; // Skilled Dark Magician, Level 4
const DM_KNIGHT: CardId = 50725996; // a Warrior
const DARK_PALADIN: CardId = 98502113; // Fusion Monster
const THOUSAND_KNIVES: CardId = 63391643;
const CURTAIN: CardId = 99789342; // Special Summons "Dark Magician" from the Deck
const SAGES_STONE: CardId = 13604200; // with Dark Magician Girl, the same
const RAIGEKI: CardId = 12580477;
const GIANT_RAT: CardId = 97017120; // not a Spellcaster
const ATT: Position = Position::FaceUpAttack;

fn deck(d: &mut Duel, cards: &[CardId]) {
    d.players[0].deck = cards.to_vec().into();
}

fn duel_with(sigil: &str, hand: &[CardId], in_deck: &[CardId]) -> Duel {
    let mut d = sigil_duel(&[sigil], &[]);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    deck(&mut d, in_deck);
    d
}

fn normal_summon(d: &mut Duel, id: CardId) {
    let r = hand_ref(d, 0, id);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == r.idx)).expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// What each pick offers (sorted), and the first of `want` it has taken.
/// Every question is answered yes.
fn finish(d: &mut Duel, want: &[CardId]) -> Vec<Vec<CardId>> {
    let mut offered = Vec::new();
    loop {
        let legal = d.legal_actions();
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let cards: Vec<(CardRef, CardId)> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some((*card, d.card_at(*card)?)) } else { None }).collect();
                let mut ids: Vec<CardId> = cards.iter().map(|c| c.1).collect();
                ids.sort_unstable();
                ids.dedup();
                offered.push(ids);
                Action::Pick { card: cards.iter().find(|c| want.contains(&c.1)).unwrap_or(&cards[0]).0 }
            }
            PromptKind::Window { .. } if use_trigger(d) => continue,
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::ChooseTargets { .. } => legal[0].clone(),
            _ => return offered,
        };
        d.apply(a).unwrap();
    }
}

fn sorted(mut v: Vec<CardId>) -> Vec<CardId> {
    v.sort_unstable();
    v
}

#[test]
fn magicians_bond_adds_a_dark_magician_or_a_card_that_mentions_it_once_per_turn() {
    let mut d = duel_with("magicians_bond", &[SKILLED, SAGES_STONE], &[DARK_MAGICIAN, DARK_MAGICIAN, THOUSAND_KNIVES, GIANT_RAT, GIANT_RAT]);
    place(&mut d, 0, 4, DM_GIRL, ATT);
    normal_summon(&mut d, SKILLED);
    let offered = finish(&mut d, &[THOUSAND_KNIVES]);
    assert_eq!(offered, [sorted(vec![DARK_MAGICIAN, THOUSAND_KNIVES])]);
    assert!(d.players[0].hand.contains(&THOUSAND_KNIVES));
    // Used this turn: not for the Special Summon.
    activate(&mut d, SAGES_STONE, Vec::new());
    finish(&mut d, &[]);
    assert!(monsters(&d, 0).contains(&DARK_MAGICIAN));
    assert!(!d.players[0].hand.contains(&DARK_MAGICIAN));
}

#[test]
fn magicians_bond_answers_a_special_summon_but_not_another_monster() {
    let mut d = duel_with("magicians_bond", &[CURTAIN], &[DARK_MAGICIAN, DARK_MAGICIAN]);
    activate(&mut d, CURTAIN, Vec::new());
    finish(&mut d, &[]);
    assert_eq!(d.players[0].hand.to_vec(), [DARK_MAGICIAN]);

    let mut d = duel_with("magicians_bond", &[GIANT_RAT], &[DARK_MAGICIAN]);
    normal_summon(&mut d, GIANT_RAT);
    assert!(finish(&mut d, &[]).is_empty());
    // Nothing to add: it isn't asked.
    let mut d = duel_with("magicians_bond", &[SKILLED], &[GIANT_RAT]);
    normal_summon(&mut d, SKILLED);
    assert!(finish(&mut d, &[]).is_empty());
}

#[test]
fn immortal_dark_magic_boosts_spellcasters_and_dark_magicians_once() {
    let mut d = duel_with("immortal_dark_magic", &[], &[GIANT_RAT]);
    place(&mut d, 0, 0, DARK_MAGICIAN, ATT);
    place(&mut d, 0, 1, DM_KNIGHT, ATT);
    place(&mut d, 0, 2, GIANT_RAT, ATT);
    let printed = |id: CardId| d.card(id).unwrap().atk;
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2)), (3100, printed(DM_KNIGHT) + 600, printed(GIANT_RAT)));
}

#[test]
fn immortal_dark_magic_summons_and_adds_for_a_normal_summon() {
    let mut d = duel_with("immortal_dark_magic", &[SKILLED], &[DARK_MAGICIAN, THOUSAND_KNIVES, GIANT_RAT]);
    normal_summon(&mut d, SKILLED);
    let offered = finish(&mut d, &[]);
    assert_eq!(sorted(monsters(&d, 0)), [DARK_MAGICIAN, SKILLED]);
    assert_eq!(d.players[0].hand.to_vec(), [THOUSAND_KNIVES]);
    assert_eq!(offered.last().unwrap(), &[THOUSAND_KNIVES], "Dark Magician doesn't mention itself");
    assert_eq!(d.players[0].deck.to_vec(), [GIANT_RAT]);
}

#[test]
fn immortal_dark_magic_does_the_half_it_can() {
    // Upstream: with no zone, or none in the Deck, the other half happens.
    let mut d = duel_with("immortal_dark_magic", &[SKILLED], &[THOUSAND_KNIVES, GIANT_RAT]);
    normal_summon(&mut d, SKILLED);
    finish(&mut d, &[]);
    assert_eq!((monsters(&d, 0), d.players[0].hand.to_vec()), (vec![SKILLED], vec![THOUSAND_KNIVES]));

    let mut d = duel_with("immortal_dark_magic", &[SKILLED], &[DARK_MAGICIAN, THOUSAND_KNIVES]);
    for z in 0..4 {
        place(&mut d, 0, z, GIANT_RAT, ATT);
    }
    normal_summon(&mut d, SKILLED);
    finish(&mut d, &[]);
    assert_eq!((monsters(&d, 0).len(), d.players[0].hand.to_vec()), (5, vec![THOUSAND_KNIVES]));

    let mut d = duel_with("immortal_dark_magic", &[SKILLED], &[DARK_MAGICIAN, GIANT_RAT]);
    normal_summon(&mut d, SKILLED);
    finish(&mut d, &[]);
    assert_eq!((sorted(monsters(&d, 0)), d.players[0].hand.len()), (vec![DARK_MAGICIAN, SKILLED], 0));
}

#[test]
fn immortal_dark_magic_replaces_destroyed_dark_magicians_once_for_those_together() {
    let mut d = duel_with("immortal_dark_magic", &[], &[DM_GIRL, SKILLED, THOUSAND_KNIVES, GIANT_RAT]);
    d.players[0].extra = vec![DARK_PALADIN].into();
    // One that isn't a Dark Magician first: it doesn't stand for the others.
    place(&mut d, 0, 0, GIANT_RAT, ATT);
    place(&mut d, 0, 1, DARK_MAGICIAN, ATT);
    place(&mut d, 0, 2, DARK_MAGICIAN, ATT);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    let r = hand_ref(&d, 1, RAIGEKI);
    d.apply(Action::Activate { source: r, targets: Vec::new() }).unwrap();
    let offered = finish(&mut d, &[DARK_PALADIN]);
    assert_eq!(offered, [sorted(vec![DM_GIRL, SKILLED, DARK_PALADIN])], "once, and it isn't optional");
    assert_eq!(monsters(&d, 0), [DARK_PALADIN]);
}

#[test]
fn the_lists_are_every_card_that_mentions_it() {
    let db = db();
    let scripts = ["sigils", "fusions"].map(|g| std::fs::read_to_string(format!("{}/scripts/rogue/{g}/summons.ygo", env!("CARGO_MANIFEST_DIR"))).unwrap());
    let snake = |n: &str| n.to_lowercase().replace('\'', "").split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("_");
    let mut n = 0;
    for c in db.all_ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.text.contains("\"Dark Magician\"")) {
        n += 1;
        for s in &scripts {
            assert!(s.contains(&format!("name == {}", snake(&c.name))), "{} mentions \"Dark Magician\"", c.name);
        }
    }
    assert!(n >= 14, "{n}");
}

#[test]
fn the_seed_sells_the_piece_that_completes_the_fusion() {
    let mut data = rogue_data();
    data.gate(&db());
    let seed: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../seeds/dark_magician_sigils.json")).unwrap()).unwrap();
    let ids = |k: &str| seed[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let (owned, sold) = (ids("sigils"), ids("shop_sigils"));
    let fusion = data.sigil("immortal_dark_magic").unwrap();
    assert!(fusion.implemented);
    for id in owned.iter().chain(&sold) {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
    let mut run = RogueRun::new(&data, 1);
    run.sigils = owned;
    let fused = run.add_sigil(&data, &sold[0]).expect("the fourth piece fuses");
    assert_eq!(fused.result, "immortal_dark_magic");
    assert_eq!(run.sigils, ["immortal_dark_magic"]);
}

/// Its "if" doesn't miss the timing: a "Dark Magician" The Creator brings
/// back with another sigil's effect still to resolve after it.
#[test]
fn magicians_bond_answers_a_summon_in_the_middle_of_a_chain() {
    for sigils in [&["the_creator", "magicians_bond"][..], &["healing_spring", "the_creator", "magicians_bond"], &["healing_spring", "moth_brood", "the_creator", "magicians_bond"], &["warrior_blade", "earth_orb", "vanguard_call", "eternal_flame", "eye_of_the_typhoon", "healing_spring", "moth_brood", "the_creator", "magicians_bond"]] {
        let mut d = sigil_duel(sigils, &[]);
        d.players[0].hand.clear();
        d.players[1].hand.clear();
        deck(&mut d, &[GIANT_RAT, GIANT_RAT, GIANT_RAT, DM_GIRL, GIANT_RAT]);
        d.players[0].graveyard = vec![DARK_MAGICIAN].into();
        place(&mut d, 0, 4, 89091579, ATT); // Basic Insect, for Moth Brood
        let start = d.turn;
        for _ in 0..200 {
            if d.turn == start + 2 && d.phase == Phase::Main1 {
                break;
            }
            let legal = d.legal_actions();
            let a = match d.prompt().kind {
                PromptKind::Window { .. } if use_trigger(&mut d) => continue,
                PromptKind::Ask { .. } => Action::Answer { yes: true },
                PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
                PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. } => legal.iter().find(|a| !matches!(a, Action::Pass)).unwrap().clone(),
                _ => legal.iter().find(|a| matches!(a, Action::Pass)).unwrap_or(&legal[0]).clone(),
            };
            d.apply(a).unwrap();
        }
        assert!(d.players[0].hand.contains(&DM_GIRL), "{sigils:?} {:?}", d.players[0].hand);
    }
}
