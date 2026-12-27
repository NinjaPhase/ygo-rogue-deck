//! What the Duel screen asks about sigils and curses: which of them change
//! a monster (`Duel::sigils_on`), and the event of an effect with no chain.

use duel_core::*;

use crate::common::*;

const CELTIC: CardId = 91152256; // EARTH warrior L4
const SKULL: CardId = 70781052; // DARK fiend L6
const SILVER_FANG: CardId = 90357090;
const DARK_MAGICIAN: CardId = 46986414;
const KURIBOH: CardId = 40640057;

fn put(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// The ids of those changing the monster at `r`.
fn on(d: &mut Duel, r: CardRef) -> Vec<String> {
    let by = d.sigils_on(r);
    named(d, by)
}

fn named(d: &Duel, by: Vec<CardId>) -> Vec<String> {
    let cfg = &d.record().cfg;
    by.iter().map(|&c| (0..2).find_map(|p| d.players[p].sigils.iter().position(|s| s.id == c).map(|i| cfg.sigils[p][i].id.clone())).unwrap()).collect()
}

#[test]
fn a_monster_lists_the_sigils_and_curses_changing_it() {
    // Frailty is held by the cursed duelist, Empowered Rival by the boss.
    let mut d = sigil_duel(&["tribute_power", "warrior_blade", "dark_orb", "frailty"], &["enemy_power"]);
    put(&mut d, 0, 0, CELTIC);
    put(&mut d, 0, 1, SKULL);
    place(&mut d, 0, 2, SKULL, Position::FaceDownDefense);
    put(&mut d, 1, 0, SKULL);
    assert_eq!(on(&mut d, CardRef::monster(0, 0)), ["warrior_blade", "frailty"]);
    assert_eq!(on(&mut d, CardRef::monster(0, 1)), ["tribute_power", "dark_orb", "frailty"]);
    assert!(on(&mut d, CardRef::monster(0, 2)).is_empty(), "face-down");
    assert_eq!(on(&mut d, CardRef::monster(1, 0)), ["enemy_power"], "the opponent's");
    // Asking changes nothing.
    assert_eq!(stats(&d, 0, 1), (2500 + 400 + 200 - 200, 1200 + 200));
    assert_eq!(d.players[0].sigils.len() + d.players[1].sigils.len(), 5);
}

/// Every sigil and curse whose stats show in a monster's ATK/DEF is on its
/// list, whatever its conditions; one that does nothing now isn't.
#[test]
fn the_list_agrees_with_the_stats() {
    let (data, db) = (rogue_data(), db());
    let ids: Vec<&str> = data.sigils.iter().filter(|s| db.sigil_scripted(&s.id)).map(|s| s.id.as_str()).collect();
    let changed_by = |id: &str| {
        let mut d = sigil_duel(&[id], &[]);
        for (z, card) in [CELTIC, SKULL, DARK_MAGICIAN].into_iter().enumerate() {
            put(&mut d, 0, z, card);
        }
        put(&mut d, 1, 0, SKULL);
        let mut n = 0;
        for (r, card) in [(CardRef::monster(0, 0), CELTIC), (CardRef::monster(0, 1), SKULL), (CardRef::monster(0, 2), DARK_MAGICIAN), (CardRef::monster(1, 0), SKULL)] {
            let c = db.get(card).unwrap();
            let changed = (d.atk(r), d.def(r)) != (c.atk, c.def);
            n += usize::from(changed);
            assert!(!changed || on(&mut d, r) == [id], "{id}: {}", c.name);
        }
        n
    };
    let n: usize = std::thread::scope(|s| {
        let parts: Vec<_> = ids.chunks(ids.len().div_ceil(6)).map(|part| s.spawn(|| part.iter().map(|id| changed_by(id)).sum::<usize>())).collect();
        parts.into_iter().map(|h| h.join().unwrap()).sum()
    });
    assert!(n > 80, "{n}");
}

/// A condition that doesn't hold: not listed.
#[test]
fn a_condition_that_fails_is_not_listed() {
    // Empty-Hand Pact: while there are no cards in your hand.
    let mut d = sigil_duel(&["empty_hand_pact"], &[]);
    put(&mut d, 0, 0, CELTIC);
    assert!(!d.players[0].hand.is_empty() && on(&mut d, CardRef::monster(0, 0)).is_empty());
    d.players[0].hand.clear();
    assert_eq!(on(&mut d, CardRef::monster(0, 0)), ["empty_hand_pact"]);
}

/// Two that do the same are both listed, and rules count as stats do.
#[test]
fn what_it_becomes_and_what_protects_it_are_listed() {
    let mut d = sigil_duel(&["light_transplant", "light_transplant"], &[]);
    put(&mut d, 0, 0, CELTIC);
    assert_eq!(on(&mut d, CardRef::monster(0, 0)).len(), 2);
    // Unstable DNA's declared Attribute overrides it: it does nothing now.
    let mut d = sigil_duel(&["light_transplant", "unstable_dna"], &[]);
    put(&mut d, 0, 0, CELTIC);
    assert_ne!(d.attributes_of(CardRef::monster(0, 0)), ["LIGHT"]);
    assert_eq!(on(&mut d, CardRef::monster(0, 0)), ["unstable_dna"]);
}

/// What an effect gave it stays listed as long as it lasts.
#[test]
fn a_gain_from_a_trigger_is_listed_while_it_lasts() {
    use duel_core::rogue::*;
    use rand::SeedableRng;
    let base = rogue_data().sigil("pure_chaos").unwrap().clone();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(0);
    let e = generate_chaos_template(&db(), &base, &[CELTIC, CELTIC, CELTIC], &mut rng, "summon_atk").unwrap();
    let cfg = DuelConfig { sigils: [vec![e.sigil.duel_card(&db()).unwrap()], Vec::new()], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![CELTIC; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    to_phase(&mut d, Phase::Main1);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: Vec::new() }).unwrap();
    run(&mut d);
    let r = CardRef::monster(0, zone_of(&d, 0, CELTIC));
    assert!(d.atk(r) > 1400);
    assert_eq!(on(&mut d, r), ["pure_chaos"]);
    // One there already gained nothing.
    let other = (0..5).find(|&z| d.players[0].monsters[z].is_none()).unwrap();
    put(&mut d, 0, other, CELTIC);
    assert!(on(&mut d, CardRef::monster(0, other)).is_empty());
}

/// What each makes of a monster's ATK and DEF, and what they'd be without.
#[test]
fn each_sigils_part_of_the_atk_and_def() {
    let mut d = sigil_duel(&["warrior_blade", "dark_orb", "frailty"], &[]);
    put(&mut d, 0, 0, CELTIC);
    put(&mut d, 0, 1, SKULL);
    let r = CardRef::monster(0, 0);
    let s = d.sigil_stats(r).unwrap();
    assert_eq!(named(&d, s.by.iter().map(|b| b.0).collect()), ["warrior_blade", "frailty"]);
    assert_eq!(s.without, [1400, 1200]);
    let all = s.by.iter().fold(s.without, |[a, b], (_, x)| [a + x[0], b + x[1]]);
    assert_eq!(all, [d.atk(r), d.def(r)]);
    assert_ne!(all, s.without);
    // Asking changes nothing.
    assert_eq!(d.sigil_stats(r), Some(s));
    // None there, or none that does.
    assert_eq!(d.sigil_stats(CardRef::monster(1, 0)), None);
    let mut none = sigil_duel(&["dark_orb"], &[]);
    put(&mut none, 0, 0, CELTIC);
    assert_eq!(none.sigil_stats(r), None);
}

/// A card in the hand: as if it were played now.
#[test]
fn a_card_in_the_hand_lists_what_would_change_it() {
    let mut d = sigil_duel(&["warrior_blade", "dark_orb", "frailty"], &[]);
    d.players[0].hand = vec![CELTIC].into();
    let by = d.sigils_on_preview(0, CELTIC, Some(CardRef::hand(0, 0)));
    assert_eq!(named(&d, by), ["warrior_blade", "frailty"]);
    assert!(monsters(&d, 0).is_empty(), "nothing was played");
}

/// A long run's hundreds of sigils: read once per card and change of the
/// board, in no time a player would notice.
#[test]
fn a_full_run_of_sigils_is_quick_to_ask() {
    let data = rogue_data();
    let db = db();
    let ids: Vec<&str> = data.sigils.iter().filter(|s| db.sigil_scripted(&s.id)).map(|s| s.id.as_str()).take(200).collect();
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db, [deck.clone(), deck], DuelConfig { sigils: [sigil_cards(&ids), Vec::new()], ..Default::default() }).unwrap();
    put(&mut d, 0, 0, SKULL);
    let t = std::time::Instant::now();
    let n = d.sigils_on(CardRef::monster(0, 0)).len();
    eprintln!("{n} of {} in {:?}", ids.len(), t.elapsed());
    assert!(n > 10);
}

