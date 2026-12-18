//! Rogue: cursed sigils (ygo-rogue-duelist's shadow relics): the offer
//! after a won Shadow Duel, and what each does.

use std::sync::OnceLock;

use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// The data with every cursed sigil implemented (the offer rules don't
/// depend on which are).
fn all_implemented() -> RogueData {
    let mut data = data();
    for s in data.sigils.iter_mut().filter(|s| s.cursed) {
        s.implemented = true;
    }
    data
}

/// A Yami Yugi run before round `round`'s duel, with 40 Celtic Guardians and
/// 25 other cards in the trunk.
fn save_at(db: &CardDb, data: &RogueData, round: u32) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.choose_character(data, "yami_yugi", 0).unwrap();
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    run.round = round;
    run.bosses_beaten = (0..round).filter(|&r| data.round(r).shadow).count() as u32;
    s
}

fn win(s: &mut SaveData, db: &CardDb, data: &RogueData, seed: u64) {
    s.record_rogue_result(true, &Scorecard::default(), &DuelStats::default(), db, data, seed);
}

fn run(s: &SaveData) -> &RogueRun {
    s.rogue.as_ref().unwrap()
}

// ------------------------------------------------------------------ data

#[test]
fn all_56_are_in_the_data_with_a_boon_and_a_curse() {
    let data = data();
    let cursed: Vec<&SigilDef> = data.sigils.iter().filter(|s| s.cursed).collect();
    assert_eq!(cursed.len(), 56);
    // Upstream's order: Blood Crown first, Speed Duelist last.
    assert_eq!(cursed[1].id, "blood_crown");
    assert_eq!(cursed.last().unwrap().id, "speed_duelist");
    for s in &cursed {
        let (boon, curse) = s.parts().unwrap_or_else(|| panic!("{}: no boon and curse", s.id));
        assert!(!boon.is_empty() && !curse.is_empty(), "{}", s.id);
        assert_eq!(s.text(), format!("{boon} {curse}"));
        assert!(!s.text().contains("relic"), "{}: says relic", s.id);
    }
    let crown = data.sigil("blood_crown").unwrap();
    assert_eq!(crown.parts(), Some(("Monsters you control gain 500 ATK.", "Once per turn, at the start of your End Phase, take 300 damage.")));
    // Upstream's own split where the text doesn't split cleanly.
    let gate = data.sigil("narrow_gate").unwrap();
    assert_eq!(gate.parts().unwrap().1, "You also have only 3 of each. Field Zones are unaffected.");
}

#[test]
fn cursed_sigils_are_never_sold_or_offered_to_start() {
    let data = all_implemented();
    let sold = data.obtainable(&[]);
    for s in data.sigils.iter().filter(|s| s.cursed) {
        assert!(!sold.contains(&s.id), "{} is sold", s.id);
    }
    assert!(!sold.contains(&"glass_shard".to_string()), "Glass Shard is cursed now");
    for seed in 0..20 {
        if let Stage::ChooseSigil { offers } = RogueRun::new(&data, seed).stage {
            assert!(offers.iter().all(|o| !data.sigil(o).unwrap().cursed));
        }
    }
}

#[test]
fn unimplemented_sigils_are_never_offered() {
    let data = data();
    let left = data.cursed_obtainable(&[]);
    assert!(left.iter().all(|id| data.sigil(id).unwrap().implemented));
}

// ------------------------------------------------------------------ the offer

#[test]
fn a_won_shadow_duel_offers_three_and_holds_the_shop_back() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    assert!(data.round(2).shadow);
    win(&mut s, &db, &data, 7);
    let r = run(&s);
    let offer = r.cursed_offer.as_ref().expect("an offer after the Shadow Duel");
    assert_eq!(offer.options.len(), CURSED_CHOICES);
    assert_eq!(offer.rerolls_left, 1);
    let mut uniq = offer.options.clone();
    uniq.dedup();
    assert_eq!(uniq.len(), 3);
    for id in &offer.options {
        let def = data.sigil(id).unwrap();
        assert!(def.cursed && def.implemented, "{id}");
        assert!(!r.sigils.contains(id), "{id} is owned");
    }
    assert!(r.shop.is_none(), "the shop waits for the pick");
    assert!(s.shop_offer().is_none());
    assert!(s.reroll_boss(&db, &data, 1).is_err());
}

#[test]
fn no_offer_after_an_ordinary_duel_or_the_last_boss() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 1);
    win(&mut s, &db, &data, 7);
    assert!(run(&s).cursed_offer.is_none());
    assert!(run(&s).shop.is_some());
    // The last round is a Shadow Duel, but the run ends with it.
    let mut s = save_at(&db, &data, 8);
    win(&mut s, &db, &data, 7);
    assert_eq!(run(&s).stage, Stage::Won);
    assert!(run(&s).cursed_offer.is_none());
}

#[test]
fn no_offer_with_fewer_than_six_to_choose_from() {
    let db = db();
    let mut data = data();
    for (i, s) in data.sigils.iter_mut().filter(|s| s.cursed).enumerate() {
        s.implemented = i < 5;
    }
    let mut s = save_at(&db, &data, 2);
    win(&mut s, &db, &data, 7);
    assert!(run(&s).cursed_offer.is_none());
    assert!(run(&s).shop.is_some(), "the shop opens as usual");
}

#[test]
fn one_reroll_draws_three_others() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    win(&mut s, &db, &data, 7);
    let first = run(&s).cursed_offer.clone().unwrap().options;
    s.reroll_cursed(&db, &data, 11).unwrap();
    let offer = run(&s).cursed_offer.clone().unwrap();
    assert_eq!(offer.options.len(), 3);
    assert!(offer.options.iter().all(|o| !first.contains(o)), "{first:?} -> {:?}", offer.options);
    assert_eq!(offer.rerolls_left, 0);
    assert!(s.reroll_cursed(&db, &data, 12).is_err(), "only one reroll");
}

#[test]
fn taking_one_opens_the_shop() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    win(&mut s, &db, &data, 7);
    assert!(s.choose_cursed(&db, &data, "not_on_offer").is_err());
    let pick = run(&s).cursed_offer.as_ref().unwrap().options[1].clone();
    s.choose_cursed(&db, &data, &pick).unwrap();
    let r = run(&s);
    assert!(r.sigils.contains(&pick));
    assert!(r.cursed_offer.is_none());
    assert!(r.shop.is_some());
    assert!(s.choose_cursed(&db, &data, &pick).is_err(), "taken once");
}

#[test]
fn the_first_pick_cant_be_skipped() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    win(&mut s, &db, &data, 7);
    assert!(s.skip_cursed(&db, &data).is_err());
    assert!(run(&s).cursed_offer.is_some());
}

/// A run holding `sigils`, after its first Shadow Duel's win.
fn won_holding(db: &CardDb, data: &RogueData, sigils: &[&str]) -> SaveData {
    let mut s = save_at(db, data, 2);
    s.rogue.as_mut().unwrap().sigils.extend(sigils.iter().map(|x| x.to_string()));
    win(&mut s, db, data, 7);
    s
}

// Upstream: tools/test_relic_fusions.py / cursed_relics.create_offer,
// rerolls_left 1 + has(dice_jar).
#[test]
fn dice_jar_adds_a_cursed_reroll() {
    let db = db();
    let data = all_implemented();
    let mut s = won_holding(&db, &data, &["dice_jar"]);
    assert_eq!(run(&s).cursed_offer.as_ref().unwrap().rerolls_left, 2);
    s.reroll_cursed(&db, &data, 11).unwrap();
    s.reroll_cursed(&db, &data, 12).unwrap();
    assert!(s.reroll_cursed(&db, &data, 13).is_err());
}

