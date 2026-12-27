//! Curses that change Summons, original stats, draws or bring Tokens
//! (`core/scripts/rogue/curses`), and how a run puts curses in a Duel.

use duel_core::rogue::{AMPLIFIED_LEVEL, RogueRun, Stage, apply_curses};
use duel_core::*;

use crate::common::*;

const CELTIC: CardId = 91152256; // L4 1400/1200
const SKULL: CardId = 70781052; // L6 2500/1200
const BEWD: CardId = 89631139; // L8 3000/2500, LIGHT
const KAISER: CardId = 17444133; // Kaiser Sea Horse: 2 Tributes for a LIGHT
const BEHEMOTH: CardId = 22996376; // L7 2700/1500, 1 Tribute less
const TWIN: CardId = 43586926; // Twin-Headed Behemoth 1500/1200
const SHIELD_SWORD: CardId = 52097679;
const REBORN: CardId = 83764718;
const SCAPEGOAT: CardId = 73915051;
const SHEEP: CardId = 73915052;
const CRETIN: CardId = 58551308;
const POT: CardId = 55144522;
const ROTA: CardId = 32807846; // Reinforcement of the Army
const DARK_HOLE: CardId = 53129443;
const AXE: CardId = 40619825; // +1000
const COUNTDOWN: CardId = 95308449;
const REINCARNATION: CardId = 74848038; // Monster Reincarnation
const MAUSOLEUM: CardId = 80921533;
const OJAMA: CardId = 190000060;
const OJAMA_AMPLIFIED: CardId = 190000061;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

/// Player 0 under those curses, with that hand; player 1's is empty.
fn cursed(mine: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, &[]);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// From the first turn, player `first` going first.
fn from_the_start(mine: &[&str], theirs: &[&str], first: PlayerId) -> Duel {
    let deck = vec![CELTIC; 40];
    let cfg = DuelConfig { sigils: [sigil_cards(mine), sigil_cards(theirs)], first_player: first, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], cfg).unwrap();
    run(&mut d);
    d
}

/// How many are Tributed in each way to Summon (or Set) hand card 0.
fn tributes(d: &Duel, set: bool) -> Vec<usize> {
    let mut out: Vec<usize> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx: 0, tributes } if !set => Some(tributes.len()),
            Action::SetMonster { hand_idx: 0, tributes } if set => Some(tributes.len()),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn usable(d: &Duel, id: CardId) -> bool {
    let at = hand_ref(d, 0, id);
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == at))
}

/// Pass the windows till a position is chosen.
fn to_position(d: &mut Duel) {
    while !matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

// --- Reversed Might -----------------------------------------------------

#[test]
fn reversed_might_swaps_the_original_stats_of_all_monsters() {
    let mut d = cursed(&["mirror_stats"], &[AXE, SHIELD_SWORD]);
    place(&mut d, 0, 0, SKULL, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 1, 0)), ((1200, 2500), (1200, 1400)));
    // What is added comes on top, to ATK.
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(stats(&d, 0, 0), (2200, 2500));
    // Shield & Sword swaps them back for the turn.
    activate(&mut d, SHIELD_SWORD, vec![]);
    run(&mut d);
    assert_eq!((stats(&d, 0, 0), stats(&d, 1, 0)), ((3500, 1200), (1400, 1200)));
}

#[test]
fn reversed_might_amplified_swaps_only_yours_and_not_what_a_card_sets_later() {
    let mut d = cursed(&["mirror_stats+"], &[]);
    place(&mut d, 0, 0, SKULL, ATT);
    place(&mut d, 1, 0, SKULL, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 1, 0)), ((1200, 2500), (2500, 1200)));
    // Twin-Headed Behemoth back with original ATK/DEF 1000: as set.
    place(&mut d, 0, 1, TWIN, ATT);
    assert_eq!(stats(&d, 0, 1), (1200, 1500));
    d.players[0].monsters[1].as_mut().unwrap().base_stats = Some([1000, 800]);
    assert_eq!(stats(&d, 0, 1), (1000, 800));
}

// --- Shield Breaker -----------------------------------------------------

