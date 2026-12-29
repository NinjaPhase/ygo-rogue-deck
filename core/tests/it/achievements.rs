//! The Collection's achievements (`core/src/rogue/achievements.rs`): what
//! earns them, what is NEW, and what stays hidden.

use std::collections::BTreeSet;

use duel_core::rogue::*;
use duel_core::save::{Mode, SaveData, StartKind};

use crate::common::{db, rogue_data, spirit_data};

fn all(p: &Profile) -> Vec<Achievement> {
    achievements(p, &rogue_data(), &spirit_data())
}

fn get(p: &Profile, id: &str) -> Achievement {
    all(p).into_iter().find(|a| a.id == id).unwrap_or_else(|| panic!("{id}"))
}

/// A Spirit run as `who`, with `fought` sigils in slots in its last Duel.
fn run_as(who: &str, fought: usize) -> RogueRun {
    let mut run = SaveData::new(Mode::Spirit, 0, StartKind::Scratch, &db(), Some(&spirit_data()), 1).rogue.unwrap();
    run.character = Some(who.into());
    run.spirit.as_mut().unwrap().fought = vec!["roll_call".into(); fought];
    run
}

fn duel<'a>(won: bool, boss: bool, deeds: &'a [&'a str], stats: &'a DuelStats) -> SpiritDuel<'a> {
    SpiritDuel { won, boss, deeds, stats, coins: 40 }
}

#[test]
fn each_has_an_id_of_its_own_and_can_be_earned() {
    let list = all(&Profile::default());
    let ids: BTreeSet<_> = list.iter().map(|a| &a.id).collect();
    assert_eq!(ids.len(), list.len());
    assert!(list.iter().all(|a| !a.earned() && a.need > 0 && !a.name.is_empty() && !a.icon.is_empty() && !a.text.ends_with('.')));
    let count = |s: AchievementSet| list.iter().filter(|a| a.set == s).count();
    let data = spirit_data();
    assert_eq!((count(AchievementSet::Spirits), count(AchievementSet::Groups)), (in_game(&data).count(), data.sigils.iter().filter(|s| s.kind == SigilKind::Group).count()));
    assert_eq!((count(AchievementSet::SpiritFeats), count(AchievementSet::Hidden)), (10, HIDDEN.len()));
    // Every feat that unlocks a duelist has one, with that reward.
    for c in rogue_data().characters.iter().filter(|c| c.status == CharacterStatus::Playable && c.unlock_by.is_some()) {
        assert!(list.iter().any(|a| a.reward.contains(&c.id)), "{}", c.id);
    }
}

#[test]
fn hidden_ones_say_nothing_until_earned() {
    let hidden = |p: &Profile| all(p).into_iter().filter(|a| a.set == AchievementSet::Hidden).collect::<Vec<_>>();
    assert!(hidden(&Profile::default()).iter().all(|a| a.veiled && a.name == "???" && !a.text.contains('"')));
    for &(deed, who) in HIDDEN {
        // Lost, as the right Spirit.
        let mut stats = DuelStats::new(8000);
        stats.magicians = deed == "magicians_together";
        let mut p = Profile::default();
        p.note_spirit_duel(&run_as(who.unwrap_or("command_knight"), 2), &duel(false, false, &[deed], &stats));
        let earned: Vec<_> = hidden(&p).into_iter().filter(|a| a.earned()).collect();
        assert_eq!(earned.len(), 1, "{deed}");
        assert!(!earned[0].veiled && earned[0].name != "???" && earned[0].text.contains("as your Duel Spirit") == who.is_some());
        // As another one.
        let mut p = Profile::default();
        let other = if who == Some("dark_magician") { "baby_dragon" } else { "dark_magician" };
        p.note_spirit_duel(&run_as(other, 2), &duel(true, true, &[deed], &stats));
        assert_eq!(hidden(&p).iter().filter(|a| a.earned()).count(), usize::from(who.is_none()), "{deed}");
    }
}

