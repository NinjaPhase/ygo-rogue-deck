//! ATK/DEF rules (Almighty, Stand Tall, Field Amplifier), cards banished
//! instead (Dimensional Rift, The Third Gate), Anime Rule #1, and fusions
//! and others that came with them: Undying Legion, Living Traps, Harpie Lady
//! Sisters' Nest, Substitution Jutsu, Copycat Mirror, Royal Guard ...

use crate::common::*;
use duel_core::state::FieldCard;
use duel_core::*;

const BEWD: CardId = 89631139;
const SUMMONED_SKULL: CardId = 70781052; // Fiend, 2500/1200
const SILVER_FANG: CardId = 90357090; // 1200/800
const MYSTICAL_ELF: CardId = 15025844; // Spellcaster, 800/2000
const BATTLE_OX: CardId = 5053103; // 1700/1000
const BANISHER: CardId = 61528025; // Fairy, 100/2000
const HARPIE: CardId = 76812113;
const PET_DRAGON: CardId = 52040216;
const SASUKE: CardId = 4041838;
const ARMED_NINJA: CardId = 9076207;
const RYU_KOKKI: CardId = 57281778; // Zombie, 2400/2000
const PATRICIAN: CardId = 19153634; // Zombie, 2000/1400
const YAMI: CardId = 59197169;
const RAIGEKI: CardId = 12580477;
const DARK_HOLE: CardId = 53129443;
const SHRINK: CardId = 55713623;
const CHANGE_OF_HEART: CardId = 4031928;
const POT_OF_GREED: CardId = 55144522;
const METAL_REFLECT_SLIME: CardId = 26905245;
const ZOMA: CardId = 79852326;
const RING: CardId = 20436034; // Ring of Magnetism, -500/-500
const DIAN_KETO: CardId = 84257639; // 1000 LP
const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const SET: Position = Position::FaceDownDefense;

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// Goes on to player 1's turn, Main Phase 1, they holding `hand`.
fn over_to_them(d: &mut Duel, hand: &[CardId]) {
    next_turn(d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    d.players[1].hand = hand.to_vec().into();
}

/// Answers all that comes: picks and targets take the first of `want` they
/// have, the optional ones are used if `yes`.
fn finish(d: &mut Duel, want: &[CardId], yes: bool) {
    loop {
        let legal = d.legal_actions();
        let wanted = |r: &CardRef| d.card_at(*r).is_some_and(|c| want.contains(&c));
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => legal.iter().find(|a| matches!(a, Action::Pick { card } if wanted(card))).unwrap_or(&legal[0]).clone(),
            PromptKind::ChooseTargets { .. } if !yes && legal.contains(&Action::Pass) => Action::Pass,
            PromptKind::ChooseTargets { .. } => legal.iter().find(|a| matches!(a, Action::Activate { targets, .. } if targets.iter().any(wanted))).unwrap_or(&legal[0]).clone(),
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes },
            _ => return,
        };
        d.apply(a).unwrap();
    }
}

/// Through the turn's phases to `to`, each trigger answered by [`finish`].
fn on_to(d: &mut Duel, to: Phase, want: &[CardId], yes: bool) {
    finish(d, want, yes);
    while d.phase != to {
        d.apply(Action::NextPhase).unwrap();
        finish(d, want, yes);
    }
}

/// Whoever acts now activates `id` from their hand.
fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, d.prompt().player, id);
    let targets = options_at(d, source).into_iter().find(|o| o.ends_with(&targets)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

fn banished(d: &Duel) -> usize {
    d.players.iter().map(|p| p.banished.len()).sum()
}

fn summon_action(d: &Duel, id: CardId) -> Action {
    let p = d.prompt().player;
    d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if d.players[p].hand[*hand_idx] == id)).expect("it can be Normal Summoned")
}

// --------------------------------------------------------------- ATK/DEF

#[test]
fn stand_tall_halves_losses_and_almighty_ignores_them() {
    for (sigils, atk) in [(&[][..], 0), (&["stand_tall"], 0), (&["stand_tall", "stand_tall"], 0), (&["almighty"], 0)] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, BANISHER, ATT);
        place(&mut d, 0, 1, SUMMONED_SKULL, ATT);
        place(&mut d, 1, 0, BANISHER, ATT);
        d.players[1].field_zone = Some(FieldCard::new(YAMI, ATT, 0));
        let def = match sigils {
            [] => 1800,
            ["almighty"] => 2000,
            _ => 1900, // copies don't stack
        };
        let atk = if sigils == ["almighty"] { 100 } else { atk };
        assert_eq!(stats(&d, 0, 0), (atk, def), "{sigils:?}");
        assert_eq!(stats(&d, 0, 1), (2700, 1400), "gains are as ever");
        assert_eq!(stats(&d, 1, 0), (0, 1800), "not the opponent's");
    }
}

