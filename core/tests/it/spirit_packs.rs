//! Spirit Mode's own packs (`core/src/halves.rs`, `docs/spirit/PACKS.md`):
//! what is in them, what the shop sells, and what a run starts with.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use duel_core::halves::{HalfKind, Halves, ShopFor};
use duel_core::rogue::{seeded, Guidance, RunEffect, ShopOffer};
use duel_core::*;

use crate::common::{rogue_data, spirit_data};
use crate::spirit_run::{db, started_as, win};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const SPIRITS: [&str; 10] = [
    "command_knight",
    "baby_dragon",
    "dark_magician",
    "blue_eyes_white_dragon",
    "red_eyes_black_dragon",
    "gaia_the_dragon_champion",
    "curse_of_dragon",
    "vampire_lord",
    "skull_servant",
    "pumpking_the_king_of_ghosts",
];

/// A pack's halves.
fn halves(code: &str) -> (&str, Option<&str>) {
    let code = code.strip_prefix("spirit:").unwrap_or_else(|| panic!("{code} is not a Spirit pack"));
    code.split_once('+').map_or((code, None), |(a, b)| (a, Some(b)))
}

fn kind(h: &Halves, id: &str) -> HalfKind {
    h.halves().iter().find(|x| x.id == id).unwrap().kind
}

/// Roll the shop, if a choice held it back.
fn restock(s: &mut duel_core::save::SaveData, db: &CardDb, data: &duel_core::rogue::RogueData) {
    let aff = s.affinity(db, data).unwrap();
    s.rogue.as_mut().unwrap().restock_shop(db, data, &aff);
}

#[test]
fn every_pack_is_its_first_half_and_the_seconds_share() {
    let db = db();
    let h = db.halves().unwrap();
    assert_eq!(h.halves().len(), 63);
    let pictures = std::path::Path::new(ROOT).join("assets/img/packs");
    let mut packs = 0;
    for a in h.halves() {
        let pure = db.set(&format!("spirit:{}", a.id)).unwrap();
        assert_eq!((pure.cards.len(), pure.name.as_str()), (if a.kind == HalfKind::Spirit { 100 } else { 80 }, a.name.as_str()));
        assert!(pure.on_sale() && !pure.is_hybrid() && db.set_ready(pure), "{}", a.id);
        for b in h.halves() {
            let code = format!("spirit:{}+{}", a.id, b.id);
            if a.id == b.id || b.kind == HalfKind::Spirit {
                assert!(db.set(&code).is_none(), "{code}");
                continue;
            }
            let set = db.set(&code).unwrap();
            let ids: HashSet<CardId> = set.cards.iter().map(|c| c.0).collect();
            assert!(set.is_hybrid() && set.code == code && ids.len() == set.cards.len(), "{code}");
            assert!(set.cards.starts_with(&pure.cards) && (1..=30).contains(&(set.cards.len() - pure.cards.len())), "{code}");
            assert_eq!(set.weights.len(), set.cards.len());
            packs += 1;
            if pictures.join("spirit").is_dir() {
                assert_eq!(set.pack_images().filter(|p| pictures.join(p).is_file()).count(), 2, "{code}");
            }
        }
    }
    assert_eq!(packs, 63 * 53 - 53);
    // They are not among the sets that everything else goes through.
    assert!(!db.sets().iter().any(|s| s.is_spirit()));
    assert!(db.set("spirit:nobody").is_none() && db.set("spirit:armory+nobody").is_none());
}

#[test]
fn a_spirits_packs_hold_its_own_card_but_command_knights() {
    let (db, data) = (db(), spirit_data());
    for who in SPIRITS {
        let card = data.character(who).unwrap().spirit.as_ref().unwrap().card;
        let set = db.set(&format!("spirit:{who}")).unwrap();
        let name = db.name_key(card);
        assert_eq!(set.cards.iter().any(|c| db.name_key(c.0) == name), who != "command_knight", "{who}");
    }
    let blue_eyes = db.set("spirit:blue_eyes_white_dragon").unwrap();
    let mut chase = blue_eyes.chase(3);
    chase.sort_unstable();
    // Blue-Eyes Ultimate Dragon, Polymerization and Blue-Eyes White Dragon.
    assert_eq!(chase, [23995346, 24094653, 89631139]);
    assert!(chase.iter().all(|&id| blue_eyes.cards.contains(&(id, Rarity::Secret))));
    // Monster Reborn has its TCG picture wherever it is.
    let with: Vec<_> = db.halves().unwrap().halves().iter().filter_map(|h| db.set(&format!("spirit:{}", h.id))).filter(|s| s.cards.iter().any(|c| c.0 == 83764718)).collect();
    assert!(!with.is_empty() && with.iter().all(|s| s.art(83764718) == Some("TCG")));
}

