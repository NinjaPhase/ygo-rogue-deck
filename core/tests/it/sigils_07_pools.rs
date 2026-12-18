//! Rogue: the shop stock sigils (ygo-rogue-duelist's archetype stock
//! relics, Prospector's Lens and Structured Approach).

use duel_core::card::{Rarity, SetKind};
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const EXODIA: CardId = 33396948;
const DESTINY_BOARD: CardId = 94212438;
const FINAL_COUNTDOWN: CardId = 95308449;
const ROBOYAROU: CardId = 38916461;
const SUPER_ROBOYAROU: CardId = 1412158;
const SUPER_ROBOLADY: CardId = 75923050;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A save in the shop after round 1, holding `sigils`, the cards `pool` and
/// `coins`, its shop rolled with `seed`.
fn shop_with(db: &CardDb, data: &RogueData, sigils: &[&str], pool: &[CardId], coins: u32, seed: u64) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.coins = coins;
    for &id in pool {
        *s.trunk.entry(id).or_insert(0) += 1;
    }
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.stage = Stage::Ready;
    run.sigils = sigils.iter().map(|x| x.to_string()).collect();
    let offer = {
        let aff = s.affinity(db, data).unwrap();
        ShopOffer::roll_guided(db, data, None, &aff, false, seed)
    };
    s.rogue.as_mut().unwrap().shop = Some(offer);
    s
}

fn offer(s: &SaveData) -> &ShopOffer {
    s.shop_offer().unwrap()
}

/// The cards the sigils put in stock, with their sigil.
fn extras(o: &ShopOffer) -> Vec<(CardId, String)> {
    (o.stock_len()..o.cards.len()).map(|i| (o.cards[i].0, o.card_sigil(i).unwrap().to_string())).collect()
}

/// A [`RunEffect::ShopStock`] sigil's pool.
fn pool_of(data: &RogueData, id: &str) -> Vec<CardId> {
    match &data.sigil(id).unwrap().run[0] {
        RunEffect::ShopStock { cards, missing_first, .. } => cards.iter().chain(missing_first).copied().collect(),
        e => panic!("{id}: {e:?}"),
    }
}

/// Sigil `id` adds exactly one card to every shop and reroll, from its
/// pool, each passing `fits`; without it the shop has only its own stock.
fn adds_one_from_pool(id: &str, fits: impl Fn(&CardData) -> bool) {
    let (db, data) = (db(), data());
    let pool = pool_of(&data, id);
    assert!(!pool.is_empty());
    for &c in &pool {
        let card = db.get(c).unwrap_or_else(|| panic!("{id}: {c} not in cards.db"));
        assert!(fits(card), "{id}: {} doesn't fit", card.name);
    }
    for seed in 0..20 {
        let mut s = shop_with(&db, &data, &[id], &[], 1000, seed);
        let o = offer(&s);
        assert_eq!(o.stock_len(), SHOP_CARDS);
        let x = extras(o);
        assert_eq!(x.len(), 1, "{id}: one more card");
        assert_eq!(x[0].1, id);
        assert!(pool.contains(&x[0].0));
        // The same in a reroll.
        s.reroll_shop(&db, &data, seed + 100).unwrap();
        let x = extras(offer(&s));
        assert_eq!(x.len(), 1, "{id}: a reroll adds one too");
        assert!(pool.contains(&x[0].0));
    }
    let s = shop_with(&db, &data, &[], &[], 1000, 1);
    assert!(extras(offer(&s)).is_empty(), "no sigil, no extra card");
}

/// Upstream: `archetype_stock` (campaign_expansion.py restock): one
/// `rng.choice` from the relic's pool (archetype_relics.matches) in every
/// shop and reroll, after the ten singles. Here the same, from the pool
/// as kept in the sigil data (the cards also in cards.db).
#[test]
fn archfiend_contract_stocks_an_archfiend_card() {
    // Upstream: "archfiend" in the name or the Archfiend set code (0x45:
    // Summoned Skull, Lesser Fiend...).
    adds_one_from_pool("archfiend_contract", |_| true);
    let (db, data) = (db(), data());
    let names: Vec<String> = pool_of(&data, "archfiend_contract").iter().map(|&c| db.get(c).unwrap().name.clone()).collect();
    assert!(names.iter().any(|n| n == "Summoned Skull") && names.iter().any(|n| n == "Archfiend Soldier"));
}