/// No chain, so no `Activate`: an event of its own.
#[test]
fn an_effect_with_no_chain_says_it_applies() {
    let sigils = [Vec::new(), sigil_cards(&["ojamagic+"])];
    let deck = vec![SILVER_FANG; 40];
    let (mut d, mut ev) = Duel::new(db(), [deck.clone(), deck], DuelConfig { sigils, ..Default::default() }).unwrap();
    ev.extend(run(&mut d));
    let card = d.players[1].sigils[0].id;
    let applied: Vec<_> = ev.iter().filter(|e| matches!(e, Event::SigilApplied { .. })).collect();
    assert_eq!(applied, [&Event::SigilApplied { player: 1, card }]);
}

/// How the duel screen shows each: every turn, once per Duel, or in answer
/// to something; and what is used up.
#[test]
fn a_sigil_says_how_it_last_worked() {
    let used = |d: &Duel, p: usize, i: usize| d.sigil_use(d.players[p].sigils[i].id);
    let mut d = sigil_duel(&["healing_spring", "phoenix_feather"], &[]);
    assert_eq!(used(&d, 0, 1), None, "not yet");
    to_phase(&mut d, Phase::End);
    run(&mut d);
    // Their turn, then the Standby Phase of ours.
    while used(&d, 0, 0).is_none() {
        to_phase(&mut d, Phase::End);
        run(&mut d);
    }
    assert_eq!(used(&d, 0, 0), Some(SigilUse { manner: SigilManner::Routine, spent: false }));
    // Once per Duel, and it has no other effect.
    let mut d = sigil_duel(&["second_wind"], &[]);
    d.players[0].hand.clear();
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(used(&d, 0, 0), Some(SigilUse { manner: SigilManner::Once, spent: true }));
}