// Upstream: tools/test_champion_trophy.py.
#[test]
fn champion_trophy_gives_an_optional_second_pick_from_the_rest() {
    let db = db();
    let data = all_implemented();
    let mut s = won_holding(&db, &data, &["champion_trophy"]);
    let options = run(&s).cursed_offer.clone().unwrap().options;
    assert!(s.skip_cursed(&db, &data).is_err(), "the first pick is a must");
    s.choose_cursed(&db, &data, &options[1]).unwrap();
    let offer = run(&s).cursed_offer.clone().expect("a second pick");
    assert_eq!(offer.picked, vec![options[1].clone()]);
    assert_eq!(offer.extra_picks, 1);
    assert_eq!(offer.options, vec![options[0].clone(), options[2].clone()]);
    assert!(run(&s).shop.is_none(), "no shop until the second pick is made or skipped");
    assert!(s.choose_cursed(&db, &data, &options[1]).is_err());
    s.choose_cursed(&db, &data, &options[2]).unwrap();
    let r = run(&s);
    assert!(r.cursed_offer.is_none() && r.shop.is_some());
    assert!(r.sigils.contains(&options[1]) && r.sigils.contains(&options[2]));
}

#[test]
fn champion_trophys_second_pick_can_be_skipped() {
    let db = db();
    let data = all_implemented();
    let mut s = won_holding(&db, &data, &["champion_trophy"]);
    let first = run(&s).cursed_offer.clone().unwrap().options[0].clone();
    s.choose_cursed(&db, &data, &first).unwrap();
    s.skip_cursed(&db, &data).unwrap();
    let r = run(&s);
    assert!(r.cursed_offer.is_none() && r.shop.is_some());
    assert_eq!(r.sigils.iter().filter(|x| data.sigil(x).unwrap().cursed).count(), 1);
}

// Upstream: a reroll left for the second pick draws a full fresh 3.
#[test]
fn champion_trophys_second_pick_rerolls_to_three() {
    let db = db();
    let data = all_implemented();
    let mut s = won_holding(&db, &data, &["champion_trophy"]);
    let first = run(&s).cursed_offer.clone().unwrap().options[0].clone();
    s.choose_cursed(&db, &data, &first).unwrap();
    let before = run(&s).cursed_offer.clone().unwrap().options;
    assert_eq!(before.len(), 2);
    s.reroll_cursed(&db, &data, 11).unwrap();
    let after = run(&s).cursed_offer.clone().unwrap();
    assert_eq!(after.options.len(), 3);
    assert!(after.options.iter().all(|o| !before.contains(o) && *o != first));
    assert_eq!(after.picked, vec![first.clone()]);
    s.choose_cursed(&db, &data, &after.options[1]).unwrap();
    assert!(run(&s).cursed_offer.is_none());
}

#[test]
fn champion_trophys_second_pick_drops_what_the_first_excludes() {
    let db = db();
    let data = all_implemented();
    let mut s = won_holding(&db, &data, &["champion_trophy"]);
    s.rogue.as_mut().unwrap().cursed_offer.as_mut().unwrap().options =
        vec!["blind_fortune".into(), "premature_triumph".into(), "blood_crown".into()];
    s.choose_cursed(&db, &data, "blind_fortune").unwrap();
    assert_eq!(run(&s).cursed_offer.as_ref().unwrap().options, vec!["blood_crown".to_string()]);
}

#[test]
fn champion_trophy_is_sold_in_the_shop() {
    let data = data();
    let t = data.sigil("champion_trophy").unwrap();
    assert!(!t.cursed && t.implemented);
    assert_eq!(t.price, 60);
    assert!(data.obtainable(&[]).contains(&t.id));
}

#[test]
fn an_old_save_without_the_offer_loads() {
    let db = db();
    let data = data();
    let s = save_at(&db, &data, 3);
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    let run = json["rogue"].as_object_mut().unwrap();
    run.remove("cursed_offer");
    run.remove("restock");
    let back: SaveData = serde_json::from_value(json).unwrap();
    assert!(back.rogue.unwrap().cursed_offer.is_none());
}

// ------------------------------------------------------------------ eligibility

fn run_with(data: &RogueData, bosses: u32, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.bosses_beaten = bosses;
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run
}

#[test]
fn pairs_exclude_each_other() {
    let data = all_implemented();
    let pool = CardPool { distinct: 40, copies: 80 };
    let none = run_with(&data, 1, &[]).cursed_choices(&data, pool);
    for id in ["blind_fortune", "premature_triumph", "zombies_bargain", "reversed_remedy"] {
        assert!(none.contains(&id.to_string()), "{id}");
    }
    let c = run_with(&data, 1, &["blind_fortune", "reversed_remedy"]).cursed_choices(&data, pool);
    assert!(!c.contains(&"premature_triumph".to_string()));
    assert!(!c.contains(&"zombies_bargain".to_string()));
    assert!(!c.contains(&"blind_fortune".to_string()), "owned");
}

#[test]
fn collectors_burden_and_singleton_pact_need_their_pool() {
    let data = all_implemented();
    let has = |run: &RogueRun, pool: CardPool, id: &str| run.cursed_choices(&data, pool).contains(&id.to_string());
    let big = CardPool { distinct: 40, copies: 80 };
    // Collector's Burden: from the 2nd boss on, with copies for the Deck
    // minimum (30 then) and 10 more.
    assert!(!has(&run_with(&data, 1, &[]), big, "collectors_burden"));
    assert!(has(&run_with(&data, 2, &[]), big, "collectors_burden"));
    assert!(!has(&run_with(&data, 2, &[]), CardPool { distinct: 40, copies: 49 }, "collectors_burden"));
    assert!(!has(&run_with(&data, 2, &["singleton_pact"]), big, "collectors_burden"));
    // Singleton Pact: 20 different cards, and never with Collector's Burden.
    assert!(has(&run_with(&data, 1, &[]), big, "singleton_pact"));
    assert!(!has(&run_with(&data, 1, &[]), CardPool { distinct: 19, copies: 80 }, "singleton_pact"));
    assert!(!has(&run_with(&data, 2, &["collectors_burden"]), big, "singleton_pact"));
}

// ------------------------------------------------------------------ weights

#[test]
fn rare_ones_weigh_half_and_a_last_fusion_piece_ten_times() {
    let db = db();
    let mut data = all_implemented();
    // A fusion of Cracked Sword and Warrior Blade (upstream's Masterwork
    // Blade needs both, and Steel Sword, not here yet).
    let mut fused = data.sigil("warrior_blade").unwrap().clone();
    fused.id = "test_masterwork".into();
    fused.aliases.clear();
    fused.fusion = vec!["cracked_sword".into(), "warrior_blade".into()];
    data.sigils.push(fused);
    let mut s = save_at(&db, &data, 3);
    let opts: Vec<String> = ["reversed_remedy", "berserkers_pact", "cracked_sword", "blood_crown"].map(String::from).to_vec();
    let w = |s: &SaveData| s.affinity(&db, &data).unwrap().offer_weights(&opts, &Default::default(), 1.0, false);
    let before = w(&s);
    assert_eq!(before["reversed_remedy"].base, 0.5 * before["blood_crown"].base);
    assert_eq!(before["berserkers_pact"].base, 0.5 * before["blood_crown"].base);
    s.rogue.as_mut().unwrap().sigils.push("warrior_blade".into());
    let after = w(&s);
    // ×10 for the last piece, ×2 for a piece of a started fusion.
    assert_eq!(after["cracked_sword"].base, before["cracked_sword"].base * LAST_PIECE_BOOST * FUSION_PIECE_BOOST);
}

// ------------------------------------------------------------------ duels

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const DMG: CardId = 38033121; // Dark Magician Girl: effect L6 2000/1700

