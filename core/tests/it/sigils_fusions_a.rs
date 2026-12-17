//! Rogue: batch A of the fusion sigils (ygo-rogue-duelist's fused relics),
//! most of them built from their materials' effects: Attribute Mutation,
//! Invincible, Sacred Phoenix, Sun God's Ascension, Eye of the Typhoon,
//! Storm Conduit, Dark Ruler's Court, Solar Covenant, Maelstrom and Apex
//! Predator. Against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const KABAZAULS: CardId = 51934376; // WATER dinosaur normal L4 1700/1500
const GRAPPLER: CardId = 2906250; // WATER reptile normal L4 1300/1200
const WATER_OMOTICS: CardId = 2483611; // WATER aqua normal L4 1400/1200
const THUNDER_KID: CardId = 15510988; // WIND thunder normal L2 700/600
const MEGA_THUNDERBALL: CardId = 21817254; // WIND thunder normal L2 750/600
const FERAL_IMP: CardId = 41392891; // DARK fiend normal L4 1300/1400
const BIO_PLANT: CardId = 7670542; // DARK fiend normal L3 600/1300
const TRAP_HOLE: CardId = 4206964;
const DARK_HOLE: CardId = 53129443;
const CHANGE_OF_HEART: CardId = 4031928;
const OOKAZI: CardId = 19523799; // 800 damage to the opponent
const PREMATURE_BURIAL: CardId = 70828912; // pay 800
const EVACUATION: CardId = 94192409; // Compulsory Evacuation Device
const FOOLISH_BURIAL: CardId = 81439173;
/// A test Divine-Beast (the card pool has none yet).
const GOD: CardId = 10000000;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = CardDb::load(DB_PATH).unwrap();
        let mut god = db.get(CELTIC).unwrap().clone();
        god.id = GOD;
        god.name = "Test Divine-Beast".into();
        god.race = Some("divine-beast".into());
        db.insert(god);
        db
    })
    .clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP, each side
/// holding its `sigils` (and their stat boosts); player 0 with `hand` and
/// `deck`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d, false);
    d.players[0].lp = 8000;
    d.players[1].lp = 8000;
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn mref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    let z = d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field");
    CardRef::monster(p, z)
}

/// Play on until player 0 is idle: picks take the first offered, every
/// other window passes; sigils' optional effects are used when
/// `use_sigils`.
fn settle(d: &mut Duel, use_sigils: bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..300 {
        let legal = d.legal_actions();
        if d.result.is_some() || (d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase)) {
            return ev;
        }
        let sigil_use = legal
            .iter()
            .find(|a| use_sigils && matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
            .cloned();
        let a = sigil_use
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { .. })).cloned())
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Activate `id` from player 0's hand with `targets`, then settle.
fn play(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap();
    settle(d, true);
}

/// Player 0's monster in zone `from` attacks player 1's in zone `to`, then
/// play settles (using the sigils' optional effects).
fn attack(d: &mut Duel, from: usize, to: usize) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: from, target: AttackTarget::Monster(to) }).unwrap();
    settle(d, true);
}

/// Plays on (passing, and using sigil effects) until Main Phase 1 of `turn`.
fn play_to_main1(d: &mut Duel, turn: u32) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        ev.extend(settle(d, true));
        if d.turn == turn && d.phase == Phase::Main1 {
            return ev;
        }
        ev.extend(d.apply(Action::NextPhase).unwrap());
    }
    panic!("never reached turn {turn}");
}

fn ids(s: &[&str]) -> Vec<String> {
    s.iter().map(|s| s.to_string()).collect()
}

// ------------------------------------------------------------------ data

