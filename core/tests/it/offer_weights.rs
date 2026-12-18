//! Rogue offer weighting (`rogue::affinity`, ported from ygo-rogue-duelist):
//! the shop, the guidance options and sigil offers lean towards the run's
//! Deck and duelist. See docs/rogue/OFFER_WEIGHTS.md.

use std::collections::BTreeMap;

use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap()
}

fn id(db: &CardDb, name: &str) -> CardId {
    match name {
        // Also printed under its alternate art's id.
        "Dark Magician" => 46986414,
        _ => db.find_by_name(name).unwrap(),
    }
}

/// A Yami Yugi run between duels, with `deck` as its Deck (20 cards: the
/// names given, then Celtic Guardians if `fill`).
fn yugi_save(db: &CardDb, data: &RogueData, names: &[(&str, usize)]) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.choose_character(data, "yami_yugi", 0).unwrap();
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    s.deck = names.iter().flat_map(|(n, k)| std::iter::repeat_n(id(db, n), *k)).collect();
    s.trunk.clear();
    s
}

/// A Deck of Spellcasters around Dark Magician.
const MAGICIANS: [(&str, usize); 5] = [
    ("Dark Magician", 3),
    ("Dark Magician Girl", 3),
    ("Dark Magician of Chaos", 2),
    ("Mystical Elf", 6),
    ("Gemini Elf", 6),
];

#[test]
fn the_imported_weights_load_and_cover_the_sigils() {
    let data = data();
    let w = &data.weights;
    assert!(w.rules.len() >= 40, "most sigils have Deck rules");
    assert_eq!(w.rules["dragon_crest"][0].tags, vec!["race:dragon".to_string()]);
    assert_eq!(w.rules["wind_plume"][0].tags, vec!["race:winged".to_string()], "our Type names");
    for s in ["magicians_bond", "harpies_of_a_feather", "ojama_gang"] {
        assert!(data.weight_index.lists.contains_key(s), "{s} weighs by its archetype's cards");
    }
    assert!(!data.weight_index.themes.is_empty());
    let yugi = data.character("yami_yugi").unwrap();
    assert!(yugi.loadouts[0].favored.contains(&"magicians_bond".to_string()));
    let spell = data.category("Spellcaster").unwrap();
    assert!(spell.sigils.strong.contains(&"magician_staff".to_string()));
}

#[test]
fn bad_weight_data_is_refused() {
    let mut w = data().weights.clone();
    w.economy.push("no_such_sigil".into());
    assert!(data().with_weights(w).is_err());
}

#[test]
fn no_affinity_weighs_everything_alike() {
    let db = db();
    let data = data();
    let aff = Affinity::none(&data);
    let opts = aff.offerable();
    assert_eq!(opts, data.obtainable(&[]));
    for (_, w) in aff.offer_weights(&opts, &Default::default(), 1.0, true) {
        assert_eq!((w.base, w.boost), (1.0, 1.0));
    }
    assert!(aff.card_multipliers(&db.ids()).values().all(|v| *v == 1.0));
    assert!(aff.category_multipliers().values().all(|v| *v == 1.0));
    assert!(aff.theme_chances().is_empty());
}

#[test]
fn sigils_for_cards_the_deck_lacks_weigh_less() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &MAGICIANS);
    let aff = s.affinity(&db, &data).unwrap();
    let w = aff.offer_weights(&["dragon_crest".into(), "silver_halo".into(), "light_orb".into()], &Default::default(), 1.0, false);
    assert_eq!(w["dragon_crest"].boost, DEAD, "no Dragons");
    assert_eq!(w["silver_halo"].boost, DEAD, "no Fairies");
    assert_eq!(w["light_orb"].boost, 1.0, "Mystical Elf is LIGHT");
    assert_eq!(aff.details("dragon_crest"), (true, 0));
    assert_eq!(aff.details("light_orb"), (true, 6));
}

