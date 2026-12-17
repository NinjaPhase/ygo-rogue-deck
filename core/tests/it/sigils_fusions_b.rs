//! Rogue: fused relics from batch B and those with a cursed piece, the ones
//! built from their pieces' effects: Masterwork Blade, Titan's Covenant,
//! Commoner's Crown, Giant-Killer's Cradle, Mass Grave, Divine Archive,
//! Grand Bazaar, Vampire's Feast, Scorched Hourglass, Pharaoh's Hoard,
//! Amazoness Village, Don Zaloog's Hideout, Necrovalley Throne, Ocean
//! Dominion, Chimera Sphinx, Spirit Sanctuary, Terrorking Magnus,
//! Grandmaster's Scroll, Bottomless Purse and Retribution Ward. Against the
//! real card database and sigil data.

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
const REBD: CardId = 74677422; // DARK dragon normal L7 2400/2000
const HANE_HANE: CardId = 7089711; // EARTH beast flip L2 450/500
const AMAZONESS_TIGER: CardId = 10979723; // L4 1100/1500
const CHICK: CardId = 61587183; // Dark Scorpion - Chick the Yellow, L3 1000/1000
const WHITE_DOLPHIN: CardId = 92409659; // fish normal L2 500/400
const ANDRO_SPHINX: CardId = 15013468; // L10
const SPHINX_TELEIA: CardId = 51402177; // L10
const VILEPAWN: CardId = 73219648; // Vilepawn Archfiend 1200/200
const DESROOK: CardId = 72192100; // Desrook Archfiend 1100/1800
const INFERNALQUEEN: CardId = 8581705; // pays 500 in its Standby Phase
const LADY_NINJA_YAE: CardId = 82005435; // L3 1100/200
const ARMED_NINJA: CardId = 9076207; // flip L1 300/300
const NECROVALLEY: CardId = 47355498;
const UMI: CardId = 22702055;
const PYRAMID: CardId = 53569894; // Pyramid of Light
const NINJITSU: CardId = 70861343; // Ninjitsu Art of Transformation
const DARK_HOLE: CardId = 53129443;
const MST: CardId = 5318639;
const OOKAZI: CardId = 19523799; // 800 damage to the opponent
const DIAN_KETO: CardId = 84257639; // gain 1000
const EVACUATION: CardId = 94192409; // Compulsory Evacuation Device

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel, player 0 first and playing `deck`, each side holding its
/// `sigils` (their stat boosts and start effects); Celtics for player 1.
fn fresh(sigils: [&[&str]; 2], deck: Vec<CardId>) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP with empty
/// fields; player 0 with `hand` and `deck`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut d = fresh(sigils, vec![SILVER_FANG; 40]);
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d, false);
    for p in 0..2 {
        d.players[p].lp = 8000;
        d.players[p].monsters = Default::default();
    }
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

