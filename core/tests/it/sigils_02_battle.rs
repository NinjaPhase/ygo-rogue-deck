//! Rogue: the battle, damage and protection sigils (ygo-rogue-duelist's
//! relics), against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const ELF: CardId = 15025844; // LIGHT spellcaster normal L4 800/2000
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const KABAZAULS: CardId = 51934376; // WATER dinosaur normal L4 1700/1500
const AXE_RAIDER: CardId = 48305365; // EARTH warrior normal L4 1700/1150
const GIANT_SOLDIER: CardId = 13039848; // EARTH rock normal L3 1300/2000
const KURAMA: CardId = 85705804; // WIND winged normal L3 800/800
const HANE_HANE: CardId = 7089711; // EARTH beast flip L2 450/500
const INFERNALQUEEN: CardId = 8581705; // pays 500 in its Standby Phase
const SHEEP_TOKEN: CardId = 73915052;
const DARK_HOLE: CardId = 53129443;
const FISSURE: CardId = 66788016;
const OOKAZI: CardId = 19523799; // 800 damage to the opponent
const DIAN_KETO: CardId = 84257639; // gain 1000
const PREMATURE_BURIAL: CardId = 70828912; // pay 800
const CHANGE_OF_HEART: CardId = 4031928;
const MST: CardId = 5318639;
const PANDEMONIUM: CardId = 94585852;
const DESTINY_BOARD: CardId = 94212438;
const LEGENDARY_SWORD: CardId = 61854111; // Equip: a Warrior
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
/// holding its `sigils`; player 0 with `hand` and `deck`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, ..Default::default() };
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

fn def_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpDefense, 0));
}

