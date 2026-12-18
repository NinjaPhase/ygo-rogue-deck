//! Shadow Duel curses: how they are drawn, rolled with a run's bosses, and
//! what each implemented one does in a duel (see docs/rogue/CURSES.md).

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::{FieldCard, HAND_LIMIT, OPENING_HAND, STARTING_LP};
use duel_core::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // beast normal L3 1200/800
const CELTIC: CardId = 91152256; // warrior normal L4 1400/1200

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A run between duels at `round` (offers and curses rolled), holding
/// `sigils`.
fn run_at(data: &RogueData, round: u32, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 3);
    run.stage = Stage::Ready;
    run.round = round;
    run.sigils = ids(sigils);
    run.offers.clear();
    run.normalize(Some(data));
    run
}

/// A Shadow Duel with `curses` on player 0, who goes first; the boss
/// (player 1) starts on `boss_lp`.
fn cursed(curses: &[&str], sigils: &[&str], first: PlayerId) -> (Duel, DuelConfig, [Vec<CardId>; 2]) {
    cursed_at(curses, sigils, first, 0)
}

/// [`cursed`] at Challenge level `level` (amplified from 2).
fn cursed_at(curses: &[&str], sigils: &[&str], first: PlayerId, level: u8) -> (Duel, DuelConfig, [Vec<CardId>; 2]) {
    let data = data();
    let db = db();
    let mut run = run_at(&data, 2, sigils);
    run.challenge = level;
    run.curses = ids(curses);
    run.curse_seed = 42;
    let mut cfg = DuelConfig {
        seed: 1,
        first_player: first,
        boosts: [run.boosts(&data), Vec::new()],
        sigils: [run.duel_sigils(&data), Vec::new()],
        starting_lp: Some([STARTING_LP, data.round(2).lp]),
        ..Default::default()
    };
    let mut decks = [vec![SILVER_FANG; 40], vec![CELTIC; 40]];
    apply_curses(&run, &data, &db, 0, &mut cfg, &mut decks);
    let (d, _) = Duel::new(db, decks.clone(), cfg.clone()).unwrap();
    (d, cfg, decks)
}

/// Play on, passing every window and taking the first pick, until `turn`'s
/// Main Phase 1 (or the duel ends).
fn play_to_main1(d: &mut Duel, turn: u32) {
    for _ in 0..5000 {
        if d.result.is_some() || (d.turn == turn && d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle) {
            return;
        }
        let legal = d.legal_actions();
        let a = if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            Action::NextPhase
        } else if let Some(p) = legal.iter().find(|a| matches!(a, Action::Pick { .. })) {
            p.clone()
        } else if legal.contains(&Action::Pass) {
            Action::Pass
        } else {
            legal[0].clone()
        };
        d.apply(a).unwrap();
    }
    panic!("never reached turn {turn}");
}

// --- Drawing ----------------------------------------------------------

#[test]
fn the_data_holds_all_28_curses_in_upstream_order() {
    let data = data();
    let keys: Vec<&str> = data.curses.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(keys.len(), 28);
    assert_eq!(&keys[..3], ["relic_seal", "frailty", "tax"]);
    assert_eq!(keys[27], "ojamagic");
    let not_done: Vec<&str> = data.curses.iter().filter(|c| !c.implemented).map(|c| c.id.as_str()).collect();
    assert!(not_done.is_empty(), "{not_done:?}");
    assert!(data.curse("relic_seal").unwrap().rare && data.curse("time_limit").unwrap().rare);
    assert_eq!(data.junk.len(), 373, "every Stinkers card");
}

