//! Sigils' Tokens (`core/scripts/rogue/*/tokens.ygo`): those that are no
//! real cards, what they are given, and what Tokens become.

use duel_core::*;

use crate::common::*;

const FIREGRASS: CardId = 53293545; // EARTH plant 700/600
const GOKIBORE: CardId = 15367030; // EARTH insect L4 1200/1400
const KAMAKIRI: CardId = 3134241; // WIND insect L4 1500/800
const CHASER: CardId = 7359741; // DARK machine L4 1850/800
const OVERDRIVE: CardId = 2311603; // EARTH machine L4 1600/1500
const DARK_MAGICIAN: CardId = 46986414; // DARK spellcaster L7 2500/2100
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const DARK_HOLE: CardId = 53129443;
const AXE_OF_DESPAIR: CardId = 40619825; // +1000
const RUSH: CardId = 70046172; // Rush Recklessly: +700
const BLACK_PENDANT: CardId = 65169794; // +500
const METALMORPH: CardId = 68540058;
const ZOA: CardId = 24311372;
const METALZOA: CardId = 50705071;
const DNA_SURGERY: CardId = 74701381;
const SHEEP: CardId = 73915052;
const LAMB: CardId = 60764582;
const MOTH: CardId = 190000057;
const DANDELION: CardId = 190000058;
const CLONE: CardId = 190000059;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

fn duel_with(mine: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, &[]);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// The one Token `id` of player 0: its zone.
fn token(d: &Duel, id: CardId) -> CardRef {
    let all: Vec<_> = (0..5).filter(|&z| monster(d, 0, z) == Some(id)).collect();
    assert_eq!(all.len(), 1, "{:?}", monsters(d, 0));
    CardRef::monster(0, all[0])
}

fn position(d: &Duel, r: CardRef) -> Position {
    d.players[r.player].monsters[r.idx].as_ref().unwrap().position
}

/// Level, Types, Attributes, ATK, DEF.
fn is(d: &Duel, r: CardRef) -> (u8, Vec<String>, Vec<String>, i32, i32) {
    let low = |v: Vec<String>| v.into_iter().map(|x| x.to_lowercase()).collect();
    (d.level_of(r), low(d.races_of(r)), low(d.attributes_of(r)), d.atk(r), d.def(r))
}

fn what(level: u8, race: &str, attribute: &str, atk: i32, def: i32) -> (u8, Vec<String>, Vec<String>, i32, i32) {
    (level, vec![race.into()], vec![attribute.into()], atk, def)
}

/// To player 0's next Standby Phase.
fn my_standby(d: &mut Duel) {
    next_turn(d, Phase::Standby);
    next_turn(d, Phase::Standby);
}

/// Player 0 activates that Spell on the monster at `r`.
fn use_on(d: &mut Duel, id: CardId, r: CardRef) {
    d.players[0].hand = vec![id].into();
    activate(d, id, vec![r]);
    run(d);
}

#[test]
fn moth_brood_copies_the_strongest_insect_at_half() {
    let mut d = duel_with(&["moth_brood"], &[]);
    place(&mut d, 0, 0, GOKIBORE, ATT);
    place(&mut d, 0, 1, KAMAKIRI, ATT);
    my_standby(&mut d);
    let t = token(&d, MOTH);
    assert_eq!(is(&d, t), what(4, "insect", "earth", 750, 400));
    // None without a face-up Insect.
    let mut d = duel_with(&["moth_brood"], &[]);
    place(&mut d, 0, 0, GOKIBORE, Position::FaceDownDefense);
    place(&mut d, 0, 1, CELTIC, ATT);
    my_standby(&mut d);
    assert!(!monsters(&d, 0).contains(&MOTH));
}

#[test]
fn moth_brood_rounds_up() {
    let mut d = duel_with(&["moth_brood"], &[]);
    place(&mut d, 0, 0, GOKIBORE, ATT);
    d.players[0].monsters[0].as_mut().unwrap().base_stats = Some([1201, 1401]);
    my_standby(&mut d);
    let t = token(&d, MOTH);
    assert_eq!((d.atk(t), d.def(t)), (601, 701));
}

#[test]
fn pollinator_and_token_defender_act_in_their_end_phase() {
    let mut d = duel_with(&["pollinator"], &[]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    to_phase(&mut d, Phase::End);
    let t = token(&d, MOTH);
    assert_eq!(is(&d, t), what(1, "insect", "earth", 300, 300));
    assert_eq!(position(&d, t), DEF);

    let mut d = duel_with(&["token_defender"], &[]);
    to_phase(&mut d, Phase::End);
    let t = token(&d, LAMB);
    assert_eq!(position(&d, t), DEF);
    // Not while they control a monster.
    next_turn(&mut d, Phase::End);
    next_turn(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), [LAMB]);
}