#[test]
fn spirit_feats() {
    let earned = |run: &RogueRun, d: &SpiritDuel| -> Vec<String> {
        let mut p = Profile::default();
        p.note_spirit_duel(run, d);
        all(&p).into_iter().filter(|a| a.set == AchievementSet::SpiritFeats && a.earned()).map(|a| a.name).collect()
    };
    let mut st = DuelStats::new(8000);
    st.lp_losses = 1;
    let mid = run_as("command_knight", 3);
    assert!(earned(&mid, &duel(true, true, &[], &st)).is_empty());
    assert_eq!(earned(&run_as("command_knight", 6), &duel(true, false, &[], &st)), ["Full Circuit"]);
    assert_eq!(earned(&run_as("command_knight", 1), &duel(true, true, &[], &st)), ["Less Is More"]);
    assert!(earned(&run_as("command_knight", 1), &duel(true, false, &[], &st)).is_empty(), "no Shadow Duel");
    let mut over = run_as("command_knight", 3);
    over.stage = Stage::Won;
    assert_eq!(earned(&over, &duel(true, true, &[], &st)), ["Nothing Spare"]);
    over.spirit.as_mut().unwrap().spares.push("roll_call".into());
    assert!(earned(&over, &duel(true, true, &[], &st)).is_empty());
    assert_eq!(earned(&mid, &SpiritDuel { coins: 300, ..duel(false, false, &[], &st) }), ["Hoarder's Luck"]);
    (st.lp_losses, st.own_spirit, st.largest_hit, st.most_groups, st.most_top_groups) = (0, true, 5000, 5, 2);
    assert_eq!(earned(&mid, &duel(true, true, &[], &st)), ["Double Circuit", "Spread Thin", "Overkill", "Untouched"]);
    assert_eq!(earned(&mid, &duel(false, true, &[], &st)), ["Double Circuit", "Spread Thin", "Overkill"]);
    let mut st = DuelStats::new(8000);
    st.lp_losses = 1;
    let deeds = ["raised_five", "deck_refilled"];
    assert_eq!(earned(&mid, &duel(true, false, &deeds, &st)), ["Back to Work"]);
    assert_eq!(earned(&mid, &duel(false, false, &deeds, &st)), ["Back to Work"]);
    st.most_grave_monsters = 19;
    assert!(earned(&mid, &duel(true, false, &[], &st)).is_empty());
    st.most_grave_monsters = 20;
    assert_eq!(earned(&mid, &duel(false, false, &[], &st)), ["Crowded Cemetery"]);
}

/// Each Spirit's own count only as that Spirit, and say nothing while it is
/// locked.
#[test]
fn mastery_is_each_spirits_own() {
    let data = spirit_data();
    let list = all(&Profile::default());
    assert_eq!(list.iter().filter(|a| a.set == AchievementSet::Mastery).count(), MASTERY.len());
    assert!(in_game(&data).all(|c| MASTERY.iter().any(|m| m.0 == c.id)), "a Spirit with none");
    assert_eq!(get(&Profile::default(), "mastery:five_warriors_won").name, "Full Formation");
    let shut = get(&Profile::default(), "mastery:won_by_deck_out");
    assert!(shut.name == "???" && !shut.text.contains("draw"));
    for &(who, deed, needs) in MASTERY {
        let id = format!("mastery:{deed}");
        let earned = |who: &str, stage: Stage| {
            let mut run = run_as(who, 2);
            run.stage = stage;
            let mut st = DuelStats::new(8000);
            st.most_pumpkins = if deed == "three_pumpkins" { 3 } else { 2 };
            let mut p = Profile::default();
            p.note_spirit_duel(&run, &duel(true, false, if deed == "three_pumpkins" { &[] } else { std::slice::from_ref(&deed) }, &st));
            let mine: Vec<_> = all(&p).into_iter().filter(|a| a.set == AchievementSet::Mastery && a.earned()).collect();
            assert!(mine.iter().all(|a| a.id == id && a.name != "???"), "{deed}");
            mine.len()
        };
        let on = run_as(who, 2).stage;
        assert_eq!(earned(who, on), usize::from(needs == Needs::Nothing), "{deed}");
        assert_eq!(earned(who, Stage::Won), 1, "{deed}");
        assert_eq!(earned(if who == "dark_magician" { "baby_dragon" } else { "dark_magician" }, Stage::Won), 0, "{deed}");
    }
    // Second Wind became From the Top.
    let mut p = Profile::default();
    p.feats.insert("spirit_second_wind".into(), 1);
    assert_eq!((get(&p, "mastery:deck_refilled").name, get(&p, "mastery:deck_refilled").have), ("From the Top".to_string(), 1));
}

