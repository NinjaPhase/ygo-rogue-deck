//! Starting characters (`assets/data/rogue/characters/`) and their custom
//! packs (`assets/data/cards/packs/`): the data holds together, and a run
//! started as a duelist gets their relic, staples and packs.

use std::collections::{BTreeMap, BTreeSet};

use duel_core::card::{CustomPack, Rarity, SetKind};
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap()
}

fn custom_packs() -> Vec<(String, CustomPack)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(format!("{ROOT}/assets/data/cards/packs")).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_some_and(|x| x == "json") {
            let text = std::fs::read_to_string(&path).unwrap();
            out.push((path.display().to_string(), serde_json::from_str(&text).unwrap()));
        }
    }
    out
}

#[test]
fn every_playable_duelist_has_a_whole_loadout() {
    let db = db();
    let data = data();
    assert!(data.characters.len() >= 36, "the roster is listed");
    assert_eq!(data.characters[0].id, "yami_yugi", "files are in grid order");
    assert!(data.has_characters());
    // The art is supplied separately: checked when it's there.
    let art = std::path::Path::new(ROOT).join("assets/img/duelists").is_dir();
    for c in &data.characters {
        let portrait = format!("{ROOT}/assets/img/duelists/{}", c.portrait);
        assert!(!art || std::path::Path::new(&portrait).is_file(), "{}: no portrait {portrait}", c.id);
        if !c.playable() {
            continue;
        }
        for l in &c.loadouts {
            // Ryou Bakura opens random packs, or one booster from his
            // Fortune's Favorite table; Copycat borrows its Decks.
            assert!(!l.packs.is_empty() || l.random_packs || l.copies_deck || l.one_booster(), "{}", c.id);
            for relic in l.booster_relics.values().flatten() {
                assert!(data.sigil(relic).is_some(), "{}: booster relic {relic} is not a sigil", c.id);
            }
            for code in l.packs.iter().chain(l.booster_relics.keys()) {
                let set = db.set(code).unwrap_or_else(|| panic!("{}: no set {code}", c.id));
                assert!(!set.cards.is_empty(), "{}: set {code} has no cards", c.id);
                let pack_art = format!("{ROOT}/assets/img/packs/{}", set.pack_image);
                assert!(!art || std::path::Path::new(&pack_art).is_file(), "{}: no pack art {pack_art}", c.id);
            }
            for id in &l.staples {
                assert!(db.get(*id).is_some(), "{}: staple {id} is not in the database", c.id);
            }
            // Fortune's Favorite's relic comes from its table.
            assert!(data.sigil(&l.relic).is_some() || (l.one_booster() && l.relic.is_empty()), "{}: relic {}", c.id, l.relic);
        }
    }
}

#[test]
fn custom_packs_draw_only_cards_in_the_database() {
    let db = db();
    for (path, pack) in custom_packs() {
        let mut seen = BTreeSet::new();
        for c in pack.cards.iter().chain(&pack.pending) {
            assert!(seen.insert(c.id), "{path}: {} listed twice", c.name);
        }
        for c in &pack.pending {
            assert!(
                db.get(c.id).is_none(),
                "{path}: {} ({}) is in the database now: run `python tools/rogue/import_shop_packs.py --refresh`",
                c.name,
                c.id
            );
        }
        let set = db.set(&pack.code).unwrap();
        assert!(matches!(set.kind, SetKind::Character | SetKind::Pack), "{path}");
        // A shop pack is sold, OCG or not; a duelist's own never is.
        assert_eq!(set.on_sale(), set.kind == SetKind::Pack, "{path}");
        assert_eq!(set.cards.len(), pack.cards.len());
    }
}

#[test]
fn character_packs_are_never_sold() {
    let db = db();
    let codes: Vec<&str> = pack_sets(&db).iter().map(|s| s.code.as_str()).collect();
    assert!(!codes.contains(&"YAMI-YUGI"));
    let data = data();
    for seed in 0..30 {
        let o = ShopOffer::roll(&db, &data, &[], seed);
        assert!((0..SHOP_PACKS).all(|i| o.pack_set(i) != "YAMI-YUGI"));
    }
}

