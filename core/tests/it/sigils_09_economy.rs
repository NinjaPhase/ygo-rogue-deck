//! Rogue: the economy and shop sigils (ygo-rogue-duelist's relics).

use duel_core::card::{Rarity, SetKind};
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

/// The card database with the duelists' own packs.
fn db() -> CardDb {
    let mut db = CardDb::load(DB_PATH).unwrap();
    db.load_custom_packs(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/packs")).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A run between duels holding `sigils`.
fn run_with(data: &RogueData, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run.refresh_deck_rules(data);
    run
}

/// A save in the shop after round 1, holding `sigils` and `coins`, its shop
/// rolled (as after a duel) with `seed`.
fn shop_with(db: &CardDb, data: &RogueData, sigils: &[&str], coins: u32, seed: u64) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.coins = coins;
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.stage = Stage::Ready;
    run.sigils = sigils.iter().map(|x| x.to_string()).collect();
    run.refresh_deck_rules(data);
    let offer = {
        let aff = s.affinity(db, data).unwrap();
        ShopOffer::roll_guided(db, data, None, &aff, true, seed)
    };
    s.rogue.as_mut().unwrap().shop = Some(offer);
    s
}

/// Yami Yugi's run (his own booster, YAMI-YUGI, in his shops) in the shop
/// after round 1, holding `sigils` too.
fn yugi_shop(db: &CardDb, data: &RogueData, sigils: &[&str], seed: u64) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.choose_character(data, "yami_yugi", 0).unwrap();
    s.coins = 5000;
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.stage = Stage::Ready;
    run.sigils.extend(sigils.iter().map(|x| x.to_string()));
    let offer = {
        let aff = s.affinity(db, data).unwrap();
        ShopOffer::roll_guided(db, data, None, &aff, true, seed)
    };
    s.rogue.as_mut().unwrap().shop = Some(offer);
    s
}

/// Every card in the database, by id.
fn all(db: &CardDb) -> impl Iterator<Item = &card::CardData> + '_ {
    db.ids().into_iter().filter_map(|id| db.get(id))
}

fn offer(s: &SaveData) -> &ShopOffer {
    s.shop_offer().unwrap()
}

/// The coins the sigils add to a duel's payout.
fn sigil_payout(run: &RogueRun, data: &RogueData, won: bool, st: &DuelStats, held: &Holdings) -> u32 {
    let mut score = scorecard(won, false, st);
    let base = score.total;
    run.sigil_coins_with(data, won, st, held, &mut score);
    score.total - base
}

#[test]
fn sigils_cost_their_own_price() {
    let data = data();
    let run = run_with(&data, &[]);
    assert_eq!(run.sigil_price(&data, "merchant_urn"), 60);
    assert_eq!(run.sigil_price(&data, "diamond_ankh"), data.sigil("diamond_ankh").unwrap().price);
}

/// Upstream: `gold` relic, +amount coins on each victory (content.py).
#[test]
fn merchant_urn_pays_20_coins_after_a_win() {
    let data = data();
    let st = DuelStats::default();
    let run = run_with(&data, &["merchant_urn"]);
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, base + 20);
    assert!(score.lines.iter().any(|l| l.section == Section::Sigils && l.label == "Merchant Urn"));
    let mut score = scorecard(false, false, &st);
    run.sigil_coins(&data, false, &st, &mut score);
    assert_eq!(score.total, 0);
}

