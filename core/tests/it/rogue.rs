//! Rogue Mode: runs, sigils, the round shop, opponents and rewards.

use std::collections::BTreeSet;

use duel_core::card::Rarity;
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const BEWD: CardId = 89631139; // dragon 3000/2500
const CELTIC: CardId = 91152256; // warrior 1400/1200
const SILVER_FANG: CardId = 90357090; // beast 1200/800

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// The Rogue data without duelists: runs start with a choice of sigils.
fn sigil_start() -> RogueData {
    let mut d = data();
    d.characters.clear();
    d
}

fn rogue_save(db: &CardDb) -> SaveData {
    SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(&data()), 5)
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A save sitting in the shop with `coins`.
fn in_shop(db: &CardDb, coins: u32) -> SaveData {
    let mut s = rogue_save(db);
    let run = s.rogue.as_mut().unwrap();
    run.round = 1;
    run.stage = Stage::Ready;
    run.shop = Some(ShopOffer::roll(db, &data(), &run.sigils, 9));
    s.coins = coins;
    s
}

#[test]
fn rogue_saves_start_a_run_and_need_20_cards() {
    let db = db();
    let s = rogue_save(&db);
    assert!(s.deck.is_empty() && s.trunk.is_empty());
    assert_eq!(s.coins, 0);
    assert_eq!(s.deck_min(), ROGUE_DECK_MIN);
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.stage, Stage::ChooseCharacter, "a run starts by picking a duelist");
    let without = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&sigil_start()), 5);
    let run = without.rogue.as_ref().unwrap();
    assert!(matches!(&run.stage, Stage::ChooseSigil { offers } if offers.len() == START_SIGIL_CHOICES));

    let story = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, Some(&data()), 5);
    assert_eq!(story.deck_min(), DECK_MIN);
    assert!(story.rogue.is_none());

    let mut s = s;
    s.deck = vec![SILVER_FANG; 3].into_iter().chain(std::iter::repeat_n(CELTIC, 3)).collect();
    assert!(!s.deck_ok(&db));
    s.deck = db.ids_in_set("lob").into_iter().filter(|&id| !db.get(id).unwrap().is_extra_deck()).take(20).collect();
    assert!(s.deck_ok(&db), "{:?}", s.deck_problem(&db));
}

#[test]
fn old_save_without_run_loads() {
    let json = r#"{"mode":"rogue","slot":0,"start":"scratch","created_unix":1,"coins":3000,
        "trunk":{},"deck":[],"wins":0,"losses":0}"#;
    let s: SaveData = serde_json::from_str(json).unwrap();
    assert!(s.rogue.is_none());
}

#[test]
fn run_flow_sigil_packs_and_save_roundtrip() {
    let db = db();
    let data = sigil_start();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let run = s.rogue.as_mut().unwrap();
    let Stage::ChooseSigil { offers } = run.stage.clone() else { panic!() };
    assert_eq!(run.choose_sigil(&data, &offers[0]), Ok(None));
    assert!(run.choose_sigil(&data, &offers[1]).is_err(), "only one starting sigil");
    assert_eq!(run.stage, Stage::StarterPacks);

    let packs = s.open_free_packs(&db, &data, START_PACKS, 3).unwrap();
    assert_eq!(packs.len(), START_PACKS as usize);
    let codes: Vec<&str> = pack_sets(&db).iter().map(|s| s.code.as_str()).collect();
    assert!(packs.iter().all(|p| codes.contains(&p.set.as_str())));
    assert_eq!(s.coins, 0, "starting packs are free");
    let cards: u32 = s.trunk.values().sum();
    assert_eq!(cards as usize, packs.iter().map(|p| p.cards.len()).sum::<usize>());
    s.rogue.as_mut().unwrap().starter_packs_opened();
    assert_eq!(s.rogue.as_ref().unwrap().stage, Stage::Ready);

    let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

#[test]
fn eight_wins_win_the_run_and_a_loss_ends_it() {
    let db = db();
    let data = data();
    let rounds = data.rounds();
    let mut s = rogue_save(&db);
    s.rogue.as_mut().unwrap().stage = Stage::Ready;
    for round in 0..rounds {
        let mut st = DuelStats::new(4000);
        st.turn = 6;
        let score = scorecard(true, false, &st);
        assert!(score.total >= VICTORY);
        assert_eq!(s.record_rogue_result(true, &score, &st, &db, &data, round as u64), score.total);
        // After a Shadow Duel, a cursed sigil first; then the shop.
        if let Some(offer) = s.rogue.as_ref().unwrap().cursed_offer.clone() {
            assert!(data.round(round).shadow);
            assert!(!s.rogue.as_ref().unwrap().shop_open(), "the shop waits for the pick");
            s.choose_cursed(&db, &data, &offer.options[0]).unwrap();
        }
        let run = s.rogue.as_mut().unwrap();
        if round + 1 < rounds {
            assert_eq!(run.stage, Stage::Ready);
            assert!(run.shop_open(), "the shop opens after a win");
        }
    }
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.stage, Stage::Won);
    assert_eq!(run.round, rounds);
    assert_eq!(s.wins, rounds);
    assert_eq!((run.stats.duels, run.stats.turns), (rounds, 6 * rounds));
    assert_eq!(run.grade(), Some('S'), "6 turns a duel");
    assert!(run.fate.is_none());

    let mut s = rogue_save(&db);
    s.rogue.as_mut().unwrap().stage = Stage::Ready;
    let lost = DuelStats::default();
    assert_eq!(s.record_rogue_result(false, &scorecard(false, false, &lost), &lost, &db, &data, 1), 0);
    let run = s.rogue.as_ref().unwrap();
    assert_eq!(run.stage, Stage::Lost);
    assert!(run.is_over());
    let fate = run.fate.as_ref().expect("a lost run says how");
    assert_eq!((fate.round, &fate.opponent), (0, &run.opponent(&data).name));
    assert_eq!(run.grade(), Some('D'), "no rounds cleared");
}

#[test]
fn a_draw_ends_the_run() {
    let db = db();
    let mut s = rogue_save(&db);
    s.rogue.as_mut().unwrap().stage = Stage::Ready;
    let won = DuelResult::Draw.won_by(0);
    assert!(!won);
    s.record_rogue_result(won, &scorecard(won, false, &DuelStats::default()), &DuelStats::default(), &db, &data(), 1);
    assert_eq!(s.rogue.as_ref().unwrap().stage, Stage::Lost);
}

#[test]
fn opponents_and_shop_use_every_set() {
    let db = db();
    let data = data();
    // A deck with an Extra Deck: Seto Kaiba's Tier 4.
    let kaiba = data.opponent_by_id("seto_kaiba").unwrap();
    let last = kaiba.decks.iter().find(|d| d.tier == 4).unwrap();
    let offer = ShopOffer::roll(&db, &data, &[], 3);
    assert_eq!(offer.pack_sets.len(), SHOP_PACKS);
    assert!(offer.pack_sets.iter().all(|code| db.set(code).is_some()));
    // An old offer without pack sets sells the starting set.
    let old = ShopOffer { pack_sets: vec![], ..offer };
    assert_eq!(old.pack_set(0), START_SET);
    // The opponent's Extra Deck is their deck's.
    let extra = opponent_extra(&db, last);
    assert!(!extra.is_empty() && extra.len() <= EXTRA_MAX);
    assert!(extra.iter().all(|&id| db.get(id).unwrap().is_extra_deck()));
    assert!(opponent_deck(&db, last).iter().all(|&id| !db.get(id).unwrap().is_extra_deck()));
}