#[test]
fn archfiend_contract_card_is_bought_at_the_card_price() {
    let (db, data) = (db(), data());
    let mut s = shop_with(&db, &data, &["archfiend_contract"], &[], 1000, 3);
    let i = offer(&s).stock_len();
    let (id, rarity, _) = offer(&s).cards[i];
    assert_eq!(s.buy_offer_card(&db, &data, i), Ok(id));
    assert_eq!(s.coins, 1000 - card_price(rarity));
    assert!(s.in_trunk(id) >= 1);
    assert_eq!(s.buy_offer_card(&db, &data, i), Err(ShopError::SoldOut));
}

/// Upstream: `shackles_stock`: the Forbidden One pieces the card pool lacks;
/// with all five, the Exodia shop category's other cards.
#[test]
fn legendary_shackles_offers_a_missing_piece_then_support() {
    let (db, data) = (db(), data());
    let RunEffect::ShopStock { missing_first: pieces, cards: support, .. } = &data.sigil("legendary_shackles").unwrap().run[0] else { panic!() };
    assert_eq!(pieces.len(), 5);
    for seed in 0..10 {
        let s = shop_with(&db, &data, &["legendary_shackles"], &[], 1000, seed);
        assert!(pieces.contains(&extras(offer(&s))[0].0), "no pieces owned: a piece");
        // Four owned: always the fifth.
        let s = shop_with(&db, &data, &["legendary_shackles"], &pieces[1..], 1000, seed);
        assert_eq!(extras(offer(&s))[0].0, pieces[0]);
        // All five: support, never a piece.
        let s = shop_with(&db, &data, &["legendary_shackles"], pieces, 1000, seed);
        let x = extras(offer(&s))[0].0;
        assert!(support.contains(&x) && !pieces.contains(&x));
    }
    assert!(pieces.contains(&EXODIA));
}

#[test]
fn toon_world_stocks_a_toon_card() {
    adds_one_from_pool("toon_world", |c| c.name.contains("Toon") || c.name == "Comic Hand");
}

/// Upstream: Fusion support always; a Fusion Monster only while the card
/// pool holds one of its materials (`fusion_offerable`: a name in quotes
/// on its material line, or a monster of the Type it names).
#[test]
fn fusion_chamber_offers_fusions_you_have_a_material_for() {
    let (db, data) = (db(), data());
    let mut saw = false;
    for seed in 0..300 {
        let s = shop_with(&db, &data, &["fusion_chamber"], &[], 1000, seed);
        let x = extras(offer(&s));
        assert_eq!(x.len(), 1);
        assert!(!db.get(x[0].0).unwrap().is_extra_deck(), "no materials owned: no Fusion Monster");
        let s = shop_with(&db, &data, &["fusion_chamber"], &[ROBOYAROU], 1000, seed);
        let id = extras(offer(&s))[0].0;
        let c = db.get(id).unwrap();
        if c.is_extra_deck() {
            assert!([SUPER_ROBOYAROU, SUPER_ROBOLADY].contains(&id), "only the Fusions Roboyarou is a material for: {}", c.name);
            saw = true;
        }
    }
    assert!(saw, "Super Roboyarou offered once Roboyarou is owned");
}

#[test]
fn amazoness_standard_stocks_amazoness_cards() {
    adds_one_from_pool("amazoness_standard", |c| c.name.contains("Amazoness") || c.name == "Dramatic Rescue");
}

#[test]
fn necrovalley_tablet_stocks_gravekeeper_cards() {
    let support = ["Necrovalley", "Royal Tribute", "Rite of Spirit", "Charm of Shabti", "A Cat of Ill Omen", "An Owl of Luck"];
    adds_one_from_pool("necrovalley_tablet", |c| c.name.starts_with("Gravekeeper's") || support.contains(&c.name.as_str()));
}