/// Upstream: `discount` 20, every shop item at max(1, round(price × 0.8))
/// (campaign_expansion.restock, pack_price; Python's round, half to even).
#[test]
fn merchant_sigil_takes_20_percent_off_everything_in_the_shop() {
    let db = db();
    let data = data();
    let run = run_with(&data, &["merchant_sigil"]);
    assert_eq!(run.sigil_price(&data, "treasure_map"), 60);
    assert_eq!(run.sigil_price(&data, "golden_receipt"), 64);
    assert_eq!(run.pack_cost(&data), 28);
    assert_eq!(run.deck_cost(&data), 160);
    assert_eq!(run.card_cost(&data, Rarity::Common), 4);
    assert_eq!(run.card_cost(&data, Rarity::ShortPrint), 6);
    assert_eq!(run.card_cost(&data, Rarity::Ultra), 32);
    // Rounding as upstream: half to even, never under 1.
    assert_eq!((discount(5, 50), discount(7, 50), discount(1, 20), discount(30, 0)), (2, 4, 1, 30));
    // Without it: full price.
    let plain = run_with(&data, &[]);
    assert_eq!((plain.pack_cost(&data), plain.card_cost(&data, Rarity::Ultra)), (data.packs.price, card_price(Rarity::Ultra)));

    // What the shop charges.
    let mut s = shop_with(&db, &data, &["merchant_sigil"], 1000, 3);
    let (id, r, _) = offer(&s).cards[0];
    assert_eq!(s.buy_offer_card(&db, &data, 0), Ok(id));
    assert_eq!(s.coins, 1000 - discount(card_price(r), 20));
    let before = s.coins;
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.coins, before - 28);
    let before = s.coins;
    let (sigil, _) = s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(s.coins, before - discount(data.sigil(&sigil).unwrap().price, 20));
}

/// Upstream: `interest` 30, int(held gold × 30 / 100) on a win, before the
/// coin multipliers (campaign_expansion.rewards).
#[test]
fn golden_scale_pays_30_percent_of_the_coins_held() {
    let data = data();
    let run = run_with(&data, &["golden_scale"]);
    let st = DuelStats::default();
    let held = Holdings { coins: 105, ..Default::default() };
    assert_eq!(sigil_payout(&run, &data, true, &st, &held), 31);
    assert_eq!(sigil_payout(&run, &data, false, &st, &held), 0, "a loss pays nothing");
    assert_eq!(sigil_payout(&run_with(&data, &[]), &data, true, &st, &held), 0);
    // Before Glass Shard's tripling (cursed, as upstream).
    let glass = run_with(&data, &["golden_scale", "glass_shard"]);
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    glass.sigil_coins_with(&data, true, &st, &held, &mut score);
    assert_eq!(score.total, 3 * (base + 31));
}

/// Upstream: `extra_artifact` 1, 3 + amount relic slots in every restock.
#[test]
fn treasure_map_adds_a_sigil_to_every_shop_and_reroll() {
    let db = db();
    let data = data();
    for seed in 0..5 {
        let mut s = shop_with(&db, &data, &["treasure_map"], 1000, seed);
        assert_eq!(offer(&s).sigils.len(), SHOP_SIGILS + 1, "seed {seed}");
        s.reroll_shop(&db, &data, seed + 50).unwrap();
        assert_eq!(offer(&s).sigils.len(), SHOP_SIGILS + 1, "seed {seed}: a reroll too");
        assert_eq!(offer(&shop_with(&db, &data, &[], 1000, seed)).sigils.len(), SHOP_SIGILS);
    }
}

/// Upstream: `pack_refund` 12, min(price − 1, 12) back after each pack
/// (campaign_expansion.pack_refund, buy).
#[test]
fn golden_receipt_refunds_12_coins_per_pack() {
    let db = db();
    let data = data();
    let mut s = shop_with(&db, &data, &["golden_receipt"], 1000, 2);
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.coins, 1000 - data.packs.price + 12);
    // With Merchant Sigil: 28, 12 back.
    let mut s = shop_with(&db, &data, &["golden_receipt", "merchant_sigil"], 1000, 2);
    s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.coins, 1000 - 16);
    // Never the whole price.
    let run = run_with(&data, &["golden_receipt"]);
    assert_eq!((run.pack_refund(&data, 30), run.pack_refund(&data, 10), run.pack_refund(&data, 1)), (12, 9, 0));
    // Nothing on singles.
    let mut s = shop_with(&db, &data, &["golden_receipt"], 1000, 2);
    let (_, r, _) = offer(&s).cards[0];
    s.buy_offer_card(&db, &data, 0).unwrap();
    assert_eq!(s.coins, 1000 - card_price(r));
}

