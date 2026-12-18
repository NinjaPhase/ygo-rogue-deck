//! Effects of the opponent cards first printed from The Lost Millennium to
//! Duelist Pack 2 (2005-2006), imported as partial sets, against the real
//! card database.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

// Cards from earlier sets.
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const GIANT_SOLDIER: CardId = 13039848; // EARTH rock 1300/2000
const LABYRINTH_WALL: CardId = 67284908; // EARTH rock 0/3000
const DARK_HOLE: CardId = 53129443;
const POLYMERIZATION: CardId = 24094653;
const ULTIMATE_INSECT_LV5: CardId = 34830502;

// The partial sets.
const BRAIN_CONTROL: CardId = 87910978;
const MEGAROCK: CardId = 71544954;
const ULTIMATE_INSECT_LV7: CardId = 19877898;
const FUSION_SAGE: CardId = 26902560;
const APOPHIS: CardId = 28649820;
const SILENT_MAGICIAN_LV4: CardId = 73665146;
const ROCKET_WARRIOR: CardId = 30860696; // 1500/1300
const EXCHANGE: CardId = 17484499;
const KINGS_KNIGHT: CardId = 64788463;
const QUEENS_KNIGHT: CardId = 25652259;
const JACKS_KNIGHT: CardId = 90876561;
const STEELCAGE: CardId = 58775978;
const MALLET: CardId = 85852291;
const CONDENSER: CardId = 28378427;
const SAND_MOTH: CardId = 73648243; // 1000/2000
const JUDGMENT: CardId = 55948544;
const UNITY: CardId = 14731897;
const YU_JO: CardId = 81332143;
const SHRINK: CardId = 55713623;
const CANYON: CardId = 28120197;
const FIVE_HEADED: CardId = 99267150;
const SATELLITE_CANNON: CardId = 50400231;
const ZONE_EATER: CardId = 86100785; // 250/200
const GILFORD: CardId = 36354007; // Level 8
const MAGICAL_DIMENSION: CardId = 28553439;
const MAUSOLEUM: CardId = 80921533;

/// Where `p`'s monster `id` is.
fn at(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::monster(p, d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap())
}

/// The products of this era, with the cards in them that need no effects
/// (Normal and Ritual Monsters).
#[test]
fn every_2005_partial_card_has_effects() {
    // Normal and Ritual Monsters (Garma Sword).
    let normals = [97240270, 14898066, JACKS_KNIGHT, QUEENS_KNIGHT, 12493482, 64271667, 62337487, 90844184];
    let codes = [
        "sd1", "sd4", "tlm", "tp6", "sp1", "dl8", "db2", "crv", "ntr", "sjc05", "ct2", "sd5", "tp7", "sp1een", "een", "jmp", "sd6",
        "dp2", "soi", "sp2", "dl9", "ysd", "dl10", "tp8", "jump", "sjc", "sd7", "eoj", "sp02", "sd09", "sd09d", "cp01", "ue02",
        "cdip", "mdp2", "potd", "sp206", "jump06",
    ];
    let n: usize = codes.iter().map(|c| every_card_has_effects(c, &normals)).sum();
    assert_eq!(n, 86);
}

#[test]
fn brain_control_pays_800_and_takes_a_monster_until_the_end_phase() {
    let mut d = duel(&[BRAIN_CONTROL]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate(&mut d, BRAIN_CONTROL, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    assert_eq!(monsters(&d, 0), vec![SUMMONED_SKULL]);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![SUMMONED_SKULL]);
}

#[test]
fn megarock_dragon_is_700_per_rock_banished() {
    let mut d = duel(&[MEGAROCK]);
    d.players[0].graveyard = vec![GIANT_SOLDIER, LABYRINTH_WALL, GIANT_SOLDIER];
    let source = hand_ref(&d, 0, MEGAROCK);
    let all = options(&d, source).into_iter().max_by_key(|t| t.len()).unwrap();
    assert_eq!(all.len(), 3);
    activate_at(&mut d, source, all);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MEGAROCK]);
    let r = at(&d, 0, MEGAROCK);
    assert_eq!((d.atk(r), d.def(r)), (2100, 2100));
    assert_eq!(banished(&d, 0).len(), 3);
}

