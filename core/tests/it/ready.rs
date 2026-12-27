//! Only what works is handed out (`CardDb::gate`, `RogueData::gate`): no
//! half packs, no opponent deck with an unscripted card, no sigil whose duel
//! half or cards don't work, no loadout whose packs or relic don't.

use duel_core::card::CardData;
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const PACK_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/packs");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

/// The card database with the shop's own packs, as the game loads it.
fn db() -> CardDb {
    let mut db = CardDb::load(DB_PATH).unwrap();
    db.load_custom_packs(PACK_DIR).unwrap();
    db
}

fn gated() -> CardDb {
    let mut db = db();
    db.gate();
    db
}

/// `db` with `id`'s script missing (or present).
fn set_unimplemented(db: &mut CardDb, id: CardId, missing: bool) {
    let card = CardData { unimplemented: missing, ..db.get(id).unwrap().clone() };
    db.insert(card);
}

/// A gated database in which every card works (the end of the port).
fn all_scripted() -> CardDb {
    let mut db = gated();
    for id in db.ids() {
        if !db.is_ready(id) {
            set_unimplemented(&mut db, id, false);
        }
    }
    db
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

#[test]
fn ungated_everything_is_ready_and_nothing_changes() {
    let db = db();
    assert!(!db.is_gated());
    assert!(db.ids().iter().all(|&id| db.is_ready(id)));
    let before = data();
    let mut after = before.clone();
    after.gate(&db);
    assert_eq!(before, after);
}

#[test]
fn a_pack_with_one_unscripted_card_is_not_sold() {
    let mut db = all_scripted();
    let set = db.pack_sets()[0].clone();
    assert!(db.set_ready(&set));
    set_unimplemented(&mut db, set.cards[0].0, true);
    assert!(!db.set_ready(&set), "no half packs");
    assert!(!db.pack_sets().iter().any(|s| s.code == set.code));
    assert!(!db.ready_sets().any(|s| s.code == set.code));
    assert!(!db.acquirable_ids().contains(&set.cards[0].0));
}

#[test]
fn a_round_without_ready_decks_falls_back_to_a_lower_tier() {
    let mut data = data();
    let tier_of = |data: &RogueData, c: &[(usize, usize)]| c.iter().map(|&(o, d)| data.opponents[o].decks[d].tier).max();
    assert_eq!(tier_of(&data, &data.candidates(3)), Some(3));
    for o in &mut data.opponents {
        for d in &mut o.decks {
            if d.tier >= 2 {
                d.ready = false;
            }
        }
    }
    let c = data.candidates(3);
    assert!(!c.is_empty());
    assert!(c.iter().all(|&(o, d)| data.opponents[o].decks[d].tier == 1 && data.opponents[o].decks[d].ready));
    for o in &mut data.opponents {
        for d in &mut o.decks {
            if d.tier == 1 {
                d.ready = false;
            }
        }
    }
    assert!(data.candidates(3).iter().all(|&(o, d)| data.opponents[o].decks[d].tier == 0));
    for o in &mut data.opponents {
        for d in &mut o.decks {
            d.ready = false;
        }
    }
    assert!(data.candidates(3).is_empty());
    assert!(!data.runs_possible() && !data.runs_open());
}

#[test]
fn an_opponent_deck_with_an_unscripted_card_is_never_met() {
    let mut db = all_scripted();
    let mut data = data();
    let deck = &data.opponents[0].decks[0];
    let (tier, card) = (deck.tier, deck.main[0].id);
    set_unimplemented(&mut db, card, true);
    data.gate(&db);
    assert!(!data.opponents[0].decks[0].ready);
    assert!(!data.candidates(tier).iter().any(|&(o, d)| o == 0 && d == 0));
}

#[test]
fn a_duel_sigil_is_not_offered_until_scripted_and_a_run_sigil_is() {
    let db = all_scripted();
    let mut data = data();
    // Every one is scripted: two that act as if they weren't.
    for id in ["ritual_archive", "corpse_ritual"] {
        data.sigils.iter_mut().find(|s| s.id == id).unwrap().implemented = false;
    }
    data.gate(&db);
    let ready = |id: &str| data.sigil(id).unwrap().implemented;
    // Effects, a start-of-duel card: no script yet.
    assert!(!ready("ritual_archive"));
    assert!(!ready("corpse_ritual"));
    // A stat boost, scripted.
    assert!(ready("warrior_blade"));
    // What they do needs the Type or archetype chosen in the run.
    assert!(ready("dna_rewrite") && ready("name_changer"));
    // Coins, the shop: the run's.
    assert!(ready("merchant_sigil"));
    assert!(ready("toon_world"));
    let offered = data.obtainable(&[]);
    assert!(offered.iter().any(|s| s == "merchant_sigil"));
    assert!(offered.iter().any(|s| s == "warrior_blade"));
    assert!(!offered.iter().any(|s| s == "gaias_bulwark"));
    // A curse is drawn once what it does in a Duel is scripted, its
    // amplified version too.
    assert!(data.curses.iter().filter(|c| c.implemented).all(|c| c.works_in_duel(&db)));
    let drawn = |id: &str| data.curse(id).unwrap().implemented;
    assert!(drawn("frailty") && drawn("drain") && drawn("tax"));
    assert!(data.curses.iter().all(|c| c.implemented), "every curse is scripted");
}

#[test]
fn a_fusion_is_made_only_when_it_works_itself() {
    let mut data = data();
    data.gate(&all_scripted());
    let fuse = |ids: &[&str]| {
        let mut run = RogueRun::new(&data, 1);
        run.sigils.clear();
        ids.iter().filter_map(|id| run.add_sigil(&data, id)).map(|f| f.result).collect::<Vec<_>>()
    };
    assert_eq!(fuse(&["light_orb", "dark_orb"]), ["chaos_orb"]);
    // DNA Rewrite is still a piece of its fusion.
    assert_eq!(fuse(&["dna_rewrite", "kindred_bond", "fire_transplant"]), ["unstable_dna"]);
    // Pieces of a fusion with no script yet are kept (all have one now).
    data.sigils.iter_mut().find(|f| f.id == "chaos_orb").unwrap().implemented = false;
    let mut run = RogueRun::new(&data, 1);
    run.sigils.clear();
    assert!(["light_orb", "dark_orb"].iter().all(|id| run.add_sigil(&data, id).is_none()));
}

#[test]
fn a_sigil_bringing_an_unscripted_card_is_not_offered() {
    let mut db = all_scripted();
    let mut data = data();
    let card = data.sigil("toon_world").unwrap().cards_brought()[0];
    set_unimplemented(&mut db, card, true);
    data.gate(&db);
    assert!(!data.sigil("toon_world").unwrap().implemented);
    assert!(!data.obtainable(&[]).iter().any(|s| s == "toon_world"));
}

#[test]
fn a_loadout_is_ready_only_with_whole_packs_staples_and_a_working_relic() {
    let mut db = all_scripted();
    let mut data = data();
    data.gate(&db);
    let yugi = data.character("yugi_muto").unwrap();
    let (blades, resolve) = (&yugi.loadouts[0], &yugi.loadouts[1]);
    // Sun and Moon Dial is scripted.
    assert_eq!(blades.relic, "sun_and_moon_dial");
    assert!(blades.ready);
    // Evolution Tablet stocks the shop: it works.
    assert_eq!(resolve.relic, "evolution_tablet");
    assert!(resolve.ready);
    assert!(yugi.playable() && !yugi.under_construction());
    let profile = Profile::default();
    assert!(yugi.loadout_open(0, &profile));
    // A loadout whose relic has no script yet isn't.
    let mut without = self::data();
    without.sigils.iter_mut().find(|s| s.id == "sun_and_moon_dial").unwrap().implemented = false;
    without.gate(&db);
    let c = without.character("yugi_muto").unwrap();
    assert!(!c.loadouts[0].ready && !c.loadout_open(0, &profile));
    assert!(c.loadouts[1].ready);
    // Dragon Crest is scripted.
    let supremacy = &data.character("seto_kaiba").unwrap().loadouts[0];
    assert_eq!(supremacy.relic, "dragon_crest");
    assert!(supremacy.ready);

    // One card of the duelist's booster missing: Under Construction.
    let card = db.set("YUGI-MUTO").unwrap().cards[0].0;
    set_unimplemented(&mut db, card, true);
    let mut data = self::data();
    data.gate(&db);
    let yugi = data.character("yugi_muto").unwrap();
    assert!(!yugi.loadouts[1].ready);
    assert!(yugi.under_construction() && !yugi.playable());
}

#[test]
fn shops_and_start_packs_hold_only_ready_cards_and_packs() {
    let db = gated();
    let mut data = data();
    data.gate(&db);
    for seed in 0..40 {
        let shop = ShopOffer::roll(&db, &data, &[], seed);
        for (id, _, _) in &shop.cards {
            assert!(db.is_ready(*id), "seed {seed}: {id} in stock");
        }
        for code in &shop.pack_sets {
            assert!(db.set(code).is_some_and(|s| db.set_ready(s)), "seed {seed}: pack {code}");
        }
    }
    assert!(data.junk.iter().all(|&id| db.is_ready(id)));
    assert!(db.pack_sets().iter().all(|s| db.set_ready(s)));
}

#[test]
fn an_unscripted_card_cannot_go_in_the_deck() {
    let db = gated();
    let id = db.ids().into_iter().find(|&id| !db.is_ready(id)).expect("an unscripted card");
    let mut save = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    *save.trunk.entry(id).or_insert(0) += 1;
    assert_eq!(save.can_add(&db, id), Err(DeckError::UnderConstruction));
    // Owned in the deck from before: the deck can't duel, though it is
    // otherwise fine.
    save.deck = db.acquirable_ids().into_iter().filter(|&c| !db.get(c).unwrap().is_extra_deck()).take(DECK_MIN).collect();
    save.extra.clear();
    assert!(save.deck_problem(&db).is_none());
    save.deck.push(id);
    assert_eq!(save.under_construction_in_deck(&db).map(|c| c.id), Some(id));
    assert!(save.deck_problem(&db).is_some_and(|p| p.contains("Under Construction")));
}

#[test]
fn gx_cards_are_never_handed_out() {
    const AVIAN: CardId = 21844576;
    const OVERPOWERING_EYE: CardId = 60577362;
    let db = all_scripted();
    // Premium Pack 8 is a GX set: its new GX card is locked though it
    // needs no script; Overpowering Eye, which the old engine had, isn't.
    assert!(db.is_gx(AVIAN) && !db.is_gx(OVERPOWERING_EYE));
    assert!(db.set("PP8").is_some_and(|s| s.gx));
    assert!(!db.is_ready(AVIAN) && db.is_ready(OVERPOWERING_EYE));
    assert!(!db.acquirable_ids().contains(&AVIAN));
    assert!(!db.set_ready(db.set("PP8").unwrap()));
    assert!(!db.random_deck(40, 3, 1).contains(&AVIAN));
    // Ungated (tools, most tests), a GX card plays like any other.
    assert!(self::db().is_ready(AVIAN));
}