#[test]
fn yami_yugis_pack_weighs_polymerization_double() {
    let db = db();
    let set = db.set("YAMI-YUGI").unwrap();
    assert_eq!(set.pack_size, 9);
    const POLY: CardId = 24094653;
    const BOOK: CardId = 91595718; // Book of Secret Arts, another Common
    assert_eq!((set.weight(POLY), set.weight(BOOK)), (2.0, 1.0));
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(7);
    let mut n: BTreeMap<CardId, u32> = BTreeMap::new();
    let mut rare_slot: BTreeMap<Rarity, u32> = BTreeMap::new();
    for _ in 0..4000 {
        let p = open_pack(set, &mut rng).unwrap();
        for (id, _) in &p.cards {
            *n.entry(*id).or_default() += 1;
        }
        *rare_slot.entry(p.cards[8].1).or_default() += 1;
        assert!(p.cards[..8].iter().all(|(_, r)| *r == Rarity::Common), "no short prints");
    }
    let ratio = n[&POLY] as f64 / n[&BOOK] as f64;
    assert!((1.6..2.5).contains(&ratio), "Polymerization {} vs Book of Secret Arts {}", n[&POLY], n[&BOOK]);
    // 80 Rare to 20 Ultra.
    let ultra = rare_slot[&Rarity::Ultra] as f64 / 4000.0;
    assert!((0.15..0.25).contains(&ultra), "{rare_slot:?}");
}

#[test]
fn a_run_as_yami_yugi() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert_eq!(s.rogue.as_ref().unwrap().stage, Stage::ChooseCharacter);
    assert!(s.choose_character(&data, "dueling_engine", 0).is_err(), "not in the game yet");
    assert!(s.choose_character(&data, "joey_wheeler", 0).is_err(), "locked on a new profile");
    assert!(s.choose_character(&data, "yami_yugi", 1).is_err(), "no second loadout");
    assert_eq!(s.choose_character(&data, "yami_yugi", 0), Ok(None));
    assert!(s.choose_character(&data, "yami_yugi", 0).is_err(), "only once");

    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.stage, Stage::StarterPacks);
    assert_eq!(run.sigils, ["magician_staff"]);
    assert_eq!(run.character.as_deref(), Some("yami_yugi"));
    let staples = [46986414, 38033121, 40640057];
    assert!(staples.iter().all(|id| s.in_trunk(*id) == 1), "{:?}", s.trunk);

    let packs = s.open_starting_packs(&db, &data, 3).unwrap();
    let sets: Vec<&str> = packs.iter().map(|p| p.set.as_str()).collect();
    // DL2: ygo-rogue-duelist's JP-DL2, a shop pack too, nine cards as
    // theirs opens.
    assert_eq!(sets, ["YAMI-YUGI", "YAMI-YUGI", "MFC", "DL2"]);
    assert!(packs.iter().all(|p| p.cards.len() == 9));
    let yami = db.set("YAMI-YUGI").unwrap();
    assert!(packs[..2].iter().flat_map(|p| &p.cards).all(|(id, _)| yami.cards.iter().any(|(c, _)| c == id)));
    assert_eq!(s.trunk.values().sum::<u32>(), 9 * 4 + 3);
    s.rogue.as_mut().unwrap().starter_packs_opened();
    assert_eq!(s.rogue.as_ref().unwrap().stage, Stage::Ready);
    assert_eq!(s.coins, 0, "it all came free");

    let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

#[test]
fn a_run_as_seto_kaiba() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert_eq!(s.choose_character(&data, "seto_kaiba", 0), Ok(None));
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.sigils, ["dragon_crest"]);
    assert_eq!(run.character.as_deref(), Some("seto_kaiba"));
    const BEWD: CardId = 89631139;
    const BURST_STREAM: CardId = 17655904;
    assert_eq!((s.in_trunk(BEWD), s.in_trunk(BURST_STREAM)), (2, 1), "{:?}", s.trunk);

    let packs = s.open_starting_packs(&db, &data, 3).unwrap();
    let sets: Vec<&str> = packs.iter().map(|p| p.set.as_str()).collect();
    assert_eq!(sets, ["SETO-KAIBA", "SETO-KAIBA", "LOB", "MFC"]);
    let kaiba = db.set("SETO-KAIBA").unwrap();
    assert!(packs[..2].iter().flat_map(|p| &p.cards).all(|(id, _)| kaiba.cards.iter().any(|(c, _)| c == id)));
}

