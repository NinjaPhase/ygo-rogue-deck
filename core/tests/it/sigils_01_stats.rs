//! Rogue: the stat sigils (ygo-rogue-duelist's stat relics), against the real
//! card database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::{FieldCard, TempBoost};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const INPACHI: CardId = 5464695; // Blazing Inpachi: FIRE pyro normal 1850/0
const GAGAGIGO: CardId = 49003308; // reptile normal 1850/1000
const QUEEN_OF_AUTUMN_LEAVES: CardId = 4179849; // plant normal 1800/1500
const BLACK_LUSTER_SOLDIER: CardId = 5405694; // ritual 3000/2500
const SILENT_SWORDSMAN_LV5: CardId = 74388798;
const SHEEP_TOKEN: CardId = 73915052; // 0/0
const SKULL_DICE: CardId = 126218; // a Trap Card
const SECOND_GOBLIN: CardId = 19086954; // Union
const LEGENDARY_SWORD: CardId = 61854111; // Equip Spell
const CHICK: CardId = 61587183; // Dark Scorpion - Chick the Yellow
const GORG: CardId = 48768179; // Dark Scorpion - Gorg the Strong
const BURGLARS: CardId = 40933924; // Dark Scorpion Burglars
const DON_ZALOOG: CardId = 76922029;
const TERRORKING: CardId = 35975813;
const ARCHFIEND_SOLDIER: CardId = 49881766;
const SUMMONED_SKULL: CardId = 70781052; // an Archfiend without the name
const FOREST: CardId = 87430998; // insect, beast, plant, beast-warrior +200/+200
const UMI: CardId = 22702055; // fish, sea serpent, thunder, aqua +200; machine, pyro -200
const YAMI: CardId = 59197169; // fiend, spellcaster +200; fairy -200

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

fn card(id: CardId) -> CardData {
    db().get(id).unwrap().clone()
}

/// Player 0 holding `sigils`, in Main Phase 1 of turn 3, nothing on the field.
fn duel(sigils: &[&str]) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = sigils.iter().flat_map(|s| data.sigil(s).unwrap().boosts()).collect();
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d);
    d.turn = 3;
    d
}

fn settle(d: &mut Duel) {
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return;
        }
        let a = legal.iter().find(|a| matches!(a, Action::Pick { .. })).cloned();
        let a = a.or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass)).unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never settled");
}