#[test]
fn the_batch_a_fusions_fuse_from_their_pieces() {
    let data = data();
    let recipes: [(&str, u32, &[&str]); 10] = [
        // Any 3 of its 6 Surgeries (upstream's NEEDED).
        ("attribute_mutation", 270, &["light_transplant", "dark_transplant", "fire_transplant"]),
        ("invincible", 600, &["spells_no_more", "traps_no_more"]),
        ("sacred_phoenix", 320, &["phoenix_feather", "phoenix_iou", "second_wind"]),
        ("sun_gods_ascension", 280, &["desert_sunlight", "seal_of_the_sun", "divine_might"]),
        ("eye_of_the_typhoon", 215, &["mind_reader", "typhoon"]),
        ("storm_conduit", 165, &["lightning_fire", "overcharge"]),
        ("dark_rulers_court", 230, &["fiend_horn", "infernal_tithe", "infernal_recruiter"]),
        ("solar_covenant", 190, &["suns_judgment", "this_life_is_mine"]),
        ("maelstrom", 125, &["tide_orb", "riptide"]),
        ("apex_predator", 160, &["beast_fang", "territory"]),
    ];
    for (fusion, price, pieces) in recipes {
        assert_eq!(data.sigil(fusion).unwrap().price, price, "{fusion}");
        let mut run = RogueRun::new(&data, 1);
        let (last, rest) = pieces.split_last().unwrap();
        for s in rest {
            assert!(run.add_sigil(&data, s).is_none(), "{fusion}: {s} alone");
        }
        let f = run.add_sigil(&data, last).expect(fusion);
        assert_eq!(f.result, fusion);
        assert_eq!(run.sigils, ids(&[fusion]));
    }
}

// ------------------------------------------------------------------ Attribute Mutation

/// Upstream: `attribute_mutation`, all your monsters have every Attribute.
#[test]
fn attribute_mutation_gives_every_attribute() {
    let mut d = duel([&["attribute_mutation"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    let mut attrs = d.attributes_of(CardRef::monster(0, 0));
    attrs.sort();
    assert_eq!(attrs, ids(&["dark", "earth", "fire", "light", "water", "wind"]));
    assert_eq!(d.attributes_of(CardRef::monster(1, 0)), ids(&["earth"]), "only yours");
}

// ------------------------------------------------------------------ Invincible

/// Upstream: `invincible`, your monsters can't be targeted or destroyed by
/// the opponent's Spell and Trap effects.
#[test]
fn invincible_keeps_the_opponents_spells_off_your_monsters() {
    // Player 1 holds it: player 0's Change of Heart can't take their monster.
    let mut d = duel([&[], &["invincible"]], &[CHANGE_OF_HEART], &[]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 0, 0, SILVER_FANG);
    let theirs = CardRef::monster(1, 0);
    assert!(
        !d.legal_actions().iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&theirs))),
        "can't be targeted"
    );

    // Player 0's Dark Hole destroys only player 0's monster.
    let mut d = duel([&[], &["invincible"]], &[DARK_HOLE], &[]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 1), vec![CELTIC]);
    assert!(on_field(&d, 0).is_empty());

    // Its holder's own Spells still reach their monsters.
    let mut d = duel([&["invincible"], &[]], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty());
}

// ------------------------------------------------------------------ Sacred Phoenix

/// Upstream: `sacred_phoenix`, once per Duel your LP become 1,000 instead
/// of 0; 40 more coins for a win it saved. Unlike Phoenix Feather it stays.
#[test]
fn sacred_phoenix_saves_once_a_duel_and_pays_for_it() {
    let mut d = duel([&[], &["sacred_phoenix"]], &[OOKAZI, OOKAZI], &[]);
    d.players[1].lp = 500;
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 1000);
    assert!(d.result.is_none());
    assert!(d.players[1].survived);
    d.players[1].lp = 100;
    play(&mut d, OOKAZI, vec![]);
    assert!(d.result.is_some(), "not twice");

    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.sigils = ids(&["sacred_phoenix"]);
    let mut st = DuelStats::default();
    st.my_lp = Some(3000);
    st.phoenix_used = true;
    let mut score = Scorecard::default();
    run.sigil_coins(&data, true, &st, &mut score);
    assert!(score.lines.iter().any(|l| l.label == "Sacred Phoenix" && l.coins == 40));
    run.record_duel(true, &st, &data);
    assert_eq!(run.sigils, ids(&["sacred_phoenix"]), "not used up");

    st.phoenix_used = false;
    let mut score = Scorecard::default();
    run.sigil_coins(&data, true, &st, &mut score);
    assert!(!score.lines.iter().any(|l| l.label == "Sacred Phoenix"), "only when it saved you");
}

// ------------------------------------------------------------------ Sun God's Ascension

/// Upstream: `sun_gods_ascension`, Divine-Beasts gain 1,500 ATK and can't
/// be destroyed by card effects; your Standby Phase gains 1,000 LP each.
#[test]
fn sun_gods_ascension_guards_and_feeds_divine_beasts() {
    let mut d = duel([&["sun_gods_ascension"], &[]], &[DARK_HOLE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, GOD);
    up(&mut d, 0, 1, CELTIC);
    let god = mref(&d, 0, GOD);
    assert_eq!(d.atk(god), 1400 + 1500);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![GOD], "the Celtic goes");
    d.players[0].lp = 4000;
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].lp, 5000);
}

