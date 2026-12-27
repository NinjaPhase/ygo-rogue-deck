//! The AI's general play with 2004.json: whose monster an equip goes to,
//! Tributes, starting positions, Field Spells and saving itself in battle.

use crate::common::*;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const SILVER_FANG: CardId = 90357090; // 1200/800
const CELTIC: CardId = 91152256; // 1400/1200
const LA_JINN: CardId = 97590747; // 1800/1000
const MYSTICAL_ELF: CardId = 15025844; // 800/2000
const BEWD: CardId = 89631139; // 3000/2500
const MECHANICALCHASER: CardId = 7359741; // 1850/800, Machine
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const CURSE_OF_DRAGON: CardId = 28279543; // 2000/1500, Level 5
const BREAKER: CardId = 71413901; // 1600/1000, worth a lot to the AI
const MAN_EATER_BUG: CardId = 54652250;
const BLAST_SPHERE: CardId = 26302522;
const SOGEN: CardId = 86318356;
const YAMI: CardId = 59197169;
const PARALYZING_POTION: CardId = 50152549;
const MASK_OF_THE_ACCURSED: CardId = 56948373;
const AXE_OF_DESPAIR: CardId = 40619825;
const THREATENING_ROAR: CardId = 36361633;
const RUSH_RECKLESSLY: CardId = 70046172;
const CASTLE_WALLS: CardId = 44209392;
const RETURN_FROM_DD: CardId = 27174286;
const LIMITER_REMOVAL: CardId = 23171610;
const REVERSE_TRAP: CardId = 77622396;
const SHRINK: CardId = 55713623;
const MASK_OF_WEAKNESS: CardId = 57882509;
const BIG_MARCH: CardId = 1689516;
const BOOK_OF_MOON: CardId = 14087893;
const PREMATURE_BURIAL: CardId = 70828912;
const MAGICIAN_OF_FAITH: CardId = 31560081;
const GEMINI_ELF: CardId = 69140098; // 1900/900

/// A monster in Attack Position.
fn fight(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

fn choose(d: &Duel) -> Action {
    RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap().choose(d, &d.legal_actions())
}

fn activates(a: &Action, id: CardId, d: &Duel) -> bool {
    matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(id))
}

#[test]
fn a_field_spell_does_not_replace_our_own() {
    let mut d = duel(&[SOGEN, YAMI]);
    let first = choose(&d);
    assert!(matches!(first, Action::Activate { .. }), "{first:?}");
    d.apply(first).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].field_zone.is_some());
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Activate { .. })), "it could");
    assert!(!matches!(choose(&d), Action::Activate { .. }));
}

#[test]
fn an_equip_that_harms_goes_to_their_monster() {
    for id in [PARALYZING_POTION, MASK_OF_THE_ACCURSED] {
        // Only ours to equip: it is kept.
        let mut d = duel(&[id]);
        fight(&mut d, 0, 0, BEWD);
        assert!(!activates(&choose(&d), id, &d));
        // Their strongest.
        fight(&mut d, 1, 0, SILVER_FANG);
        fight(&mut d, 1, 1, LA_JINN);
        let a = choose(&d);
        let Action::Activate { targets, .. } = &a else { panic!("{a:?}") };
        assert_eq!(targets[..], [CardRef::monster(1, 1)]);
        // One is enough on one monster.
        d.apply(a).unwrap();
        pass_windows(&mut d);
        d.players[0].hand = vec![id].into();
        d.players[1].monsters[0] = None;
        assert!(!activates(&choose(&d), id, &d));
    }
}

#[test]
fn paralyzing_potion_is_not_for_a_machine() {
    let mut d = duel(&[PARALYZING_POTION]);
    fight(&mut d, 1, 0, MECHANICALCHASER);
    assert!(!activates(&choose(&d), PARALYZING_POTION, &d));
    fight(&mut d, 1, 1, SILVER_FANG);
    let a = choose(&d);
    let Action::Activate { targets, .. } = &a else { panic!("{a:?}") };
    assert_eq!(targets[..], [CardRef::monster(1, 1)]);
}