#[test]
fn draws_follow_upstreams_rules() {
    let data = data();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..2000 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let out = draw_curses(&data.curses, 3, &[], &mut rng);
        assert_eq!(out.len(), 3);
        for (i, id) in out.iter().enumerate() {
            let def = data.curse(id).unwrap();
            assert!(def.implemented, "{id} is not done yet");
            if def.unique {
                assert!(!out[i + 1..].contains(id), "{id} twice in {out:?}");
            }
            assert!(!def.clashes.iter().any(|c| out.contains(c)), "{id} clashes in {out:?}");
            seen.insert(id.clone());
        }
    }
    assert_eq!(seen.len(), 28, "every curse comes up");

    // Excluded curses never come; the same seed draws the same.
    let all_but_two: Vec<String> =
        data.curses.iter().map(|c| c.id.clone()).filter(|c| c != "frailty" && c != "miller").collect();
    for seed in 0..50 {
        let out = draw_curses(&data.curses, 3, &all_but_two, &mut ChaCha8Rng::seed_from_u64(seed));
        // Miller is unique: once, then Cracked Blade (stackable) fills in.
        assert!(out.iter().filter(|c| *c == "miller").count() <= 1, "{out:?}");
        assert!(out.iter().all(|c| c == "frailty" || c == "miller"));
        assert_eq!(out, draw_curses(&data.curses, 3, &all_but_two, &mut ChaCha8Rng::seed_from_u64(seed)));
    }
    // Only unique curses left, all drawn: nothing more comes.
    let only_miller: Vec<String> = data.curses.iter().map(|c| c.id.clone()).filter(|c| c != "miller").collect();
    assert_eq!(draw_curses(&data.curses, 3, &only_miller, &mut ChaCha8Rng::seed_from_u64(1)), ids(&["miller"]));
}

#[test]
fn rare_curses_come_half_as_often() {
    let data = data();
    let (mut rare, mut common) = (0, 0);
    for seed in 0..20000 {
        match draw_curses(&data.curses, 1, &[], &mut ChaCha8Rng::seed_from_u64(seed))[0].as_str() {
            "time_limit" => rare += 1,
            "frailty" => common += 1,
            _ => {}
        }
    }
    let ratio = rare as f64 / common as f64;
    assert!((0.4..0.6).contains(&ratio), "{rare} vs {common}");
}

#[test]
fn ritual_decks_are_never_dealt_no_specials() {
    let db = db();
    let data = data();
    let ritual: Vec<&OpponentDef> =
        data.opponents.iter().filter(|o| o.decks.iter().any(|d| holds_ritual_spell(&db, d))).collect();
    assert!(!ritual.is_empty(), "some boss decks hold a Ritual Spell");
    // Every roll against a Ritual deck, over many rerolls.
    let mut run = run_at(&data, 8, &[]);
    let mut met = 0;
    for seed in 0..300 {
        run.boss_rerolls = 0;
        run.reroll_boss(&db, &data, &Affinity::none(&data), seed).unwrap();
        if holds_ritual_spell(&db, run.opponent_list(&data)) {
            met += 1;
            assert!(!run.curses.contains(&"no_specials".to_string()), "{:?}", run.curses);
        }
    }
    assert!(met > 0, "met a Ritual deck");
}

// --- The run ----------------------------------------------------------

#[test]
fn bosses_get_one_two_then_three_curses() {
    let db = db();
    let data = data();
    let shadow: Vec<u32> = (0..data.rounds()).filter(|&r| data.round(r).shadow).collect();
    assert_eq!(shadow, [2, 5, 8]);
    let mut run = run_at(&data, 0, &[]);
    for round in 0..data.rounds() - 1 {
        assert_eq!(run.round, round);
        let want = shadow.iter().position(|&r| r == round).map_or(0, |i| i + 1);
        assert_eq!(run.curses.len(), want, "round {round}: {:?}", run.curses);
        assert_eq!(run.curse_seed != 0, want > 0);
        run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), round as u64 + 11);
    }
    // Saved and loaded: the same curses.
    let json = serde_json::to_string(&run).unwrap();
    let back: RogueRun = serde_json::from_str(&json).unwrap();
    assert_eq!(back.curses, run.curses);
}

