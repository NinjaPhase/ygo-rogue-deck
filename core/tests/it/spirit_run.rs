//! A Spirit run (`core/src/rogue/spirit.rs`): slots and spares, groups and
//! Ranks, the buff after a Shadow Duel, its saves, and whole runs played by
//! the AI.

use duel_core::ai::{Agent, RuleAgent};
use duel_core::rogue::*;
use duel_core::save::{Mode, SaveData, SaveStore, StartKind};
use duel_core::*;

use crate::common::spirit_data;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// The cards as the game has them: with the packs, and gated.
fn db() -> CardDb {
    static DB: std::sync::OnceLock<CardDb> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
        db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
        db.gate();
        db
    })
    .clone()
}

/// A Spirit save whose run is Dark Magician's, past its starting packs.
fn started(seed: u64) -> SaveData {
    let (db, data) = (db(), spirit_data());
    let mut s = SaveData::new(Mode::Spirit, 0, StartKind::Scratch, &db, Some(&data), seed);
    assert_eq!(run(&s).stage, Stage::ChooseCharacter);
    s.choose_character(&data, "dark_magician", 0).unwrap();
    let packs = s.open_starting_packs(&db, &data, seed).unwrap();
    assert_eq!(packs.iter().map(|p| p.set.as_str()).collect::<Vec<_>>(), ["ARKANA", "ARKANA", "MFC", "MFC"]);
    s.rogue.as_mut().unwrap().starter_packs_opened();
    s
}

fn run(s: &SaveData) -> &RogueRun {
    s.rogue.as_ref().unwrap()
}

fn win(s: &mut SaveData, seed: u64) {
    let st = DuelStats::new(4000);
    s.record_rogue_result(true, &Scorecard::flat("Win", 100), &st, &db(), &spirit_data(), seed);
}

fn gain(s: &mut SaveData, ids: &[&str]) {
    let data = spirit_data();
    for id in ids {
        s.rogue.as_mut().unwrap().add_sigil(&data, id);
    }
}

fn ranks(s: &SaveData) -> Vec<(String, u32)> {
    run(s).group_ranks(&spirit_data()).into_iter().map(|g| (g.group.id.clone(), g.rank)).collect()
}

#[test]
fn dark_magician_is_ready_and_starts_with_his_cards() {
    let mut data = spirit_data();
    data.gate(&db());
    let c = data.character("dark_magician").unwrap();
    assert!(c.playable() && c.unlocked(&Profile::default()));
    assert!(data.runs_open());
    assert!(data.sigils.iter().all(|s| s.implemented));
    assert_eq!(data.characters.iter().filter(|c| c.playable()).count(), 1);
    let s = started(3);
    for id in [46986414, 73752131, 2314238] {
        assert!(s.owned(id) > 0);
    }
    assert!(run(&s).all_sigils().is_empty());
    assert!(!data.curses.iter().any(|c| c.id == "relic_seal" || c.id == "relic_mirror"));
}

#[test]
fn sigils_fill_the_slots_then_become_spares() {
    let data = spirit_data();
    let mut s = started(1);
    assert_eq!(run(&s).slots(&data), 3);
    gain(&mut s, &["violet_staff", "cracked_orb", "mana_prism", "whetstone"]);
    assert_eq!(run(&s).sigils, ["violet_staff", "cracked_orb", "mana_prism"]);
    assert_eq!(run(&s).spares(), ["whetstone"]);
    assert_eq!(ranks(&s), [("arcana".into(), 2), ("reflection_mirror".into(), 1), ("spellbook".into(), 0)]);
    // Neither is offered again.
    let left = data.obtainable(&run(&s).all_sigils());
    assert_eq!(left.len(), 6);
    assert!(!left.contains(&"whetstone".to_string()) && !left.contains(&"arcana".to_string()));

    let r = s.rogue.as_mut().unwrap();
    assert!(r.put_in(&data, 0, None).is_err(), "no free slot");
    r.put_in(&data, 0, Some(1)).unwrap();
    assert_eq!((r.sigils.join(" "), r.spares().join(" ")), ("violet_staff whetstone mana_prism".into(), "cracked_orb".into()));
    r.take_out(0).unwrap();
    assert_eq!((r.sigils.join(" "), r.spares().join(" ")), ("whetstone mana_prism".into(), "cracked_orb violet_staff".into()));
    r.put_in(&data, 1, None).unwrap();
    assert_eq!(r.sigils.join(" "), "whetstone mana_prism violet_staff");
    assert!(r.take_out(3).is_err() && r.put_in(&data, 5, None).is_err());
    r.in_duel = true;
    assert!(r.take_out(0).is_err() && r.put_in(&data, 0, Some(0)).is_err(), "not during a Duel");
}