#[test]
fn almighty_keeps_the_opponents_effects_from_setting_atk() {
    for (sigils, atk) in [(&[][..], 1500), (&["almighty"][..], 3000)] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, BEWD, ATT);
        over_to_them(&mut d, &[SHRINK]);
        activate(&mut d, SHRINK, vec![CardRef::monster(0, 0)]);
        finish(&mut d, &[], false);
        assert_eq!(d.atk(CardRef::monster(0, 0)), atk);
    }
    // Upstream: its own player's still can.
    let mut d = duel_with(&["almighty"], &[], &[SHRINK]);
    place(&mut d, 0, 0, BEWD, ATT);
    activate(&mut d, SHRINK, vec![CardRef::monster(0, 0)]);
    finish(&mut d, &[], false);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500);
}

#[test]
fn field_amplifier_counts_your_field_spells_gains_again() {
    for (sigils, up) in [(&["field_amplifier"][..], 400), (&["field_amplifier", "field_amplifier"][..], 600)] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, BANISHER, ATT);
        place(&mut d, 0, 1, SUMMONED_SKULL, ATT);
        place(&mut d, 1, 0, SUMMONED_SKULL, ATT);
        d.players[0].field_zone = Some(FieldCard::new(YAMI, ATT, 0));
        // Upstream: monsters on both sides.
        assert_eq!((stats(&d, 0, 1), stats(&d, 1, 0)), ((2500 + up, 1200 + up), (2500 + up, 1200 + up)));
        assert_eq!(stats(&d, 0, 0), (0, 1800), "losses unchanged");
        // The opponent's Field Spell isn't amplified.
        d.players[0].field_zone = None;
        d.players[1].field_zone = Some(FieldCard::new(YAMI, ATT, 0));
        assert_eq!(stats(&d, 0, 1), (2700, 1400));
    }
}

// --------------------------------------------------------- the GY, hands

#[test]
fn dimensional_rift_banishes_everything() {
    let mut d = duel_with(&["dimensional_rift"], &[], &[RAIGEKI]);
    place(&mut d, 1, 0, BEWD, ATT);
    place(&mut d, 1, 1, BATTLE_OX, ATT);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert_eq!((d.players[0].banished.len(), d.players[1].banished.len()), (1, 2));
    assert!(d.players.iter().all(|p| p.graveyard.is_empty()));
}

#[test]
fn the_third_gate_banishes_each_third_card() {
    // One count, whoever holds it and however many.
    for (mine, theirs) in [(&["the_third_gate"][..], &[][..]), (&["the_third_gate", "the_third_gate"], &["the_third_gate"])] {
        let mut d = duel_with(mine, theirs, &[RAIGEKI, POT_OF_GREED, POT_OF_GREED]);
        for z in 0..3 {
            place(&mut d, 1, z, BATTLE_OX, ATT);
        }
        activate(&mut d, RAIGEKI, vec![]); // 1, 2, 3 and itself, 4
        finish(&mut d, &[], false);
        assert_eq!((d.players[1].graveyard.len(), d.players[1].banished.len(), d.players[0].graveyard.len()), (2, 1, 1));
        for n in [1, 2] {
            activate(&mut d, POT_OF_GREED, vec![]); // 5, 6
            finish(&mut d, &[], false);
            assert_eq!(banished(&d), n);
        }
    }
}

#[test]
fn broke_mans_rulebook_deals_both_players_one_card() {
    let hands = |mine: &[&str], theirs: &[&str]| {
        let deck = vec![SILVER_FANG; 40];
        let cfg = DuelConfig { sigils: [sigil_cards(mine), sigil_cards(theirs)], ..Default::default() };
        let d = Duel::new(db(), [deck.clone(), deck], cfg).unwrap().0;
        // The first player may have drawn for the turn already.
        [d.players[0].hand.len(), d.players[1].hand.len()]
    };
    let usual = hands(&[], &[]);
    let more = usual[0] - 5;
    for (mine, theirs) in [(&["broke_mans_rulebook"][..], &[][..]), (&[], &["broke_mans_rulebook"]), (&["broke_mans_rulebook", "broke_mans_rulebook"], &[])] {
        assert_eq!(hands(mine, theirs), [1 + more, 1]);
    }
}