#[test]
fn harpie_feather_stocks_harpie_cards() {
    let support = ["Birdface", "Elegant Egotist", "Cyber Shield", "Triangle Ecstasy Spark"];
    adds_one_from_pool("harpie_feather", |c| c.name.contains("Harpie") || support.contains(&c.name.as_str()));
}

/// Upstream: the STARTER_CARD relics (Scorpion Emblem, Ninja Scroll,
/// Guardian Arsenal, Destiny Hourglass) add 1 card of their pool to the
/// card pool when acquired (`acquire_relic`), not as a starting relic,
/// drawn by card rarity weight. Here: the same (bought, or taken from
/// Relic Picker's offer).
fn buying_adds_one_pool_card(id: &str) {
    let (db, data) = (db(), data());
    let pool = pool_of(&data, id);
    let mut s = shop_with(&db, &data, &[], &[], 1000, 1);
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().sigils = vec![(id.to_string(), false)];
    let before: u32 = s.trunk.values().sum();
    s.buy_offer_sigil(&data, 0).unwrap();
    let got = &offer(&s).sigil_cards;
    assert_eq!(got.len(), 1, "{id}: one card");
    assert!(pool.contains(&got[0]));
    assert_eq!(s.trunk.values().sum::<u32>(), before + 1);
    assert!(s.in_trunk(got[0]) >= 1);
}

#[test]
fn a_pool_sigil_from_relic_picker_brings_a_card_too() {
    let (db, data) = (db(), data());
    let pool = pool_of(&data, "ninja_scroll");
    let mut s = shop_with(&db, &data, &[], &[], 0, 1);
    let run = s.rogue.as_mut().unwrap();
    run.add_sigil(&data, "relic_picker");
    s.prepare_run(&db, &data);
    s.rogue.as_mut().unwrap().pending[0].options[0] = "ninja_scroll".into();
    let before: u32 = s.trunk.values().sum();
    s.take_offered_sigil(&db, &data, "ninja_scroll").unwrap();
    assert_eq!(s.trunk.values().sum::<u32>(), before + 1);
    assert!(s.trunk.keys().any(|id| pool.contains(id)));
}

#[test]
fn scorpion_emblem_stocks_dark_scorpions_and_brings_one() {
    adds_one_from_pool("scorpion_emblem", |c| c.name.contains("Dark Scorpion") || c.name == "Don Zaloog");
    buying_adds_one_pool_card("scorpion_emblem");
}

#[test]
fn ninja_scroll_stocks_ninjas_and_brings_one() {
    adds_one_from_pool("ninja_scroll", |c| (c.is_monster() && c.name.contains("Ninja")) || c.name.starts_with("Ninjitsu Art") || c.name == "Fuhma Shuriken");
    buying_adds_one_pool_card("ninja_scroll");
}

#[test]
fn guardian_arsenal_stocks_guardians_and_brings_one() {
    adds_one_from_pool("guardian_arsenal", |c| c.name.starts_with("Guardian ") || c.name.contains(" - ") || c.name == "Arsenal Summoner");
    buying_adds_one_pool_card("guardian_arsenal");
}

#[test]
fn union_dock_stocks_union_cards() {
    adds_one_from_pool("union_dock", |c| c.subtypes.contains(&duel_core::card::Subtype::Union) || c.text.contains("Union") || c.name.contains("Cannon") || c.name.contains("Tank") || c.name.contains("Union") || ["Combination Attack", "Frontline Base"].contains(&c.name.as_str()));
}

#[test]
fn ocean_relic_stocks_umi_cards() {
    adds_one_from_pool("ocean_relic", |c| c.name == "Umi" || c.text.contains("\"Umi\"") || c.name == "Ocean Dragon Lord - Neo-Daedalus");
}

#[test]
fn evolution_tablet_stocks_lv_cards() {
    let support = ["Level Up!", "The Graveyard in the Fourth Dimension", "Horus' Servant"];
    adds_one_from_pool("evolution_tablet", |c| c.name.contains(" LV") || support.contains(&c.name.as_str()));
}

