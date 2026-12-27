//! Rogue Mode's sigils and curses in a Duel: how they are held, what they
//! are (rules `sigils-...`, CARD_INTERPRETATIONS.md) and the plain ATK/DEF
//! boosts. Ported from the tests of the old engine's stat sigils (`git show
//! c1fd789^:core/tests/it/sigils_01_stats.rs`), against the real cards,
//! scripts and Rogue data.

use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const DARK_MAGICIAN: CardId = 46986414; // DARK spellcaster normal L7 2500/2100
const BLACK_LUSTER_SOLDIER: CardId = 5405694; // ritual 3000/2500
const HORUS_LV4: CardId = 75830094; // FIRE dragon L4 1600/1000
const HORUS_LV6: CardId = 11224103; // FIRE dragon L6 2300/1600, unaffected by Spells
const SHEEP_TOKEN: CardId = 73915052; // 0/0
const OBELISK: CardId = 10000000; // divine-beast 4000/4000
const SKULL_DICE: CardId = 126218; // a Trap Card
const LEGENDARY_SWORD: CardId = 61854111; // Equip Spell
const SKILL_DRAIN: CardId = 82732705;
const IMPERIAL_ORDER: CardId = 61740673;
const FISSURE: CardId = 66788016;

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

fn text(id: &str) -> String {
    rogue_data().sigil(id).unwrap().text()
}

