//! Effects of the cards in Mai Valentine's booster
//! (`assets/data/cards/packs/MAI-VALENTINE.json`) that no other test file
//! covers, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139; // LIGHT Dragon, 3000/2500
const KURIBOH: CardId = 40640057; // 300/200
const MST: CardId = 5318639;
const MAN_EATER: CardId = 54652250; // FLIP: destroy 1 monster (targets)
const HARPIE_LADY: CardId = 76812113; // WIND Winged Beast, 1300/1400
const THUNDER_KID: CardId = 15510988; // Thunder, 700/600
const POT_OF_GREED: CardId = 55144522;

// The booster cards.
const QUEENS_DOUBLE: CardId = 5901497; // 350/300
const PRINCESS_OF_TSURUGI: CardId = 51371017;
const AMAZONESS_SAGE: CardId = 53162898; // 1400/700
const AMAZONESS_TRAINEE: CardId = 89567993; // 1500/1300
const WARRIOR_LADY_OF_THE_WASTELAND: CardId = 5438492; // 1100/1200
const ARCANA_KNIGHT_JOKER: CardId = 6150044; // 3800/2500
const BLACK_PENDANT: CardId = 65169794;
const ELECTRO_WHIP: CardId = 37820550;
const FOLLOW_WIND: CardId = 98252586;
const HORN_OF_THE_UNICORN: CardId = 64047146;
const HORN_OF_LIGHT: CardId = 38552107;
const RISING_AIR_CURRENT: CardId = 45778932;

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

/// Where player `p`'s copy of `id` is in their Spell & Trap Zones.
fn st_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::spell_trap(p, d.players[p].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == id)).unwrap())
}

/// Equip `equip` from player 0's hand to their monster in zone 0, then
/// destroy it with Mystical Space Typhoon (stopping before any optional
/// effect it then offers).
fn equip_then_destroy(d: &mut Duel, equip: CardId) {
    activate(d, equip, vec![M0(0)]);
    resolve(d);
    let at = st_ref(d, 0, equip);
    activate(d, MST, vec![at]);
    settle(d);
}

// ------------------------------------------------------------------ monsters

#[test]
fn queens_double_attacks_directly_past_monsters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, QUEENS_DOUBLE);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 350);
}

#[test]
fn princess_of_tsurugi_burns_500_per_spell_and_trap_of_the_opponent() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    set_card(&mut d, 0, 0, MST);
    set_card(&mut d, 0, 1, POT_OF_GREED);
    set_monster(&mut d, 1, 0, PRINCESS_OF_TSURUGI);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1000, "two Spell & Trap Cards");
    assert_eq!(d.players[1].lp, 8000, "it was in Defense Position");
}

#[test]
fn amazoness_sage_destroys_a_spell_or_trap_after_attacking() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, AMAZONESS_SAGE);
    set_card(&mut d, 1, 0, POT_OF_GREED);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1400);
    assert!(spell_traps(&d, 1).is_empty());
    assert!(d.players[1].graveyard.contains(&POT_OF_GREED));
}

#[test]
fn amazoness_sage_does_nothing_unless_it_attacked() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, AMAZONESS_SAGE);
    set_card(&mut d, 0, 0, POT_OF_GREED);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 0), vec![POT_OF_GREED], "attacked, not attacking");
}

#[test]
fn amazoness_trainee_sends_its_kills_under_the_deck_and_gains_200() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, AMAZONESS_TRAINEE);
    up(&mut d, 1, 0, KURIBOH);
    to_battle(&mut d);
    let mut ev = d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    ev.extend(resolve(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::ReturnedToDeck { player: 1, card: KURIBOH, bottom: true })), "{ev:?}");
    assert_eq!(d.players[1].deck.first(), Some(&KURIBOH), "the bottom of the Deck");
    assert!(!d.players[1].graveyard.contains(&KURIBOH));
    assert_eq!(d.atk(M0(0)), 1700);
}

#[test]
fn amazoness_trainee_destroyed_itself_goes_to_the_gy() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, AMAZONESS_TRAINEE);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&AMAZONESS_TRAINEE));
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn amazoness_trainee_sends_a_monster_it_trades_with_under_the_deck_too() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, AMAZONESS_TRAINEE);
    up(&mut d, 1, 0, AMAZONESS_TRAINEE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].deck.first(), Some(&AMAZONESS_TRAINEE));
    assert_eq!(d.players[1].deck.first(), Some(&AMAZONESS_TRAINEE));
    assert!(d.players[0].graveyard.is_empty() && d.players[1].graveyard.is_empty());
}