/// Player 0 holding `sigils`, in Main Phase 1 of turn 3; Celtics for
/// player 1.
fn duel(sigils: &[&str]) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = sigils.iter().flat_map(|s| data.sigil(s).unwrap().boosts()).collect();
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d.turn = 3;
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(duel_core::state::FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn stats(d: &Duel, zone: usize) -> (i32, i32) {
    (d.atk(CardRef::monster(0, zone)), d.def(CardRef::monster(0, zone)))
}

#[test]
fn batch_1_is_implemented() {
    let data = data();
    for id in [
        "brittle_armor", "cracked_sword", "ashen_nursery", "giants_oath", "commoners_chain", "solitary_tyrant",
        "nocturnal_guard", "golden_grave", "warriors_vow", "reckless_spear",
    ] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

#[test]
fn brittle_armor_and_cracked_sword_trade_atk_and_def() {
    let mut d = duel(&["brittle_armor"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0), (1100, 2100));
    let mut d = duel(&["cracked_sword"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0), (1700, 200));
}

#[test]
fn ashen_nursery_and_giants_oath_go_by_level() {
    let mut d = duel(&["ashen_nursery"]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 0, 2, BEWD);
    assert_eq!(stats(&d, 0).0, 1900);
    assert_eq!(stats(&d, 1).0, 1400, "Level 4: neither");
    assert_eq!(stats(&d, 2).0, 2300);
    let mut d = duel(&["giants_oath"]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 0, 2, BEWD);
    assert_eq!(stats(&d, 0).0, 900);
    assert_eq!(stats(&d, 1).0, 1100);
    assert_eq!(stats(&d, 2).0, 3800);
}

#[test]
fn commoners_chain_lifts_normals_and_drops_effect_monsters() {
    let mut d = duel(&["commoners_chain"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, DMG);
    assert_eq!(stats(&d, 0), (1700, 1500));
    assert_eq!(stats(&d, 1), (1800, 1500));
    // The opponent's aren't touched.
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400);
}

#[test]
fn solitary_tyrant_wants_one_monster() {
    let mut d = duel(&["solitary_tyrant"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0).0, 2000);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(stats(&d, 0).0, 1000);
    assert_eq!(stats(&d, 1).0, 1000);
}

#[test]
fn nocturnal_guard_turns_with_the_turn() {
    let mut d = duel(&["nocturnal_guard"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(d.turn_player, 0);
    assert_eq!(stats(&d, 0), (1100, 1200));
    d.turn_player = 1;
    assert_eq!(stats(&d, 0), (1400, 1800));
}

#[test]
fn golden_grave_pays_for_the_gy_and_costs_def() {
    let data = data();
    let mut d = duel(&["golden_grave"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0), (1400, 800));
    // 6 coins a monster in the GY after a win; Glass Shard triples them.
    let mut run = RogueRun::new(&data, 1);
    run.sigils = vec!["golden_grave".into()];
    let mut st = DuelStats::default();
    st.grave_monsters = 5;
    let mut score = Scorecard::default();
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, 30);
    assert!(score.lines.iter().any(|l| l.label == "Golden Grave" && l.coins == 30));
    run.sigils.push("glass_shard".into());
    let mut score = Scorecard::default();
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, 90);
}

#[test]
fn warriors_vow_keeps_attackers_attacking() {
    let mut d = duel(&["warriors_vow"]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0).0, 1600);
    let moves = d.legal_actions();
    assert!(!moves.contains(&Action::ChangePosition { zone: 0 }), "Attack to Defense is barred");
    // From Defense to Attack is allowed.
    d.players[0].monsters[1] = Some(duel_core::state::FieldCard::new(CELTIC, Position::FaceUpDefense, 0));
    assert!(d.legal_actions().contains(&Action::ChangePosition { zone: 1 }));
}

#[test]
fn reckless_spear_attacks_directly_for_less() {
    let mut d = duel(&["reckless_spear"]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0).0, 2300);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    let moves = d.legal_actions();
    assert!(moves.contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }), "{moves:?}");
    assert!(moves.contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
}

// ------------------------------------------------------------------ batch 2: phase triggers

/// Play on (passing, picking the first choice) until nothing is pending.
fn settle(d: &mut Duel) {
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.prompt().kind == duel_core::engine::PromptKind::Idle && legal.contains(&Action::NextPhase) {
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

/// On to `player`'s `phase` (the next time it comes), settled.
fn to_phase(d: &mut Duel, player: PlayerId, phase: Phase) {
    settle(d);
    for _ in 0..40 {
        d.apply(Action::NextPhase).unwrap();
        settle(d);
        if d.turn_player == player && d.phase == phase {
            return;
        }
    }
    panic!("never reached {phase:?}");
}

/// A duel of the run's sigils (as the game starts one), at Main Phase 1 of
/// turn 3.
fn run_duel(run: &RogueRun, data: &RogueData) -> Duel {
    run_duel_seeded(run, data, 0)
}

fn run_duel_seeded(run: &RogueRun, data: &RogueData, seed: u64) -> Duel {
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = run.duel_sigils(data);
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = run.boosts(data);
    let cfg = DuelConfig { seed, first_player: 0, sigils: cards, boosts, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d);
    d.turn = 3;
    d.players[0].lp = 8000;
    d.players[1].lp = 8000;
    d
}

fn holding(data: &RogueData, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run
}

#[test]
fn batch_2_is_implemented() {
    let data = data();
    for id in ["blood_crown", "hollow_chalice", "scorched_clock", "ominous_clock", "poison_of_the_old_man", "sands_of_time"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

#[test]
fn blood_crown_costs_300_at_your_end_phase() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["blood_crown"]), &data);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0).0, 1900);
    to_phase(&mut d, 1, Phase::Main1);
    assert_eq!(d.players[0].lp, 7700);
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].lp, 7700, "not at the opponent's End Phase");
}

#[test]
fn scorched_clock_burns_both_ways() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["scorched_clock"]), &data);
    to_phase(&mut d, 1, Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7700, 8000));
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7700, 7600));
}

#[test]
fn hollow_chalice_heals_and_makes_damage_hurt_more() {
    let data = data();
    // 600 at your Standby Phase.
    let mut d = run_duel(&holding(&data, &["hollow_chalice"]), &data);
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].lp, 8600);
    // Battle damage x1.5: Celtic (1400) into Blue-Eyes (3000) is 2400.
    let mut d = run_duel(&holding(&data, &["hollow_chalice"]), &data);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 2400);
    // Effect damage too: Scorched Clock's 300 is 450.
    let mut d = run_duel(&holding(&data, &["hollow_chalice", "scorched_clock"]), &data);
    to_phase(&mut d, 1, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000 - 450);
}

#[test]
fn ominous_clock_counts_down_over_the_run() {
    let data = data();
    // Turn 4 (the opponent's): 600 less 100 for every 10 turns.
    let at = |clock: u32| {
        let mut run = holding(&data, &["ominous_clock"]);
        run.clock_turns = clock;
        let mut d = run_duel(&run, &data);
        to_phase(&mut d, 1, Phase::Main1);
        d.players[1].lp
    };
    assert_eq!(at(0), 7400);
    assert_eq!(at(15), 7500, "19 turns: 500");
    assert_eq!(at(56), 8000, "60 turns: 0");
    assert_eq!(at(76), 8200, "80 turns: it heals 200");
    // The run counts the turns of each duel it is owned in.
    let mut run = holding(&data, &["ominous_clock"]);
    let mut st = DuelStats::default();
    st.turn = 7;
    run.record_duel(true, &st, &data);
    run.record_duel(true, &st, &data);
    assert_eq!(run.clock_turns, 14);
    let mut other = holding(&data, &[]);
    other.record_duel(true, &st, &data);
    assert_eq!(other.clock_turns, 0);
}

#[test]
fn poison_of_the_old_man_tosses_for_500() {
    let data = data();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let mut d = run_duel_seeded(&holding(&data, &["poison_of_the_old_man"]), &data, seed);
        to_phase(&mut d, 1, Phase::Main1);
        let lp = d.players[0].lp;
        assert!(lp == 8500 || lp == 7500, "{lp}");
        seen.insert(lp);
    }
    assert_eq!(seen.len(), 2, "both faces come up");
}

