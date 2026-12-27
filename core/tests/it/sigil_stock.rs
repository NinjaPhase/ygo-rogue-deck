//! The sigils that add a card to every shop's stock (`RunEffect::ShopStock`):
//! Fusion Chamber, Evolution Tablet, Union Dock, Ninja Scroll, Legendary
//! Shackles and Harpie Feather.

use std::collections::BTreeSet;

use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
/// (Oblivion Fusion Destruction, Archfiend Contract, Toon World ... too.)
const STOCKING: [&str; 16] = [
    "oblivion_fusion_destruction",
    "archfiend_contract",
    "toon_world",
    "amazoness_standard",
    "necrovalley_tablet",
    "scorpion_emblem",
    "guardian_arsenal",
    "ocean_relic",
    "destiny_hourglass",
    "ritual_dagger",
    "fusion_chamber", "evolution_tablet", "union_dock", "ninja_scroll", "legendary_shackles", "harpie_feather",
];
const BEWD: CardId = 89631139;
const SILVER_FANG: CardId = 90357090;

fn world() -> (CardDb, RogueData) {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
    let mut data = RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap();
    data.gate(&db);
    (db, data)
}

/// A run between duels whose card pool is `deck` and whose sigil is `sigil`.
fn save(db: &CardDb, data: &RogueData, sigil: &str, deck: &[CardId]) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.choose_character(data, "yami_yugi", 0).unwrap();
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    run.sigils = vec![sigil.to_string()];
    s.deck = deck.to_vec();
    s.extra.clear();
    s.trunk.clear();
    s
}

/// What `sigil` put in each of 40 new shops and 40 rerolled ones: 1 card.
fn stocked(db: &CardDb, data: &RogueData, s: &SaveData, sigil: &str) -> BTreeSet<CardId> {
    let aff = s.affinity(db, data).unwrap();
    let mut out = BTreeSet::new();
    for seed in 0..40 {
        for shop in [ShopOffer::roll_guided(db, data, None, &aff, true, seed), ShopOffer::roll_reroll(db, data, None, &aff, seed)] {
            let from: Vec<CardId> = shop.cards.iter().zip(&shop.card_from).filter(|(_, f)| f.as_deref() == Some(sigil)).map(|(c, _)| c.0).collect();
            assert_eq!(from.len(), 1, "{sigil}, shop {seed}");
            out.insert(from[0]);
        }
    }
    out
}

#[test]
fn every_card_they_stock_works() {
    let (db, data) = world();
    for id in STOCKING {
        let sigil = data.sigil(id).unwrap();
        assert!(sigil.implemented, "{id} is offered");
        let cards = sigil.cards_brought();
        assert!(!cards.is_empty());
        for c in cards {
            let card = db.get(c).unwrap_or_else(|| panic!("{id}: no card {c}"));
            assert!(!card.unimplemented && !db.is_gx(c), "{id}: {}", card.name);
        }
    }
}

#[test]
fn each_shop_and_reroll_has_one_more_card_from_their_pool() {
    let (db, data) = world();
    for id in ["evolution_tablet", "union_dock", "ninja_scroll", "harpie_feather"] {
        let s = save(&db, &data, id, &[SILVER_FANG; 20]);
        let pool: BTreeSet<CardId> = data.sigil(id).unwrap().cards_brought().into_iter().collect();
        let seen = stocked(&db, &data, &s, id);
        assert!(seen.is_subset(&pool), "{id}");
        assert!(seen.len() >= 5, "{id}: random ones, {seen:?}");
    }
}

#[test]
fn fusion_chamber_stocks_only_fusions_you_own_a_material_of() {
    let (db, data) = world();
    let fusions = |deck: &[CardId]| -> BTreeSet<String> {
        let s = save(&db, &data, "fusion_chamber", deck);
        let seen = stocked(&db, &data, &s, "fusion_chamber");
        assert!(seen.iter().any(|&c| !db.get(c).unwrap().is_extra_deck()), "support cards");
        seen.into_iter().map(|c| db.get(c).unwrap()).filter(|c| c.is_extra_deck()).map(|c| c.name.clone()).collect()
    };
    let owned: Vec<&CardData> = vec![db.get(BEWD).unwrap()];
    let with = fusions(&[BEWD; 20]);
    assert!(!with.is_empty(), "Blue-Eyes Ultimate Dragon and the like");
    for name in &with {
        assert!(has_fusion_material(db.get(db.find_by_name(name).unwrap()).unwrap(), owned.iter().copied()), "{name}");
    }
    assert!(!fusions(&[SILVER_FANG; 20]).contains("Blue-Eyes Ultimate Dragon"));
}