#[test]
fn a_boss_reroll_draws_new_curses_none_of_the_last() {
    let db = db();
    let data = data();
    for round in [2, 5] {
        let mut run = run_at(&data, round, &[]);
        for seed in 0..40 {
            let old = run.curses.clone();
            run.reroll_boss(&db, &data, &Affinity::none(&data), seed).unwrap();
            assert_eq!(run.curses.len(), old.len());
            assert!(run.curses.iter().all(|c| !old.contains(c)), "{old:?} then {:?}", run.curses);
        }
    }
}

#[test]
fn old_saves_get_curses_and_other_duels_have_none() {
    let data = data();
    // A save from before curses, on a Shadow Duel: rolled on load.
    let mut run = run_at(&data, 5, &[]);
    run.curses.clear();
    let mut json: serde_json::Value = serde_json::to_value(&run).unwrap();
    json.as_object_mut().unwrap().remove("curses");
    json.as_object_mut().unwrap().remove("curse_seed");
    let mut old: RogueRun = serde_json::from_value(json).unwrap();
    assert!(old.curses.is_empty());
    old.normalize(Some(&data));
    assert_eq!(old.curses.len(), 2);
    // Not a Shadow Duel.
    assert!(run_at(&data, 3, &[]).curses.is_empty());
}

// --- In the duel -----------------------------------------------------

#[test]
fn stat_curses_change_monsters_and_stack() {
    let (mut d, _, _) = cursed(&["frailty", "frailty", "hunger", "brittle", "enemy_power"], &[], 0);
    d.players[0].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    d.players[1].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    let you = CardRef::monster(0, 0);
    assert_eq!(d.atk(you), 1400 - 400 - 100);
    assert_eq!(d.def(you), 1200 - 300 - 200);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400 + 200);
    // Never below 0.
    let (mut d, _, _) = cursed(&["frailty", "frailty", "frailty"], &[], 0);
    d.players[0].monsters[0] = Some(FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0));
    d.players[0].monsters[1] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 600);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 800);
}

#[test]
fn withering_soul_takes_lp_down_to_2000() {
    let (d, _, _) = cursed(&["drain"], &[], 0);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 4500, "the boss keeps theirs");
    let (d, _, _) = cursed(&["drain", "drain", "drain", "drain", "drain", "drain", "drain"], &[], 0);
    assert_eq!(d.players[0].lp, 2000);
    // LP already below the floor stay.
    let data = data();
    let mut run = run_at(&data, 2, &[]);
    run.curses = ids(&["drain"]);
    let mut cfg = DuelConfig { starting_lp: Some([1500, 4500]), ..Default::default() };
    apply_curses(&run, &data, &db(), 0, &mut cfg, &mut Default::default());
    assert_eq!(cfg.starting_lp, Some([1500, 4500]));
}

#[test]
fn thin_ranks_and_hand_limiter() {
    // The boss goes first: the player's opening hand is all they hold.
    let (d, _, _) = cursed(&["short_handed"], &[], 1);
    assert_eq!(d.players[0].hand.len(), OPENING_HAND - 2);
    assert_eq!(d.players[1].hand.len(), OPENING_HAND, "the boss's is whole");
    let (d, _, _) = cursed(&["short_handed", "short_handed", "short_handed"], &[], 1);
    assert_eq!(d.players[0].hand.len(), 0);

    let (mut d, _, _) = cursed(&["hand_limiter"], &[], 0);
    assert_eq!(d.players[0].hand_limit, Some(HAND_LIMIT - 2));
    assert_eq!(d.players[1].hand_limit, None);
    // At the end of the turn, the hand is cut to 4.
    d.players[0].hand = vec![SILVER_FANG; 6];
    play_to_main1(&mut d, 2);
    assert_eq!(d.players[0].hand.len(), 4);
    let (d, _, _) = cursed(&["hand_limiter", "hand_limiter", "hand_limiter", "hand_limiter"], &[], 0);
    assert_eq!(d.players[0].hand_limit, Some(0));
}

