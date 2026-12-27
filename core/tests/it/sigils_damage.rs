//! What sigils and curses change about damage and LP, and the one order they
//! do it in (rules `order-of-damage-changes`, `order-of-lp-gains`,
//! `order-of-lp-costs`).

use duel_core::state::FieldCard;
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200
const AXE_RAIDER: CardId = 48305365; // EARTH warrior 1700/1150
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend L6 2500/1200
const FLAME_SWORDSMAN: CardId = 45231177; // Fusion 1800/1600
const MYSTICAL_ELF: CardId = 15025844; // LIGHT 800/2000
const VASSAL: CardId = 99690140; // 700/500, effect damage
const OBELISK: CardId = 10000000;
const DANCING_FAIRY: CardId = 90925163; // 1000 LP in Defense Position
const TERRORKING: CardId = 35975813; // 2000 ATK, 800 LP
const PANDEMONIUM: CardId = 94585852;
const SANCTUARY: CardId = 56433456;
const HINOTAMA: CardId = 46130346; // 500 damage
const DIAN_KETO: CardId = 84257639; // 1000 LP
const PREMATURE_BURIAL: CardId = 70828912; // 800 LP
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;
const DARK_ROOM: CardId = 85562745;
const SIMOCHI: CardId = 40633297;
const FIRE_PRINCESS: CardId = 64752646;
const SANGAN: CardId = 26202165;
const MAN_EATER_BUG: CardId = 54652250;
const TRAP_HOLE: CardId = 4206964;
const DES_WOMBAT: CardId = 9637706; // no effect damage for its controller
const JACK: CardId = 90876561; // L5, a Knight

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// How both players' LP change in `f`.
fn change(d: &mut Duel, f: impl FnOnce(&mut Duel)) -> (i32, i32) {
    let was = [d.players[0].lp, d.players[1].lp];
    f(d);
    (d.players[0].lp - was[0], d.players[1].lp - was[1])
}

/// The LP changes as player 0 plays the card.
fn plays(d: &mut Duel, id: CardId) -> (i32, i32) {
    change(d, |d| {
        activate(d, id, vec![]);
        run(d);
    })
}

fn play(mine: &[&str], theirs: &[&str], id: CardId) -> (i32, i32) {
    plays(&mut duel_with(mine, theirs, &[id]), id)
}

/// The LP changes as player 0's `a` attacks player 1's `b`.
fn fight(mine: &[&str], theirs: &[&str], a: CardId, b: (CardId, Position)) -> (i32, i32) {
    let mut d = duel_with(mine, theirs, &[]);
    place(&mut d, 0, 0, a, ATT);
    place(&mut d, 1, 0, b.0, b.1);
    attacks(&mut d)
}

fn attacks(d: &mut Duel) -> (i32, i32) {
    to_phase(d, Phase::Battle);
    change(d, |d| {
        attack_monster(d, 0, 0);
        run(d);
    })
}

fn can_activate(d: &Duel, id: CardId) -> bool {
    !options_at(d, hand_ref(d, 0, id)).is_empty()
}

// ---------------------------------------------------------- battle damage

#[test]
fn battle_damage_is_multiplied_and_rounded_down_once() {
    let hit = |mine: &[&str], theirs: &[&str]| fight(mine, theirs, AXE_RAIDER, (CELTIC, ATT)).1; // 300
    assert_eq!(hit(&["battle_proficiency"], &[]), -450);
    assert_eq!(hit(&["duelists_wager"], &[]), -450);
    assert_eq!(hit(&[], &["duelists_wager"]), -450, "either player's");
    assert_eq!(hit(&["defense_proficiency"], &[]), -150);
    assert_eq!(hit(&[], &["defense_proficiency"]), -150);
    assert_eq!(hit(&[], &["hollow_chalice"]), -450);
    assert_eq!(hit(&[], &["retribution_ward"]), -150);
    // 300 x 3/2 x 3/2 x 3/2 = 1012.5.
    assert_eq!(hit(&["battle_proficiency", "battle_proficiency", "duelists_wager"], &[]), -1012);
    // The curses' own rounding, after: 1012 / 2, 1012 / 3.
    assert_eq!(hit(&["battle_proficiency", "battle_proficiency", "duelists_wager", "mercy"], &[]), -506);
    assert_eq!(hit(&["battle_proficiency", "battle_proficiency", "duelists_wager", "mercy+"], &[]), -337);
    assert_eq!(hit(&[], &["exposed"]), -450);
    assert_eq!(hit(&[], &["exposed+"]), -600);
    // Not the damage the holder takes.
    assert_eq!(hit(&[], &["battle_proficiency"]), -300);
    assert_eq!(hit(&["exposed"], &[]), -300);
}