// ------------------------------------------------------------------ Eye of the Typhoon

/// Upstream: `eye_of_the_typhoon`, in the opponent's End Phase destroy 1 of
/// their Spell/Traps, then look at their face-down monsters (no FLIP).
#[test]
fn eye_of_the_typhoon_destroys_a_spell_trap_and_peeks_at_set_monsters() {
    let mut d = duel([&["eye_of_the_typhoon"], &[]], &[], &[SILVER_FANG; 10]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    d.players[1].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceDownDefense, 0));
    play_to_main1(&mut d, 4);
    assert!(d.players[1].spell_traps[0].is_some(), "not in your End Phase");
    d.players[1].hand.clear();
    let ev = play_to_main1(&mut d, 5);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == CELTIC)));
    let m = d.players[1].monsters[0].as_ref().unwrap();
    assert_eq!((m.card, m.position), (CELTIC, Position::FaceDownDefense), "it stays Set");
}

// ------------------------------------------------------------------ Storm Conduit

/// Upstream: `storm_conduit`, Thunders gain 600 ATK plus 300 for each other
/// face-up Thunder on the field; once per turn, a Thunder of yours leaving
/// the field (to anywhere) brings 1 from the Deck.
#[test]
fn storm_conduit_boosts_thunders_and_replaces_a_fallen_one() {
    let mut d = duel([&["storm_conduit"], &[]], &[], &[MEGA_THUNDERBALL, SILVER_FANG]);
    up(&mut d, 0, 0, THUNDER_KID);
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 700 + 600);
    up(&mut d, 1, 1, THUNDER_KID);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 700 + 600 + 300, "either side");
    attack(&mut d, 0, 0);
    assert_eq!(on_field(&d, 0), vec![MEGA_THUNDERBALL]);
    assert!(!d.players[0].deck.contains(&MEGA_THUNDERBALL));
}

#[test]
fn storm_conduit_answers_a_thunder_returned_to_the_hand() {
    let mut d = duel([&["storm_conduit"], &[]], &[], &[MEGA_THUNDERBALL, SILVER_FANG]);
    up(&mut d, 0, 0, THUNDER_KID);
    d.players[0].spell_traps[0] = Some(FieldCard::new(EVACUATION, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(0, 0)] }).unwrap();
    settle(&mut d, true);
    assert!(d.players[0].hand.contains(&THUNDER_KID));
    assert_eq!(on_field(&d, 0), vec![MEGA_THUNDERBALL]);
}

// ------------------------------------------------------------------ Dark Ruler's Court

/// Upstream: `dark_rulers_court`, Fiends gain 600 ATK, and 300 more each
/// time you pay LP or take effect damage; once per turn, a Fiend sent to
/// your GY (from anywhere) brings a Fiend with 1500 or less ATK from the
/// Deck.
#[test]
fn dark_rulers_court_grows_fiends_and_recruits() {
    let mut d = duel([&["dark_rulers_court"], &[]], &[PREMATURE_BURIAL], &[]);
    d.players[0].graveyard = vec![SILVER_FANG];
    up(&mut d, 0, 0, FERAL_IMP);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1300 + 600);
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1300 + 600 + 300);

    let mut d = duel([&["dark_rulers_court"], &[]], &[], &[BIO_PLANT, SILVER_FANG]);
    up(&mut d, 0, 0, FERAL_IMP);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0);
    assert_eq!(on_field(&d, 0), vec![BIO_PLANT]);
}

#[test]
fn dark_rulers_court_recruits_for_a_fiend_sent_from_the_deck() {
    let mut d = duel([&["dark_rulers_court"], &[]], &[FOOLISH_BURIAL], &[FERAL_IMP, BIO_PLANT]);
    play(&mut d, FOOLISH_BURIAL, vec![]);
    let fiends = [FERAL_IMP, BIO_PLANT];
    assert_eq!(d.players[0].graveyard.iter().filter(|c| fiends.contains(c)).count(), 1);
    assert_eq!(on_field(&d, 0).len(), 1);
    assert!(fiends.contains(&on_field(&d, 0)[0]));
}

// ------------------------------------------------------------------ Solar Covenant