#[test]
fn sands_of_time_mills_two_at_each_end_phase() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["sands_of_time"]), &data);
    let mine = d.players[0].deck.len();
    to_phase(&mut d, 1, Phase::Draw);
    assert_eq!(d.players[0].deck.len(), mine - 2, "yours at your End Phase");
    assert_eq!(d.players[0].graveyard.len(), 2);
    let theirs_now = d.players[1].deck.len();
    to_phase(&mut d, 0, Phase::Draw);
    assert_eq!(d.players[1].deck.len(), theirs_now - 2, "theirs at theirs");
}

// ------------------------------------------------------------------ batch 3: LP and coins

#[test]
fn batch_3_is_implemented() {
    let data = data();
    for id in ["loaded_purse", "wounded_merchant", "glass_treasury", "speed_duelist", "blind_fortune", "premature_triumph", "zombies_bargain"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

/// The coins `run`'s sigils make of a won duel worth `base`.
fn coins(run: &RogueRun, data: &RogueData, base: u32, st: &DuelStats) -> u32 {
    let mut score = Scorecard::default();
    score.total = base;
    run.sigil_coins(data, true, st, &mut score);
    score.total
}

#[test]
fn loaded_purse_and_blind_fortune_pay_after_a_win() {
    let data = data();
    let st = DuelStats::default();
    assert_eq!(coins(&holding(&data, &["loaded_purse"]), &data, 100, &st), 160);
    assert_eq!(coins(&holding(&data, &["blind_fortune"]), &data, 100, &st), 120);
    // Loaded Purse: the opponent has 4,000 more LP.
    let mut run = holding(&data, &["loaded_purse"]);
    run.round = 1;
    let plain = holding(&data, &[]);
    let mut plain = plain;
    plain.round = 1;
    assert_eq!(run.duel_lp(&data)[1], plain.duel_lp(&data)[1] + 4000);
}

#[test]
fn glass_shard_then_treasury_then_speed() {
    let data = data();
    let mut st = DuelStats::default();
    st.turn = 10;
    // x3, then +25% (rounded down).
    assert_eq!(coins(&holding(&data, &["glass_shard", "glass_treasury"]), &data, 101, &st), 303 + 75);
    // Speed Duelist: x2 by turn 8, half after turn 12, a turn later going
    // second.
    let run = holding(&data, &["speed_duelist"]);
    st.turn = 8;
    assert_eq!(coins(&run, &data, 101, &st), 202);
    st.turn = 9;
    assert_eq!(coins(&run, &data, 101, &st), 101);
    st.went_second = true;
    assert_eq!(coins(&run, &data, 101, &st), 202);
    st.turn = 13;
    assert_eq!(coins(&run, &data, 101, &st), 101);
    st.turn = 14;
    assert_eq!(coins(&run, &data, 101, &st), 50);
    // All three: 101 x3 = 303, +75 = 378, x2 = 756.
    st.turn = 4;
    assert_eq!(coins(&holding(&data, &["glass_shard", "glass_treasury", "speed_duelist"]), &data, 101, &st), 756);
}

#[test]
fn glass_treasury_and_zombies_bargain_stop_healing_between_duels() {
    let data = data();
    for id in ["glass_treasury", "zombies_bargain"] {
        let mut run = holding(&data, &[id, "jade_pendant"]);
        run.lp = 3000;
        let st = DuelStats::default();
        run.heal_after_win(&data, true, 0, &st);
        assert_eq!(run.lp, 3000, "{id}");
        assert!(run.last_heal.is_none());
    }
    let mut run = holding(&data, &["jade_pendant"]);
    run.lp = 3000;
    run.heal_after_win(&data, true, 0, &DuelStats::default());
    assert!(run.lp > 3000);
}

#[test]
fn zombies_bargain_stops_lp_gain_in_the_duel() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["zombies_bargain", "healing_spring"]), &data);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0).0, 2200);
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "Healing Spring heals nothing");
    let mut d = run_duel(&holding(&data, &["healing_spring"]), &data);
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].lp, 8200);
}

#[test]
fn wounded_merchant_halves_prices_and_costs_1000_lp() {
    let data = data();
    let mut run = holding(&data, &["wounded_merchant"]);
    assert_eq!(run.price(&data, PriceKind::Sigil, 50), 25);
    assert_eq!(run.price(&data, PriceKind::Card, 5), 2, "2.5 rounds to even");
    assert_eq!(run.price(&data, PriceKind::Card, 15), 8, "7.5 rounds to even");
    assert_eq!(run.price(&data, PriceKind::Pack, 30), 15);
    assert_eq!(run.price(&data, PriceKind::Card, 1), 1, "at least 1");
    run.lp = 5000;
    assert_eq!(run.duel_lp(&data)[0], 4000);
    run.lp = 600;
    assert_eq!(run.duel_lp(&data)[0], 1);
    // With Glass Shard: its 2,000, less 1,000.
    run.sigils.push("glass_shard".into());
    assert_eq!(run.duel_lp(&data)[0], 1000);
    assert_eq!(holding(&data, &[]).price(&data, PriceKind::Sigil, 50), 50);
}

#[test]
fn the_buys_charge_the_run_price() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 1);
    win(&mut s, &db, &data, 3);
    s.rogue.as_mut().unwrap().sigils.push("wounded_merchant".into());
    s.coins = 1000;
    let (_, rarity, _) = s.shop_offer().unwrap().cards[0];
    let want = s.rogue.as_ref().unwrap().price(&data, PriceKind::Card, card_price(rarity));
    s.buy_offer_card(&db, &data, 0).unwrap();
    assert_eq!(s.coins, 1000 - want);
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    // Half of 35, rounded half to even.
    assert_eq!(s.coins, 1000 - want - 18);
}

#[test]
fn premature_triumph_and_blind_fortune_set_the_turn_order() {
    let data = data();
    for (id, first, hand) in [("premature_triumph", 0, 4), ("blind_fortune", 1, 5)] {
        let run = holding(&data, &[id]);
        for coin in [0, 1] {
            let mut cfg = DuelConfig { first_player: coin, ..Default::default() };
            run.apply_sigil_rules(&data, 0, &mut cfg);
            assert_eq!(cfg.first_player, first, "{id}");
            assert_eq!(cfg.opening_hand[0].unwrap_or(5), hand, "{id}");
            assert_eq!(cfg.opening_hand[1], None);
        }
    }
    // On top of a curse's smaller hand.
    let run = holding(&data, &["premature_triumph"]);
    let mut cfg = DuelConfig { opening_hand: [Some(3), None], ..Default::default() };
    run.apply_sigil_rules(&data, 0, &mut cfg);
    assert_eq!(cfg.opening_hand[0], Some(2));
}

// ------------------------------------------------------------------ batch 4: shop and deck