#[test]
fn bedrock_doubles_for_a_defense_position_earth_monster() {
    // Mystical Elf isn't EARTH; Celtic (DEF 1200) is, attacked by a 800 ATK.
    let hit = |theirs: &[&str], b: CardId| fight(&[], theirs, MYSTICAL_ELF, (b, DEF)).0;
    assert_eq!(hit(&[], CELTIC), -400);
    assert_eq!(hit(&["bedrock"], CELTIC), -800);
    assert_eq!(hit(&["bedrock", "bedrock"], CELTIC), -1600);
    assert_eq!(hit(&["bedrock"], MYSTICAL_ELF), -1200, "a LIGHT monster");
}

#[test]
fn straw_doll_stops_the_first_battle_damage_of_the_opponents_turn() {
    let mut d = duel_with(&[], &["straw_doll"], &[]);
    for z in 0..2 {
        place(&mut d, 0, z, AXE_RAIDER, ATT);
        place(&mut d, 1, z, CELTIC, ATT);
    }
    assert_eq!(attacks(&mut d), (0, 0));
    assert!(d.players[1].monsters[0].is_none(), "the battle is as it was");
    let second = change(&mut d, |d| {
        attack_monster(d, 1, 1);
        run(d);
    });
    assert_eq!(second, (0, -300));
    // Not in its holder's own turn.
    assert_eq!(fight(&["straw_doll"], &[], CELTIC, (AXE_RAIDER, ATT)), (-300, 0));
}

