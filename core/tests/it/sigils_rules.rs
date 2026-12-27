//! Sigils that are lasting rules: Tributes, protection, control, negation
//! (`core/scripts/rogue/*/rules.ygo`, `negates.ygo`), and the "Agent" ones.

use crate::common::*;
use duel_core::state::FieldCard;
use duel_core::*;

const BEWD: CardId = 89631139; // Level 8, 3000/2500, Normal
const SUMMONED_SKULL: CardId = 70781052; // Level 6, 2500/1200, Normal
const OBELISK: CardId = 10000000; // 3 Tributes
const SILVER_FANG: CardId = 90357090; // Level 3, 1200/800, Normal, EARTH
const MYSTICAL_ELF: CardId = 15025844; // Level 4, 800/2000, Normal
const SANGAN: CardId = 26202165; // Level 3, 1000/600, Effect
const BATTLE_OX: CardId = 5053103; // 1700/1000, Normal
const HARPIE_1: CardId = 91932350; // its name is another card's
const SANCTUARY: CardId = 56433456;
const MERCURY: CardId = 38730226; // Level 4, 0/1700
const VENUS: CardId = 64734921; // Level 3, 1600/0
const MARS: CardId = 91123920; // Level 3
const SATURN: CardId = 91345518; // Level 6
const RAIGEKI: CardId = 12580477;
const FISSURE: CardId = 66788016;
const SWORDS: CardId = 72302403;
const CHANGE_OF_HEART: CardId = 4031928;
const AXE: CardId = 40619825; // +1000 ATK
const MST: CardId = 5318639;
const POT: CardId = 55144522;
const JAR: CardId = 83968380; // a Trap: draw 1
const TRAP_HOLE: CardId = 4206964;
const DNA_SURGERY: CardId = 74701381;
const LEVEL_LIMIT_B: CardId = 3136426;
const GRAVITY_BIND: CardId = 85742772;
const SKILL_DRAIN: CardId = 82732705;
const MOUNTAIN: CardId = 50913601;
const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const SET: Position = Position::FaceDownDefense;

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// Player 1's Main Phase 1, player 0 with `mine` and these monsters.
fn their_turn(mine: &[&str], monsters: &[(CardId, Position)]) -> Duel {
    let mut d = duel_with(mine, &[], &[]);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand.clear();
    for (z, &(id, pos)) in monsters.iter().enumerate() {
        place(&mut d, 0, z, id, pos);
    }
    d
}

fn sanctuary(d: &mut Duel, p: PlayerId) {
    d.players[p].field_zone = Some(FieldCard::new(SANCTUARY, ATT, 0));
}

fn equip(d: &mut Duel, p: PlayerId, z: usize, id: CardId, host: CardRef) {
    let mut e = FieldCard::new(id, ATT, 0);
    e.equipped_to = d.tracked(host);
    if id == AXE {
        e.script_equip = [1000, 0];
    }
    d.players[p].spell_traps[z] = Some(e);
}

/// How many Tributes each way to Normal Summon it takes.
fn ways(d: &Duel, id: CardId) -> Vec<usize> {
    let mut out: Vec<usize> = d
        .legal_actions()
        .iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if d.players[0].hand[*hand_idx] == id => Some(tributes.len()),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn summon(d: &mut Duel, id: CardId) {
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if d.players[0].hand[*hand_idx] == id)).expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// What each pick offers, sorted, taking the first of `want` it has; every
/// question answered `yes`.
fn finish(d: &mut Duel, want: &[CardId], yes: bool) -> Vec<Vec<CardId>> {
    let mut offered = Vec::new();
    loop {
        let legal = d.legal_actions();
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let cards: Vec<(CardRef, CardId)> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some((*card, d.card_at(*card)?)) } else { None }).collect();
                let mut ids: Vec<CardId> = cards.iter().map(|c| c.1).collect();
                ids.sort_unstable();
                ids.dedup();
                offered.push(ids);
                match cards.iter().find(|c| want.contains(&c.1)) {
                    Some(c) => Action::Pick { card: c.0 },
                    None if legal.contains(&Action::Pass) => Action::Pass,
                    None => Action::Pick { card: cards[0].0 },
                }
            }
            PromptKind::ChooseTargets { .. } if !yes && legal.contains(&Action::Pass) => Action::Pass,
            PromptKind::ChooseTargets { .. } => {
                let wanted = |a: &&Action| matches!(a, Action::Activate { targets, .. } if targets.iter().any(|&t| d.card_at(t).is_some_and(|c| want.contains(&c))));
                legal.iter().find(wanted).unwrap_or(&legal[0]).clone()
            }
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes },
            _ => return offered,
        };
        d.apply(a).unwrap();
    }
}