fn play_to_main1(d: &mut Duel, turn: u32) {
    for _ in 0..100 {
        settle(d);
        if d.turn == turn && d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never reached turn {turn}");
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn down(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn field_spell(d: &mut Duel, p: PlayerId, id: CardId) {
    d.players[p].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn boost(d: &mut Duel, p: PlayerId, zone: usize, atk: i32, def: i32) {
    let m = d.players[p].monsters[zone].as_mut().unwrap();
    m.boosts.push(TempBoost { atk, def, until: None, battle: false, battle_phase: false, face_up: false });
}

fn stats(d: &Duel, p: PlayerId, zone: usize) -> (i32, i32) {
    let r = CardRef::monster(p, zone);
    (d.atk(r), d.def(r))
}

fn text(id: &str) -> String {
    data().sigil(id).unwrap().text()
}

// Upstream: `atk` relic, EFFECT_UPDATE_ATTACK for face-up Divine-Beasts.
// Here: the same; the card pool has no Divine-Beast yet, so it is checked
// off the field.
#[test]
fn divine_might_gives_divine_beasts_1000_atk() {
    let s = data().sigil("divine_might").unwrap().clone();
    assert_eq!(s.text(), "Divine-Beast monsters you control gain 1000 ATK.");
    let mut god = card(CELTIC);
    god.race = Some("divine-beast".into());
    assert_eq!(s.bonus_for(&god), (1000, 0));
    assert_eq!(s.bonus_for(&card(CELTIC)), (0, 0));
}

// Upstream: set code 0x41 ("LV"). Here: a name containing "LV" (every "LV"
// monster in the pool, and only those).
#[test]
fn level_bonus_gives_lv_monsters_400_atk() {
    assert_eq!(text("level_bonus"), "\"LV\" monsters you control gain 400 ATK.");
    let mut d = duel(&["level_bonus"]);
    up(&mut d, 0, 0, SILENT_SWORDSMAN_LV5);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, SILENT_SWORDSMAN_LV5);
    let base = card(SILENT_SWORDSMAN_LV5).atk;
    assert_eq!(d.atk(CardRef::monster(0, 0)), base + 400);
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(d.atk(CardRef::monster(1, 0)), base, "not the opponent's");
    let s = data().sigil("level_bonus").unwrap().clone();
    assert_eq!(s.bonus_for(&card(SILENT_SWORDSMAN_LV5)), (400, 0));
}

#[test]
fn ritual_vestment_gives_ritual_monsters_300_atk_def() {
    assert_eq!(text("ritual_vestment"), "Ritual Monsters you control gain 300 ATK/DEF.");
    let mut d = duel(&["ritual_vestment"]);
    up(&mut d, 0, 0, BLACK_LUSTER_SOLDIER);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BLACK_LUSTER_SOLDIER);
    assert_eq!(stats(&d, 0, 0), (3300, 2800));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(stats(&d, 1, 0), (3000, 2500));
    let s = data().sigil("ritual_vestment").unwrap().clone();
    assert_eq!(s.bonus_for(&card(BLACK_LUSTER_SOLDIER)), (300, 300));
    assert_eq!(s.bonus_for(&card(CELTIC)), (0, 0));
}

// Upstream: TYPE_TRAPMONSTER. Here: a Trap Card in a Monster Zone. The
// card pool has no Trap Monster yet, so one is put there by hand.
#[test]
fn trap_weaver_gives_trap_monsters_400_atk_def() {
    assert_eq!(text("trap_weaver"), "Trap Monsters you control gain 400 ATK/DEF.");
    let mut d = duel(&["trap_weaver"]);
    up(&mut d, 0, 0, SKULL_DICE);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(stats(&d, 0, 0), (400, 400));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    // A Trap in the Deck is no monster.
    assert_eq!(data().sigil("trap_weaver").unwrap().bonus_for(&card(SKULL_DICE)), (0, 0));
}

#[test]
fn token_regiment_gives_tokens_750_atk() {
    assert_eq!(text("token_regiment"), "Tokens you control gain 750 ATK.");
    let mut d = duel(&["token_regiment"]);
    up(&mut d, 0, 0, SHEEP_TOKEN);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, SHEEP_TOKEN);
    assert_eq!(stats(&d, 0, 0), (750, 0));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(stats(&d, 1, 0), (0, 0));
}

// Upstream: counts the equipped cards whose original type is Union.
#[test]
fn unionize_gives_300_atk_per_equipped_union() {
    assert_eq!(text("unionize"), "Monsters you control gain 300 ATK for each Union monster equipped to them.");
    let mut d = duel(&["unionize"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400, 1200));
    let mut goblin = FieldCard::new(SECOND_GOBLIN, Position::FaceUpAttack, 0);
    goblin.equipped_to = Some(CardRef::monster(0, 0));
    goblin.union = true;
    d.players[0].spell_traps[0] = Some(goblin);
    // An Equip Spell isn't a Union.
    let mut sword = FieldCard::new(LEGENDARY_SWORD, Position::FaceUpAttack, 0);
    sword.equipped_to = Some(CardRef::monster(0, 1));
    d.players[0].spell_traps[1] = Some(sword);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 300);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200, "ATK only");
    // Legendary Sword (+300 to Warriors) alone, no Unionize gain.
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1400 + 300);
}