#[test]
fn piercing_sigils() {
    let hit = |mine: &[&str], a: CardId| fight(mine, &[], a, (SILVER_FANG, DEF)).1;
    assert_eq!(hit(&[], AXE_RAIDER), 0);
    assert_eq!(hit(&["lancer_spear"], AXE_RAIDER), -900);
    assert_eq!(hit(&["feral_instinct"], AXE_RAIDER), 0, "a Warrior");
    assert_eq!(hit(&["feral_instinct"], SILVER_FANG), -700, "with its 300 ATK");
    let mut d = duel_with(&["feral_instinct"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    assert_eq!(atk(&d, 0, 0), 1200);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(atk(&d, 0, 0), 1500);
    to_phase(&mut d, Phase::Main2);
    assert_eq!(atk(&d, 0, 0), 1200);
}

#[test]
fn scorching_strikes_makes_battle_damage_effect_damage() {
    let hit = |mine: &[&str], theirs: &[&str]| fight(mine, theirs, AXE_RAIDER, (CELTIC, ATT)).1;
    assert_eq!(hit(&["scorching_strikes"], &[]), -150);
    assert_eq!(hit(&["scorching_strikes", "scorching_strikes"], &[]), -150, "halved once");
    assert_eq!(hit(&["scorching_strikes", "battle_proficiency"], &[]), -150, "no battle damage to raise");
    assert_eq!(hit(&["scorching_strikes", "burn_proficiency"], &[]), -225);
    assert_eq!(hit(&["scorching_strikes", "damage_echo"], &[]), -350);
    assert_eq!(hit(&["scorching_strikes"], &["life_shield"]), 0);
    assert_eq!(hit(&["scorching_strikes", "reversed_remedy"], &[]), -150, "never LP");
    assert_eq!(hit(&["scorching_strikes", "effect_reverser"], &[]), -150);
    // The damage its holder takes stays battle damage.
    assert_eq!(fight(&["scorching_strikes"], &[], CELTIC, (AXE_RAIDER, ATT)), (-300, 0));
}

#[test]
fn a_vassals_damage_is_no_battle_damage() {
    let hit = |mine: &[&str]| {
        let mut d = duel_with(mine, &[], &[]);
        place(&mut d, 0, 0, VASSAL, ATT);
        to_phase(&mut d, Phase::Battle);
        change(&mut d, |d| {
            d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
            run(d);
        })
    };
    assert_eq!(hit(&["battle_proficiency"]), (0, -700));
    assert_eq!(hit(&["scorching_strikes"]), (0, -700));
    assert_eq!(hit(&["burn_proficiency"]), (0, -1050));
    assert_eq!(hit(&["reversed_remedy"]), (0, 700));
}

// ---------------------------------------------------------- effect damage

#[test]
fn effect_damage_goes_through_every_step_in_order() {
    let burn = |mine: &[&str], theirs: &[&str]| play(mine, theirs, HINOTAMA); // 500
    assert_eq!(burn(&["burn_proficiency"], &[]), (0, -750));
    assert_eq!(burn(&[], &["burn_proficiency"]), (0, -500), "what its holder inflicts");
    assert_eq!(burn(&[], &["defense_proficiency"]), (0, -250));
    assert_eq!(burn(&[], &["hollow_chalice"]), (0, -750));
    assert_eq!(burn(&[], &["life_shield"]), (0, -100));
    assert_eq!(burn(&[], &["life_shield", "life_shield"]), (0, 0));
    // 750 - 400: the multipliers are first.
    assert_eq!(burn(&["burn_proficiency"], &["life_shield"]), (0, -350));
    // The curse is last: (750 - 400) / 2.
    assert_eq!(burn(&["burn_proficiency", "fireproof_vest"], &["life_shield"]), (0, -175));
    assert_eq!(burn(&["fireproof_vest+"], &[]), (0, 0));
}

#[test]
fn damage_echo_answers_each_damage_but_not_an_echo() {
    assert_eq!(play(&["damage_echo"], &[], HINOTAMA), (0, -700));
    assert_eq!(play(&["damage_echo", "damage_echo"], &[], HINOTAMA), (0, -900));
    assert_eq!(play(&["damage_echo", "scorched_hourglass"], &[], HINOTAMA), (0, -1200));
    assert_eq!(play(&[], &["damage_echo"], HINOTAMA), (0, -500), "the damage I inflict");
    assert_eq!(play(&["damage_echo"], &["life_shield"], HINOTAMA), (0, -100));
    // Dark Room of Nightmare answers the Spell, and Damage Echo Dark Room;
    // Dark Room doesn't answer Damage Echo.
    let mut d = duel_with(&["damage_echo"], &[], &[HINOTAMA]);
    up(&mut d, 0, 0, DARK_ROOM);
    assert_eq!(plays(&mut d, HINOTAMA), (0, -500 - 200 - 300 - 200));
    // The Hourglass in the Standby Phase isn't answered by itself.
    let mut d = duel_with(&["scorched_hourglass"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (0, -500));
}

#[test]
fn fire_extinguisher_stops_a_cards_first_effect_damage_each_turn() {
    let mut d = duel_with(&[], &["fire_extinguisher"], &[HINOTAMA, HINOTAMA]);
    assert_eq!(plays(&mut d, HINOTAMA), (0, 0));
    assert_eq!(plays(&mut d, HINOTAMA), (0, -500));
    // Not a sigil's: that is left for the card.
    let mut d = duel_with(&["scorched_clock"], &["fire_extinguisher"], &[]);
    next_turn(&mut d, Phase::Main1);
    let hit = change(&mut d, |d| next_turn(d, Phase::Main1));
    assert_eq!(hit.1, -400);
    d.players[0].hand = vec![HINOTAMA].into();
    assert_eq!(plays(&mut d, HINOTAMA), (0, 0));
}

#[test]
fn retribution_ward_inflicts_what_it_takes_off() {
    assert_eq!(play(&[], &["retribution_ward"], HINOTAMA), (-400, -100));
    // Two Wards that face each other: 400 comes back once.
    assert_eq!(play(&["retribution_ward"], &["retribution_ward"], HINOTAMA), (-400, -100));
    assert_eq!(play(&["life_shield"], &["retribution_ward"], HINOTAMA), (0, -100));
    // Nothing the holder pays back when no damage would be taken.
    assert_eq!(play(&["reversed_remedy"], &["retribution_ward"], HINOTAMA), (0, 500));
    // What is left takes the last LP: it is lost before the Ward inflicts.
    let mut d = duel_with(&[], &["retribution_ward"], &[HINOTAMA]);
    (d.players[0].lp, d.players[1].lp) = (300, 100);
    plays(&mut d, HINOTAMA);
    assert_eq!((d.players[0].lp, d.result), (300, Some(DuelResult::Win { winner: 0, reason: WinReason::LifePoints })));
}

#[test]
fn doomsday_clock_strikes_harder_and_with_what_it_stopped() {
    let mut d = duel_with(&["doomsday_clock"], &[], &[]);
    let strike = |d: &mut Duel| {
        let hit = change(d, |d| next_turn(d, Phase::Main1));
        next_turn(d, Phase::Main1);
        hit
    };
    assert_eq!(strike(&mut d), (0, -300));
    assert_eq!(strike(&mut d), (0, -400));
    // The opponent's Hinotama in my turn is stopped once, and comes back.
    let mut d = duel_with(&[], &["doomsday_clock"], &[HINOTAMA, HINOTAMA]);
    assert_eq!(d.players[0].lp, 7700, "my first Standby Phase");
    assert_eq!(plays(&mut d, HINOTAMA), (0, 0));
    assert_eq!(plays(&mut d, HINOTAMA), (0, -500));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (-900, 0));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (-500, 0), "only the next one");
    // A strike that is stopped spends what was stored, and isn't counted.
    let mut d = duel_with(&[], &["doomsday_clock"], &[HINOTAMA]);
    assert_eq!(plays(&mut d, HINOTAMA), (0, 0));
    place(&mut d, 0, 0, DES_WOMBAT, DEF);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (0, 0));
    d.players[0].monsters[0] = None;
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (-400, 0));
}