#[test]
fn ultimate_insect_lv7_from_lv5_weakens_the_opponent() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ULTIMATE_INSECT_LV7);
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(M1(0)), 3000);
    d.players[0].monsters[0].as_mut().unwrap().summoned_by = Some(ULTIMATE_INSECT_LV5);
    assert_eq!((d.atk(M1(0)), d.def(M1(0))), (2300, 1800));
}

#[test]
fn fusion_sage_adds_polymerization() {
    let mut d = duel_with(&[FUSION_SAGE], &[POLYMERIZATION]);
    activate(&mut d, FUSION_SAGE, vec![]);
    resolve(&mut d);
    assert!(hand(&d, 0).contains(&POLYMERIZATION));
}

#[test]
fn embodiment_of_apophis_becomes_a_monster_that_is_still_a_trap() {
    let mut d = duel(&[DARK_HOLE]);
    set_card(&mut d, 0, 0, APOPHIS);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![APOPHIS]);
    assert!(spell_traps(&d, 0).is_empty());
    let r = at(&d, 0, APOPHIS);
    assert_eq!((d.atk(r), d.def(r)), (1600, 1800));
    assert_eq!(d.race_of(r).as_deref(), Some("reptile"));
    // Dark Hole destroys it as a monster; it goes to the GY.
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(grave(&d, 0).contains(&APOPHIS));
}

#[test]
fn silent_magician_lv4_gets_a_counter_when_the_opponent_draws() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SILENT_MAGICIAN_LV4);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
    assert_eq!(d.atk(M0(0)), 1500);
}

#[test]
fn rocket_warrior_is_safe_in_its_own_battle_phase_and_weakens_its_target() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ROCKET_WARRIOR);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ROCKET_WARRIOR]);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.atk(M1(0)), 2000);
}

#[test]
fn exchange_of_the_spirit_swaps_each_deck_and_graveyard() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, EXCHANGE);
    d.players[0].graveyard = vec![CELTIC; 15];
    d.players[1].graveyard = vec![BEWD; 16];
    let (deck0, deck1) = (d.players[0].deck.len(), d.players[1].deck.len());
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[0].deck, vec![CELTIC; 15]);
    assert_eq!(d.players[1].deck, vec![BEWD; 16]);
    assert_eq!(d.players[0].graveyard.len(), deck0 + 1); // and Exchange itself
    assert_eq!(d.players[1].graveyard.len(), deck1);
}

#[test]
fn exchange_of_the_spirit_needs_15_cards_in_both_graveyards() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, EXCHANGE);
    d.players[0].graveyard = vec![CELTIC; 15];
    d.players[1].graveyard = vec![BEWD; 14];
    assert!(!has_activation(&d, ST0(0)));
}

#[test]
fn kings_knight_brings_jacks_knight_with_queens_knight() {
    let mut d = duel_with(&[KINGS_KNIGHT], &[JACKS_KNIGHT]);
    up(&mut d, 0, 0, QUEENS_KNIGHT);
    summon(&mut d, KINGS_KNIGHT, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).contains(&JACKS_KNIGHT));
}

#[test]
fn nightmares_steelcage_stops_every_attack() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    face_up(&mut d, 1, 0, STEELCAGE);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0));
}

#[test]
fn magical_mallet_redraws_the_cards_shuffled_back() {
    let mut d = duel(&[MALLET, CELTIC, BEWD]);
    activate(&mut d, MALLET, vec![]);
    settle(&mut d);
    let both = vec![hand_ref(&d, 0, CELTIC), hand_ref(&d, 0, BEWD)];
    pick(&mut d, both);
    resolve(&mut d);
    assert_eq!(hand(&d, 0).len(), 2);
}

