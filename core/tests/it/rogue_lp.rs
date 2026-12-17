//! Rogue: Life Points carried through the run, healing after wins, and the
//! LP sigils (from ygo-rogue-duelist's relics).

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090;
const CELTIC: CardId = 91152256;
const FERAL_IMP: CardId = 41392891; // DARK fiend 1300/1400
const OOKAZI: CardId = 19523799; // 800 damage to the opponent
const SPARKS: CardId = 76103675; // 200 damage to the opponent
const DIAN_KETO: CardId = 84257639; // gain 1000
const PREMATURE_BURIAL: CardId = 70828912; // pay 800
const HYSTERIC_FAIRY: CardId = 21297224; // Tribute 2: gain 1000
const SANCTUARY: CardId = 56433456;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

// ------------------------------------------------------------------ run LP

/// A run between duels holding `sigils`, at `lp`, in `round`.
fn run_at(data: &RogueData, round: u32, lp: i32, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.round = round;
    run.lp = lp;
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run
}

fn ended_at(lp: i32) -> DuelStats {
    let mut st = DuelStats::default();
    st.my_lp = Some(lp);
    st
}

/// Win the run's current duel, ending at `lp` with `coins_held`; returns the
/// healing's coins.
fn win(run: &mut RogueRun, data: &RogueData, stats: &DuelStats, coins_held: u32) -> u32 {
    let boss = data.round(run.round).shadow;
    run.record_duel(true, stats, data);
    run.finish_duel(true, 0, &db(), data, &Affinity::none(data), 1);
    run.heal_after_win(data, boss, coins_held, stats)
}

#[test]
fn a_new_run_has_8000_lp_and_old_saves_load_with_8000() {
    let data = data();
    let run = RogueRun::new(&data, 1);
    assert_eq!(run.lp, 8000);
    let mut json = serde_json::to_value(&run).unwrap();
    json.as_object_mut().unwrap().remove("lp");
    let old: RogueRun = serde_json::from_value(json).unwrap();
    assert_eq!(old.lp, 8000);
}

#[test]
fn lp_carry_over_and_only_bosses_heal() {
    let data = data();
    // Round 1 is no Shadow Duel: the LP stay as the duel left them.
    let mut run = run_at(&data, 0, 8000, &[]);
    win(&mut run, &data, &ended_at(3000), 0);
    assert_eq!(run.lp, 3000);
    assert_eq!(run.last_heal, None);
    assert_eq!(run.duel_lp(&data), [3000, data.round(1).lp]);

    // Round 3 is: +2,000.
    let mut run = run_at(&data, 2, 8000, &[]);
    win(&mut run, &data, &ended_at(3000), 0);
    assert_eq!(run.lp, 5000);
    let heal = run.last_heal.clone().unwrap();
    assert_eq!((heal.before, heal.after), (3000, 5000));

    // Never past 8,000 ...
    let mut run = run_at(&data, 2, 8000, &[]);
    win(&mut run, &data, &ended_at(7000), 0);
    assert_eq!(run.lp, 8000);
    // ... but LP already above it are kept.
    let mut run = run_at(&data, 2, 8000, &[]);
    win(&mut run, &data, &ended_at(9500), 0);
    assert_eq!(run.lp, 9500);
}

#[test]
fn a_loss_ends_the_run_at_0_lp() {
    let data = data();
    let mut run = run_at(&data, 0, 8000, &[]);
    run.record_duel(false, &ended_at(0), &data);
    run.finish_duel(false, 0, &db(), &data, &Affinity::none(&data), 1);
    assert_eq!((run.lp, run.stage.clone()), (0, Stage::Lost));
}

#[test]
fn a_save_records_the_lp_and_heals() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    s.rogue = Some(run_at(&data, 0, 8000, &["jade_pendant"]));
    let st = ended_at(2500);
    s.record_rogue_result(true, &scorecard(true, false, &st), &st, &db, &data, 1);
    assert_eq!(s.rogue.as_ref().unwrap().lp, 3500);
}

#[test]
fn diamond_ankh_gains_2000_and_raises_the_limit() {
    let data = data();
    let mut run = run_at(&data, 2, 6000, &[]);
    run.add_sigil(&data, "diamond_ankh");
    assert_eq!(run.lp, 8000);
    assert_eq!(run.heal_cap(&data), 10000);
    win(&mut run, &data, &ended_at(9000), 0);
    assert_eq!(run.lp, 10000, "the boss's 2,000, up to 10,000");
}