#[test]
fn the_duelists_favourites_weigh_at_least_double() {
    let db = db();
    let data = data();
    // No DARK monster, no Level 5+: the Deck would make them dead.
    let s = yugi_save(&db, &data, &[("Celtic Guardian", 20)]);
    let aff = s.affinity(&db, &data).unwrap();
    let w = aff.offer_weights(&["dark_orb".into(), "tribute_power".into(), "ember_orb".into()], &Default::default(), 1.0, false);
    assert_eq!(w["dark_orb"].boost, LOADOUT_MIN);
    assert_eq!(w["tribute_power"].boost, LOADOUT_MIN);
    assert_eq!(w["ember_orb"].boost, DEAD, "not a favourite");
}

#[test]
fn a_magician_deck_finds_dark_magician_sigils() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &MAGICIANS);
    let aff = s.affinity(&db, &data).unwrap();
    let theme = aff
        .theme_chances()
        .into_iter()
        .find(|t| t.members.contains(&"magicians_bond".to_string()))
        .expect("the Dark Magician theme");
    assert!(theme.chance >= THEME_START && theme.chance <= THEME_TOP, "{theme:?}");
    assert_eq!(theme.rank, 0, "an archetype rolls first");

    let dm = ["magicians_bond", "master_and_apprentice", "black_chaos_rite"];
    let count = |aff: &Affinity| {
        let opts = aff.offerable();
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        let hits: u32 = (0..2000)
            .map(|_| aff.shop_sample(&opts, SHOP_SIGILS, &mut rng, &Default::default(), 1.0, 0))
            .map(|o| o.iter().filter(|x| dm.contains(&x.as_str())).count() as u32)
            .sum();
        hits
    };
    let weighted = count(&aff);
    let flat = count(&Affinity::neutral(&data, &s.rogue.as_ref().unwrap().sigils));
    assert!(weighted > flat * 3, "Dark Magician sigils: {weighted} weighted, {flat} flat");
}

#[test]
fn guidance_lifts_its_card_types_sigils_after_the_duel() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &[("Celtic Guardian", 20)]);
    let aff = s.affinity(&db, &data).unwrap();
    let opts = aff.offerable();
    let tiers = data.category("Warrior").unwrap().sigils.map();
    let strong = |o: &Vec<String>| o.iter().any(|x| tiers.get(x) == Some(&Tier::Strong));
    let rate = |tiers: &Tiers, favor: f64| {
        let mut rng = ChaCha8Rng::seed_from_u64(11);
        (0..2000).filter(|_| strong(&aff.shop_sample(&opts, SHOP_SIGILS, &mut rng, tiers, favor, 0))).count() as f64 / 2000.0
    };
    let plain = rate(&Tiers::new(), 1.0);
    let guided = rate(&tiers, CATEGORY_RELIC_BOOST);
    assert!(guided > plain + 0.15, "strong Warrior sigils: {guided} guided, {plain} plain");
    assert!(guided >= 0.6, "about {THEME_CATEGORY} of shops: {guided}");
}

#[test]
fn only_the_first_shop_slots_use_the_full_weighting() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &[("Celtic Guardian", 20)]);
    let aff = s.affinity(&db, &data).unwrap();
    // The first sigils only, so the counts don't shift as sigils are added.
    let core: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/assets/data/rogue/sigils/00_core.json")).unwrap()).unwrap();
    let opts: Vec<String> = aff.offerable().into_iter().filter(|id| core.iter().any(|s| s["id"] == id.as_str())).collect();
    let count = |taken: usize| {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        (0..4000)
            .filter(|_| aff.shop_sample(&opts, 1, &mut rng, &Default::default(), 1.0, taken).iter().any(|x| x == "dark_orb"))
            .count()
    };
    // A favourite weighs ×2 in a weighted slot, ×0.8 in a random one.
    let (weighted, random) = (count(0), count(WEIGHTED_SHOP_SLOTS));
    assert!(weighted as f64 > random as f64 * 1.8, "Dark Orb: {weighted} weighted, {random} random");
}