#[test]
fn batch_4_is_implemented() {
    let data = data();
    for id in ["rusted_compass", "cursed_refund", "black_market_seal", "cursed_restock", "blood_toll", "collectors_burden", "singleton_pact"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

/// A save in the shop after round 2's win, holding `sigils`, with `coins`.
fn in_shop_with(db: &CardDb, data: &RogueData, sigils: &[&str], coins: u32) -> SaveData {
    let mut s = save_at(db, data, 1);
    s.rogue.as_mut().unwrap().sigils.extend(sigils.iter().map(|x| x.to_string()));
    win(&mut s, db, data, 3);
    assert!(s.shop_offer().is_some());
    s.coins = coins;
    s
}

#[test]
fn price_sigils_stack_as_upstream() {
    let data = data();
    let run = holding(&data, &["rusted_compass"]);
    // 50 x 1.15 is 57.4999... in floating point, as in upstream's Python.
    assert_eq!(run.price(&data, PriceKind::Sigil, 50), 57);
    assert_eq!(run.price(&data, PriceKind::Pack, 30), 34);
    assert_eq!(run.price(&data, PriceKind::Card, 40), 46);
    let run = holding(&data, &["cursed_refund"]);
    assert_eq!(run.price(&data, PriceKind::Card, 15), 22, "22.5: 22");
    assert_eq!(run.price(&data, PriceKind::Pack, 30), 30);
    let run = holding(&data, &["black_market_seal"]);
    assert_eq!(run.price(&data, PriceKind::Card, 25), 15);
    assert_eq!(run.price(&data, PriceKind::Pack, 30), 42);
    assert_eq!(run.price(&data, PriceKind::Sigil, 50), 50);
}

#[test]
fn rusted_compass_adds_two_shop_sigils() {
    let db = db();
    let data = all_implemented();
    let s = in_shop_with(&db, &data, &[], 0);
    let plain = s.shop_offer().unwrap().sigils.len();
    let s = in_shop_with(&db, &data, &["rusted_compass"], 0);
    assert_eq!(s.shop_offer().unwrap().sigils.len(), plain + 2);
}

#[test]
fn cursed_refund_pays_back_20_on_a_pack() {
    let db = db();
    let data = data();
    let mut s = in_shop_with(&db, &data, &["cursed_refund"], 100);
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.coins, 100 - 35 + 20);
}

#[test]
fn cursed_restock_gives_two_free_rerolls_and_one_buy_a_stock() {
    let db = db();
    let data = data();
    let mut s = in_shop_with(&db, &data, &["cursed_restock"], 500);
    let run = s.rogue.as_ref().unwrap();
    assert_eq!((run.free_rerolls(), run.reroll_cost(&data).unwrap()), (2, 0));
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.buy_offer_pack(&db, &data, 1, 1).unwrap_err(), ShopError::StockSpent);
    assert_eq!(s.buy_offer_card(&db, &data, 0).unwrap_err(), ShopError::StockSpent);
    let coins = s.coins;
    assert_eq!(s.reroll_shop(&db, &data, 5).unwrap(), 0);
    assert_eq!(s.coins, coins, "free");
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.reroll_shop(&db, &data, 6).unwrap(), 0);
    // The free ones used, rerolls cost as usual, from the first price.
    let run = s.rogue.as_ref().unwrap();
    assert_eq!((run.free_rerolls(), run.reroll_cost(&data).unwrap()), (0, 10));
    let coins = s.coins;
    assert_eq!(s.reroll_shop(&db, &data, 7).unwrap(), 10);
    assert_eq!(s.coins, coins - 10);
}

#[test]
fn blood_toll_pays_in_lp() {
    let db = db();
    let data = data();
    let mut s = in_shop_with(&db, &data, &["blood_toll"], 0);
    s.rogue.as_mut().unwrap().lp = 1000;
    assert!(s.can_pay(30));
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!((s.coins, s.rogue.as_ref().unwrap().lp), (0, 650));
    // At least 1 LP must be left.
    s.rogue.as_mut().unwrap().lp = 350;
    assert!(!s.can_pay(35));
    assert!(matches!(s.buy_offer_pack(&db, &data, 1, 1), Err(ShopError::NotEnoughLp { have: 350, need: 350 })));
    s.rogue.as_mut().unwrap().lp = 351;
    s.buy_offer_pack(&db, &data, 1, 1).unwrap();
    assert_eq!(s.rogue.as_ref().unwrap().lp, 1);
    // With Cursed Refund, the refund comes off the price.
    let mut s = in_shop_with(&db, &data, &["blood_toll", "cursed_refund"], 0);
    s.rogue.as_mut().unwrap().lp = 1000;
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    // 35 less 20: 150 LP.
    assert_eq!((s.coins, s.rogue.as_ref().unwrap().lp), (0, 850));
}

#[test]
fn collectors_burden_takes_two_cards_and_raises_the_minimum() {
    let db = db();
    let data = data();
    let mut s = save_at(&db, &data, 3);
    s.rogue.as_mut().unwrap().bosses_beaten = 1;
    s.rogue.as_mut().unwrap().sigils.push("collectors_burden".into());
    assert_eq!(s.deck_min(), 30 + 10);
    let trunk: u32 = s.trunk.values().sum();
    let foe: Vec<CardId> = opponent_deck(&db, s.rogue.as_ref().unwrap().foe(&data).1);
    win(&mut s, &db, &data, 3);
    let loot = s.rogue.as_ref().unwrap().loot.clone();
    assert_eq!(loot.len(), 2);
    assert!(loot.iter().all(|c| foe.contains(c)));
    // Besides the spoils.
    let spoils = s.rogue.as_ref().unwrap().spoils.as_ref().map_or(0, |x| x.cards.len()) as u32;
    assert_eq!(s.trunk.values().sum::<u32>(), trunk + 2 + spoils);
}

#[test]
fn singleton_pact_keeps_one_copy_and_a_minimum_of_20() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    win(&mut s, &db, &data, 7);
    // Take Singleton Pact from the offer (put there for the test).
    s.rogue.as_mut().unwrap().cursed_offer.as_mut().unwrap().options[0] = "singleton_pact".into();
    s.rogue.as_mut().unwrap().bosses_beaten = 2;
    let dup = CELTIC;
    s.deck = vec![CELTIC, CELTIC, CELTIC, SILVER_FANG, BEWD];
    s.trunk.insert(CELTIC, 1);
    let distinct: std::collections::BTreeSet<CardId> = s.deck.iter().copied().collect();
    let size = s.deck.len() + s.extra.len();
    s.choose_cursed(&db, &data, "singleton_pact").unwrap();
    assert_eq!(s.deck_min(), 20);
    assert_eq!(s.copy_limit(), Some(1));
    assert_eq!(s.deck.len(), distinct.len());
    assert_eq!(size - s.deck.len() - s.extra.len(), 2, "the 2 copies went to the trunk");
    assert_eq!(s.in_deck(dup), 1);
    assert_eq!(s.in_trunk(dup), 3);
    assert_eq!(s.can_add(&db, dup), Err(DeckError::TooManyCopies));
}

// ------------------------------------------------------------------ batch 5: hand and draw