#[test]
fn a_run_as_joey_wheeler() {
    let db = db();
    let data = data();
    let mut profile = Profile::default();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert!(s.choose_character_at(&data, &profile, "joey_wheeler", 0, 0, 0).is_err(), "locked");
    profile.award("yami_yugi", 0);
    assert_eq!(s.choose_character_at(&data, &profile, "joey_wheeler", 0, 0, 0), Ok(None));
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.sigils, ["warrior_blade"]);
    assert_eq!(run.character.as_deref(), Some("joey_wheeler"));
    const RED_EYES: CardId = 74677422;
    const NUZZLER: CardId = 99597615;
    const TIME_WIZARD: CardId = 71625222;
    assert_eq!((s.in_trunk(RED_EYES), s.in_trunk(NUZZLER), s.in_trunk(TIME_WIZARD)), (1, 1, 1), "{:?}", s.trunk);

    let packs = s.open_starting_packs(&db, &data, 3).unwrap();
    let sets: Vec<&str> = packs.iter().map(|p| p.set.as_str()).collect();
    assert_eq!(sets, ["JOEY-WHEELER", "JOEY-WHEELER", "MRD", "LOD"]);
    let joey = db.set("JOEY-WHEELER").unwrap();
    assert!(packs[..2].iter().flat_map(|p| &p.cards).all(|(id, _)| joey.cards.iter().any(|(c, _)| c == id)));
}

#[test]
fn joeys_pack_holds_his_whole_booster() {
    let db = db();
    let set = db.set("JOEY-WHEELER").unwrap();
    // 119 cards upstream, Tiger Axe under our passcode.
    let ids: BTreeSet<CardId> = set.cards.iter().map(|(c, _)| *c).collect();
    assert_eq!(ids.len(), 119);
    assert!(ids.contains(&49791928), "Tiger Axe");
    const GEARFRIED: CardId = 423705;
    const SKULL: CardId = 70781052;
    assert_eq!((set.weight(GEARFRIED), set.weight(SKULL)), (3.0, 2.0));
}

#[test]
fn a_run_as_mai_valentine() {
    let db = db();
    let data = data();
    let mut profile = Profile::default();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert!(s.choose_character_at(&data, &profile, "mai_valentine", 0, 0, 0).is_err(), "locked");
    profile.award("yami_yugi", 0);
    assert!(s.choose_character_at(&data, &profile, "mai_valentine", 0, 0, 0).is_err(), "Seto Kaiba's win opens her");
    profile.award("seto_kaiba", 0);
    assert_eq!(s.choose_character_at(&data, &profile, "mai_valentine", 0, 0, 0), Ok(None));
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.sigils, ["wind_plume"]);
    assert_eq!(run.character.as_deref(), Some("mai_valentine"));
    const HARPIE_LADY: CardId = 76812113;
    const HARPIE_LADY_SISTERS: CardId = 12206212;
    const ELEGANT_EGOTIST: CardId = 90219263;
    assert_eq!(
        (s.in_trunk(HARPIE_LADY), s.in_trunk(HARPIE_LADY_SISTERS), s.in_trunk(ELEGANT_EGOTIST)),
        (1, 1, 1),
        "{:?}",
        s.trunk
    );

    let packs = s.open_starting_packs(&db, &data, 3).unwrap();
    let sets: Vec<&str> = packs.iter().map(|p| p.set.as_str()).collect();
    assert_eq!(sets, ["MAI-VALENTINE", "MAI-VALENTINE", "MFC", "MRD"]);
    let mai = db.set("MAI-VALENTINE").unwrap();
    assert!(packs[..2].iter().flat_map(|p| &p.cards).all(|(id, _)| mai.cards.iter().any(|(c, _)| c == id)));
}

#[test]
fn mais_pack_holds_her_whole_booster() {
    let db = db();
    let set = db.set("MAI-VALENTINE").unwrap();
    let ids: BTreeSet<CardId> = set.cards.iter().map(|(c, _)| *c).collect();
    assert_eq!(ids.len(), 157);
    const HARPIES_PET_DRAGON: CardId = 52040216;
    const HARPIE_LADY: CardId = 76812113;
    assert_eq!((set.weight(HARPIES_PET_DRAGON), set.weight(HARPIE_LADY)), (5.0, 1.0));
}