// --------------------------------------------------------------- LP gains

#[test]
fn lp_gains_are_stopped_halved_or_damage() {
    assert_eq!(play(&["no_recovery"], &[], DIAN_KETO), (500, 0));
    assert_eq!(play(&["no_recovery+"], &[], DIAN_KETO), (0, 0));
    assert_eq!(play(&["zombies_bargain"], &[], DIAN_KETO), (0, 0));
    assert_eq!(play(&["reversed_remedy"], &[], DIAN_KETO), (-1000, 0));
    // No gain at all, so nothing to turn into damage.
    assert_eq!(play(&["zombies_bargain", "reversed_remedy"], &[], DIAN_KETO), (0, 0));
    // Damage now: Withered Hope is for LP, Life Shield for damage.
    assert_eq!(play(&["reversed_remedy", "no_recovery"], &[], DIAN_KETO), (-1000, 0));
    assert_eq!(play(&["reversed_remedy", "life_shield"], &[], DIAN_KETO), (-600, 0));
    // The echo is halved on its own.
    assert_eq!(play(&["healing_echo", "no_recovery"], &[], DIAN_KETO), (600, 0));
    let mut d = duel_with(&["life_shield"], &[], &[DIAN_KETO]);
    up(&mut d, 1, 0, SIMOCHI);
    assert_eq!(plays(&mut d, DIAN_KETO), (-600, 0));
    // Simochi's damage isn't turned back.
    let mut d = duel_with(&["reversed_remedy"], &[], &[DIAN_KETO]);
    up(&mut d, 1, 0, SIMOCHI);
    assert_eq!(plays(&mut d, DIAN_KETO), (-1000, 0));
}

#[test]
fn reversed_remedy_and_effect_reverser_cancel_out() {
    for who in [["reversed_remedy"], ["effect_reverser"]] {
        assert_eq!(play(&who, &[], HINOTAMA), (0, 500));
        assert_eq!(play(&[], &who, HINOTAMA), (0, 500), "for both players");
        assert_eq!(play(&who, &[], DIAN_KETO), (-1000, 0));
    }
    assert_eq!(play(&["reversed_remedy", "effect_reverser"], &[], HINOTAMA), (0, -500));
    assert_eq!(play(&["reversed_remedy", "effect_reverser"], &[], DIAN_KETO), (1000, 0));
    // Several Remedies are one.
    assert_eq!(play(&["reversed_remedy"], &["reversed_remedy"], HINOTAMA), (0, 500));
    // As much LP as the damage was: not raised, and not halved by the curse.
    assert_eq!(play(&["reversed_remedy", "burn_proficiency"], &["no_recovery"], HINOTAMA), (0, 500));
    assert_eq!(play(&["reversed_remedy"], &["zombies_bargain"], HINOTAMA), (0, 0));
    // Amplified: only what its holder does to their opponent.
    assert_eq!(play(&["effect_reverser+"], &[], HINOTAMA), (0, 500));
    assert_eq!(play(&["effect_reverser+"], &[], DIAN_KETO), (1000, 0));
    assert_eq!(play(&[], &["effect_reverser+"], HINOTAMA), (0, -500));
    assert_eq!(play(&[], &["effect_reverser+"], DIAN_KETO), (1000, 0));
}