#[test]
fn cards_owned_at_the_copy_limit_arent_stocked() {
    let (db, data) = world();
    let pool = data.sigil("harpie_feather").unwrap().cards_brought();
    let elegant = db.find_by_name("Elegant Egotist").unwrap();
    assert!(stocked(&db, &data, &save(&db, &data, "harpie_feather", &[SILVER_FANG]), "harpie_feather").contains(&elegant));
    let seen = stocked(&db, &data, &save(&db, &data, "harpie_feather", &[elegant; 3]), "harpie_feather");
    assert!(!seen.contains(&elegant) && seen.iter().all(|c| pool.contains(c)));
}

/// Upstream's rule for the pools that go by a name: every card there is.
#[test]
fn the_pools_have_every_card_that_fits() {
    let (db, data) = world();
    let has = |sigil: &str, fits: &dyn Fn(&CardData) -> bool| {
        let pool = data.sigil(sigil).unwrap().cards_brought();
        for c in db.all_ids().into_iter().filter_map(|id| db.get(id)).filter(|c| fits(c) && db.is_ready(c.id)) {
            assert!(pool.contains(&c.id), "{sigil}: {}", c.name);
        }
    };
    has("harpie_feather", &|c| c.name.contains("Harpie") || c.name == "Cyber Shield");
    has("evolution_tablet", &|c| c.is_monster() && c.name.contains(" LV"));
    has("fusion_chamber", &|c| c.is_extra_deck());
    has("oblivion_fusion_destruction", &|c| c.is_extra_deck());
    has("ninja_scroll", &|c| c.is_monster() && c.name.contains("Ninja"));
    has("amazoness_standard", &|c| c.name.contains("Amazoness"));
    has("ritual_dagger", &|c| c.subtypes.contains(&duel_core::card::Subtype::Ritual));
    has("archfiend_contract", &|c| c.name.contains("Archfiend"));
    has("toon_world", &|c| c.name.to_lowercase().contains("toon"));
}

#[test]
fn legendary_shackles_stocks_the_missing_pieces_then_support() {
    let (db, data) = world();
    let sigil = data.sigil("legendary_shackles").unwrap();
    let Some(RunEffect::ShopStock { cards, missing_first, .. }) = sigil.run.first() else { panic!() };
    assert_eq!(missing_first.len(), 5);
    let of = |deck: &[CardId]| stocked(&db, &data, &save(&db, &data, "legendary_shackles", deck), "legendary_shackles");
    assert_eq!(of(&[SILVER_FANG]), missing_first.iter().copied().collect());
    assert_eq!(of(&missing_first[..4]), BTreeSet::from([missing_first[4]]), "only the one not owned");
    assert!(of(missing_first).iter().all(|c| cards.contains(c)), "all 5: support");
}

#[test]
fn ninja_scroll_adds_a_ninja_card_when_bought() {
    let (db, data) = world();
    let mut s = save(&db, &data, "harpie_feather", &[SILVER_FANG; 20]);
    let run = s.rogue.as_mut().unwrap();
    run.sigils.clear();
    run.round = 1;
    run.shop = Some(ShopOffer { sigils: vec![("ninja_scroll".into(), false)], ..ShopOffer::roll(&db, &data, &[], 1) });
    s.coins = 1000;
    s.buy_offer_sigil(&data, 0).unwrap();
    let pool = data.sigil("ninja_scroll").unwrap().cards_brought();
    assert_eq!(s.trunk.len(), 1);
    assert!(s.trunk.keys().all(|c| pool.contains(c)));
}