// Upstream: Duel.GetCounter(0, 1, 0, Spell Counter): those on your side.
#[test]
fn counterweight_gives_100_atk_per_spell_counter_you_control() {
    assert_eq!(text("counterweight"), "Monsters you control gain 100 ATK for each Spell Counter on your field.");
    let mut d = duel(&["counterweight"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 2;
    d.players[0].spell_traps[0] = Some(FieldCard { spell_counters: 1, ..FieldCard::new(SKULL_DICE, Position::FaceUpAttack, 0) });
    d.players[1].monsters[0].as_mut().unwrap().spell_counters = 5;
    assert_eq!(stats(&d, 0, 0), (1400 + 300, 1200));
    assert_eq!(stats(&d, 1, 0), (1400, 1200), "not the opponent's monsters");
}

// Upstream: set code 0x1a or Don Zaloog, face-up on either field plus your
// GY.
#[test]
fn dark_scorpion_squad_counts_the_field_and_your_gy() {
    assert_eq!(
        text("dark_scorpion_squad"),
        "\"Dark Scorpion\" and \"Don Zaloog\" monsters you control gain 200 ATK for each face-up \"Dark Scorpion\" or \"Don Zaloog\" monster on the field and each one in your GY."
    );
    let mut d = duel(&["dark_scorpion_squad"]);
    up(&mut d, 0, 0, CHICK);
    up(&mut d, 0, 1, DON_ZALOOG);
    up(&mut d, 0, 2, CELTIC);
    down(&mut d, 0, 3, GORG);
    up(&mut d, 1, 0, GORG);
    d.players[0].graveyard = vec![BURGLARS, CELTIC];
    d.players[1].graveyard = vec![BURGLARS];
    // Face-up: Chick, Zaloog, Gorg (opponent's); GY: Burglars.
    assert_eq!(d.atk(CardRef::monster(0, 0)), card(CHICK).atk + 4 * 200);
    assert_eq!(d.atk(CardRef::monster(0, 1)), card(DON_ZALOOG).atk + 4 * 200);
    assert_eq!(stats(&d, 0, 2), (1400, 1200));
    assert_eq!(d.atk(CardRef::monster(1, 0)), card(GORG).atk, "not the opponent's");
}

// Upstream: Archfiend set code; here the same cards by id (Pandemonium's
// list), Summoned Skull among them.
#[test]
fn all_for_one_terrorking_counts_other_archfiends() {
    assert_eq!(
        text("all_for_one_terrorking"),
        "\"Terrorking Archfiend\" monsters you control gain 500 ATK for each other face-up Archfiend monster on the field."
    );
    let mut d = duel(&["all_for_one_terrorking"]);
    let base = card(TERRORKING).atk;
    up(&mut d, 0, 0, TERRORKING);
    assert_eq!(d.atk(CardRef::monster(0, 0)), base, "itself doesn't count");
    up(&mut d, 0, 1, ARCHFIEND_SOLDIER);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    down(&mut d, 1, 1, ARCHFIEND_SOLDIER);
    up(&mut d, 1, 2, CELTIC);
    assert_eq!(d.atk(CardRef::monster(0, 0)), base + 1000);
    assert_eq!(d.atk(CardRef::monster(0, 1)), card(ARCHFIEND_SOLDIER).atk, "only Terrorking");
}

// Upstream: a +200 ATK that stays while the Plant stays face-up
// (RESETS_STANDARD, so it also ends if it is turned face-down). Here: the
// same (`while_face_up`).
#[test]
fn spring_growth_grows_plants_each_standby() {
    let mut d = duel(&["spring_growth"]);
    up(&mut d, 0, 0, QUEEN_OF_AUTUMN_LEAVES);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, QUEEN_OF_AUTUMN_LEAVES);
    play_to_main1(&mut d, 5);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800 + 200);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1400);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1800, "not in the opponent's Standby Phase, nor theirs");
    play_to_main1(&mut d, 7);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800 + 400, "it grows each turn");
    assert_eq!(d.def(CardRef::monster(0, 0)), 1500);
}

// Upstream: EFFECT_ADD_RACE with the Types each of 7 Field Spells raises;
// the added Types count for every effect. Here: the same (filters, sigil
// boosts and the Field Spells' own boosts all read them).
#[test]
fn cold_blood_reptiles_share_the_field_spells_types() {
    assert_eq!(
        text("cold_blood"),
        "While a Field Spell is face-up on the field, Reptile monsters you control gain 300 ATK/DEF. While a Field Spell is face-up on the field, Reptile monsters you control are also treated as each Type that Field Spell gives ATK/DEF to."
    );
    let mut d = duel(&["cold_blood"]);
    up(&mut d, 0, 0, GAGAGIGO);
    up(&mut d, 1, 0, GAGAGIGO);
    assert_eq!(stats(&d, 0, 0), (1850, 1000), "no Field Spell");
    field_spell(&mut d, 1, FOREST);
    assert_eq!(stats(&d, 0, 0), (1850 + 300 + 200, 1000 + 300 + 200), "either side's");
    assert_eq!(stats(&d, 1, 0), (1850, 1000), "not the opponent's Reptiles");
    // Umi: its +200 Types, not the Machine/Pyro -200.
    field_spell(&mut d, 1, UMI);
    assert_eq!(stats(&d, 0, 0), (1850 + 500, 1000 + 500));
    // Yami: Fiend/Spellcaster +200, not the Fairy -200.
    field_spell(&mut d, 1, YAMI);
    assert_eq!(stats(&d, 0, 0), (1850 + 500, 1000 + 500));
}

// Upstream: reads every other positive EFFECT_UPDATE_ATTACK/DEFENSE on the
// Token and adds it again.
#[test]
fn token_resonance_doubles_what_tokens_gain() {
    assert_eq!(text("token_resonance"), "Tokens you control gain double the ATK and DEF from any card or sigil.");
    let mut d = duel(&["token_regiment", "token_resonance"]);
    up(&mut d, 0, 0, SHEEP_TOKEN);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 1, 0, SHEEP_TOKEN);
    assert_eq!(stats(&d, 0, 0), (1500, 0));
    field_spell(&mut d, 0, FOREST);
    assert_eq!(stats(&d, 0, 0), (2 * (750 + 200), 400));
    assert_eq!(stats(&d, 0, 1), (1400, 1000), "only Tokens");
    assert_eq!(stats(&d, 1, 0), (200, 200), "not the opponent's");
    // Losses aren't doubled.
    boost(&mut d, 0, 0, -300, 0);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2 * (750 + 200) - 300);
}