#[test]
fn two_fire_princesses_under_reversed_remedy_end() {
    let mut d = duel_with(&["reversed_remedy"], &[], &[HINOTAMA]);
    place(&mut d, 0, 0, FIRE_PRINCESS, ATT);
    place(&mut d, 1, 0, FIRE_PRINCESS, ATT);
    // 500 LP for the opponent; their Princess's 500 damage is LP for me.
    assert_eq!(plays(&mut d, HINOTAMA), (500, 500));
}

#[test]
fn sanctuary_hymn_answers_a_fairy_monsters_lp() {
    let gain = |field: Option<CardId>| {
        let mut d = duel_with(&["sanctuary_hymn"], &[], &[DIAN_KETO]);
        d.players[0].field_zone = field.map(|c| FieldCard::new(c, ATT, 0));
        place(&mut d, 0, 0, DANCING_FAIRY, DEF);
        let spell = plays(&mut d, DIAN_KETO);
        next_turn(&mut d, Phase::Main1);
        (spell, change(&mut d, |d| next_turn(d, Phase::Main1)))
    };
    assert_eq!(gain(Some(SANCTUARY)), ((1000, 0), (1000, -1000)));
    assert_eq!(gain(None), ((1000, 0), (1000, 0)));
}

// --------------------------------------------------------------- LP costs

#[test]
fn the_jammers_and_the_idol_ask_lp_to_activate() {
    assert_eq!(play(&["spell_jammer"], &[], HINOTAMA), (-300, -500));
    assert_eq!(play(&["spell_jammer+"], &[], HINOTAMA), (-600, -500));
    assert_eq!(play(&["trapbound_idol"], &[], HINOTAMA), (-300, -500));
    assert_eq!(play(&["trapbound_idol", "spell_jammer"], &[], HINOTAMA), (-600, -500));
    assert_eq!(play(&["trap_jammer", "monster_jammer"], &[], HINOTAMA), (0, -500));
    assert_eq!(play(&[], &["spell_jammer"], HINOTAMA), (0, -500), "its holder's only");
    // Each is a payment.
    assert_eq!(play(&["suns_judgment", "trapbound_idol", "spell_jammer"], &[], POT_OF_GREED), (-600, -300));
    // Not without the LP, for it and the card's own cost together.
    let mut d = duel_with(&["spell_jammer"], &[], &[POT_OF_GREED, PREMATURE_BURIAL]);
    d.players[0].graveyard.push(SILVER_FANG.into());
    for (lp, pot, burial) in [(1100, true, true), (1099, true, false), (300, true, false), (299, false, false)] {
        d.players[0].lp = lp;
        assert_eq!((can_activate(&d, POT_OF_GREED), can_activate(&d, PREMATURE_BURIAL)), (pot, burial), "{lp} LP");
    }
}

#[test]
fn trap_and_monster_jammers() {
    // A Trap answers a Summon: Trap Hole.
    let mut d = duel_with(&[], &["trap_jammer"], &[AXE_RAIDER]);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    let paid = change(&mut d, |d| {
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        assert!(respond(d, CardRef::new(1, Location::SpellTrap, 0), |_| true));
        run(d);
    });
    assert_eq!(paid, (0, -300));
    assert!(in_grave(&d, 0, AXE_RAIDER));
    // A mandatory monster effect costs too; without the LP it does nothing.
    for (lp, lost, destroyed) in [(8000, -300, true), (200, 0, false)] {
        let mut d = duel_with(&["monster_jammer"], &[], &[]);
        d.players[0].lp = lp;
        place(&mut d, 0, 0, MAN_EATER_BUG, Position::FaceDownDefense);
        place(&mut d, 1, 0, CELTIC, ATT);
        let paid = change(&mut d, |d| {
            d.apply(Action::FlipSummon { zone: 0 }).unwrap();
            run(d);
        });
        assert_eq!(paid, (lost, 0));
        // Its first target is itself.
        assert_eq!(in_grave(&d, 0, MAN_EATER_BUG), destroyed);
    }
}

