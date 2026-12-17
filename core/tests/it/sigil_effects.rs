//! Rogue sigils with duel effects (the Dark Magician set), against the real
//! card database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::{PromptKind, WindowCause};
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const ELF: CardId = 15025844; // LIGHT spellcaster normal L4 800/2000
const DARK_MAGICIAN: CardId = 46986414;
const DMG: CardId = 38033121; // Dark Magician Girl
const DMOC: CardId = 40737112; // Dark Magician of Chaos
const DARK_PALADIN: CardId = 98502113; // Fusion: "Dark Magician" + "Buster Blader"
const DARK_MAGIC_ATTACK: CardId = 2314238;
const DARK_HOLE: CardId = 53129443;
const FERAL_IMP: CardId = 41392891; // DARK fiend normal L4 1300/1400
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const INPACHI: CardId = 5464695; // FIRE pyro normal L4 1850/0
const KABAZAULS: CardId = 51934376; // WATER dinosaur normal L4 1700/1500
const URABY: CardId = 1784619; // EARTH dinosaur normal L4 1500/800
const AXE_RAIDER: CardId = 48305365; // EARTH warrior normal L4 1700/1150
const DARK_BLADE: CardId = 11321183; // DARK warrior normal L4 1800/1500

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// Player 0, holding `sigils`, in Main Phase 1 of turn 3 with `hand` and
/// `deck` (the deck's last card is drawn first); Celtics for player 1.
fn duel(sigils: &[&str], hand: &[CardId], deck: &[CardId]) -> Duel {
    duel_extra(sigils, hand, deck, &[])
}

fn duel_extra(sigils: &[&str], hand: &[CardId], deck: &[CardId], extra: &[CardId]) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = sigils.iter().flat_map(|s| data.sigil(s).unwrap().boosts()).collect();
    let mut ex: [Vec<CardId>; 2] = Default::default();
    ex[0] = extra.to_vec();
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, extra: ex, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        // A sigil's choice on the way (Mulligan's Offer) is settled first.
        if !d.legal_actions().contains(&Action::NextPhase) {
            settle(&mut d, false, &[]);
            continue;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    // Sigils' turn-1 Standby effects (Healing Spring) go, and are undone.
    settle(&mut d, false, &[]);
    d.players[0].lp = 8000;
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn sigil(i: usize) -> CardRef {
    CardRef::sigil(0, i)
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

/// Normal Summon `id` from the hand, tributing as it needs (the first
/// Tributes offered).
fn summon(d: &mut Duel, id: CardId) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    d.apply(a).unwrap()
}

/// Play on until idle in Main Phase: picks take the first card whose id is
/// in `prefer` (else the first offered), every other window passes; the
/// sigil's optional triggers are used when `use_sigils`.
fn settle(d: &mut Duel, use_sigils: bool, prefer: &[CardId]) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return ev;
        }
        let sigil_use = legal
            .iter()
            .find(|a| use_sigils && matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
            .cloned();
        let picks: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::Pick { .. })).collect();
        let pick = picks
            .iter()
            .find(|a| matches!(a, Action::Pick { card } if d.card_at(*card).is_some_and(|c| prefer.contains(&c))))
            .or(picks.first())
            .map(|a| (*a).clone());
        let a = sigil_use
            .or(pick)
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

// ------------------------------------------------------------------ data

#[test]
fn the_dark_magician_sigils_load_and_fuse() {
    let data = data();
    for id in ["magicians_bond", "master_and_apprentice", "black_chaos_rite", "immortal_dark_magic"] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert!(s.has_effects(), "{id} has no effects");
        assert!(!s.text().contains(" 0 ATK"), "{id}: {}", s.text());
    }
    assert!(!data.sigil("magicians_bond").unwrap().has_boost());
    let idm = data.sigil("immortal_dark_magic").unwrap();
    assert!(idm.is_fusion());
    assert!(idm.text().starts_with("Spellcaster and \"Dark Magician\" monsters you control gain 600 ATK."));

    let mut run = RogueRun::new(&data, 1);
    for id in ["magician_staff", "magicians_bond", "master_and_apprentice"] {
        assert_eq!(run.add_sigil(&data, id), None);
    }
    assert!(!data.obtainable(&run.sigils).contains(&"immortal_dark_magic".to_string()));
    let f = run.add_sigil(&data, "black_chaos_rite").expect("the fourth piece fuses");
    assert_eq!(f.result, "immortal_dark_magic");
    assert_eq!(run.sigils, vec!["immortal_dark_magic".to_string()]);
    assert_eq!(run.duel_sigils(&data).len(), 1);
}