fn m(p: PlayerId, z: usize) -> CardRef {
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
fn play(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap();
    ev.extend(settle(d, true));
    ev
}

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 0's monster in zone `from` attacks player 1's in zone `to` (or
/// directly), then play settles.
fn attack(d: &mut Duel, from: usize, to: Option<usize>) -> Vec<Event> {
    to_battle(d);
    let target = to.map_or(AttackTarget::Direct, AttackTarget::Monster);
    let mut ev = d.apply(Action::Attack { attacker: from, target }).unwrap();
    ev.extend(settle(d, true));
    ev
}

/// Normal Summon `id` from player 0's hand (with the Tributes the first
/// such action offers), then settle.
fn summon(d: &mut Duel, id: CardId) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    let mut ev = d.apply(a).unwrap();
    ev.extend(settle(d, true));
    ev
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

fn holding(data: &RogueData, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.sigils = ids(sigils);
    run
}

/// The coins `run`'s sigils pay after a won duel, by sigil name.
fn win_coins(run: &RogueRun, data: &RogueData, name: &str) -> i32 {
    let mut st = DuelStats::default();
    st.my_lp = Some(8000);
    let mut score = Scorecard::default();
    run.sigil_coins(data, true, &st, &mut score);
    score.lines.iter().filter(|l| l.label == name).map(|l| l.coins).sum()
}

// ------------------------------------------------------------------ data

#[test]
fn the_fusions_fuse_from_their_pieces() {
    let data = data();
    let recipes: [(&str, u32, &[&str]); 20] = [
        ("masterwork_blade", 180, &["cracked_sword", "warrior_blade", "demonic_sword"]),
        ("titans_covenant", 185, &["giants_oath", "tribute_power", "tribute_free"]),
        ("commoners_crown", 310, &["commoners_chain", "normal_power", "commoners_epitaph", "normal_barrier"]),
        ("giant_killers_cradle", 170, &["ashen_nursery", "tiny_courage", "protect_the_weak"]),
        ("mass_grave", 80, &["crowded_crypt", "grave_lantern"]),
        ("divine_archive", 185, &["starving_library", "deep_pockets", "bottomless_draw"]),
        ("grand_bazaar", 165, &["rusted_compass", "treasure_map", "booster_box"]),
        ("vampires_feast", 200, &["healing_echo", "vampiric_contact", "jade_pendant"]),
        ("scorched_hourglass", 190, &["scorched_clock", "eternal_flame", "damage_echo"]),
        ("pharaohs_hoard", 310, &["merchant_sigil", "merchant_urn", "golden_receipt", "golden_scale"]),
        ("amazoness_village", 175, &["amazoness_standard", "amazoness_hunters"]),
        ("don_zaloogs_hideout", 150, &["scorpion_emblem", "dark_scorpion_squad"]),
        ("necrovalley_throne", 175, &["necrovalley_tablet", "gravekeepers_union"]),
        ("ocean_dominion", 155, &["shell_spikes", "ocean_relic"]),
        ("chimera_sphinx", 230, &["pyramid_of_lightning", "bond_of_egypt", "shadow_of_anubis"]),
        ("spirit_sanctuary", 150, &["good_spirits", "spiritual_retribution"]),
        ("terrorking_magnus", 275, &["archfiend_contract", "demonic_pact", "all_for_one_terrorking"]),
        ("grandmasters_scroll", 155, &["ninja_scroll", "substitution_jutsu"]),
        ("bottomless_purse", 120, &["loaded_purse", "champion_trophy", "merchant_urn"]),
        ("retribution_ward", 170, &["life_shield", "no_pain_no_gain", "defense_proficiency"]),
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

// ------------------------------------------------------------------ stat fusions

/// Upstream: `masterwork_blade`, monsters you control gain 800 ATK.
#[test]
fn masterwork_blade_gives_800_atk() {
    let mut d = duel([&["masterwork_blade"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!((d.atk(m(0, 0)), d.def(m(0, 0))), (2200, 1200));
    assert_eq!(d.atk(m(1, 0)), 1400, "only yours");
}

/// Upstream: `titans_covenant`, Level 5+ monsters gain 1,200 ATK; Level 7+
/// Tribute Summons need 1 less Tribute.
#[test]
fn titans_covenant_boosts_big_monsters_and_saves_a_tribute() {
    let mut d = duel([&["titans_covenant"], &[]], &[REBD], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400, "Level 4");
    summon(&mut d, REBD);
    assert_eq!(on_field(&d, 0), vec![REBD], "one Tribute for a Level 7");
    let z = d.players[0].monsters.iter().position(|x| x.is_some()).unwrap();
    assert_eq!(d.atk(m(0, z)), 2400 + 1200);
}

/// Upstream: `commoners_crown`, Normal Monsters gain 1,000 ATK/DEF and
/// can't be destroyed by the opponent's card effects.
#[test]
fn commoners_crown_guards_normal_monsters() {
    let mut d = duel([&[], &["commoners_crown"]], &[DARK_HOLE], &[]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, HANE_HANE);
    assert_eq!((d.atk(m(1, 0)), d.def(m(1, 0))), (2400, 2200));
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 1), vec![CELTIC], "the Effect Monster goes");

    // Its holder's own Dark Hole destroys them.
    let mut d = duel([&["commoners_crown"], &[]], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, CELTIC);
    play(&mut d, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: `giant_killers_cradle`, Level 3 or lower monsters gain 1,000
/// ATK and can't be destroyed by battle with Level 5 or higher monsters.
#[test]
fn giant_killers_cradle_keeps_small_monsters_alive_against_big_ones() {
    let mut d = duel([&["giant_killers_cradle"], &[]], &[], &[]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 2200);
    attack(&mut d, 0, Some(0));
    assert_eq!(on_field(&d, 0), vec![SILVER_FANG], "not destroyed by a Level 8");
    assert_eq!(d.players[0].lp, 8000 - 800, "the damage still comes");
}

/// Upstream: `mass_grave`, 100 ATK/DEF for each monster in your GY (at
/// most 1,500); the hand size limit is 2 lower.
#[test]
fn mass_grave_counts_your_gy_and_shrinks_your_hand() {
    let mut d = duel([&["mass_grave"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![SILVER_FANG; 3];
    assert_eq!((d.atk(m(0, 0)), d.def(m(0, 0))), (1700, 1500));
    d.players[0].graveyard = vec![SILVER_FANG; 20];
    assert_eq!((d.atk(m(0, 0)), d.def(m(0, 0))), (2900, 2700), "at most 1,500");

    let data = data();
    let mut cfg = DuelConfig::default();
    holding(&data, &["mass_grave"]).apply_sigil_rules(&data, 0, &mut cfg);
    assert_eq!(cfg.hand_limit[0], Some(4));
}

/// Upstream: `divine_archive`, 1 more card for the normal draw; hand size
/// limit 8.
#[test]
fn divine_archive_draws_one_more_and_holds_eight() {
    let mut d = duel([&["divine_archive"], &[]], &[CELTIC; 10], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[0].hand.len(), 8, "10 cards, down to 8 in the End Phase");
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].hand.len(), 10, "2 drawn");
}

/// Upstream: `grand_bazaar`, 3 more relics and a 4th pack in each shop,
/// prices 15% lower.
#[test]
fn grand_bazaar_widens_and_cheapens_the_shop() {
    let data = data();
    let s = data.sigil("grand_bazaar").unwrap();
    assert_eq!(s.price_pct, Some(85));
    assert!(s.run.contains(&RunEffect::ShopSigils { count: 3 }));
    assert!(s.run.contains(&RunEffect::ShopPacks { count: 1 }));
    assert_eq!(holding(&data, &["grand_bazaar"]).price(&data, PriceKind::Card, 100), 85);
}

/// Upstream: `pharaohs_hoard`, shop prices halved; 50 coins after each win.
#[test]
fn pharaohs_hoard_halves_prices_and_pays_for_wins() {
    let data = data();
    let s = data.sigil("pharaohs_hoard").unwrap();
    assert!(s.run.contains(&RunEffect::Discount { percent: 50 }));
    assert_eq!(win_coins(&holding(&data, &["pharaohs_hoard"]), &data, "Pharaoh's Hoard"), 50);
}

// ------------------------------------------------------------------ LP and damage

/// Upstream: `vampires_feast`, a battle kill gains half the destroyed
/// monster's original ATK; other LP gains get 200 more.
#[test]
fn vampires_feast_drinks_from_kills_and_adds_to_gains() {
    let mut d = duel([&["vampires_feast"], &[]], &[DIAN_KETO], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].lp = 4000;
    attack(&mut d, 0, Some(0));
    assert_eq!(d.players[0].lp, 4000 + 700, "half of 1,400; not its own +200");
    while d.phase != Phase::Main2 {
        d.apply(Action::NextPhase).unwrap();
    }
    play(&mut d, DIAN_KETO, vec![]);
    assert_eq!(d.players[0].lp, 4700 + 1000 + 200);
}

/// Upstream: `scorched_hourglass`, 500 damage at the start of your Standby
/// Phase; effect damage from other sources deals 500 more (not its own).
#[test]
fn scorched_hourglass_burns_each_standby_and_echoes_other_burns() {
    let mut d = duel([&["scorched_hourglass"], &[]], &[OOKAZI], &[SILVER_FANG; 5]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 800 - 500);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[1].lp, 8000 - 1300 - 500, "its own 500 isn't echoed");
}

/// Upstream: `retribution_ward`, effect damage you take is 400 less and the
/// opponent takes what was taken off; battle damage you take is halved; 7
/// coins for each time you lost LP.
#[test]
fn retribution_ward_turns_burn_back_and_halves_battle_damage() {
    let mut d = duel([&[], &["retribution_ward"]], &[OOKAZI], &[]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 400);
    assert_eq!(d.players[0].lp, 8000 - 400, "the 400 comes back");

    let mut d = duel([&[], &["retribution_ward"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, Some(0));
    assert_eq!(d.players[1].lp, 8000 - 800, "1,600 halved");

    // Both sides: the reflected 400 is effect damage too, which the other
    // Ward takes off (and doesn't send back again).
    let mut d = duel([&["retribution_ward"], &["retribution_ward"]], &[OOKAZI], &[]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 400);
    assert_eq!(d.players[0].lp, 8000);

    assert_eq!(data().sigil("retribution_ward").unwrap().coins_per_loss, 7);
}

/// Upstream: `bottomless_purse`, 80 coins after each win, 80 more after a
/// boss's.
#[test]
fn bottomless_purse_pays_more_for_bosses() {
    let data = data();
    let mut run = holding(&data, &["bottomless_purse"]);
    run.round = 0;
    assert!(!data.round(0).shadow);
    assert_eq!(win_coins(&run, &data, "Bottomless Purse"), 80);
    run.round = (0..20).find(|&r| data.round(r).shadow).expect("a Shadow Duel round");
    assert_eq!(win_coins(&run, &data, "Bottomless Purse"), 160);
}

// ------------------------------------------------------------------ archetypes

/// Upstream: `amazoness_village`, Amazoness monsters gain 800 ATK and
/// inflict piercing battle damage.
#[test]
fn amazoness_village_pierces() {
    let mut d = duel([&["amazoness_village"], &[]], &[], &[]);
    up(&mut d, 0, 0, AMAZONESS_TIGER);
    d.players[1].monsters[0] = Some(FieldCard::new(HANE_HANE, Position::FaceUpDefense, 0));
    let atk = d.atk(m(0, 0));
    assert!(atk >= 1100 + 800, "{atk}");
    attack(&mut d, 0, Some(0));
    assert_eq!(d.players[1].lp, 8000 - (atk - 500));
}

/// Upstream: `don_zaloogs_hideout`, Dark Scorpion monsters and Don Zaloog
/// gain 800 ATK and can attack directly.
#[test]
fn don_zaloogs_hideout_lets_dark_scorpions_attack_directly() {
    let mut d = duel([&["don_zaloogs_hideout"], &[]], &[], &[]);
    up(&mut d, 0, 0, CHICK);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let legal = d.legal_actions();
    assert!(legal.contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    assert!(!legal.contains(&Action::Attack { attacker: 1, target: AttackTarget::Direct }), "not a Celtic");
    assert!(d.atk(m(0, 0)) >= 1000 + 800);
}

/// Upstream: `necrovalley_throne`, "Necrovalley" to the starting hand; your
/// Field Spell can't be destroyed.
#[test]
fn necrovalley_throne_brings_necrovalley_and_keeps_it() {
    let d = fresh([&["necrovalley_throne"], &[]], vec![SILVER_FANG; 40]);
    assert!(d.players[0].hand.contains(&NECROVALLEY), "a new one when the Deck has none");

    let mut d = duel([&["necrovalley_throne"], &[]], &[MST], &[]);
    d.players[0].field_zone = Some(FieldCard::new(NECROVALLEY, Position::FaceUpAttack, 0));
    play(&mut d, MST, vec![CardRef::field_zone(0)]);
    assert_eq!(d.players[0].field_zone.as_ref().map(|f| f.card), Some(NECROVALLEY));
}

/// Upstream: `ocean_dominion`, "Umi" or "A Legendary Ocean" from the Deck
/// to the Field Zone at the start; Field Spells can't be destroyed by card
/// effects; Aqua, Fish and Sea Serpent monsters gain 600 ATK.
#[test]
fn ocean_dominion_floods_the_field() {
    let mut deck = vec![UMI];
    deck.resize(40, SILVER_FANG);
    let mut d = fresh([&["ocean_dominion"], &[]], deck);
    assert_eq!(d.players[0].field_zone.as_ref().map(|f| f.card), Some(UMI));
    up(&mut d, 0, 0, WHITE_DOLPHIN);
    assert!(d.atk(m(0, 0)) >= 500 + 600);
}

/// Upstream: `chimera_sphinx`, "Pyramid of Light" face-up at the start, not
/// destroyable by card effects; "Sphinx" monsters in the hand are Level 4;
/// Normal Summoning one brings another from the Deck.
#[test]
fn chimera_sphinx_raises_the_pyramid_and_calls_sphinxes() {
    let d = fresh([&["chimera_sphinx"], &[]], vec![SILVER_FANG; 40]);
    assert!(d.players[0].spell_traps.iter().flatten().any(|s| s.card == PYRAMID && s.position.is_face_up()));

    let mut d = duel([&["chimera_sphinx"], &[]], &[ANDRO_SPHINX], &[SPHINX_TELEIA, SILVER_FANG]);
    assert_eq!(d.level_of(CardRef::hand(0, 0)), 4);
    summon(&mut d, ANDRO_SPHINX);
    let mut got = on_field(&d, 0);
    got.sort();
    assert_eq!(got, vec![ANDRO_SPHINX, SPHINX_TELEIA], "no Tribute, then one from the Deck");
}

/// Upstream: `spirit_sanctuary`, a monster returning from the field to your
/// hand gains you 500 LP.
#[test]
fn spirit_sanctuary_heals_for_monsters_back_in_hand() {
    let mut d = duel([&["spirit_sanctuary"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].spell_traps[0] = Some(FieldCard::new(EVACUATION, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![m(0, 0)] }).unwrap();
    settle(&mut d, true);
    assert!(d.players[0].hand.contains(&CELTIC));
    assert_eq!(d.players[0].lp, 8500);
}

/// Upstream: `terrorking_magnus`, each Archfiend gains 400 ATK for each
/// Archfiend you control, itself included; LP paid for an Archfiend come
/// back twice over.
#[test]
fn terrorking_magnus_grows_archfiends_and_doubles_their_costs_back() {
    let mut d = duel([&["terrorking_magnus"], &[]], &[], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, VILEPAWN);
    assert_eq!(d.atk(m(0, 0)), 1200 + 400);
    up(&mut d, 0, 1, DESROOK);
    assert_eq!(d.atk(m(0, 0)), 1200 + 800);
    up(&mut d, 1, 0, VILEPAWN);
    assert_eq!(d.atk(m(0, 0)), 1200 + 800, "yours only");

    let mut d = duel([&["terrorking_magnus"], &[]], &[], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, INFERNALQUEEN);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].lp, 8000 - 500 + 1000);
}

/// Upstream: `grandmasters_scroll`, "Ninjitsu Art of Transformation" to the
/// starting hand; a Ninja destroyed by a card effect brings a Ninja with
/// another name from the hand or GY, face-down.
#[test]
fn grandmasters_scroll_replaces_a_fallen_ninja() {
    let d = fresh([&["grandmasters_scroll"], &[]], vec![SILVER_FANG; 40]);
    assert!(d.players[0].hand.contains(&NINJITSU));

    let mut d = duel([&["grandmasters_scroll"], &[]], &[DARK_HOLE, ARMED_NINJA], &[]);
    up(&mut d, 0, 0, LADY_NINJA_YAE);
    assert_eq!(d.atk(m(0, 0)), 1100 + 500);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![ARMED_NINJA]);
    let z = d.players[0].monsters.iter().position(|x| x.is_some()).unwrap();
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceDownDefense);
}