#[test]
fn reversed_remedy_gives_the_lp_a_cost_would_take() {
    let mut d = duel_with(&["reversed_remedy", "suns_judgment"], &[], &[PREMATURE_BURIAL]);
    d.players[0].graveyard.push(SILVER_FANG.into());
    d.players[0].lp = 100;
    assert_eq!(plays_on(&mut d, PREMATURE_BURIAL), (800, 0), "never short of LP, and nothing is paid");
    assert_eq!(play(&["reversed_remedy", "spell_jammer"], &[], POT_OF_GREED), (300, 0));
    // Effect Reverser leaves costs alone.
    assert_eq!(play(&["effect_reverser", "spell_jammer"], &[], POT_OF_GREED), (-300, 0));
}

#[test]
fn a_field_spell_activated_from_the_deck_costs_the_jammers_lp() {
    let standby = |lp: i32| {
        let mut d = duel_with(&["heavenly_court", "spell_jammer"], &[], &[]);
        d.players[0].deck = vec![SILVER_FANG, SANCTUARY, SILVER_FANG, SILVER_FANG].into();
        next_turn(&mut d, Phase::Draw);
        d.players[0].lp = lp;
        next_turn(&mut d, Phase::Main1);
        (d.players[0].lp, d.players[0].field_zone.as_ref().map(|f| f.card))
    };
    assert_eq!(standby(1000), (700, Some(SANCTUARY)));
    assert_eq!(standby(200), (200, Some(SANCTUARY)), "placed, not activated");
}

/// [`plays`], with the first target there is.
fn plays_on(d: &mut Duel, id: CardId) -> (i32, i32) {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().next().expect("it can be activated");
    change(d, |d| {
        d.apply(Action::Activate { source, targets }).unwrap();
        run(d);
    })
}

#[test]
fn lp_paid_comes_back() {
    let burial = |mine: &[&str]| {
        let mut d = duel_with(mine, &[], &[PREMATURE_BURIAL, PREMATURE_BURIAL]);
        d.players[0].graveyard = vec![SILVER_FANG, CELTIC].into();
        (plays_on(&mut d, PREMATURE_BURIAL), plays_on(&mut d, PREMATURE_BURIAL))
    };
    assert_eq!(burial(&["this_life_is_mine"]), ((0, 0), (-800, 0)));
    assert_eq!(burial(&["solar_covenant"]), ((0, -400), (-400, -400)));
    assert_eq!(burial(&["demonic_pact"]), ((-800, 0), (-800, 0)), "no \"Archfiend\" card");
}

#[test]
fn archfiend_costs_paid_or_prevented_come_back() {
    let standby = |mine: &[&str], pandemonium: bool, pay: bool| {
        let mut d = duel_with(mine, &[], &[]);
        place(&mut d, 0, 0, TERRORKING, ATT);
        if pandemonium {
            d.players[0].field_zone = Some(FieldCard::new(PANDEMONIUM, ATT, 0));
        }
        next_turn(&mut d, Phase::Main1);
        change(&mut d, |d| {
            while !(d.turn_player == 0 && d.phase == Phase::Main1) {
                let a = match d.prompt().kind {
                    PromptKind::Ask { .. } => Action::Answer { yes: pay },
                    PromptKind::Idle if d.phase == Phase::End => Action::EndTurn,
                    PromptKind::Idle => Action::NextPhase,
                    PromptKind::Window { .. } => Action::Pass,
                    _ => {
                        use_trigger(d);
                        continue;
                    }
                };
                d.apply(a).unwrap();
            }
        })
        .0
    };
    assert_eq!(standby(&["demonic_pact"], false, false), -400);
    assert_eq!(standby(&["demonic_pact"], true, false), 400);
    assert_eq!(standby(&["demonic_pact"], true, true), -400, "paid anyway");
    assert_eq!(standby(&["terrorking_magnus"], false, false), 800);
    assert_eq!(standby(&["terrorking_magnus"], true, false), 1600);
    let mut d = duel_with(&["terrorking_magnus"], &[], &[]);
    place(&mut d, 0, 0, TERRORKING, ATT);
    assert_eq!(atk(&d, 0, 0), 2400, "itself counts");
    place(&mut d, 0, 1, TERRORKING, ATT);
    assert_eq!(atk(&d, 0, 0), 2800);
}

// ---------------------------------------------------------------- answers