#[test]
fn a_duel_won_in_person_counts_for_that_spirit() {
    let mut p = Profile::default();
    let mut st = DuelStats::new(8000);
    p.note_spirit_duel(&run_as("command_knight", 2), &duel(true, false, &[], &st));
    st.own_spirit = true;
    p.note_spirit_duel(&run_as("command_knight", 2), &duel(false, false, &[], &st));
    let earned = |p: &Profile| all(p).into_iter().filter(|a| a.set == AchievementSet::InPerson && a.earned()).map(|a| a.name).collect::<Vec<_>>();
    assert!(earned(&p).is_empty());
    p.note_spirit_duel(&run_as("command_knight", 2), &duel(true, false, &[], &st));
    assert_eq!(earned(&p), ["Leading from the Front"]);
    // Every Spirit has a name of its own for it.
    for c in in_game(&spirit_data()) {
        p.feats.insert(in_person_feat(&c.id), 1);
        assert_ne!(get(&p, &format!("in_person:{}", c.id)).name, c.name);
    }
}

#[test]
fn sigils_and_groups_count_in_won_duels() {
    let mut p = Profile::default();
    let mut st = DuelStats::new(8000);
    st.group_ranks = [("dojo".to_string(), 1), ("armory".to_string(), 3)].into();
    let mut run = run_as("command_knight", 0);
    run.spirit.as_mut().unwrap().fought = vec!["roll_call".into(), "stirrups".into(), "roll_call".into()];
    run.spirit.as_mut().unwrap().spares = vec!["watering_can".into()];
    let have = |p: &Profile| (get(p, "find:used_sigils").have, get(p, "find:groups_won").have);
    p.note_spirit_duel(&run, &duel(false, false, &[], &st));
    assert_eq!(have(&p), (0, 0));
    p.note_spirit_duel(&run, &duel(true, false, &[], &st));
    p.note_spirit_duel(&run, &duel(true, false, &[], &st));
    assert_eq!(have(&p), (2, 2));
    for s in real_sigils(&spirit_data()) {
        p.sigils_won.insert(s.id.clone());
    }
    for g in spirit_data().sigils.iter().filter(|s| s.kind == SigilKind::Group) {
        p.groups_won.insert(g.id.clone());
    }
    for id in ["used_third", "used_two_thirds", "used_sigils", "groups_third", "groups_two_thirds", "groups_won"] {
        assert!(get(&p, &format!("find:{id}")).earned(), "{id}");
    }
    let again: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(again, p);
}

#[test]
fn ranks_and_buffs_are_kept() {
    let mut p = Profile::default();
    let mut st = DuelStats::new(8000);
    st.group_ranks.insert("dojo".into(), 3);
    let mut run = run_as("command_knight", 3);
    let s = run.spirit.as_mut().unwrap();
    s.buffs = vec!["wider_circuit".into()];
    s.offer = Some(BuffOffer { options: vec!["lifeline".into()], rerolls_left: 1 });
    p.note_spirit_duel(&run, &duel(false, false, &[], &st));
    st.group_ranks.insert("dojo".into(), 1);
    p.note_spirit_duel(&run, &duel(true, false, &[], &st));
    assert_eq!(get(&p, "rank:dojo").have, 3);
    assert_eq!((get(&p, "rank:dojo").name, get(&p, "find:buffs").have), ("Dojo".to_string(), 1), "known by its Rank, though none of its sigils was seen");
    assert_eq!(get(&p, "find:groups").have, 1);
    assert!(p.buffs_offered.contains("lifeline") && !p.buffs_taken.contains("lifeline"));
}