#[test]
fn shadow_toll_burns_you_at_your_end_phase_only() {
    let (mut d, _, _) = cursed(&["tax", "tax"], &[], 0);
    play_to_main1(&mut d, 2);
    assert_eq!(d.players[0].lp, 8000 - 400, "2 copies on turn 1");
    play_to_main1(&mut d, 3);
    assert_eq!(d.players[0].lp, 8000 - 400, "not in the boss's End Phase");
    assert_eq!(d.players[1].lp, 4500);
    // The curse is a card in the player's sigil zone.
    assert_eq!(d.players[0].sigils.len(), 2);
    assert_eq!(d.card(d.players[0].sigils[0]).unwrap().name, "Shadow Toll");
}

#[test]
fn miller_mills_ten_once() {
    let (mut d, _, _) = cursed(&["miller"], &[], 0);
    play_to_main1(&mut d, 1);
    assert_eq!(d.players[0].graveyard.len(), 10);
    play_to_main1(&mut d, 3);
    assert_eq!(d.players[0].graveyard.len(), 10, "once per Duel");
    assert!(d.players[1].graveyard.is_empty());
}

#[test]
fn rain_of_mercy_heals_the_boss_in_their_standby() {
    let (mut d, _, _) = cursed(&["rain_of_mercy", "rain_of_mercy"], &[], 0);
    play_to_main1(&mut d, 1);
    assert_eq!(d.players[1].lp, 4500, "not in the player's Standby Phase");
    play_to_main1(&mut d, 2);
    assert_eq!(d.players[1].lp, 4500 + 800);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[1].lp, 4500 + 1600);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[1].sigils.len(), 2, "on the boss's side");
}

#[test]
fn time_limit_wins_for_the_boss_after_20_turns() {
    // The boss's first turn is turn 2: they win at the end of turn 21.
    let (mut d, _, _) = cursed(&["time_limit"], &[], 0);
    play_to_main1(&mut d, 21);
    assert!(d.result.is_none(), "{:?}", d.result);
    play_to_main1(&mut d, 22);
    let r = d.result.expect("the duel is over");
    assert!(r.won_by(1), "{r:?}");
}

#[test]
fn no_specials_allowed_stops_both_players() {
    let (d, _, _) = cursed(&["no_specials"], &[], 0);
    for p in 0..2 {
        assert!(!d.may_summon(p, CELTIC, true));
        assert!(d.may_summon(p, CELTIC, false), "Normal Summons go on");
    }
    let (d, _, _) = cursed(&["frailty"], &[], 0);
    assert!(d.may_summon(0, CELTIC, true));
}

#[test]
fn relic_seal_seals_half_the_sigils_rounded_up() {
    let data = data();
    let sigils = ["healing_spring", "eternal_flame", "bottomless_draw"];
    let (_, plain, _) = cursed(&[], &sigils, 0);
    assert_eq!(plain.sigils[0].len(), 3);
    let (_, cfg, _) = cursed(&["relic_seal"], &sigils, 0);
    assert_eq!(cfg.sigils[0].len(), 1, "2 of 3 sealed");
    // Boosts go with their sigils.
    let boosting = ["rallying_banner", "healing_spring"];
    let (_, cfg, _) = cursed(&["relic_seal"], &boosting, 0);
    let banner_boosts = data.sigil("rallying_banner").unwrap().boosts();
    let kept_banner = cfg.boosts[0] == banner_boosts;
    assert!(kept_banner || cfg.boosts[0].is_empty());
    assert_eq!(cfg.sigils[0].len(), if kept_banner { 0 } else { 1 });
    // The pick is fixed by the seed.
    assert_eq!(sealed(4, 7, 2), sealed(4, 7, 2));
    assert_eq!(sealed(4, 7, 2).len(), 2);
    assert_eq!(sealed(5, 7, 2).len(), 3);
    assert!(sealed(0, 7, 2).is_empty());
}