#[test]
fn shop_offer_and_purchases() {
    let db = db();
    let data = data();
    let owned = ids(&["warrior_blade"]);
    let offer = ShopOffer::roll(&db, &data, &owned, 4);
    assert_eq!(offer.cards.len(), SHOP_CARDS);
    assert_eq!(offer.packs.len(), SHOP_PACKS);
    assert!(offer.sigils.iter().all(|(s, _)| !owned.contains(s)));
    assert_eq!(offer.sigils.len(), SHOP_SIGILS);
    assert!(offer.sigils.iter().all(|(s, _)| s != "chaos_orb"), "fusions are never sold");
    // Any card in the database, at its shop rarity, no repeats.
    assert!(offer.cards.iter().all(|(id, r, _)| db.get(*id).is_some() && *r == card_rarity(&db, *id)));
    let unique: BTreeSet<CardId> = offer.cards.iter().map(|c| c.0).collect();
    assert_eq!(unique.len(), offer.cards.len());

    let mut s = in_shop(&db, 1000);
    let o = s.rogue.as_ref().unwrap().shop.as_ref().unwrap();
    let (id, rarity, _) = o.cards[0];
    assert_eq!(s.buy_offer_card(&db, &data, 0), Ok(id));
    assert_eq!(s.coins, 1000 - card_price(rarity));
    assert!(s.in_trunk(id) >= 1);
    assert_eq!(s.buy_offer_card(&db, &data, 0), Err(ShopError::SoldOut));

    let before = s.coins;
    let code = s.shop_offer().unwrap().pack_set(1).to_string();
    let pack = s.buy_offer_pack(&db, &data, 1, 7).unwrap();
    assert_eq!(pack.cards.len(), data.packs.pack_size(db.set(&code).unwrap()));
    assert_eq!(s.coins, before - data.packs.price);
    assert_eq!(s.buy_offer_pack(&db, &data, 1, 7).unwrap_err(), ShopError::SoldOut);

    let before = s.coins;
    let (sigil, _) = s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(s.coins, before - data.sigil(&sigil).unwrap().price);
    assert!(s.rogue.as_ref().unwrap().sigils.contains(&sigil));
    assert_eq!(s.buy_offer_sigil(&data, 0), Err(ShopError::SoldOut));

    let mut poor = in_shop(&db, 0);
    assert!(matches!(poor.buy_offer_card(&db, &data, 0), Err(ShopError::NotEnoughCoins { .. })));
    assert!(matches!(poor.buy_offer_pack(&db, &data, 0, 1), Err(ShopError::NotEnoughCoins { .. })));
    assert!(poor.trunk.is_empty());

    let mut ready = rogue_save(&db);
    assert_eq!(ready.buy_offer_card(&db, &data, 0), Err(ShopError::NotInShop));
}

fn boosted_duel(boosts: [Vec<StatBoost>; 2]) -> Duel {
    let cfg = DuelConfig { boosts, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    d.players[0].monsters[1] = Some(FieldCard::new(BEWD, Position::FaceUpAttack, 0));
    d.players[0].monsters[2] = Some(FieldCard::new(CELTIC, Position::FaceDownDefense, 0));
    d.players[1].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
    d
}

fn boost(data: &RogueData, id: &str) -> StatBoost {
    data.sigil(id).unwrap().boost()
}

#[test]
fn sigils_boost_only_their_owners_face_up_monsters() {
    let data = data();
    let d = boosted_duel([vec![boost(&data, "warrior_blade")], vec![]]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 300);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200, "DEF unchanged");
    assert_eq!(d.atk(CardRef::monster(0, 1)), 3000, "not a Warrior");
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1400, "face-down");
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400, "opponent's Warrior");

    let d = boosted_duel([vec![boost(&data, "warrior_blade"), boost(&data, "dragon_crest")], vec![]]);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 3400);
    assert_eq!(d.def(CardRef::monster(0, 1)), 2900, "Dragon Crest raises DEF");

    let d = boosted_duel(Default::default());
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400, "no sigils outside Rogue");
}