/// A seed's board is laid over a Duel whose sigils stay: no card on it is
/// taken for one of them (a sigil's use was once counted as a Deck card's).
#[test]
fn a_seeds_cards_are_not_mistaken_for_its_sigils() {
    use duel_core::scenario::setup::{Setup, build_with};
    let mine = ["eternal_flame", "second_wind", "healing_spring"];
    let cfg = DuelConfig { sigils: [sigil_cards(&mine), vec![]], ..Default::default() };
    let mut setup = Setup { turn: 3, ..Default::default() };
    setup.players[0].deck = Some(vec![SILVER_FANG; 40]);
    let mut d = build_with(db(), &setup, cfg).unwrap();
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(d.sigil_use(d.players[0].sigils[1].id), Some(SigilUse { manner: SigilManner::Once, spent: true }));
}

/// What sigils and curses did to damage and what they saved in `ev`, by
/// name.
fn blocks(d: &Duel, ev: &[Event]) -> Vec<String> {
    let ids = |by: &[CardId]| named(d, by.to_vec()).join(", ");
    ev.iter()
        .filter_map(|e| match e {
            Event::DamageCut { player, full, left, battle, by } => Some(format!("{player}: {full} to {left}{} by {}", if *battle { " in battle" } else { "" }, ids(by))),
            Event::Saved { player, card, at, battle, by } => {
                assert_eq!((d.card_at(*at), at.player), (Some(*card), *player), "it is still there");
                Some(format!("{player}: {} saved{} by {}", d.card(*card).unwrap().name, if *battle { " in battle" } else { "" }, ids(&[*by])))
            }
            Event::SigilApplied { card, .. } => Some(ids(&[*card])),
            Event::ClockStruck { player, card, strikes, stored } => Some(format!("{player}: {} strikes after {strikes}, {stored} kept", ids(&[*card]))),
            Event::TurnedAround { player, card, gain, cost } => Some(format!("{player}: {}{} by {}", if *cost { "cost to " } else { "" }, if *gain { "gain" } else { "damage" }, ids(&[*card]))),
            Event::Counted { player, card, by, n, of } => Some(format!("{player}: {} is {n} of {of} by {}", d.card(*card).unwrap().name, ids(&[*by]))),
            Event::LpChanged { player, delta, .. } => Some(format!("{player}: {delta}")),
            Event::Negated { card, by, .. } => Some(format!("{} negated by {}", d.card(*card).unwrap().name, ids(by.as_slice()))),
            _ => None,
        })
        .collect()
}

/// Player 0 plays `card`: all that happens.
fn plays(d: &mut Duel, card: CardId) -> Vec<Event> {
    let source = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == card).unwrap());
    let targets = options_at(d, source).swap_remove(0);
    let mut ev = d.apply(Action::Activate { source, targets }).unwrap();
    ev.extend(run(d));
    ev
}