#[test]
fn shield_breaker_stops_normal_sets_only() {
    let mut d = cursed(&["shield_breaker"], &[CELTIC, SCAPEGOAT, REBORN]);
    d.players[0].graveyard = vec![SKULL].into();
    assert_eq!((tributes(&d, false), tributes(&d, true)), (vec![0], vec![]));
    assert!(usable(&d, SCAPEGOAT));
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    to_position(&mut d);
    d.apply(Action::ChoosePosition { defense: true }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].monsters[zone_of(&d, 0, SKULL)].as_ref().unwrap().position, DEF);
}

#[test]
fn shield_breaker_amplified_allows_attack_position_only() {
    let mut d = cursed(&["shield_breaker+"], &[CELTIC, SCAPEGOAT, REBORN]);
    d.players[0].graveyard = vec![SKULL].into();
    assert_eq!((tributes(&d, false), tributes(&d, true)), (vec![0], vec![]));
    assert!(!usable(&d, SCAPEGOAT), "it would Summon in Defense Position");
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    to_position(&mut d);
    assert_eq!(d.legal_actions(), [Action::ChoosePosition { defense: false }]);
    // The opponent isn't cursed.
    let mut d = sigil_duel(&[], &["shield_breaker+"]);
    d.players[0].hand = vec![SCAPEGOAT].into();
    activate(&mut d, SCAPEGOAT, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [SHEEP; 4]);
}

/// The cards whose effects Shield Breaker stops, found by their scripts:
/// upstream's own list, and Dandylion, which it leaves out.
#[test]
fn the_cards_that_summon_in_defense_position_are_upstreams() {
    let db = db();
    let listed = [
        6104968, 9074847, 9156135, 13386503, 13955608, 22567609, 26905245, 27911549, 29843091, 31709826, 34124316, 40703222, 42534368, 43434803, 58551308, 60764581, 73915051, 75622824,
        79106360, 79852326, 92924317, 33057951, 81210420,
    ];
    let found = |id: CardId| db.script(id).is_some_and(|s| s.effects.iter().any(|e| e.defense_summon));
    let missed: Vec<String> = listed.into_iter().filter(|&id| db.script(id).is_some() && !found(id)).map(|id| db.get(id).unwrap().name.clone()).collect();
    assert!(missed.is_empty(), "{missed:?}");
    let more: Vec<String> = db.ids().into_iter().filter(|id| found(*id) && !listed.contains(id)).map(|id| db.get(id).unwrap().name.clone()).collect();
    assert_eq!(more, ["Dandylion"]);
    assert!(found(CRETIN));
}

// --- No Specials Allowed ------------------------------------------------

#[test]
fn no_specials_allowed_stops_both_and_amplified_only_you() {
    let mut d = cursed(&["no_specials"], &[SCAPEGOAT]);
    assert!(!usable(&d, SCAPEGOAT));
    d.players[0].hand = vec![CELTIC].into();
    assert_eq!(tributes(&d, false), [0]);
    for (mine, theirs, can) in [("no_specials+", "", false), ("", "no_specials+", true), ("", "no_specials", false)] {
        let of = |id: &'static str| if id.is_empty() { Vec::new() } else { vec![id] };
        let mut d = sigil_duel(&of(mine), &of(theirs));
        d.players[0].hand = vec![SCAPEGOAT].into();
        assert_eq!(usable(&d, SCAPEGOAT), can, "{mine}/{theirs}");
    }
}

// --- Time Limit ---------------------------------------------------------

/// Turn by turn: when the boss (player 1) wins.
fn countdown_ends(curse: &str, first: PlayerId) -> (u32, u32) {
    let mut d = from_the_start(&[], &[curse], first);
    let mut started = 0;
    loop {
        if started == 0 && !d.countdowns().is_empty() {
            started = d.turn;
            assert_eq!((d.turn_player, d.countdowns()[0].0, d.countdowns()[0].1), (1, 1, 1));
            assert_eq!(d.players[1].lp, 8000, "no cost");
        }
        let turn = d.turn;
        while d.turn == turn && !d.is_over() {
            // No hand to discard down.
            d.players[0].hand.clear();
            d.players[1].hand.clear();
            run(&mut d);
            let a = match d.legal_actions().iter().find(|a| matches!(a, Action::EndTurn | Action::NextPhase)) {
                Some(a) => a.clone(),
                None => panic!("{:?}", d.prompt()),
            };
            d.apply(a).unwrap();
        }
        if let Some(r) = d.result.clone() {
            assert_eq!(r, DuelResult::Win { winner: 1, reason: WinReason::FinalCountdown });
            return (started, turn);
        }
    }
}