// ------------------------------------------------------- Defense Position

#[test]
fn anime_rule_1_asks_the_position_of_a_normal_summon() {
    for sigil in ["anime_rule_1", "labyrinth_bastion"] {
        for defense in [false, true] {
            let mut d = duel_with(&[sigil], &[], &[SUMMONED_SKULL, SILVER_FANG]);
            place(&mut d, 0, 2, BATTLE_OX, ATT);
            let a = summon_action(&d, SUMMONED_SKULL);
            d.apply(a).unwrap();
            // Nothing is Tributed yet.
            assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { monster: SUMMONED_SKULL, .. }), "{:?}", d.prompt());
            assert_eq!(monsters(&d, 0), [BATTLE_OX]);
            assert_eq!(d.legal_actions().len(), 2);
            d.apply(Action::ChoosePosition { defense }).unwrap();
            finish(&mut d, &[], false);
            let z = zone_of(&d, 0, SUMMONED_SKULL);
            assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, if defense { DEF } else { ATT });
            assert!(in_grave(&d, 0, BATTLE_OX));
            // It was the turn's Normal Summon.
            assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
            // The next one is asked about again.
            next_turn(&mut d, Phase::Main1);
            next_turn(&mut d, Phase::Main1);
            let a = summon_action(&d, SILVER_FANG);
            d.apply(a).unwrap();
            assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }));
        }
        // Not a Set, and not the opponent's.
        let mut d = duel_with(&[sigil], &[], &[SILVER_FANG]);
        d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
        finish(&mut d, &[], false);
        assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, SET);
        over_to_them(&mut d, &[SILVER_FANG]);
        let a = summon_action(&d, SILVER_FANG);
        d.apply(a).unwrap();
        assert!(!matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }));
    }
}

#[test]
fn labyrinth_bastion_heals_half_the_turns_battle_damage() {
    let mut d = duel_with(&["labyrinth_bastion"], &[], &[]);
    place(&mut d, 0, 0, MYSTICAL_ELF, DEF); // DEF 2600
    place(&mut d, 0, 1, BATTLE_OX, ATT);
    assert_eq!(stats(&d, 0, 0), (800, 2600));
    to_phase(&mut d, Phase::Battle);
    for z in 0..2 {
        d.apply(Action::Attack { attacker: z, target: AttackTarget::Direct }).unwrap();
        finish(&mut d, &[], false);
    }
    let lp = d.players[0].lp;
    assert_eq!(d.players[1].lp, 8000 - 2600 - 1700);
    on_to(&mut d, Phase::End, &[], true);
    assert_eq!(d.players[0].lp, lp + 2150);
    // Not in the opponent's End Phase, nor the next turn without damage.
    next_turn(&mut d, Phase::End);
    next_turn(&mut d, Phase::End);
    assert_eq!(d.players[0].lp, lp + 2150);
}

// ---------------------------------------------------------------- phases