/// Upstream: `lean_bonus` 30 when the Main Deck holds exactly the run's
/// minimum, on a win.
#[test]
fn razor_ledger_pays_30_for_a_deck_at_the_minimum() {
    let data = data();
    let run = run_with(&data, &["razor_ledger"]);
    let st = DuelStats::default();
    let at = |n: usize| Holdings { main_deck: n, ..Default::default() };
    assert_eq!(sigil_payout(&run, &data, true, &st, &at(run.deck_min())), 30);
    assert_eq!(sigil_payout(&run, &data, true, &st, &at(run.deck_min() + 1)), 0);
    assert_eq!(sigil_payout(&run, &data, false, &st, &at(run.deck_min())), 0);
    // The minimum as it stands: Deck Thinning's too.
    let mut run = run_with(&data, &["razor_ledger", "deck_thinning"]);
    run.bosses_beaten = 2;
    assert_eq!(run.deck_min(), 30);
    assert_eq!(sigil_payout(&run, &data, true, &st, &at(30)), 30);
}

/// Upstream: `single_stamp` 1, a random unlocked card with each single
/// (campaign_expansion.buy). Here: a random card from the booster sets.
#[test]
fn collectors_stamp_adds_a_card_to_each_single() {
    let db = db();
    let data = data();
    let mut s = shop_with(&db, &data, &["collectors_stamp"], 1000, 4);
    let (id, _, _) = offer(&s).cards[0];
    let before: u32 = s.trunk.values().sum();
    s.buy_offer_card(&db, &data, 0).unwrap();
    assert_eq!(s.trunk.values().sum::<u32>(), before + 2);
    let extra = offer(&s).sigil_cards.clone();
    assert_eq!(extra.len(), 1);
    assert!(s.in_trunk(id) >= 1 && s.in_trunk(extra[0]) >= 1);
    assert!(db.pack_sets().iter().any(|set| set.cards.iter().any(|c| c.0 == extra[0])));
    s.buy_offer_card(&db, &data, 1).unwrap();
    assert_eq!(offer(&s).sigil_cards.len(), 2, "every single");
    // Packs bring no extra card.
    let before: u32 = s.trunk.values().sum();
    let pack = s.buy_offer_pack(&db, &data, 0, 1).unwrap();
    assert_eq!(s.trunk.values().sum::<u32>(), before + pack.cards.len() as u32);
    assert_eq!(pack.cards.len(), db.set(offer(&s).pack_set(0)).unwrap().pack_size);
}

/// Upstream: `purchase_clone` 15, each card of a pack or single bought
/// (Stamp's card included) is copied with chance 15%.
#[test]
fn carbon_copy_copies_15_percent_of_cards_bought() {
    let db = db();
    let data = data();
    let run = run_with(&data, &["carbon_copy"]);
    let mut rng = seeded(1);
    let cards: Vec<CardId> = (0..4000).collect();
    let out = run.clone_cards(&data, cards.clone(), &mut rng);
    let copies = out.len() - cards.len();
    assert!((450..750).contains(&copies), "{copies} of 4000");
    assert_eq!(out[..4000], cards[..]);
    assert_eq!(run_with(&data, &[]).clone_cards(&data, cards.clone(), &mut rng).len(), 4000);

    // Packs: the copies join the pack's cards and the trunk.
    let mut grew = 0;
    for seed in 0..30 {
        let mut s = shop_with(&db, &data, &["carbon_copy"], 1000, seed);
        let size = db.set(offer(&s).pack_set(0)).unwrap().pack_size;
        let before: u32 = s.trunk.values().sum();
        let pack = s.buy_offer_pack(&db, &data, 0, seed).unwrap();
        assert_eq!(s.trunk.values().sum::<u32>(), before + pack.cards.len() as u32);
        assert!(pack.cards[size..].iter().all(|c| pack.cards[..size].contains(c)), "a copy of a card in it");
        grew += pack.cards.len() - size;
    }
    assert!(grew > 0, "some packs had copies");
    // Singles: sometimes two copies.
    let doubled = (0..60)
        .filter(|&seed| {
            let mut s = shop_with(&db, &data, &["carbon_copy"], 1000, seed);
            s.buy_offer_card(&db, &data, 0).unwrap();
            !offer(&s).sigil_cards.is_empty()
        })
        .count();
    assert!((1..30).contains(&doubled), "{doubled} of 60");
}