fn can_attack_with(d: &mut Duel, z: usize) -> bool {
    to_phase(d, Phase::Battle);
    !attack_options(d, z).is_empty()
}

// ------------------------------------------------------------- Tributes

#[test]
fn tribute_free_takes_one_tribute_off_level_7_and_higher() {
    for (sigils, blue_eyes, skull, obelisk) in [
        (&[][..], 2, 1, 3),
        (&["tribute_free"][..], 1, 1, 2),
        (&["titans_covenant"][..], 1, 1, 2),
        // Each copy takes 1 off, but the Gods stay at 2 (Upstream: the
        // procedure is changed once).
        (&["tribute_free", "tribute_free"][..], 0, 1, 2),
    ] {
        let mut d = duel_with(sigils, &[], &[BEWD, SUMMONED_SKULL, OBELISK]);
        for z in 0..3 {
            place(&mut d, 0, z, SILVER_FANG, ATT);
        }
        assert_eq!(ways(&d, BEWD), [blue_eyes], "{sigils:?}");
        assert_eq!(ways(&d, SUMMONED_SKULL), [skull], "{sigils:?}");
        assert_eq!(ways(&d, OBELISK), [obelisk], "{sigils:?}");
        let sets = d.legal_actions().into_iter().filter(|a| matches!(a, Action::SetMonster { hand_idx: 0, tributes } if tributes.len() == blue_eyes)).count();
        assert!(sets > 0);
    }
    // Not the opponent's sigil.
    let mut d = duel_with(&[], &["tribute_free"], &[BEWD]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    assert!(ways(&d, BEWD).is_empty());
}

#[test]
fn titans_covenant_raises_level_5_and_higher() {
    let mut d = duel_with(&["titans_covenant"], &[], &[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 0, 1, MYSTICAL_ELF, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1)), ((3700, 1200), (800, 2000)));
}

// --------------------------------------------------------------- stats

#[test]
fn sword_and_shield_switches_every_monster_once() {
    for sigils in [&["sword_and_shield"][..], &["sword_and_shield", "sword_and_shield"][..]] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, MYSTICAL_ELF, ATT);
        place(&mut d, 1, 0, BATTLE_OX, ATT);
        assert_eq!((stats(&d, 0, 0), stats(&d, 1, 0)), ((2000, 800), (1000, 1700)));
        // Only the original ATK: the Axe's 1000 stay in ATK.
        equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
        assert_eq!(stats(&d, 0, 0), (3000, 800));
    }
}

// ----------------------------------------------------------- protection

#[test]
fn tenacity_saves_low_normal_monsters_from_any_effect() {
    let mut d = duel_with(&["tenacity_of_the_weak"], &[], &[53129443]); // Dark Hole
    for (z, id) in [SILVER_FANG, MYSTICAL_ELF, SANGAN].into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    place(&mut d, 0, 3, SILVER_FANG, SET);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    activate(&mut d, 53129443, vec![]);
    finish(&mut d, &[], false);
    // Upstream: a face-down one isn't protected.
    assert_eq!(monsters(&d, 0), [SILVER_FANG]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn normal_barrier_stops_the_opponents_spells_only() {
    let mut d = duel_with(&[], &["normal_barrier"], &[RAIGEKI]);
    place(&mut d, 1, 0, BEWD, ATT);
    place(&mut d, 1, 1, SANGAN, ATT);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 1), [BEWD]);
    // Its player's own Spells still work on it.
    let mut d = duel_with(&["normal_barrier"], &[], &[]);
    place(&mut d, 0, 0, BEWD, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    assert_eq!(atk(&d, 0, 0), 4000);
}

#[test]
fn ultimate_armory_needs_three_equip_spells() {
    for n in [2, 3] {
        let mut d = duel_with(&[], &["ultimate_armory"], &[RAIGEKI]);
        place(&mut d, 1, 0, SANGAN, ATT);
        for z in 0..n {
            equip(&mut d, 1, z, AXE, CardRef::monster(1, 0));
        }
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 1).len(), usize::from(n == 3), "{n}");
    }
}