#[test]
fn damage_condenser_summons_a_monster_up_to_the_battle_damage() {
    let mut d = duel_with(&[CELTIC], &[MYSTICAL_ELF]);
    up(&mut d, 0, 0, MYSTICAL_ELF);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    set_card(&mut d, 0, 0, CONDENSER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    // Mystical Elf (800) runs into Summoned Skull: 1700 damage.
    play_until(&mut d, |d| has_activation(d, ST0(0)));
    assert_eq!(d.players[0].lp, 6300);
    use_at(&mut d, ST0(0));
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&CELTIC));
    assert_eq!(monsters(&d, 0).len(), 1);
}

#[test]
fn sand_moth_comes_back_from_a_face_down_destruction_with_its_stats_swapped() {
    let mut d = duel(&[DARK_HOLE]);
    set_monster(&mut d, 0, 0, SAND_MOTH);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SAND_MOTH]);
    let r = at(&d, 0, SAND_MOTH);
    assert_eq!((d.atk(r), d.def(r)), (2000, 1000));
}

#[test]
fn shrink_halves_the_original_atk_for_the_turn() {
    let mut d = duel(&[SHRINK]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, SHRINK, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 1500);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(d.atk(M1(0)), 3000);
}

#[test]
fn unity_makes_a_def_the_sum_of_the_original_defs() {
    let mut d = duel(&[UNITY]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    activate(&mut d, UNITY, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.def(M0(0)), 3200);
}

#[test]
fn yu_jo_friendship_averages_the_lp_if_the_handshake_is_accepted() {
    let mut d = duel(&[YU_JO]);
    d.players[0].lp = 2000;
    activate(&mut d, YU_JO, vec![]);
    declare(&mut d, "Accept the handshake");
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (5000, 5000));

    let mut d = duel(&[YU_JO]);
    d.players[0].lp = 2000;
    activate(&mut d, YU_JO, vec![]);
    declare(&mut d, "Refuse the handshake");
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (2000, 8000));
}

#[test]
fn yu_jo_friendship_forces_the_handshake_with_unity_in_hand() {
    let mut d = duel(&[YU_JO, UNITY]);
    d.players[0].lp = 2000;
    activate(&mut d, YU_JO, vec![]);
    declare(&mut d, "Refuse the handshake");
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (5000, 5000));
}

#[test]
fn judgment_of_the_pharaoh_with_yu_jo_stops_the_opponent_summoning() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUDGMENT);
    d.players[0].graveyard = vec![YU_JO];
    activate_at(&mut d, ST0(0), vec![]);
    declare(&mut d, "Your opponent can't summon or use monster effects this turn");
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 4000);
    assert!(!d.may_summon(1, CELTIC, false));
    assert!(!d.may_summon(1, CELTIC, true));
    assert!(d.may_summon(0, CELTIC, false));
}

#[test]
fn judgment_of_the_pharaoh_offers_only_the_effects_its_graveyard_allows() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUDGMENT);
    assert!(!has_activation(&d, ST0(0)));
    d.players[0].graveyard = vec![UNITY];
    activate_at(&mut d, ST0(0), vec![]);
    let labels: Vec<String> = d.declare_options().into_iter().map(|(_, l)| l).collect();
    assert_eq!(labels, vec!["Negate your opponent's Spells and Traps this turn".to_string()]);
}

#[test]
fn canyon_doubles_the_damage_for_attacking_a_defending_rock() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up_def(&mut d, 1, 0, LABYRINTH_WALL);
    d.players[1].field_zone = Some(duel_core::state::FieldCard::new(CANYON, Position::FaceUpAttack, 0));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 2 * 1600);
}

#[test]
fn five_headed_dragon_survives_battle_with_a_dark_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, FIVE_HEADED);
    d.players[1].monsters[0].as_mut().unwrap().boosts.push(duel_core::state::TempBoost {
        atk: -5000,
        def: 0,
        until: None,
        battle: false,
        battle_phase: false,
        face_up: false,
    });
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![FIVE_HEADED]);
}

#[test]
fn satellite_cannon_charges_each_end_phase_and_spends_it_attacking() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SATELLITE_CANNON);
    to(&mut d, 3, Phase::Main1);
    assert_eq!(d.atk(M0(0)), 1000);
    up(&mut d, 1, 0, LABYRINTH_WALL);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 0);
    assert_eq!(monsters(&d, 0), vec![SATELLITE_CANNON]);
}