/// Upstream: `underdog_gold` 3 (tuning.json) per Level 3 or lower monster
/// in g.deck(run), on a win. g.deck holds the Extra Deck too, so it counts
/// as upstream does, though the text says Main Deck.
#[test]
fn the_underdog_clause_pays_3_per_low_level_monster() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let low = all(&db).find(|c| c.is_monster() && !c.is_extra_deck() && c.level == 3).unwrap().id;
    let high = all(&db).find(|c| c.is_monster() && !c.is_extra_deck() && c.level == 4).unwrap().id;
    let spell = all(&db).find(|c| !c.is_monster()).unwrap().id;
    s.deck = vec![low, low, low, high, spell];
    let held = s.holdings(&db);
    assert_eq!((held.low_level, held.main_deck), (3, 5));
    let run = run_with(&data, &["the_underdog_clause"]);
    let st = DuelStats::default();
    assert_eq!(sigil_payout(&run, &data, true, &st, &held), 9);
    assert_eq!(sigil_payout(&run, &data, false, &st, &held), 0);
}

/// Upstream: approved_dice_jar, reroll_price 0 while the shop's free use is
/// left (once per encounter); a free reroll doesn't count toward the
/// price. Here: the same; its shadow-relic reroll has nothing to apply to
/// (no shadow relic choices in this game).
#[test]
fn dice_jar_gives_one_free_reroll_per_shop() {
    let db = db();
    let data = data();
    let mut s = shop_with(&db, &data, &["dice_jar"], 1000, 1);
    let run = |s: &SaveData| s.rogue.clone().unwrap();
    assert_eq!(run(&s).reroll_cost(&data), Some(0));
    assert_eq!(s.reroll_shop(&db, &data, 2), Ok(0));
    assert_eq!((s.coins, offer(&s).rerolls), (1000, 0));
    assert_eq!(run(&s).reroll_cost(&data), Some(10));
    assert_eq!(s.reroll_shop(&db, &data, 3), Ok(10));
    assert_eq!(s.reroll_shop(&db, &data, 4), Ok(20));
    // The next shop: free again.
    s.rogue.as_mut().unwrap().round = 2;
    assert_eq!(run(&s).reroll_cost(&data), Some(0));
    // Without it: none free.
    let plain = shop_with(&db, &data, &[], 1000, 1);
    assert_eq!(run(&plain).reroll_cost(&data), Some(10));
}

/// Upstream: approved_morphing_jar_2, a reroll (general stock) puts the
/// character pack back in its slot only with the jar (restock).
#[test]
fn morphing_jar_2_restocks_the_duelists_pack_on_reroll() {
    let db = db();
    let data = data();
    for seed in 0..5 {
        let mut s = yugi_shop(&db, &data, &[], seed);
        assert!(offer(&s).pack_sets.iter().any(|p| p == "YAMI-YUGI"), "a visit sells it");
        s.reroll_shop(&db, &data, seed + 10).unwrap();
        assert!(offer(&s).pack_sets.iter().all(|p| p != "YAMI-YUGI"), "a reroll doesn't");
        let mut s = yugi_shop(&db, &data, &["morphing_jar_2"], seed);
        s.buy_offer_pack(&db, &data, SHOP_PACKS - 1, 1).unwrap();
        s.reroll_shop(&db, &data, seed + 10).unwrap();
        assert_eq!(offer(&s).pack_set(SHOP_PACKS - 1), "YAMI-YUGI", "seed {seed}: restocked");
        assert!(!offer(&s).packs[SHOP_PACKS - 1]);
    }
}