#[test]
fn warrior_lady_of_the_wasteland_summons_an_earth_warrior_from_the_deck() {
    let mut d = duel_with(&[], &[CELTIC]);
    up(&mut d, 0, 0, WARRIOR_LADY_OF_THE_WASTELAND);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&WARRIOR_LADY_OF_THE_WASTELAND));
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpAttack));
    assert!(!d.players[0].deck.contains(&CELTIC));
}

#[test]
fn arcana_knight_joker_negates_a_monster_effect_by_discarding_a_monster() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, ARCANA_KNIGHT_JOKER);
    set_monster(&mut d, 1, 0, MAN_EATER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    // Man-Eater Bug flips and targets the Joker.
    play_until(&mut d, |d| d.prompt().player == 1 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(1, 0), vec![M0(0)]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, M0(0)));
    let celtic = hand_ref(&d, 0, CELTIC);
    act(&mut d, M0(0), vec![celtic]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ARCANA_KNIGHT_JOKER]);
    assert!(d.players[0].graveyard.contains(&CELTIC), "discarded");
}

#[test]
fn arcana_knight_joker_needs_a_monster_to_negate_a_monster_effect() {
    let mut d = duel(&[POT_OF_GREED]);
    up(&mut d, 0, 0, ARCANA_KNIGHT_JOKER);
    set_monster(&mut d, 1, 0, MAN_EATER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 1 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(1, 0), vec![M0(0)]);
    settle(&mut d);
    assert!(!has_activation(&d, M0(0)), "a Spell is the wrong type");
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&ARCANA_KNIGHT_JOKER));
}

// ------------------------------------------------------------------ spells

#[test]
fn black_pendant_gives_500_and_burns_500_when_it_goes_to_the_gy() {
    let mut d = duel(&[BLACK_PENDANT, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, BLACK_PENDANT, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1900);
    let at = st_ref(&d, 0, BLACK_PENDANT);
    activate(&mut d, MST, vec![at]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400);
    assert_eq!(d.players[1].lp, 8000 - 500);
}

#[test]
fn electro_whip_powers_up_a_thunder_monster_only() {
    let mut d = duel(&[ELECTRO_WHIP]);
    up(&mut d, 0, 0, THUNDER_KID);
    up(&mut d, 0, 1, CELTIC);
    let src = hand_ref(&d, 0, ELECTRO_WHIP);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "Thunder only");
    activate(&mut d, ELECTRO_WHIP, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1000, 900));
}

#[test]
fn follow_wind_powers_up_a_winged_beast_only() {
    let mut d = duel(&[FOLLOW_WIND]);
    up(&mut d, 0, 0, HARPIE_LADY);
    up(&mut d, 0, 1, CELTIC);
    let src = hand_ref(&d, 0, FOLLOW_WIND);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "Winged Beast only");
    activate(&mut d, FOLLOW_WIND, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1600, 1700));
}

#[test]
fn horn_of_the_unicorn_gives_700_and_goes_back_on_top_of_the_deck() {
    let mut d = duel(&[HORN_OF_THE_UNICORN, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, HORN_OF_THE_UNICORN, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2100, 1900));
    let at = st_ref(&d, 0, HORN_OF_THE_UNICORN);
    activate(&mut d, MST, vec![at]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400);
    assert_eq!(d.players[0].deck.last(), Some(&HORN_OF_THE_UNICORN), "on top of the Deck");
    assert!(!d.players[0].graveyard.contains(&HORN_OF_THE_UNICORN));
}

#[test]
fn horn_of_light_gives_800_def_and_returns_to_the_top_for_500() {
    let mut d = duel(&[HORN_OF_LIGHT, MST]);
    up(&mut d, 0, 0, CELTIC);
    equip_then_destroy(&mut d, HORN_OF_LIGHT);
    // Its optional effect: pay 500 to put it back on top.
    let take = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("Horn of Light offers its effect");
    d.apply(take).unwrap();
    resolve(&mut d);
    assert_eq!(d.def(M0(0)), 1200);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[0].deck.last(), Some(&HORN_OF_LIGHT));
}

#[test]
fn horn_of_light_raises_def_only() {
    let mut d = duel(&[HORN_OF_LIGHT]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, HORN_OF_LIGHT, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1400, 2000));
}

#[test]
fn rising_air_current_gives_wind_monsters_500_atk_and_takes_400_def() {
    let mut d = duel(&[RISING_AIR_CURRENT]);
    up(&mut d, 0, 0, HARPIE_LADY);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, HARPIE_LADY);
    activate(&mut d, RISING_AIR_CURRENT, vec![]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1800, 1000));
    assert_eq!((d.atk(M1(0)), d.def(M1(0))), (1800, 1000), "both players' WIND monsters");
    assert_eq!((d.atk(M0(1)), d.def(M0(1))), (1400, 1200));
}
