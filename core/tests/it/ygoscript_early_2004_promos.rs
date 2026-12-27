//! Series 3's last promos and decks before May 2004 (OCG): Structure Deck:
//! Kaiba Volume 2's Shrink, Premium Pack 6, the Expert 3 promos and Game
//! Guide card, Limited Edition 6 and V Jump June 2004. New here: an original
//! ATK halved for the turn (Shrink), and no direct attacks by a rule
//! (Marshmallon Glasses).
use crate::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

const SHRINK: CardId = 55713623;
const MARSHMALLON: CardId = 31305911; // fairy light l3 300/500
const MARSHMALLON_GLASSES: CardId = 66865880;
const SHIELD_CRUSH: CardId = 30683373;
const GEMINI_IMPS: CardId = 67688478; // fiend dark l4 1000/1000
const RETURN_ZOMBIE: CardId = 3072077; // zombie dark l4 1000/1600
const LEGACY_OF_YATA_GARASU: CardId = 30461781;
const EMES_THE_INFINITY: CardId = 43580269; // machine light l7 2500/2000
const D_D_ASSAILANT: CardId = 70074904; // warrior earth l4 1700/1600
const TWINHEADED_BEAST: CardId = 82035781; // beast fire l6 1700/1900
const SOUL_ROPE: CardId = 37383714;
const GREEN_GADGET: CardId = 41172955; // machine earth l4 1400/600
const RED_GADGET: CardId = 86445415; // machine earth l4 1300/1500
const YELLOW_GADGET: CardId = 13839120; // machine earth l4 1200/1200
const THE_TRICKY: CardId = 14778250; // spellcaster wind l5 2000/1200
const TRICKY_SPELL_4: CardId = 75622824;
const TRICKY_TOKEN: CardId = 75622825;
const STRONGHOLD_THE_MOVING_FORTRESS: CardId = 13955608;
const DELINQUENT_DUO: CardId = 44763025; // the opponent discards
const YATA_GARASU: CardId = 3078576; // a Spirit
const INABA_WHITE_RABBIT: CardId = 77084837; // attacks only directly
const FISSURE: CardId = 66788016;
const VAMPIRE_LADY: CardId = 26495087; // zombie dark l4 1550/1550

/// Answers whatever the duel asks until it is idle again: the first pick,
/// yes, the first declaration, face-up Attack Position.
fn settle(d: &mut Duel) {
    for _ in 0..50 {
        match d.prompt().kind {
            PromptKind::ChoosePosition { .. } => {
                d.apply(Action::ChoosePosition { defense: false }).unwrap();
            }
            PromptKind::Declare { .. } => {
                d.apply(Action::Declare { index: 0 }).unwrap();
            }
            PromptKind::Idle => return,
            _ => {
                run(d);
                if !matches!(d.prompt().kind, PromptKind::ChoosePosition { .. } | PromptKind::Declare { .. }) {
                    return;
                }
            }
        }
    }
}

fn use_set(d: &mut Duel, z: usize) {
    let source = st(0, z);
    let targets = options_at(d, source).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

#[test]
fn shrink_halves_the_original_atk_for_the_turn() {
    let mut d = duel(&[SHRINK, SHRINK]);
    atk_pos(&mut d, 1, 0, VAMPIRE_LADY);
    activate(&mut d, SHRINK, vec![m(1, 0)]);
    run(&mut d);
    assert_eq!(atk(&d, 1, 0), 775);
    // Again: half the halved, rounded up.
    activate(&mut d, SHRINK, vec![m(1, 0)]);
    run(&mut d);
    assert_eq!(atk(&d, 1, 0), 388);
    assert_eq!(d.def(m(1, 0)), 1550, "DEF untouched");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 1, 0), 1550, "till the end of the turn");
}

#[test]
fn shrink_needs_a_face_up_monster() {
    let mut d = duel(&[SHRINK]);
    place(&mut d, 1, 0, VAMPIRE_LADY, Position::FaceDownDefense);
    assert!(options_at(&d, hand_ref(&d, 0, SHRINK)).is_empty());
}

#[test]
fn marshmallon_survives_and_burns_when_attacked_face_down() {
    let mut d = theirs(&[], &[]);
    place(&mut d, 0, 0, MARSHMALLON, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [MARSHMALLON], "not destroyed by battle");
    assert_eq!(lp(&d), [8000, 7000]);
    // Face-up already: no damage.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [MARSHMALLON]);
    assert_eq!(lp(&d), [8000, 7000]);
}

#[test]
fn marshmallon_in_attack_position_is_not_destroyed() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, MARSHMALLON);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [MARSHMALLON]);
    assert_eq!(lp(&d), [5800, 8000]);
}