/// Upstream: `solar_covenant`, each LP payment burns the opponent for half
/// and gives half back; the first one each Duel gives all of it back, as
/// one gain.
#[test]
fn solar_covenant_burns_and_refunds_lp_payments() {
    let mut d = duel([&["solar_covenant"], &[]], &[PREMATURE_BURIAL, PREMATURE_BURIAL], &[]);
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG];
    let idx = d.players[0].hand.iter().position(|&c| c == PREMATURE_BURIAL).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(0, idx), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    ev.extend(settle(&mut d, true));
    assert_eq!(d.players[0].lp, 8000, "all of it, the first time");
    assert_eq!(d.players[1].lp, 8000 - 400);
    let gains: Vec<&Event> = ev.iter().filter(|e| matches!(e, Event::LpChanged { player: 0, delta, .. } if *delta > 0)).collect();
    assert_eq!(gains.len(), 1, "one gain: {gains:?}");
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.players[0].lp, 8000 - 400, "half after that");
    assert_eq!(d.players[1].lp, 8000 - 800);
}

// ------------------------------------------------------------------ Maelstrom

/// Upstream: `maelstrom`, a WATER monster of yours destroyed by battle
/// sends its destroyer back to the hand, each time.
#[test]
fn maelstrom_bounces_every_monster_that_destroys_a_water_one() {
    let mut d = duel([&["maelstrom"], &[]], &[], &[]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 0, 1, GRAPPLER);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, BEWD);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700 + 400);
    attack(&mut d, 0, 0);
    assert_eq!(on_field(&d, 1), vec![BEWD]);
    attack(&mut d, 1, 1);
    assert!(on_field(&d, 1).is_empty(), "not once per Duel");
}

/// Upstream: each WATER monster gains "once per turn, with 3 or more
/// face-up WATER monsters: return 1 card your opponent controls to the
/// hand", so 3 WATER monsters can use it 3 times a turn.
#[test]
fn maelstrom_gives_each_water_monster_a_bounce() {
    let sigil_use = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
    };
    let mut d = duel([&["maelstrom"], &[]], &[], &[]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 0, 1, GRAPPLER);
    for z in 0..4 {
        up(&mut d, 1, z, CELTIC);
    }
    assert!(sigil_use(&d).is_none(), "2 WATER monsters");
    up(&mut d, 0, 2, WATER_OMOTICS);
    for left in [3, 2, 1] {
        let a = sigil_use(&d).expect("a WATER monster that hasn't used it");
        d.apply(a).unwrap();
        settle(&mut d, false);
        assert_eq!(on_field(&d, 1).len(), left);
    }
    assert!(sigil_use(&d).is_none(), "each once per turn");
    assert!(d.players[1].hand.iter().filter(|&&c| c == CELTIC).count() >= 3);
}

// ------------------------------------------------------------------ Apex Predator

/// Upstream: `apex_predator`, with a face-up Beast, the opponent's Normal or
/// Special Summons lose 800 ATK/DEF; once per turn a Beast destroying one
/// of those monsters by battle gains LP equal to its original ATK.
#[test]
fn apex_predator_weakens_summons_and_feeds_on_them() {
    let mut d = duel([&["apex_predator"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 500);
    // The opponent's turn: they Normal Summon a Celtic Guardian.
    play_to_main1(&mut d, 4);
    d.players[1].hand = vec![CELTIC];
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { .. })).expect("a Normal Summon");
    d.apply(a).unwrap();
    settle(&mut d, false);
    let summoned = (0..5).map(|z| CardRef::monster(1, z)).find(|&r| z_is_summoned(&d, r)).expect("summoned");
    assert_eq!((d.atk(summoned), d.def(summoned)), (1400 - 800, 1200 - 800));
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400, "not the one already there");
    let summoned_zone = summoned.idx;
    play_to_main1(&mut d, 5);
    d.players[0].lp = 4000;
    // A Celtic it didn't weaken: no LP.
    attack(&mut d, 0, 0);
    assert_eq!(d.players[0].lp, 4000);
    // One it weakened: its original ATK.
    attack(&mut d, 1, summoned_zone);
    assert_eq!(d.players[0].lp, 4000 + 1400);
}

/// The opponent's monster at `r` was Summoned after the duel set-up (a
/// later turn than the ones `up` places).
fn z_is_summoned(d: &Duel, r: CardRef) -> bool {
    d.field_card(r).is_some_and(|m| m.placed_turn > 0)
}