/// Upstream: approved_cyber_jar, reveal_price and the boss reroll price 0
/// while the round's free use is left (boss_selection.py); a free boss
/// reroll doesn't raise the next one's price.
#[test]
fn cyber_jar_reveals_and_rerolls_a_boss_once_per_round_for_free() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    s.coins = 1000;
    {
        let run = s.rogue.as_mut().unwrap();
        run.stage = Stage::Ready;
        run.round = 1;
        run.sigils = vec!["cyber_jar".into()];
    }
    assert!(s.offer_paths(&db, &data, 3).len() > 2);
    assert_eq!(s.rogue.as_ref().unwrap().reveal_cost(&data), 0);
    s.reveal_path(&data, 0).unwrap();
    assert_eq!(s.coins, 1000);
    assert_eq!(s.rogue.as_ref().unwrap().reveal_cost(&data), REVEAL_PRICE);
    s.reveal_path(&data, 1).unwrap();
    assert_eq!(s.coins, 1000 - REVEAL_PRICE);
    assert_eq!(s.reveal_path(&data, 1), Err(ShopError::SoldOut));

    // Before a Shadow Duel.
    let run = s.rogue.as_mut().unwrap();
    run.round = 2;
    run.offers.clear();
    run.normalize(Some(&data));
    assert!(run.is_shadow(&data));
    assert_eq!(run.boss_reroll_cost(&data), 0);
    let coins = s.coins;
    assert_eq!(s.reroll_boss(&db, &data, 1), Ok(0));
    let run = s.rogue.as_ref().unwrap();
    assert_eq!((s.coins, run.boss_rerolls), (coins, 0));
    assert_eq!(run.boss_reroll_cost(&data), BOSS_REROLL_PRICES[0]);
    assert_eq!(s.reroll_boss(&db, &data, 2), Ok(BOSS_REROLL_PRICES[0]));
    // Without it: paid.
    let plain = run_with(&data, &[]);
    assert_eq!((plain.reveal_cost(&data), plain.boss_reroll_cost(&data)), (REVEAL_PRICE, BOSS_REROLL_PRICES[0]));
}

/// Upstream: approved_duelist_catalogue, draft-only (character) packs join
/// the random pack slots' pool on visits and rerolls.
#[test]
fn duelists_catalogue_puts_character_packs_in_the_random_slots() {
    let db = db();
    let data = data();
    let character = |code: &str| db.set(code).is_some_and(|s| s.kind == SetKind::Character);
    let count = |sigils: &[&str]| {
        (0..60u64)
            .filter(|&seed| {
                let s = shop_with(&db, &data, sigils, 1000, seed);
                offer(&s).pack_sets.iter().any(|p| character(p))
            })
            .count()
    };
    assert_eq!(count(&[]), 0);
    assert!(count(&["duelists_catalogue"]) > 0);
    // And they can be bought.
    let mut s = (0..60u64).map(|seed| shop_with(&db, &data, &["duelists_catalogue"], 1000, seed)).find(|s| offer(s).pack_sets.iter().any(|p| character(p))).unwrap();
    let i = offer(&s).pack_sets.iter().position(|p| character(p)).unwrap();
    let pack = s.buy_offer_pack(&db, &data, i, 1).unwrap();
    assert!(character(&pack.set));
}

