//! Rogue: the duel-start sigils (ygo-rogue-duelist's `EVENT_STARTUP`
//! relics): cards to the starting hand, onto the field, into the
//! opponent's Deck.

use std::sync::OnceLock;

use duel_core::rogue::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3
const CELTIC: CardId = 91152256; // EARTH warrior normal L4
const METALMORPH: CardId = 68540058;
const STRONGHOLD: CardId = 13955608; // Stronghold the Moving Fortress
const LEGENDARY_SWORD: CardId = 61854111; // Equip Spell
const AXE_OF_DESPAIR: CardId = 40619825; // Equip Spell
const HARPIE_LADY: CardId = 76812113;
const HARPIE_LADY_1: CardId = 91932350; // always treated as "Harpie Lady"
const CYBER_HARPIE: CardId = 80316585; // always treated as "Harpie Lady"
const HARPIE_SISTERS: CardId = 12206212; // not "Harpie Lady"
const SOGEN: CardId = 86318356; // Field Spell
const UMI: CardId = 22702055; // Field Spell
const TOON_WORLD: CardId = 15259703;
const PYRAMID_OF_LIGHT: CardId = 53569894;
const FINAL_COUNTDOWN: CardId = 95308449;
const INSECT_LV1: CardId = 49441499;
const INSECT_LV3: CardId = 34088136;
const INSECT_LV5: CardId = 34830502;
const HORUS_LV6: CardId = 11224103;
const LEVEL_UP: CardId = 25290459;
const Y_DRAGON_HEAD: CardId = 65622692; // Union
const BLACK_LUSTER_RITUAL: CardId = 55761792;
const BLACK_LUSTER_SOLDIER: CardId = 5405694; // Ritual Monster
const PARACIDE: CardId = 27911549;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A 40-card Deck: `cards`, then Silver Fangs.
fn deck(cards: &[CardId]) -> Vec<CardId> {
    let mut d = cards.to_vec();
    d.resize(40, SILVER_FANG);
    d
}

/// A new duel (seed `seed`, player 0 first) where player 0 holds `sigils`
/// and plays `mine`; Celtics for player 1. With the opening events.
fn start(sigils: &[&str], mine: Vec<CardId>, seed: u64) -> (Duel, Vec<Event>) {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let cfg = DuelConfig { seed, first_player: 0, sigils: cards, ..Default::default() };
    Duel::new(db(), [mine, vec![CELTIC; 40]], cfg).unwrap()
}

/// The cards the sigils added to player `p`'s hand as the duel started
/// (before the opening hands).
fn added(ev: &[Event], p: PlayerId) -> Vec<CardId> {
    ev.iter()
        .take_while(|e| !matches!(e, Event::Draw { .. }))
        .filter_map(|e| match e {
            Event::AddedToHand { player, card } if *player == p => Some(*card),
            _ => None,
        })
        .collect()
}

/// How many cards player 0 has in hand without sigils (same seed and Deck).
fn plain_hand(mine: &[CardId], seed: u64) -> usize {
    start(&[], mine.to_vec(), seed).0.players[0].hand.len()
}

fn count(cards: &[CardId], id: CardId) -> usize {
    cards.iter().filter(|&&c| c == id).count()
}

fn face_up_spell_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().filter(|s| s.position.is_face_up()).map(|s| s.card).collect()
}

// Upstream (all of them): EVENT_STARTUP runs before the opening hands are
// drawn (variant_relics.py's Parasite note), so the card comes on top of the
// opening hand (6 cards), and "random" is the duel's seeded RNG
// (Group.RandomSelect). Here: the same, before `Duel::new` draws.

#[test]
fn the_start_sigils_load_with_their_ops() {
    let data = data();
    for id in [
        "metal_coating", "gadget_stronghold", "armory_aid", "harpies_call", "terraforming", "toon_premiere", "pyramid_of_lightning",
        "final_hour", "level_one", "level_up", "union_hangar", "ten_thousand_hands", "parasite_infestation",
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("{id} is missing"));
        assert!(!s.start.is_empty(), "{id} does nothing at the start");
        assert!(s.duel_card().is_some(), "{id} is not handed to the duel");
    }
}