/// Upstream: `destiny_stock`: the Destiny Board and Spirit Message pieces
/// the card pool lacks come first, in the shop and when acquired; with all
/// five, the whole pool (Final Countdown too).
#[test]
fn destiny_hourglass_offers_missing_pieces_first() {
    let (db, data) = (db(), data());
    adds_one_from_pool("destiny_hourglass", |c| c.name.starts_with("Spirit Message") || c.name == "Destiny Board" || c.name == "Final Countdown");
    let RunEffect::ShopStock { missing_first: pieces, .. } = &data.sigil("destiny_hourglass").unwrap().run[0] else { panic!() };
    assert_eq!(pieces.len(), 5);
    assert!(!pieces.contains(&FINAL_COUNTDOWN) && pieces.contains(&DESTINY_BOARD));
    let mut countdown = false;
    for seed in 0..40 {
        let s = shop_with(&db, &data, &["destiny_hourglass"], &pieces[1..], 1000, seed);
        assert_eq!(extras(offer(&s))[0].0, pieces[0], "the one missing piece");
        let s = shop_with(&db, &data, &["destiny_hourglass"], pieces, 1000, seed);
        countdown |= extras(offer(&s))[0].0 == FINAL_COUNTDOWN;
    }
    assert!(countdown, "with every piece, Final Countdown too");
    // Bought: the missing piece.
    let mut s = shop_with(&db, &data, &[], &pieces[1..], 1000, 1);
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().sigils = vec![("destiny_hourglass".to_string(), false)];
    s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(offer(&s).sigil_cards, vec![pieces[0]]);
    buying_adds_one_pool_card("destiny_hourglass");
}

#[test]
fn ritual_dagger_stocks_ritual_cards() {
    adds_one_from_pool("ritual_dagger", |c| c.subtypes.contains(&duel_core::card::Subtype::Ritual));
}

#[test]
fn stock_sigils_bought_without_on_buy_bring_no_card() {
    let (db, data) = (db(), data());
    let mut s = shop_with(&db, &data, &[], &[], 1000, 1);
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().sigils = vec![("archfiend_contract".to_string(), false)];
    s.buy_offer_sigil(&data, 0).unwrap();
    assert!(offer(&s).sigil_cards.is_empty() && s.trunk.is_empty());
}

#[test]
fn stock_sigils_stack() {
    let (db, data) = (db(), data());
    let s = shop_with(&db, &data, &["toon_world", "ritual_dagger", "prospectors_lens"], &[], 1000, 4);
    let from: Vec<String> = extras(offer(&s)).into_iter().map(|(_, s)| s).collect();
    assert_eq!(from, ["toon_world", "ritual_dagger", "prospectors_lens"]);
}

/// Upstream: `prospector_lens`: per copy, 1 more card of the eligible
/// stock that is an Ultra Rare (card_rarity.ULTRA or an Ultra Rare
/// printing), not already in stock. Here: a card printed as an Ultra Rare
/// in a pack on sale, sold as that Ultra Rare.
#[test]
fn prospectors_lens_stocks_an_ultra_rare() {
    let (db, data) = (db(), data());
    for seed in 0..20 {
        let mut s = shop_with(&db, &data, &["prospectors_lens"], &[], 1000, seed);
        let o = offer(&s);
        let x = extras(o);
        assert_eq!(x.len(), 1);
        let i = o.stock_len();
        let (id, rarity, _) = o.cards[i];
        assert_eq!(rarity, Rarity::Ultra);
        let set = db.set(o.card_set(i).unwrap()).unwrap();
        assert!(set.kind == SetKind::Pack && set.cards.contains(&(id, Rarity::Ultra)));
        assert!(!o.cards[..i].iter().any(|c| c.0 == id), "not one already in stock");
        assert_eq!(s.buy_offer_card(&db, &data, i), Ok(id));
        assert_eq!(s.coins, 1000 - card_price(Rarity::Ultra));
    }
}