/// Upstream: approved_booster_shelf, 4 pack slots (shop_pack_count), and
/// ensure_shop_packs when bought; slots after the character pack never
/// repeat a pack on sale.
#[test]
fn booster_box_adds_a_fourth_pack() {
    let db = db();
    let data = data();
    for seed in 0..10 {
        let mut s = shop_with(&db, &data, &["booster_box"], 1000, seed);
        let o = offer(&s);
        assert_eq!((o.packs.len(), o.pack_sets.len()), (SHOP_PACKS + 1, SHOP_PACKS + 1));
        s.reroll_shop(&db, &data, seed + 7).unwrap();
        assert_eq!(offer(&s).packs.len(), SHOP_PACKS + 1);
        s.buy_offer_pack(&db, &data, SHOP_PACKS, 1).unwrap();
    }
    // Yugi's own pack in the third slot, the fourth another pack.
    let s = yugi_shop(&db, &data, &["booster_box"], 3);
    assert_eq!(offer(&s).pack_set(2), "YAMI-YUGI");
    assert_ne!(offer(&s).pack_set(3), "YAMI-YUGI");
    // Bought in a shop: its pack is there at once.
    let mut s = shop_with(&db, &data, &[], 5000, 4);
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().sigils[0].0 = "booster_box".into();
    s.buy_offer_sigil(&data, 0).unwrap();
    s.top_up_shop(&db, &data);
    let o = offer(&s);
    assert_eq!((o.packs.len(), o.pack_sets.len()), (SHOP_PACKS + 1, SHOP_PACKS + 1));
    assert!(!o.pack_sets[..SHOP_PACKS].contains(&o.pack_sets[SHOP_PACKS]), "not a pack already on sale");
    s.top_up_shop(&db, &data);
    assert_eq!(offer(&s).packs.len(), SHOP_PACKS + 1, "once");
}

/// Upstream: overkill_bounty, 20 × (excess // 1000) on a win, from the
/// final blow's damage past the opponent's LP.
#[test]
fn overkill_bounty_pays_20_per_1000_overkill() {
    let data = data();
    let run = run_with(&data, &["overkill_bounty"]);
    let held = Holdings::default();
    let st = |n: u32| {
        let mut st = DuelStats::default();
        st.overkill = n;
        st
    };
    assert_eq!(sigil_payout(&run, &data, true, &st(2500), &held), 40);
    assert_eq!(sigil_payout(&run, &data, true, &st(1000), &held), 20);
    assert_eq!(sigil_payout(&run, &data, true, &st(999), &held), 0);
    assert_eq!(sigil_payout(&run, &data, false, &st(5000), &held), 0);
}

/// Upstream: dec9b_resupply, a reroll restocks with general_stock off, so
/// the boosted category's featured singles stay.
#[test]
fn resupply_keeps_the_guided_cards_on_reroll() {
    let db = db();
    let data = data();
    let boost = &data.categories[0];
    let g = Guidance { category: Some(boost.id.clone()), pack: None, sigil: None };
    for (sigils, kept) in [(&["resupply"][..], true), (&[][..], false)] {
        let mut s = shop_with(&db, &data, sigils, 1000, 1);
        let aff = s.affinity(&db, &data).unwrap();
        s.rogue.as_mut().unwrap().shop = Some(ShopOffer::roll_guided(&db, &data, Some(&g), &aff, true, 1));
        assert!(offer(&s).guided(&data).is_some());
        s.reroll_shop(&db, &data, 2).unwrap();
        let o = offer(&s);
        assert_eq!(o.guided(&data).is_some(), kept);
        assert_eq!(o.cards[..GUIDED_CARDS].iter().all(|(id, _, _)| boost.holds(*id)), kept || boost.cards.is_empty());
        assert_eq!(o.guidance.as_ref(), Some(&g), "the guidance is kept either way");
    }
}

/// A save about to record a won duel against its offered opponent.
fn won_duel(db: &CardDb, data: &RogueData, sigils: &[&str]) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    run.sigils = sigils.iter().map(|x| x.to_string()).collect();
    s
}