#[test]
fn attribute_and_beast_warrior_sigils() {
    let db = db();
    let data = data();
    let card = |race: &str, attr: &str| {
        db.ids()
            .into_iter()
            .filter_map(|id| db.get(id))
            .find(|c| {
                (race.is_empty() || c.race.as_deref() == Some(race))
                    && c.attribute.as_deref() == Some(attr)
                    && !c.is_extra_deck()
            })
            .unwrap()
            .clone()
    };
    let bw = card("beast-warrior", "earth");
    let light = card("", "light");
    let dark = card("fiend", "dark");
    assert!(data.sigil("warrior_blade").unwrap().matches(&bw));
    let chaos = data.sigil("chaos_orb").unwrap();
    assert!(chaos.matches(&light) && chaos.matches(&dark) && !chaos.matches(&bw));
    assert!(data.sigil("fiend_horn").unwrap().matches(&dark));
    assert!(!data.sigil("light_orb").unwrap().matches(&dark));

    // In a duel: Chaos Orb gives +400 ATK only.
    let cfg = DuelConfig { boosts: [vec![chaos.boost()], vec![]], ..Default::default() };
    let (mut d, _) = Duel::new(db.clone(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].monsters[0] = Some(FieldCard::new(light.id, Position::FaceUpAttack, 0));
    assert_eq!(d.atk(CardRef::monster(0, 0)), light.atk + 400);
    assert_eq!(d.def(CardRef::monster(0, 0)), light.def);
}

#[test]
fn sigil_data_and_texts() {
    let data = data();
    // The regular and fused ones, and the 56 cursed (Glass Shard among them).
    assert!(data.sigils.len() >= 86 + 55);
    assert_eq!(data.sigils.iter().filter(|s| s.cursed).count(), 56);
    assert_eq!(data.rounds(), 9);
    // Tiers: the first duel 0, then three of each (the opponents' decks).
    let tiers: Vec<u32> = (0..9).map(|r| data.round(r).tier).collect();
    assert_eq!(tiers, [0, 1, 1, 2, 2, 2, 3, 3, 3]);
    assert_eq!(data.round(99).tier, 3);
    // LP and Shadow Duels come from the round, not the opponent.
    let lp: Vec<i32> = (0..9).map(|r| data.round(r).lp).collect();
    assert_eq!(lp, [3000, 4000, 4500, 6000, 6000, 6500, 7500, 7500, 8000]);
    let shadow: Vec<u32> = (0..9).filter(|&r| data.round(r).shadow).map(|r| r + 1).collect();
    assert_eq!(shadow, [3, 6, 9]);
    let text = |id: &str| data.sigil(id).unwrap().text();
    assert_eq!(text("warrior_blade"), "Warrior and Beast-Warrior monsters you control gain 300 ATK.");
    assert_eq!(text("light_orb"), "LIGHT monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("dark_orb"), "DARK monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("fiend_horn"), "Fiend monsters you control gain 300 ATK.");
    assert_eq!(text("wildwood_charm"), "Insect and Plant monsters you control gain 300 ATK.");
    assert_eq!(text("dragon_crest"), "Dragon monsters you control gain 400 ATK/DEF.");
    assert_eq!(text("chaos_orb"), "LIGHT and DARK monsters you control gain 400 ATK.");
    assert_eq!(text("ancient_gear"), "Machine monsters you control gain 300 ATK.");
    assert_eq!(text("armory_crest"), "Equipped monsters you control gain 300 ATK.");
    assert_eq!(text("beast_fang"), "Beast and Beast-Warrior monsters you control gain 300 ATK.");
    assert_eq!(text("demonic_sword"), "Monsters you control gain 100 ATK.");
    assert_eq!(text("earth_orb"), "EARTH monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("ember_orb"), "FIRE monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("gale_orb"), "WIND monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("tide_orb"), "WATER monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("granite_heart"), "Rock monsters you control gain 300 ATK.");
    assert_eq!(
        text("magician_staff"),
        "Spellcaster and \"Dark Magician\" monsters you control gain 300 ATK. \"Dark Magician\" monsters you control gain 300 more ATK."
    );
    assert_eq!(text("normal_power"), "Normal Monsters you control gain 400 ATK.");
    assert_eq!(text("scales_and_claws"), "Dinosaur and Reptile monsters you control gain 300 ATK.");
    assert_eq!(text("shell_spikes"), "Aqua, Fish and Sea Serpent monsters you control gain 300 ATK.");
    assert_eq!(text("silver_halo"), "Fairy monsters you control gain 300 ATK.");
    assert_eq!(text("tiny_courage"), "Level 3 or lower monsters you control gain 400 ATK.");
    assert_eq!(text("tribute_power"), "Level 5 or higher monsters you control gain 400 ATK.");
    assert_eq!(text("veterans_might"), "Level 4 monsters you control gain 200 ATK/DEF.");
    assert_eq!(text("wind_plume"), "Winged Beast monsters you control gain 300 ATK.");
    assert_eq!(text("zombie_crystal"), "Zombie monsters you control gain 300 ATK.");
    // Old save ids still resolve.
    assert_eq!(data.sigil("warriors_might").unwrap().id, "warrior_blade");
    assert_eq!(data.sigil("botany_expert").unwrap().id, "wildwood_charm");
    assert_eq!(data.sigil("dragons_roar").unwrap().id, "dragon_crest");
}

const DARK_MAGICIAN: CardId = 46986414; // spellcaster 2500/2100
const THIRTEENTH_GRAVE: CardId = 32864; // normal zombie, Level 3
const INSECT_SOLDIERS: CardId = 7019529; // effect insect, Level 3
const MASKED_SORCERER: CardId = 10189126; // effect spellcaster, Level 4
const LEOGUN: CardId = 10538007; // normal beast, Level 5
const SILVER_BOW: CardId = 1557499; // equip spell

#[test]
fn new_sigil_conditions() {
    let db = db();
    let data = data();
    let card = |id: CardId| db.get(id).unwrap().clone();
    let has = |sigil: &str, id: CardId| data.sigil(sigil).unwrap().matches(&card(id));

    assert!(has("normal_power", THIRTEENTH_GRAVE) && has("normal_power", LEOGUN));
    assert!(!has("normal_power", INSECT_SOLDIERS) && !has("normal_power", MASKED_SORCERER));
    assert!(has("tiny_courage", THIRTEENTH_GRAVE) && has("tiny_courage", INSECT_SOLDIERS));
    assert!(!has("tiny_courage", MASKED_SORCERER) && !has("tiny_courage", LEOGUN));
    assert!(has("veterans_might", MASKED_SORCERER) && !has("veterans_might", LEOGUN));
    assert!(!has("veterans_might", INSECT_SOLDIERS));
    assert!(has("tribute_power", LEOGUN) && has("tribute_power", DARK_MAGICIAN));
    assert!(!has("tribute_power", MASKED_SORCERER));
    assert!(has("magician_staff", MASKED_SORCERER) && !has("magician_staff", LEOGUN));
    assert!(has("demonic_sword", LEOGUN) && has("demonic_sword", INSECT_SOLDIERS));
    assert!(!has("demonic_sword", SILVER_BOW), "only monsters");
    assert!(!has("armory_crest", LEOGUN), "not equipped");

    let duel = |sigils: &[&str]| {
        let boosts = sigils.iter().flat_map(|s| data.sigil(s).unwrap().boosts()).collect();
        let cfg = DuelConfig { boosts: [boosts, vec![]], ..Default::default() };
        let (mut d, _) = Duel::new(db.clone(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
        d.players[0].monsters[0] = Some(FieldCard::new(DARK_MAGICIAN, Position::FaceUpAttack, 0));
        d.players[0].monsters[1] = Some(FieldCard::new(MASKED_SORCERER, Position::FaceUpAttack, 0));
        d.players[0].monsters[2] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
        d.players[0].monsters[3] = Some(FieldCard::new(CELTIC, Position::FaceDownDefense, 0));
        d.players[0].monsters[4] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 0));
        d.players[0].spell_traps[0] =
            Some(FieldCard { equipped_to: Some(CardRef::monster(0, 4)), ..FieldCard::new(SILVER_BOW, Position::FaceUpAttack, 0) });
        d
    };
    let m = |p| CardRef::monster(0, p);

    // Magician Staff: +600 for Dark Magician, +300 for other Spellcasters.
    let d = duel(&["magician_staff"]);
    assert_eq!(d.atk(m(0)), 2500 + 600);
    assert_eq!(d.atk(m(1)), 900 + 300);
    assert_eq!(d.atk(m(2)), 1400);

    // Armory Crest: only the equipped monster.
    let plain = duel(&[]);
    let d = duel(&["armory_crest"]);
    assert_eq!(d.atk(m(4)), plain.atk(m(4)) + 300);
    assert_eq!(d.atk(m(2)), 1400);

    // Demonic Sword: every face-up monster.
    let d = duel(&["demonic_sword"]);
    assert_eq!(d.atk(m(0)), 2600);
    assert_eq!(d.atk(m(2)), 1500);
    assert_eq!(d.atk(m(3)), 1400, "face-down");

    // Veteran's Might: Level 4s gain DEF too.
    let d = duel(&["veterans_might"]);
    assert_eq!(d.def(m(1)), 1400 + 200);
    assert_eq!(d.def(m(2)), 1200 + 200);
    assert_eq!(d.def(m(0)), 2100);
}

#[test]
fn sigils_for_and_bonus_off_the_field() {
    let db = db();
    let data = data();
    let dm = db.get(DARK_MAGICIAN).unwrap();
    let mut run = RogueRun::new(&data, 1);
    run.add_sigil(&data, "warrior_blade");
    run.add_sigil(&data, "magician_staff");
    run.add_sigil(&data, "armory_crest");
    let names: Vec<&str> = run.sigils_for(&data, dm).iter().map(|s| s.id.as_str()).collect();
    assert_eq!(names, ["magician_staff"]);
    assert_eq!(run.sigil_bonus(&data, dm), (600, 0));
    let celtic = db.get(CELTIC).unwrap();
    assert_eq!(run.sigil_bonus(&data, celtic), (300, 0), "Armory Crest needs an Equip Card");
}

#[test]
fn light_and_dark_orbs_fuse_into_chaos_orb() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    assert!(run.add_sigil(&data, "light_orb").is_none());
    let f = run.add_sigil(&data, "dark_orb").expect("fusion");
    assert_eq!(f.result, "chaos_orb");
    assert_eq!(f.materials, ids(&["light_orb", "dark_orb"]));
    assert_eq!(run.sigils, ids(&["chaos_orb"]), "the materials are gone");
    assert_eq!(run.boosts(&data).len(), 1, "no stacking");

    // The materials (and the fusion) are never offered again.
    let gone = ["light_orb", "dark_orb", "chaos_orb"];
    assert!(data.obtainable(&run.sigils).iter().all(|s| !gone.contains(&s.as_str())));
    for seed in 0..20 {
        let o = ShopOffer::roll(&db, &data, &run.sigils, seed);
        assert!(o.sigils.iter().all(|(s, _)| !gone.contains(&s.as_str())));
    }
    for seed in 0..20 {
        let Stage::ChooseSigil { offers } = RogueRun::new(&sigil_start(), seed).stage else { panic!() };
        assert!(offers.iter().all(|s| s != "chaos_orb"));
    }
}

#[test]
fn buying_the_second_orb_fuses() {
    let db = db();
    let data = data();
    let mut s = in_shop(&db, 1000);
    let run = s.rogue.as_mut().unwrap();
    run.sigils = ids(&["warrior_blade", "light_orb"]);
    if let Some(o) = &mut run.shop {
        o.sigils = vec![("dark_orb".into(), false), ("light_orb".into(), false)];
    }
    let (id, fusion) = s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(id, "dark_orb");
    assert_eq!(fusion.unwrap().result, "chaos_orb");
    assert_eq!(s.rogue.as_ref().unwrap().sigils, ids(&["warrior_blade", "chaos_orb"]));
    // A spent material can't be bought back.
    assert_eq!(s.buy_offer_sigil(&data, 1), Err(ShopError::SoldOut));
}

#[test]
fn old_save_sigil_ids_load() {
    let data = data();
    let json = r#"{"round":0,"sigils":["warriors_might"],"stage":"ready"}"#;
    let run: RogueRun = serde_json::from_str(json).unwrap();
    let names: Vec<_> = run.owned(&data).map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Warrior Blade"]);
    assert!(!data.obtainable(&run.sigils).contains(&"warrior_blade".to_string()));
}