#[test]
fn junk_shuffles_stinkers_into_your_deck_for_the_duel() {
    let data = data();
    let (d, _, decks) = cursed(&["junk"], &[], 0);
    assert_eq!(decks[0].len(), 45);
    let junk: Vec<CardId> = decks[0][40..].to_vec();
    assert!(junk.iter().all(|c| data.junk.contains(c)));
    let mut uniq = junk.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 5, "no repeats");
    let held = d.players[0].deck.len() + d.players[0].hand.len();
    assert_eq!(held, 45);
    assert_eq!(decks[1].len(), 40);
    // Two copies: 10.
    let (_, _, decks) = cursed(&["junk", "junk"], &[], 0);
    assert_eq!(decks[0].len(), 50);
}

// --- The rest (ported Dec 2026) -----------------------------------------

const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const HINOTAMA: CardId = 46130346; // 500 damage
const RAIGEKI: CardId = 12580477;
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;
const ROTA: CardId = 32807846; // Reinforcement of the Army
const JUST_DESSERTS: CardId = 24068492; // Trap: 500 per opponent's monster
const CANNON_SOLDIER: CardId = 11384280; // ignition: Tribute a monster, 500
const OJAMA_TOKEN: CardId = 29843092;
const SCAPEGOAT: CardId = 73915051;
const DOUBLE_COSTON: CardId = 44436472; // DARK: counts as 2 Tributes for a DARK
const SUMMONED_SKULL: CardId = 70781052; // DARK L6

/// Play on (passing, picking the first choice) until the turn player is
/// idle again.
fn settle(d: &mut Duel) {
    for _ in 0..300 {
        if d.result.is_some() {
            return;
        }
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return;
        }
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Pick { .. }))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never settled");
}

/// A Shadow Duel with `curses` at Challenge `level` (`sigils` held), at
/// player 0's Main Phase 1, made turn 3 (so they can attack), both
/// players on 8000 LP.
fn at_main(curses: &[&str], sigils: &[&str], level: u8) -> Duel {
    let (mut d, _, _) = cursed_at(curses, sigils, 0, level);
    play_to_main1(&mut d, 1);
    settle(&mut d);
    d.turn = 3;
    d.players[0].lp = 8000;
    d.players[1].lp = 8000;
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// Player 0's `mine` attacks player 1's `theirs`: both players' LP after.
fn clash(curses: &[&str], level: u8, mine: CardId, theirs: CardId) -> [i32; 2] {
    let mut d = at_main(curses, &[], level);
    up(&mut d, 0, 0, mine);
    up(&mut d, 1, 0, theirs);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    [d.players[0].lp, d.players[1].lp]
}

/// The activation of the card in player 0's hand, if they may.
fn hand_activation(d: &Duel) -> Option<Action> {
    d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand))
}

/// Player 0 activates `card` from their hand (only it there), and it
/// resolves.
fn play(d: &mut Duel, card: CardId) {
    d.players[0].hand = vec![card];
    let a = hand_activation(d).expect("it can be activated");
    d.apply(a).unwrap();
    settle(d);
}

#[test]
fn dulled_edge_and_open_wound_scale_battle_damage() {
    // 3000 into 1400: 1600 to the boss.
    assert_eq!(clash(&[], 0, BEWD, CELTIC), [8000, 8000 - 1600]);
    assert_eq!(clash(&["mercy"], 0, BEWD, CELTIC), [8000, 8000 - 800]);
    assert_eq!(clash(&["mercy"], 2, BEWD, CELTIC), [8000, 8000 - 533], "a third, rounded down");
    // 1400 into 3000: 1600 to the player.
    assert_eq!(clash(&["exposed"], 0, CELTIC, BEWD), [8000 - 2400, 8000]);
    assert_eq!(clash(&["exposed", "exposed"], 0, CELTIC, BEWD), [8000 - 3600, 8000], "x1.5 per copy");
    assert_eq!(clash(&["exposed"], 2, CELTIC, BEWD), [8000 - 3200, 8000]);
    // Each only one way.
    assert_eq!(clash(&["mercy"], 0, CELTIC, BEWD), [8000 - 1600, 8000]);
    assert_eq!(clash(&["exposed"], 0, BEWD, CELTIC), [8000, 8000 - 1600]);
}