fn strings(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

fn held(cfg: &DuelConfig, p: PlayerId) -> Vec<&str> {
    cfg.sigils[p].iter().map(|s| s.id.as_str()).collect()
}

/// The Duel of a run at `round` holding `sigils`, with `curses` at Challenge
/// level `level`: what each player has in it.
fn run_cfg(sigils: &[&str], curses: &[&str], level: u8) -> DuelConfig {
    let data = rogue_data();
    let mut run = RogueRun::new(&data, 3);
    run.stage = Stage::Ready;
    run.round = 2;
    run.sigils = strings(sigils);
    run.offers.clear();
    run.normalize(Some(&data));
    run.challenge = level;
    run.curses = strings(curses);
    run.curse_seed = 42;
    let mut cfg = DuelConfig::default();
    apply_curses(&run, &data, &db(), 0, &mut cfg, &mut [vec![SILVER_FANG; 40], vec![CELTIC; 40]]);
    cfg
}

// --- The scripts --------------------------------------------------------

/// Each plain boost sigil gives what its data says, to every Normal Monster,
/// Ritual Monster and Token (of the cards that work as printed: Gigaplant,
/// not scripted, is a Normal Monster on the field only by its own effect).
#[test]
fn every_plain_boost_sigil_gives_what_its_data_says() {
    let (db, data) = (db(), rogue_data());
    let cards: Vec<&CardData> = db
        .ids()
        .into_iter()
        // `ids` leaves out Tokens.
        .chain([SHEEP_TOKEN])
        .filter_map(|id| db.get(id))
        .filter(|c| c.is_monster() && !c.unimplemented && c.effects.is_empty() && db.script(c.id).is_none_or(|s| s.effects.is_empty()))
        .collect();
    // One of each Type, Attribute, Level and kind there is.
    let mut seen = std::collections::HashSet::new();
    let cards: Vec<&CardData> = cards
        .into_iter()
        .filter(|c| seen.insert((c.race.clone(), c.attribute.clone())) | seen.insert((Some(format!("{:?}", c.subtypes)), Some(c.level.to_string()))))
        .collect();
    assert!(cards.len() > 60, "{}", cards.len());
    let mut n = 0;
    for s in data.sigils.iter().filter(|s| s.has_boost() && db.sigil_scripted(&s.id)) {
        // Not off the field: equips, and Trap Monsters. What counts
        // something or has a condition is in `sigils_boosts.rs`.
        if s.equipped || s.trap_monster || s.per.is_some() || !s.while_.is_empty() || s.extra.iter().any(|b| b.per.is_some() || !b.while_.is_empty()) {
            continue;
        }
        n += 1;
        let mut d = sigil_duel(&[&s.id], &[]);
        let mut gains = 0;
        for c in &cards {
            up(&mut d, 0, 0, c.id);
            up(&mut d, 1, 0, c.id);
            let (a, b) = s.bonus_for(c);
            gains += usize::from((a, b) != (0, 0));
            assert_eq!(stats(&d, 0, 0), ((c.atk + a).max(0), (c.def + b).max(0)), "{}: {}", s.id, c.name);
            assert_eq!(stats(&d, 1, 0), (c.atk.max(0), c.def.max(0)), "{}: the opponent's {}", s.id, c.name);
        }
        assert!(gains > 0 || !s.names.is_empty() || ["level_bonus", "divine_might", "sun_gods_ascension", "spirit_sanctuary", "toon_kingdom"].contains(&s.id.as_str()), "{} raised nothing", s.id);
    }
    assert_eq!(n, 79);
}

/// A script's label is the sigil's or curse's text (or the part of it that
/// acts in a Duel), in PSCT with "LP".
#[test]
fn labels_are_the_sigils_text() {
    let (db, data) = (db(), rogue_data());
    let mut texts: Vec<(String, String)> = data.sigils.iter().map(|s| (s.id.clone(), s.text())).collect();
    for c in &data.curses {
        texts.push((c.id.clone(), c.text.clone()));
        texts.push((format!("{}+", c.id), c.at(AMPLIFIED_LEVEL).text.clone()));
    }
    let mut n = 0;
    for (id, text) in &texts {
        let mut one = db.clone();
        if !one.insert_sigil(SIGIL_ID_BASE, id, "x") {
            continue;
        }
        for e in &one.script(SIGIL_ID_BASE).unwrap().effects {
            n += 1;
            let label = e.label.as_deref().unwrap_or_else(|| panic!("{id}: an effect with no label"));
            assert!(!label.is_empty() && text.contains(label), "{id}: {label:?} is not in {text:?}");
            assert!(!label.contains("Life Points"), "{id}");
        }
    }
    assert!(n >= 45, "{n}");
}

// --- Plain boosts -------------------------------------------------------

#[test]
fn sigils_boost_only_their_holders_face_up_monsters() {
    let mut d = sigil_duel(&["warrior_blade"], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, BEWD);
    place(&mut d, 0, 2, CELTIC, Position::FaceDownDefense);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1700, 1200));
    assert_eq!(stats(&d, 0, 1), (3000, 2500), "not a Warrior");
    assert_eq!(stats(&d, 0, 2), (1400, 1200), "face-down");
    assert_eq!(stats(&d, 1, 0), (1400, 1200), "the opponent's");
    // "You" is whoever holds it.
    let mut d = sigil_duel(&[], &["warrior_blade"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.atk(CardRef::monster(1, 0))), (1400, 1700));
}

#[test]
fn tribute_power_and_dark_orb() {
    let mut d = sigil_duel(&["tribute_power", "dark_orb"], &[]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 0, 2, CELTIC);
    assert_eq!(stats(&d, 0, 0), (2500 + 400 + 200, 2100 + 200));
    assert_eq!(stats(&d, 0, 1), (3400, 2500));
    assert_eq!(stats(&d, 0, 2), (1400, 1200));
}

/// Rule `sigil-boosts-add-up`: two copies too.
#[test]
fn boosts_add_up() {
    let mut d = sigil_duel(&["demonic_sword", "warrior_blade", "warrior_blade"], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400 + 100 + 300 + 300, 1200));
}

/// Never below 0, whatever the sum went through.
#[test]
fn brittle_armor_and_cracked_sword_trade_atk_and_def() {
    let mut d = sigil_duel(&["brittle_armor"], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1100, 2100));
    let mut d = sigil_duel(&["cracked_sword"], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    assert_eq!(stats(&d, 0, 0), (1700, 200));
    assert_eq!(stats(&d, 0, 1), (1500, 0));
}