#[test]
fn dimensional_sovereign_banishes_and_brings_back() {
    let mut d = duel_with(&["dimensional_sovereign"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    d.players[0].banished.clear();
    d.players[1].banished = vec![RAIGEKI].into();
    d.players[1].graveyard = vec![DARK_HOLE].into();
    assert_eq!(atk(&d, 0, 0), 1300, "either player's, any card");
    on_to(&mut d, Phase::Battle, &[], true);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    finish(&mut d, &[DARK_HOLE], true);
    assert!(d.players[1].graveyard.is_empty());
    assert_eq!(atk(&d, 0, 0), 1400);
    d.players[0].banished = vec![BATTLE_OX, POT_OF_GREED].into();
    on_to(&mut d, Phase::End, &[BATTLE_OX], true);
    assert_eq!(monsters(&d, 0), [SILVER_FANG, BATTLE_OX]);
    // The Standby Phase: 1 card from the Deck.
    next_turn(&mut d, Phase::Main1);
    let (deck, out) = (d.players[0].deck.len(), d.players[0].banished.len());
    next_turn(&mut d, Phase::Draw);
    on_to(&mut d, Phase::Main1, &[], true);
    assert_eq!((d.players[0].deck.len(), d.players[0].banished.len()), (deck - 2, out + 1));
}

#[test]
fn undying_legion_raises_the_first_fallen_zombie() {
    let mut d = duel_with(&["undying_legion"], &[], &[DIAN_KETO]);
    place(&mut d, 0, 0, RYU_KOKKI, ATT);
    place(&mut d, 0, 1, PATRICIAN, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (3600, 3200));
    let lp = d.players[0].lp;
    activate(&mut d, DIAN_KETO, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(d.players[0].lp, lp + 500, "halved");
    // Both destroyed: only the first comes back, as the Battle Phase ends.
    over_to_them(&mut d, &[]);
    for z in 0..2 {
        place(&mut d, 1, z, BEWD, ATT);
        d.players[1].monsters[z].as_mut().unwrap().turn_boost = Some((3000, 0, d.turn));
    }
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    finish(&mut d, &[], true);
    assert!(in_grave(&d, 0, RYU_KOKKI) && monsters(&d, 0) == [PATRICIAN]);
    attack_monster(&mut d, 1, 1);
    finish(&mut d, &[], true);
    assert!(monsters(&d, 0).is_empty());
    d.apply(Action::NextPhase).unwrap();
    finish(&mut d, &[], true);
    assert_eq!(monsters(&d, 0), [RYU_KOKKI]);
    assert!(in_grave(&d, 0, PATRICIAN));
    // And the other in its player's Standby Phase, in Attack Position.
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0).len(), 2);
    let z = zone_of(&d, 0, PATRICIAN);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, ATT);
}

// ----------------------------------------------------------- Trap Monsters

fn use_set(d: &mut Duel, zone: usize) {
    let source = CardRef::spell_trap(0, zone);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source)).expect("it can be activated");
    d.apply(a).unwrap();
}

#[test]
fn living_traps_guards_them_and_sets_another() {
    for yes in [true, false] {
        let mut d = duel_with(&["living_traps"], &[], &[]);
        d.players[0].deck = vec![SILVER_FANG, ZOMA, METAL_REFLECT_SLIME, SILVER_FANG].into();
        set_trap(&mut d, 0, 0, METAL_REFLECT_SLIME);
        set_trap(&mut d, 0, 1, METAL_REFLECT_SLIME);
        use_set(&mut d, 0);
        finish(&mut d, &[], yes);
        let z = zone_of(&d, 0, METAL_REFLECT_SLIME);
        assert_eq!(stats(&d, 0, z), (600, 3600));
        // A different one: Zoma, not another Slime.
        let set: Vec<CardId> = d.players[0].spell_traps.iter().flatten().map(|f| f.card).collect();
        assert_eq!(set.contains(&ZOMA), yes);
        // Only the first time, taken or not.
        use_set(&mut d, 1);
        finish(&mut d, &[], true);
        assert_eq!(monsters(&d, 0).len(), 2);
        assert_eq!(d.players[0].spell_traps.iter().flatten().count(), usize::from(yes));
        // The opponent's Spells don't destroy them; its player's do.
        place(&mut d, 0, 4, BATTLE_OX, ATT);
        over_to_them(&mut d, &[RAIGEKI]);
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 0), [METAL_REFLECT_SLIME; 2]);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![DARK_HOLE].into();
        activate(&mut d, DARK_HOLE, vec![]);
        finish(&mut d, &[], false);
        assert!(monsters(&d, 0).is_empty());
    }
}

// ----------------------------------------------------- Harpies and Ninjas

#[test]
fn harpie_nest_spares_all_of_them_once_a_turn() {
    // Two copies share the use.
    for sigils in [&["harpie_lady_sisters_nest"][..], &["harpie_lady_sisters_nest", "harpie_lady_sisters_nest"][..]] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, HARPIE, ATT);
        place(&mut d, 0, 1, HARPIE, ATT);
        place(&mut d, 0, 2, BATTLE_OX, ATT);
        assert_eq!(atk(&d, 0, 0), 1300 + 800 * sigils.len() as i32);
        over_to_them(&mut d, &[RAIGEKI, RAIGEKI]);
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 0), [HARPIE, HARPIE]);
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert!(monsters(&d, 0).is_empty());
    }
    // In battle, which uses it up for effects too; the damage is dealt.
    let mut d = duel_with(&["harpie_lady_sisters_nest"], &[], &[]);
    place(&mut d, 0, 0, HARPIE, ATT);
    over_to_them(&mut d, &[RAIGEKI]);
    place(&mut d, 1, 0, BEWD, ATT);
    let lp = d.players[0].lp;
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    finish(&mut d, &[], false);
    assert_eq!((monsters(&d, 0), d.players[0].lp), (vec![HARPIE], lp - 900));
    on_to(&mut d, Phase::Main2, &[], false);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn harpie_nest_brings_the_pet_dragon_and_the_ladies() {
    let mut d = duel_with(&["harpie_lady_sisters_nest"], &[], &[]);
    d.players[0].deck = [vec![SILVER_FANG; 10], vec![HARPIE, HARPIE, HARPIE, PET_DRAGON, SILVER_FANG]].concat().into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [PET_DRAGON]);
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, ATT);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == HARPIE).count(), 3);
}