#[test]
fn zone_eater_destroys_what_it_attacked_in_the_fifth_end_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ZONE_EATER);
    up_def(&mut d, 1, 0, LABYRINTH_WALL);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    to(&mut d, 7, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![LABYRINTH_WALL]);
    to(&mut d, 8, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn gilford_tributing_3_destroys_the_opponents_monsters() {
    let mut d = duel(&[GILFORD]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, SUMMONED_SKULL);
    summon(&mut d, GILFORD, vec![0, 1, 2]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn magical_dimension_swaps_a_spellcaster_in_and_can_destroy_a_monster() {
    let mut d = duel(&[MAGICAL_DIMENSION, MYSTICAL_ELF]);
    up(&mut d, 0, 0, MYSTICAL_ELF);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, MAGICAL_DIMENSION, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MYSTICAL_ELF]);
    assert!(grave(&d, 0).contains(&MYSTICAL_ELF));
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn judgment_of_the_pharaoh_with_unity_negates_the_opponents_spells_and_traps() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUDGMENT);
    face_up(&mut d, 1, 0, STEELCAGE);
    d.players[0].graveyard = vec![UNITY];
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert!(d.negated_at(ST1(0)));
    assert!(!d.negated_at(ST0(1)));
}

/// The Normal Summons and Sets of `id` (in player 0's hand) paying LP.
fn lp_summons(d: &Duel, id: CardId) -> Vec<Action> {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::LpSummon { hand_idx: h, .. } if *h == hand_idx)).collect()
}

fn mausoleum(d: &mut Duel, p: PlayerId) {
    d.players[p].field_zone = Some(duel_core::state::FieldCard::new(MAUSOLEUM, Position::FaceUpAttack, 0));
}

#[test]
fn mausoleum_of_the_emperor_summons_a_level_6_for_1000_lp_as_the_normal_summon() {
    // Either player's Mausoleum: the turn player uses it.
    let mut d = duel(&[SUMMONED_SKULL, CELTIC]);
    mausoleum(&mut d, 1);
    up(&mut d, 0, 0, MYSTICAL_ELF);
    // Tributing is still offered.
    assert!(can_summon(&d, SUMMONED_SKULL, vec![0]));
    assert!(lp_summons(&d, CELTIC).is_empty());
    let a = lp_summons(&d, SUMMONED_SKULL);
    assert_eq!(a.len(), 2);
    d.apply(a.into_iter().find(|a| matches!(a, Action::LpSummon { set: false, .. })).unwrap()).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(monsters(&d, 0), vec![MYSTICAL_ELF, SUMMONED_SKULL]);
    assert!(d.players[0].normal_summoned_this_turn);
    assert_eq!(d.field_card(at(&d, 0, SUMMONED_SKULL)).unwrap().position, Position::FaceUpAttack);
    // It was the Normal Summon for the turn.
    assert!(!can_summon(&d, CELTIC, vec![]));
}

#[test]
fn mausoleum_of_the_emperor_sets_a_level_8_for_2000_lp() {
    let mut d = duel(&[BEWD, GILFORD]);
    mausoleum(&mut d, 0);
    let hand_idx = d.players[0].hand.iter().position(|&c| c == BEWD).unwrap();
    d.apply(Action::LpSummon { hand_idx, set: true }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.field_card(at(&d, 0, BEWD)).unwrap().position, Position::FaceDownDefense);
    assert!(lp_summons(&d, GILFORD).is_empty());
}

#[test]
fn mausoleum_of_the_emperor_needs_the_lp_and_a_main_phase() {
    let mut d = duel(&[BEWD]);
    mausoleum(&mut d, 0);
    d.players[0].lp = 1500;
    assert!(lp_summons(&d, BEWD).is_empty());
    d.players[0].lp = 2000;
    assert_eq!(lp_summons(&d, BEWD).len(), 2);
    // Not without it.
    d.players[0].field_zone = None;
    assert!(lp_summons(&d, BEWD).is_empty());
}