#[test]
fn starting_lp_is_applied() {
    let cfg = DuelConfig { starting_lp: Some([8000, 6000]), ..Default::default() };
    let (d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn stats_tally_and_scorecard() {
    let db = db();
    let pot = 55144522; // Pot of Greed
    let mut st = DuelStats::new(1000);
    st.tally(
        &[
            Event::Draw { player: 0, card: CELTIC },
            Event::TurnStart { turn: 1, player: 0 },
            Event::Draw { player: 0, card: CELTIC },
            Event::Summon { player: 0, card: CELTIC, zone: 0, set: false },
            Event::Summon { player: 1, card: CELTIC, zone: 0, set: false },
            Event::FlipSummon { player: 0, card: SILVER_FANG, zone: 1 },
            Event::Tribute { player: 0, card: CELTIC },
            Event::Summon { player: 0, card: BEWD, zone: 0, set: false },
            Event::Summon { player: 0, card: CELTIC, zone: 2, set: true },
            Event::SetSpellTrap { player: 0, zone: 0, card: 0, field: false },
            Event::Activate { player: 0, card: pot, targets: vec![], link: 1 },
            Event::Activate { player: 1, card: pot, targets: vec![], link: 1 },
            Event::Banished { player: 1, card: CELTIC, by: 0 },
            Event::Banished { player: 0, card: CELTIC, by: 1 },
            Event::Destroyed { player: 1, card: CELTIC, battle: true },
            Event::Destroyed { player: 1, card: CELTIC, battle: false },
            Event::Destroyed { player: 0, card: CELTIC, battle: true },
            Event::LpChanged { player: 1, delta: -400, lp: 600, battle: false },
            Event::LpChanged { player: 0, delta: -500, lp: 7500, battle: true },
            Event::LpChanged { player: 1, delta: -1400, lp: 0, battle: true },
        ],
        0,
        &db,
    );
    assert_eq!(st.turn, 1);
    assert_eq!(st.draws, 1, "the opening hand is not counted");
    assert_eq!((st.summons, st.normal_summons, st.tribute_summons, st.flip_summons), (3, 2, 1, 1));
    assert_eq!((st.monsters_set, st.spell_traps_set, st.spells), (1, 1, 1));
    assert_eq!(st.banished, 1, "only cards the player banished");
    assert_eq!((st.destroyed_battle, st.destroyed_other), (1, 1));
    assert_eq!((st.damage, st.effect_damage, st.largest_hit, st.overkill), (1800, 400, 1400, 800));
    assert_eq!((st.level5_summons, st.level8_summons), (1, 1));
    assert!(st.took_damage);
    assert!(st.one_turn_kill, "full LP to 0 in the player's turn");
    assert_eq!(st.monster_ids.len(), 3);

    let score = scorecard(true, false, &st);
    let sum: i32 = score.lines.iter().map(|l| l.coins).sum();
    assert_eq!(sum, score.total as i32);
    assert!(score.lines.iter().any(|l| l.label == ONE_TURN_KILL.0));
    assert!(!score.lines.iter().any(|l| l.label == EXACT_LETHAL.0), "800 overkill");
    // Damage dealt 1,800: tiers 500 and 1,500.
    let dmg = score.lines.iter().find(|l| l.label == "Damage dealt").unwrap();
    assert_eq!(dmg.coins, 1 + 2);
    assert_eq!(dmg.value, "1,800");
    assert_eq!(dmg.tiers.map(|t| t.0), Some(2));
    assert!(dmg.tiers.unwrap().1 >= 2);
    let pace = score.lines.iter().find(|l| l.label == "Pace bonus").unwrap();
    assert_eq!(pace.value, "turn 1");
    assert!(pace.tiers.is_some_and(|(got, of)| got == of), "turn 1 reaches every pace tier");
    assert!(score.lines.iter().filter(|l| l.section == Section::Victory).all(|l| l.tiers.is_none()));
    assert!(scorecard(false, false, &st).lines.is_empty());
}

#[test]
fn pace_bonus_and_cost() {
    assert_eq!(pace(2), (205 + 105 + 70 + 60 + 50 + 5, 0));
    assert_eq!(pace(10), (55, 0));
    assert_eq!(pace(15), (5, 35));
    assert_eq!(pace(25), (0, 70 + 60));
    assert_eq!(pace(41), (0, 70 + 120 + 150 + 18));
    let won_on = |turn| {
        let mut st = DuelStats::new(8000);
        st.turn = turn;
        st.took_damage = true;
        st.my_lp = Some(8000);
        scorecard(true, false, &st).total
    };
    assert_eq!(won_on(2), VICTORY + 495);
    assert_eq!(won_on(10), VICTORY + 55);
    assert_eq!(won_on(15), VICTORY, "a slow win still pays the victory");
    assert_eq!(won_on(40), VICTORY);
}

#[test]
fn feats_and_the_cap() {
    let mut st = DuelStats::new(4000);
    st.turn = 30;
    st.opponent_lp = 0;
    st.damage = 4000;
    st.my_lp = Some(300);
    st.took_damage = true;
    st.monsters = (1, 2);
    st.triple_threat = true;
    let score = scorecard(true, true, &st);
    for feat in [EXACT_LETHAL, LOW_LP, BOSS, AGAINST_ALL_ODDS, TRIPLE_THREAT] {
        assert!(score.lines.iter().any(|l| l.label == feat.0 && l.coins == feat.1 as i32), "{}", feat.0);
    }
    assert!(!score.lines.iter().any(|l| l.label == NO_DAMAGE.0));

    let mut big = st.clone();
    for n in [&mut big.summons, &mut big.special_summons, &mut big.tribute_summons, &mut big.fusion_summons, &mut big.attacks] {
        *n = 99;
    }
    big.damage = 99_999;
    big.largest_hit = 99_999;
    big.effect_damage = 99_999;
    big.recovered = 99_999;
    let score = scorecard(true, true, &big);
    assert_eq!(score.total, VICTORY + FEAT_CAP);
    assert!(score.lines.iter().any(|l| l.section == Section::Cap && l.coins < 0));
    let sum: i32 = score.lines.iter().map(|l| l.coins).sum();
    assert_eq!(sum, score.total as i32);
}

#[test]
fn opponent_decks_are_playable() {
    let db = db();
    let data = data();
    assert!(data.opponents.len() > 100);
    for opp in &data.opponents {
        assert!(opp.portrait.is_some(), "{}", opp.name);
        for list in &opp.decks {
            let deck = opponent_deck(&db, list);
            // Every listed Main Deck card, no pending ones.
            assert_eq!(deck.len(), list.size(), "{} tier {}", opp.name, list.tier);
            assert!(deck.iter().all(|id| !list.pending.iter().any(|p| p.id == *id)), "{}", opp.name);
            assert!(opponent_extra(&db, list).iter().all(|&id| db.get(id).unwrap().is_extra_deck()));
        }
    }
    // Every round's tier has opponents, and their decks start a duel.
    for round in 0..data.rounds() {
        let pool = data.candidates(data.round(round).tier);
        assert!(!pool.is_empty(), "round {round}");
        for &(o, d) in pool.iter().take(5) {
            let deck = opponent_deck(&db, &data.opponents[o].decks[d]);
            Duel::new(db.clone(), [deck.clone(), deck], DuelConfig::default()).unwrap();
        }
    }
}

#[test]
fn the_first_duel_is_against_a_tutorial_deck() {
    let data = data();
    let tutors: BTreeSet<&str> = data.candidates(0).iter().map(|&(o, _)| data.opponents[o].id.as_str()).collect();
    assert_eq!(
        tutors,
        BTreeSet::from(["bonz", "espa_roba", "mako_tsunami", "rex_raptor", "tea_gardner", "tristan_taylor", "yugi_muto"])
    );
    for seed in 0..20 {
        let run = RogueRun::new(&data, seed);
        assert_eq!(run.offers.len(), PATH_CHOICES);
        for (i, o) in run.offers.iter().enumerate() {
            assert!(tutors.contains(o.opponent.as_str()));
            assert_eq!(run.offered(&data, i).unwrap().1.tier, 0);
        }
        let names: BTreeSet<&String> = run.offers.iter().map(|o| &o.opponent).collect();
        assert_eq!(names.len(), run.offers.len(), "different opponents");
    }
}

#[test]
fn offers_follow_the_round_tier() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 3);
    run.stage = Stage::Ready;
    run.character = Some("yami_yugi".into());
    for round in 1..data.rounds() {
        let beaten = run.opponent(&data).id.clone();
        run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), round as u64);
        assert_eq!(run.round, round);
        assert!(run.beaten.contains(&beaten));
        let def = data.round(round);
        assert_eq!(run.offers.len(), if def.shadow { 1 } else { PATH_CHOICES }, "round {round}");
        for i in 0..run.offers.len() {
            let (opp, list) = run.offered(&data, i).unwrap();
            assert_eq!(list.tier, def.tier);
            assert_ne!(opp.id, "yami_yugi", "never your own duelist");
            assert!(!run.beaten.contains(&opp.id), "not one beaten this run");
        }
        let (opp, list) = run.foe(&data);
        assert_eq!((opp, list), run.offered(&data, 0).unwrap());
    }
    // A duelist is never offered as themselves, from the first duel on.
    for seed in 0..20 {
        let mut run = RogueRun::new(&data, seed);
        if run.choose_character(&data, "yugi_muto", 0).is_ok() {
            assert!(run.offers.iter().all(|o| o.opponent != "yugi_muto"));
        }
    }
}