#[test]
fn invincible_monsters_are_not_targeted_or_destroyed_by_spells_and_traps() {
    let mut d = duel_with(&[], &["invincible"], &[RAIGEKI, CHANGE_OF_HEART, FISSURE]);
    place(&mut d, 1, 0, SANGAN, ATT);
    // Upstream: face-down monsters too.
    place(&mut d, 1, 1, BATTLE_OX, SET);
    assert!(options_at(&d, hand_ref(&d, 0, CHANGE_OF_HEART)).is_empty());
    activate(&mut d, FISSURE, vec![]);
    finish(&mut d, &[], false);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 1), [SANGAN, BATTLE_OX]);
    // Not from monsters' effects.
    let bug = 54652250; // Man-Eater Bug
    place(&mut d, 0, 0, bug, SET);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    finish(&mut d, &[SANGAN], true);
    assert_eq!(monsters(&d, 1), [BATTLE_OX]);
}

#[test]
fn loyalty_keeps_your_own_monsters_face_down_ones_too() {
    let mut d = duel_with(&[], &["loyalty"], &[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, SANGAN, ATT);
    place(&mut d, 1, 1, SANGAN, SET);
    assert!(options_at(&d, hand_ref(&d, 0, CHANGE_OF_HEART)).is_empty());
    // Upstream: a monster they took still goes back.
    let mut d = duel_with(&["loyalty"], &[], &[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, SANGAN, ATT);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 0), [SANGAN]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!((monsters(&d, 0), monsters(&d, 1)), (vec![], vec![SANGAN]));
}

// -------------------------------------------------------------- attacks

fn targets(mine: &[&str], monsters: &[(CardId, Position)]) -> Vec<AttackTarget> {
    let mut d = their_turn(mine, monsters);
    place(&mut d, 1, 0, BEWD, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_options(&d, 0)
}

#[test]
fn the_weakest_or_strongest_monster_cannot_be_attacked() {
    use AttackTarget::Monster;
    let three = [(BATTLE_OX, ATT), (SILVER_FANG, ATT), (BEWD, ATT)];
    assert_eq!(targets(&["protect_the_weak"], &three), [Monster(0), Monster(2)]);
    assert_eq!(targets(&["sacrifice_the_weak"], &three), [Monster(0), Monster(1)]);
    // Alone, it can be.
    assert_eq!(targets(&["protect_the_weak"], &three[..1]), [Monster(0)]);
    // Upstream: one monster only when they tie, and a face-down one counts
    // as a monster but isn't the one guarded.
    assert_eq!(targets(&["protect_the_weak"], &[(BATTLE_OX, ATT), (BATTLE_OX, ATT)]), [Monster(1)]);
    assert_eq!(targets(&["protect_the_weak"], &[(BATTLE_OX, ATT), (SILVER_FANG, SET)]), [Monster(1)]);
    // Both sigils and two monsters: no attack at all, a direct one neither.
    assert!(targets(&["protect_the_weak", "sacrifice_the_weak"], &three[..2]).is_empty());
}

#[test]
fn barbarians_rage_makes_both_players_attack() {
    for (mine, theirs) in [(&["barbarians_rage"][..], &[][..]), (&[][..], &["barbarians_rage"][..])] {
        let mut d = duel_with(mine, theirs, &[]);
        place(&mut d, 0, 0, SILVER_FANG, ATT);
        place(&mut d, 1, 0, BEWD, DEF);
        assert!(!d.legal_actions().contains(&Action::ToEndPhase));
        to_phase(&mut d, Phase::Battle);
        assert!(!d.legal_actions().contains(&Action::NextPhase), "it must attack");
        attack_monster(&mut d, 0, 0);
        run(&mut d);
        assert!(d.legal_actions().contains(&Action::NextPhase));
        // Not one in Defense Position.
        let mut d = duel_with(mine, theirs, &[]);
        place(&mut d, 0, 0, SILVER_FANG, DEF);
        to_phase(&mut d, Phase::Battle);
        assert!(d.legal_actions().contains(&Action::NextPhase));
    }
}

#[test]
fn gaias_bulwark_turns_a_monster_that_must_then_attack() {
    let mut d = their_turn(&["gaias_bulwark"], &[(13039848, DEF)]); // Giant Soldier of Stone 1300/2000, EARTH
    assert_eq!(stats(&d, 0, 0), (1700, 2400));
    place(&mut d, 1, 0, BATTLE_OX, SET);
    place(&mut d, 1, 1, MYSTICAL_ELF, DEF);
    let lp = d.players[1].lp;
    d.apply(Action::NextPhase).unwrap();
    let offered = finish(&mut d, &[BATTLE_OX], true);
    assert_eq!(offered, [[BATTLE_OX, MYSTICAL_ELF]]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, ATT);
    assert_eq!(d.phase, Phase::Battle);
    assert!(!d.legal_actions().contains(&Action::NextPhase));
    attack_monster(&mut d, 0, 0);
    finish(&mut d, &[], true);
    // 2400 DEF against 1700 ATK: 700, doubled.
    assert_eq!(d.players[1].lp, lp - 1400);
    assert!(d.legal_actions().contains(&Action::NextPhase));
    // Its own player isn't made to attack.
    let mut d = duel_with(&["gaias_bulwark"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    to_phase(&mut d, Phase::Battle);
    assert!(d.legal_actions().contains(&Action::NextPhase));
}

// ------------------------------------------------------------- negation

#[test]
fn spells_no_more_negates_every_spell() {
    let mut d = duel_with(&[], &["spells_no_more"], &[POT, MST]);
    place(&mut d, 0, 0, SANGAN, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    assert_eq!(atk(&d, 0, 0), 1000);
    activate(&mut d, POT, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(d.players[0].hand.to_vec(), [MST]);
    // Traps are left alone.
    set_trap(&mut d, 0, 1, JAR);
    assert!(respond(&mut d, CardRef::spell_trap(0, 1), |_| true));
    finish(&mut d, &[], false);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn traps_no_more_negates_every_trap_even_one_no_longer_there() {
    // Jar of Greed answered by Mystical Space Typhoon has left the field as
    // it resolves.
    for (sigils, drawn) in [(&[][..], 1), (&["traps_no_more"][..], 0)] {
        for typhoon in [false, true] {
            let mut d = duel_with(sigils, &[], &[]);
            set_trap(&mut d, 0, 0, JAR);
            set_trap(&mut d, 1, 0, MST);
            assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
            if typhoon {
                assert!(respond(&mut d, CardRef::spell_trap(1, 0), |t| t == [CardRef::spell_trap(0, 0)]));
            }
            finish(&mut d, &[], false);
            assert_eq!(d.players[0].hand.len(), drawn, "{sigils:?} {typhoon}");
        }
    }
    let mut d = duel_with(&["traps_no_more"], &[], &[]);
    place(&mut d, 0, 0, BEWD, ATT);
    up(&mut d, 1, 0, GRAVITY_BIND);
    assert!(can_attack_with(&mut d, 0));
}

#[test]
fn tactical_espionage_stops_traps_on_your_normal_summons() {
    for (mine, theirs, answered) in [(&["tactical_espionage"][..], &[][..], false), (&[][..], &["tactical_espionage"][..], true)] {
        let mut d = duel_with(mine, theirs, &[BATTLE_OX]);
        set_trap(&mut d, 1, 0, TRAP_HOLE);
        summon(&mut d, BATTLE_OX);
        assert_eq!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), answered, "{mine:?}");
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 0).is_empty(), answered);
    }
}

// --------------------------------------------------------------- Agents

#[test]
fn blessing_of_mars_needs_the_sanctuary_on_either_side() {
    for (at, saved) in [(None, false), (Some(0), true), (Some(1), true)] {
        let mut d = duel_with(&[], &["blessing_of_mars"], &[RAIGEKI]);
        place(&mut d, 1, 0, VENUS, ATT);
        place(&mut d, 1, 1, SANGAN, ATT);
        if let Some(p) = at {
            sanctuary(&mut d, p);
        }
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 1).contains(&VENUS), saved, "{at:?}");
        assert!(!monsters(&d, 1).contains(&SANGAN));
    }
}

#[test]
fn no_spell_or_trap_changes_an_agent_with_blessing_of_mars() {
    let agent = |sigils: &[&str]| {
        let mut d = duel_with(sigils, &[], &[]);
        sanctuary(&mut d, 0);
        place(&mut d, 0, 0, VENUS, ATT);
        place(&mut d, 0, 1, SANGAN, ATT);
        d
    };
    let a = CardRef::monster(0, 0);
    // Your own Equip Spell gives it nothing.
    let mut d = agent(&["blessing_of_mars"]);
    equip(&mut d, 0, 0, AXE, a);
    assert_eq!(atk(&d, 0, 0), 1600);
    // Its Type stays (DNA Surgery on Dragon), unlike the other monster's.
    up(&mut d, 1, 0, DNA_SURGERY);
    let dragon = effects::RACES.iter().position(|r| r.eq_ignore_ascii_case("dragon")).unwrap();
    let f = d.players[1].spell_traps[0].as_mut().unwrap();
    f.declared = Some(dragon as _);
    f.declared_at = 1;
    assert_eq!((d.races_of(a), d.races_of(CardRef::monster(0, 1))), (vec!["fairy".to_string()], vec!["dragon".to_string()]));
    // Skill Drain negates the other monster only.
    up(&mut d, 1, 1, SKILL_DRAIN);
    assert!(!d.negated_at(a) && d.negated_at(CardRef::monster(0, 1)));
    // Swords of Revealing Light, and Gravity Bind.
    for id in [SWORDS, GRAVITY_BIND] {
        for (sigils, free) in [(&["blessing_of_mars"][..], true), (&[][..], false)] {
            let mut d = agent(sigils);
            place(&mut d, 0, 0, SATURN, ATT);
            place(&mut d, 0, 1, BEWD, ATT);
            up(&mut d, 1, 0, id);
            assert_eq!(can_attack_with(&mut d, 0), free, "{id} {sigils:?}");
            assert!(attack_options(&d, 1).is_empty(), "{id}");
        }
    }
    // Level Limit - Area B.
    let mut d = agent(&["blessing_of_mars"]);
    place(&mut d, 0, 0, MERCURY, ATT);
    place(&mut d, 0, 1, BEWD, ATT);
    up(&mut d, 1, 0, LEVEL_LIMIT_B);
    to_phase(&mut d, Phase::Battle);
    let at = |z: usize| d.players[0].monsters[z].as_ref().unwrap().position;
    assert_eq!((at(0), at(1)), (ATT, DEF));
}

/// The Sanctuary itself still works on it: no battle damage.
#[test]
fn the_sanctuary_still_affects_an_agent() {
    let mut d = duel_with(&["blessing_of_mars"], &[], &[]);
    sanctuary(&mut d, 0);
    place(&mut d, 0, 0, VENUS, ATT);
    place(&mut d, 1, 0, BEWD, ATT);
    let lp = d.players[0].lp;
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    finish(&mut d, &[], true);
    assert_eq!(d.players[0].lp, lp);
    assert!(monsters(&d, 0).is_empty());
}

/// What is asked while working out a protection never asks it again: a
/// monster whose name is its own effect's, under Skill Drain.
#[test]
fn a_monster_named_by_its_effect_under_skill_drain_is_read() {
    let mut d = duel_with(&["blessing_of_mars"], &[], &[]);
    sanctuary(&mut d, 0);
    place(&mut d, 0, 0, HARPIE_1, ATT);
    up(&mut d, 1, 0, SKILL_DRAIN);
    assert!(d.negated_at(CardRef::monster(0, 0)));
    assert_eq!(d.names_of(CardRef::monster(0, 0)).len(), 1);
}

#[test]
fn agents_of_heaven_protect_from_the_opponents_cards_only() {
    let mut d = duel_with(&["agents_of_heaven"], &[], &[]);
    sanctuary(&mut d, 1);
    place(&mut d, 0, 0, VENUS, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    assert_eq!(atk(&d, 0, 0), 2600);
    let mut d = duel_with(&[], &["agents_of_heaven"], &[RAIGEKI]);
    sanctuary(&mut d, 1);
    place(&mut d, 1, 0, VENUS, ATT);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 1), [VENUS]);
}