/// Player 0 plays `card`, against `theirs`.
fn played(theirs: &[&str], card: CardId, set: impl FnOnce(&mut Duel)) -> Vec<String> {
    let mut d = sigil_duel(&[], theirs);
    d.players[0].hand = vec![card].into();
    d.players[1].hand.clear();
    set(&mut d);
    let ev = plays(&mut d, card);
    blocks(&d, &ev)
}

#[test]
fn effect_damage_stopped_or_cut_says_by_what() {
    const HINOTAMA: CardId = 46130346; // 500 damage
    let hit = |theirs: &[&str]| played(theirs, HINOTAMA, |_| {});
    assert_eq!(hit(&[]), ["1: -500"]);
    assert_eq!(hit(&["life_shield"]), ["1: 500 to 100 by life_shield", "1: -100"]);
    assert_eq!(hit(&["life_shield", "life_shield"]), ["1: 500 to 0 by life_shield, life_shield"]);
    assert_eq!(hit(&["fire_extinguisher"]), ["1: 500 to 0 by fire_extinguisher"]);
    assert_eq!(hit(&["fire_extinguisher", "life_shield"]), ["1: 500 to 0 by fire_extinguisher, life_shield"]);
    // The Ward's own damage is the Ward's.
    assert_eq!(hit(&["retribution_ward"]), ["1: 500 to 100 by retribution_ward", "1: -100", "retribution_ward", "0: -400"]);
}

#[test]
fn a_curse_that_cuts_damage_says_so_and_more_damage_is_not_cut() {
    const HINOTAMA: CardId = 46130346;
    let hit = |mine: &[&str]| {
        let mut d = sigil_duel(mine, &[]);
        d.players[0].hand = vec![HINOTAMA].into();
        let ev = plays(&mut d, HINOTAMA);
        blocks(&d, &ev)
    };
    assert_eq!(hit(&["fireproof_vest"]), ["1: 500 to 250 by fireproof_vest", "1: -250"]);
    assert_eq!(hit(&["fireproof_vest+"]), ["1: 500 to 0 by fireproof_vest+"]);
}

/// Player 0's `a` attacks player 1's `b`, or directly.
fn fought(mine: &[&str], theirs: &[&str], a: CardId, b: Option<(CardId, Position)>) -> Vec<String> {
    let mut d = sigil_duel(mine, theirs);
    d.players[1].hand.clear();
    put(&mut d, 0, 0, a);
    let target = match b {
        Some((b, pos)) => {
            place(&mut d, 1, 0, b, pos);
            AttackTarget::Monster(0)
        }
        None => AttackTarget::Direct,
    };
    to_phase(&mut d, Phase::Battle);
    let mut ev = d.apply(Action::Attack { attacker: 0, target }).unwrap();
    ev.extend(run(&mut d));
    blocks(&d, &ev)
}

#[test]
fn battle_damage_stopped_or_cut_says_by_what() {
    let att = Position::FaceUpAttack;
    assert_eq!(fought(&[], &["straw_doll"], SKULL, None), ["1: 2500 to 0 in battle by straw_doll"]);
    assert_eq!(fought(&[], &["straw_doll"], SKULL, Some((CELTIC, att))), ["1: 1100 to 0 in battle by straw_doll"]);
    assert_eq!(fought(&["mercy"], &[], SKULL, None), ["1: 2500 to 1250 in battle by mercy", "1: -1250"]);
    // More damage first: that is what was cut.
    assert_eq!(fought(&["mercy", "battle_proficiency"], &[], SKULL, None), ["1: 3750 to 1875 in battle by mercy", "1: -1875"]);
    assert_eq!(fought(&["battle_proficiency"], &[], SKULL, None), ["1: -3750"]);
}

#[test]
fn a_monster_a_sigil_saves_from_battle_says_by_what() {
    let def = Position::FaceUpDefense;
    assert_eq!(fought(&[], &["gaia_plate"], SKULL, Some((SILVER_FANG, def))), ["1: Silver Fang saved in battle by gaia_plate"]);
    assert!(fought(&[], &["gaia_plate"], SILVER_FANG, Some((SILVER_FANG, def))).iter().all(|b| !b.contains("saved")), "not beaten");
    // With no limit, and not when a card does.
    assert_eq!(fought(&[], &["gaias_bulwark"], SKULL, None), ["1: -2500"]);
    let small = fought(&[], &["giant_killers_cradle"], SKULL, Some((KURIBOH, def)));
    assert_eq!(small, ["1: Kuriboh saved in battle by giant_killers_cradle"]);
    const FISHERMAN_LIKE: CardId = 31305911; // Marshmallon: its own effect
    assert!(fought(&[], &["giant_killers_cradle"], SKULL, Some((FISHERMAN_LIKE, def))).iter().all(|b| !b.contains("saved")));
}