#[test]
fn a_duelist_opens_once_the_run_it_needs_is_won() {
    let data = data();
    let joey = data.character("joey_wheeler").unwrap();
    assert_eq!(joey.unlock_by, Some(UnlockRule::WonAs("yami_yugi".into())));
    let mut profile = Profile::default();
    for open in ["yami_yugi", "seto_kaiba"] {
        assert!(data.character(open).unwrap().open(&profile), "{open} is open from the start");
    }
    assert!(joey.playable() && !joey.open(&profile));
    profile.award("seto_kaiba", 3);
    assert!(!joey.open(&profile), "a win as someone else");
    profile.award("yami_yugi", 0);
    assert!(joey.open(&profile), "any Challenge level counts");
    let keith = data.character("bandit_keith").unwrap();
    assert!(!keith.open(&profile));
    profile.award("joey_wheeler", 0);
    assert!(keith.open(&profile), "a run won as Joey Wheeler opens Bandit Keith");
    // A duelist not in the game yet never opens.
    let engine = data.character("dueling_engine").unwrap();
    assert!(engine.unlocked(&profile) && !engine.open(&profile));
}

#[test]
fn an_unlock_by_an_unknown_duelist_fails_to_load() {
    let data = data();
    let mut chars = data.characters.clone();
    chars[2].unlock_by = Some(UnlockRule::WonAs("nobody".into()));
    let err = data.with_characters(chars).unwrap_err();
    assert!(err.to_string().contains("nobody"), "{err}");
}

#[test]
fn a_save_from_before_duelists_keeps_its_sigil_choice() {
    let json = r#"{"round":0,"sigils":[],"stage":{"choose_sigil":{"offers":["gale_orb"]}}}"#;
    let run: RogueRun = serde_json::from_str(json).unwrap();
    assert_eq!(run.character, None);
    assert!(matches!(run.stage, Stage::ChooseSigil { .. }));
}

/// Each duelist's booster from ygo-rogue-duelist, whole (their made-up
/// cards left out, a card not imported yet pending).
#[test]
fn every_duelists_booster_holds_its_cards() {
    let db = db();
    let want: &[(&str, usize)] = &[
        ("BANDIT-KEITH", 101),
        ("LUMIS-AND-UMBRA", 94),
        ("YAMI-BAKURA", 89),
        ("MAXIMILLION-PEGASUS", 96),
        ("REX-RAPTOR", 85),
        ("BONZ", 71),
        ("WEEVIL-UNDERWOOD", 82),
        ("YAMI-MARIK", 103),
        ("TRISTAN-TAYLOR", 82),
        ("YUGI-MUTO", 89),
        ("ISHIZU-ISHTAR", 88),
        ("ODION", 110),
        ("ESPA-ROBA", 90),
        ("ARKANA", 77),
        ("MAKO-TSUNAMI", 79),
        ("DUKE-DEVLIN", 142),
        ("NOAH-KAIBA", 74),
        ("PARADOX-BROTHERS", 88),
        ("TEA-GARDNER", 84),
        ("SOLOMON-MUTO", 86),
        ("MOKUBA-KAIBA", 139),
        ("REBECCA-HAWKINS", 73),
        ("SERENITY-WHEELER", 93),
        ("MARIK-ISHTAR", 83),
        ("ANUBIS", 107),
        ("SHADI", 112),
        ("PANIK", 75),
        ("DARTZ", 144),
        ("RAFAEL", 80),
    ];
    for &(code, n) in want {
        let set = db.set(code).unwrap_or_else(|| panic!("no booster {code}"));
        assert_eq!(set.kind, SetKind::Character, "{code}");
        let ids: BTreeSet<CardId> = set.cards.iter().map(|(c, _)| *c).collect();
        assert_eq!(ids.len(), n, "{code}");
    }
    // Upstream's fractional weights are kept (Dartz's Envoys, 15/13).
    const BLS_ENVOY: CardId = 72989439;
    let w = db.set("DARTZ").unwrap().weight(BLS_ENVOY);
    assert!((w - 15.0 / 13.0).abs() < 1e-9, "{w}");
}