#[test]
fn every_round_needs_an_opponent() {
    let data = data();
    let mut opponents = data.opponents.clone();
    for o in &mut opponents {
        o.decks.retain(|d| d.tier != 2);
    }
    opponents.retain(|o| !o.decks.is_empty());
    let err = RogueData::new(data.sigils.clone(), data.rounds.clone(), opponents).unwrap_err();
    assert!(err.to_string().contains("round 4 is tier 2"), "{err}");
    let mut opponents = data.opponents.clone();
    opponents[0].decks[0].main[0].count = 0;
    assert!(RogueData::new(data.sigils.clone(), data.rounds.clone(), opponents).is_err());
    let mut opponents = data.opponents.clone();
    opponents[1].id = opponents[0].id.clone();
    assert!(RogueData::new(data.sigils.clone(), data.rounds.clone(), opponents).is_err());
}

#[test]
fn shop_is_closed_in_round_one_and_old_shop_saves_migrate() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.shop = Some(ShopOffer::roll(&db, &data, &[], 2));
    assert!(!run.shop_open(), "no shop before the first duel");
    run.round = 1;
    assert!(run.shop_open());

    // A run saved while in the old shop stage.
    let offer = ShopOffer::roll(&db, &data, &[], 3);
    let mut old = RogueRun { round: 2, stage: Stage::Shop(offer.clone()), shop: None, ..run };
    old.normalize(Some(&data));
    assert_eq!(old.stage, Stage::Ready);
    assert_eq!(old.shop, Some(offer));
    assert!(old.shop_open());
}

#[test]
fn short_deck_problem() {
    let db = db();
    let mut s = rogue_save(&db);
    assert_eq!(s.deck_problem_short(&db).as_deref(), Some("Not enough cards (20 req.)"));
    s.deck = db.ids_in_set("lob").into_iter().filter(|&id| !db.get(id).unwrap().is_extra_deck()).take(20).collect();
    assert_eq!(s.deck_problem_short(&db), None);
}

#[test]
fn starting_packs_come_from_every_set() {
    let db = db();
    let data = data();
    let codes: BTreeSet<String> = pack_sets(&db).iter().map(|s| s.code.clone()).collect();
    assert!(codes.len() >= 2, "LOB and MRD are in the database");
    let mut seen = BTreeSet::new();
    for seed in 0..60 {
        let mut s = rogue_save(&db);
        for p in s.open_free_packs(&db, &data, START_PACKS, seed).unwrap() {
            assert_eq!(p.cards.len(), data.packs.pack_size(db.set(&p.set).unwrap()));
            seen.insert(p.set);
        }
    }
    assert_eq!(seen, codes, "every set shows up");
}

fn card_named(db: &CardDb, name: &str) -> CardId {
    db.ids().into_iter().find(|id| db.get(*id).is_some_and(|c| c.name == name)).unwrap_or_else(|| panic!("no card {name}"))
}

#[test]
fn categories_are_upstreams() {
    let db = db();
    let data = data();
    // Upstream's 82: 20 Types, 7 Attributes and 55 others; Divine-Beast is
    // never offered.
    assert_eq!(data.categories.len(), 82);
    assert!(data.categories.len() >= GUIDANCE_CHOICES);
    assert!(data.categories.iter().all(|c| c.id != "Divine-Beast"));
    assert_eq!(data.categories.iter().filter(|c| c.broad).count(), 27);
    for c in &data.categories {
        assert!(!c.cards.is_empty(), "{} has no cards", c.id);
        assert!(c.cards.iter().all(|id| db.get(*id).is_some()), "{}: unknown card", c.id);
        assert!(c.focus.keys().all(|id| c.holds(*id)), "{}: focus outside it", c.id);
    }
    let weight = |id: &str| data.category(id).unwrap().weight;
    assert_eq!((weight("DIVINE"), weight("Dragon")), (0.12, 1.0));
    let holds = |cat: &str, card: &str| data.category(cat).unwrap().holds(card_named(&db, card));
    // Longest Type name wins: a Winged Beast is no Beast.
    assert!(holds("Winged Beast", "Harpie Lady") && !holds("Beast", "Harpie Lady"));
    assert!(holds("harpie", "Harpie Lady") && holds("draw", "Pot of Greed") && holds("staple_spell", "Pot of Greed"));
    assert!(holds("darkmagician", "Dark Magician") && holds("exodia", "Exodia the Forbidden One"));
    assert!(holds("spell", "Pot of Greed") && !holds("trap", "Pot of Greed") && !holds("spell", "Black Luster Ritual"));
    assert!(holds("lowlevel", "Kuriboh") && !holds("lowlevel", "Dark Magician") && holds("toplevel", "Dark Magician"));
    // An archetype's own cards weigh more on its shelf than its extras.
    let dm = data.category("darkmagician").unwrap();
    assert!(dm.focus(card_named(&db, "Dark Magician")) > dm.focus(card_named(&db, "Mage Power")));
    // How much of a shelf follows the Deck.
    let slots = |id: &str| data.category(id).unwrap().deck_slots(GUIDED_CARDS);
    assert_eq!((slots("WATER"), slots("spell"), slots("burn")), (5, 3, 0));
}