/// A face-up Spell/Trap for player `p` in zone `zone`, equipped to `to`.
fn st_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, to: Option<CardRef>) {
    let mut st = FieldCard::new(id, Position::FaceUpAttack, 0);
    st.equipped_to = to;
    d.players[p].spell_traps[zone] = Some(st);
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

/// Play on until player 0 is idle: picks take the first offered, every
/// other window passes; sigils' optional effects are used when
/// `use_sigils`.
fn settle(d: &mut Duel, use_sigils: bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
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

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 0's monster in zone `from` attacks player 1's in zone `to`, then
/// play settles.
fn attack(d: &mut Duel, from: usize, to: usize, use_sigils: bool) {
    to_battle(d);
    d.apply(Action::Attack { attacker: from, target: AttackTarget::Monster(to) }).unwrap();
    settle(d, use_sigils);
}

/// Normal Summon `id` from player 0's hand, then settle.
fn summon(d: &mut Duel, id: CardId, use_sigils: bool) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    d.apply(a).unwrap();
    settle(d, use_sigils);
}

/// Plays on (passing, and using sigil effects) until Main Phase 1 of `turn`.
fn play_to_main1(d: &mut Duel, turn: u32) {
    for _ in 0..100 {
        settle(d, true);
        if d.turn == turn && d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never reached turn {turn}");
}

/// Where player 0's `id` is on the field.
fn mine(d: &Duel, id: CardId) -> CardRef {
    (0..5).map(|z| CardRef::monster(0, z)).find(|&r| d.card_at(r) == Some(id)).expect("on the field")
}

/// Whether player 0's monster in `from` may attack player 1's in `to`.
fn can_attack(d: &Duel, from: usize, to: usize) -> bool {
    d.legal_actions().contains(&Action::Attack { attacker: from, target: AttackTarget::Monster(to) })
}

// ------------------------------------------------------------------ data

#[test]
fn the_battle_sigils_load_with_their_prices() {
    let data = data();
    for (id, price) in [
        ("lancer_spear", 125),
        ("feral_instinct", 90),
        ("battle_proficiency", 110),
        ("burn_proficiency", 100),
        ("damage_echo", 90),
        ("straw_doll", 250),
        ("bedrock", 85),
        ("protect_the_weak", 100),
        ("sacrifice_the_weak", 100),
        ("token_martyrs", 90),
        ("suns_judgment", 100),
        ("demonic_pact", 90),
        ("ghost_destruction", 80),
        ("riptide", 60),
        ("tailwind", 90),
        ("crump_card", 120),
        ("territory", 90),
        ("loyalty", 100),
        ("tenacity_of_the_weak", 100),
        ("normal_barrier", 150),
        ("ultimate_armory", 130),
        ("seal_of_the_sun", 90),
        ("sealed_fate", 80),
        ("boss_monster", 100),
        ("inherited_blade", 80),
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.has_effects(), "{id} has no effects");
        assert!(s.duel_card().is_some(), "{id} has no duel card");
    }
}

// ------------------------------------------------------------------ piercing and battle damage

/// Upstream: `pierce`, piercing for all your monsters.
#[test]
fn lancer_spear_pierces_for_your_monsters() {
    let mut d = duel([&["lancer_spear"], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    def_up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000 - (3000 - 1200));

    // Not without it.
    let mut d = duel([&[], &["lancer_spear"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    def_up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000, "the opponent's sigil doesn't pierce for you");
}

/// Upstream: `feral_instinct`, piercing and +300 ATK in your Battle Phase
/// for Beast, Beast-Warrior and Winged Beast monsters.
#[test]
fn feral_instinct_pierces_and_boosts_beasts_in_battle() {
    let mut d = duel([&["feral_instinct"], &[]], &[], &[]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, AXE_RAIDER);
    def_up(&mut d, 1, 0, CELTIC);
    def_up(&mut d, 1, 1, CELTIC);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200, "not outside the Battle Phase");
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000 - (1500 - 1200));
    // A Warrior neither pierces nor gains ATK.
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1700);
    attack(&mut d, 1, 1, false);
    assert_eq!(d.players[1].lp, 8000 - 300);
}

/// Upstream: `battle_proficiency`, the opponent's battle damage x1.5.
#[test]
fn battle_proficiency_raises_the_opponents_battle_damage() {
    let mut d = duel([&["battle_proficiency"], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000 - 1600 * 3 / 2);

    // Not the damage you take.
    let mut d = duel([&["battle_proficiency"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[0].lp, 8000 - 1600);
}

/// Upstream: `bedrock`, battle damage from battles with your Defense
/// Position EARTH monsters x2.
#[test]
fn bedrock_doubles_damage_from_earth_defenders() {
    let mut d = duel([&[], &["bedrock"]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    def_up(&mut d, 1, 0, GIANT_SOLDIER);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[0].lp, 8000 - 600 * 2);

    // Not for a LIGHT defender.
    let mut d = duel([&[], &["bedrock"]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    def_up(&mut d, 1, 0, ELF);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[0].lp, 8000 - 600);
}

/// Upstream: `straw_doll`, the first battle damage you'd take in each of
/// the opponent's turns is 0.
#[test]
fn straw_doll_stops_the_first_battle_damage_in_the_opponents_turn() {
    let mut d = duel([&[], &["straw_doll"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000);
    attack(&mut d, 1, 1, false);
    assert_eq!(d.players[1].lp, 8000 - 1600, "only the first");

    // Not in your own turn.
    let mut d = duel([&["straw_doll"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[0].lp, 8000 - 1600);
}

/// Upstream: `ghost_destruction`, when your monster deals battle damage,
/// you may banish a monster from either GY.
#[test]
fn ghost_destruction_banishes_from_a_gy_after_battle_damage() {
    let mut d = duel([&["ghost_destruction"], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, 0, true);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
    assert!(d.players[1].graveyard.is_empty());

    // Not when the opponent's monster deals it.
    let mut d = duel([&["ghost_destruction"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0, true);
    assert_eq!(d.players[0].graveyard, vec![CELTIC]);
    assert!(d.players[0].banished.is_empty() && d.players[1].banished.is_empty());
}

/// Upstream: `riptide`, once per run-duel, a monster that destroys your
/// WATER monster by battle returns to the hand.
#[test]
fn riptide_bounces_the_monster_that_destroyed_a_water_monster_once() {
    let mut d = duel([&["riptide"], &[]], &[], &[]);
    up(&mut d, 0, 0, AXE_RAIDER);
    up(&mut d, 0, 1, KABAZAULS);
    up(&mut d, 0, 2, KABAZAULS);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, BEWD);
    // An EARTH monster lost: nothing.
    attack(&mut d, 0, 0, false);
    assert_eq!(on_field(&d, 1), vec![BEWD, BEWD]);
    // A WATER one: the BEWD goes back.
    attack(&mut d, 1, 0, false);
    assert_eq!(on_field(&d, 1), vec![BEWD]);
    assert!(d.players[1].hand.contains(&BEWD));
    // Once per Duel.
    attack(&mut d, 2, 1, false);
    assert_eq!(on_field(&d, 1), vec![BEWD]);
}

// ------------------------------------------------------------------ effect damage and LP

/// Upstream: `burn_proficiency`, effect damage you deal x1.5.
#[test]
fn burn_proficiency_raises_your_effect_damage() {
    let mut d = duel([&["burn_proficiency"], &[]], &[OOKAZI], &[]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 1200);

    // Not battle damage, nor the opponent's burn.
    let mut d = duel([&[], &["burn_proficiency"]], &[OOKAZI], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 800);
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000 - 800 - 1600);
}

/// Upstream: `static_coil` (Damage Echo), +200 effect damage each time you
/// deal effect damage, raised by Burn Proficiency too.
#[test]
fn damage_echo_adds_200_to_your_effect_damage() {
    let mut d = duel([&["damage_echo"], &[]], &[OOKAZI], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 800 - 200, "once, not for its own damage");
    // Not battle damage.
    attack(&mut d, 0, 0, false);
    assert_eq!(d.players[1].lp, 8000 - 1000 - 1600);

    let mut d = duel([&["damage_echo", "burn_proficiency"], &[]], &[OOKAZI], &[]);
    play(&mut d, OOKAZI, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 1200 - 300);
}

/// Upstream: `token_martyrs`, 500 to the opponent for each of your Tokens
/// destroyed.
#[test]
fn token_martyrs_burns_for_your_destroyed_tokens() {
    let mut d = duel([&["token_martyrs"], &[]], &[DARK_HOLE], &[]);
    def_up(&mut d, 0, 0, SHEEP_TOKEN);
    def_up(&mut d, 0, 1, SHEEP_TOKEN);
    def_up(&mut d, 1, 0, SHEEP_TOKEN);
    play(&mut d, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty() && on_field(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 8000 - 1000, "yours only");
    assert_eq!(d.players[0].lp, 8000);
}

/// Upstream: `sun_judgment`, damage equal to half the LP you pay, each
/// payment on its own. Here: the same (`lp_paid` happenings aren't merged).
#[test]
fn suns_judgment_burns_half_the_lp_paid() {
    let mut d = duel([&["suns_judgment"], &[]], &[PREMATURE_BURIAL, DIAN_KETO], &[]);
    d.players[0].graveyard = vec![SILVER_FANG];
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.players[0].lp, 8000 - 800);
    assert_eq!(d.players[1].lp, 8000 - 400);
    // Not for LP gained.
    play(&mut d, DIAN_KETO, vec![]);
    assert_eq!(d.players[1].lp, 8000 - 400);
}

/// Upstream: `demonic_pact`, half the LP paid for "Archfiend" cards back,
/// and with Pandemonium out, half the Archfiends' Standby costs gained.
/// Here: the same; the second half adds up the first fixed Standby Phase LP
/// cost of each face-up Archfiend whose effects aren't negated (the costs
/// Pandemonium waives).
#[test]
fn demonic_pact_refunds_archfiend_costs() {
    // Infernalqueen pays 500 in the Standby Phase: 250 back.
    let mut d = duel([&["demonic_pact"], &[]], &[PREMATURE_BURIAL], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, INFERNALQUEEN);
    d.players[0].graveyard = vec![SILVER_FANG];
    // Not for another card's cost.
    play(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.players[0].lp, 8000 - 800);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].lp, 8000 - 800 - 500 + 250);

    // With Pandemonium nothing is paid, and half of it is gained.
    let mut d = duel([&["demonic_pact"], &[]], &[], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, INFERNALQUEEN);
    d.players[0].field_zone = Some(FieldCard::new(PANDEMONIUM, Position::FaceUpAttack, 0));
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].lp, 8000 + 250);
}

// ------------------------------------------------------------------ attack targets

/// Upstream: `protect_the_weak`, with 2+ monsters, your lowest-ATK one
/// can't be attacked.
#[test]
fn protect_the_weak_shields_the_lowest_atk() {
    let mut d = duel([&[], &["protect_the_weak"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, AXE_RAIDER);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, 0));
    assert!(can_attack(&d, 0, 1));

    // Not with only 1 monster.
    let mut d = duel([&[], &["protect_the_weak"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, 0));
}

/// Upstream: `sacrifice_the_weak`, with 2+ monsters, your highest-ATK one
/// can't be attacked.
#[test]
fn sacrifice_the_weak_shields_the_highest_atk() {
    let mut d = duel([&[], &["sacrifice_the_weak"]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, AXE_RAIDER);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, 0));
    assert!(!can_attack(&d, 0, 1));
    // Your own monsters aren't shielded by the opponent's sigil.
    let mut d = duel([&["sacrifice_the_weak"], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, AXE_RAIDER);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, 0) && can_attack(&d, 0, 1));
}

// ------------------------------------------------------------------ summons and the hand

/// Upstream: `tailwind`, once per turn, Normal Summoning a WIND monster
/// returns an opponent's Spell/Trap to the hand; its hook covers Flip
/// Summons too. Here: the same.
#[test]
fn tailwind_bounces_a_spell_trap_when_a_wind_monster_is_summoned() {
    let mut d = duel([&["tailwind"], &[]], &[KURAMA], &[]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(MST, Position::FaceDownDefense, 0));
    summon(&mut d, KURAMA, true);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].hand.contains(&MST));

    // Not for another Attribute.
    let mut d = duel([&["tailwind"], &[]], &[CELTIC], &[]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(MST, Position::FaceDownDefense, 0));
    summon(&mut d, CELTIC, true);
    assert!(d.players[1].spell_traps[0].is_some());
}

/// Upstream: `crump_card`, each monster returned to the hand gives your
/// monsters +500 ATK/DEF.
#[test]
fn crump_card_boosts_your_monsters_when_a_monster_returns_to_the_hand() {
    let mut d = duel([&["crump_card"], &[]], &[], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(HANE_HANE, Position::FaceDownDefense, 0));
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    // Hane-Hane returns the opponent's first Celtic.
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    settle(&mut d, true);
    assert_eq!(on_field(&d, 1).len(), 1);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1200 + 500);
    assert_eq!(d.def(CardRef::monster(0, 1)), 800 + 500);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 450 + 500);
    // Not the opponent's.
    assert_eq!(d.atk(CardRef::monster(1, 1)), 1400);
}

/// Upstream: `territory`, while you control 2+ Beasts, the opponent's
/// summoned monsters lose 500 ATK/DEF.
#[test]
fn territory_weakens_the_opponents_summons() {
    let mut d = duel([&[], &["territory"]], &[CELTIC], &[]);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    summon(&mut d, CELTIC, false);
    let celtic = mine(&d, CELTIC);
    assert_eq!(d.atk(celtic), 1400 - 500);
    assert_eq!(d.def(celtic), 1200 - 500);

    // Not with 1 Beast.
    let mut d = duel([&[], &["territory"]], &[CELTIC], &[]);
    up(&mut d, 1, 0, SILVER_FANG);
    summon(&mut d, CELTIC, false);
    assert_eq!(d.atk(mine(&d, CELTIC)), 1400);
}

/// Upstream: `seal_of_the_sun`, a Divine-Beast summoned to your field
/// can't be destroyed by card effects until the end of your next Standby
/// Phase.
#[test]
fn seal_of_the_sun_guards_a_summoned_divine_beast() {
    let mut d = duel([&["seal_of_the_sun"], &[]], &[GOD, DARK_HOLE, DARK_HOLE], &[SILVER_FANG; 5]);
    up(&mut d, 0, 1, CELTIC);
    summon(&mut d, GOD, false);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![GOD], "not the Celtic");
    play_to_main1(&mut d, 5);
    play(&mut d, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty(), "past your next Standby Phase");
}

// ------------------------------------------------------------------ protection

/// Upstream: `loyalty`, the opponent can't take your monsters.
#[test]
fn loyalty_stops_control_changes() {
    let mut d = duel([&[], &["loyalty"]], &[CHANGE_OF_HEART], &[]);
    up(&mut d, 1, 0, CELTIC);
    let act = Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::monster(1, 0)] };
    if d.legal_actions().contains(&act) {
        d.apply(act).unwrap();
        settle(&mut d, false);
    }
    assert_eq!(on_field(&d, 1), vec![CELTIC]);
    assert!(on_field(&d, 0).is_empty());

    // Not the opponent's monsters, for you.
    let mut d = duel([&["loyalty"], &[]], &[CHANGE_OF_HEART], &[]);
    up(&mut d, 1, 0, CELTIC);
    play(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

/// Upstream: `tenacity_of_the_weak`, your Level 3 or lower Normal
/// Monsters can't be destroyed by card effects.
#[test]
fn tenacity_of_the_weak_keeps_small_normal_monsters() {
    let mut d = duel([&["tenacity_of_the_weak"], &[]], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 0, 2, HANE_HANE);
    up(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![SILVER_FANG], "not Level 4, nor Effect Monsters");
    assert!(on_field(&d, 1).is_empty(), "nor the opponent's");
}

/// Upstream: `normal_barrier`, your Normal Monsters are unaffected by the
/// opponent's Spells.
#[test]
fn normal_barrier_shields_normal_monsters_from_the_opponents_spells() {
    let mut d = duel([&[], &["normal_barrier"]], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, HANE_HANE);
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 1), vec![CELTIC], "not Effect Monsters");
    assert!(on_field(&d, 0).is_empty(), "nor the opponent's");
}