#[test]
fn shadow_duels_open_slots_and_offer_buffs() {
    let (db, data) = (db(), spirit_data());
    for seed in 0..12 {
        let mut s = started(seed);
        let mut slots = 3;
        for round in 0..data.rounds() {
            let boss = data.round(round).shadow;
            win(&mut s, seed * 100 + u64::from(round));
            if round + 1 == data.rounds() {
                break;
            }
            assert!(run(&s).cursed_offer.is_none(), "no cursed sigils");
            if !boss {
                assert!(run(&s).buff_offer().is_none() && run(&s).shop_open());
                continue;
            }
            slots += 1;
            let bosses = run(&s).bosses_beaten;
            let first = run(&s).buff_offer().unwrap().clone();
            let own = |o: &BuffOffer| o.options.iter().filter(|id| data.sigil(id).unwrap().spirit.is_some()).count();
            assert_eq!((first.options.len(), own(&first)), (3, 2));
            assert!(bosses >= 2 || !first.options.contains(&"wider_circuit".into()));
            assert!(run(&s).choice_pending() && !run(&s).shop_open(), "the shop waits");
            let r = s.rogue.as_mut().unwrap();
            r.reroll_buffs(&data, seed).unwrap();
            let second = r.buff_offer().unwrap().clone();
            assert!(second.options.len() == 3 && second.options.iter().all(|o| !first.options.contains(o)));
            assert!(r.reroll_buffs(&data, seed).is_err(), "one reroll");
            assert!(s.choose_buff(&db, &data, &first.options[0]).is_err(), "no longer on offer");
            // Saved while it waits.
            let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            assert_eq!(back, s);
            let pick = second.options.iter().find(|o| *o == "wider_circuit").unwrap_or(&second.options[0]).clone();
            s.choose_buff(&db, &data, &pick).unwrap();
            slots += usize::from(pick == "wider_circuit");
            assert!(run(&s).shop_open());
            assert_eq!(run(&s).slots(&data), slots);
            assert!(run(&s).buffs(&data).any(|b| b.id == pick));
        }
        assert_eq!(run(&s).stage, Stage::Won);
    }
}

#[test]
fn the_shop_sells_only_sigils_you_lack_and_leans_to_your_groups() {
    let (db, data) = (db(), spirit_data());
    // How many offered share a group with Whetstone (Armory, Reflection
    // Mirror), over the same shops: in a slot, and as a spare.
    let mut near = [0u32; 2];
    for (spare, near) in near.iter_mut().enumerate() {
        for seed in 0..150 {
            let mut s = started(1);
            gain(&mut s, &["whetstone"]);
            if spare == 1 {
                s.rogue.as_mut().unwrap().take_out(0).unwrap();
            }
            win(&mut s, seed);
            for (id, _) in &s.shop_offer().unwrap().sigils {
                let d = data.sigil(id).unwrap();
                assert!(d.kind.is_sigil() && id != "whetstone");
                *near += u32::from(d.groups.iter().any(|g| g == "armory" || g == "reflection_mirror"));
            }
        }
    }
    assert!(near[0] > near[1] + 30, "{near:?}");
    // Buying one with every slot full makes it a spare.
    let mut s = started(1);
    gain(&mut s, &["violet_staff", "cracked_orb", "mana_prism"]);
    win(&mut s, 5);
    s.coins = 1000;
    let (id, _) = s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(run(&s).spares(), [id]);
    s.reroll_shop(&db, &data, 8).unwrap();
}

/// The Duel the run's next one is, and player 0's sigils in it.
fn next_duel(s: &mut SaveData, seed: u64) -> (Duel, Vec<String>) {
    let (db, data) = (db(), spirit_data());
    s.begin_rogue_duel(&db, &data, seed);
    let run = run(s);
    let (_, list) = run.foe(&data);
    let mut decks = [s.deck.clone(), opponent_deck(&db, list)];
    let extra = [s.extra.clone(), opponent_extra(&db, list)];
    let mut cfg = DuelConfig { seed, first_player: (seed % 2) as usize, max_turns: Some(60), starting_lp: Some(run.duel_lp(&data)), extra, ..Default::default() };
    apply_curses(run, &data, &db, 0, &mut cfg, &mut decks);
    run.apply_sigil_rules(&data, 0, &mut cfg);
    let ids = cfg.sigils[0].iter().map(|c| c.id.clone()).collect();
    (Duel::new(db, decks, cfg).unwrap().0, ids)
}