#[test]
fn an_equip_that_helps_goes_to_our_monster() {
    let mut d = duel(&[AXE_OF_DESPAIR]);
    fight(&mut d, 1, 0, BEWD);
    assert!(!activates(&choose(&d), AXE_OF_DESPAIR, &d));
    fight(&mut d, 0, 0, SILVER_FANG);
    let a = choose(&d);
    let Action::Activate { targets, .. } = &a else { panic!("{a:?}") };
    assert_eq!(targets[..], [CardRef::monster(0, 0)]);
}

#[test]
fn no_monster_is_tributed_for_a_weaker_one() {
    let summons = |a: &Action| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. });
    let mut d = duel(&[CURSE_OF_DRAGON]);
    fight(&mut d, 0, 0, SUMMONED_SKULL);
    assert!(d.legal_actions().iter().any(summons));
    assert!(!summons(&choose(&d)));
    // Breaker is worth more to the AI than the Skull, but is the weaker one.
    fight(&mut d, 0, 1, BREAKER);
    assert_eq!(choose(&d), Action::NormalSummon { hand_idx: 0, tributes: vec![1] });
}

#[test]
fn a_flip_monster_is_set() {
    for id in [MAN_EATER_BUG, BLAST_SPHERE] {
        let mut d = duel(&[id]);
        assert!(matches!(choose(&d), Action::SetMonster { .. }));
        // Even if it could win a battle.
        place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpAttack);
        d.players[1].monsters[0].as_mut().unwrap().base_stats = Some([100, 100]);
        assert!(matches!(choose(&d), Action::SetMonster { .. }));
    }
}

#[test]
fn a_flip_monster_is_flip_summoned_only_for_its_effect() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    let flip = Action::FlipSummon { zone: 0 };
    assert!(d.legal_actions().contains(&flip));
    // It would have to destroy itself.
    assert_ne!(choose(&d), flip);
    fight(&mut d, 1, 0, BEWD);
    assert_eq!(choose(&d), flip);
}

/// How the AI plays `id` against `theirs`: whether in Attack Position.
fn attacks(id: CardId, theirs: &[(CardId, Position)]) -> bool {
    let mut d = duel(&[id]);
    for (z, &(m, pos)) in theirs.iter().enumerate() {
        place(&mut d, 1, z, m, pos);
    }
    match choose(&d) {
        Action::NormalSummon { .. } => true,
        Action::SetMonster { .. } => false,
        a => panic!("{a:?}"),
    }
}

#[test]
fn a_monster_starts_in_attack_position_if_it_beats_one_of_theirs() {
    use Position::*;
    assert!(attacks(CELTIC, &[(SILVER_FANG, FaceUpAttack)]));
    assert!(!attacks(SILVER_FANG, &[(CELTIC, FaceUpAttack)]));
    // One is enough, whatever else they have.
    assert!(attacks(CELTIC, &[(BEWD, FaceUpAttack), (SILVER_FANG, FaceUpAttack)]));
    // Against DEF, in Defense Position.
    assert!(attacks(CELTIC, &[(LA_JINN, FaceUpDefense)]));
    assert!(!attacks(LA_JINN, &[(MYSTICAL_ELF, FaceUpDefense)]));
}

#[test]
fn a_face_down_monster_is_taken_to_have_1400_def() {
    // Whatever it is: the AI can't see it.
    for theirs in [SILVER_FANG, MYSTICAL_ELF] {
        assert!(attacks(LA_JINN, &[(theirs, Position::FaceDownDefense)]));
        assert!(!attacks(CELTIC, &[(theirs, Position::FaceDownDefense)]));
    }
}

#[test]
fn against_an_empty_field_the_better_stat_decides() {
    assert!(attacks(SILVER_FANG, &[]));
    assert!(!attacks(MYSTICAL_ELF, &[]));
}