#[test]
fn machine_duplication_makes_a_machine_at_half() {
    let mut d = duel_with(&["machine_duplication"], &[]);
    place(&mut d, 0, 0, CHASER, ATT);
    to_phase(&mut d, Phase::End);
    let t = token(&d, CLONE);
    assert_eq!(is(&d, t), what(4, "machine", "dark", 925, 400));
    assert_eq!(position(&d, t), ATT);
    assert_eq!(d.card(CLONE).unwrap().name, "Clone Token");
    // No Machine: nothing to target.
    let mut d = duel_with(&["machine_duplication"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), [CELTIC]);
}

#[test]
fn a_tokens_given_attribute_beats_what_sigils_give() {
    // Overdrive's EARTH, over the Clone Token's printed DARK.
    let mut d = duel_with(&["machine_duplication"], &[]);
    place(&mut d, 0, 0, OVERDRIVE, ATT);
    to_phase(&mut d, Phase::End);
    let t = token(&d, CLONE);
    assert_eq!(is(&d, t), what(4, "machine", "earth", 800, 750));
    // LIGHT Transplant changes the monster, so the Token copies that; but
    // what it is given stays, and what it isn't given the sigils change.
    let mut d = duel_with(&["machine_duplication", "light_transplant"], &[]);
    place(&mut d, 0, 0, OVERDRIVE, ATT);
    to_phase(&mut d, Phase::End);
    let t = token(&d, CLONE);
    assert_eq!(d.attributes_of(t)[0].to_lowercase(), "light");
    d.players[0].monsters[t.idx].as_mut().unwrap().traits[0].attributes = Some(1);
    assert_eq!(d.attributes_of(t), [duel_core::effects::ALL_ATTRIBUTES[0]]);
    let mut d = duel_with(&["pollinator", "light_transplant"], &[]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    to_phase(&mut d, Phase::End);
    let t = token(&d, MOTH);
    assert_eq!(d.attributes_of(t)[0].to_lowercase(), "light");
    // A Type declared later replaces the Type it was given; one declared
    // before it doesn't.
    for later in [true, false] {
        let mut d = duel_with(&["moth_brood"], &[]);
        place(&mut d, 0, 0, GOKIBORE, ATT);
        my_standby(&mut d);
        let t = token(&d, MOTH);
        up(&mut d, 1, 0, DNA_SURGERY);
        let f = d.players[1].spell_traps[0].as_mut().unwrap();
        f.declared = duel_core::effects::RACES.iter().position(|r| r.eq_ignore_ascii_case("dragon")).map(|i| i as u16);
        f.declared_at = if later { 1000 } else { 0 };
        assert_eq!(d.races_of(t)[0].to_lowercase(), if later { "dragon" } else { "insect" });
    }
}

#[test]
fn a_given_token_is_its_printed_self_no_more_once_gone() {
    // The next Token is as printed: what one was given is its own.
    let mut d = duel_with(&["pollinator", "moth_brood"], &[]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    place(&mut d, 0, 1, GOKIBORE, ATT);
    to_phase(&mut d, Phase::End);
    let first = token(&d, MOTH);
    my_standby(&mut d);
    assert_eq!(d.level_of(first), 1);
    let second = (0..5).map(|z| CardRef::monster(0, z)).find(|&r| r != first && monster(&d, 0, r.idx) == Some(MOTH)).unwrap();
    assert_eq!(is(&d, second), what(4, "insect", "earth", 600, 700));
}

#[test]
fn insect_swarm_adds_up_the_insects() {
    let mut d = duel_with(&["insect_swarm"], &[]);
    place(&mut d, 0, 0, GOKIBORE, ATT);
    place(&mut d, 0, 1, KAMAKIRI, ATT);
    assert_eq!(stats(&d, 0, 0), (2000, 2200));
    my_standby(&mut d);
    let t = token(&d, MOTH);
    // 2000 + 2300 and 2200 + 1600, and its own 800.
    assert_eq!(is(&d, t), what(3, "insect", "earth", 4300 + 800, 3800 + 800));
}

#[test]
fn eternal_garden_heals_and_regrows() {
    let mut d = duel_with(&["eternal_garden"], &[DARK_HOLE]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    let lp = d.players[0].lp;
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp - lp, 1500);
    let t = token(&d, DANDELION);
    assert_eq!(is(&d, t), what(3, "plant", "earth", 1800, 1000));
    // The Token destroyed: nothing.
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp - lp, 1500);
    assert!(monsters(&d, 0).is_empty());
    // Two at once: each.
    let mut d = duel_with(&["eternal_garden"], &[DARK_HOLE]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    place(&mut d, 0, 1, FIREGRASS, DEF);
    place(&mut d, 0, 2, FIREGRASS, Position::FaceDownDefense);
    let lp = d.players[0].lp;
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp - lp, 3000);
    assert_eq!(monsters(&d, 0), [DANDELION, DANDELION]);
}

#[test]
fn machine_kings_coating_does_all_four() {
    let mut d = duel_with(&["machine_kings_coating"], &[]);
    d.players[0].deck = [vec![METALMORPH], vec![CELTIC; 20]].concat().into();
    place(&mut d, 0, 0, CHASER, ATT);
    assert_eq!(stats(&d, 0, 0), (2450, 800));
    // The original ATK/DEF: the 600 lands on both alike.
    to_phase(&mut d, Phase::End);
    let t = token(&d, CLONE);
    assert_eq!(is(&d, t), what(4, "machine", "dark", 2450, 800));
    next_turn(&mut d, Phase::Standby);
    assert!(d.players[0].hand.iter().any(|&c| c == METALMORPH), "either player's Standby Phase");

    for (mine, there) in [(CHASER, true), (DARK_MAGICIAN, false)] {
        let mut d = duel_with(&["machine_kings_coating"], &[]);
        d.players[0].deck = [vec![METALZOA], vec![CELTIC; 20]].concat().into();
        place(&mut d, 0, 0, mine, ATT);
        place(&mut d, 1, 0, CELTIC, ATT);
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        run(&mut d);
        assert_eq!(monsters(&d, 0).contains(&METALZOA), there, "{mine}");
    }
    let mut d = duel_with(&["machine_kings_coating"], &[ZOA]);
    place(&mut d, 0, 0, CHASER, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&ZOA));
}