/// Upstream: `reward_card` 1, rng.choice of the defeated deck's cards into
/// the pool after a win. Here: one more spoils slot, from the opponent's
/// Main and Extra Deck lists, each card as many times as listed.
#[test]
fn travel_satchel_adds_a_card_of_the_beaten_deck() {
    let db = db();
    let data = data();
    let st = DuelStats::default();
    let mut s = won_duel(&db, &data, &["travel_satchel"]);
    let deck = s.rogue.as_ref().unwrap().opponent_list(&data).clone();
    let before: u32 = s.trunk.values().sum();
    s.record_rogue_result(true, &scorecard(true, false, &st), &st, &db, &data, 7);
    let got = s.rogue.as_ref().unwrap().spoils.as_ref().unwrap().cards.clone();
    assert_eq!(got.len(), SPOILS_CARDS + 1);
    assert!(got.iter().all(|id| deck.main.iter().chain(&deck.extra).any(|e| e.id == *id)));
    assert!(s.rogue.as_ref().unwrap().last_cards.is_empty(), "spoils aren't listed with the sigils' cards");
    assert_eq!(s.trunk.values().sum::<u32>(), before + got.len() as u32);
    // Not on a loss.
    let mut s = won_duel(&db, &data, &["travel_satchel"]);
    s.record_rogue_result(false, &scorecard(false, false, &st), &st, &db, &data, 7);
    assert!(s.trunk.is_empty());
}

/// Upstream: random_pack, a free Random Pack of 9 newly made randomized
/// cards after each win, kept for the run only. Here: 9 cards drawn from
/// every booster set (a run's card pool ends with it anyway); this game
/// has no card generator.
#[test]
fn absolute_random_opens_a_free_9_card_pack_after_each_win() {
    let db = db();
    let data = data();
    let st = DuelStats::default();
    let mut s = won_duel(&db, &data, &["absolute_random"]);
    s.record_rogue_result(true, &scorecard(true, false, &st), &st, &db, &data, 3);
    let got = s.rogue.as_ref().unwrap().last_cards.clone();
    assert_eq!(got.len(), 9);
    // With the duel's spoils.
    assert_eq!(s.trunk.values().sum::<u32>(), 9 + SPOILS_CARDS as u32);
    assert!(got.iter().all(|id| db.pack_sets().iter().any(|set| set.cards.iter().any(|c| c.0 == *id))));
    // Cleared by the next duel.
    s.rogue.as_mut().unwrap().record_duel(false, &st, &data);
    assert!(s.rogue.as_ref().unwrap().last_cards.is_empty());
}

/// Upstream: approved_deck_thinning, minimum max(20, progress − 10).
#[test]
fn deck_thinning_lowers_the_deck_minimum_by_10_down_to_20() {
    let db = db();
    let data = data();
    let mut run = run_with(&data, &["deck_thinning"]);
    let mins: Vec<usize> = (0..3)
        .map(|b| {
            run.bosses_beaten = b;
            run.deck_min()
        })
        .collect();
    assert_eq!(mins, [20, 20, 30]);
    // Gained like any sigil: the save's minimum follows.
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    s.rogue.as_mut().unwrap().bosses_beaten = 2;
    assert_eq!(s.deck_min(), 40);
    s.rogue.as_mut().unwrap().add_sigil(&data, "deck_thinning");
    assert_eq!(s.deck_min(), 30);
}

/// Upstream: broken_limiter, copy_limit None.
#[test]
fn broken_limiter_lifts_the_three_copy_limit() {
    let db = db();
    let data = data();
    let card = all(&db).find(|c| c.is_monster() && !c.is_extra_deck()).unwrap().id;
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    s.trunk.insert(card, 5);
    for _ in 0..3 {
        s.add_to_deck(&db, card).unwrap();
    }
    assert_eq!(s.add_to_deck(&db, card), Err(DeckError::TooManyCopies));
    s.rogue.as_mut().unwrap().add_sigil(&data, "broken_limiter");
    assert_eq!(s.copy_limit(), None);
    s.add_to_deck(&db, card).unwrap();
    s.add_to_deck(&db, card).unwrap();
    assert_eq!(s.in_deck(card), 5);
    let filler: Vec<CardId> = all(&db).filter(|c| c.is_monster() && !c.is_extra_deck() && c.id != card).take(20).map(|c| c.id).collect();
    s.deck.extend(filler);
    assert_eq!(s.deck_problem(&db), None);
    // Story Mode keeps its limit.
    let story = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 5);
    assert_eq!(story.copy_limit(), Some(MAX_COPIES));
}