#[test]
fn old_category_ids_lead_to_upstreams() {
    let data = data();
    for (old, new) in [("warrior", "Warrior"), ("winged", "Winged Beast"), ("yugi", "darkmagician"), ("kaiba", "blueeyes"), ("sword", "equip"), ("Divine-Beast", "DIVINE")] {
        assert_eq!(data.category(old).map(|c| c.id.as_str()), Some(new), "{old}");
    }
    // Saves from before categories name it `boost`.
    let g: Guidance = serde_json::from_str(r#"{"boost": "kaiba", "pack": null, "sigil": null}"#).unwrap();
    assert_eq!(g.category.as_deref(), Some("kaiba"));
    let shop = ShopOffer { cards: vec![(BEWD, Rarity::Ultra, false)], guidance: Some(g), ..Default::default() };
    assert_eq!(shop.guided(&data).map(|(c, n)| (c.id.as_str(), n)), Some(("blueeyes", 1)));
}

#[test]
fn a_category_with_too_few_cards_fills_its_shelf_from_the_stock() {
    let db = db();
    let mut cat = data().category("Dragon").unwrap().clone();
    cat.id = "few".into();
    cat.cards = vec![BEWD, LORD_OF_D];
    cat.focus.clear();
    let file: CategoriesFile = serde_json::from_value(serde_json::json!({ "categories": [cat] })).unwrap();
    let data = data().with_categories(file).unwrap();
    let g = Guidance { category: Some("few".into()), pack: None, sigil: None };
    for seed in 0..20 {
        let o = ShopOffer::roll_guided(&db, &data, Some(&g), &Affinity::none(&data), false, seed);
        assert_eq!(o.cards.len(), SHOP_CARDS);
        let shelf: Vec<CardId> = o.cards[..GUIDED_CARDS].iter().map(|c| c.0).collect();
        let mut first = shelf[..2].to_vec();
        first.sort();
        assert_eq!(first, vec![LORD_OF_D, BEWD], "both of its cards first");
        let unique: BTreeSet<CardId> = shelf.iter().copied().collect();
        assert_eq!(unique.len(), GUIDED_CARDS, "no repeats: {shelf:?}");
        assert_eq!(o.guided(&data).map(|(_, n)| n), Some(2));
    }
}

#[test]
fn exodia_spirit_and_union_shelves_show_one_of_theirs() {
    let db = db();
    let data = data();
    for id in ["exodia", "spirit", "union"] {
        let cat = data.category(id).unwrap();
        let wanted = &cat.guarantee.as_ref().unwrap().cards;
        let g = Guidance { category: Some(id.into()), pack: None, sigil: None };
        for seed in 0..30 {
            let o = ShopOffer::roll_guided(&db, &data, Some(&g), &Affinity::none(&data), false, seed);
            assert!(o.cards[..GUIDED_CARDS].iter().any(|c| wanted.contains(&c.0)), "{id}, seed {seed}");
            assert!(o.cards[..GUIDED_CARDS].iter().all(|c| cat.holds(c.0)), "{id}: its own cards");
        }
    }
}

#[test]
fn guidance_offers_distinct_sigils_until_they_run_out() {
    let db = db();
    let data = data();
    let g = roll_guidance(&db, &data, &Affinity::neutral(&data, &[]), 1);
    assert_eq!(g.len(), GUIDANCE_CHOICES);
    assert!(g.iter().all(|o| o.category.is_some() && o.pack.as_deref().is_some_and(|p| db.set(p).is_some())));
    let categories: std::collections::HashSet<_> = g.iter().map(|o| o.category.clone()).collect();
    assert_eq!(categories.len(), GUIDANCE_CHOICES, "no repeated categories while there are enough");
    let sigils: Vec<_> = g.iter().filter_map(|o| o.sigil.clone()).collect();
    let unique: std::collections::HashSet<_> = sigils.iter().collect();
    assert_eq!(unique.len(), sigils.len());

    // Own all but two obtainable sigils: only two options carry one.
    let mut owned = data.obtainable(&[]);
    let left: Vec<String> = owned.split_off(owned.len() - 2);
    let g = roll_guidance(&db, &data, &Affinity::neutral(&data, &owned), 2);
    let with: Vec<_> = g.iter().filter_map(|o| o.sigil.clone()).collect();
    assert_eq!(with.len(), 2);
    assert!(with.iter().all(|s| left.contains(s)));
}

#[test]
fn guided_shop_holds_the_guidance() {
    let db = db();
    let data = data();
    let boost = &data.categories[0];
    let pack = db.pack_sets().last().unwrap().code.clone();
    let g = Guidance { category: Some(boost.id.clone()), pack: Some(pack.clone()), sigil: Some("dark_orb".into()) };
    for seed in 0..10 {
        let o = ShopOffer::roll_guided(&db, &data, Some(&g), &Affinity::none(&data), false, seed);
        assert_eq!(o.cards.len(), SHOP_CARDS);
        assert!(o.cards[..GUIDED_CARDS].iter().all(|(id, _, _)| boost.holds(*id)));
        assert_eq!(o.pack_set(0), pack);
        assert_eq!(o.sigils[0].0, "dark_orb");
    }
}

#[test]
fn chosen_guidance_shapes_the_next_shop_once() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    assert!(run.needs_guidance(&data));
    let offers = run.offer_guidance(&db, &data, &Affinity::none(&data), 3).to_vec();
    assert_eq!(run.offer_guidance(&db, &data, &Affinity::none(&data), 99), offers, "not rerolled");
    assert_eq!(run.choose_guidance(GUIDANCE_CHOICES), Err(()));
    run.choose_guidance(0).unwrap();
    assert!(run.guidance_offers.is_empty());
    run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), 4);
    assert!(run.guidance.is_none());
    let shop = run.shop.as_ref().unwrap();
    assert_eq!(Some(shop.pack_set(0).to_string()), offers[0].pack);
    if let Some(s) = &offers[0].sigil {
        assert_eq!(&shop.sigils[0].0, s);
    }

    run.round = data.rounds() - 1;
    assert!(!run.needs_guidance(&data), "no shop after the last round");
}

#[test]
fn paths_pair_opponents_with_guidance() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    assert!(run.paths(&data).is_empty(), "nothing rolled yet");
    let paths = run.offer_paths(&db, &data, &Affinity::none(&data), 3);
    assert_eq!(paths.len(), PATH_CHOICES);
    assert_eq!(run.offer_paths(&db, &data, &Affinity::none(&data), 99), paths, "not rerolled");
    assert!(run.offers.len() >= 2, "round 1 offers a choice of duelist");
    for (i, p) in paths.iter().enumerate() {
        assert_eq!(p.opponent, i % run.offers.len());
        assert_eq!(p.guidance.as_ref(), Some(&run.guidance_offers[i]));
    }
    assert_eq!(run.choose_path(&data, PATH_CHOICES), Err(()));
    run.choose_path(&data, 1).unwrap();
    assert_eq!(run.opponent_pick, paths[1].opponent);
    assert_eq!(run.opponent(&data).id, run.offers[paths[1].opponent].opponent);
    assert_eq!(run.guidance, paths[1].guidance);
    assert!(run.paths(&data).is_empty(), "chosen");
}

#[test]
fn revealing_a_path_costs_coins_once_a_round() {
    let db = db();
    let data = data();
    let mut s = in_shop(&db, 40);
    let run = s.rogue.as_mut().unwrap();
    // Two duelists over five paths: paths 1 and 3 share one.
    run.offers.truncate(2);
    run.offer_paths(&db, &data, &Affinity::none(&data), 3);
    let paths = run.paths(&data);
    assert_eq!(paths[1].opponent, paths[3].opponent);
    assert!(!run.is_revealed(1), "hidden to start");
    s.reveal_path(&data, 1).unwrap();
    assert_eq!(s.coins, 40 - REVEAL_PRICE);
    let run = s.rogue.as_ref().unwrap();
    assert!(run.is_revealed(1));
    assert!(!run.is_revealed(3), "one card at a time, even the same duelist");
    assert_eq!(s.reveal_path(&data, 1), Err(ShopError::SoldOut), "already revealed");
    assert_eq!(s.reveal_path(&data, PATH_CHOICES), Err(ShopError::SoldOut), "no such path");
    s.coins = REVEAL_PRICE - 1;
    assert_eq!(s.reveal_path(&data, 2), Err(ShopError::NotEnoughCoins { have: REVEAL_PRICE - 1, need: REVEAL_PRICE }));
    // The next round's duelists start hidden again.
    let run = s.rogue.as_mut().unwrap();
    run.choose_path(&data, 0).unwrap();
    run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), 7);
    assert!(run.revealed.is_empty());
}

#[test]
fn last_round_paths_have_no_guidance() {
    let db = db();
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.round = data.rounds() - 1;
    run.normalize(Some(&data));
    run.offers.clear();
    run.normalize(Some(&data));
    let paths = run.offer_paths(&db, &data, &Affinity::none(&data), 3);
    // The final boss alone: nothing to choose.
    assert_eq!(paths.len(), 1);
    assert_eq!(run.offered(&data, 0).unwrap().1.tier, 3);
    assert!(paths.iter().all(|p| p.guidance.is_none()));
    assert!(run.guidance_offers.is_empty());
}

/// A run before the Shadow Duel of round `round` (0-based), with `coins`.
fn before_shadow(db: &CardDb, round: u32, coins: u32) -> SaveData {
    let data = data();
    let mut s = rogue_save(db);
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    run.round = round;
    run.offers.clear();
    run.normalize(Some(&data));
    s.coins = coins;
    s
}