#[test]
fn archetype_sigils_wait_for_a_card_of_theirs() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    assert!(!s.affinity(&db, &data).unwrap().offerable().contains(&"harpies_of_a_feather".to_string()));
    assert!(s.affinity(&db, &data).unwrap().offerable().contains(&"magicians_bond".to_string()));
    s.trunk.insert(id(&db, "Harpie Lady"), 1);
    assert!(s.affinity(&db, &data).unwrap().offerable().contains(&"harpies_of_a_feather".to_string()));
}

#[test]
fn sigils_naming_cards_wait_for_them() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &[("Celtic Guardian", 20)]);
    let base = |s: &SaveData| s.affinity(&db, &data).unwrap().offer_weights(&["black_chaos_rite".into()], &Default::default(), 1.0, false)["black_chaos_rite"].base;
    assert_eq!(base(&s), NOT_OWNED);
    s.trunk.insert(id(&db, "Dark Magician"), 1);
    assert_eq!(base(&s), NOT_OWNED, "it needs both");
    s.trunk.insert(id(&db, "Dark Magician of Chaos"), 1);
    assert_eq!(base(&s), 1.0);
}

#[test]
fn healing_weighs_more_at_low_lp() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    let w = |s: &SaveData| {
        s.affinity(&db, &data).unwrap().offer_weights(&["jade_pendant".into(), "healing_spring".into(), "broken_seal".into()], &Default::default(), 1.0, false)
    };
    assert_eq!(w(&s)["jade_pendant"].base, 1.0, "full LP");
    s.rogue.as_mut().unwrap().lp = 0;
    assert_eq!(w(&s)["jade_pendant"].base, 1.0 + LOW_LP_SLOPE);
    assert_eq!(w(&s)["healing_spring"].base, 1.0 + LOW_LP_SLOPE);
    assert_eq!(w(&s)["broken_seal"].base, 1.0, "not healing");
    s.rogue.as_mut().unwrap().lp = 4000;
    assert_eq!(w(&s)["jade_pendant"].base, 2.0, "half the limit missing");
    // At a fixed starting LP, healing between duels does nothing.
    s.rogue.as_mut().unwrap().sigils.push("glass_shard".into());
    assert_eq!(w(&s)["jade_pendant"].base, 1.0);
    assert_eq!(w(&s)["healing_spring"].base, 2.0, "healing in the duel still counts");
}

#[test]
fn coin_sigils_weigh_triple_in_the_first_shops() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    // Enough coins that its price doesn't count (the early-price rule).
    s.coins = 1000;
    let aff = s.affinity(&db, &data).unwrap();
    let base = |round: u32, shop: bool| {
        aff.at_shop(round, &BTreeMap::new()).offer_weights(&["phoenix_iou".into()], &Default::default(), 1.0, shop)["phoenix_iou"].base
    };
    assert_eq!(base(1, true), ECONOMY_BOOST);
    assert_eq!(base(ECONOMY_SHOPS, true), ECONOMY_BOOST);
    assert_eq!(base(ECONOMY_SHOPS + 1, true), 1.0);
    assert_eq!(base(1, false), 1.0, "shops only");
}

#[test]
fn shop_sigils_weigh_double_whatever_the_run() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    s.coins = 1000;
    let keys: Vec<String> = ["treasure_map", "relic_picker", "golden_receipt"].map(String::from).to_vec();
    let w = |s: &SaveData, round: u32, skipped: bool| {
        let skips: BTreeMap<String, u32> = if skipped { [("treasure_map".to_string(), 2)].into() } else { BTreeMap::new() };
        s.affinity(&db, &data).unwrap().at_shop(round, &skips).offer_weights(&keys, &Default::default(), 1.0, true)
    };
    let x = w(&s, ECONOMY_SHOPS + 1, false);
    assert_eq!(x["treasure_map"], OfferWeight { base: SHOP_RELIC_WEIGHT, boost: 1.0, giver: false });
    assert_eq!(x["relic_picker"].total(), SHOP_RELIC_WEIGHT);
    assert_eq!(x["golden_receipt"].total(), SHOP_RELIC_WEIGHT);
    // A coin sigil among them is still triple in the first shops.
    assert_eq!(w(&s, 1, false)["golden_receipt"].total(), SHOP_RELIC_WEIGHT * ECONOMY_BOOST);
    // Skipping one doesn't lower it.
    assert_eq!(w(&s, ECONOMY_SHOPS + 1, true)["treasure_map"].total(), SHOP_RELIC_WEIGHT);
    assert!(data.weights.shop.len() >= 12);
}