#[test]
fn substitution_jutsu_swaps_the_targeted_ninja() {
    for yes in [true, false] {
        let mut d = duel_with(&["substitution_jutsu"], &[], &[]);
        place(&mut d, 0, 0, SASUKE, ATT);
        d.players[0].deck = vec![SILVER_FANG, ARMED_NINJA, SASUKE, SILVER_FANG].into();
        over_to_them(&mut d, &[CHANGE_OF_HEART]);
        activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(0, 0)]);
        finish(&mut d, &[], yes);
        if !yes {
            assert_eq!(monsters(&d, 1), [SASUKE]);
            continue;
        }
        assert!(monsters(&d, 1).is_empty());
        // Not another Sasuke, from the Deck or the one just returned.
        assert_eq!(monsters(&d, 0), [ARMED_NINJA]);
        assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, SET);
        assert!(d.players[0].hand.contains(&SASUKE));
    }
    // With no other Ninja, it is only returned.
    let mut d = duel_with(&["substitution_jutsu"], &[], &[]);
    place(&mut d, 0, 0, SASUKE, ATT);
    over_to_them(&mut d, &[CHANGE_OF_HEART]);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(0, 0)]);
    finish(&mut d, &[], true);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    assert!(d.players[0].hand.contains(&SASUKE));
}

// --------------------------------------------------------- the opponent's

#[test]
fn copycat_mirror_copies_a_summoned_monster_once_a_turn() {
    let mut d = duel_with(&["copycat_mirror"], &[], &[]);
    over_to_them(&mut d, &[SUMMONED_SKULL]);
    place(&mut d, 1, 0, BATTLE_OX, ATT);
    let a = summon_action(&d, SUMMONED_SKULL);
    d.apply(a).unwrap();
    finish(&mut d, &[], true);
    assert_eq!((monsters(&d, 0), monsters(&d, 1)), (vec![SUMMONED_SKULL], vec![SUMMONED_SKULL]));
    // It is a card: destroyed, it goes to its player's GY.
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    finish(&mut d, &[], true);
    assert!(in_grave(&d, 0, SUMMONED_SKULL) && in_grave(&d, 1, SUMMONED_SKULL));
    // Not a Set, and not if its player says no.
    over_to_them(&mut d, &[SILVER_FANG]);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    finish(&mut d, &[], true);
    assert!(monsters(&d, 0).is_empty());
    next_turn(&mut d, Phase::Main1);
    over_to_them(&mut d, &[SILVER_FANG]);
    let a = summon_action(&d, SILVER_FANG);
    d.apply(a).unwrap();
    finish(&mut d, &[], false);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn royal_guard_negates_and_locks_the_name() {
    // Two copies negate once.
    for sigils in [&["royal_guard"][..], &["royal_guard", "royal_guard"][..]] {
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, BEWD, ATT);
        over_to_them(&mut d, &[RAIGEKI, RAIGEKI, DARK_HOLE]);
        activate(&mut d, RAIGEKI, vec![]);
        finish(&mut d, &[], false);
        assert_eq!(monsters(&d, 0), [BEWD]);
        let can = |d: &Duel, id: CardId| d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(id)));
        assert!(!can(&d, RAIGEKI) && can(&d, DARK_HOLE));
        // Its player still can.
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![RAIGEKI].into();
        place(&mut d, 1, 0, BATTLE_OX, ATT);
        assert!(can(&d, RAIGEKI));
        // For the rest of the Duel; the next activation isn't negated.
        over_to_them(&mut d, &[RAIGEKI, DARK_HOLE]);
        assert!(!can(&d, RAIGEKI));
        activate(&mut d, DARK_HOLE, vec![]);
        finish(&mut d, &[], false);
        assert!(monsters(&d, 0).is_empty());
    }
    // Control can't be taken.
    let mut d = duel_with(&["royal_guard"], &[], &[]);
    place(&mut d, 0, 0, BEWD, ATT);
    over_to_them(&mut d, &[RAIGEKI, CHANGE_OF_HEART]);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(CHANGE_OF_HEART))));
}