#[test]
fn a_duel_has_the_spirit_its_groups_and_its_buffs() {
    let data = spirit_data();
    let mut s = started(1);
    gain(&mut s, &["violet_staff", "cracked_orb", "mana_prism", "whetstone"]);
    s.rogue.as_mut().unwrap().spirit.as_mut().unwrap().buffs = vec!["quick_recall".into(), "wider_circuit".into()];
    let cards: Vec<_> = s.trunk.iter().flat_map(|(&id, &n)| vec![id; n as usize]).collect();
    for id in cards {
        let _ = s.add_to_deck(&db(), id);
    }
    let (d, ids) = next_duel(&mut s, 1);
    assert_eq!(ids, ["violet_staff", "cracked_orb", "mana_prism", "violet_arcanist", "arcana", "reflection_mirror", "quick_recall"], "no spare");
    assert_eq!(d.ranks(0), [("arcana".to_string(), 2), ("reflection_mirror".to_string(), 1)]);
    assert_eq!(d.spirit(0).unwrap().card, 46986414);
    assert!(d.spirit(1).is_none());
    assert_eq!(d.spirit_counter_max(0), 6);
    assert_eq!(run(&s).slots(&data), 4);
}

#[test]
fn spirit_saves_have_their_own_files() {
    let dir = std::env::temp_dir().join(format!("spirit-saves-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let m = SaveStore::new(&dir);
    let mut s = started(2);
    gain(&mut s, &["violet_staff", "cracked_orb", "mana_prism", "whetstone"]);
    m.save(&s).unwrap();
    assert!(m.path(Mode::Spirit, 0).ends_with("spirit-1.dat"));
    assert_eq!(m.load(Mode::Spirit, 0).unwrap().unwrap(), s);
    assert!(m.load(Mode::Rogue, 0).unwrap().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Whole runs, the AI in both seats: a random build each time, every Duel
/// counted as won so all nine are played. No Duel gets stuck.
#[test]
fn whole_runs_play_to_the_end() {
    use rand::seq::SliceRandom;
    use rand::{Rng, SeedableRng};
    let agent = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    let runs: u64 = std::env::var("SPIRIT_RUNS").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
    std::thread::scope(|t| {
        for seed in 0..runs {
            let agent = agent.clone();
            t.spawn(move || {
                let (db, data) = (db(), spirit_data());
                let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
                let mut s = started(seed);
                for round in 0..data.rounds() {
                    // Some new sigils, the Deck of all that fits, other slots.
                    let mut left = data.obtainable(&run(&s).all_sigils());
                    left.shuffle(&mut rng);
                    left.truncate(2);
                    gain(&mut s, &left.iter().map(String::as_str).collect::<Vec<_>>());
                    let r = s.rogue.as_mut().unwrap();
                    for _ in 0..r.spares().len() {
                        let slot = rng.gen_range(0..r.sigils.len());
                        let _ = r.put_in(&data, 0, Some(slot));
                    }
                    let mut cards: Vec<_> = s.trunk.iter().flat_map(|(&id, &n)| vec![id; n as usize]).collect();
                    cards.shuffle(&mut rng);
                    for id in cards {
                        if s.deck.len() < 40 {
                            let _ = s.add_to_deck(&db, id);
                        }
                    }
                    assert!(s.deck_ok(&db), "{:?}", s.deck_problem(&db));
                    let (mut d, _) = next_duel(&mut s, seed * 100 + u64::from(round));
                    let (mut a, mut b) = (agent.clone(), agent.clone());
                    let mut seats: [&mut dyn Agent; 2] = [&mut a, &mut b];
                    log::play(&mut d, &mut seats, None, 20_000);
                    assert!(d.result.is_some(), "run {seed}, round {round}: stuck on {:?}", d.prompt());
                    win(&mut s, seed * 1000 + u64::from(round));
                    if let Some(o) = run(&s).buff_offer().cloned() {
                        s.choose_buff(&db, &data, o.options.choose(&mut rng).unwrap()).unwrap();
                    }
                }
                assert_eq!(run(&s).stage, Stage::Won);
            });
        }
    });
}