#[test]
fn family_sigils_weigh_their_deck_cards() {
    let db = db();
    let data = data();
    let base = |names: &[(&str, usize)]| {
        let s = yugi_save(&db, &data, names);
        let aff = s.affinity(&db, &data).unwrap();
        (aff.details("harpie_feather").1, aff.offer_weights(&["harpie_feather".into()], &Default::default(), 1.0, false)["harpie_feather"])
    };
    let (n, w) = base(&[("Celtic Guardian", 20)]);
    assert_eq!(n, 0);
    assert_eq!(w.base, FAMILY_BASE);
    assert_eq!(w.boost, 1.0, "not dead: the base already counts its cards");
    let (n, w) = base(&[("Harpie Lady", 3), ("Celtic Guardian", 17)]);
    assert_eq!(n, 3);
    assert_eq!(w.base, FAMILY_BASE + 3.0 * FAMILY_PER_CARD);
    let (_, w) = base(&[("Harpie Lady", 3), ("Harpie Lady 1", 3), ("Harpie Lady 2", 3), ("Harpie Lady 3", 3), ("Celtic Guardian", 8)]);
    assert_eq!(w.base, FAMILY_CAP);
}

#[test]
fn broken_limiter_follows_the_most_copies_of_a_card() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &[("Dark Magician", 3), ("Mystical Elf", 3)]);
    let base = |s: &SaveData| s.affinity(&db, &data).unwrap().offer_weights(&["broken_limiter".into()], &Default::default(), 1.0, false)["broken_limiter"].base;
    assert_eq!(base(&s), 1.0, "3 copies");
    s.trunk.insert(id(&db, "Mystical Elf"), 1);
    assert_eq!(base(&s), 2.0, "4 copies, Deck and trunk together");
    s.trunk.insert(id(&db, "Mystical Elf"), 2);
    assert_eq!(base(&s), 3.0);
    s.trunk.insert(id(&db, "Mystical Elf"), 20);
    assert_eq!(base(&s), BOOST_CAP);
}

#[test]
fn a_fusion_deck_finds_polymerization_more_often() {
    let db = db();
    let data = data();
    let fusion = |names: &[(&str, usize)]| yugi_save(&db, &data, names).affinity(&db, &data).unwrap().fusion_deck();
    // 2 Fusion Monsters and 3 cards naming Polymerization: 5.
    assert!(fusion(&[("Flame Swordsman", 1), ("Gaia the Dragon Champion", 1), ("Fusion Sage", 3), ("Celtic Guardian", 15)]));
    // Polymerization itself doesn't count.
    assert!(!fusion(&[("Flame Swordsman", 1), ("Gaia the Dragon Champion", 1), ("Fusion Sage", 2), ("Polymerization", 3), ("Celtic Guardian", 13)]));
    // One Fusion Monster isn't enough.
    assert!(!fusion(&[("Flame Swordsman", 1), ("Fusion Sage", 3), ("Celtic Guardian", 16)]));
    // Over many shops, Polymerization shows up more for the fusion Deck.
    let shops_with_poly = |names: &[(&str, usize)]| {
        let s = yugi_save(&db, &data, names);
        let aff = s.affinity(&db, &data).unwrap();
        (0..300u64).filter(|&seed| ShopOffer::roll_guided(&db, &data, None, &aff, false, seed).cards.iter().any(|c| c.0 == POLYMERIZATION)).count()
    };
    let with = shops_with_poly(&[("Flame Swordsman", 1), ("Gaia the Dragon Champion", 1), ("Fusion Sage", 3), ("Celtic Guardian", 15)]);
    let without = shops_with_poly(&[("Flame Swordsman", 1), ("Fusion Sage", 3), ("Celtic Guardian", 16)]);
    assert!(with > without, "{with} vs {without}");
}

