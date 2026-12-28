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
pub fn db() -> CardDb {
    static DB: std::sync::OnceLock<CardDb> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
        db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
        db.load_halves(format!("{ROOT}/assets/data/spirit/packs.json")).unwrap();
        db.gate();
        db
    })
    .clone()
}

/// A Spirit save whose run is Dark Magician's, past its starting packs:
/// Violet Staff is in its first slot.
fn started(seed: u64) -> SaveData {
    started_as("dark_magician", seed)
}

/// [`started`], as `who`.
pub fn started_as(who: &str, seed: u64) -> SaveData {
    let (db, data) = (db(), spirit_data());
    let mut s = SaveData::new(Mode::Spirit, 0, StartKind::Scratch, &db, Some(&data), seed);
    assert_eq!(run(&s).stage, Stage::ChooseCharacter);
    s.choose_character_at(&data, &all_open(), who, 0, 0, 0).unwrap();
    let packs = s.open_starting_packs(&db, &data, seed).unwrap();
    // As the loadout names them, any second half picked.
    let named = &data.character(who).unwrap().loadouts[0].packs;
    assert!(packs.len() == named.len() && packs.iter().zip(named).all(|(p, n)| p.set.starts_with(n.trim_end_matches('?')) && db.set(&p.set).is_some()));
    s.rogue.as_mut().unwrap().starter_packs_opened();
    s
}

/// A profile with a run won as Spirit `who`.
fn won_as(who: &str) -> Profile {
    Profile { spirits_won: [who.to_string()].into(), ..Profile::default() }
}

fn run(s: &SaveData) -> &RogueRun {
    s.rogue.as_ref().unwrap()
}