#[test]
fn golden_grave_costs_def() {
    let mut d = sigil_duel(&["golden_grave"], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400, 800));
}

// Upstream: `atk` relic, EFFECT_UPDATE_ATTACK for face-up Divine-Beasts.
// Here: the same (the Egyptian Gods).
#[test]
fn divine_might_gives_divine_beasts_1000_atk() {
    assert_eq!(text("divine_might"), "Divine-Beast monsters you control gain 1000 ATK.");
    let mut d = sigil_duel(&["divine_might"], &[]);
    up(&mut d, 0, 0, OBELISK);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(stats(&d, 0, 0), (5000, 4000));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
}

// Upstream: set code 0x41 ("LV"). Here: a name containing "LV" (every "LV"
// monster in the pool, and only those).
#[test]
fn level_bonus_gives_lv_monsters_400_atk() {
    assert_eq!(text("level_bonus"), "\"LV\" monsters you control gain 400 ATK.");
    let mut d = sigil_duel(&["level_bonus"], &[]);
    up(&mut d, 0, 0, HORUS_LV4);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, HORUS_LV4);
    assert_eq!(stats(&d, 0, 0), (2000, 1000));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(stats(&d, 1, 0), (1600, 1000), "not the opponent's");
}

#[test]
fn ritual_vestment_gives_ritual_monsters_300_atk_def() {
    assert_eq!(text("ritual_vestment"), "Ritual Monsters you control gain 300 ATK/DEF.");
    let mut d = sigil_duel(&["ritual_vestment"], &[]);
    up(&mut d, 0, 0, BLACK_LUSTER_SOLDIER);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BLACK_LUSTER_SOLDIER);
    assert_eq!(stats(&d, 0, 0), (3300, 2800));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(stats(&d, 1, 0), (3000, 2500));
}

// Upstream: TYPE_TRAPMONSTER. Here: a Trap Card in a Monster Zone (Embodiment
// of Apophis and the other Trap Monsters put themselves there; one is put
// there by hand).
#[test]
fn trap_weaver_gives_trap_monsters_400_atk_def() {
    assert_eq!(text("trap_weaver"), "Trap Monsters you control gain 400 ATK/DEF.");
    let mut d = sigil_duel(&["trap_weaver"], &[]);
    up(&mut d, 0, 0, SKULL_DICE);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(stats(&d, 0, 0), (400, 400));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    // A Trap in the Deck is no monster.
    assert_eq!(rogue_data().sigil("trap_weaver").unwrap().bonus_for(db().get(SKULL_DICE).unwrap()), (0, 0));
}

#[test]
fn token_regiment_gives_tokens_750_atk() {
    assert_eq!(text("token_regiment"), "Tokens you control gain 750 ATK.");
    let mut d = sigil_duel(&["token_regiment"], &[]);
    up(&mut d, 0, 0, SHEEP_TOKEN);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, SHEEP_TOKEN);
    assert_eq!(stats(&d, 0, 0), (750, 0));
    assert_eq!(stats(&d, 0, 1), (1400, 1200));
    assert_eq!(stats(&d, 1, 0), (0, 0));
}

/// Armory Crest: only the equipped monster, once however many Equip Cards.
#[test]
fn armory_crest_gives_equipped_monsters_300_atk() {
    let equipped = |sigils: &[&str]| {
        let mut d = sigil_duel(sigils, &[]);
        up(&mut d, 0, 0, CELTIC);
        up(&mut d, 0, 1, CELTIC);
        for z in 0..2 {
            let mut sword = FieldCard::new(LEGENDARY_SWORD, Position::FaceUpAttack, 0);
            sword.equipped_to = d.tracked(CardRef::monster(0, 0));
            d.players[0].spell_traps[z] = Some(sword);
        }
        (d.atk(CardRef::monster(0, 0)), d.atk(CardRef::monster(0, 1)))
    };
    let plain = equipped(&[]);
    assert_eq!(equipped(&["armory_crest"]), (plain.0 + 300, 1400));
}

// --- What a sigil is ----------------------------------------------------