/// Upstream: the Duel's Deck gets a "Metalmorph" when it holds none
/// (campaign_expansion), and EVENT_STARTUP moves one to the hand. Here: the
/// Deck's, else a new one from outside the Duel (the same result).
#[test]
fn metal_coating_adds_metalmorph_on_top_of_the_opening_hand() {
    let mine = deck(&[]);
    let (d, ev) = start(&["metal_coating"], mine.clone(), 3);
    assert_eq!(added(&ev, 0), vec![METALMORPH], "a new one: the Deck has none");
    assert_eq!(d.players[0].hand.len(), plain_hand(&mine, 3) + 1);
    assert_eq!(d.players[0].deck.len(), 40 - plain_hand(&mine, 3), "the Deck lost nothing");
    assert!(added(&ev, 1).is_empty(), "nothing for the opponent");

    // With one in the Deck, that one comes.
    let mine = deck(&[METALMORPH]);
    let (d, ev) = start(&["metal_coating"], mine, 3);
    assert_eq!(added(&ev, 0), vec![METALMORPH]);
    assert_eq!(count(&d.players[0].deck, METALMORPH), 0);
    assert_eq!(d.players[0].deck.len() + d.players[0].hand.len(), 40);
}

/// Upstream: like Metal Coating, the Duel's Deck gets a Stronghold when it
/// holds none, and EVENT_STARTUP moves the Deck's copy to the hand. Here:
/// the Deck's, else a new one (the same result).
#[test]
fn gadget_stronghold_adds_stronghold_to_the_opening_hand() {
    let data = data();
    assert_eq!(data.sigil("gadget_stronghold").unwrap().price, 70);
    let mine = deck(&[]);
    let (d, ev) = start(&["gadget_stronghold"], mine.clone(), 3);
    assert_eq!(added(&ev, 0), vec![STRONGHOLD], "a new one: the Deck has none");
    assert_eq!(d.players[0].hand.len(), plain_hand(&mine, 3) + 1);
    assert_eq!(d.players[0].deck.len(), 40 - plain_hand(&mine, 3));

    let (d, ev) = start(&["gadget_stronghold"], deck(&[STRONGHOLD]), 3);
    assert_eq!(added(&ev, 0), vec![STRONGHOLD]);
    assert_eq!(count(&d.players[0].deck, STRONGHOLD), 0, "the Deck's copy came");
    assert_eq!(d.players[0].deck.len() + d.players[0].hand.len(), 40);
}

/// Upstream: approved_relic_effects `armory_aid`: 1 random Equip Spell from
/// the Deck (none: nothing), then the Deck is shuffled.
#[test]
fn armory_aid_adds_a_random_equip_spell() {
    let mine = deck(&[LEGENDARY_SWORD, AXE_OF_DESPAIR, SOGEN]);
    let mut seen = Vec::new();
    for seed in 0..12 {
        let (d, ev) = start(&["armory_aid"], mine.clone(), seed);
        let got = added(&ev, 0);
        assert_eq!(got.len(), 1);
        assert!([LEGENDARY_SWORD, AXE_OF_DESPAIR].contains(&got[0]), "an Equip Spell, not a Field Spell");
        assert_eq!(d.players[0].hand.len(), plain_hand(&mine, seed) + 1);
        seen.push(got[0]);
    }
    assert!(seen.contains(&LEGENDARY_SWORD) && seen.contains(&AXE_OF_DESPAIR), "the pick is random");
    // The same seed picks the same card.
    assert_eq!(added(&start(&["armory_aid"], mine.clone(), 5).1, 0), added(&start(&["armory_aid"], mine, 5).1, 0));
    let (_, ev) = start(&["armory_aid"], deck(&[SOGEN]), 1);
    assert!(added(&ev, 0).is_empty(), "no Equip Spell, nothing");
}

/// Upstream: up to 3 random cards that are "Harpie Lady" by Card.IsCode
/// (the alias: Harpie Lady 1/2/3, Cyber Harpie Lady; not Harpie Lady
/// Sisters).
#[test]
fn harpies_call_adds_up_to_3_harpie_ladies() {
    let mine = deck(&[HARPIE_LADY, HARPIE_LADY, HARPIE_LADY_1, CYBER_HARPIE, HARPIE_SISTERS]);
    let (d, ev) = start(&["harpies_call"], mine.clone(), 2);
    let got = added(&ev, 0);
    assert_eq!(got.len(), 3);
    assert!(got.iter().all(|c| [HARPIE_LADY, HARPIE_LADY_1, CYBER_HARPIE].contains(c)), "{got:?}");
    assert_eq!(d.players[0].hand.len(), plain_hand(&mine, 2) + 3);
    // Fewer in the Deck: all of them.
    let (_, ev) = start(&["harpies_call"], deck(&[HARPIE_LADY_1, HARPIE_SISTERS]), 2);
    assert_eq!(added(&ev, 0), vec![HARPIE_LADY_1]);
}

/// Upstream: artifact_effects `starting_field_spell`.
#[test]
fn terraforming_adds_a_random_field_spell() {
    let (_, ev) = start(&["terraforming"], deck(&[SOGEN, UMI, LEGENDARY_SWORD]), 4);
    let got = added(&ev, 0);
    assert!(got.len() == 1 && [SOGEN, UMI].contains(&got[0]), "{got:?}");
    let (_, ev) = start(&["terraforming"], deck(&[LEGENDARY_SWORD]), 4);
    assert!(added(&ev, 0).is_empty());
}