#[test]
fn withered_hope_halves_your_lp_gains() {
    // Healing Spring's 200 in the player's turn-1 Standby Phase.
    let gained = |curses: &[&str], level: u8| {
        let (mut d, _, _) = cursed_at(curses, &["healing_spring"], 0, level);
        play_to_main1(&mut d, 1);
        d.players[0].lp - 8000
    };
    assert_eq!(gained(&[], 0), 200);
    assert_eq!(gained(&["no_recovery"], 0), 100);
    assert_eq!(gained(&["no_recovery", "no_recovery"], 0), 50);
    assert_eq!(gained(&["no_recovery"], 2), 0, "amplified: none");
    // The boss's are theirs.
    let (mut d, _, _) = cursed(&["no_recovery", "rain_of_mercy"], &[], 0);
    play_to_main1(&mut d, 2);
    assert_eq!(d.players[1].lp, 4500 + 400);
}

#[test]
fn reversed_might_swaps_original_atk_and_def() {
    let mut d = at_main(&["mirror_stats"], &[], 0);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1200, 1400));
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1200, "the boss's too");
    // Amplified: only the player's.
    let mut d = at_main(&["mirror_stats"], &[], 2);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400);
}

#[test]
fn fireproof_vest_shields_the_boss_from_effect_damage() {
    let burned = |curses: &[&str], level: u8| {
        let mut d = at_main(curses, &[], level);
        play(&mut d, HINOTAMA);
        8000 - d.players[1].lp
    };
    assert_eq!(burned(&[], 0), 500);
    assert_eq!(burned(&["fireproof_vest"], 0), 250);
    assert_eq!(burned(&["fireproof_vest", "fireproof_vest"], 0), 125);
    assert_eq!(burned(&["fireproof_vest"], 2), 0);
}

#[test]
fn the_jammers_charge_lp_to_activate() {
    // Spell Jammer: Raigeki costs 300, and can't be activated without it.
    let mut d = at_main(&["spell_jammer"], &[], 0);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].hand = vec![RAIGEKI];
    d.players[0].lp = 299;
    assert!(hand_activation(&d).is_none());
    d.players[0].lp = 8000;
    play(&mut d, RAIGEKI);
    assert_eq!(d.players[0].lp, 7700);
    assert!(d.players[1].monsters[0].is_none());
    // Amplified: 600; two copies: 600.
    let mut d = at_main(&["spell_jammer"], &[], 2);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[0].lp, 7400);
    let mut d = at_main(&["spell_jammer", "spell_jammer"], &[], 0);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[0].lp, 7400);

    // Trap Jammer: a Set Trap costs 300; Spells are free.
    let mut d = at_main(&["trap_jammer"], &[], 0);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[0].lp, 8000);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].spell_traps[0] = Some(FieldCard::new(JUST_DESSERTS, Position::FaceDownDefense, 0));
    let set_trap = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::SpellTrap))
    };
    d.players[0].lp = 299;
    assert!(set_trap(&d).is_none());
    d.players[0].lp = 8000;
    d.apply(set_trap(&d).unwrap()).unwrap();
    settle(&mut d);
    // (The boss already took Hinotama's 500.)
    assert_eq!((d.players[0].lp, d.players[1].lp), (7700, 8000 - 500 - 500));

    // Monster Jammer: Cannon Soldier's effect costs 300.
    let mut d = at_main(&["monster_jammer"], &[], 0);
    up(&mut d, 0, 0, CANNON_SOLDIER);
    let ignition = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Monster))
    };
    d.players[0].lp = 299;
    assert!(ignition(&d).is_none());
    d.players[0].lp = 8000;
    d.apply(ignition(&d).unwrap()).unwrap();
    settle(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7700, 7500));
}