#[test]
fn coins_kept_raise_the_chance_of_a_deck_for_sale() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    let chance = |s: &SaveData| s.affinity(&db, &data).unwrap().deck_chance();
    assert_eq!(chance(&s), DECK_BASE_CHANCE);
    s.rogue.as_mut().unwrap().coins_left_shop = 1000;
    assert!((chance(&s) - 0.12).abs() < 1e-9, "1 point per 100 coins");
    s.rogue.as_mut().unwrap().coins_left_shop = 5000;
    assert_eq!(chance(&s), DECK_MAX_CHANCE);
    assert_eq!(Affinity::none(&data).deck_chance(), 0.0);

    // The coins held as the next duel starts are the ones that count.
    s.coins = 700;
    s.rogue.as_mut().unwrap().coins_left_shop = 0;
    s.rogue.as_mut().unwrap().shop = Some(ShopOffer::default());
    s.begin_rogue_duel(&db, &data, 1);
    assert_eq!(s.rogue.as_ref().unwrap().coins_left_shop, 700);

    // At 20%, some shops in 200 sell a deck; with no coins to pay, none.
    s.coins = 1000;
    s.rogue.as_mut().unwrap().coins_left_shop = 5000;
    let decks = |s: &SaveData| {
        let aff = s.affinity(&db, &data).unwrap();
        (0..200u64).filter(|&seed| ShopOffer::roll_guided(&db, &data, None, &aff, false, seed).deck.is_some()).count()
    };
    let n = decks(&s);
    assert!((20..=60).contains(&n), "{n} of 200");
    s.coins = 0;
    assert_eq!(decks(&s), 0);
}

#[test]
fn a_started_fusion_wants_its_other_pieces() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    // Rallying Banner: Veteran's Might, Underdog's Emblem and Twin Banner.
    let base = |s: &SaveData| s.affinity(&db, &data).unwrap().offer_weights(&["underdogs_emblem".into()], &Default::default(), 1.0, false)["underdogs_emblem"].base;
    assert_eq!(base(&s), 1.0);
    s.rogue.as_mut().unwrap().sigils.push("veterans_might".into());
    assert_eq!(base(&s), FUSION_PIECE_BOOST);
}

#[test]
fn unbought_sigils_weigh_half_for_two_restocks() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    s.coins = 1000;
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.shop = Some(ShopOffer::roll(&db, &data, &run.sigils, 3));
    let first: Vec<String> = run.shop.as_ref().unwrap().sigils.iter().map(|(x, _)| x.clone()).collect();
    s.buy_offer_sigil(&data, 0).unwrap();
    s.reroll_shop(&db, &data, 4).unwrap();
    let skips = &s.rogue.as_ref().unwrap().sigil_skips;
    assert!(!skips.contains_key(&first[0]), "bought");
    for x in &first[1..] {
        assert_eq!(skips.get(x), Some(&SKIP_VISITS), "{x}");
    }
    let aff = s.affinity(&db, &data).unwrap();
    let w = aff.offer_weights(&first[1..2], &Default::default(), 1.0, true);
    assert_eq!(w[&first[1]].base, SKIPPED);
    // Two more restocks and it is forgotten (unless offered again).
    let run = s.rogue.as_mut().unwrap();
    run.note_skipped(None);
    assert_eq!(run.sigil_skips.get(&first[1]), Some(&1));
    run.note_skipped(None);
    assert!(!run.sigil_skips.contains_key(&first[1]));
}

