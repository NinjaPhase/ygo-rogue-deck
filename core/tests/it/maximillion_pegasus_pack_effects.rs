//! Effects of the cards in Maximillion Pegasus's booster
//! (`assets/data/cards/packs/MAXIMILLION-PEGASUS.json`) that no other test
//! file covers, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139; // LIGHT Dragon, 3000/2500
const KURIBOH: CardId = 40640057; // DARK Fiend, 300/200
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend, 2500/1200
const DRAGON_CAPTURE_JAR: CardId = 50045299;
const POLYMERIZATION: CardId = 24094653;
const TOON_WORLD: CardId = 15259703;
const TOON_MERMAID: CardId = 65458948;
const MST: CardId = 5318639;
const POT_OF_GREED: CardId = 55144522;

// The booster cards.
const DRAGON_PIPER: CardId = 55763552;
const SHINE_PALACE: CardId = 82878489;
const TOON_TABLE_OF_CONTENTS: CardId = 89997728;
const DREAM_CLOWN: CardId = 13215230;
const BICKURIBOX: CardId = 25655502;
const BLUE_EYES_TOON_DRAGON: CardId = 53183600;
const MANGA_RYU_RAN: CardId = 38369349;
const MALEVOLENT_CATASTROPHE: CardId = 1224927;
const CRASS_CLOWN: CardId = 93889755;

// ------------------------------------------------------------------ monsters

#[test]
fn dragon_piper_destroys_dragon_capture_jars_then_attacks_all_dragons() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, DRAGON_PIPER);
    up_def(&mut d, 1, 0, BEWD);
    face_up(&mut d, 1, 0, DRAGON_CAPTURE_JAR);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty(), "Jar destroyed");
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn dragon_piper_changes_nothing_without_a_jar() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, DRAGON_PIPER);
    up_def(&mut d, 1, 0, BEWD);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn dream_clown_destroys_a_monster_when_changed_to_defense_position() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, DREAM_CLOWN);
    up(&mut d, 1, 0, BEWD);
    d.turn = 3;
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(grave(&d, 1).contains(&BEWD));
}

#[test]
fn dream_clown_does_nothing_when_changed_to_attack_position() {
    let mut d = duel(&[]);
    up_def(&mut d, 0, 0, DREAM_CLOWN);
    up(&mut d, 1, 0, BEWD);
    d.turn = 3;
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn bickuribox_is_fused_from_crass_clown_and_dream_clown() {
    let mut d = duel(&[POLYMERIZATION, CRASS_CLOWN, DREAM_CLOWN]);
    d.players[0].extra = vec![BICKURIBOX];
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    assert!(d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: fusion.clone() }));
    activate_at(&mut d, CardRef::hand(0, 0), fusion);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BICKURIBOX]);
}

#[test]
fn bickuribox_needs_both_materials() {
    let mut d = duel(&[POLYMERIZATION, CRASS_CLOWN, CELTIC]);
    d.players[0].extra = vec![BICKURIBOX];
    let src = hand_ref(&d, 0, POLYMERIZATION);
    assert!(!has_activation(&d, src));
}

fn toon_dragon_from_hand(id: CardId) -> Duel {
    let mut d = duel(&[id]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, KURIBOH);
    d
}

#[test]
fn blue_eyes_toon_dragon_is_special_summoned_by_tributing_two_with_toon_world() {
    let mut d = toon_dragon_from_hand(BLUE_EYES_TOON_DRAGON);
    let src = CardRef::hand(0, 0);
    let opts = options(&d, src);
    assert!(!opts.is_empty(), "two monsters and Toon World");
    activate_at(&mut d, src, opts[0].clone());
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BLUE_EYES_TOON_DRAGON]);
    assert!(grave(&d, 0).contains(&CELTIC) && grave(&d, 0).contains(&KURIBOH));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

#[test]
fn blue_eyes_toon_dragon_needs_toon_world_and_two_monsters() {
    let mut d = duel(&[BLUE_EYES_TOON_DRAGON]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, KURIBOH);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "no Toon World");
    let mut d = duel(&[BLUE_EYES_TOON_DRAGON]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, CELTIC);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "one monster");
}

#[test]
fn blue_eyes_toon_dragon_attacks_directly_for_500_lp_and_dies_with_toon_world() {
    let mut d = duel(&[MST]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, BLUE_EYES_TOON_DRAGON);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 500);
    assert_eq!(d.players[1].lp, 8000 - 3000);
}

#[test]
fn blue_eyes_toon_dragon_is_destroyed_with_toon_world() {
    let mut d = duel(&[MST]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, BLUE_EYES_TOON_DRAGON);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(grave(&d, 0).contains(&BLUE_EYES_TOON_DRAGON));
}

#[test]
fn manga_ryu_ran_is_summoned_with_toon_world_and_must_attack_a_toon() {
    let mut d = toon_dragon_from_hand(MANGA_RYU_RAN);
    let src = CardRef::hand(0, 0);
    let opts = options(&d, src);
    assert!(!opts.is_empty());
    activate_at(&mut d, src, opts[0].clone());
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![MANGA_RYU_RAN]);

    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, MANGA_RYU_RAN);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, TOON_MERMAID);
    to_battle(&mut d);
    assert_eq!(
        d.legal_actions().into_iter().filter(|a| matches!(a, Action::Attack { .. })).collect::<Vec<_>>(),
        vec![Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }]
    );
}

// ------------------------------------------------------------------ spells

#[test]
fn shine_palace_powers_up_a_light_monster_only() {
    let mut d = duel(&[SHINE_PALACE]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, SUMMONED_SKULL);
    let src = hand_ref(&d, 0, SHINE_PALACE);
    assert_eq!(options(&d, src), vec![vec![M0(0)]], "LIGHT only");
    activate(&mut d, SHINE_PALACE, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (3700, 2500));
}

#[test]
fn toon_table_of_contents_adds_a_toon_card_including_manga_ryu_ran() {
    let mut d = duel(&[TOON_TABLE_OF_CONTENTS]);
    d.players[0].deck = vec![CELTIC, MANGA_RYU_RAN, KURIBOH];
    let src = hand_ref(&d, 0, TOON_TABLE_OF_CONTENTS);
    assert!(has_activation(&d, src));
    activate(&mut d, TOON_TABLE_OF_CONTENTS, vec![]);
    settle(&mut d);
    resolve(&mut d);
    assert_eq!(hand(&d, 0), vec![MANGA_RYU_RAN]);
}

#[test]
fn toon_table_of_contents_needs_a_toon_card_in_the_deck() {
    let mut d = duel(&[TOON_TABLE_OF_CONTENTS]);
    d.players[0].deck = vec![CELTIC, KURIBOH];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

// ------------------------------------------------------------------ traps

#[test]
fn malevolent_catastrophe_destroys_every_spell_and_trap_when_a_monster_attacks() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, MALEVOLENT_CATASTROPHE);
    set_card(&mut d, 0, 1, POT_OF_GREED);
    face_up(&mut d, 1, 0, TOON_WORLD);
    up(&mut d, 1, 0, BEWD);
    d.turn = 4;
    d.players[0].monsters[0] = None;
    d.turn_player = 1;
    d.phase = Phase::Main1;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    resolve(&mut d);
    assert!(spell_traps(&d, 0).is_empty() && spell_traps(&d, 1).is_empty());
}