/// Upstream: the shop offers a preconstructed deck with a chance of 2%
/// plus 0.01% per coin kept when leaving the last shop (at most 20%);
/// Structured Approach makes it at least 20%. A deck the player can't pay
/// for is rolled but not offered. Here: the same, drawn from the TCG
/// Starter and Structure Decks in cards.db, for upstream's 200 coins.
/// (The coins' chance is tested in offer_weights.rs.)
#[test]
fn structured_approach_offers_a_deck_one_shop_in_five() {
    let (db, data) = (db(), data());
    let runs = 400;
    let decks = (0..runs).filter(|&seed| offer(&shop_with(&db, &data, &["structured_approach"], &[], 1000, seed)).deck.is_some()).count();
    assert!((50..=110).contains(&decks), "{decks} of {runs}");
    // Without it, no coins kept: 2%.
    let plain = (0..runs).filter(|&seed| offer(&shop_with(&db, &data, &[], &[], 1000, seed)).deck.is_some()).count();
    assert!(plain <= 20, "{plain} of {runs}");
    assert!(
        (0..100).all(|seed| offer(&shop_with(&db, &data, &["structured_approach"], &[], DECK_PRICE - 1, seed)).deck.is_none()),
        "not when it can't be paid for"
    );
}

#[test]
fn structured_approach_deck_is_bought_whole() {
    let (db, data) = (db(), data());
    let seed = (0..).find(|&seed| offer(&shop_with(&db, &data, &["structured_approach"], &[], 1000, seed)).deck.is_some()).unwrap();
    let mut s = shop_with(&db, &data, &["structured_approach"], &[], 1000, seed);
    let code = offer(&s).deck.clone().unwrap().0;
    let set = db.set(&code).unwrap();
    assert_eq!(set.kind, SetKind::Deck);
    let cards = s.buy_offer_deck(&db, &data).unwrap();
    assert_eq!(cards.len(), set.cards.len());
    assert_eq!(s.coins, 1000 - DECK_PRICE);
    assert_eq!(s.trunk.values().sum::<u32>() as usize, set.cards.len());
    assert_eq!(offer(&s).deck, Some((code, true)));
    assert_eq!(s.buy_offer_deck(&db, &data), Err(ShopError::SoldOut));
}

#[test]
fn shops_saved_before_sigil_stock_still_load() {
    let (db, data) = (db(), data());
    let s = shop_with(&db, &data, &["toon_world"], &[], 1000, 2);
    let mut v = serde_json::to_value(offer(&s)).unwrap();
    for k in ["card_from", "deck", "seed", "sigil_cards"] {
        v.as_object_mut().unwrap().remove(k);
    }
    let old: ShopOffer = serde_json::from_value(v).unwrap();
    assert_eq!(old.stock_len(), old.cards.len(), "an old shop's cards are all its own");
    assert!(old.deck.is_none());
}

/// Upstream: archetype (family) relics are never offered before the card
/// pool holds one of their cards (`has_member`). Here a stock sigil that
/// `weights.json` has no list for yet goes by its stock's cards.
#[test]
fn stock_sigils_wait_for_a_card_of_theirs() {
    let (db, data) = (db(), data());
    let toon = pool_of(&data, "toon_world")[0];
    let s = shop_with(&db, &data, &[], &[], 0, 1);
    let opts = s.affinity(&db, &data).unwrap().offerable();
    assert!(!opts.iter().any(|x| x == "toon_world"));
    assert!(opts.iter().any(|x| x == "prospectors_lens"), "not a stock pool sigil");
    let s = shop_with(&db, &data, &[], &[toon], 0, 1);
    assert!(s.affinity(&db, &data).unwrap().offerable().iter().any(|x| x == "toon_world"));
    // Legendary Shackles counts its Exodia pieces.
    let s = shop_with(&db, &data, &[], &[EXODIA], 0, 1);
    assert!(s.affinity(&db, &data).unwrap().offerable().iter().any(|x| x == "legendary_shackles"));
}