#[test]
fn batch_5_is_implemented() {
    let data = data();
    for id in ["starving_library", "empty_hand_pact", "crowded_crypt", "set_it_up", "mulligans_offer"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

/// The config the game builds for the run's duel (sigils, boosts and
/// the run's rules), with `hand_limit` set first as a curse would.
fn run_cfg(run: &RogueRun, data: &RogueData, first: PlayerId, hand_limit: Option<usize>) -> DuelConfig {
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = run.duel_sigils(data);
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = run.boosts(data);
    let mut cfg = DuelConfig { seed: 0, first_player: first, sigils: cards, boosts, ..Default::default() };
    cfg.hand_limit[0] = hand_limit;
    run.apply_sigil_rules(data, 0, &mut cfg);
    cfg
}

#[test]
fn the_hand_limit_is_one_formula() {
    let data = data();
    let limit = |s: &[&str], curse: Option<usize>| run_cfg(&holding(&data, s), &data, 0, curse).hand_limit[0];
    assert_eq!(limit(&[], None), None);
    assert_eq!(limit(&["starving_library"], None), Some(3));
    assert_eq!(limit(&["empty_hand_pact"], None), Some(4));
    assert_eq!(limit(&["crowded_crypt"], None), Some(2));
    assert_eq!(limit(&["empty_hand_pact", "crowded_crypt"], None), Some(0));
    assert_eq!(limit(&["starving_library", "empty_hand_pact"], None), Some(1));
    // Hand Limiter (6 - 2) cuts 2 from the sigils' limit.
    assert_eq!(limit(&["starving_library"], Some(4)), Some(1));
}

#[test]
fn starving_library_draws_two() {
    let data = data();
    let cfg = run_cfg(&holding(&data, &["starving_library"]), &data, 1, None);
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    assert_eq!(d.players[0].hand.len(), 5);
    to_phase(&mut d, 0, Phase::Standby);
    assert_eq!(d.players[0].hand.len(), 7);
}

#[test]
fn empty_hand_pact_lifts_an_empty_hand() {
    let mut d = duel(&["empty_hand_pact"]);
    up(&mut d, 0, 0, SILVER_FANG);
    assert!(!d.players[0].hand.is_empty());
    assert_eq!(stats(&d, 0).0, 1200);
    d.players[0].hand.clear();
    assert_eq!(stats(&d, 0).0, 2200);
}

#[test]
fn crowded_crypt_counts_the_gy_to_750() {
    let mut d = duel(&["crowded_crypt"]);
    up(&mut d, 0, 0, SILVER_FANG);
    d.players[0].graveyard = vec![CELTIC; 3];
    assert_eq!(stats(&d, 0).0, 1200 + 225);
    d.players[0].graveyard = vec![CELTIC; 12];
    assert_eq!(stats(&d, 0).0, 1200 + 750);
}

#[test]
fn set_it_up_waits_for_its_card_then_opens_with_it() {
    let db = db();
    let data = all_implemented();
    let mut s = save_at(&db, &data, 2);
    s.deck = vec![CELTIC, SILVER_FANG, BEWD];
    win(&mut s, &db, &data, 7);
    s.rogue.as_mut().unwrap().cursed_offer.as_mut().unwrap().options[0] = "set_it_up".into();
    s.choose_cursed(&db, &data, "set_it_up").unwrap();
    assert!(run(&s).choice_pending());
    assert!(s.shop_offer().is_none(), "the shop waits for the card");
    assert!(s.choose_set_it_up(&db, &data, DMG).is_err(), "not in the deck");
    s.choose_set_it_up(&db, &data, BEWD).unwrap();
    assert!(!run(&s).choice_pending());
    assert!(s.shop_offer().is_some());

    // The duel: the card first, then 2 drawn.
    let cfg = run_cfg(run(&s), &data, 0, None);
    assert_eq!((cfg.opening_hand[0], cfg.in_hand[0].clone()), (Some(2), vec![BEWD]));
    let mut deck = vec![SILVER_FANG; 39];
    deck.push(BEWD);
    deck.rotate_left(20);
    let (d, _) = Duel::new(db.clone(), [deck, vec![CELTIC; 40]], cfg.clone()).unwrap();
    assert_eq!(d.players[0].hand.len(), 3);
    assert!(d.players[0].hand.contains(&BEWD));
    assert_eq!(d.players[0].deck.len(), 37);
    // Not in the Deck: nothing happens.
    let (d, _) = Duel::new(db, [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn mulligans_offer_redraws_on_your_first_standby_only() {
    let data = data();
    let cfg = run_cfg(&holding(&data, &["mulligans_offer"]), &data, 0, None);
    let mut deck = vec![SILVER_FANG; 20];
    deck.extend([CELTIC; 20]);
    let (mut d, _) = Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap();
    let hand = d.players[0].hand.clone();
    // To the Standby Phase: the pick (settle takes every card it is offered).
    let mut drawn = 0;
    while d.phase != Phase::Main1 {
        let legal = d.legal_actions();
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Pick { .. }))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or(Action::NextPhase);
        for e in d.apply(a).unwrap() {
            if matches!(e, Event::Draw { player: 0, .. }) {
                drawn += 1;
            }
        }
    }
    assert_eq!(drawn, 5, "all 5 went back and 5 were drawn");
    assert_eq!(d.players[0].hand.len(), 5);
    assert_eq!(d.players[0].deck.len(), 35);
    let _ = hand;
    // Not again on turn 3.
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 6, "only the normal draw (5 + 1, none played)");
}

// ------------------------------------------------------------------ batch 6: damage rules

#[test]
fn batch_6_is_implemented() {
    let data = data();
    for id in ["duelists_wager", "defense_proficiency", "scorching_strikes", "reversed_remedy", "vampiric_contact", "anime_rule_2", "heartstrings"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

/// A run duel holding `sigils`: player 0's `mine` in zone 0 attacks
/// player 1's `theirs` in zone 0 (`others` also on player 0's field);
/// both players' LP after.
fn clash(sigils: &[&str], mine: CardId, theirs: CardId, others: &[CardId]) -> (Duel, [i32; 2]) {
    let data = data();
    let mut d = run_duel(&holding(&data, sigils), &data);
    up(&mut d, 0, 0, mine);
    for (i, &o) in others.iter().enumerate() {
        up(&mut d, 0, i + 1, o);
    }
    up(&mut d, 1, 0, theirs);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    let lp = [d.players[0].lp, d.players[1].lp];
    (d, lp)
}

#[test]
fn duelists_wager_raises_battle_damage_both_ways() {
    assert_eq!(clash(&["duelists_wager"], BEWD, CELTIC, &[]).1, [8000, 8000 - 2400]);
    assert_eq!(clash(&["duelists_wager"], CELTIC, BEWD, &[]).1, [8000 - 2400, 8000]);
}

#[test]
fn defense_proficiency_halves_damage() {
    assert_eq!(clash(&["defense_proficiency"], BEWD, CELTIC, &[]).1, [8000, 8000 - 800]);
    assert_eq!(clash(&["defense_proficiency"], CELTIC, BEWD, &[]).1, [8000 - 800, 8000]);
    // With Wager and Chalice: 1600 x 1.5 x 0.5 x 1.5 = 1800, rounded once.
    assert_eq!(clash(&["defense_proficiency", "duelists_wager", "hollow_chalice"], CELTIC, BEWD, &[]).1[0], 8000 - 1800);
    // Effect damage you take: Scorched Clock's 300 is 150.
    let data = data();
    let mut d = run_duel(&holding(&data, &["defense_proficiency", "scorched_clock"]), &data);
    to_phase(&mut d, 1, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000 - 150);
}

#[test]
fn scorching_strikes_burns_half_and_ignores_the_rest() {
    assert_eq!(clash(&["scorching_strikes"], BEWD, CELTIC, &[]).1, [8000, 8000 - 800]);
    // Wager doesn't raise it; Reversed Remedy doesn't turn it into LP.
    assert_eq!(clash(&["scorching_strikes", "duelists_wager"], BEWD, CELTIC, &[]).1, [8000, 8000 - 800]);
    assert_eq!(clash(&["scorching_strikes", "reversed_remedy"], BEWD, CELTIC, &[]).1, [8000, 8000 - 800]);
    // Your own battle damage is still battle damage.
    assert_eq!(clash(&["scorching_strikes"], CELTIC, BEWD, &[]).1, [8000 - 1600, 8000]);
}

#[test]
fn reversed_remedy_swaps_damage_and_healing() {
    let data = data();
    // Scorched Clock's 300 to you at your End Phase: LP instead.
    let mut d = run_duel(&holding(&data, &["reversed_remedy", "scorched_clock"]), &data);
    to_phase(&mut d, 1, Phase::Standby);
    assert_eq!(d.players[0].lp, 8300);
    // Hollow Chalice's 600 at your Standby Phase: damage instead.
    let mut d = run_duel(&holding(&data, &["reversed_remedy", "hollow_chalice"]), &data);
    to_phase(&mut d, 0, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000 - 600);
    // Battle damage stays damage.
    assert_eq!(clash(&["reversed_remedy"], BEWD, CELTIC, &[]).1, [8000, 8000 - 1600]);
}

#[test]
fn vampiric_contact_feeds_on_kills_and_bleeds_on_losses() {
    assert_eq!(clash(&["vampiric_contact"], BEWD, CELTIC, &[]).1, [8500, 8000 - 1600]);
    // Celtic (1400) destroyed: 1400 lost, and 1600 battle damage.
    assert_eq!(clash(&["vampiric_contact"], CELTIC, BEWD, &[]).1, [8000 - 1400 - 1600, 8000]);
}

#[test]
fn anime_rule_2_burns_effect_kills_and_stops_direct_attacks() {
    const RAIGEKI: CardId = 12580477;
    let data = data();
    let mut d = run_duel(&holding(&data, &["anime_rule_2"]), &data);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    d.players[0].hand = vec![RAIGEKI];
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand))
        .expect("Raigeki can be activated");
    d.apply(a).unwrap();
    settle(&mut d);
    assert!(d.players[1].monsters.iter().all(Option::is_none));
    assert_eq!(d.players[1].lp, 8000 - 1500 - 700);
    // No direct attack, even with the field empty.
    up(&mut d, 0, 0, BEWD);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
}

#[test]
fn heartstrings_moves_your_monsters_with_your_lp() {
    // You take 1600: Blue-Eyes beside the Celtic loses 800 ATK and DEF.
    let (d, lp) = clash(&["heartstrings"], CELTIC, BEWD, &[BEWD]);
    assert_eq!(lp[0], 8000 - 1600);
    assert_eq!(stats(&d, 1), (3000 - 800, 2500 - 800));
    // Hollow Chalice heals 600: +300.
    let data = data();
    let mut d = run_duel(&holding(&data, &["heartstrings", "hollow_chalice"]), &data);
    up(&mut d, 0, 0, SILVER_FANG);
    to_phase(&mut d, 0, Phase::Main1);
    // 500 at your End Phase (-250), then 600 healed (+300); Chalice makes
    // the 500 750 (-375).
    assert_eq!(d.players[0].lp, 8000 - 750 + 600);
    assert_eq!(stats(&d, 0), (1200 - 375 + 300, 800 - 375 + 300));
}

// ------------------------------------------------------------------ batch 7a: battle and summon rules

#[test]
fn batch_7a_is_implemented() {
    let data = data();
    for id in ["barbarians_rage", "conscription_drum", "trapbound_idol", "iron_silence", "fusion_fever", "anime_rule_3", "jesters_coin", "graceful_skull_dice", "ritual_scar"] {
        assert!(data.sigil(id).unwrap().implemented, "{id}");
    }
}

// The card pool has no Trap Monsters yet: a Trap card put in a Monster
// Zone stands in for one.
const APOPHIS: CardId = 4206964; // Trap Hole
const DARK_PALADIN: CardId = 98502113; // Fusion 2900/2400
const RAIGEKI: CardId = 12580477;
const YAMI: CardId = 59197169; // Field Spell
const GRACEFUL_DICE: CardId = 74137509;

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

#[test]
fn barbarians_rage_makes_attack_position_monsters_attack() {
    let mut d = duel(&["barbarians_rage"]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    let moves = d.legal_actions();
    assert!(!moves.contains(&Action::NextPhase), "{moves:?}");
    // Defense Position monsters needn't.
    let mut d = duel(&["barbarians_rage"]);
    d.players[0].monsters[0] = Some(duel_core::state::FieldCard::new(SILVER_FANG, Position::FaceUpDefense, 0));
    to_battle(&mut d);
    assert!(d.legal_actions().contains(&Action::NextPhase));
    // The opponent's too, in their Battle Phase.
    let data = data();
    let mut d = run_duel(&holding(&data, &["barbarians_rage"]), &data);
    up(&mut d, 1, 0, CELTIC);
    to_phase(&mut d, 1, Phase::Main1);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!((d.turn_player, d.phase), (1, Phase::Battle));
    assert!(!d.legal_actions().contains(&Action::NextPhase));
}

fn summon_first(d: &mut Duel, id: CardId) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    d.apply(a).unwrap();
    settle(d);
}

#[test]
fn conscription_drum_summons_twice_but_not_to_attack() {
    let mut d = duel(&["conscription_drum"]);
    d.players[0].hand = vec![SILVER_FANG, CELTIC, SILVER_FANG];
    up(&mut d, 0, 4, BEWD);
    summon_first(&mut d, SILVER_FANG);
    summon_first(&mut d, CELTIC);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })), "only 2");
    to_battle(&mut d);
    let attackers: Vec<usize> = d
        .legal_actions()
        .iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, .. } => Some(*attacker),
            _ => None,
        })
        .collect();
    assert!(attackers.iter().all(|&z| z == 4), "only the Blue-Eyes already there: {attackers:?}");
    assert!(attackers.contains(&4));
}