// Upstream: doubles the positive values of the Field Spells you control,
// on monsters on both sides.
#[test]
fn field_amplifier_doubles_your_field_spells_gains() {
    let mut d = duel(&["field_amplifier"]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, INPACHI);
    up(&mut d, 1, 0, SILVER_FANG);
    field_spell(&mut d, 0, FOREST);
    assert_eq!(stats(&d, 0, 0), (1200 + 400, 800 + 400));
    assert_eq!(stats(&d, 1, 0), (1200 + 400, 800 + 400), "your Field Spell, either side's monsters");
    // The opponent's Field Spell isn't doubled.
    d.players[0].field_zone = None;
    field_spell(&mut d, 1, FOREST);
    assert_eq!(stats(&d, 0, 0), (1200 + 200, 800 + 200));
    // Decreases are unchanged.
    d.players[1].field_zone = None;
    field_spell(&mut d, 0, UMI);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1850 - 200);
}

// Upstream: immune to number-valued ATK/DEF losses and to the opponent's
// number-valued "becomes" effects; halving still applies. Here: the same.
#[test]
fn almighty_stops_reductions() {
    let mut d = duel(&["almighty"]);
    up(&mut d, 0, 0, INPACHI);
    up(&mut d, 1, 0, INPACHI);
    up(&mut d, 0, 1, SILVER_FANG);
    field_spell(&mut d, 0, UMI);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1650, "not the opponent's");
    boost(&mut d, 0, 0, -500, 0);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850);
    boost(&mut d, 0, 0, 300, 0);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2150, "gains still count");
    d.players[0].monsters[1].as_mut().unwrap().zero_atk_bp = true;
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1200, "a fixed \"becomes 0\" is stopped");
    d.players[0].monsters[1].as_mut().unwrap().base_halved = true;
    assert_eq!(d.atk(CardRef::monster(0, 1)), 600, "halving isn't");
}

// Upstream: gives back half (rounded down) of the losses, once however many
// copies there are.
#[test]
fn stand_tall_halves_reductions() {
    assert_eq!(text("stand_tall"), "ATK/DEF reductions on monsters you control are halved.");
    let mut d = duel(&["stand_tall"]);
    up(&mut d, 0, 0, INPACHI);
    up(&mut d, 1, 0, INPACHI);
    field_spell(&mut d, 0, UMI);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850 - 100);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1850 - 200, "not the opponent's");
    boost(&mut d, 0, 0, -101, 0);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850 - 151, "half of 301, rounded down, comes back");
    boost(&mut d, 0, 0, 300, 0);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850 - 151 + 300, "gains whole");
}

// Upstream: EFFECT_SWAP_BASE_AD on every Monster Zone.
#[test]
fn sword_and_shield_switches_every_monsters_original_stats() {
    assert_eq!(text("sword_and_shield"), "Switch the original ATK and DEF of all monsters on the field.");
    let mut d = duel(&["sword_and_shield"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1200, 1400));
    assert_eq!(stats(&d, 1, 0), (1200, 1400), "both sides");
    boost(&mut d, 0, 0, 300, 0);
    assert_eq!(stats(&d, 0, 0), (1500, 1400), "boosts apply after");
    // Without it.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400, 1200));
}

// The info panel's ATK/DEF for a monster in the hand (or a Search's Deck):
// what it would have if played now, with sigils and other cards' effects.
#[test]
fn preview_stats_read_a_hand_monster_as_if_played() {
    const STAR_BOY: CardId = 8201910; // WATER +500 ATK, FIRE -400 ATK
    const COLORED_FISH: CardId = 23771716; // WATER fish normal 1800/800
    // Sword and Shield switches its original ATK and DEF.
    let mut d = duel(&["sword_and_shield"]);
    d.players[0].hand.push(CELTIC);
    assert_eq!(d.preview_stats(0, CELTIC), Some((1200, 1400)));
    // Star Boy raises a WATER monster; a FIRE one is lowered.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, STAR_BOY);
    d.players[0].hand.extend([COLORED_FISH, INPACHI]);
    assert_eq!(d.preview_stats(0, COLORED_FISH), Some((2300, 800)));
    assert_eq!(d.preview_stats(0, INPACHI), Some((1450, 0)));
    // From the hand or Deck; nothing is left changed.
    let (hand, deck) = (d.players[0].hand.clone(), d.players[0].deck.clone());
    assert_eq!(d.preview_stats(0, SILVER_FANG), Some((1200, 800)));
    assert_eq!((&d.players[0].hand, &d.players[0].deck), (&hand, &deck));
    assert!(d.players[0].monsters[1].is_none());
    assert_eq!(d.preview_stats(0, SKULL_DICE), None, "not a monster");
    // With every Monster Zone full, still read (and the zone put back).
    for z in 1..5 {
        up(&mut d, 0, z, CELTIC);
    }
    assert_eq!(d.preview_stats(0, COLORED_FISH), Some((2300, 800)));
    assert_eq!(d.players[0].monsters[4].as_ref().map(|m| m.card), Some(CELTIC));
}
