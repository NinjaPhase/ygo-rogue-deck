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