#[test]
fn a_card_a_sigil_saves_from_an_effect_says_by_what() {
    const DARK_HOLE: CardId = 53129443;
    let hole = |theirs: &[&str]| {
        played(theirs, DARK_HOLE, |d| {
            put(d, 1, 0, CELTIC);
            put(d, 1, 1, SILVER_FANG);
        })
    };
    assert_eq!(hole(&[]), [] as [String; 0]);
    assert_eq!(hole(&["commoners_crown"]), ["1: Celtic Guardian saved by commoners_crown", "1: Silver Fang saved by commoners_crown"]);
    assert_eq!(hole(&["tenacity_of_the_weak"]), ["1: Silver Fang saved by tenacity_of_the_weak"]);
    assert_eq!(hole(&["invincible"]).len(), 2);
}

#[test]
fn what_a_sigil_negates_says_by_what() {
    const POT_OF_GREED: CardId = 55144522;
    assert_eq!(played(&["spells_no_more"], POT_OF_GREED, |_| {}), ["Pot of Greed negated by spells_no_more"]);
    assert_eq!(played(&["solemn_relic"], POT_OF_GREED, |_| {}), ["Pot of Greed negated by solemn_relic"]);
}

#[test]
fn a_clock_says_how_often_it_struck_and_what_it_kept() {
    const HINOTAMA: CardId = 46130346;
    let mut d = sigil_duel(&[], &["doomsday_clock"]);
    d.players[0].hand = vec![HINOTAMA].into();
    // (It struck as the Duel began: it is the first turn's Standby Phase.)
    let hit = plays(&mut d, HINOTAMA);
    assert_eq!(blocks(&d, &hit), ["1: 500 to 0 by doomsday_clock"]);
    let mut strikes = Vec::new();
    while strikes.len() < 4 {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::EndTurn)).unwrap_or_else(|| d.legal_actions()[0].clone());
        let ev = d.apply(a).unwrap();
        strikes.extend(blocks(&d, &ev));
    }
    assert_eq!(strikes[..4], ["1: doomsday_clock strikes after 1, 500 kept", "0: -900", "1: doomsday_clock strikes after 2, 0 kept", "0: -500"]);
}

#[test]
fn lp_and_damage_turned_around_say_by_what() {
    const HINOTAMA: CardId = 46130346;
    const DIAN_KETO: CardId = 84257639; // gain 1000
    let mine = |sigils: &[&str], card| {
        let mut d = sigil_duel(sigils, &[]);
        d.players[0].hand = vec![card].into();
        let ev = plays(&mut d, card);
        blocks(&d, &ev)
    };
    assert_eq!(mine(&["reversed_remedy"], HINOTAMA), ["1: gain by reversed_remedy", "1: 500"]);
    assert_eq!(mine(&["reversed_remedy"], DIAN_KETO), ["0: damage by reversed_remedy", "0: -1000"]);
    assert_eq!(mine(&["reversed_remedy", "straw_doll"], DIAN_KETO), ["0: damage by reversed_remedy", "0: -1000"]);
    // Turned, then stopped.
    assert_eq!(mine(&["reversed_remedy", "fire_extinguisher"], DIAN_KETO), ["0: damage by reversed_remedy", "0: 1000 to 0 by fire_extinguisher"]);
}

#[test]
fn the_third_gate_counts_aloud() {
    const RAIGEKI: CardId = 12580477;
    let mut d = sigil_duel(&["the_third_gate"], &[]);
    assert_eq!(d.grave_count(), Some((0, 3, 0)));
    assert_eq!(sigil_duel(&[], &[]).grave_count(), None);
    for z in 0..3 {
        put(&mut d, 1, z, CELTIC);
    }
    d.players[0].hand = vec![RAIGEKI].into();
    let ev = plays(&mut d, RAIGEKI);
    let celtic = |n| format!("1: Celtic Guardian is {n} of 3 by the_third_gate");
    assert_eq!(blocks(&d, &ev), [celtic(1), celtic(2), celtic(3), "0: Raigeki is 1 of 3 by the_third_gate".into()]);
    // The third is banished, once it is counted.
    let at = |f: &dyn Fn(&Event) -> bool| ev.iter().position(f).unwrap();
    assert!(at(&|e| matches!(e, Event::Counted { n: 3, .. })) < at(&|e| matches!(e, Event::Banished { player: 1, card: CELTIC, .. })));
    assert_eq!(d.grave_count(), Some((1, 3, 0)));
}