#[test]
fn trapbound_idol_guards_trap_monsters_and_taxes_spells() {
    let (d, _) = clash(&["trapbound_idol"], APOPHIS, BEWD, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.card), Some(APOPHIS), "not destroyed by battle");
    let (d, _) = clash(&[], APOPHIS, BEWD, &[]);
    assert!(d.players[0].monsters[0].is_none());
    // 300 LP for Raigeki; none with less.
    let data = data();
    let mut d = run_duel(&holding(&data, &["trapbound_idol"]), &data);
    d.players[0].hand = vec![RAIGEKI];
    up(&mut d, 1, 0, CELTIC);
    let activate = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand));
    d.players[0].lp = 299;
    assert!(activate(&d).is_none());
    d.players[0].lp = 8000;
    d.apply(activate(&d).unwrap()).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7700);
}

#[test]
fn iron_silence_lifts_and_silences_your_monsters() {
    let mut d = duel(&["iron_silence"]);
    up(&mut d, 0, 0, DMG);
    up(&mut d, 1, 0, DMG);
    assert_eq!(stats(&d, 0), (2600, 2300));
    assert!(d.effects_negated(CardRef::monster(0, 0)));
    assert!(!d.effects_negated(CardRef::monster(1, 0)));
}

#[test]
fn fusion_fever_pierces_and_forbids_tributes() {
    // Into a Defense Position Celtic: 3900 - 1200 pierces.
    let data = data();
    let mut d = run_duel(&holding(&data, &["fusion_fever"]), &data);
    up(&mut d, 0, 0, DARK_PALADIN);
    d.players[1].monsters[0] = Some(duel_core::state::FieldCard::new(CELTIC, Position::FaceUpDefense, 0));
    assert_eq!(stats(&d, 0).0, 3900);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2700);
    // No Tribute Summon.
    let mut d = duel(&["fusion_fever"]);
    d.players[0].hand = vec![BEWD];
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, SILVER_FANG);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn anime_rule_3_summons_without_tributes_and_needs_a_field() {
    let mut d = duel(&["anime_rule_3"]);
    d.players[0].hand = vec![BEWD];
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    up(&mut d, 0, 1, SILVER_FANG);
    assert_eq!(stats(&d, 1), (200, 0));
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(YAMI, Position::FaceUpAttack, 0));
    assert_eq!(stats(&d, 1), (1200, 800));
}

#[test]
fn jesters_coin_swings_300_with_the_toss() {
    let data = data();
    for seed in 0..6 {
        let mut d = run_duel_seeded(&holding(&data, &["jesters_coin"]), &data, seed);
        up(&mut d, 0, 0, SILVER_FANG);
        to_phase(&mut d, 0, Phase::Main1);
        let want = match d.players[0].jester {
            Some(true) => (1500, 1100),
            Some(false) => (900, 500),
            None => panic!("tossed at the Standby Phase"),
        };
        assert_eq!(stats(&d, 0), want);
    }
}

#[test]
fn graceful_skull_dice_heals_and_drains_once_a_turn() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["graceful_skull_dice"]), &data);
    up(&mut d, 0, 0, SILVER_FANG);
    d.players[0].hand = vec![GRACEFUL_DICE];
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand)).unwrap();
    d.apply(a).unwrap();
    settle(&mut d);
    let v = d.players[0].lp - 8000;
    assert!((100..=600).contains(&v) && v % 100 == 0, "gained {v}");
    // Graceful Dice gives +v ATK/DEF; the sigil takes v ATK back.
    assert_eq!(stats(&d, 0), (1200, 800 + v));
}