#[test]
fn effect_reverser_turns_damage_and_healing_around() {
    // Hinotama heals the boss.
    let mut d = at_main(&["effect_reverser"], &[], 0);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[1].lp, 8500);
    // Healing Spring hurts the player.
    let (mut d, _, _) = cursed(&["effect_reverser"], &["healing_spring"], 0);
    play_to_main1(&mut d, 1);
    assert_eq!(d.players[0].lp, 8000 - 200);
    // Amplified: only what the player does to the boss.
    let mut d = at_main(&["effect_reverser"], &[], 2);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[1].lp, 8500);
    let (mut d, _, _) = cursed_at(&["effect_reverser"], &["healing_spring"], 0, 2);
    play_to_main1(&mut d, 1);
    assert_eq!(d.players[0].lp, 8200);
    // With Reversed Remedy the two cancel out.
    let mut d = at_main(&["effect_reverser"], &["reversed_remedy"], 0);
    play(&mut d, HINOTAMA);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn shield_breaker_stops_monster_sets() {
    let mut d = at_main(&["shield_breaker"], &[], 0);
    d.players[0].hand = vec![SILVER_FANG];
    let legal = d.legal_actions();
    assert!(legal.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(!legal.iter().any(|a| matches!(a, Action::SetMonster { .. })), "{legal:?}");
    // Amplified: no Defense Position summons. Scapegoat (a listed card)
    // can't be activated; Monster Reborn still summons in Attack Position.
    let mut d = at_main(&["shield_breaker"], &[], 2);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { .. })));
    d.players[0].hand = vec![SCAPEGOAT];
    assert!(hand_activation(&d).is_none());
    let mut plain = at_main(&["shield_breaker"], &[], 0);
    plain.players[0].hand = vec![SCAPEGOAT];
    assert!(hand_activation(&plain).is_some(), "base Shield Breaker allows it");
    d.players[0].graveyard = vec![CELTIC];
    d.players[0].hand = vec![83764718]; // Monster Reborn
    let a = hand_activation(&d).unwrap();
    d.apply(a).unwrap();
    settle(&mut d);
    let summoned: Vec<Position> = d.players[0].monsters.iter().flatten().map(|m| m.position).collect();
    assert_eq!(summoned, [Position::FaceUpAttack]);
}

#[test]
fn relic_mirror_gives_the_boss_copies_of_your_sigils() {
    let sigils = ["healing_spring", "eternal_flame", "rallying_banner", "ring_of_defense"];
    let (_, cfg, _) = cursed(&["relic_mirror"], &sigils, 0);
    let (_, plain, _) = cursed(&[], &sigils, 0);
    assert!(plain.sigils[1].is_empty() && plain.boosts[1].is_empty());
    let copied = cfg.sigils[1].len() + usize::from(!cfg.boosts[1].is_empty());
    assert_eq!(copied, 2, "2 of the 3 that act in a duel");
    assert_eq!(cfg.sigils[0], plain.sigils[0], "the player keeps theirs");
    // Amplified: up to 4 (here all 3).
    let (_, cfg, _) = cursed_at(&["relic_mirror"], &sigils, 0, 2);
    assert_eq!(cfg.sigils[1].len(), 2);
    assert!(!cfg.boosts[1].is_empty());
    // A copied hand size limit is the boss's.
    let (_, cfg, _) = cursed(&["relic_mirror"], &["starving_library"], 0);
    assert_eq!(cfg.hand_limit[1], Some(3));
    assert_eq!(cfg.sigils[1].len(), 1);
    // Nothing to copy, nothing copied.
    let (_, cfg, _) = cursed(&["relic_mirror"], &["ring_of_defense"], 0);
    assert!(cfg.sigils[1].is_empty() && cfg.boosts[1].is_empty());
}