/// Rules `only-sigils-negate-sigils` and `sigils-are-not-cards`: no card
/// negates one, and no protection from cards is one from it.
#[test]
fn cards_neither_negate_sigils_nor_protect_from_them() {
    let mut d = sigil_duel(&["demonic_sword"], &["enemy_power"]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(SKILL_DRAIN, Position::FaceUpAttack, 0));
    d.players[1].spell_traps[1] = Some(FieldCard::new(IMPERIAL_ORDER, Position::FaceUpAttack, 0));
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, HORUS_LV6);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1500, 1200));
    assert_eq!(stats(&d, 0, 1), (2400, 1600), "unaffected by Spells: a sigil isn't one");
    assert_eq!(stats(&d, 1, 0), (1600, 1200));
}

/// It is in no zone a card effect can reach: the picks, counts and actions
/// are those of the same Duel without it.
#[test]
fn nothing_targets_or_counts_a_sigil() {
    let with = |mine: &[&str], theirs: &[&str]| {
        let mut d = sigil_duel(mine, theirs);
        d.players[0].hand = vec![FISSURE, SILVER_FANG].into();
        up(&mut d, 0, 0, CELTIC);
        up(&mut d, 1, 0, CELTIC);
        d
    };
    let (plain, d) = (with(&[], &[]), with(&["demonic_sword", "tribute_power"], &["warrior_blade", "frailty"]));
    assert_eq!(plain.legal_actions(), d.legal_actions());
    assert_eq!(plain.players[0].hand.len(), d.players[0].hand.len());
    assert_eq!((d.players[0].sigils.len(), d.players[1].sigils.len()), (2, 2));
    for a in d.legal_actions() {
        assert!(!format!("{a:?}").contains("Sigil"), "{a:?}");
    }
    // Two copies are two things.
    let d = sigil_duel(&["demonic_sword", "demonic_sword"], &[]);
    let [a, b] = [0, 1].map(|i| CardRef::sigil(0, i));
    assert_ne!(d.tracked(a), d.tracked(b));
    assert_ne!(d.card_at(a), d.card_at(b));
    assert_eq!(d.card(d.card_at(a).unwrap()).unwrap().name, "Demonic Sword");
}

#[test]
fn a_sigil_with_no_script_is_refused() {
    let sigils = [vec![SigilCard { id: "nonsense".into(), name: "Nonsense".into(), choice: None, carried: 0, place: 0, script: None }], Vec::new()];
    let r = Duel::new(db(), [vec![CELTIC; 40], vec![CELTIC; 40]], DuelConfig { sigils, ..Default::default() });
    assert!(matches!(r, Err(DuelError::UnknownSigil(id)) if id == "nonsense"));
}