// ------------------------------------------------------------------ duels

#[test]
fn a_duel_without_sigils_has_no_sigil_cards() {
    let d = duel(&[], &[], &[]);
    assert!(d.players[0].sigils.is_empty() && d.players[1].sigils.is_empty());
}

#[test]
fn black_chaos_rite_tributes_dark_magician_for_dmoc_once_per_duel() {
    let mut d = duel(&["black_chaos_rite"], &[DMOC], &[SILVER_FANG, DMOC]);
    // No Dark Magician to Tribute: nothing to do.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == sigil(0))));
    up(&mut d, 0, 0, DARK_MAGICIAN);
    let act = Action::Activate { source: sigil(0), targets: vec![CardRef::monster(0, 0)] };
    assert!(d.legal_actions().contains(&act));
    d.apply(act).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![DMOC]);
    assert!(d.players[0].graveyard.contains(&DARK_MAGICIAN));
    assert_eq!(d.players[0].sigils.len(), 1, "the sigil stays");
    // Once per Duel.
    up(&mut d, 0, 1, DARK_MAGICIAN);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)));
}

#[test]
fn magicians_bond_searches_when_a_dark_magician_is_summoned_once_per_turn() {
    let mut d = duel(&["magicians_bond"], &[DARK_MAGICIAN, DMG], &[SILVER_FANG, DARK_MAGIC_ATTACK, SILVER_FANG]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, SILVER_FANG);
    summon(&mut d, DARK_MAGICIAN);
    settle(&mut d, true, &[]);
    assert!(d.players[0].hand.contains(&DARK_MAGIC_ATTACK), "hand: {:?}", d.players[0].hand);
    assert_eq!(d.players[0].deck, vec![SILVER_FANG, SILVER_FANG]);

    // A Celtic isn't a "Dark Magician" monster: no search.
    let mut d = duel(&["magicians_bond"], &[CELTIC], &[DARK_MAGIC_ATTACK]);
    summon(&mut d, CELTIC);
    settle(&mut d, true, &[]);
    assert!(!d.players[0].hand.contains(&DARK_MAGIC_ATTACK));
}

#[test]
fn magicians_bond_is_once_per_turn() {
    let mut d = duel(&["magicians_bond"], &[DARK_MAGICIAN], &[DMG, DARK_MAGIC_ATTACK]);
    for z in 0..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    summon(&mut d, DARK_MAGICIAN);
    settle(&mut d, true, &[DARK_MAGIC_ATTACK]);
    assert!(d.players[0].hand.contains(&DARK_MAGIC_ATTACK));
    // A second Dark Magician summoned the same turn: no second search.
    d.players[0].normal_summoned_this_turn = false;
    d.players[0].hand.push(DARK_MAGICIAN);
    summon(&mut d, DARK_MAGICIAN);
    settle(&mut d, true, &[]);
    assert_eq!(d.players[0].deck, vec![DMG]);
}