#[test]
fn divine_knowledge_adds_the_sanctuary_or_another_agent_once_per_turn() {
    let mut d = duel_with(&["the_divine_knowledge_from_agents"], &[], &[MERCURY]);
    d.players[0].deck = vec![SANCTUARY, MERCURY, MARS, SILVER_FANG, SILVER_FANG].into();
    summon(&mut d, MERCURY);
    let offered = finish(&mut d, &[MARS], true);
    let mut want = vec![SANCTUARY, MARS];
    want.sort_unstable();
    assert_eq!(offered, [want]);
    assert_eq!(d.players[0].hand.to_vec(), [MARS]);
    // Only the same name left: nothing is asked. Nor for another monster.
    for id in [MERCURY, SILVER_FANG] {
        let mut d = duel_with(&["the_divine_knowledge_from_agents"], &[], &[id]);
        d.players[0].deck = vec![if id == MERCURY { MERCURY } else { MARS }, SILVER_FANG].into();
        summon(&mut d, id);
        assert!(finish(&mut d, &[], true).is_empty());
        assert!(d.players[0].hand.is_empty());
    }
}

#[test]
fn agents_of_heaven_summons_up_to_three_as_a_field_spell_is_activated() {
    let mut d = duel_with(&["agents_of_heaven"], &[], &[MOUNTAIN, SANCTUARY]);
    d.players[0].deck = vec![MERCURY, VENUS, MARS, SATURN, SILVER_FANG].into();
    activate(&mut d, MOUNTAIN, vec![]);
    let offered = finish(&mut d, &[MERCURY, VENUS, MARS, SATURN], true);
    assert_eq!(offered.len(), 3);
    assert_eq!(monsters(&d, 0).len(), 3);
    assert!(d.chain().is_empty());
    assert_eq!(d.players[0].field_zone.as_ref().unwrap().card, MOUNTAIN);
    // Once per turn.
    activate(&mut d, SANCTUARY, vec![]);
    assert!(finish(&mut d, &[], true).is_empty());
    assert_eq!(monsters(&d, 0).len(), 3);
}

#[test]
fn agents_of_heaven_can_stop_at_one_or_be_declined() {
    for (want, yes, n) in [(&[MARS][..], true, 1), (&[][..], false, 0)] {
        let mut d = duel_with(&["agents_of_heaven"], &[], &[MOUNTAIN]);
        d.players[0].deck = vec![VENUS, MARS, SILVER_FANG].into();
        activate(&mut d, MOUNTAIN, vec![]);
        finish(&mut d, want, yes);
        assert_eq!(monsters(&d, 0).len(), n);
        // Declined, it isn't used up.
        d.players[0].hand = vec![SANCTUARY].into();
        activate(&mut d, SANCTUARY, vec![]);
        assert_eq!(finish(&mut d, &[], true).is_empty(), yes);
    }
}

#[test]
fn agents_of_heaven_finds_the_sanctuary_each_normal_summon() {
    let mut d = duel_with(&["agents_of_heaven"], &[], &[VENUS]);
    d.players[0].deck = vec![SANCTUARY, SANCTUARY, SILVER_FANG].into();
    summon(&mut d, VENUS);
    finish(&mut d, &[], true);
    assert_eq!(d.players[0].hand.to_vec(), [SANCTUARY]);
}