#[test]
fn scapegoat_pasture_tokens_become_the_monster_till_the_end_phase() {
    let mut d = duel_with(&["scapegoat_pasture"], &[]);
    next_turn(&mut d, Phase::Standby);
    let t = token(&d, SHEEP);
    assert_eq!(position(&d, t), DEF);
    place(&mut d, 1, 0, DARK_MAGICIAN, ATT);
    // Into their Standby Phase; the pick is the Dark Magician.
    let turn = d.turn;
    while d.turn == turn {
        run(&mut d);
        d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
    }
    d.apply(Action::NextPhase).unwrap();
    while d.phase == Phase::Standby && d.level_of(t) == 1 {
        let magician = Action::Pick { card: CardRef::monster(1, 0) };
        let legal = d.legal_actions();
        let a = if legal.contains(&magician) { magician } else { legal.into_iter().find(|a| matches!(a, Action::Pass | Action::Activate { .. })).unwrap() };
        d.apply(a).unwrap();
    }
    assert_eq!(is(&d, t), what(7, "spellcaster", "dark", 2500, 2100));
    let magician = d.names_of(CardRef::monster(1, 0));
    assert_eq!(d.names_of(t), magician);
    to_phase(&mut d, Phase::End);
    next_turn(&mut d, Phase::Draw);
    assert_eq!(is(&d, t), what(1, "beast", "earth", 0, 0));
    assert_ne!(d.names_of(t), magician);
}

#[test]
fn scapegoat_pastures_tokens_have_no_restrictions() {
    let mut d = duel_with(&["scapegoat_pasture"], &[DARK_MAGICIAN]);
    next_turn(&mut d, Phase::Standby);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 4, SHEEP, DEF);
    let hand = hand_ref(&d, 0, DARK_MAGICIAN).idx;
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == hand)), "Tributed for a Tribute Summon");
}

#[test]
fn token_resonance_doubles_gains_not_losses() {
    let t = CardRef::monster(0, 0);
    let give = |sigils: &[&str], id: CardId| {
        let mut d = duel_with(sigils, &[]);
        place(&mut d, 0, 0, id, ATT);
        d
    };
    // Token Regiment's 750.
    assert_eq!(stats(&give(&["token_regiment"], LAMB), 0, 0), (750, 0));
    assert_eq!(stats(&give(&["token_regiment", "token_resonance"], LAMB), 0, 0), (1500, 0));
    // A second copy adds the gains once more, not twice.
    assert_eq!(stats(&give(&["token_regiment", "token_resonance", "token_resonance"], LAMB), 0, 0), (2250, 0));
    // Not a monster that is no Token.
    let mut d = give(&["token_resonance"], CELTIC);
    use_on(&mut d, AXE_OF_DESPAIR, t);
    assert_eq!(d.atk(t), 2400);
    // Equip Cards, and this turn's.
    let mut d = give(&["token_resonance"], LAMB);
    use_on(&mut d, AXE_OF_DESPAIR, t);
    use_on(&mut d, BLACK_PENDANT, t);
    assert_eq!(d.atk(t), 3000);
    use_on(&mut d, RUSH, t);
    assert_eq!(d.atk(t), 4400);
    // A loss counts once.
    d.players[0].monsters[0].as_mut().unwrap().boosts.push((-300, 0, u32::MAX));
    assert_eq!(d.atk(t), 4100);
}