#[test]
fn ritual_scar_counts_ritual_summons_across_the_run() {
    let data = data();
    let mut run = holding(&data, &["ritual_scar"]);
    let mut d = run_duel(&run, &data);
    up(&mut d, 0, 0, SILVER_FANG);
    assert_eq!(stats(&d, 0).0, 900);
    d.players[0].rituals = 2;
    assert_eq!(stats(&d, 0).0, 1100);
    // A duel with 2 Ritual Summons: the next starts from them.
    let mut st = DuelStats::default();
    st.rituals = 2;
    run.record_duel(true, &st, &data);
    assert_eq!(run.ritual_scar, 2);
    let mut d = run_duel(&run, &data);
    up(&mut d, 0, 0, SILVER_FANG);
    assert_eq!(stats(&d, 0).0, 1100);
}

// ------------------------------------------------------------------ batch 7b: battle and summon rules

#[test]
fn every_cursed_sigil_is_implemented() {
    let data = data();
    let left: Vec<&str> = data.sigils.iter().filter(|s| s.cursed && !s.implemented).map(|s| s.id.as_str()).collect();
    assert!(left.is_empty(), "{left:?}");
}

fn attackers(d: &Duel) -> Vec<(usize, AttackTarget)> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, target } => Some((attacker, target)),
            _ => None,
        })
        .collect()
}

/// Through an attack's chain windows and Damage Step, back to the Battle
/// Step. Not `settle`: with Berserker's Pact the Battle Phase can't end
/// while an attack is possible, and `settle` would declare one.
fn settle_attack(d: &mut Duel) {
    for _ in 0..200 {
        let legal = d.legal_actions();
        let idle = d.prompt().kind == duel_core::engine::PromptKind::Idle;
        if idle && legal.iter().any(|a| matches!(a, Action::Attack { .. } | Action::NextPhase)) {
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

#[test]
fn berserkers_pact_attacks_more_and_must() {
    let mut d = duel(&["berserkers_pact"]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, CELTIC);
    d.players[0].hand = vec![SILVER_FANG];
    // No Set; no End Phase from Main Phase 1.
    let moves = d.legal_actions();
    assert!(!moves.iter().any(|a| matches!(a, Action::SetMonster { .. })));
    assert!(moves.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(!moves.contains(&Action::ToEndPhase));
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::NextPhase), "it must attack");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle_attack(&mut d);
    assert!(attackers(&d).iter().any(|(z, _)| *z == 0), "a second attack");
    assert!(!d.legal_actions().contains(&Action::NextPhase), "it must attack again");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
    settle_attack(&mut d);
    // Two attacks spent: no third, and the Battle Phase can end.
    assert!(attackers(&d).is_empty());
    assert!(d.legal_actions().contains(&Action::NextPhase));
}

#[test]
fn berserkers_pact_special_summons_in_attack_position() {
    const SCAPEGOAT: CardId = 73915051;
    let data = data();
    let mut d = run_duel(&holding(&data, &["berserkers_pact"]), &data);
    d.players[0].hand = vec![SCAPEGOAT];
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand)).unwrap();
    d.apply(a).unwrap();
    settle(&mut d);
    let tokens: Vec<Position> = d.players[0].monsters.iter().flatten().map(|m| m.position).collect();
    assert_eq!(tokens.len(), 4);
    assert!(tokens.iter().all(|p| *p == Position::FaceUpAttack), "{tokens:?}");
}

#[test]
fn shield_bash_attacks_from_defense_with_def() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["shield_bash"]), &data);
    d.players[0].monsters[0] = Some(duel_core::state::FieldCard::new(BEWD, Position::FaceUpDefense, 0));
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    let who: Vec<usize> = attackers(&d).into_iter().map(|(z, _)| z).collect();
    assert!(who.iter().all(|&z| z == 0) && who.contains(&0), "only the Defense Position one: {who:?}");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    // 2500 DEF into 1400 ATK.
    assert_eq!(d.players[1].lp, 8000 - 1100);
    assert!(d.players[1].monsters[0].is_none());
}

#[test]
fn narrow_gate_closes_the_outer_zones_for_both() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["narrow_gate"]), &data);
    d.apply(Action::NextPhase).unwrap();
    for p in 0..2 {
        assert_eq!(d.players[p].free_monster_zones(), 3);
        let st = d.players[p].free_spell_trap_zone();
        assert!(st.is_some_and(|z| z != 0 && z != 4), "{st:?}");
    }
}

#[test]
fn spell_sanctuary_sets_spells_to_use_any_turn() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["spell_sanctuary"]), &data);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].hand = vec![RAIGEKI];
    let from_hand = |d: &Duel| d.legal_actions().into_iter().any(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand));
    let from_set = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::SpellTrap));
    assert!(!from_hand(&d), "Set first");
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    settle(&mut d);
    assert!(from_set(&d).is_none(), "not the turn it was Set");
    // In the opponent's turn: a window where player 0 can activate it.
    for _ in 0..200 {
        if d.turn_player == 1 && d.prompt().player == 0 && from_set(&d).is_some() {
            d.apply(from_set(&d).unwrap()).unwrap();
            settle(&mut d);
            assert!(d.players[1].monsters.iter().all(Option::is_none), "Raigeki resolved");
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never offered in the opponent's turn");
}

#[test]
fn spell_sanctuary_activates_a_set_field_spell_a_turn_later() {
    let data = data();
    let mut d = run_duel(&holding(&data, &["spell_sanctuary"]), &data);
    up(&mut d, 0, 0, DMG);
    d.players[0].hand = vec![YAMI];
    let from_field = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::FieldZone));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand)), "Set first");
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    settle(&mut d);
    assert!(d.players[0].field_zone.as_ref().is_some_and(|f| !f.position.is_face_up()));
    assert_eq!(stats(&d, 0).0, 2000, "face-down: no boost");
    assert!(from_field(&d).is_none(), "not the turn it was Set");
    to_phase(&mut d, 0, Phase::Main1);
    d.players[0].monsters[0] = Some(duel_core::state::FieldCard::new(DMG, Position::FaceUpAttack, 0));
    d.apply(from_field(&d).expect("a turn later")).unwrap();
    settle(&mut d);
    assert!(d.players[0].field_zone.as_ref().is_some_and(|f| f.position.is_face_up()));
    assert_eq!(stats(&d, 0).0, 2200, "Yami: a DARK Spellcaster +200");
}

#[test]
fn a_field_spell_can_be_set_and_activated() {
    let data = data();
    let mut d = run_duel(&holding(&data, &[]), &data);
    up(&mut d, 0, 0, DMG);
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(YAMI, Position::FaceUpAttack, 0));
    d.players[0].hand = vec![YAMI];
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].graveyard, vec![YAMI], "the old one is replaced");
    assert_eq!(stats(&d, 0).0, 2000);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::FieldZone));
    d.apply(a.expect("the turn it was Set, like any Spell")).unwrap();
    settle(&mut d);
    assert_eq!(stats(&d, 0).0, 2200);
}

#[test]
fn spell_sanctuary_equips_from_a_set_card_a_turn_later() {
    const AXE: CardId = 40619825;
    let data = data();
    let mut d = run_duel(&holding(&data, &["spell_sanctuary"]), &data);
    up(&mut d, 0, 0, SILVER_FANG);
    d.players[0].hand = vec![AXE];
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    settle(&mut d);
    let from_set = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::SpellTrap));
    assert!(from_set(&d).is_none(), "not the turn it was Set");
    // Player 0's next Main Phase 1.
    d.players[0].hand.clear();
    to_phase(&mut d, 0, Phase::Main1);
    d.players[0].monsters[0] = Some(duel_core::state::FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0));
    let a = from_set(&d).expect("a Set Equip Spell, a turn later");
    d.apply(a).unwrap();
    settle(&mut d);
    assert_eq!(stats(&d, 0).0, 1200 + 1000, "Axe of Despair equipped");
}