#[test]
fn a_shadow_duel_offers_one_boss_with_one_boost() {
    let db = db();
    let data = data();
    let mut s = before_shadow(&db, 2, 0);
    let run = s.rogue.as_mut().unwrap();
    assert!(run.is_shadow(&data));
    let paths = run.offer_paths(&db, &data, &Affinity::none(&data), 3);
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].opponent, 0);
    assert!(paths[0].guidance.is_some(), "a shop boost");
    // The final boss: one path, no boost.
    let mut s = before_shadow(&db, data.rounds() - 1, 0);
    let run = s.rogue.as_mut().unwrap();
    assert!(run.is_shadow(&data));
    let paths = run.offer_paths(&db, &data, &Affinity::none(&data), 3);
    assert_eq!(paths.len(), 1);
    assert!(paths[0].guidance.is_none());
}

#[test]
fn boss_reroll_prices_climb_over_the_run() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    let prices: Vec<u32> = (0..5)
        .map(|n| {
            run.boss_rerolls = n;
            run.boss_reroll_price()
        })
        .collect();
    assert_eq!(prices, [30, 50, 100, 150, 200]);
}

#[test]
fn rerolling_the_boss_draws_another_and_charges() {
    let db = db();
    let data = data();
    let mut s = before_shadow(&db, 2, 1000);
    s.rogue.as_mut().unwrap().offer_paths(&db, &data, &Affinity::none(&data), 3);
    let mut coins = 1000;
    for (k, price) in [30, 50, 100].into_iter().enumerate() {
        let run = s.rogue.as_ref().unwrap();
        let old = run.offers[0].opponent.clone();
        assert_eq!(s.reroll_boss(&db, &data, 10 + k as u64), Ok(price));
        coins -= price;
        assert_eq!(s.coins, coins);
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.offers.len(), 1);
        assert_ne!(run.offers[0].opponent, old, "never the same boss");
        assert_eq!(run.offered(&data, 0).unwrap().1.tier, data.round(2).tier);
        let paths = run.paths(&data);
        assert_eq!(paths.len(), 1);
        assert!(paths[0].guidance.is_some(), "a new boost comes with them");
    }
    // Not enough coins: nothing changes.
    s.coins = 99;
    let before = s.rogue.clone();
    assert_eq!(s.reroll_boss(&db, &data, 50), Err(ShopError::NotEnoughCoins { have: 99, need: 150 }));
    assert_eq!(s.rogue, before);
    // The price carries into the next Shadow Duel.
    let run = s.rogue.as_mut().unwrap();
    run.choose_path(&data, 0).unwrap();
    run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), 7);
    assert_eq!(run.boss_reroll_price(), 150);
}

#[test]
fn bosses_are_rerolled_only_before_a_shadow_duel() {
    let db = db();
    let data = data();
    let mut s = before_shadow(&db, 1, 1000);
    assert!(!s.rogue.as_ref().unwrap().is_shadow(&data));
    assert_eq!(s.reroll_boss(&db, &data, 1), Err(ShopError::NotInShop));
    assert_eq!(s.coins, 1000);
}

#[test]
fn reroll_prices_climb() {
    let prices: Vec<u32> = (0..7).map(reroll_price).collect();
    assert_eq!(prices, [10, 20, 40, 60, 80, 100, 120]);
}

#[test]
fn reroll_replaces_the_shop_and_charges_more_each_time() {
    let db = db();
    let data = data();
    let mut s = in_shop(&db, 1000);
    s.rogue.as_mut().unwrap().shop.as_mut().unwrap().cards[0].2 = true;
    let before = s.shop_offer().unwrap().clone();
    assert_eq!(s.reroll_shop(&db, &data, 77).unwrap(), 10);
    assert_eq!(s.coins, 990);
    let after = s.shop_offer().unwrap().clone();
    assert_eq!(after.rerolls, 1);
    assert_ne!(after.cards, before.cards, "new cards");
    assert!(after.cards.iter().all(|c| !c.2) && after.packs.iter().all(|p| !p), "nothing sold");
    assert_eq!(s.reroll_shop(&db, &data, 78).unwrap(), 20);
    assert_eq!(s.reroll_shop(&db, &data, 79).unwrap(), 40);
    assert_eq!(s.coins, 1000 - 70);

    let mut poor = in_shop(&db, 5);
    let offer = poor.shop_offer().unwrap().clone();
    assert!(matches!(poor.reroll_shop(&db, &data, 1), Err(ShopError::NotEnoughCoins { have: 5, need: 10 })));
    assert_eq!((poor.coins, poor.shop_offer().unwrap()), (5, &offer), "nothing paid or changed");
}

#[test]
fn reroll_keeps_guidance_but_not_what_was_bought() {
    let db = db();
    let data = data();
    let boost = &data.categories[0];
    let pack = db.pack_sets().last().unwrap().code.clone();
    let g = Guidance { category: Some(boost.id.clone()), pack: Some(pack.clone()), sigil: Some("dark_orb".into()) };
    let mut s = in_shop(&db, 5000);
    s.rogue.as_mut().unwrap().shop = Some(ShopOffer::roll_guided(&db, &data, Some(&g), &Affinity::none(&data), false, 1));

    // Untouched guidance survives a reroll: its pack stays first, its
    // sigil is rolled like any other (upstream: rerolls don't keep it).
    let mut firsts = BTreeSet::new();
    for seed in 2..8 {
        s.coins = 5000;
        s.reroll_shop(&db, &data, seed).unwrap();
        let o = s.shop_offer().unwrap();
        assert_eq!(o.guidance.as_ref(), Some(&g));
        assert_eq!(o.pack_set(0), pack);
        firsts.insert(o.sigils[0].0.clone());
    }
    assert!(firsts.len() > 1, "the first sigil never changed: {firsts:?}");
    // Bought from the shop after the duel instead:
    s.rogue.as_mut().unwrap().shop = Some(ShopOffer::roll_guided(&db, &data, Some(&g), &Affinity::none(&data), false, 1));
    assert_eq!(s.shop_offer().unwrap().sigils[0].0, "dark_orb");

    // Bought: no longer guaranteed; the category is kept in the guidance.
    s.buy_offer_pack(&db, &data, 0, 3).unwrap();
    s.buy_offer_sigil(&data, 0).unwrap();
    let g2 = s.shop_offer().unwrap().guidance.clone().unwrap();
    assert_eq!((g2.pack, g2.sigil.as_deref()), (None, None));
    s.reroll_shop(&db, &data, 4).unwrap();
    let o = s.shop_offer().unwrap();
    assert_eq!(o.guidance.as_ref().and_then(|g| g.category.clone()), Some(boost.id.clone()));
    assert!(o.sigils.iter().all(|(id, _)| id != "dark_orb"), "owned now");
    // A reroll's singles are general stock (upstream; Resupply keeps the
    // card type, see sigils_09_economy).
    assert!(o.general && o.guided(&data).is_none());
}

#[test]
fn shop_offers_from_old_saves_load() {
    let json = r#"{"cards":[],"packs":[false],"sigils":[],"pack_sets":["LOB"]}"#;
    let o: ShopOffer = serde_json::from_str(json).unwrap();
    assert_eq!((o.guidance, o.rerolls), (None, 0));
}

#[test]
fn deck_minimum_grows_after_each_boss() {
    let db = db();
    let data = data();
    let mut s = rogue_save(&db);
    s.deck = db.ids_in_set("lob").into_iter().filter(|&id| !db.get(id).unwrap().is_extra_deck()).take(25).collect();
    let run = s.rogue.as_mut().unwrap();
    run.stage = Stage::Ready;
    // Shadow Duels are rounds 3, 6 and 9.
    let mut mins = Vec::new();
    for _ in 0..8 {
        run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), 1);
        mins.push(run.deck_min());
    }
    assert_eq!(mins, [20, 20, 30, 30, 30, 40, 40, 40]);

    let run = s.rogue.as_mut().unwrap();
    run.round = 0;
    run.bosses_beaten = 0;
    assert_eq!(s.deck_min(), ROGUE_DECK_MIN);
    assert_eq!(s.deck_problem_short(&db), None);
    for _ in 0..3 {
        s.rogue.as_mut().unwrap().finish_duel(true, 0, &db, &data, &Affinity::none(&data), 1);
    }
    assert_eq!(s.deck_min(), 30);
    assert_eq!(s.deck_problem_short(&db).as_deref(), Some("Not enough cards (30 req.)"));
    assert!(!s.deck_ok(&db));
}