#[test]
fn marshmallon_glasses_draw_every_attack() {
    let mut d = theirs(&[], &[]);
    place(&mut d, 0, 0, MARSHMALLON, Position::FaceUpDefense);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 0, 0, MARSHMALLON_GLASSES);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    atk_pos(&mut d, 1, 1, INABA_WHITE_RABBIT);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), [AttackTarget::Monster(0)]);
    assert_eq!(attack_options(&d, 1), [AttackTarget::Monster(0)], "no direct attack, even for Inaba White Rabbit");
    // A face-down "Marshmallon" holds nothing.
    let mut e = d.clone();
    e.players[0].monsters[0].as_mut().unwrap().position = Position::FaceDownDefense;
    assert_eq!(attack_options(&e, 0).len(), 2);
    assert_eq!(attack_options(&e, 1), [AttackTarget::Direct]);
    // Without the Glasses.
    d.players[0].spell_traps[0] = None;
    assert_eq!(attack_options(&d, 0).len(), 2);
}

#[test]
fn shield_crush_destroys_a_defense_position_monster() {
    let mut d = duel(&[SHIELD_CRUSH]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 1, BATTLE_OX);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpDefense);
    let opts = options_at(&d, hand_ref(&d, 0, SHIELD_CRUSH));
    assert_eq!(opts.len(), 2);
    assert!(opts.contains(&vec![m(0, 0)]) && opts.contains(&vec![m(1, 0)]));
    activate(&mut d, SHIELD_CRUSH, vec![m(1, 0)]);
    run(&mut d);
    assert_eq!(monsters(&d, 1), [BATTLE_OX]);
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn gemini_imps_negates_a_discard_and_draws() {
    let mut d = theirs(&[GEMINI_IMPS, SILVER_FANG], &[DELINQUENT_DUO]);
    start(&mut d, CardRef::hand(1, 0), any);
    let imps = hand_ref(&d, 0, GEMINI_IMPS);
    assert!(respond(&mut d, imps, any));
    run(&mut d);
    assert!(in_grave(&d, 0, GEMINI_IMPS) && in_grave(&d, 1, DELINQUENT_DUO));
    assert_eq!(d.players[0].hand.len(), 2, "Silver Fang and the card drawn");
    assert_eq!(lp(&d)[1], 7000, "the cost was paid");
    // Pot of Greed makes no one discard.
    let mut d = theirs(&[GEMINI_IMPS], &[POT_OF_GREED]);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(!respond(&mut d, CardRef::hand(0, 0), any));
}

#[test]
fn return_zombie_comes_back_to_an_empty_hand() {
    for keep in [false, true] {
        let mut d = theirs(&[], &[]);
        d.players[0].graveyard = vec![RETURN_ZOMBIE].into();
        to_phase(&mut d, Phase::End);
        while d.phase != Phase::Draw || d.turn != 3 {
            run(&mut d);
            d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
        }
        if !keep {
            d.players[0].hand.clear();
        }
        d.apply(Action::NextPhase).unwrap();
        settle(&mut d);
        assert_eq!(d.players[0].hand.contains(&RETURN_ZOMBIE), !keep);
        assert_eq!(lp(&d)[0], if keep { 8000 } else { 7500 });
    }
}

#[test]
fn legacy_of_yata_garasu_draws_two_only_against_a_spirit() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, LEGACY_OF_YATA_GARASU);
    use_set(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, LEGACY_OF_YATA_GARASU);
    atk_pos(&mut d, 1, 0, YATA_GARASU);
    use_set(&mut d, 0);
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }));
    d.apply(Action::Declare { index: 1 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn emes_the_infinity_grows_with_each_kill() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, EMES_THE_INFINITY);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert_eq!(atk(&d, 0, 0), 3200);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 3200, "for as long as it stays");
}

#[test]
fn d_d_assailant_takes_its_killer_with_it() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, D_D_ASSAILANT);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    assert!(d.players[0].banished.iter().any(|&c| c == D_D_ASSAILANT));
    assert!(d.players[1].banished.iter().any(|&c| c == SUMMONED_SKULL));
    // It wins: nothing.
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, D_D_ASSAILANT);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [D_D_ASSAILANT]);
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn twinheaded_beast_attacks_twice() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, TWINHEADED_BEAST);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(!attack_options(&d, 0).is_empty());
    fight(&mut d, 0, 1);
    assert!(monsters(&d, 1).is_empty());
    assert!(attack_options(&d, 0).is_empty(), "twice only");
}