#[test]
fn a_run_as_bandit_keith() {
    let db = db();
    let data = data();
    let mut profile = Profile::default();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert!(s.choose_character_at(&data, &profile, "bandit_keith", 0, 0, 0).is_err(), "locked");
    profile.award("joey_wheeler", 0);
    assert_eq!(s.choose_character_at(&data, &profile, "bandit_keith", 0, 0, 0), Ok(None));
    assert_eq!(s.rogue.as_ref().unwrap().sigils, ["ancient_gear"]);
    const BARREL_DRAGON: CardId = 81480460;
    assert_eq!(s.in_trunk(BARREL_DRAGON), 1, "{:?}", s.trunk);
    let packs = s.open_starting_packs(&db, &data, 3).unwrap();
    let sets: Vec<&str> = packs.iter().map(|p| p.set.as_str()).collect();
    assert_eq!(sets, ["BANDIT-KEITH", "BANDIT-KEITH", "PSV", "MRD"]);
}

#[test]
fn ryou_bakura_opens_four_random_packs() {
    let db = db();
    let data = data();
    let mut profile = Profile::default();
    profile.feats.insert("normal_win".into(), 1);
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert_eq!(s.choose_character_at(&data, &profile, "ryou_bakura", 0, 0, 0), Ok(None));
    assert_eq!(s.rogue.as_ref().unwrap().sigils, ["duelists_catalogue"]);
    let mut seen = Vec::new();
    for seed in 0..40 {
        let mut s = s.clone();
        let packs = s.open_starting_packs(&db, &data, seed).unwrap();
        assert_eq!(packs.len(), 4);
        let sets: BTreeSet<&str> = packs.iter().map(|p| p.set.as_str()).collect();
        assert_eq!(sets.len(), 4, "four different sets: {sets:?}");
        for code in sets {
            let set = db.set(code).unwrap();
            assert!(set.shop_chance.is_none(), "{code} is sold in some shops only");
            seen.push(set.kind);
        }
    }
    assert!(seen.contains(&SetKind::Character), "the duelists' boosters are among them");
    assert!(seen.contains(&SetKind::Pack));
}

/// Ryou Bakura's Loadout II, Fortune's Favorite: locked until a Challenge
/// Lv. 2 win as him; then four of one booster from its table, and a relic
/// from that booster's list, given when the packs open. (The table is set
/// here, so this checks the mechanism, not the imported data.)
#[test]
fn fortune_favorite_opens_one_booster_four_times_with_its_relic() {
    let db = db();
    let mut data = data();
    let relic_of = |id: &str| data.character(id).unwrap().loadouts[0].relic.clone();
    let table: BTreeMap<String, Vec<String>> = [
        ("YAMI-YUGI".to_string(), vec![relic_of("yami_yugi")]),
        ("SETO-KAIBA".to_string(), vec![relic_of("seto_kaiba"), relic_of("joey_wheeler")]),
    ]
    .into_iter()
    .collect();
    let ryou = data.characters.iter_mut().find(|c| c.id == "ryou_bakura").unwrap();
    ryou.loadouts.truncate(1);
    ryou.loadouts.push(Loadout {
        name: "Fortune's Favorite".into(),
        packs: Vec::new(),
        staples: Vec::new(),
        relic: String::new(),
        favored: Vec::new(),
        random_packs: false,
        copies_deck: false,
        booster_relics: table.clone(),
        ready: true,
    });
    let mut profile = Profile::default();
    profile.feats.insert("normal_win".into(), 1);
    let fresh = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);

    let mut s = fresh.clone();
    assert_eq!(s.choose_character_at(&data, &profile, "ryou_bakura", 1, 0, 0), Err(()), "locked before a Lv. 2 win");
    profile.award("ryou_bakura", 1);
    assert_eq!(s.choose_character_at(&data, &profile, "ryou_bakura", 1, 0, 0), Err(()), "a Lv. 1 win isn't enough");
    profile.award("ryou_bakura", LOADOUT_II_LEVEL);
    assert_eq!(s.choose_character_at(&data, &profile, "ryou_bakura", 1, 0, 0), Ok(None));
    assert!(s.rogue.as_ref().unwrap().sigils.is_empty(), "the relic comes with the packs");

    let mut drawn = BTreeSet::new();
    for seed in 0..30 {
        let mut s = s.clone();
        let packs = s.open_starting_packs(&db, &data, seed).unwrap();
        assert_eq!(packs.len(), START_PACKS as usize);
        let code = packs[0].set.clone();
        assert!(packs.iter().all(|p| p.set == code), "one booster four times: {:?}", packs.iter().map(|p| &p.set).collect::<Vec<_>>());
        let sigils = &s.rogue.as_ref().unwrap().sigils;
        assert_eq!(sigils.len(), 1, "one starting relic: {sigils:?}");
        assert!(table[&code].contains(&sigils[0]), "{} doesn't fit {code}", sigils[0]);
        drawn.insert(code);
    }
    assert_eq!(drawn.len(), 2, "either booster can be drawn: {drawn:?}");
}