#[test]
fn time_limit_wins_after_20_turns_or_15() {
    assert_eq!(countdown_ends("time_limit", 0), (2, 21));
    assert_eq!(countdown_ends("time_limit", 1), (1, 20));
    assert_eq!(countdown_ends("time_limit+", 0), (2, 16));
    assert_eq!(countdown_ends("time_limit+", 1), (1, 15));
}

// --- Tribute Payment ----------------------------------------------------

#[test]
fn tribute_payment_takes_one_more_tribute_per_copy() {
    let field = |curses: &[&str], hand: CardId, on: &[CardId]| {
        let mut d = cursed(curses, &[hand]);
        for (z, &id) in on.iter().enumerate() {
            place(&mut d, 0, z, id, ATT);
        }
        d
    };
    let c = [CELTIC; 5];
    let once = |hand, on: &[CardId]| tributes(&field(&["tribute_payment"], hand, on), false);
    assert_eq!(once(SKULL, &c[..1]), [0; 0]);
    assert_eq!(once(SKULL, &c[..2]), [2]);
    assert_eq!(once(BEWD, &c[..3]), [3]);
    assert_eq!(once(CELTIC, &c[..1]), [0], "it needs none");
    assert_eq!(tributes(&field(&["tribute_payment"; 2], SKULL, &c), true), [3], "two copies, and for a Set");
    // Kaiser Sea Horse still counts as 2, whatever they are for.
    assert_eq!(once(BEWD, &[KAISER, CELTIC]), [2]);
    // Behemoth: 1 Tribute, and the curse's.
    assert_eq!(once(BEHEMOTH, &c[..2]), [2]);
    assert_eq!(once(BEHEMOTH, &c[..3]), [2, 3]);
    let mut d = field(&["tribute_payment"], BEHEMOTH, &c[..2]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    run(&mut d);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, BEHEMOTH)), 2000, "fewer than it needs");
}

#[test]
fn tribute_payment_amplified_stops_tributing_and_nothing_else() {
    let mut d = cursed(&["tribute_payment+"], &[SKULL, CELTIC, MAUSOLEUM]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    assert_eq!((tributes(&d, false), tributes(&d, true)), (vec![], vec![]));
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: 1, tributes: vec![] }));
    // Mausoleum of the Emperor's is no Tribute Summon.
    activate(&mut d, MAUSOLEUM, vec![]);
    run(&mut d);
    let field = CardRef::field_zone(0);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == field)));
}

// --- Ashen Droll --------------------------------------------------------

#[test]
fn ashen_droll_closes_the_deck_and_amplified_the_graveyard_too() {
    let mut d = cursed(&["ashen_droll"], &[ROTA, POT, REINCARNATION, SKULL]);
    d.players[0].deck = vec![CELTIC; 20].into();
    d.players[0].graveyard = vec![CELTIC].into();
    assert_eq!([ROTA, POT, REINCARNATION].map(|id| usable(&d, id)), [false, true, true]);
    let mut d = cursed(&["ashen_droll+"], &[ROTA, POT, REINCARNATION, SKULL]);
    d.players[0].deck = vec![CELTIC; 20].into();
    d.players[0].graveyard = vec![CELTIC].into();
    assert!(!usable(&d, ROTA) && !usable(&d, POT) && !usable(&d, REINCARNATION));
}

#[test]
fn ashen_droll_amplified_leaves_one_normal_draw() {
    // Divine Archive: 1 more card for the normal draw.
    let mut d = from_the_start(&["ashen_droll+", "divine_archive"], &[], 0);
    assert_eq!(d.players[0].hand.len(), 5, "the opening hand");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.turn_player, d.players[0].hand.len()), (0, 6));
}

// --- Ojamagic -----------------------------------------------------------