#[test]
fn soul_rope_answers_a_monster_destroyed_by_an_effect() {
    let mut d = theirs(&[], &[FISSURE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, SOUL_ROPE);
    d.players[0].deck = vec![GEMINI_IMPS, SUMMONED_SKULL].into();
    start(&mut d, CardRef::hand(1, 0), any);
    // Fissure's pick: the only face-up monster.
    d.apply(Action::Pick { card: m(0, 0) }).unwrap();
    assert!(respond(&mut d, st(0, 0), any));
    settle(&mut d);
    assert_eq!(monsters(&d, 0), [GEMINI_IMPS], "the Level 4 monster");
    assert_eq!(lp(&d)[0], 7000);
}

#[test]
fn soul_rope_ignores_a_monster_destroyed_by_battle() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, SOUL_ROPE);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    attack(&mut d, 0, AttackTarget::Monster(0));
    for _ in 0..30 {
        assert!(options_at(&d, st(0, 0)).is_empty(), "{:?}", d.prompt());
        if !d.legal_actions().contains(&Action::Pass) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn the_gadgets_fetch_each_other() {
    for (gadget, next) in [(GREEN_GADGET, RED_GADGET), (RED_GADGET, YELLOW_GADGET), (YELLOW_GADGET, GREEN_GADGET)] {
        let mut d = duel(&[gadget]);
        d.players[0].deck = vec![SILVER_FANG, next].into();
        summon(&mut d, vec![]);
        settle(&mut d);
        assert_eq!(d.players[0].hand.to_vec(), vec![next]);
    }
}

#[test]
fn the_tricky_summons_itself_by_a_discard() {
    let d = duel(&[THE_TRICKY]);
    assert!(options_at(&d, hand_ref(&d, 0, THE_TRICKY)).is_empty(), "nothing to discard");
    let mut d = duel(&[THE_TRICKY, SILVER_FANG]);
    let source = hand_ref(&d, 0, THE_TRICKY);
    // The card to discard is chosen with the procedure.
    assert_eq!(options_at(&d, source), [vec![hand_ref(&d, 0, SILVER_FANG)]]);
    start(&mut d, source, any);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), [THE_TRICKY]);
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn tricky_spell_4_makes_a_token_for_each_opposing_monster() {
    let mut d = duel(&[TRICKY_SPELL_4]);
    atk_pos(&mut d, 0, 0, THE_TRICKY);
    assert!(options_at(&d, hand_ref(&d, 0, TRICKY_SPELL_4)).is_empty(), "the opponent has no monster");
    for z in 0..3 {
        place(&mut d, 1, z, SILVER_FANG, Position::FaceDownDefense);
    }
    activate(&mut d, TRICKY_SPELL_4, vec![]);
    settle(&mut d);
    assert!(in_grave(&d, 0, THE_TRICKY));
    let tokens: Vec<_> = d.players[0].monsters.iter().flatten().filter(|m| m.card == TRICKY_TOKEN).collect();
    assert_eq!(tokens.len(), 3);
    assert!(tokens.iter().all(|t| t.position == Position::FaceUpDefense));
    // They can't attack, even in Attack Position.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let z = zone_of(&d, 0, TRICKY_TOKEN);
    d.players[0].monsters[z].as_mut().unwrap().position = Position::FaceUpAttack;
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).is_empty());
}

#[test]
fn tricky_spell_4_needs_room_for_every_token() {
    let mut d = duel(&[TRICKY_SPELL_4]);
    atk_pos(&mut d, 0, 0, THE_TRICKY);
    for z in 1..5 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert!(!options_at(&d, hand_ref(&d, 0, TRICKY_SPELL_4)).is_empty(), "The Tricky's zone is free once it goes");
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    assert!(options_at(&d, hand_ref(&d, 0, TRICKY_SPELL_4)).is_empty());
}

#[test]
fn stronghold_the_moving_fortress_powers_up_with_the_gadgets() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, STRONGHOLD_THE_MOVING_FORTRESS);
    use_set(&mut d, 0);
    run(&mut d);
    let z = zone_of(&d, 0, STRONGHOLD_THE_MOVING_FORTRESS);
    let f = d.players[0].monsters[z].as_ref().unwrap();
    assert_eq!(f.position, Position::FaceUpDefense);
    assert!(f.trap_monster.is_some_and(|t| t.effect && t.level == 4));
    assert_eq!((atk(&d, 0, z), d.def(m(0, z))), (0, 2000));
    let free: Vec<usize> = (0..5).filter(|&i| d.players[0].monsters[i].is_none()).collect();
    atk_pos(&mut d, 0, free[0], GREEN_GADGET);
    atk_pos(&mut d, 0, free[1], RED_GADGET);
    assert_eq!(atk(&d, 0, z), 0);
    atk_pos(&mut d, 0, free[2], YELLOW_GADGET);
    assert_eq!(atk(&d, 0, z), 3000);
    // The opponent's Gadgets don't count.
    d.players[0].monsters[free[2]] = None;
    atk_pos(&mut d, 1, 0, YELLOW_GADGET);
    assert_eq!(atk(&d, 0, z), 0);
}