#[test]
fn anime_rule_2_burns_for_what_you_destroy_by_effect() {
    let mut d = duel_with(&["anime_rule_2"], &[], &[DARK_HOLE]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, AXE_RAIDER, ATT);
    assert_eq!(plays(&mut d, DARK_HOLE), (0, -1550), "one damage for both, not my own monster");
    // Not theirs, not by battle, and no direct attack.
    let mut d = duel_with(&[], &["anime_rule_2"], &[DARK_HOLE]);
    place(&mut d, 1, 0, CELTIC, ATT);
    assert_eq!(plays(&mut d, DARK_HOLE), (0, 0));
    assert_eq!(fight(&["anime_rule_2"], &[], AXE_RAIDER, (CELTIC, ATT)), (0, -300));
    let mut d = duel_with(&["anime_rule_2"], &[], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty());
}

#[test]
fn vampiric_contact_gains_and_loses_by_battle() {
    assert_eq!(fight(&["vampiric_contact"], &[], AXE_RAIDER, (CELTIC, ATT)), (500, -300));
    assert_eq!(fight(&["vampiric_contact"], &[], CELTIC, (AXE_RAIDER, ATT)), (-300 - 1400, 0));
    assert_eq!(fight(&["vampiric_contact"], &[], CELTIC, (CELTIC, ATT)), (500 - 1400, 0));
}

#[test]
fn heartstrings_follows_the_lp() {
    let mut d = duel_with(&["heartstrings"], &[], &[DIAN_KETO, PREMATURE_BURIAL]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    d.players[0].graveyard.push(SILVER_FANG.into());
    plays(&mut d, DIAN_KETO);
    assert_eq!(stats(&d, 0, 0), (3000, 1700));
    plays_on(&mut d, PREMATURE_BURIAL);
    assert_eq!(stats(&d, 0, 0), (2600, 1300), "a cost is LP lost");
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (-500, 0));
    assert_eq!(stats(&d, 0, 0), (2350, 1050), "for good");
}

#[test]
fn dark_rulers_court_grows_and_calls_a_fiend() {
    let mut d = duel_with(&["dark_rulers_court"], &[], &[PREMATURE_BURIAL, DARK_HOLE]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    d.players[0].graveyard.push(SILVER_FANG.into());
    assert_eq!(atk(&d, 0, 0), 3100);
    plays_on(&mut d, PREMATURE_BURIAL);
    assert_eq!(atk(&d, 0, 0), 3400);
    d.players[0].deck = vec![SILVER_FANG, SANGAN, SILVER_FANG].into();
    activate(&mut d, DARK_HOLE, vec![]);
    for _ in 0..10 {
        run(&mut d);
        if let Some(a) = d.legal_actions().into_iter().find(|a| matches!(a, Action::Answer { yes: true } | Action::Pick { .. })) {
            d.apply(a).unwrap();
        }
    }
    assert_eq!(monsters(&d, 0), [SANGAN]);
}

#[test]
fn quiet_library_and_sun_gods_ascension() {
    for attack in [false, true] {
        let mut d = duel_with(&["quiet_library"], &[], &[]);
        place(&mut d, 0, 0, AXE_RAIDER, ATT);
        place(&mut d, 1, 0, CELTIC, ATT);
        if attack {
            attacks(&mut d);
        }
        assert_eq!(change(&mut d, |d| to_phase(d, Phase::End)).0, if attack { 0 } else { 250 });
    }
    let mut d = duel_with(&["sun_gods_ascension"], &[], &[DARK_HOLE]);
    place(&mut d, 0, 0, OBELISK, ATT);
    assert_eq!(atk(&d, 0, 0), 5500);
    plays(&mut d, DARK_HOLE);
    assert_eq!(monsters(&d, 0), [OBELISK]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (1000, 0));
}

#[test]
fn hollow_chalice_and_fusion_fever() {
    let mut d = duel_with(&["hollow_chalice"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (600, 0));

    assert_eq!(fight(&["fusion_fever"], &[], FLAME_SWORDSMAN, (SILVER_FANG, DEF)), (0, -2000));
    let tributes = |mine: &[&str]| {
        let mut d = duel_with(mine, &[], &[SUMMONED_SKULL, CELTIC]);
        place(&mut d, 0, 0, SILVER_FANG, ATT);
        let has = |i: usize| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } if *hand_idx == i));
        (has(0), has(1))
    };
    assert_eq!(tributes(&[]), (true, true));
    assert_eq!(tributes(&["fusion_fever"]), (false, true));
    // Nor one of a Level that needs Tributes with none.
    for (mine, may) in [(&["court_audience"][..], true), (&["court_audience", "fusion_fever"], false)] {
        let d = duel_with(mine, &[], &[JACK]);
        assert_eq!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), may, "{mine:?}");
    }
}