#[test]
fn copycat_duels_with_the_opponents_deck() {
    let db = db();
    let data = data();
    let mut profile = Profile::default();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    assert!(s.choose_character_at(&data, &profile, "copycat", 0, 0, 0).is_err(), "locked");
    profile.award("yami_yugi", 4);
    assert!(s.choose_character_at(&data, &profile, "copycat", 0, 0, 0).is_err(), "Challenge Lv. 5 opens Copycat");
    profile.award("seto_kaiba", 5);
    assert_eq!(s.choose_character_at(&data, &profile, "copycat", 0, 0, 0), Ok(None));
    assert!(s.open_starting_packs(&db, &data, 1).unwrap().is_empty());
    let run = s.rogue.as_ref().unwrap();
    assert!(run.copies_deck());
    assert_eq!(run.stage, Stage::Ready, "no packs to open");
    assert_eq!(run.sigils, ["echo_glass"]);

    let (main, extra) = s.duel_decks(&db, &data);
    let (_, list) = run.foe(&data);
    let mut theirs = opponent_deck(&db, list);
    assert_eq!(extra, opponent_extra(&db, list));
    assert_eq!(main.last(), Some(&COPYCAT), "one Copycat added");
    if theirs.iter().filter(|&&c| c == COPYCAT).count() >= 3 {
        let i = theirs.iter().position(|&c| c == COPYCAT).unwrap();
        theirs.remove(i);
    }
    theirs.push(COPYCAT);
    assert_eq!(main, theirs);
    assert_eq!(s.deck_problem(&db), None, "its own Deck doesn't matter");
}

#[test]
fn feats_open_duelists() {
    let data = data();
    let open = |p: &Profile, id: &str| data.character(id).unwrap().open(p);
    let mut profile = Profile::default();
    let mut run = FeatProgress::default();
    // Mokuba: 300 coins held once, in any run.
    run.raise("max_gold", 250);
    profile.observe(&mut run);
    assert!(!open(&profile, "mokuba_kaiba"));
    run.raise("max_gold", 300);
    profile.observe(&mut run);
    assert!(open(&profile, "mokuba_kaiba"));
    // Duke: 10 dice rolled and 10 coins tossed, across runs; a run's count
    // is credited once.
    run.count("dice_rolled", 12);
    run.count("coins_tossed", 6);
    profile.observe(&mut run);
    profile.observe(&mut run);
    assert_eq!(profile.feat("dice_and_coins"), 6);
    let mut next = FeatProgress::default();
    next.count("coins_tossed", 4);
    profile.observe(&mut next);
    assert!(open(&profile, "duke_devlin"));
    // Solomon: 50 singles across runs.
    let mut a = FeatProgress::default();
    a.counts.insert("singles_bought".into(), 30);
    profile.observe(&mut a);
    a.counts.insert("singles_bought".into(), 40);
    profile.observe(&mut a);
    assert!(!open(&profile, "solomon_muto"));
    let mut b = FeatProgress::default();
    b.counts.insert("singles_bought".into(), 10);
    profile.observe(&mut b);
    assert_eq!(profile.feat("singles_bought"), 50);
    assert!(open(&profile, "solomon_muto"));
    // Every feat duelist's rule names a feat the game counts.
    for c in &data.characters {
        if let Some(UnlockRule::Feat { metric, .. }) = &c.unlock_by {
            assert!(FEATS.contains(&metric.as_str()), "{}: {metric}", c.id);
        }
    }
    let feat_duelists = data.characters.iter().filter(|c| matches!(c.unlock_by, Some(UnlockRule::Feat { .. }))).count();
    assert_eq!(feat_duelists, 15);
}