#[test]
fn an_old_profile_has_no_news() {
    let mut old: Profile = serde_json::from_str(r#"{"character_levels":{"yami_yugi":2},"spirits_won":["command_knight"],"feats":{"fusion_win":1}}"#).unwrap();
    assert!(all(&old).iter().all(|a| !old.is_news(a)), "not settled yet");
    let list = all(&old);
    assert!(old.settle_looked(&list) && !old.settle_looked(&list));
    assert!(list.iter().filter(|a| a.earned()).count() >= 5 && list.iter().all(|a| !old.is_news(a)));
    old.spirits_won.insert("baby_dragon".into());
    let news: Vec<_> = all(&old).into_iter().filter(|a| old.is_news(a)).collect();
    assert_eq!(news.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["spirit:baby_dragon"]);
    assert!(old.look_at(&news[0]) && !old.look_at(&news[0]) && !old.is_news(&news[0]));
    let again: Profile = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert_eq!(again, old);
}

#[test]
fn a_spirit_duel_opens_no_duelist() {
    let mut p = Profile::default();
    let open = |p: &Profile| rogue_data().characters.iter().filter(|c| c.unlocked(p)).count();
    let before = open(&p);
    let mut st = DuelStats::new(8000);
    (st.fusion_summons, st.my_lp, st.own_spirit) = (3, Some(12_000), true);
    let deeds: Vec<&str> = HIDDEN.iter().map(|h| h.0).chain(DEEDS.iter().map(|d| d.0)).collect();
    for who in ["command_knight", "baby_dragon", "curse_of_dragon"] {
        p.note_spirit_duel(&run_as(who, 6), &SpiritDuel { coins: 900, ..duel(true, true, &deeds, &st) });
    }
    assert_eq!(open(&p), before);
    assert_eq!(get(&p, "feat:max_gold").have, 0);
}

#[test]
fn each_mode_counts_its_own_sigils() {
    let mut p = Profile::default();
    for s in real_sigils(&spirit_data()) {
        p.see(&s.id);
    }
    assert!(get(&p, "find:sigils").earned() && get(&p, "find:groups").earned());
    assert_eq!(get(&p, "sigils:all").have, 0, "no id is in both");
    println!("rogue sigils {} fusions {} cursed {}", get(&p, "sigils:all").need, get(&p, "sigils:fusions").need, get(&p, "sigils:cursed").need);
}

/// The card database cuts what doesn't work from the data once it is loaded:
/// the totals mustn't change with it (the title counts before that).
#[test]
fn the_totals_are_the_same_with_the_cards_loaded() {
    let mut cards = duel_core::CardDb::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db")).unwrap();
    cards.load_custom_packs(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/packs")).unwrap();
    cards.gate();
    let (mut rogue, mut spirit) = (rogue_data(), spirit_data());
    rogue.gate(&cards);
    spirit.gate(&cards);
    assert_eq!(all(&Profile::default()), achievements(&Profile::default(), &rogue, &spirit));
}

/// What the Collection has room for: 12 sigils a group, 24 tiles a page of
/// achievements, 12 Duel Spirits and 36 duelists.
#[test]
fn it_all_fits_on_its_page() {
    let (data, list) = (spirit_data(), all(&Profile::default()));
    for s in real_sigils(&data) {
        assert!(!s.groups.is_empty(), "{} would be on no page", s.id);
    }
    for g in data.sigils.iter().filter(|s| s.kind == SigilKind::Group) {
        let n = real_sigils(&data).filter(|s| s.groups.contains(&g.id)).count();
        assert!((1..=12).contains(&n), "{}: {n}", g.id);
    }
    for set in AchievementSet::SPIRIT.into_iter().chain(AchievementSet::ROGUE) {
        let n = list.iter().filter(|a| a.set == set).count();
        let most = match set {
            AchievementSet::Spirits | AchievementSet::InPerson => 12,
            AchievementSet::Duelists => 36,
            _ => 28,
        };
        assert!(n <= most, "{set:?}: {n}");
    }
}

/// A group that reached a Rank is named, whether or not one of its sigils'
/// pictures was ever drawn.
#[test]
fn a_ranked_group_is_known() {
    let mut p = Profile::default();
    assert_eq!(get(&p, "rank:armory").name, "???");
    p.spirit_ranks.insert("armory".into(), 3);
    let a = get(&p, "rank:armory");
    assert!(a.earned());
    assert_eq!(a.name, "Armory");
}

/// A won run shows whom it unlocks; a riddle's answer, only once found.
#[test]
fn an_achievement_rewards_what_it_unlocks() {
    let of = |id: &str| get(&Profile::default(), &format!("spirit:{id}")).reward;
    for (won, opens) in [("command_knight", "dark_magician"), ("baby_dragon", "red_eyes_black_dragon"), ("dark_magician", "blue_eyes_white_dragon"), ("red_eyes_black_dragon", "skull_servant")] {
        assert_eq!(of(won), [opens]);
    }
    assert!(of("blue_eyes_white_dragon").is_empty() && of("skull_servant").is_empty());
    let mut p = Profile::default();
    assert!(get(&p, "hidden:won_by_deck_out").reward.is_empty());
    p.note_deeds(true, &["won_by_deck_out"]);
    assert_eq!(get(&p, "hidden:won_by_deck_out").reward, ["vampire_lord"]);
    // No achievement gives away a Spirit that has a riddle.
    let data = spirit_data();
    let told: Vec<_> = all(&Profile::default()).into_iter().flat_map(|a| a.reward).collect();
    assert!(!told.iter().any(|id| data.character(id).is_some_and(|c| c.unlocked.is_some())));
}