/// Upstream: spyglass, every opponent shown on the selection screen (no
/// reveal to pay) with their decks.
#[test]
fn deck_spyglass_shows_every_opponent_and_their_deck() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    s.coins = 100;
    {
        let run = s.rogue.as_mut().unwrap();
        run.stage = Stage::Ready;
        run.round = 1;
        run.sigils = vec!["deck_spyglass".into()];
    }
    let n = s.offer_paths(&db, &data, 3).len();
    let run = s.rogue.as_ref().unwrap();
    assert!(run.sees_decks(&data));
    assert!((0..n).all(|i| run.sees(&data, i) && !run.is_revealed(i)));
    assert_eq!(s.reveal_path(&data, 0), Err(ShopError::SoldOut), "nothing to pay for");
    assert_eq!(s.coins, 100);
    let plain = run_with(&data, &[]);
    assert!(!plain.sees_decks(&data) && !plain.sees(&data, 0));
}

/// A duel's stats with `tributes` Tribute and `fusions` Fusion Summons.
fn summons(tributes: u32, fusions: u32) -> DuelStats {
    let mut st = DuelStats::default();
    st.tribute_summons = tributes;
    st.fusion_summons = fusions;
    st
}

/// Upstream: variant_machine_foundry, 30 per Fusion Summon hint, added
/// after every multiplier, won or lost (campaign_expansion.rewards,
/// finish_duel).
#[test]
fn fusion_dividend_pays_30_per_fusion_summon_won_or_lost() {
    let data = data();
    let st = summons(1, 2);
    let held = Holdings::default();
    let run = run_with(&data, &["fusion_dividend"]);
    assert_eq!(sigil_payout(&run, &data, true, &st, &held), 60);
    assert_eq!(sigil_payout(&run, &data, false, &st, &held), 60);
    assert_eq!(sigil_payout(&run, &data, true, &DuelStats::default(), &held), 0);
    // Not tripled by Glass Shard.
    let glass = run_with(&data, &["fusion_dividend", "glass_shard"]);
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    glass.sigil_coins_with(&data, true, &st, &held, &mut score);
    assert_eq!(score.total, 3 * base + 60);
}

/// Upstream: approved_tribute_dividend, 15 per Tribute Summon on a win
/// (approved_relics.rewards), before the multipliers.
#[test]
fn tribute_dividend_pays_15_per_tribute_summon_on_a_win() {
    let data = data();
    let st = summons(3, 2);
    let held = Holdings::default();
    let run = run_with(&data, &["tribute_dividend"]);
    assert_eq!(sigil_payout(&run, &data, true, &st, &held), 45);
    assert_eq!(sigil_payout(&run, &data, false, &st, &held), 0);
}

#[test]
fn runs_and_shops_from_before_these_sigils_load() {
    let data = data();
    let run = run_with(&data, &["merchant_urn"]);
    let mut json = serde_json::to_value(&run).unwrap();
    for k in ["free_uses", "deck_cut", "no_copy_limit", "last_cards", "singles_bought"] {
        json.as_object_mut().unwrap().remove(k);
    }
    let back: RogueRun = serde_json::from_value(json).unwrap();
    assert_eq!((back.deck_cut, back.no_copy_limit, back.singles_bought), (0, false, 0));
    let o: ShopOffer = serde_json::from_str(r#"{"cards":[],"packs":[false],"sigils":[]}"#).unwrap();
    assert!(!o.general);
}