#[test]
fn shop_singles_follow_the_deck() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &MAGICIANS);
    let aff = s.affinity(&db, &data).unwrap();
    let cards = db.ids();
    let m = aff.card_multipliers(&cards);
    assert!(m.values().all(|v| (DEAD_CARD..=CARD_BOOST_CAP).contains(v)));
    let spellcaster = id(&db, "Magician of Faith");
    let fish = id(&db, "Fiend Kraken");
    assert!(m[&spellcaster] > 2.0, "a Spellcaster: {}", m[&spellcaster]);
    assert_eq!(m[&fish], DEAD_CARD, "an Aqua WATER monster");
}

#[test]
fn guidance_leans_to_the_decks_card_types() {
    let db = db();
    let data = data();
    let s = yugi_save(&db, &data, &MAGICIANS);
    let aff = s.affinity(&db, &data).unwrap();
    let cat = aff.category_multipliers();
    assert!(cat["Spellcaster"] > 2.5, "{cat:?}");
    assert_eq!(cat["darkmagician"], 7.5, "Dark Magician cards: an archetype's ceiling");
    assert_eq!(cat["Dragon"], DEAD_CARD);
    assert_eq!(cat["monster_removal"], 2.0, "removal: flat, whatever the Deck");
    let count = |aff: &Affinity| -> usize {
        (0..400u64)
            .map(|seed| roll_guidance(&db, &data, aff, seed))
            .filter(|g| g.iter().any(|g| g.category.as_deref() == Some("Spellcaster")))
            .count()
    };
    let weighted = count(&aff);
    let flat = count(&Affinity::neutral(&data, &[]));
    assert!(weighted > flat, "Spellcaster guidance: {weighted} weighted, {flat} flat");
}

#[test]
fn every_yugi_shop_sells_his_own_pack() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    s.coins = 1000;
    let aff = s.affinity(&db, &data).unwrap();
    for seed in 0..20 {
        let o = ShopOffer::roll_guided(&db, &data, None, &aff, false, seed);
        assert_eq!(o.pack_sets.last().map(String::as_str), Some("YAMI-YUGI"), "seed {seed}");
    }
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.shop = Some(ShopOffer::roll_guided(&db, &data, None, &aff, false, 1));
    let last = SHOP_PACKS - 1;
    let pack = s.buy_offer_pack(&db, &data, last, 2).unwrap();
    assert_eq!(pack.set, "YAMI-YUGI", "it can be bought");
}

#[test]
fn a_won_duel_rolls_a_weighted_shop() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    let st = DuelStats::default();
    s.record_rogue_result(true, &Scorecard::default(), &st, &db, &data, 9);
    let run = s.rogue.as_ref().unwrap();
    let shop = run.shop.as_ref().expect("a shop after the win");
    assert_eq!(shop.pack_sets.last().map(String::as_str), Some("YAMI-YUGI"));
    assert!(shop.sigils.iter().all(|(x, _)| s.affinity(&db, &data).unwrap().offerable().contains(x)));
}


/// Upstream's early-price rule: in the first shops, a sigil costing more
/// than the coins held + 50 weighs half.
#[test]
fn pricey_sigils_weigh_half_in_the_first_shops() {
    let db = db();
    let data = data();
    let mut s = yugi_save(&db, &data, &MAGICIANS);
    let price = data.sigil("phoenix_iou").unwrap().price;
    let base = |s: &SaveData, round: u32| {
        let aff = s.affinity(&db, &data).unwrap();
        aff.at_shop(round, &BTreeMap::new()).offer_weights(&["phoenix_iou".into()], &Default::default(), 1.0, true)["phoenix_iou"].base
    };
    s.coins = price - EARLY_SLACK - 1;
    assert_eq!(base(&s, 1), ECONOMY_BOOST * PRICEY);
    s.coins = price - EARLY_SLACK;
    assert_eq!(base(&s, 1), ECONOMY_BOOST);
    s.coins = 0;
    assert_eq!(base(&s, ECONOMY_SHOPS + 1), 1.0, "past the first shops");
}