/// Quick-saves, replays and logs keep them; a save from before sigils loads.
#[test]
fn a_saved_duel_keeps_its_sigils() {
    let mut d = sigil_duel(&["demonic_sword", "tribute_power"], &["frailty+"]);
    d.turn = 1;
    let json = serde_json::to_string(&d.record()).unwrap();
    let (back, _) = Duel::replay(db(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(back.record().cfg.sigils, d.record().cfg.sigils);
    let ids = |d: &Duel, p: PlayerId| (0..d.players[p].sigils.len()).map(|i| d.card_at(CardRef::sigil(p, i)).unwrap()).collect::<Vec<_>>();
    assert_eq!((ids(&back, 0), ids(&back, 1)), (ids(&d, 0), ids(&d, 1)));
    let seats = [log::Seat::human("A"), log::Seat::human("B")];
    let header = log::Header::new(&d, "x".into(), String::new(), "rogue", seats.clone());
    assert_eq!(header.sigils, [strings(&["demonic_sword", "tribute_power"]), strings(&["frailty+"])]);

    // With none, nothing about them is written: as an old save.
    let d = sigil_duel(&[], &[]);
    let json = serde_json::to_string(&d.record()).unwrap();
    assert!(!json.contains("sigils"));
    let old: duel_core::engine::DuelRecord = serde_json::from_str(&json).unwrap();
    assert!(old.cfg.sigils.iter().all(Vec::is_empty));
    let header = serde_json::to_string(&log::Header::new(&d, "x".into(), String::new(), "rogue", seats)).unwrap();
    assert!(!header.contains("sigils"));
}

// --- What a run puts in the Duel ----------------------------------------

#[test]
fn a_run_puts_its_sigils_in_force_in_the_duel() {
    // In the order held; Merchant's Sigil is the run's alone.
    let cfg = run_cfg(&["warrior_blade", "merchant_sigil", "dragon_crest"], &[], 0);
    assert_eq!(held(&cfg, 0), ["warrior_blade", "dragon_crest"]);
    assert!(cfg.sigils[1].is_empty());
    assert_eq!(cfg.sigils[0][1].name, rogue_data().sigil("dragon_crest").unwrap().name);
}

#[test]
fn relic_seal_seals_half_the_sigils_rounded_up_and_amplified_all() {
    let sigils = ["dragon_crest", "warrior_blade", "beast_fang"];
    assert_eq!(run_cfg(&sigils, &["relic_seal"], 0).sigils[0].len(), 1, "2 of 3 sealed");
    assert!(run_cfg(&sigils, &["relic_seal"], AMPLIFIED_LEVEL).sigils[0].is_empty());
}

#[test]
fn relic_mirror_gives_the_boss_copies_of_your_sigils() {
    let sigils = ["dragon_crest", "warrior_blade", "beast_fang", "ring_of_defense"];
    let cfg = run_cfg(&sigils, &["relic_mirror"], 0);
    assert_eq!(cfg.sigils[1].len(), 2, "2 of the 3 that act in a duel");
    assert_eq!(held(&cfg, 0), sigils[..3], "the player keeps theirs");
    assert_eq!(run_cfg(&sigils, &["relic_mirror"], AMPLIFIED_LEVEL).sigils[1].len(), 3, "amplified: up to 4");
    assert!(run_cfg(&["ring_of_defense"], &["relic_mirror"], 0).sigils[1].is_empty());
}

/// Each copy counts, on the side it is on, after the sigils.
#[test]
fn stat_curses_change_monsters_and_stack() {
    let cfg = run_cfg(&["demonic_sword"], &["frailty", "hunger", "brittle", "enemy_power", "frailty"], 0);
    assert_eq!(held(&cfg, 0), ["demonic_sword", "frailty", "frailty", "hunger", "brittle"]);
    assert_eq!(held(&cfg, 1), ["enemy_power"]);
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400 + 100 - 400 - 100, 1200 - 300 - 200));
    assert_eq!(stats(&d, 1, 0), (1600, 1200));
}

#[test]
fn level_2_amplifies_the_stat_curses() {
    let cfg = run_cfg(&[], &["frailty", "hunger", "brittle", "enemy_power"], AMPLIFIED_LEVEL);
    assert_eq!(held(&cfg, 0), ["frailty+", "hunger+", "brittle+"]);
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(stats(&d, 0, 0), (1400 - 400 - 200, 1200 - 600 - 400));
    assert_eq!(stats(&d, 1, 0), (1800, 1200));
}

/// The AI plays a Duel with sigils on both sides to its end.
#[test]
fn the_ai_plays_a_duel_with_sigils() {
    let db = db();
    let decks = [db.random_deck(40, 3, 5), db.random_deck(40, 3, 6)];
    let cfg = DuelConfig { seed: 5, sigils: [sigil_cards(&["demonic_sword", "dark_orb"]), sigil_cards(&["brittle", "light_orb"])], ..Default::default() };
    let (mut d, _) = Duel::new(db, decks, cfg).unwrap();
    let rules = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/2004.json");
    let mut agents: [Box<dyn Agent>; 2] = [Box::new(RuleAgent::load(rules).unwrap()), Box::new(RuleAgent::load(rules).unwrap())];
    crate::phases::run_duel(&mut d, &mut agents);
    assert!(d.result.is_some());
}