/// Upstream: `starting_toon_world`: the Deck's Toon World is moved face-up
/// to the Spell & Trap Zone (no activation, so no 1000 LP); none in the
/// Deck: nothing.
#[test]
fn toon_premiere_places_toon_world_without_paying() {
    let (d, ev) = start(&["toon_premiere"], deck(&[TOON_WORLD]), 1);
    assert_eq!(face_up_spell_traps(&d, 0), vec![TOON_WORLD]);
    assert_eq!(count(&d.players[0].deck, TOON_WORLD) + count(&d.players[0].hand, TOON_WORLD), 0, "taken from the Deck");
    assert_eq!(d.players[0].lp, 8000, "no cost paid");
    assert!(ev.iter().any(|e| matches!(e, Event::Placed { player: 0, card: TOON_WORLD })));
    assert!(!ev.iter().any(|e| matches!(e, Event::Activate { .. })), "not activated");
    let (d, _) = start(&["toon_premiere"], deck(&[]), 1);
    assert!(face_up_spell_traps(&d, 0).is_empty(), "no Toon World in the Deck");
}

/// Upstream: `starting_pyramid`: a new "Pyramid of Light" from outside the
/// Duel (Duel.CreateToken), never the Deck's.
#[test]
fn pyramid_of_lightning_places_a_new_pyramid_of_light() {
    let mine = deck(&[PYRAMID_OF_LIGHT]);
    let (d, _) = start(&["pyramid_of_lightning"], mine, 6);
    assert_eq!(face_up_spell_traps(&d, 0), vec![PYRAMID_OF_LIGHT]);
    let p = &d.players[0];
    assert_eq!(p.deck.len() + p.hand.len(), 40, "the Deck's copy stays");
    assert_eq!(count(&p.deck, PYRAMID_OF_LIGHT) + count(&p.hand, PYRAMID_OF_LIGHT), 1);
    assert!(face_up_spell_traps(&d, 1).is_empty(), "not the opponent's");
}

/// Upstream: `countdown`: the Deck's "Final Countdown" (never a new one;
/// none: nothing), and on gaining it the run's pool gets one
/// (campaign_expansion `obtained`).
#[test]
fn final_hour_adds_final_countdown_from_the_deck() {
    let (d, ev) = start(&["final_hour"], deck(&[FINAL_COUNTDOWN]), 2);
    assert_eq!(added(&ev, 0), vec![FINAL_COUNTDOWN]);
    assert_eq!(count(&d.players[0].deck, FINAL_COUNTDOWN), 0);
    let (_, ev) = start(&["final_hour"], deck(&[]), 2);
    assert!(added(&ev, 0).is_empty(), "none in the Deck, none created");
}

#[test]
fn final_hour_puts_final_countdown_in_the_card_pool_when_gained() {
    let db = db();
    let data = data();
    // Bought in the shop.
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.round = 2;
    run.shop = Some(ShopOffer {
        cards: Vec::new(),
        card_sets: Vec::new(),
        packs: Vec::new(),
        sigils: vec![("final_hour".into(), false), ("armory_aid".into(), false)],
        pack_sets: Vec::new(),
        guidance: None,
        rerolls: 0,
        ..Default::default()
    });
    s.rogue = Some(run);
    s.coins = 1000;
    let before = s.trunk.get(&FINAL_COUNTDOWN).copied().unwrap_or(0);
    s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(s.trunk.get(&FINAL_COUNTDOWN).copied().unwrap_or(0), before + 1);
    // Another sigil adds nothing.
    s.buy_offer_sigil(&data, 1).unwrap();
    assert_eq!(s.trunk.get(&FINAL_COUNTDOWN).copied().unwrap_or(0), before + 1);

    // Picked as the starting sigil.
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::ChooseSigil { offers: vec!["final_hour".into()] };
    s.rogue = Some(run);
    let before = s.trunk.get(&FINAL_COUNTDOWN).copied().unwrap_or(0);
    s.choose_sigil(&data, "final_hour").unwrap();
    assert_eq!(s.trunk.get(&FINAL_COUNTDOWN).copied().unwrap_or(0), before + 1);
    assert!(s.choose_sigil(&data, "final_hour").is_err(), "not on offer any more");
}