/// Fissure can't be activated when its lowest-ATK monster is a Normal
/// Monster under Normal Barrier: it would destroy nothing.
#[test]
fn normal_barrier_stops_fissure_on_its_normal_monster() {
    let fissure_at = |d: &Duel| {
        let idx = d.players[0].hand.iter().position(|&c| c == FISSURE).unwrap();
        d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, idx)))
    };
    let mut d = duel([&[], &["normal_barrier"]], &[FISSURE], &[]);
    up(&mut d, 1, 2, CELTIC);
    assert!(!fissure_at(&d), "Celtic Guardian is the lowest and Fissure can't reach it");

    // An Effect Monster lower still: Fissure destroys that one.
    up(&mut d, 1, 0, HANE_HANE);
    assert!(fissure_at(&d));
    play(&mut d, FISSURE, vec![]);
    assert_eq!(on_field(&d, 1), vec![CELTIC]);
}

/// Upstream: `ultimate_armory`, a monster with 3+ Equip Spells can't be
/// destroyed by card effects.
#[test]
fn ultimate_armory_guards_a_monster_with_3_equip_spells() {
    let mut d = duel([&["ultimate_armory"], &[]], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    for z in 0..3 {
        st_up(&mut d, 0, z, LEGENDARY_SWORD, Some(CardRef::monster(0, 0)));
    }
    st_up(&mut d, 0, 3, LEGENDARY_SWORD, Some(CardRef::monster(0, 1)));
    play(&mut d, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![CELTIC], "not with fewer");
}

/// Upstream: `sealed_fate`, your Destiny Board and Spirit Messages can't
/// be targeted.
#[test]
fn sealed_fate_keeps_destiny_board_from_targeting() {
    let mut d = duel([&["sealed_fate"], &[]], &[MST], &[]);
    st_up(&mut d, 0, 1, DESTINY_BOARD, None);
    st_up(&mut d, 0, 2, PREMATURE_BURIAL, None);
    let offered: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if source == CardRef::hand(0, 0) => Some(targets),
            _ => None,
        })
        .collect();
    assert!(!offered.contains(&vec![CardRef::spell_trap(0, 1)]));
    assert!(offered.contains(&vec![CardRef::spell_trap(0, 2)]), "other cards can be");
}