/// The chances `make_packs.py` works out for some Decks
/// (`core/tests/spirit_follow.json`).
#[test]
fn the_second_pack_follows_the_deck_as_the_tool_says() {
    #[derive(serde::Deserialize)]
    struct Case {
        deck: Vec<CardId>,
        chances: BTreeMap<String, f64>,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!("../spirit_follow.json")).unwrap();
    assert!(cases.len() > 5);
    let db = db();
    for case in cases {
        let mut deck = BTreeMap::new();
        case.deck.iter().for_each(|&id| *deck.entry(id).or_insert(0) += 1);
        let got = db.halves().unwrap().follow(&db, &deck);
        assert_eq!(got.len(), case.chances.len());
        for (h, w) in got {
            assert!((w - case.chances[h]).abs() < 1e-6, "{h}: {w}, not {}", case.chances[h]);
        }
    }
}

#[test]
fn a_shop_sells_any_pack_one_for_the_deck_and_the_spirits_own() {
    const N: usize = 6000;
    let db = db();
    let h = db.halves().unwrap();
    // Dragons: what the Deck wants is plain to see.
    let deck: BTreeMap<CardId, u32> = db.ids().into_iter().filter(|&id| db.get(id).unwrap().race.as_deref() == Some("dragon")).take(25).map(|id| (id, 1)).collect();
    let wants: BTreeMap<&str, f64> = h.follow(&db, &deck).into_iter().collect();
    let liked: BTreeSet<&str> = wants.iter().filter(|(_, w)| **w > 0.1).map(|(h, _)| *h).collect();
    let share: f64 = liked.iter().map(|x| wants[x]).sum();
    let mut rng = seeded(7);
    let mut roll = |duel, own| {
        let of = ShopFor { spirit: "dark_magician", deck: &deck, duel, own, first: None, count: 3 };
        (0..N).map(|_| h.shop(&db, &of, &mut rng)).collect::<Vec<_>>()
    };
    let near = |got: usize, of: usize, want: f64| (got as f64 / of as f64 - want).abs() < 0.03;
    for (duel, own, follow) in [(Some(1), true, 0.40), (Some(8), true, 0.20), (None, false, 0.0), (None, true, 0.0)] {
        let shops = roll(duel, own);
        let codes: Vec<(&str, Option<&str>)> = shops.iter().flatten().map(|c| halves(c)).collect();
        assert_eq!(codes.len(), N * 3);
        assert!(near(codes.iter().filter(|c| c.1.is_none()).count(), N * 3, 0.10), "one in ten is pure");
        assert!(codes.iter().all(|(a, b)| !h.halves().iter().any(|x| x.draft && x.id == *a) && b.is_none_or(|b| b != *a && kind(h, b) != HalfKind::Spirit)));
        assert!(shops.iter().all(|s| s.iter().map(|c| halves(c).0).collect::<HashSet<_>>().len() == 3), "no first half twice");
        let third = shops.iter().filter(|s| halves(&s[2]).0 == "dark_magician").count();
        if own { assert_eq!(third, N) } else { assert!(near(third, N, 1.0 / 63.0)) }
        // The first pack takes no notice of the Deck; the second sometimes.
        let hits = |i: usize| shops.iter().filter(|s| liked.contains(halves(&s[i]).0)).count();
        let chance = liked.len() as f64 / 62.0;
        assert!(near(hits(0), N, chance), "{duel:?}: {}", hits(0));
        assert!(near(hits(1), N, follow * share + (1.0 - follow) * chance), "{duel:?}: {}", hits(1));
    }
}

#[test]
fn a_run_sells_them_and_a_reroll_is_all_random() {
    let (db, data) = (db(), spirit_data());
    let mut kept = 0;
    for seed in 0..12 {
        let mut s = started_as("dark_magician", seed);
        // A path's pack is any but the Spirit's own, and the shop's first.
        let paths = s.offer_paths(&db, &data, seed);
        let promised: Vec<String> = paths.iter().filter_map(|p| p.guidance.as_ref()?.pack.clone()).collect();
        assert_eq!(promised.len(), paths.len());
        assert!(promised.iter().all(|c| halves(c).0 != "dark_magician"));
        s.rogue.as_mut().unwrap().choose_path(&data, 1).unwrap();
        win(&mut s, seed);
        restock(&mut s, &db, &data);
        let sold = s.shop_offer().unwrap().pack_sets.clone();
        assert_eq!((sold.len(), &sold[0], halves(&sold[2]).0), (3, &promised[1], "dark_magician"));
        s.coins = 500;
        let pack = s.buy_offer_pack(&db, &data, 2, seed).unwrap();
        assert_eq!((pack.cards.len(), &pack.set), (9, &sold[2]));
        s.reroll_shop(&db, &data, seed + 100).unwrap();
        let again = &s.shop_offer().unwrap().pack_sets;
        assert!(again.len() == 3 && again.iter().all(|c| db.set(c).unwrap().is_spirit()) && again[0] != promised[1]);
        kept += usize::from(halves(&again[2]).0 == "dark_magician");
    }
    assert!(kept < 4, "a reroll loses the Spirit's pack");
}