// ---------------------------------------------------------- Equip Spells

/// Equips `n` Rings of Magnetism from the hand to the monster in player 0's zone.
fn arm(d: &mut Duel, zone: usize, n: usize) {
    d.players[0].hand = vec![RING; n].into();
    for _ in 0..n {
        activate(d, RING, vec![CardRef::monster(0, zone)]);
        finish(d, &[], false);
    }
}

fn rings_on(d: &Duel, zone: usize) -> usize {
    d.equips_of(CardRef::monster(0, zone)).len()
}

#[test]
fn inherited_blade_passes_the_equip_spell_on() {
    for yes in [true, false] {
        let mut d = duel_with(&["inherited_blade"], &[], &[]);
        for z in 0..3 {
            place(&mut d, 0, z, [BATTLE_OX, SILVER_FANG, MYSTICAL_ELF][z], ATT);
        }
        arm(&mut d, 0, 1);
        over_to_them(&mut d, &[]);
        place(&mut d, 1, 0, BEWD, ATT);
        place(&mut d, 1, 1, BEWD, ATT);
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        finish(&mut d, &[SILVER_FANG], yes);
        assert_eq!((rings_on(&d, 1), in_grave(&d, 0, RING)), (usize::from(yes), !yes));
        if yes {
            assert_eq!(atk(&d, 0, 1), 700);
            // Once a turn.
            attack_monster(&mut d, 1, 1);
            finish(&mut d, &[], true);
            assert!(in_grave(&d, 0, RING) && rings_on(&d, 2) == 0);
        }
    }
    // Not if it left another way, or there is no other monster.
    let mut d = duel_with(&["inherited_blade"], &[], &[]);
    place(&mut d, 0, 0, BATTLE_OX, ATT);
    arm(&mut d, 0, 1);
    over_to_them(&mut d, &[RAIGEKI]);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], true);
    assert!(in_grave(&d, 0, RING));
}

#[test]
fn legacy_of_the_sword_passes_them_all_on() {
    let mut d = duel_with(&["legacy_of_the_sword"], &[], &[]);
    place(&mut d, 0, 0, BATTLE_OX, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    arm(&mut d, 0, 2);
    assert_eq!((rings_on(&d, 0), atk(&d, 0, 0)), (2, 700));
    // Tributed: "leaves the field".
    d.players[0].hand = vec![SUMMONED_SKULL].into();
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes[..] == [0])).unwrap();
    d.apply(a).unwrap();
    finish(&mut d, &[SILVER_FANG], true);
    assert_eq!((rings_on(&d, 1), atk(&d, 0, 1)), (2, 200));
    // Two of them: a second attack, and no card effect destroys it.
    to_phase(&mut d, Phase::Battle);
    for _ in 0..2 {
        d.players[1].lp = 8000;
        d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
        finish(&mut d, &[], false);
    }
    assert!(attack_options(&d, 1).is_empty());
    over_to_them(&mut d, &[RAIGEKI]);
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 0), [SILVER_FANG]);
}

#[test]
fn legacy_of_the_sword_lets_each_one_stay_in_the_gy() {
    let mut d = duel_with(&["legacy_of_the_sword"], &[], &[]);
    place(&mut d, 0, 0, BATTLE_OX, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    arm(&mut d, 0, 2);
    d.players[0].hand = vec![SUMMONED_SKULL].into();
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes[..] == [0])).unwrap();
    d.apply(a).unwrap();
    let mut picks = 0;
    loop {
        match d.prompt().kind {
            PromptKind::Pick { .. } => {
                picks += 1;
                let a = if picks == 1 { Action::Pass } else { d.legal_actions().into_iter().find(|a| *a != Action::Pass).unwrap() };
                d.apply(a).unwrap();
            }
            PromptKind::ChooseTargets { .. } => {
                let a = d.legal_actions().into_iter().find(|a| *a != Action::Pass).unwrap();
                d.apply(a).unwrap();
            }
            PromptKind::Window { .. } => drop(d.apply(Action::Pass).unwrap()),
            _ => break,
        }
    }
    assert_eq!(picks, 2);
    assert!(in_grave(&d, 0, RING));
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 1);
}