#[test]
fn master_and_apprentice_summons_a_dark_magician_from_hand_when_one_is_destroyed() {
    let mut d = duel(&["master_and_apprentice"], &[DARK_HOLE, DMG], &[SILVER_FANG]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    let hole = CardRef::hand(0, 0);
    d.apply(Action::Activate { source: hole, targets: vec![] }).unwrap();
    settle(&mut d, true, &[]);
    assert_eq!(on_field(&d, 0), vec![DMG]);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn immortal_dark_magic_boosts_and_calls_dark_magicians() {
    let data = data();
    let idm = data.sigil("immortal_dark_magic").unwrap();
    let card = db().get(DARK_MAGICIAN).unwrap().clone();
    assert_eq!(idm.bonus_for(&card), (600, 0));

    // Normal Summon a Spellcaster: a Dark Magician from the Deck, and a card
    // that mentions it to the hand.
    let mut d = duel(&["immortal_dark_magic"], &[ELF], &[SILVER_FANG, DARK_MAGIC_ATTACK, DARK_MAGICIAN]);
    summon(&mut d, ELF);
    settle(&mut d, true, &[DARK_MAGICIAN, DARK_MAGIC_ATTACK]);
    assert_eq!(on_field(&d, 0), vec![DARK_MAGICIAN, ELF]);
    assert!(d.players[0].hand.contains(&DARK_MAGIC_ATTACK));

    // A Dark Magician destroyed: Dark Paladin from the Extra Deck.
    let mut d = duel_extra(&["immortal_dark_magic"], &[DARK_HOLE], &[SILVER_FANG], &[DARK_PALADIN]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    settle(&mut d, true, &[DARK_PALADIN]);
    assert_eq!(on_field(&d, 0), vec![DARK_PALADIN]);
}

// ------------------------------------------------------------------ more combos

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 0's monster in zone 0 attacks player 1's in zone 0 (both face-up
/// Attack Position), then play settles.
fn attack_first(d: &mut Duel, use_sigils: bool, prefer: &[CardId]) {
    to_battle(d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(d, use_sigils, prefer);
}

#[test]
fn the_new_combo_sigils_load_and_fuse() {
    let data = data();
    let text = |id: &str| data.sigil(id).unwrap().text();
    assert_eq!(text("four_elements"), "Monsters you control gain 200 ATK for each different Attribute among monsters you control.");
    assert!(text("wildfire").starts_with("Pyro monsters you control gain 600 ATK. FIRE monsters you control gain 200 more ATK/DEF."));
    assert_eq!(text("chitin_carapace"), "Insect monsters you control gain 800 DEF.");
    for (pieces, result) in [
        (&["ember_orb", "tide_orb", "gale_orb", "earth_orb"][..], "four_elements"),
        (&["lightning_fire", "ember_orb"][..], "wildfire"),
        (&["warrior_blade", "vanguard_call"][..], "banner_of_the_vanguard"),
        (&["scales_and_claws", "stampede"][..], "pack_of_tyrants"),
    ] {
        let mut run = RogueRun::new(&data, 1);
        let mut got = None;
        for p in pieces {
            got = run.add_sigil(&data, p);
        }
        assert_eq!(got.map(|f| f.result), Some(result.to_string()));
        assert_eq!(run.sigils, vec![result.to_string()]);
    }
}

#[test]
fn four_elements_counts_different_attributes() {
    let mut d = duel(&["four_elements"], &[], &[]);
    up(&mut d, 0, 0, SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 200);
    up(&mut d, 0, 1, FERAL_IMP);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 400);
    // A second EARTH monster adds no Attribute.
    up(&mut d, 0, 2, SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1300 + 400);
    // The opponent's monsters don't count, nor get it.
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 400);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3000);
}

#[test]
fn wildfire_burns_when_a_pyro_destroys_a_monster_by_battle() {
    let mut d = duel(&["wildfire"], &[], &[]);
    up(&mut d, 0, 0, INPACHI);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850 + 600 + 200);
    let lp = d.players[1].lp;
    attack_first(&mut d, false, &[]);
    assert_eq!(d.players[1].lp, lp - (2650 - 1400) - 1000);

    // A non-Pyro destroying one: no burn.
    let mut d = duel(&["wildfire"], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    attack_first(&mut d, false, &[]);
    assert_eq!(d.players[1].lp, lp - (3000 - 1400));
}

#[test]
fn dragons_claws_burns_500() {
    let mut d = duel(&["dragons_claws"], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    let lp = d.players[1].lp;
    attack_first(&mut d, false, &[]);
    assert_eq!(d.players[1].lp, lp - 1600 - 500);
}

#[test]
fn stampede_and_pack_of_tyrants_let_a_dinosaur_attack_again() {
    let mut d = duel(&["stampede"], &[], &[]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    attack_first(&mut d, true, &[]);
    let again = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. }));
    assert!(again(&d), "Kabazauls can attack again");

    // Without the sigil it can't.
    let mut d = duel(&[], &[], &[]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    attack_first(&mut d, true, &[]);
    assert!(!again(&d));

    // Pack of Tyrants: +600, a Dinosaur from the hand, and a second attack.
    let mut d = duel(&["pack_of_tyrants"], &[URABY, CELTIC], &[]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2300);
    attack_first(&mut d, true, &[URABY]);
    assert_eq!(on_field(&d, 0), vec![KABAZAULS, URABY]);
    assert_eq!(d.players[0].hand, vec![CELTIC]);
    assert!(again(&d));
}

#[test]
fn vanguard_call_and_the_banner_bring_a_warrior_from_the_hand() {
    let mut d = duel(&["vanguard_call"], &[AXE_RAIDER, DARK_BLADE], &[]);
    summon(&mut d, AXE_RAIDER);
    settle(&mut d, true, &[]);
    assert_eq!(on_field(&d, 0), vec![DARK_BLADE, AXE_RAIDER]);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(d.players[0].hand.is_empty());

    // Only on a Warrior's Normal Summon.
    let mut d = duel(&["vanguard_call"], &[FERAL_IMP, DARK_BLADE], &[]);
    summon(&mut d, FERAL_IMP);
    settle(&mut d, true, &[]);
    assert_eq!(on_field(&d, 0), vec![FERAL_IMP]);

    let mut d = duel(&["banner_of_the_vanguard"], &[AXE_RAIDER, DARK_BLADE], &[]);
    summon(&mut d, AXE_RAIDER);
    settle(&mut d, true, &[]);
    assert_eq!(on_field(&d, 0), vec![DARK_BLADE, AXE_RAIDER]);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1800 + 500);
}

// ------------------------------------------------------------------ batch 3

const BEAN_SOLDIER: CardId = 84990171; // EARTH plant normal L4 1400/1300
const TRIPWIRE: CardId = 45042329; // EARTH thunder normal L4 1200/1300
const MYSTIC_CLOWN: CardId = 47060154; // DARK fiend normal L4 1500/1000

fn def_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpDefense, 0));
}