/// The opponent's turn 2 with their `attackers` attacking all they can:
/// whether player 0, with `lp` and `mine` on its field, uses its Set
/// `card`, and whether it is still in the Duel after.
fn defends(card: CardId, lp: i32, mine: &[(CardId, Position)], attackers: &[CardId]) -> (bool, bool) {
    let mut d = duel(&[]);
    for (z, &(id, pos)) in mine.iter().enumerate() {
        place(&mut d, 0, z, id, pos);
    }
    for (z, &id) in attackers.iter().enumerate() {
        fight(&mut d, 1, z, id);
    }
    set_trap(&mut d, 0, 0, card);
    d.players[0].lp = lp;
    let mut used = false;
    while !d.is_over() && d.turn < 3 {
        let legal = d.legal_actions();
        let a = if d.turn == 2 && d.prompt().player == 0 {
            let a = choose(&d);
            used |= activates(&a, card, &d);
            a
        } else if let Some(a) = legal.iter().find(|a| d.turn == 2 && matches!(a, Action::Attack { .. })) {
            a.clone()
        } else {
            [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap_or_else(|| legal[0].clone())
        };
        d.apply(a).unwrap();
    }
    (used, !d.is_over())
}

#[test]
fn threatening_roar_is_kept_for_the_attacks_that_would_win() {
    assert_eq!(defends(THREATENING_ROAR, 8000, &[], &[LA_JINN]), (false, true));
    // One attack that wins must be stopped before it is declared.
    assert_eq!(defends(THREATENING_ROAR, 1500, &[], &[LA_JINN]), (true, true));
    // Two that win together.
    assert_eq!(defends(THREATENING_ROAR, 3000, &[], &[LA_JINN, LA_JINN]), (true, true));
    // They can't beat our strongest, but win through the weaker one.
    assert_eq!(defends(THREATENING_ROAR, 500, &[(BEWD, Position::FaceUpAttack), (SILVER_FANG, Position::FaceUpAttack)], &[LA_JINN]), (true, true));
}

#[test]
fn rush_recklessly_and_castle_walls_save_us_in_battle() {
    use Position::*;
    // Our monster would be destroyed: 1400 + 700 beats 1800.
    assert_eq!(defends(RUSH_RECKLESSLY, 8000, &[(CELTIC, FaceUpAttack)], &[LA_JINN]), (true, true));
    // It is destroyed anyway, and we can take the damage.
    assert_eq!(defends(RUSH_RECKLESSLY, 8000, &[(CELTIC, FaceUpAttack)], &[BEWD]), (false, true));
    // We can't: 1600 damage becomes 900.
    assert_eq!(defends(RUSH_RECKLESSLY, 1000, &[(CELTIC, FaceUpAttack)], &[BEWD]), (true, true));
    // 1000 DEF + 500 stands up to 1200, not to 1800; and 2000 needs no help.
    assert_eq!(defends(CASTLE_WALLS, 8000, &[(LA_JINN, FaceUpDefense)], &[SILVER_FANG]), (true, true));
    assert_eq!(defends(CASTLE_WALLS, 8000, &[(LA_JINN, FaceUpDefense)], &[LA_JINN]), (false, true));
    assert_eq!(defends(CASTLE_WALLS, 8000, &[(MYSTICAL_ELF, FaceUpDefense)], &[LA_JINN]), (false, true));
}

/// The AI's own turn with its Set `card`, passing the opponent's windows:
/// whether it used it before a battle.
fn uses_outside_battle(d: &mut Duel, card: CardId) -> bool {
    while !d.is_over() && d.turn < 5 {
        let legal = d.legal_actions();
        let a = if d.prompt().player == 0 { choose(d) } else { [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap_or_else(|| legal[0].clone()) };
        if activates(&a, card, d) && d.phase != Phase::Battle {
            return true;
        }
        d.apply(a).unwrap();
    }
    false
}

#[test]
fn stats_for_the_turn_are_not_changed_outside_a_battle() {
    for id in [LIMITER_REMOVAL, REVERSE_TRAP, SHRINK, BIG_MARCH] {
        let mut d = duel(&[]);
        fight(&mut d, 0, 0, MECHANICALCHASER);
        fight(&mut d, 0, 1, SILVER_FANG);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        set_trap(&mut d, 0, 0, id);
        assert!(!uses_outside_battle(&mut d, id), "{id}");
    }
}

#[test]
fn stats_for_the_turn_are_changed_to_win_a_battle() {
    use Position::*;
    // 1800 - 700 loses to 1400; 3000 - 700 beats it all the same.
    assert_eq!(defends(MASK_OF_WEAKNESS, 8000, &[(CELTIC, FaceUpAttack)], &[LA_JINN]), (true, true));
    assert_eq!(defends(MASK_OF_WEAKNESS, 8000, &[(CELTIC, FaceUpAttack)], &[BEWD]), (false, true));
    assert_eq!(defends(SHRINK, 8000, &[(GEMINI_ELF, FaceUpAttack)], &[BEWD]), (true, true));
    // The Machines it doubles are destroyed: only for the Duel.
    assert_eq!(defends(LIMITER_REMOVAL, 8000, &[(MECHANICALCHASER, FaceUpAttack)], &[GEMINI_ELF]), (false, true));
    assert_eq!(defends(LIMITER_REMOVAL, 1000, &[(MECHANICALCHASER, FaceUpAttack)], &[BEWD]), (true, true));
}

#[test]
fn return_from_the_different_dimension_is_for_damage() {
    let with = |banished: &[CardId], theirs: Option<CardId>| {
        let mut d = third_turn(&[]);
        d.players[0].banished = banished.to_vec().into();
        if let Some(m) = theirs {
            fight(&mut d, 1, 0, m);
        }
        set_trap(&mut d, 0, 0, RETURN_FROM_DD);
        assert_eq!(d.phase, Phase::Main1);
        activates(&choose(&d), RETURN_FROM_DD, &d)
    };
    // Half our LP for nothing.
    assert!(!with(&[], None));
    // 1200 damage isn't worth 4000 LP; 4900 is.
    assert!(!with(&[SILVER_FANG], None));
    assert!(with(&[BEWD, GEMINI_ELF], None));
    assert!(!with(&[GEMINI_ELF, LA_JINN], Some(BEWD)));
}

#[test]
fn return_from_the_different_dimension_is_not_used_in_their_turn() {
    let mut d = duel(&[]);
    d.players[0].banished = vec![SILVER_FANG].into();
    set_trap(&mut d, 0, 0, RETURN_FROM_DD);
    assert!(!uses_outside_battle(&mut d, RETURN_FROM_DD));
}

#[test]
fn book_of_moon_stops_a_lethal_attack() {
    // A weak attacker is no threat, until it is about to win.
    assert_eq!(defends(BOOK_OF_MOON, 8000, &[], &[SILVER_FANG]), (false, true));
    assert_eq!(defends(BOOK_OF_MOON, 300, &[], &[SILVER_FANG]), (true, true));
}

#[test]
fn a_flip_monster_is_not_the_one_to_revive_face_up() {
    let mut d = duel(&[PREMATURE_BURIAL]);
    d.players[0].graveyard = vec![MAGICIAN_OF_FAITH, BEWD].into();
    let a = choose(&d);
    let Action::Activate { targets, .. } = &a else { panic!("{a:?}") };
    assert_eq!(d.card_at(targets[0]), Some(BEWD));
}

#[test]
fn a_weak_monster_does_not_attack_a_face_down_one() {
    let attacks = |id: CardId| {
        let mut d = third_turn(&[]);
        fight(&mut d, 0, 0, id);
        place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceDownDefense);
        to_phase(&mut d, Phase::Battle);
        matches!(choose(&d), Action::Attack { .. })
    };
    assert!(!attacks(SILVER_FANG));
    assert!(attacks(LA_JINN));
}