#[test]
fn tribute_payment_asks_one_more_tribute() {
    let summons = |d: &Duel| -> Vec<usize> {
        d.legal_actions()
            .into_iter()
            .filter_map(|a| match a {
                Action::NormalSummon { tributes, .. } => Some(tributes.len()),
                _ => None,
            })
            .collect()
    };
    let mut d = at_main(&["tribute_payment"], &[], 0);
    d.players[0].hand = vec![BEWD];
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, SILVER_FANG);
    assert!(summons(&d).is_empty(), "2 aren't enough");
    up(&mut d, 0, 2, SILVER_FANG);
    assert!(!summons(&d).is_empty() && summons(&d).iter().all(|&n| n == 3), "{:?}", summons(&d));
    // A Level 4 needs none still.
    d.players[0].hand = vec![CELTIC];
    assert_eq!(summons(&d), [0]);
    // Double Coston still counts as 2: alone for Summoned Skull (1 + 1).
    let mut d = at_main(&["tribute_payment"], &[], 0);
    d.players[0].hand = vec![SUMMONED_SKULL];
    up(&mut d, 0, 0, DOUBLE_COSTON);
    let skull: Vec<Vec<usize>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { tributes, .. } => Some(tributes),
            _ => None,
        })
        .collect();
    assert_eq!(skull, [vec![0]]);
    // Amplified: no Tribute Summons.
    let mut d = at_main(&["tribute_payment"], &[], 2);
    d.players[0].hand = vec![BEWD, CELTIC];
    for z in 0..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    assert_eq!(summons(&d), [0]);
}

#[test]
fn ashen_droll_stops_adding_from_the_deck() {
    let mut d = at_main(&["ashen_droll"], &[], 0);
    d.players[0].deck.push(CELTIC);
    play(&mut d, ROTA);
    assert!(!d.players[0].hand.contains(&CELTIC));
    // Draws still work.
    let deck = d.players[0].deck.len();
    play(&mut d, POT_OF_GREED);
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].deck.len(), deck - 2);
    // Without it, the search works.
    let mut d = at_main(&[], &[], 0);
    d.players[0].deck.push(CELTIC);
    play(&mut d, ROTA);
    assert!(d.players[0].hand.contains(&CELTIC));
    // Amplified: no draws but the normal one.
    let mut d = at_main(&["ashen_droll"], &[], 2);
    play(&mut d, POT_OF_GREED);
    assert!(d.players[0].hand.is_empty());
    let mut d = at_main(&["ashen_droll"], &["starving_library"], 2);
    d.players[0].hand.clear();
    d.turn = 1;
    play_to_main1(&mut d, 3);
    assert_eq!(d.players[0].hand.len(), 1, "1 card, whatever adds to it");
}

#[test]
fn ojamagic_summons_tokens_that_hurt_when_they_go() {
    let (mut d, _, _) = cursed(&["ojamagic"], &[], 0);
    play_to_main1(&mut d, 1);
    let tokens = |d: &Duel| d.players[0].monsters.iter().flatten().filter(|m| m.card == OJAMA_TOKEN).count();
    assert_eq!(tokens(&d), 1);
    let m = d.players[0].monsters.iter().flatten().next().unwrap();
    assert_eq!(m.position, Position::FaceUpDefense);
    play_to_main1(&mut d, 2);
    assert_eq!(d.players[1].monsters.iter().flatten().count(), 0, "not in the boss's Standby Phase");
    play_to_main1(&mut d, 3);
    assert_eq!(tokens(&d), 2);
    // 500 each as they leave (not the Token's own 300).
    let lp = d.players[0].lp;
    play(&mut d, DARK_HOLE);
    assert_eq!(tokens(&d), 0);
    assert_eq!(d.players[0].lp, lp - 1000);
    // Two copies: 2 a Standby Phase.
    let (mut d, _, _) = cursed(&["ojamagic", "ojamagic"], &[], 0);
    play_to_main1(&mut d, 1);
    assert_eq!(tokens(&d), 2);

    // Amplified: 2 at the start, none after; 1000 each.
    let (mut d, _, _) = cursed_at(&["ojamagic"], &[], 0, 2);
    assert_eq!(tokens(&d), 2);
    play_to_main1(&mut d, 3);
    assert_eq!(tokens(&d), 2);
    let lp = d.players[0].lp;
    play(&mut d, DARK_HOLE);
    assert_eq!(d.players[0].lp, lp - 2000);
}