/// Plays on (passing, and using sigil effects) until Main Phase 1 of `turn`.
fn play_to_main1(d: &mut Duel, turn: u32) {
    for _ in 0..100 {
        settle(d, true, &[]);
        if d.turn == turn && d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never reached turn {turn}");
}

#[test]
fn conditional_and_counted_boosts() {
    let atk = |d: &Duel, z| d.atk(CardRef::monster(0, z));
    let text = |id: &str| data().sigil(id).unwrap().text();
    assert_eq!(text("last_word"), "While you have no cards in your hand, monsters you control gain 700 ATK.");
    assert_eq!(text("prismatic_menagerie"), "Monsters you control gain 100 ATK for each different Type among face-up monsters you control (max. 500).");
    assert_eq!(
        text("sun_and_moon_dial"),
        "During your turn, monsters you control gain 200 ATK. During your opponent's turn, monsters you control gain 200 DEF."
    );
    assert_eq!(
        text("eclipse_locket"),
        "While you have a LIGHT and a DARK monster in your GY, monsters you control gain 350 ATK/DEF."
    );
    assert_eq!(text("overcharge"), "Thunder monsters you control gain 200 ATK for each other face-up Thunder monster you control.");

    // Last Word: only with an empty hand.
    let mut d = duel(&["last_word"], &[CELTIC], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(atk(&d, 0), 1400);
    d.players[0].hand.clear();
    assert_eq!(atk(&d, 0), 2100);

    // Lone Champion: exactly 1 monster.
    let mut d = duel(&["lone_champion"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(atk(&d, 0), 1600);
    up(&mut d, 0, 1, SILVER_FANG);
    assert_eq!(atk(&d, 0), 1400);

    // Prismatic Menagerie: per Type, Kindred Bond: per other of its Type.
    let mut d = duel(&["prismatic_menagerie", "kindred_bond"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    up(&mut d, 0, 2, SILVER_FANG);
    assert_eq!(atk(&d, 0), 1400 + 200 + 100);
    assert_eq!(atk(&d, 2), 1200 + 200);
    assert_eq!(d.def(CardRef::monster(0, 1)), 1150 + 100);

    // Commoner's Epitaph and Grave Lantern: the GY, up to their max.
    let mut d = duel(&["commoners_epitaph", "grave_lantern"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![SILVER_FANG, CELTIC, DMOC];
    assert_eq!(atk(&d, 0), 1400 + 75 * 2);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200 + 300);
    d.players[0].graveyard = vec![SILVER_FANG; 12];
    assert_eq!(atk(&d, 0), 1400 + 600);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200 + 800);

    // Eclipse Locket: a LIGHT and a DARK in the GY.
    let mut d = duel(&["eclipse_locket"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![BEWD];
    assert_eq!(atk(&d, 0), 1400);
    d.players[0].graveyard.push(FERAL_IMP);
    assert_eq!(atk(&d, 0), 1750);

    // Sun and Moon Dial: ATK on your turn, DEF on theirs.
    let mut d = duel(&["sun_and_moon_dial"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!((atk(&d, 0), d.def(CardRef::monster(0, 0))), (1600, 1200));
    d.turn_player = 1;
    assert_eq!((atk(&d, 0), d.def(CardRef::monster(0, 0))), (1400, 1400));

    // Underdog's Emblem: fewer LP and fewer monsters.
    let mut d = duel(&["underdogs_emblem"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    assert_eq!(atk(&d, 0), 1400);
    d.players[0].lp -= 1000;
    assert_eq!(atk(&d, 0), 2300);

    // Twin Banner: exactly 2, of different Types.
    let mut d = duel(&["twin_banner"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    assert_eq!(atk(&d, 0), 1600);
    up(&mut d, 0, 2, AXE_RAIDER);
    assert_eq!(atk(&d, 0), 1400);

    // Overcharge: the other Thunders.
    let mut d = duel(&["overcharge"], &[], &[]);
    up(&mut d, 0, 0, TRIPWIRE);
    assert_eq!(atk(&d, 0), 1200);
    up(&mut d, 0, 1, TRIPWIRE);
    assert_eq!(atk(&d, 0), 1400);

    // Off the field only fixed boosts count.
    let s = data().sigil("last_word").unwrap().clone();
    assert_eq!(s.bonus_for(db().get(CELTIC).unwrap()), (0, 0));
}

#[test]
fn rallying_banner_and_inferno_crown_fuse() {
    let data = data();
    for (pieces, result) in [
        (&["veterans_might", "underdogs_emblem", "twin_banner"][..], "rallying_banner"),
        (&["ember_orb", "funeral_pyre"][..], "inferno_crown"),
    ] {
        let mut run = RogueRun::new(&data, 1);
        let mut got = None;
        for p in pieces {
            got = run.add_sigil(&data, p);
        }
        assert_eq!(got.map(|f| f.result), Some(result.to_string()));
    }
    let mut d = duel(&["rallying_banner"], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.atk(CardRef::monster(0, 1))), (1900, 1200));
    d.players[0].lp = 100;
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.atk(CardRef::monster(0, 1))), (2600, 1900));
}

#[test]
fn standby_and_end_phase_sigils() {
    // Eternal Flame and Bottomless Draw in your End Phase only; Healing
    // Spring in your Standby Phase.
    let mut d = duel(&["eternal_flame", "bottomless_draw", "healing_spring"], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[1].lp, 8000 - 200);
    assert_eq!(d.players[0].lp, 8000 + 200);
    assert_eq!(d.players[0].hand.len(), 2, "1 from Bottomless Draw, 1 drawn");

    // Second Wind: 2 cards, once per Duel.
    let mut d = duel(&["second_wind"], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].hand.len(), 3);
    d.players[0].hand.clear();
    play_to_main1(&mut d, 7);
    assert_eq!(d.players[0].hand.len(), 1);

    // Photosynthesis and Patient Guardian.
    let mut d = duel(&["photosynthesis", "patient_guardian"], &[CELTIC], &[SILVER_FANG; 10]);
    def_up(&mut d, 0, 0, BEAN_SOLDIER);
    def_up(&mut d, 0, 1, BEAN_SOLDIER);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].lp, 8000 + 600 + 300);
}

#[test]
fn battle_and_destruction_sigils() {
    // Titan's Charge: a Level 7+ attacks again, without asking.
    let mut d = duel(&["titans_charge"], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    attack_first(&mut d, false, &[]);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));

    // Funeral Pyre / Inferno Crown: a FIRE monster of yours destroyed.
    for (sigil, burn) in [("funeral_pyre", 600), ("inferno_crown", 1000)] {
        let mut d = duel(&[sigil], &[], &[]);
        up(&mut d, 0, 0, INPACHI);
        up(&mut d, 1, 0, BEWD);
        attack_first(&mut d, false, &[]);
        assert_eq!(d.players[0].graveyard, vec![INPACHI]);
        assert_eq!(d.players[1].lp, 8000 - burn, "{sigil}");
    }

    // Infernal Recruiter: a Fiend destroyed searches a small Fiend.
    let mut d = duel(&["infernal_recruiter"], &[], &[SILVER_FANG, MYSTIC_CLOWN]);
    up(&mut d, 0, 0, FERAL_IMP);
    up(&mut d, 1, 0, BEWD);
    attack_first(&mut d, true, &[]);
    assert_eq!(d.players[0].hand, vec![MYSTIC_CLOWN]);
}

#[test]
fn mulligans_offer_stops_a_search_from_the_deck() {
    // Magician's Bond resolves, but nothing leaves the Deck for the hand.
    let mut d = duel(&["magicians_bond", "mulligans_offer"], &[DARK_MAGICIAN, DMG], &[SILVER_FANG, DARK_MAGIC_ATTACK, SILVER_FANG]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, SILVER_FANG);
    summon(&mut d, DARK_MAGICIAN);
    settle(&mut d, true, &[]);
    assert!(!d.players[0].hand.contains(&DARK_MAGIC_ATTACK), "hand: {:?}", d.players[0].hand);
    assert_eq!(d.players[0].deck.len(), 3);
}

const TORRENTIAL: CardId = 53582587; // Torrential Tribute

/// A Spellcaster Normal Summoned with Immortal Dark Magic, against a set
/// Torrential Tribute.
fn idm_against_torrential() -> Duel {
    let mut d = duel(&["immortal_dark_magic"], &[ELF], &[SILVER_FANG, DARK_MAGIC_ATTACK, DARK_MAGICIAN]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TORRENTIAL, Position::FaceDownDefense, 0));
    summon(&mut d, ELF);
    d
}

/// As ygopro (and King's Knight's ruling): the sigil's trigger starts the
/// chain, and Torrential Tribute, answering the summon, is Chain Link 2. It
/// resolves first; the sigil still Special Summons and searches.
#[test]
fn torrential_tribute_chains_to_immortal_dark_magic() {
    let mut d = idm_against_torrential();
    // The trigger comes before anyone answers the summon.
    assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::ChooseTargets { source: sigil(0) } });
    d.apply(Action::Activate { source: sigil(0), targets: vec![] }).unwrap();
    // The opponent answers the sigil, and with it the summon.
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Chain } });
    let elf = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == ELF)).unwrap());
    assert_eq!(d.answering_summon(), Some(elf));
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    settle(&mut d, true, &[DARK_MAGICIAN, DARK_MAGIC_ATTACK]);
    assert_eq!(on_field(&d, 0), vec![DARK_MAGICIAN]);
    assert!(d.players[0].graveyard.contains(&ELF));
    assert!(d.players[0].hand.contains(&DARK_MAGIC_ATTACK));
}

/// Marauding Captain's ruling: Torrential Tribute may wait for the monster
/// the sigil Special Summons instead; the Normal Summon can't be answered
/// once the sigil's chain is over.
#[test]
fn torrential_tribute_can_wait_for_immortal_dark_magics_summon() {
    let mut d = idm_against_torrential();
    d.apply(Action::Activate { source: sigil(0), targets: vec![] }).unwrap();
    d.apply(Action::Pass).unwrap();
    for _ in 0..20 {
        if matches!(d.prompt().kind, PromptKind::Window { .. }) && d.prompt().player == 1 {
            break;
        }
        let legal = d.legal_actions();
        let pick = legal.iter().find(|a| matches!(a, Action::Pick { card } if d.card_at(*card).is_some_and(|c| c == DARK_MAGICIAN || c == DARK_MAGIC_ATTACK)));
        d.apply(pick.or(legal.first()).unwrap().clone()).unwrap();
    }
    let dm = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == DARK_MAGICIAN)).unwrap());
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Summon(dm) } });
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
    assert!(d.players[0].hand.contains(&DARK_MAGIC_ATTACK));
}