/// Upstream: `boss_monster`, once per duel, the opponent's effect
/// targeting your Level 7+ monster is negated and its card destroyed.
#[test]
fn boss_monster_negates_one_effect_targeting_a_big_monster() {
    let mut d = duel([&[], &["boss_monster"]], &[CHANGE_OF_HEART, CHANGE_OF_HEART], &[]);
    up(&mut d, 1, 0, BEWD);
    play(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    assert_eq!(on_field(&d, 1), vec![BEWD]);
    assert_eq!(d.players[0].graveyard, vec![CHANGE_OF_HEART]);
    // Once per Duel.
    play(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
}

/// Upstream: `inherited_blade`, once per turn, an Equip Spell lost with a
/// destroyed monster of yours equips another of yours.
#[test]
fn inherited_blade_passes_an_equip_to_another_monster() {
    let mut d = duel([&["inherited_blade"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    st_up(&mut d, 0, 0, LEGENDARY_SWORD, Some(CardRef::monster(0, 0)));
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0, true);
    assert_eq!(d.players[0].graveyard, vec![CELTIC]);
    let sword = d.players[0].spell_traps.iter().flatten().find(|s| s.card == LEGENDARY_SWORD).expect("equipped again");
    assert_eq!(sword.equipped_to, Some(CardRef::monster(0, 1)));

    // Not an Equip Spell that was already in the GY.
    let mut d = duel([&["inherited_blade"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    d.players[0].graveyard = vec![LEGENDARY_SWORD];
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, 0, true);
    assert!(d.players[0].spell_traps.iter().all(|s| s.is_none()));
}