pub fn win(s: &mut SaveData, seed: u64) {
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
fn command_knight_and_baby_dragon_are_open() {
    let mut data = spirit_data();
    data.gate(&db());
    let open: Vec<_> = data.characters.iter().filter(|c| c.open(&Profile::default())).map(|c| c.id.as_str()).collect();
    assert_eq!(open, ["command_knight", "baby_dragon"]);
    for (who, sigil, cards) in [("command_knight", "roll_call", [10375182, 5438492, 32807846]), ("baby_dragon", "watering_can", [88819587, 74677422, 71625222])] {
        let s = started_as(who, 3);
        assert_eq!((run(&s).sigils.clone(), run(&s).spares().len()), (vec![sigil.to_string()], 0), "in the first slot");
        assert!(cards.into_iter().all(|id| s.owned(id) > 0));
        // Not sold again, but the other's can be.
        let left = data.obtainable(&run(&s).all_sigils());
        assert_eq!((left.iter().any(|x| x == sigil), left.iter().filter(|x| *x == "roll_call" || *x == "watering_can").count()), (false, 1));
    }
    let baby = data.character("baby_dragon").unwrap().spirit.as_ref().unwrap();
    assert_eq!((baby.max_level, baby.races.len()), (Some(3), 0));
}

/// A profile with every Spirit unlocked.
fn all_open() -> Profile {
    let mut p = won_as("command_knight");
    p.spirits_won.extend(["dark_magician", "baby_dragon", "red_eyes_black_dragon"].map(String::from));
    p.note_deeds(true, &["warrior_rode_dragon", "dragon_swallowed_spell", "won_by_deck_out", "zombie_rose_thrice"]);
    p
}

#[test]
fn the_four_dragons_and_what_opens_them() {
    let mut data = spirit_data();
    data.gate(&db());
    let open = |p: &Profile| -> Vec<String> { data.characters.iter().filter(|c| c.open(p) && c.unlock.is_some()).map(|c| c.id.clone()).collect() };
    assert_eq!(open(&won_as("dark_magician")), ["blue_eyes_white_dragon"]);
    assert_eq!(open(&won_as("baby_dragon")), ["red_eyes_black_dragon"]);
    let after = |won: bool, deed: &str| {
        let mut p = Profile::default();
        p.note_deeds(won, &[deed]);
        open(&p)
    };
    assert_eq!((after(true, "warrior_rode_dragon"), after(false, "warrior_rode_dragon")), (vec!["gaia_the_dragon_champion".to_string()], vec!["gaia_the_dragon_champion".to_string()]));
    assert_eq!((after(true, "dragon_swallowed_spell"), after(false, "dragon_swallowed_spell").len()), (vec!["curse_of_dragon".to_string()], 0));
    // The secret ones say how only once it is done.
    for id in ["gaia_the_dragon_champion", "curse_of_dragon", "vampire_lord", "pumpking_the_king_of_ghosts"] {
        let c = data.character(id).unwrap();
        assert!(c.how_to_unlock().unwrap().starts_with('\u{201c}') && Some(c.how_unlocked()) != c.unlock.as_deref());
    }
    let cards: [(&str, &str, &[(CardId, u32)]); 4] = [
        ("blue_eyes_white_dragon", "gold_dragon_whistle", &[(89631139, 2), (17655904, 1)]),
        ("red_eyes_black_dragon", "bronze_dragon_whistle", &[(74677422, 1), (36262024, 1), (52684508, 1)]),
        ("gaia_the_dragon_champion", "roll_call", &[(66889139, 1), (6368038, 1), (28279543, 1)]),
        ("curse_of_dragon", "silver_dragon_whistle", &[(28279543, 1), (81385346, 1), (28596933, 1)]),
    ];
    for (who, sigil, cards) in cards {
        for seed in 0..3 {
            let s = started_as(who, seed);
            assert_eq!(run(&s).sigils, [sigil]);
            assert!(cards.iter().all(|&(id, n)| s.owned(id) as u32 >= n), "{who}");
        }
        assert_eq!(data.sigils.iter().filter(|b| b.spirit.as_deref() == Some(who) && b.kind == SigilKind::Buff).count(), 3, "{who}");
    }
}

#[test]
fn the_three_zombies_and_what_opens_them() {
    let mut data = spirit_data();
    data.gate(&db());
    let open = |p: &Profile| -> Vec<String> { data.characters.iter().filter(|c| c.open(p) && c.unlock.is_some()).map(|c| c.id.clone()).collect() };
    assert_eq!(open(&won_as("command_knight")), ["dark_magician"]);
    assert_eq!(open(&won_as("red_eyes_black_dragon")), ["skull_servant"]);
    assert!(open(&won_as("skull_servant")).is_empty());
    for won in [true, false] {
        let mut p = Profile::default();
        p.note_deeds(won, &["zombie_rose_thrice"]);
        assert_eq!(open(&p), ["pumpking_the_king_of_ghosts"]);
    }
    // Those with a riddle come after all the others.
    let riddles: Vec<bool> = in_game(&data).map(|c| c.unlocked.is_some()).collect();
    assert!(riddles.is_sorted() && riddles.contains(&true));
    for (won, opened) in [(true, vec!["vampire_lord".to_string()]), (false, vec![])] {
        let mut p = Profile::default();
        p.note_deeds(won, &["won_by_deck_out"]);
        assert_eq!(open(&p), opened);
    }
    let cards: [(&str, &str, &[(CardId, u32)]); 3] = [
        ("vampire_lord", "bite_mark", &[(53839837, 1), (77044671, 1), (26495087, 1)]),
        ("skull_servant", "coffin_nail", &[(32274490, 3), (77044671, 1), (2204140, 1)]),
        ("pumpking_the_king_of_ghosts", "growth_chart", &[(29155212, 1), (62121, 1), (15341821, 1)]),
    ];
    for (who, sigil, cards) in cards {
        for seed in 0..3 {
            let s = started_as(who, seed);
            assert_eq!(run(&s).sigils, [sigil]);
            assert!(cards.iter().all(|&(id, n)| s.owned(id) as u32 >= n), "{who}");
        }
        assert_eq!(data.sigils.iter().filter(|b| b.spirit.as_deref() == Some(who) && b.kind == SigilKind::Buff).count(), 4, "{who}");
    }
    assert_eq!(data.character("pumpking_the_king_of_ghosts").unwrap().spirit.as_ref().unwrap().races, ["zombie", "plant"]);
}

/// With no buffs of its own, a Spirit is offered 3 of any Spirit's.
#[test]
fn a_spirit_with_no_buffs_of_its_own_still_chooses_from_three() {
    let mut data = spirit_data();
    let boss = (0..data.rounds()).find(|&r| data.round(r).shadow).unwrap();
    // Baby Dragon has 4: 2 of them are offered.
    let mut s = started_as("baby_dragon", 4);
    (0..=boss).for_each(|round| win(&mut s, u64::from(round)));
    let own = |id: &String| data.sigil(id).unwrap().spirit.as_deref() == Some("baby_dragon");
    assert_eq!(run(&s).buff_offer().unwrap().options.iter().filter(|id| own(id)).count(), 2);
    data.sigils.retain(|x| x.kind != SigilKind::Buff || x.spirit.is_none());
    let mut s = started_as("baby_dragon", 4);
    for round in 0..=boss {
        s.record_rogue_result(true, &Scorecard::flat("Win", 100), &DuelStats::new(4000), &db(), &data, u64::from(round));
    }
    let first = run(&s).buff_offer().unwrap().options.clone();
    assert_eq!(first.len(), 3);
    assert!(first.iter().all(|id| data.sigil(id).unwrap().spirit.is_none()));
    s.rogue.as_mut().unwrap().reroll_buffs(&data, 9).unwrap();
    assert_eq!(run(&s).buff_offer().unwrap().options.len(), 3);
}

#[test]
fn dark_magician_opens_with_a_run_won_as_command_knight() {
    let mut data = spirit_data();
    data.gate(&db());
    let c = data.character("dark_magician").unwrap();
    assert!(c.playable() && !c.unlocked(&Profile::default()), "in the game, not to be chosen");
    assert_eq!(c.unlock.as_deref(), Some("Win a run with Command Knight"));
    let won = won_as("command_knight");
    assert!(c.open(&won) && !c.open(&won_as("baby_dragon")));
    assert_eq!((won.shared_start(), won.highest("command_knight")), (0, None), "nothing of Rogue Mode's");
    let kept: Profile = serde_json::from_str(&serde_json::to_string(&won).unwrap()).unwrap();
    assert_eq!(kept, won);
    let mut s = SaveData::new(Mode::Spirit, 0, StartKind::Scratch, &db(), Some(&data), 1);
    assert!(s.choose_character(&data, "dark_magician", 0).is_err());
    assert!(s.clone().choose_character_at(&data, &won, "dark_magician", 0, 0, 0).is_ok());
    assert!(data.runs_open());
    assert!(data.sigils.iter().all(|s| s.implemented));
    assert_eq!(data.characters.iter().filter(|c| c.playable()).count(), 10);
    let s = started(3);
    for id in [46986414, 73752131, 2314238] {
        assert!(s.owned(id) > 0);
    }
    assert_eq!(run(&s).all_sigils(), ["violet_staff"]);
    assert!(!data.curses.iter().any(|c| c.id == "relic_seal" || c.id == "relic_mirror"));
}

#[test]
fn sigils_fill_the_slots_then_become_spares() {
    let data = spirit_data();
    let mut s = started(1);
    assert_eq!(run(&s).slots(&data), 3);
    gain(&mut s, &["cracked_orb", "mana_prism", "whetstone"]);
    assert_eq!(run(&s).sigils, ["violet_staff", "cracked_orb", "mana_prism"]);
    assert_eq!(run(&s).spares(), ["whetstone"]);
    assert_eq!(ranks(&s), [("arcana".into(), 1), ("reflection_mirror".into(), 1), ("hornet_nest".into(), 1)]);
    // Neither is offered again.
    let left = data.obtainable(&run(&s).all_sigils());
    assert_eq!(left.len(), 108);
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
    let mut start = started(1);
    start.rogue.as_mut().unwrap().sigils.clear();
    let shops = |spare: usize, seeds: std::ops::Range<u64>| {
        let mut near = 0u32;
        for seed in seeds {
            let mut s = start.clone();
            gain(&mut s, &["whetstone"]);
            if spare == 1 {
                s.rogue.as_mut().unwrap().take_out(0).unwrap();
            }
            win(&mut s, seed);
            for (id, _) in &s.shop_offer().unwrap().sigils {
                let d = data.sigil(id).unwrap();
                assert!(d.kind.is_sigil() && id != "whetstone");
                near += u32::from(d.groups.iter().any(|g| g == "armory" || g == "reflection_mirror"));
            }
        }
        near
    };
    let near = std::thread::scope(|t| {
        let parts: Vec<_> = (0..2).flat_map(|spare| (0..4).map(move |k| (spare, k))).map(|(spare, k)| (spare, t.spawn(move || (&shops)(spare, k * 80..(k + 1) * 80)))).collect();
        parts.into_iter().fold([0u32; 2], |mut near, (spare, part)| {
            near[spare] += part.join().unwrap();
            near
        })
    });
    assert!(near[0] > near[1] + 30, "{near:?}");
    // Buying one with every slot full makes it a spare.
    let mut s = started(1);
    gain(&mut s, &["cracked_orb", "mana_prism"]);
    win(&mut s, 5);
    s.coins = 1000;
    let (id, _) = s.buy_offer_sigil(&data, 0).unwrap();
    assert_eq!(run(&s).spares(), [id]);
    s.reroll_shop(&db, &data, 8).unwrap();
}

/// A sigil that does nothing without its group's effect is rare until that
/// group is active, then common.
#[test]
fn the_shop_rarely_sells_a_sigil_whose_group_isnt_active() {
    let data = spirit_data();
    let mut start = started(1);
    start.rogue.as_mut().unwrap().sigils.clear();
    let offered = |with: &[&str], seeds: std::ops::Range<u64>| {
        let mut n = 0u32;
        for seed in seeds {
            let mut s = start.clone();
            gain(&mut s, with);
            win(&mut s, seed);
            n += s.shop_offer().unwrap().sigils.iter().filter(|(id, _)| data.sigil(id).unwrap().needs == ["breath"]).count() as u32;
        }
        n
    };
    // One Breath sigil, or the two that make the group active.
    let sets: [&[&str]; 2] = [&["gilded_scale"], &["gilded_scale", "smoke_ring"]];
    let [without, with] = std::thread::scope(|t| {
        let parts = sets.map(|set| [0, 1, 2, 3].map(|k| {
            let offered = &offered;
            t.spawn(move || offered(set, k * 80..(k + 1) * 80))
        }));
        parts.map(|p| p.into_iter().map(|p| p.join().unwrap()).sum::<u32>())
    });
    assert!(without > 0 && with > without * 5, "{without} {with}");
}

/// The Duel the run's next one is, and player 0's sigils in it.
fn next_duel(s: &mut SaveData, seed: u64) -> (Duel, Vec<String>) {
    let (db, data) = (db(), spirit_data());
    s.begin_rogue_duel(&db, &data, seed);
    let s = &*s;
    let run = run(s);
    let (_, list) = run.foe(&data);
    let mut decks = [s.deck.clone(), opponent_deck(&db, list)];
    let extra = [s.extra.clone(), opponent_extra(&db, list)];
    let mut cfg = DuelConfig { seed, first_player: (seed % 2) as usize, max_turns: Some(60), starting_lp: Some(run.duel_lp(&data)), extra, ..Default::default() };
    apply_curses(run, &data, &db, 0, &mut cfg, &mut decks);
    s.bring_coins(0, &mut cfg);
    run.apply_sigil_rules(&data, 0, &mut cfg);
    let ids = cfg.sigils[0].iter().map(|c| c.id.clone()).collect();
    (Duel::new(db, decks, cfg).unwrap().0, ids)
}

#[test]
fn a_duel_has_the_spirit_its_groups_and_its_buffs() {
    let data = spirit_data();
    let mut s = started(1);
    gain(&mut s, &["cracked_orb", "mana_prism", "whetstone"]);
    s.rogue.as_mut().unwrap().spirit.as_mut().unwrap().buffs = vec!["quick_recall".into(), "wider_circuit".into()];
    let cards: Vec<_> = s.trunk.iter().flat_map(|(&id, &n)| vec![id; n as usize]).collect();
    for id in cards {
        let _ = s.add_to_deck(&db(), id);
    }
    let (d, ids) = next_duel(&mut s, 1);
    assert_eq!(ids, ["violet_staff", "cracked_orb", "mana_prism", "violet_arcanist", "arcana", "reflection_mirror", "hornet_nest", "quick_recall"], "no spare");
    assert_eq!(d.ranks(0), [("arcana".to_string(), 1), ("reflection_mirror".to_string(), 1), ("hornet_nest".to_string(), 1)]);
    assert_eq!(d.spirit(0).unwrap().card, 46986414);
    assert!(d.spirit(1).is_none());
    assert_eq!(d.spirit_counter_max(0), 3);
    assert_eq!(run(&s).slots(&data), 4);
}

/// Command Knight's first booster (a run from before Spirit Mode's own
/// packs may still sell it): Warriors and what names them, but no Command
/// Knight.
#[test]
fn command_knights_pack_is_all_warriors() {
    let db = db();
    let set = db.set("COMMAND-KNIGHT").unwrap();
    assert!(set.cards.len() >= 80);
    for id in db.ids_in_set("COMMAND-KNIGHT") {
        let c = db.get(id).unwrap();
        assert_ne!(id, 10375182);
        assert!(db.is_ready(id), "{}", c.name);
        let names = ["Warrior", "Ninja", "Amazoness"].iter().any(|w| c.text.contains(w));
        assert!(c.race.as_deref() == Some("warrior") || !c.is_monster() && names, "{}", c.name);
    }
    assert!(std::path::Path::new(&format!("{ROOT}/assets/img/packs")).join(&set.pack_image).is_file() || !std::path::Path::new(&format!("{ROOT}/assets/img/packs")).is_dir());
}

/// A run from before Runesmith's Hammer went and Manifest became a group.
#[test]
fn an_older_run_is_made_good() {
    let (db, data) = (db(), spirit_data());
    let boss = (0..data.rounds()).find(|&r| data.round(r).shadow).unwrap();
    let mut s = started_as("command_knight", 6);
    for round in 0..=boss {
        win(&mut s, u64::from(round));
    }
    let pick = run(&s).buff_offer().unwrap().options[0].clone();
    s.choose_buff(&db, &data, &pick).unwrap();
    let fresh = s.clone();
    s.update_run(&data, 1);
    assert_eq!(s, fresh, "nothing to make good");

    let r = s.rogue.as_mut().unwrap();
    r.sigils = vec!["roll_call".into(), "runesmiths_hammer".into(), "runed_blade".into(), "tea_set".into(), "plain_steel".into()];
    let own = r.spirit.as_mut().unwrap();
    own.spares = vec!["bookmark".into()];
    own.buffs = vec!["loyal_return".into(), "manifest".into()];
    let coins = s.coins;
    assert_eq!(run(&s).buffs(&data).map(|b| b.id.as_str()).collect::<Vec<_>>(), ["loyal_return"], "a group is no buff");
    s.update_run(&data, 1);
    assert_eq!((run(&s).sigils.join(" "), run(&s).spares().join(" "), s.coins), ("roll_call plain_steel".into(), "bookmark".into(), coins + 70 + 85 + 80));
    let offer = run(&s).buff_offer().unwrap().options.clone();
    assert!(offer.len() == 3 && !offer.contains(&"loyal_return".into()));
    let once = s.clone();
    s.update_run(&data, 2);
    assert_eq!(s, once, "only once");
    s.choose_buff(&db, &data, &offer[0]).unwrap();
    assert!(run(&s).shop_open() && run(&s).buffs(&data).count() == 2);

    // On offer when the game changed.
    let own = s.rogue.as_mut().unwrap().spirit.as_mut().unwrap();
    own.offer = Some(BuffOffer { options: vec!["manifest".into(), "unbroken".into()], rerolls_left: 0 });
    s.update_run(&data, 3);
    let offer = run(&s).buff_offer().unwrap();
    assert!(offer.options.len() == 3 && offer.rerolls_left == 0 && !offer.options.contains(&"manifest".into()));
}

#[test]
fn spirit_saves_have_their_own_files() {
    let dir = std::env::temp_dir().join(format!("spirit-saves-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let m = SaveStore::new(&dir);
    let mut s = started(2);
    gain(&mut s, &["cracked_orb", "mana_prism", "whetstone"]);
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
    let runs: u64 = std::env::var("SPIRIT_RUNS").ok().and_then(|n| n.parse().ok()).unwrap_or(6);
    std::thread::scope(|t| {
        for seed in 0..runs {
            let agent = agent.clone();
            t.spawn(move || {
                let (db, data) = (db(), spirit_data());
                let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
                let mut s = started_as(["vampire_lord", "skull_servant", "pumpking_the_king_of_ghosts", "command_knight", "baby_dragon", "dark_magician"][seed as usize % 6], seed);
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
                    // What the Duel came to: coins promised and paid.
                    let (coins, paid, promised) = (s.coins, d.coins_paid(0), d.coins_if_won(0));
                    assert!(paid <= coins && promised.iter().all(|c| c.1 <= 25));
                    let mut st = DuelStats::new(4000);
                    st.observe(&d, 0);
                    st.my_lp = None;
                    let mut score = Scorecard::flat("Win", 0);
                    run(&s).sigil_coins_with(&data, true, &st, &s.holdings(&db), &mut score);
                    assert!(score.total >= promised.iter().map(|c| c.1).sum());
                    s.record_rogue_result(true, &score, &st, &db, &data, seed * 1000 + u64::from(round));
                    assert_eq!(s.coins, coins - paid + score.total);
                    // The card roulette: a reroll, a move, and both spins.
                    if s.spoils().is_some() {
                        let _ = s.reroll_spoils(0);
                        let _ = s.nudge_spoils(0, rng.gen_bool(0.5));
                        while s.accept_spoils(&db) {}
                    }
                    if let Some(o) = run(&s).buff_offer().cloned() {
                        s.choose_buff(&db, &data, o.options.choose(&mut rng).unwrap()).unwrap();
                    }
                }
                assert_eq!(run(&s).stage, Stage::Won);
            });
        }
    });
}

// ------------------------------------------------ coins and the card roulette

/// A run with `ids` in slots (as many as it takes).
fn with(ids: &[&str], seed: u64) -> SaveData {
    let mut s = started(seed);
    s.rogue.as_mut().unwrap().sigils = ids.iter().map(|s| s.to_string()).collect();
    s
}

/// `s` after a won Duel of `stats`.
fn won(mut s: SaveData, stats: &DuelStats, seed: u64) -> SaveData {
    s.record_rogue_result(true, &Scorecard::flat("Win", 0), stats, &db(), &spirit_data(), seed);
    s
}

fn roulette(ids: &[&str], seed: u64) -> SaveData {
    won(with(ids, 1), &DuelStats::new(4000), seed)
}

/// The coins a won Duel gives, by line.
fn lines(s: &SaveData, stats: &DuelStats, won: bool) -> Vec<(String, i32)> {
    let mut score = Scorecard::flat("Win", 0);
    let before = score.lines.len();
    run(s).sigil_coins_with(&spirit_data(), won, stats, &s.holdings(&db()), &mut score);
    score.lines[before..].iter().map(|l| (l.label.clone(), l.coins)).collect()
}

#[test]
fn coins_after_a_won_duel() {
    let st = DuelStats::new(4000);
    assert_eq!(lines(&with(&["piggy_bank"], 1), &st, true), [("Piggy Bank".to_string(), 20)], "one sigil of Treasury: no Rank");
    let two = with(&["piggy_bank", "shop_sign"], 1);
    assert_eq!(lines(&two, &st, true), [("Piggy Bank".to_string(), 20), ("Treasury".to_string(), 15)]);
    assert_eq!(lines(&two, &st, false), []);
    // Pocket Money counts the Deck.
    let mut s = with(&["pocket_money"], 1);
    s.deck = vec![90357090, 90357090, 91152256, 55144522];
    assert_eq!(lines(&s, &st, true), [("Pocket Money".to_string(), 6)]);
    // Promised in the Duel.
    let mut st = DuelStats::new(4000);
    st.coins_if_won = vec![("prize_belt".into(), 15)];
    assert_eq!(lines(&with(&["prize_belt"], 1), &st, true), [("Prize Belt".to_string(), 15)]);
    assert_eq!(lines(&with(&["prize_belt"], 1), &st, false), []);
}

#[test]
fn coins_paid_in_a_duel_are_gone_won_or_lost() {
    for win in [true, false] {
        let mut s = with(&[], 1);
        s.coins = 80;
        let mut st = DuelStats::new(4000);
        st.coins_paid = 50;
        s.record_rogue_result(win, &Scorecard::flat("", 10), &st, &db(), &spirit_data(), 1);
        assert_eq!(s.coins, 40);
    }
}

#[test]
fn a_duel_knows_the_coins_and_the_cards_won() {
    let mut s = roulette(&["piggy_bank", "shop_sign", "loyalty_card"], 4);
    let card = s.spoils().unwrap().cards[0];
    assert!(run(&s).won_cards().is_empty(), "not till the roulette is closed");
    s.accept_spoils(&db());
    assert_eq!(run(&s).won_cards(), [card]);
    s.coins = 230;
    let cards: Vec<_> = s.trunk.iter().flat_map(|(&id, &n)| vec![id; n as usize]).collect();
    for id in cards {
        let _ = s.add_to_deck(&db(), id);
    }
    let (d, _) = next_duel(&mut s, 1);
    assert_eq!((d.coins(0), d.spirit(0).unwrap().won.clone()), (230, vec![card]));
    assert_eq!(d.ranks(0), [("treasury".to_string(), 2)]);
}

#[test]
fn shops_with_loyalty_card_and_shop_sign() {
    let data = spirit_data();
    let plain = roulette(&[], 9);
    let more = roulette(&["shop_sign"], 9);
    assert_eq!(more.shop_offer().unwrap().sigils.len(), plain.shop_offer().unwrap().sigils.len() + 1);
    let cheap = roulette(&["loyalty_card"], 9);
    assert_eq!((run(&plain).sigil_price(&data, "souvenir"), run(&cheap).sigil_price(&data, "souvenir")), (50, 40));
}

/// Put in at the shop they do nothing till the next won Duel, and a shop
/// keeps what they gave it.
#[test]
fn shop_sigils_go_by_the_last_duel() {
    let (db, data) = (db(), spirit_data());
    let price = |s: &SaveData| run(s).sigil_price(&data, "souvenir");
    let sells = |s: &SaveData| s.shop_offer().unwrap().sigils.len();
    let mut s = roulette(&[], 9);
    s.accept_spoils(&db);
    s.coins = 500;
    let plain = sells(&s);
    gain(&mut s, &["loyalty_card", "shop_sign"]);
    assert_eq!(run(&s).sigils, ["loyalty_card", "shop_sign"]);
    s.reroll_shop(&db, &data, 4).unwrap();
    assert_eq!((price(&s), sells(&s)), (50, plain));
    // Won with them, then taken out: this shop keeps them, saved and rerolled.
    let mut s = won(s, &DuelStats::new(4000), 5);
    s.accept_spoils(&db);
    for _ in 0..2 {
        s.rogue.as_mut().unwrap().take_out(0).unwrap();
    }
    let mut s: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!((price(&s), sells(&s)), (40, plain + 1));
    s.reroll_shop(&db, &data, 6).unwrap();
    assert_eq!((price(&s), sells(&s)), (40, plain + 1));
    // Won with them as spares: nothing. (A Shadow Duel: the shop opens once
    // a buff is chosen.)
    let mut s = won(s, &DuelStats::new(4000), 7);
    let buff = run(&s).buff_offer().unwrap().options[0].clone();
    s.choose_buff(&db, &data, &buff).unwrap();
    assert_eq!((price(&s), sells(&s)), (50, plain));
}

/// Loyalty Card and Shop Sign are sold about a tenth as often as the others.
#[test]
fn shop_sigils_are_rare() {
    let (db, data) = (db(), spirit_data());
    let s = with(&[], 1);
    let aff = s.affinity(&db, &data).unwrap();
    let options = aff.offerable();
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    let (mut shop, mut all) = (0, 0);
    for _ in 0..12_000 {
        let got = aff.shop_sample(&options, SHOP_SIGILS, &mut rng, &Default::default(), 1.0, 0);
        all += got.len();
        shop += got.iter().filter(|k| ["loyalty_card", "shop_sign"].contains(&k.as_str())).count();
    }
    let share = shop as f64 / all as f64 * options.len() as f64 / 2.0;
    println!("{} options; one of the two in {:.1}% of shops; {share:.2} of an even share", options.len(), shop as f64 / 120.0);
    assert!((0.05..0.2).contains(&share), "{share}");
}

#[test]
fn wheels_of_the_card_roulette() {
    let kills = |n| {
        let mut st = DuelStats::new(4000);
        st.destroyed_battle = n;
        st
    };
    let wheels = |ids: &[&str], n| won(with(ids, 1), &kills(n), 3).spoils().unwrap().cards.len();
    assert_eq!((wheels(&[], 9), wheels(&["better_odds"], 0)), (1, 2));
    assert_eq!((wheels(&["trophy_shelf"], 2), wheels(&["trophy_shelf"], 3)), (1, 2));
    assert_eq!(wheels(&["trophy_shelf", "better_odds"], 3), 3);
}

#[test]
fn free_spin_pays_the_first_reroll() {
    let mut s = roulette(&["free_spin"], 3);
    s.coins = 20;
    assert_eq!(s.spoils().unwrap().reroll_price(), 0);
    s.reroll_spoils(0).unwrap();
    assert_eq!((s.coins, s.spoils().unwrap().reroll_price()), (20, SPOILS_REROLL_PRICE));
    s.reroll_spoils(0).unwrap();
    assert_eq!(s.coins, 5);
}

#[test]
fn pot_luck_moves_one_wheel_once() {
    let held = |s: &SaveData, id| s.owned(id);
    for left in [true, false] {
        let mut s = roulette(&["better_odds", "souvenir"], 3);
        let sp = s.spoils().unwrap().clone();
        assert_eq!((sp.cards.len(), sp.beside.len()), (2, 2));
        for (c, [a, b]) in sp.cards.iter().zip(&sp.beside) {
            assert!(a != c && b != c && a != b && sp.source.contains(a) && sp.source.contains(b));
        }
        let (old, new) = (sp.cards[1], sp.beside[1][usize::from(!left)]);
        let total = s.trunk.values().sum::<u32>();
        let (had_old, had_new) = (held(&s, old), held(&s, new));
        assert!(s.clone().nudge_spoils(2, left).is_err(), "no such wheel");
        assert_eq!(s.nudge_spoils(1, left).unwrap(), new);
        assert_eq!((held(&s, old), held(&s, new)), (had_old - 1, had_new + 1));
        assert_eq!(s.trunk.values().sum::<u32>(), total);
        assert_eq!(s.spoils().unwrap().cards, [sp.cards[0], new]);
        assert!(s.nudge_spoils(0, left).is_err(), "once per roulette");
        s.accept_spoils(&db());
        assert!(run(&s).won_cards().contains(&new));
    }
    // A reroll changes what is beside that wheel only.
    let mut s = roulette(&["better_odds", "free_spin"], 3);
    let before = s.spoils().unwrap().beside.clone();
    s.reroll_spoils(0).unwrap();
    let sp = s.spoils().unwrap();
    assert_eq!(sp.beside[1], before[1]);
    assert!(!sp.beside[0].contains(&sp.cards[0]));
    // Without the Rank, no wheel moves.
    let mut s = roulette(&["better_odds"], 3);
    assert!(s.nudge_spoils(0, true).is_err());
}

#[test]
fn pot_luck_two_adds_five_rare_cards() {
    let db = db();
    let plain = roulette(&["better_odds", "souvenir"], 3).spoils().unwrap().source.clone();
    let s = roulette(&["better_odds", "souvenir", "scrapbook"], 3);
    let all = &s.spoils().unwrap().source;
    assert_eq!(all[..plain.len()], plain[..]);
    let more = &all[plain.len()..];
    assert_eq!(more.iter().collect::<std::collections::BTreeSet<_>>().len(), 5, "{more:?}");
    assert!(more.iter().all(|&id| card_rarity(&db, id) >= Rarity::Super && db.is_ready(id)));
}

#[test]
fn pot_luck_three_spins_again_a_quarter_of_the_time() {
    let db = db();
    let four = ["better_odds", "souvenir", "scrapbook", "free_spin"];
    let mut twice = 0;
    for seed in 0..200 {
        let mut s = roulette(&four, seed);
        let first = s.spoils().unwrap().clone();
        let again = s.accept_spoils(&db);
        assert_eq!(again, first.again);
        if !again {
            assert!(s.spoils().is_none());
            continue;
        }
        twice += 1;
        let second = s.spoils().unwrap().clone();
        assert!(second.second && !second.again && second.cards.len() == first.cards.len() && second.source == first.source);
        // What was left over is still there: the free reroll and the move.
        assert_eq!((second.free_rerolls, second.beside.len()), (1, 2));
        assert!(second.cards.iter().all(|&c| s.owned(c) > 0));
        assert!(!s.accept_spoils(&db));
        assert!(first.cards.iter().chain(&second.cards).all(|c| run(&s).won_cards().contains(c)), "both spins' cards");
    }
    assert!((30..=70).contains(&twice), "{twice} of 200");
    // Three sigils: never.
    assert!((0..40).all(|seed| !roulette(&four[..3], seed).spoils().unwrap().again));
}

#[test]
fn scrapbook_copies_normal_monsters() {
    let db = db();
    let mut seen = [0; 2];
    for seed in 0..30 {
        let mut s = roulette(&["scrapbook"], seed);
        let card = s.spoils().unwrap().cards[0];
        let had = s.owned(card);
        s.accept_spoils(&db);
        let normal = is_normal_monster(&db, card);
        assert_eq!(s.owned(card), had + usize::from(normal));
        seen[usize::from(normal)] += 1;
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn a_roulette_never_closed_is_won_as_the_next_duel_ends() {
    let s = roulette(&["better_odds"], 3);
    let cards = s.spoils().unwrap().cards.clone();
    let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
    let s = won(back, &DuelStats::new(4000), 4);
    assert!(cards.iter().all(|c| run(&s).won_cards().contains(c)));
}

/// The run's journal and the record of it sent to the telemetry server.
#[test]
fn a_run_keeps_a_journal_for_its_record() {
    use duel_core::log::{RunOutcome, RunRecord};
    let (db, data) = (db(), spirit_data());
    let mut s = started_as("command_knight", 11);
    assert!(RunRecord::of(&s, &data, "p", false).is_none(), "not named yet");
    let mut round = 0;
    while run(&s).round < 3 {
        s.rogue.as_mut().unwrap().log.begin("run-1".into(), "2026-12-24T10:00:00Z".into(), round);
        let before = run(&s).build(&data);
        win(&mut s, 20 + u64::from(round));
        s.rogue.as_mut().unwrap().log.name_duel(&format!("duel-{round}"));
        let Some(RunEvent::Duel(d)) = run(&s).log.events.iter().rev().find(|e| matches!(e, RunEvent::Duel(_))) else { panic!("no Duel noted") };
        assert_eq!((d.round, d.won, d.duel_id.as_str(), &d.build), (round, true, format!("duel-{round}").as_str(), &before));
        round += 1;
        if let Some(offer) = run(&s).buff_offer().cloned() {
            let pick = offer.options[1].clone();
            s.choose_buff(&db, &data, &pick).unwrap();
            let Some(RunEvent::Buffs { options, .. }) = run(&s).log.events.last() else { panic!("no buffs noted") };
            assert_eq!(options.iter().filter(|o| o.taken).map(|o| &o.id).collect::<Vec<_>>(), [&pick]);
            assert_eq!(options.len(), offer.options.len());
        }
    }
    assert!(run(&s).log.events.iter().any(|e| matches!(e, RunEvent::Shop { .. })), "the shops too");
    let r = RunRecord::of(&s, &data, "p", false).unwrap();
    assert_eq!((r.mode.as_str(), r.outcome, r.partial, r.cleared), ("spirit", RunOutcome::Open, false, 3));
    assert_eq!((r.character.as_deref(), r.build.slots), (Some("command_knight"), Some(run(&s).slots(&data) as u32)));
    assert_eq!(serde_json::from_str::<RunRecord>(&serde_json::to_string(&r).unwrap()).unwrap(), r);
    assert_eq!(RunRecord::of(&s, &data, "p", true).unwrap().outcome, RunOutcome::Abandoned, "its save deleted");
    // Lost is lost, even if the save is deleted after.
    let mut lost = s.clone();
    lost.record_rogue_result(false, &Scorecard::flat("", 0), &DuelStats::new(4000), &db, &data, 5);
    assert_eq!(RunRecord::of(&lost, &data, "p", true).unwrap().outcome, RunOutcome::Lost);

    // A save from before the journal: loads, and says its start is missing.
    let mut old = serde_json::to_value(&s).unwrap();
    old["rogue"].as_object_mut().unwrap().remove("log").unwrap();
    let mut old: SaveData = serde_json::from_value(old).unwrap();
    old.rogue.as_mut().unwrap().log.begin("run-2".into(), String::new(), 3);
    assert!(RunRecord::of(&old, &data, "p", false).unwrap().partial);
}

#[test]
fn a_run_record_waits_in_its_folder_until_sent() {
    use duel_core::log::{RunRecord, runs};
    let mut s = started_as("baby_dragon", 4);
    s.rogue.as_mut().unwrap().log.begin("run-3".into(), String::new(), 0);
    let dir = std::env::temp_dir().join(format!("duel-runs-{}", std::process::id()));
    let path = RunRecord::of(&s, &spirit_data(), "p", false).unwrap().write(&dir).unwrap();
    assert_eq!(runs::pending(&dir), [path.clone()]);
    std::fs::rename(&path, path.with_extension("sent.json")).unwrap();
    assert!(runs::pending(&dir).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}