#[test]
fn old_runs_load_with_no_bosses_beaten() {
    let run = RogueRun::new(&data(), 1);
    let mut json = serde_json::to_value(&run).unwrap();
    json.as_object_mut().unwrap().remove("bosses_beaten");
    json.as_object_mut().unwrap().remove("opponent_pick");
    json.as_object_mut().unwrap().remove("offers");
    json.as_object_mut().unwrap().remove("beaten");
    let mut old: RogueRun = serde_json::from_value(json).unwrap();
    assert_eq!(old.bosses_beaten, 0);
    // Without offers: the first opponent of the tier, until offers are rolled.
    let (o, d) = data().candidates(0)[0];
    assert_eq!(old.opponent(&data()).id, data().opponents[o].id);
    assert_eq!(old.opponent_list(&data()), &data().opponents[o].decks[d]);
    old.normalize(Some(&data()));
    assert_eq!(old.offers.len(), PATH_CHOICES);
    assert_eq!(old.deck_min(), ROGUE_DECK_MIN);
}

// Starter decks: listed as sets, but never sold or opened as packs.
const LORD_OF_D: CardId = 17985575; // Starter Decks only: Kaiba (Super Rare), Kaiba Evolution (Common)
const SCAPEGOAT: CardId = 73915051; // Starter Deck: Joey only, Super Rare
const DECKS: [&str; 2] = ["SDY", "SDK"];

#[test]
fn starter_decks_are_deck_sets() {
    let db = db();
    for code in DECKS {
        let set = db.set(code).unwrap_or_else(|| panic!("{code} is missing"));
        assert_eq!(set.kind, duel_core::card::SetKind::Deck);
        assert_eq!(set.cards.len(), 50, "{code} is a 50-card deck");
        assert_eq!(set.released.as_deref(), Some("2002-03-29"));
    }
    assert!(pack_sets(&db).iter().all(|s| !DECKS.contains(&s.code.as_str())));
    assert!(!pack_sets(&db).is_empty());
}

#[test]
fn starter_decks_stay_out_of_the_pack_rotation() {
    let db = db();
    let data = data();
    // Every set that isn't sold: the starter and structure decks, and the
    // promo products.
    let unsold: Vec<&str> = db.sets().iter().filter(|s| !s.is_pack()).map(|s| s.code.as_str()).collect();
    assert!(DECKS.iter().chain(&["SDJ", "SD2", "MOV", "TLMSP"]).all(|c| unsold.contains(c)), "{unsold:?}");
    // (Their cards are sold as singles, as any card is: upstream's shop.)
    for seed in 0..40 {
        let offer = ShopOffer::roll(&db, &data, &[], seed);
        assert!(offer.pack_sets.iter().all(|c| !unsold.contains(&c.as_str())), "seed {seed}: a deck sold as a pack");
        assert!(offer.card_sets.iter().flatten().all(|c| !unsold.contains(&c.as_str())));
        for g in roll_guidance(&db, &data, &Affinity::neutral(&data, &[]), seed) {
            assert!(g.pack.as_deref().is_none_or(|p| !unsold.contains(&p)));
        }
    }
    let mut s = rogue_save(&db);
    let packs = s.open_free_packs(&db, &data, 20, 3).unwrap();
    assert!(packs.iter().all(|p| !unsold.contains(&p.set.as_str())));
    // Nor can a pack of one be bought.
    let mut story = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    assert_eq!(story.buy_packs(&db, &[("SDK".into(), 1)], 1), Err(ShopError::EmptySet("SDK".into())));
}

#[test]
fn shop_singles_take_their_lowest_rarity() {
    let db = db();
    // A card only in a deck is priced at its lowest deck rarity (Lord of D.:
    // Super in Kaiba's deck, Common in Kaiba Evolution's).
    assert_eq!(card_rarity(&db, LORD_OF_D), Rarity::Common);
    assert_eq!(card_rarity(&db, SCAPEGOAT), Rarity::Super);
    // A card in a pack keeps its pack rarity (Blue-Eyes: LOB Ultra).
    assert_eq!(card_rarity(&db, BEWD), Rarity::Ultra);
}

#[test]
fn a_card_bought_from_kaiba_keeps_its_art() {
    let db = db();
    let mut s = in_shop(&db, 10_000);
    {
        let o = s.rogue.as_mut().unwrap().shop.as_mut().unwrap();
        o.cards[0] = (BEWD, Rarity::Ultra, false);
        o.cards[1] = (BEWD, Rarity::Ultra, false);
        o.card_sets = vec![Some("SDK".into()), Some("LOB".into())];
    }
    let o = s.shop_offer().unwrap();
    assert_eq!(o.card_art(&db, 0), Some("SDK"));
    assert_eq!(o.card_art(&db, 1), None);
    s.buy_offer_card(&db, &data(), 0).unwrap();
    s.buy_offer_card(&db, &data(), 1).unwrap();
    assert_eq!(s.in_trunk(BEWD), 2);
    assert_eq!(s.trunk_arts(BEWD), vec![(None, 1), (Some("SDK".into()), 1)]);
    // An old offer without sets: standard art.
    let o = s.shop_offer().unwrap().clone();
    let old = ShopOffer { card_sets: vec![], ..o };
    assert_eq!(old.card_art(&db, 0), None);
}

#[test]
fn damage_is_credited_to_its_card_and_the_final_blow_kept() {
    let db = db();
    // Blue-Eyes White Dragon and Dark Magician.
    let (mine, theirs): (CardId, CardId) = (89631139, 46986414);
    assert!(db.get(mine).is_some() && db.get(theirs).is_some());
    let mut st = DuelStats::new(4000);
    st.tally(
        &[
            Event::TurnStart { turn: 1, player: 0 },
            Event::Summon { player: 0, card: mine, zone: 2, set: false },
            Event::Attack { player: 0, attacker: 2, target: AttackTarget::Direct },
            Event::LpChanged { player: 1, delta: -1200, lp: 2800, battle: true },
            Event::Attack { player: 0, attacker: 2, target: AttackTarget::Direct },
            Event::LpChanged { player: 1, delta: -1200, lp: 1600, battle: true },
            Event::TurnStart { turn: 2, player: 1 },
            Event::Summon { player: 1, card: theirs, zone: 0, set: false },
            Event::Attack { player: 1, attacker: 0, target: AttackTarget::Direct },
            Event::LpChanged { player: 0, delta: -8000, lp: 0, battle: true },
        ],
        0,
        &db,
    );
    assert_eq!(st.damage_by.get(&mine), Some(&2400));
    assert_eq!(st.mvp(), Some((mine, 2400, 2)));
    let blow = st.final_blow.expect("the player fell");
    assert_eq!((blow.card, blow.damage, blow.battle, blow.direct), (Some(theirs), 8000, true, true));

    let mut run = RunStats::default();
    run.add(&st);
    run.add(&st);
    assert_eq!((run.duels, run.turns, run.damage), (2, 4, 4800));
    assert_eq!(run.mvp(), Some((mine, 4800, 4)));
}

#[test]
fn a_save_from_before_run_stats_loads() {
    let db = db();
    let s = rogue_save(&db);
    let mut v = serde_json::to_value(&s).unwrap();
    let run = v["rogue"].as_object_mut().unwrap();
    run.remove("stats");
    run.remove("fate");
    let back: SaveData = serde_json::from_value(v).unwrap();
    let run = back.rogue.unwrap();
    assert_eq!(run.stats, RunStats::default());
    assert!(run.fate.is_none());
}

#[test]
fn a_sigil_lists_the_fusions_it_is_a_material_of() {
    let data = data();
    let ids = |id: &str| data.fusions_of(id).iter().map(|f| f.id.clone()).collect::<Vec<_>>();
    // Ember Orb is in three, the most any sigil is in; in upstream's FUSED
    // order, the order fusions are tried.
    assert_eq!(ids("ember_orb"), ["four_elements", "inferno_crown", "wildfire"].map(String::from).to_vec());
    assert_eq!(ids("dark_orb"), vec!["chaos_orb".to_string()]);
    assert_eq!(ids("ancient_gear"), vec!["machine_kings_coating".to_string()]);
    assert!(ids("no_such_sigil").is_empty());
}