/// Upstream: `starting_low_level`: a random monster of the LV archetype
/// (set code 0x41) of Level 1 to 4. Here: an "LV<n>" name.
#[test]
fn level_one_adds_a_low_level_lv_monster() {
    let mine = deck(&[INSECT_LV1, INSECT_LV3, INSECT_LV5, HORUS_LV6]);
    for seed in 0..6 {
        let got = added(&start(&["level_one"], mine.clone(), seed).1, 0);
        assert!(got.len() == 1 && [INSECT_LV1, INSECT_LV3].contains(&got[0]), "{got:?}");
    }
    let (_, ev) = start(&["level_one"], deck(&[INSECT_LV5, HORUS_LV6, CELTIC]), 0);
    assert!(added(&ev, 0).is_empty(), "no LV monster of Level 4 or lower");
}

/// Upstream: `starting_level_up`: the Deck's "Level Up!", else a new one
/// from outside the Duel.
#[test]
fn level_up_adds_level_up() {
    let (d, ev) = start(&["level_up"], deck(&[LEVEL_UP]), 3);
    assert_eq!(added(&ev, 0), vec![LEVEL_UP]);
    assert_eq!(d.players[0].deck.len() + d.players[0].hand.len(), 40, "the Deck's");
    let (d, ev) = start(&["level_up"], deck(&[]), 3);
    assert_eq!(added(&ev, 0), vec![LEVEL_UP]);
    assert_eq!(d.players[0].deck.len() + d.players[0].hand.len(), 41, "a new one");
}

/// Upstream: `starting_union`.
#[test]
fn union_hangar_adds_a_union_monster() {
    let (_, ev) = start(&["union_hangar"], deck(&[Y_DRAGON_HEAD, CELTIC]), 1);
    assert_eq!(added(&ev, 0), vec![Y_DRAGON_HEAD]);
    let (_, ev) = start(&["union_hangar"], deck(&[CELTIC]), 1);
    assert!(added(&ev, 0).is_empty());
}

/// Upstream: `starting_ritual`: a Ritual Monster or a Ritual Spell.
#[test]
fn ten_thousand_hands_adds_a_ritual_card() {
    let mine = deck(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER, LEGENDARY_SWORD]);
    let mut seen = Vec::new();
    for seed in 0..12 {
        let got = added(&start(&["ten_thousand_hands"], mine.clone(), seed).1, 0);
        assert!(got.len() == 1 && [BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER].contains(&got[0]), "{got:?}");
        seen.push(got[0]);
    }
    assert!(seen.contains(&BLACK_LUSTER_RITUAL) && seen.contains(&BLACK_LUSTER_SOLDIER));
    assert!(added(&start(&["ten_thousand_hands"], deck(&[LEGENDARY_SWORD]), 0).1, 0).is_empty());
}

/// Upstream: `parasite_infestation`: at the start of turn 1's Draw Phase,
/// after both opening hands, a new "Parasite Paracide" goes face-up into
/// the opponent's Deck with its when-drawn trigger; the relic's holder owns
/// it. Here: right after the opening hands (the same moment in play); the
/// holder owns it (`foreign`), so it goes to their GY.
#[test]
fn parasite_infestation_plants_paracide_in_the_opponents_deck() {
    let (mut d, _) = start(&["parasite_infestation"], deck(&[]), 7);
    assert!(!d.players[1].hand.contains(&PARACIDE), "never in the opening hand");
    assert_eq!(count(&d.players[1].deck, PARACIDE), 1);
    assert_eq!(d.players[1].deck.len() + d.players[1].hand.len(), 41);
    assert_eq!(d.players[1].planted, vec![PARACIDE]);
    assert_eq!(count(&d.players[0].deck, PARACIDE), 0, "not the holder's Deck");

    // Drawn: Special Summoned in Defense Position, 1000 damage to the drawer.
    let deck1 = &mut d.players[1].deck;
    let i = deck1.iter().position(|&c| c == PARACIDE).unwrap();
    let top = deck1.len() - 1;
    deck1.swap(i, top);
    for _ in 0..200 {
        if d.turn == 2 && d.phase == Phase::Main1 && d.chain().is_empty() {
            break;
        }
        let legal = d.legal_actions();
        let a = [Action::NextPhase, Action::Pass]
            .into_iter()
            .find(|a| legal.contains(a))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    let field: Vec<_> = d.players[1].monsters.iter().flatten().collect();
    assert!(field.iter().any(|m| m.card == PARACIDE && !m.position.is_attack()), "summoned in Defense Position");
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn start_ops_replay_the_same() {
    let (d, _) = start(&["armory_aid", "harpies_call", "parasite_infestation"], deck(&[LEGENDARY_SWORD, AXE_OF_DESPAIR, HARPIE_LADY, HARPIE_LADY_1]), 9);
    let (again, _) = Duel::replay(db(), &d.record()).unwrap();
    assert_eq!(again.players[0].hand, d.players[0].hand);
    assert_eq!(again.players[0].deck, d.players[0].deck);
    assert_eq!(again.players[1].deck, d.players[1].deck);
}