#[test]
fn jade_pendant_and_silver_chalice_heal_after_each_win() {
    let data = data();
    let mut run = run_at(&data, 0, 8000, &["jade_pendant", "silver_chalice"]);
    let coins = win(&mut run, &data, &ended_at(3000), 0);
    assert_eq!((run.lp, coins), (4600, 0));
    // Past the limit, the Chalice pays 3 coins per 100 LP.
    let mut run = run_at(&data, 2, 8000, &["jade_pendant", "silver_chalice"]);
    let coins = win(&mut run, &data, &ended_at(7000), 0);
    // 7,000 + 2,000 + 1,000 + 600 = 10,600: 2,600 over.
    assert_eq!((run.lp, coins), (8000, 78));
    assert_eq!(run.last_heal.as_ref().unwrap().coins, 78);
}

#[test]
fn red_medicine_heals_by_the_coins_held() {
    let data = data();
    let mut run = run_at(&data, 0, 8000, &["red_medicine"]);
    win(&mut run, &data, &ended_at(2000), 55);
    assert_eq!(run.lp, 3000, "5 tens of coins: 1,000");
}

#[test]
fn ring_of_defense_refunds_lp_lost_to_your_own_cards() {
    let data = data();
    let mut run = run_at(&data, 0, 8000, &["ring_of_defense"]);
    let mut st = ended_at(4000);
    st.self_lp_lost = 1600;
    win(&mut run, &data, &st, 0);
    assert_eq!(run.lp, 5600);
}

#[test]
fn glass_shard_and_broken_seal_change_the_duels_lp() {
    let data = data();
    let run = run_at(&data, 3, 5000, &["glass_shard", "broken_seal"]);
    assert_eq!(run.duel_lp(&data), [2000, data.round(3).lp - 500]);
    // With the Chalice, healing past 2,000 becomes coins.
    let mut run = run_at(&data, 0, 8000, &["glass_shard", "silver_chalice"]);
    let coins = win(&mut run, &data, &ended_at(1500), 0);
    assert_eq!((run.lp, coins), (2000, 3));
}

#[test]
fn sigil_coin_lines() {
    let data = data();
    let mut st = ended_at(1500);
    st.lp_losses = 4;
    let run = run_at(&data, 0, 8000, &["phoenix_iou", "no_pain_no_gain"]);
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, base + 40 + 20);
    // Glass Shard triples everything.
    let run = run_at(&data, 0, 8000, &["glass_shard"]);
    let mut score = scorecard(true, false, &st);
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, base * 3);
    assert!(score.lines.iter().any(|l| l.section == Section::Sigils && l.label == "Glass Shard"));
    // Nothing for a loss; Phoenix IOU wants a win below 2,000.
    let mut score = scorecard(false, false, &st);
    run.sigil_coins(&data, false, &st, &mut score);
    assert_eq!(score.total, 0);
    let high = ended_at(2000);
    let run = run_at(&data, 0, 8000, &["phoenix_iou"]);
    let mut score = scorecard(true, false, &high);
    let base = score.total;
    run.sigil_coins(&data, true, &high, &mut score);
    assert_eq!(score.total, base);
}

#[test]
fn the_lp_sigils_read_as_theirs() {
    let data = data();
    let text = |id: &str| data.sigil(id).unwrap_or_else(|| panic!("{id}")).text();
    assert_eq!(text("jade_pendant"), "Heal 1,000 LP after each victory.");
    assert_eq!(text("diamond_ankh"), "Gain 2,000 LP now; healing cap becomes 10,000.");
    assert_eq!(text("broken_seal"), "Opponents start with 500 fewer LP.");
    assert_eq!(text("phoenix_feather"), "Once per duel, if your LP would reach 0 they become 1000 instead. Consumed as soon as it saves you.");
    for id in [
        "silver_chalice", "red_medicine", "phoenix_iou", "ring_of_defense", "no_pain_no_gain",
        "life_shield", "fire_extinguisher", "desert_sunlight", "quiet_library", "healing_echo", "sanctuary_hymn",
        "infernal_tithe", "this_life_is_mine",
    ] {
        assert!(!text(id).is_empty(), "{id}");
        assert!(data.obtainable(&[]).contains(&id.to_string()), "{id} is sold");
    }
}

// ------------------------------------------------------------------ duels

/// Player 0 in Main Phase 1 of turn 3, both at 8,000 LP, each side holding
/// its `sigils`, player 0 with `hand`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId]) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d);
    d.players[0].lp = 8000;
    d.players[1].lp = 8000;
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d
}

/// Pass, pick the first choice, until player 0 is free to act again.
fn settle(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.result.is_some() {
            return ev;
        }
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return ev;
        }
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Pick { .. }))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