#[test]
fn a_duels_feats() {
    let db = db();
    // (Dark Magician has two arts: the first's passcode.)
    let card = |name: &str| if name == "Dark Magician" { 46986414 } else { db.find_by_name(name).unwrap() };
    let stats = |lp: i32| {
        let mut s = DuelStats::default();
        s.my_lp = Some(lp);
        s
    };
    // Tea Gardner: won with 10,000 LP.
    let deck = vec![card("Dark Magician"); 40];
    assert!(duel_feats(true, false, &deck, &db, &stats(10_000)).contains(&"ten_thousand_lp"));
    assert!(!duel_feats(false, false, &deck, &db, &stats(10_000)).contains(&"ten_thousand_lp"), "a loss");
    // Ryou Bakura: monsters only. Rebecca: no card twice.
    assert!(duel_feats(true, false, &deck, &db, &stats(100)).contains(&"normal_win"));
    assert!(!duel_feats(true, false, &deck, &db, &stats(100)).contains(&"singleton_win"));
    let mixed = vec![card("Dark Magician"), card("Pot of Greed"), card("Kuriboh")];
    let feats = duel_feats(true, false, &mixed, &db, &stats(100));
    assert!(feats.contains(&"singleton_win") && !feats.contains(&"normal_win"), "{feats:?}");
    // Serenity: a boss beaten with 500 LP or less.
    assert!(duel_feats(true, true, &mixed, &db, &stats(500)).contains(&"clutch_boss"));
    assert!(!duel_feats(true, false, &mixed, &db, &stats(500)).contains(&"clutch_boss"), "not a boss");
    // PaniK: 60 cards. Paradox Brothers: six Level 5+ monsters.
    let sixty = vec![card("Kuriboh"); 60];
    assert!(duel_feats(true, false, &sixty, &db, &stats(1)).contains(&"sixty_win"));
    let big = vec![card("Dark Magician"); 6];
    assert!(duel_feats(true, false, &big, &db, &stats(1)).contains(&"tribute_roster"));
    // Marik: two Rituals, counted in a lost duel too. Anubis, Shadi.
    let mut s = DuelStats::default();
    (s.rituals, s.banished, s.fusion_summons) = (2, 5, 1);
    assert_eq!(duel_feats(false, false, &mixed, &db, &s), ["two_rituals"]);
    let won = duel_feats(true, false, &mixed, &db, &s);
    assert!(won.contains(&"five_banished") && won.contains(&"fusion_win"), "{won:?}");
    // Noah: all six Attributes.
    let six: Vec<CardId> = ["Dark Magician", "Mystical Elf", "Hinotama Soul", "Aqua Madoor", "Harpie Lady", "Giant Soldier of Stone"]
        .iter()
        .map(|n| card(n))
        .collect();
    assert!(duel_feats(true, false, &six, &db, &stats(1)).contains(&"six_attributes"));
    assert!(!duel_feats(true, false, &six[1..], &db, &stats(1)).contains(&"six_attributes"));
}

#[test]
fn a_won_duel_counts_toward_the_feats() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    s.choose_character(&data, "yami_yugi", 0).unwrap();
    s.open_starting_packs(&db, &data, 3).unwrap();
    s.rogue.as_mut().unwrap().starter_packs_opened();
    let mut stats = DuelStats::default();
    (stats.my_lp, stats.dice_rolled, stats.coins_tossed) = (Some(10_000), 2, 3);
    s.record_rogue_result(true, &Scorecard::flat("Win", 10), &stats, &db, &data, 7);
    let run = s.rogue.as_mut().unwrap();
    assert_eq!(run.feats.met.get("ten_thousand_lp"), Some(&1));
    assert_eq!(run.feats.counts.get("dice_rolled"), Some(&2));
    assert_eq!(run.feats.met.get("relic_variety"), Some(&1));
    let mut profile = Profile::default();
    profile.observe(&mut run.feats);
    assert!(data.character("tea_gardner").unwrap().open(&profile));
    assert_eq!(profile.feat("dice_and_coins"), 2);
}