#[test]
fn a_sigil_can_keep_the_spirits_pack_or_add_more() {
    let (db, mut data) = (db(), spirit_data());
    let mut s = started_as("dark_magician", 3);
    let staff = data.sigils.iter().position(|x| x.id == "violet_staff").unwrap();
    data.sigils[staff].run = vec![RunEffect::RerollCharacterPack, RunEffect::ShopPacks { count: 2 }];
    // It counts in the shop once it was in a slot in a Duel.
    s.rogue.as_mut().unwrap().note_fought();
    s.rogue.as_mut().unwrap().round = 1;
    let aff = s.affinity(&db, &data).unwrap();
    for seed in 0..20 {
        let offer = ShopOffer::roll_reroll(&db, &data, None, &aff, seed);
        let firsts: HashSet<&str> = offer.pack_sets.iter().map(|c| halves(c).0).collect();
        assert_eq!((offer.packs.len(), firsts.len(), halves(&offer.pack_sets[2]).0), (5, 5, "dark_magician"));
    }
    // Bought in the shop, its packs join those on sale.
    let mut offer = ShopOffer::roll_guided(&db, &spirit_data(), None, &started_as("dark_magician", 3).affinity(&db, &spirit_data()).unwrap(), true, 9);
    let before = offer.pack_sets.clone();
    offer.top_up_packs(&db, &data, &aff);
    assert!(before.len() == 3 && offer.packs.len() == 5 && offer.pack_sets.starts_with(&before));
    assert_eq!(offer.pack_sets.iter().map(|c| halves(c).0).collect::<HashSet<_>>().len(), 5);
}

#[test]
fn a_start_is_two_of_the_spirits_and_two_that_suit_it() {
    let (db, data) = (db(), spirit_data());
    let h = db.halves().unwrap();
    for who in SPIRITS {
        let named = &data.character(who).unwrap().loadouts[0].packs;
        let mut seconds = HashSet::new();
        for seed in 0..30 {
            let packs = h.settle(named, &mut seeded(seed));
            let got: Vec<_> = packs.iter().map(|c| halves(c)).collect();
            assert!(got[..2] == [(who, None); 2] && got.len() == 4, "{who}");
            assert!(got[2].0 != got[3].0 && packs.iter().all(|c| db.set(c).is_some()), "{who}");
            // The two open from the first start with pure packs only.
            if ["command_knight", "baby_dragon"].contains(&who) {
                assert_eq!(&packs, named);
                continue;
            }
            let b: HashSet<&str> = got[2..].iter().map(|c| c.1.unwrap()).collect();
            assert!(b.len() == 2 && b.iter().all(|b| kind(h, b) != HalfKind::Spirit) && packs.iter().all(|c| db.set(c).is_some()), "{who}");
            seconds.extend(b.into_iter().map(str::to_string));
        }
        assert!(named.iter().all(|c| db.set(c).is_some()));
        if seconds.is_empty() {
            continue;
        }
        assert!(seconds.len() > 25, "{who}: another start each run");
        // Before it is opened, a pack of any second half still has a name.
        assert!(db.set(&named[2]).unwrap().name.ends_with(" + Random"));
    }
}

/// A run from before these packs: what its shop has on sale can be bought,
/// and a path's promise is kept.
#[test]
fn an_older_run_keeps_what_it_was_shown() {
    let (db, data) = (db(), spirit_data());
    let mut s = started_as("command_knight", 5);
    let run = s.rogue.as_mut().unwrap();
    run.guidance = Some(Guidance { category: None, pack: Some("LOD".into()), sigil: None });
    win(&mut s, 5);
    restock(&mut s, &db, &data);
    assert_eq!(s.shop_offer().unwrap().pack_sets[0], "LOD");
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().pack_sets = vec!["LOD".into(), "MRD".into(), "COMMAND-KNIGHT".into()];
    s.coins = 500;
    for i in 0..3 {
        assert_eq!(s.buy_offer_pack(&db, &data, i, 1).unwrap().cards.len(), 9);
    }
}

/// Rogue Mode sells the real sets, whatever the database holds.
#[test]
fn rogue_mode_has_none_of_them() {
    let (db, data) = (db(), rogue_data());
    let aff = duel_core::rogue::Affinity::none(&data);
    for seed in 0..50 {
        assert!(ShopOffer::roll_guided(&db, &data, None, &aff, true, seed).pack_sets.iter().all(|c| !db.set(c).unwrap().is_spirit()));
        assert!(duel_core::rogue::roll_guidance(&db, &data, &aff, seed).iter().all(|g| !g.pack.as_deref().unwrap().starts_with("spirit:")));
    }
}