fn play(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap();
    ev.extend(settle(d));
    ev
}

#[test]
fn life_shield_takes_400_off_effect_damage() {
    let mut d = duel([&[], &["life_shield"]], &[OOKAZI, SPARKS]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 7600);
    play(&mut d, SPARKS, vec![]);
    assert_eq!(d.players[1].lp, 7600, "200 is reduced to 0");
}

#[test]
fn fire_extinguisher_negates_the_first_burn_each_turn() {
    let mut d = duel([&[], &["fire_extinguisher"]], &[OOKAZI, SPARKS]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000);
    play(&mut d, SPARKS, vec![]);
    assert_eq!(d.players[1].lp, 7800, "only the first");
}

#[test]
fn phoenix_feather_saves_once() {
    let mut d = duel([&[], &["phoenix_feather"]], &[OOKAZI, OOKAZI]);
    d.players[1].lp = 500;
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 1000);
    assert!(d.result.is_none());
    assert!(d.players[1].survived);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 200);
    d.players[1].lp = 100;
    d.players[0].hand.push(OOKAZI);
    play(&mut d, OOKAZI, vec![]);
    assert!(d.result.is_some(), "not twice");
}

#[test]
fn a_used_phoenix_feather_leaves_the_run() {
    let data = data();
    let mut run = run_at(&data, 0, 8000, &["phoenix_feather", "jade_pendant"]);
    let mut st = ended_at(1000);
    st.phoenix_used = true;
    run.record_duel(true, &st, &data);
    assert_eq!(run.sigils, vec!["jade_pendant".to_string()]);
    assert_eq!(run.spent_sigils, vec!["Phoenix Feather".to_string()]);
}

#[test]
fn healing_echo_adds_200_to_other_gains() {
    let mut d = duel([&["healing_echo"], &[]], &[DIAN_KETO]);
    d.players[0].lp = 3000;
    play(&mut d, DIAN_KETO, vec![]);
    assert_eq!(d.players[0].lp, 4200, "1,000, then 200, not again for its own");
}

#[test]
fn this_life_is_mine_returns_the_first_lp_paid() {
    let mut d = duel([&["this_life_is_mine"], &[]], &[PREMATURE_BURIAL, PREMATURE_BURIAL]);
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG];
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[0].self_lp_lost, 800, "paid, for Ring of Defense");
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.players[0].lp, 7200, "once per duel");
}

#[test]
fn infernal_tithe_boosts_fiends_on_lp_paid() {
    let mut d = duel([&["infernal_tithe"], &[]], &[PREMATURE_BURIAL]);
    d.players[0].graveyard = vec![SILVER_FANG];
    d.players[0].monsters[0] = Some(FieldCard::new(FERAL_IMP, Position::FaceUpAttack, 0));
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1300 + 400);
}

#[test]
fn infernal_tithe_boosts_fiends_on_effect_damage() {
    let mut d = duel([&[], &["infernal_tithe"]], &[OOKAZI]);
    d.players[1].monsters[0] = Some(FieldCard::new(FERAL_IMP, Position::FaceUpAttack, 0));
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1300 + 400);
}

#[test]
fn sanctuary_hymn_burns_for_fairy_healing() {
    let mut d = duel([&["sanctuary_hymn"], &[]], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(HYSTERIC_FAIRY, Position::FaceUpAttack, 0));
    d.players[0].monsters[1] = Some(FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0));
    d.players[0].monsters[2] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    d.players[0].field_zone = Some(FieldCard::new(SANCTUARY, Position::FaceUpAttack, 0));
    d.players[0].lp = 4000;
    let act = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::monster(0, 0)))
        .expect("Hysteric Fairy can use its effect");
    d.apply(act).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 5000);
    assert_eq!(d.players[1].lp, 7000, "the 1,000 gained, as damage");
}

#[test]
fn quiet_library_heals_when_no_attack_was_declared() {
    let mut d = duel([&["quiet_library"], &[]], &[]);
    // To the opponent's turn, past player 0's End Phase.
    while d.turn == 3 {
        d.apply(Action::NextPhase).unwrap();
        settle(&mut d);
    }
    assert_eq!(d.players[0].lp, 8250);
}

#[test]
fn quiet_library_doesnt_heal_after_an_attack() {
    let mut d = duel([&["quiet_library"], &[]], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0));
    d.players[1].monsters = Default::default();
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
        settle(&mut d);
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    settle(&mut d);
    while d.turn == 3 {
        d.apply(Action::NextPhase).unwrap();
        settle(&mut d);
    }
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[1].lp, 8000 - 1200);
}