#[test]
fn ojamagic_brings_a_token_each_standby_phase() {
    let mut d = from_the_start(&["ojamagic"], &[], 1);
    d.players[0].hand.clear();
    to_phase(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty(), "not in the opponent's");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [OJAMA]);
    let z = zone_of(&d, 0, OJAMA);
    assert_eq!((d.players[0].monsters[z].as_ref().unwrap().position, stats(&d, 0, z)), (DEF, (0, 1000)));
    // Not for a Tribute Summon.
    d.players[0].hand = vec![SKULL].into();
    assert_eq!(tributes(&d, false), [0; 0]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [OJAMA; 2]);
    // Both gone: 500 each.
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7000, 8000));
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn ojamagic_stacks_and_amplified_comes_once() {
    let mut d = cursed(&["ojamagic"; 2], &[]);
    assert_eq!(monsters(&d, 0), [OJAMA; 2]);
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000, "500 for each Token, once");
    let mut d = from_the_start(&["ojamagic+"], &[], 0);
    assert_eq!(monsters(&d, 0), [OJAMA_AMPLIFIED; 2]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [OJAMA_AMPLIFIED; 2], "none later");
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 6000);
}

#[test]
fn an_ojama_token_the_opponent_took_hurts_them() {
    const CHANGE_OF_HEART: CardId = 4031928;
    let mut d = sigil_duel(&[], &["ojamagic"]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand.clear();
    assert_eq!(monsters(&d, 1), [OJAMA]);
    d.players[0].hand = vec![CHANGE_OF_HEART, DARK_HOLE].into();
    let at = CardRef::monster(1, zone_of(&d, 1, OJAMA));
    activate(&mut d, CHANGE_OF_HEART, vec![at]);
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.players[0].lp), (vec![OJAMA], 8000), "it didn't leave the field");
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7500, 8000));
}

// --- Placing a run's curses ---------------------------------------------

fn run_cfg(sigils: &[&str], curses: &[&str], level: u8) -> DuelConfig {
    let data = rogue_data();
    let mut run = RogueRun::new(&data, 3);
    run.stage = Stage::Ready;
    run.round = 2;
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run.offers.clear();
    run.normalize(Some(&data));
    run.challenge = level;
    run.curses = curses.iter().map(|s| s.to_string()).collect();
    run.curse_seed = 42;
    let mut cfg = DuelConfig { starting_lp: Some([8000, 8000]), ..Default::default() };
    apply_curses(&run, &data, &db(), 0, &mut cfg, &mut [vec![CELTIC; 40], vec![CELTIC; 40]]);
    cfg
}

fn ids(cfg: &DuelConfig, p: PlayerId) -> Vec<&str> {
    cfg.sigils[p].iter().map(|s| s.id.as_str()).collect()
}

#[test]
fn each_curse_is_on_its_side_once_per_copy_and_amplified_from_level_2() {
    let all = ["time_limit", "ojamagic", "enemy_power", "tribute_payment", "tribute_payment", "ashen_droll"];
    let cfg = run_cfg(&[], &all, 0);
    assert_eq!(ids(&cfg, 0), ["ojamagic", "tribute_payment", "tribute_payment", "ashen_droll"]);
    assert_eq!(ids(&cfg, 1), ["time_limit", "enemy_power"]);
    let cfg = run_cfg(&[], &all, AMPLIFIED_LEVEL);
    assert_eq!(ids(&cfg, 0), ["ojamagic+", "tribute_payment+", "tribute_payment+", "ashen_droll+"]);
    assert_eq!(ids(&cfg, 1), ["time_limit+", "enemy_power+"]);
}

#[test]
fn protection_charm_lifts_one_curse() {
    let cfg = run_cfg(&["protection_charm"], &["frailty", "hunger"], 0);
    let left = ids(&cfg, 0).into_iter().filter(|s| *s == "frailty" || *s == "hunger").count();
    assert_eq!(left, 1);
    let cfg = run_cfg(&["protection_charm"], &["enemy_power"], 0);
    assert!(ids(&cfg, 1).is_empty());
}

#[test]
fn a_mirrored_loaded_purse_comes_after_withering_soul() {
    // 8000 less 2000 for two copies, then the boss's copy of the purse.
    let purse = rogue_data().sigil("loaded_purse").unwrap().enemy_lp;
    assert!(purse < 0);
    let mut lp = run_cfg(&["loaded_purse"], &["relic_mirror", "drain", "drain"], 0).starting_lp.unwrap()[0];
    assert_eq!(lp, 6000 - purse);
    // Down to the floor first.
    lp = run_cfg(&["loaded_purse"], &["relic_mirror", "drain", "drain", "drain", "drain", "drain", "drain", "drain"], 0).starting_lp.unwrap()[0];
    assert_eq!(lp, 2000 - purse);
}
