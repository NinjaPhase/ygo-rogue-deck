//! Effects of the cards in Lumis and Umbra's booster
//! (`assets/data/cards/packs/LUMIS-AND-UMBRA.json`) that no other test file
//! covers, against the real card database.

use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139; // Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend, Level 6, 2500/1200
const KURIBOH: CardId = 40640057; // Fiend, Level 1, 300/200
const MST: CardId = 5318639;
const FIENDS_MIRROR: CardId = 31890399; // Ritual, Level 6
const GARMA_SWORD: CardId = 90844184; // Ritual, Level 7

// The booster cards.
const FULFILLMENT_OF_THE_CONTRACT: CardId = 48206762;
const CRASS_CLOWN: CardId = 93889755;
const BEASTLY_MIRROR_RITUAL: CardId = 81933259;
const GARMA_SWORD_OATH: CardId = 78577570;
const DARK_ENERGY: CardId = 4614116;

/// The ways offered to activate the card in hand slot 0.
fn ritual_options(d: &Duel) -> Vec<Vec<CardRef>> {
    options(d, CardRef::hand(0, 0))
}

// ------------------------------------------------------------------ monsters

#[test]
fn crass_clown_bounces_a_monster_when_changed_to_attack_position() {
    let mut d = duel(&[]);
    up_def(&mut d, 0, 0, CRASS_CLOWN);
    up(&mut d, 1, 0, BEWD);
    d.turn = 3;
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(hand(&d, 1).last(), Some(&BEWD));
}

#[test]
fn crass_clown_does_nothing_when_changed_to_defense_position() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CRASS_CLOWN);
    up(&mut d, 1, 0, BEWD);
    d.turn = 3;
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

// ------------------------------------------------------------------ spells

#[test]
fn beastly_mirror_ritual_summons_fiends_mirror_with_six_levels() {
    let mut d = duel(&[BEASTLY_MIRROR_RITUAL, FIENDS_MIRROR, CELTIC, SUMMONED_SKULL]);
    let opts = ritual_options(&d);
    let celtic_only = vec![CardRef::hand(0, 1), CardRef::hand(0, 2)];
    assert!(!opts.contains(&celtic_only), "Level 4 is not enough: {opts:?}");
    let skull = vec![CardRef::hand(0, 1), CardRef::hand(0, 3)];
    assert!(opts.contains(&skull), "{opts:?}");
    activate_at(&mut d, CardRef::hand(0, 0), skull);
    resolve(&mut d);
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == FIENDS_MIRROR).expect("summoned");
    assert!(m.proper && m.special);
    assert!(grave(&d, 0).contains(&SUMMONED_SKULL));
    assert_eq!(hand(&d, 0), vec![CELTIC]);
}

#[test]
fn garma_sword_oath_summons_garma_sword_with_seven_levels() {
    let mut d = duel(&[GARMA_SWORD_OATH, GARMA_SWORD, SUMMONED_SKULL]);
    up(&mut d, 0, 0, KURIBOH);
    let opts = ritual_options(&d);
    assert!(!opts.contains(&vec![CardRef::hand(0, 1), CardRef::hand(0, 2)]), "Level 6 is not enough: {opts:?}");
    let both = vec![CardRef::hand(0, 1), M0(0), CardRef::hand(0, 2)];
    let both = opts
        .iter()
        .find(|o| o.len() == 3 && both.iter().all(|r| o.contains(r)))
        .cloned()
        .unwrap_or_else(|| panic!("Kuriboh on the field + Summoned Skull: {opts:?}"));
    activate_at(&mut d, CardRef::hand(0, 0), both);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![GARMA_SWORD]);
    assert!(grave(&d, 0).contains(&KURIBOH) && grave(&d, 0).contains(&SUMMONED_SKULL));
}

#[test]
fn fulfillment_of_the_contract_revives_a_ritual_monster_and_banishes_it_when_destroyed() {
    let mut d = duel(&[FULFILLMENT_OF_THE_CONTRACT, MST]);
    d.players[0].graveyard = vec![CELTIC, FIENDS_MIRROR];
    // It was Ritual Summoned before, so it may come back.
    d.players[0].grave_proper.push(FIENDS_MIRROR);
    let src = hand_ref(&d, 0, FULFILLMENT_OF_THE_CONTRACT);
    assert_eq!(options(&d, src), vec![vec![CardRef::grave(0, 1)]], "a Ritual Monster only");
    activate(&mut d, FULFILLMENT_OF_THE_CONTRACT, vec![CardRef::grave(0, 1)]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 800);
    assert_eq!(monsters(&d, 0), vec![FIENDS_MIRROR]);
    assert_eq!(spell_traps(&d, 0), vec![FULFILLMENT_OF_THE_CONTRACT], "equipped");
    let at = CardRef::spell_trap(0, d.players[0].spell_traps.iter().position(|s| s.is_some()).unwrap());
    activate(&mut d, MST, vec![at]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(banished(&d, 0).contains(&FIENDS_MIRROR));
    assert!(grave(&d, 0).contains(&FULFILLMENT_OF_THE_CONTRACT));
}

#[test]
fn fulfillment_of_the_contract_needs_800_lp_to_pay() {
    let mut d = duel(&[FULFILLMENT_OF_THE_CONTRACT]);
    d.players[0].graveyard = vec![FIENDS_MIRROR];
    d.players[0].lp = 700;
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn dark_energy_powers_up_a_fiend_only() {
    let mut d = duel(&[DARK_ENERGY]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 0, 1, CELTIC);
    let src = hand_ref(&d, 0, DARK_ENERGY);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "Fiend only");
    activate(&mut d, DARK_ENERGY, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2800, 1500));
}
