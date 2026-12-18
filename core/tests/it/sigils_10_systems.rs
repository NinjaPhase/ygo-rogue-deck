//! Rogue: the sigils with systems of their own (ygo-rogue-duelist's choice
//! relics, Magic Mirror, Blank Relic, Golden Card Sleeve, Bounty List, Pure
//! Chaos, Protection Charm), against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::card::Subtype;
use duel_core::effects::CardFilter;
use duel_core::engine::{Luck, TreatAs};
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const INPACHI: CardId = 5464695; // Blazing Inpachi: FIRE pyro normal 1850/0
const HARPIE_LADY_2: CardId = 27927359; // WIND winged
const POT_OF_GREED: CardId = 55144522;
const SHEEP_TOKEN: CardId = 73915052;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    static DATA: OnceLock<RogueData> = OnceLock::new();
    DATA.get_or_init(|| RogueData::load(ROGUE_DIR).unwrap()).clone()
}

/// A run between duels holding `sigils`.
fn run_with(data: &RogueData, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.round = 1;
    run.sigils = sigils.iter().map(|s| s.to_string()).collect();
    run
}

/// A Rogue save between duels holding `sigils`, its Deck `deck`.
fn save_with(sigils: &[&str], deck: &[CardId]) -> SaveData {
    let data = data();
    let mut save = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db(), Some(&data), 7);
    save.rogue = Some(run_with(&data, sigils));
    save.deck = deck.to_vec();
    save
}

/// Player 0 with `treat`, both Decks of `deck`, in Main Phase 1.
fn duel_treated(treat: TreatAs, boosts: Vec<StatBoost>) -> Duel {
    let mut t: [TreatAs; 2] = Default::default();
    t[0] = treat;
    let mut b: [Vec<StatBoost>; 2] = Default::default();
    b[0] = boosts;
    let cfg = DuelConfig { seed: 0, first_player: 0, treat_as: t, boosts: b, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// Duel stats set by `f`.
fn stats(f: impl FnOnce(&mut DuelStats)) -> DuelStats {
    let mut s = DuelStats::default();
    f(&mut s);
    s
}

fn choose_kind(run: &RogueRun) -> Option<ChoiceKind> {
    run.pending_choice().map(|p| p.kind)
}

// Upstream: choice_relics.py, Relic Picker queues a pick of 3 unowned
// regular relics (`relic_pool`: never another choice relic or Golden Card
// Sleeve), 1 reroll, and is removed from the relics. Here: the same; the
// offer is weighted like a sigil offer (`Affinity::sample`, upstream's
// `archetype_relics.sample`).
#[test]
fn relic_picker_offers_3_unowned_sigils_with_a_reroll_and_is_used_up() {
    let data = data();
    let db = db();
    let mut save = save_with(&["merchant_urn"], &[SILVER_FANG; 20]);
    let run = save.rogue.as_mut().unwrap();
    assert!(run.add_sigil(&data, "relic_picker").is_none());
    assert!(!run.sigils.iter().any(|s| s == "relic_picker"), "used up, never kept");
    assert_eq!(choose_kind(run), Some(ChoiceKind::Sigil));
    assert!(save.deck_problem(&db).is_some(), "no duel while a choice waits");
    save.prepare_run(&db, &data);
    let p = save.rogue.as_ref().unwrap().pending_choice().unwrap().clone();
    assert_eq!(p.options.len(), 3);
    assert_eq!(p.rerolls, 1);
    for o in &p.options {
        let s = data.sigil(o).unwrap();
        assert_ne!(o, "merchant_urn");
        assert!(!s.is_fusion() && !asks_choice(s), "{o} can't be offered");
    }
    // The reroll shows 3 others; there is only one.
    save.reroll_choice(&db, &data, 99).unwrap();
    let q = save.rogue.as_ref().unwrap().pending_choice().unwrap().clone();
    assert_eq!(q.rerolls, 0);
    assert_eq!(q.options.len(), 3);
    assert!(q.options.iter().all(|o| !p.options.contains(o)));
    assert!(save.reroll_choice(&db, &data, 100).is_err());
    // Something not on offer can't be taken.
    assert!(save.take_offered_sigil(&db, &data, &p.options[0]).is_err());
    save.take_offered_sigil(&db, &data, &q.options[1]).unwrap();
    let run = save.rogue.as_ref().unwrap();
    assert!(run.sigils.contains(&q.options[1]));
    assert!(run.pending_choice().is_none());
}

// Upstream: `relic_gained` swaps a relic gained meanwhile out of a waiting
// offer. Here: the offer drops it and is topped up on the next save.
#[test]
fn relic_picker_offer_drops_a_sigil_gained_meanwhile() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.rogue.as_mut().unwrap().add_sigil(&data, "relic_picker");
    save.prepare_run(&db, &data);
    let first = save.rogue.as_ref().unwrap().pending_choice().unwrap().options[0].clone();
    save.rogue.as_mut().unwrap().add_sigil(&data, &first);
    save.prepare_run(&db, &data);
    let p = save.rogue.as_ref().unwrap().pending_choice().unwrap();
    assert_eq!(p.options.len(), 3);
    assert!(!p.options.contains(&first));
}

// Upstream: `pick_card`, any card but its custom 50-coin card; the relic is
// used up. Here: any card in the database but Tokens.
#[test]
fn card_picker_adds_any_card_to_the_card_pool() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.rogue.as_mut().unwrap().add_sigil(&data, "card_picker");
    let run = save.rogue.as_ref().unwrap();
    assert!(run.sigils.is_empty());
    assert_eq!(choose_kind(run), Some(ChoiceKind::Card));
    assert!(save.pick_any_card(&db, &data, SHEEP_TOKEN).is_err());
    assert!(save.pick_any_card(&db, &data, 1).is_err());
    let before = save.owned(INPACHI);
    save.pick_any_card(&db, &data, INPACHI).unwrap();
    assert_eq!(save.owned(INPACHI), before + 1);
    assert!(save.rogue.as_ref().unwrap().pending_choice().is_none());
    assert!(save.pick_any_card(&db, &data, INPACHI).is_err(), "one card only");
}

// Upstream: Name Changer adds the set code to every monster the player
// owns, wherever it is (EFFECT_ADD_SETCODE); Toon also adds TYPE_TOON.
// Here: archetypes are name parts, so a name filter or sigil boost that
// looks for the archetype matches the player's monsters; the opponent's
// are untouched.
#[test]
fn name_changer_treats_your_monsters_as_the_archetype() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.rogue.as_mut().unwrap().add_sigil(&data, "name_changer");
    assert_eq!(choose_kind(save.rogue.as_ref().unwrap()), Some(ChoiceKind::Archetype));
    let list = archetypes(&db, &data);
    assert!(list.iter().any(|a| a == "Harpie"), "{list:?}");
    assert!(list.iter().any(|a| a == "Toon"));
    assert!(save.answer_choice(&db, &data, Chosen::Archetype("Nonexistent Thing".into())).is_err());
    assert!(save.answer_choice(&db, &data, Chosen::Race("dragon".into())).is_err(), "the wrong kind");
    save.answer_choice(&db, &data, Chosen::Archetype("Harpie".into())).unwrap();
    let run = save.rogue.as_ref().unwrap();
    assert!(run.sigils.contains(&"name_changer".to_string()));
    let (treat, _) = run.duel_rules(&data);
    assert_eq!(treat.archetypes, vec!["Harpie".to_string()]);

    // Harpies of a Feather counts and boosts them as Harpies.
    let feather = data.sigil("harpies_of_a_feather").unwrap().boosts();
    let mut d = duel_treated(treat.clone(), feather);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 200);
    let harpie = CardFilter { name_has: Some("Harpie".into()), ..Default::default() };
    assert!(d.matches(&harpie, 0, CardRef::monster(0, 0), None));
    assert!(d.matches(&harpie, 0, CardRef::hand(0, 0), None), "in the hand too");
    assert!(!d.matches(&harpie, 0, CardRef::monster(1, 0), None), "not the opponent's");
    let toon = CardFilter { subtype: Some(Subtype::Toon), ..Default::default() };
    assert!(!d.matches(&toon, 0, CardRef::monster(0, 0), None));

    // Toon also makes them Toon monsters.
    let mut run = run.clone();
    run.chosen.insert("name_changer".into(), Chosen::Archetype("Toon".into()));
    let (treat, _) = run.duel_rules(&data);
    assert_eq!(treat.subtypes, vec![Subtype::Toon]);
    let mut d = duel_treated(treat, Vec::new());
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, SILVER_FANG);
    assert!(d.matches(&toon, 0, CardRef::monster(0, 0), None));
    assert!(!d.matches(&toon, 0, CardRef::monster(1, 0), None));
}

// Upstream: DNA Rewrite, EFFECT_CHANGE_RACE on LOCATION_ALL for the
// player's monsters (feedback_update.py `type_script`). Here: the same, as
// `TreatAs::race` (read by `Duel::race_of` and sigil boosts).
#[test]
fn dna_rewrite_makes_all_your_monsters_the_chosen_type() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.rogue.as_mut().unwrap().add_sigil(&data, "dna_rewrite");
    assert_eq!(choose_kind(save.rogue.as_ref().unwrap()), Some(ChoiceKind::Race));
    assert!(save.answer_choice(&db, &data, Chosen::Race("cyberse".into())).is_err());
    save.answer_choice(&db, &data, Chosen::Race("dragon".into())).unwrap();
    let mut run = save.rogue.clone().unwrap();
    run.sigils.push("dragon_crest".into());
    let (treat, _) = run.duel_rules(&data);
    assert_eq!(treat.race.as_deref(), Some("dragon"));
    let mut d = duel_treated(treat, data.sigil("dragon_crest").unwrap().boosts());
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(d.race_of(CardRef::monster(0, 0)).as_deref(), Some("dragon"));
    assert_eq!(d.race_of(CardRef::hand(0, 0)).as_deref(), Some("dragon"));
    assert_eq!(d.race_of(CardRef::monster(1, 0)).as_deref(), Some("beast"));
    // Dragon Crest boosts them as Dragons.
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200 + 400);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1200);
    let dragons = CardFilter { race: Some("dragon".into()), ..Default::default() };
    assert!(d.matches(&dragons, 1, CardRef::monster(0, 0), None), "for the opponent's cards too");
}

// Upstream: choice_relics.py WEIGHTED, the chosen face counts as 2 coin
// faces / 3 die faces (Duel.SetRogueWeight). Here: the same, as the duel's
// `Luck` (the engine's draws are tested in sigils_10_luck.rs).
#[test]
fn weighted_coins_and_dice_weight_the_chosen_face() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    let run = save.rogue.as_mut().unwrap();
    run.add_sigil(&data, "weighted_coins");
    run.add_sigil(&data, "weighted_dice");
    assert_eq!(choose_kind(run), Some(ChoiceKind::Coin));
    assert!(save.answer_choice(&db, &data, Chosen::Die(3)).is_err());
    save.answer_choice(&db, &data, Chosen::Coin(false)).unwrap();
    assert_eq!(choose_kind(save.rogue.as_ref().unwrap()), Some(ChoiceKind::Die));
    assert!(save.answer_choice(&db, &data, Chosen::Die(7)).is_err());
    save.answer_choice(&db, &data, Chosen::Die(5)).unwrap();
    let (_, luck) = save.rogue.as_ref().unwrap().duel_rules(&data);
    assert_eq!(luck, Luck { coin: Some((false, 2)), die: Some((5, 3)) });
    // A run without them: plain luck.
    assert_eq!(run_with(&data, &[]).duel_rules(&data).1, Luck::default());
}

// Upstream: start_choices, a starting relic asks like a bought one.
#[test]
fn a_starting_choice_sigil_asks_before_the_run_goes_on() {
    let data = data();
    let mut run = RogueRun::new(&data, 3);
    run.stage = Stage::ChooseSigil { offers: vec!["weighted_coins".into()] };
    run.choose_sigil(&data, "weighted_coins").unwrap();
    assert_eq!(choose_kind(&run), Some(ChoiceKind::Coin));
    run.answer_choice(Chosen::Coin(true)).unwrap();
    assert!(run.pending_choice().is_none());
    assert!(run.answer_choice(Chosen::Coin(true)).is_err(), "nothing waits");
}

#[test]
fn lets_go_gambling_retries_from_the_sigil_zone() {
    let s = data().sigil("lets_go_gambling").unwrap().clone();
    assert_eq!(s.price, 85);
    let card = s.duel_card().unwrap();
    assert!(card.effects[0].statics.contains(&duel_core::effects::Static::RetryToss));
}

// Upstream: finish_duel, Blank Relic becomes the Orb of the most common
// Attribute among the Deck's monsters (Earth Orb with none, or no Orb for
// it), then fuses. Here: the same; a tie goes to the first Attribute seen
// (upstream: `max` over a dict, also the first inserted). Upstream counts
// Attribute Surgery's Attributes instead when owned; that sigil isn't here.
#[test]
fn blank_relic_becomes_the_decks_attribute_orb_after_a_duel() {
    let data = data();
    let db = db();
    let mut run = run_with(&data, &["blank_relic", "merchant_urn"]);
    let deck = [INPACHI, INPACHI, SILVER_FANG, POT_OF_GREED, POT_OF_GREED, POT_OF_GREED];
    run.become_orb(&data, &db, &deck);
    assert_eq!(run.sigils, vec!["merchant_urn".to_string(), "ember_orb".to_string()]);
    assert_eq!(run.blank_became.as_deref(), Some("ember_orb"));
    // A tie: the first seen.
    let mut run = run_with(&data, &["blank_relic"]);
    run.become_orb(&data, &db, &[HARPIE_LADY_2, SILVER_FANG]);
    assert_eq!(run.sigils, vec!["gale_orb".to_string()]);
    // No monsters: Earth Orb.
    let mut run = run_with(&data, &["blank_relic"]);
    run.become_orb(&data, &db, &[POT_OF_GREED]);
    assert_eq!(run.sigils, vec!["earth_orb".to_string()]);
    // Without Blank Relic nothing changes.
    let mut run = run_with(&data, &["merchant_urn"]);
    assert!(run.become_orb(&data, &db, &deck).is_none());
    assert_eq!(run.sigils, vec!["merchant_urn".to_string()]);
}

// Upstream: prepare_duel, `mirror_copy` is a random other relic but Magic
// Mirror, Blank Relic and the choice relics; ar.has counts it as owned
// until the next duel. Here: the same (`RogueRun::owned` adds the copy).
#[test]
fn magic_mirror_copies_another_sigil_each_duel() {
    let data = data();
    let mut run = run_with(&data, &["magic_mirror", "blank_relic", "merchant_urn"]);
    for seed in 0..20 {
        run.begin_duel(&data, seed);
        assert_eq!(run.mirror_copy.as_deref(), Some("merchant_urn"), "never itself nor Blank Relic");
    }
    let ids: Vec<&str> = run.owned(&data).map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["magic_mirror", "blank_relic", "merchant_urn", "merchant_urn"]);
    // Merchant Urn's coins twice.
    let st = DuelStats::default();
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, base + 40);
    // Copies vary over duels.
    let mut run = run_with(&data, &["magic_mirror", "merchant_urn", "dragon_crest", "diamond_ankh"]);
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40 {
        run.begin_duel(&data, seed);
        seen.insert(run.mirror_copy.clone().unwrap());
    }
    assert_eq!(seen.len(), 3);
    // Alone: nothing to copy.
    let mut run = run_with(&data, &["magic_mirror", "blank_relic"]);
    run.begin_duel(&data, 1);
    assert!(run.mirror_copy.is_none());
    assert_eq!(run.owned(&data).count(), 2);
}

// Upstream: duel_run under Relic Seal keeps the copy only if Magic Mirror
// itself isn't sealed.
#[test]
fn magic_mirror_sealed_copies_nothing() {
    let data = data();
    let mut run = run_with(&data, &["magic_mirror", "dragon_crest"]);
    run.mirror_copy = Some("dragon_crest".into());
    let kept: Vec<String> = run.unsealed(&data, &[0]).iter().map(|s| s.id.clone()).collect();
    assert_eq!(kept, vec!["dragon_crest".to_string()]);
    let kept: Vec<String> = run.unsealed(&data, &[1]).iter().map(|s| s.id.clone()).collect();
    assert_eq!(kept, vec!["magic_mirror".to_string(), "dragon_crest".to_string()]);
}

// Upstream: golden_cards.py, a card of the current Deck chosen for good;
// 10 coins per `summon`, `set` or `activate` event of that card in a won
// duel, no cap. Here: the card is marked in the trunk (not a dialog).
#[test]
fn golden_card_sleeve_pays_for_each_use_of_the_marked_card() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG, POT_OF_GREED]);
    let run = save.rogue.as_mut().unwrap();
    run.add_sigil(&data, "golden_card_sleeve");
    assert!(run.pending_choice().is_none(), "marked in the trunk, nothing waits");
    assert!(run.unmarked_sleeve(&data).is_some());
    assert!(save.mark_golden_card(&data, INPACHI).is_err(), "not in the Deck");
    save.mark_golden_card(&data, POT_OF_GREED).unwrap();
    assert!(save.mark_golden_card(&data, SILVER_FANG).is_err(), "for good");
    let run = save.rogue.as_ref().unwrap();
    assert_eq!(run.marked_card(&data).map(|(_, c)| c), Some(POT_OF_GREED));

    let mut st = DuelStats::default();
    st.tally(
        &[
            Event::Activate { player: 0, card: POT_OF_GREED, targets: vec![], link: 1 },
            Event::SetSpellTrap { player: 0, zone: 0, card: POT_OF_GREED, field: false },
            Event::Activate { player: 0, card: POT_OF_GREED, targets: vec![], link: 1 },
            Event::Activate { player: 1, card: POT_OF_GREED, targets: vec![], link: 1 },
            Event::Summon { player: 0, card: SILVER_FANG, zone: 0, set: false },
        ],
        0,
        &db,
    );
    assert_eq!(st.used_by.get(&POT_OF_GREED), Some(&3));
    let mut score = scorecard(true, false, &st);
    let base = score.total;
    run.sigil_coins(&data, true, &st, &mut score);
    assert_eq!(score.total, base + 30);
    assert!(score.lines.iter().any(|l| l.label == "Golden Card Sleeve" && l.coins == 30));
    // A loss pays nothing.
    let mut score = scorecard(false, false, &st);
    run.sigil_coins(&data, false, &st, &mut score);
    assert_eq!(score.total, 0);
}

// Upstream: ensure_bounty, a random objective the run can meet (Fusion and
// Ritual Summon only with the cards for them), not the last one; its
// reward 50-120, paid when `bounty_complete`.
#[test]
fn bounty_list_rolls_an_objective_and_pays_when_met() {
    let data = data();
    let db = db();
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.rogue.as_mut().unwrap().add_sigil(&data, "bounty_list");
    save.prepare_run(&db, &data);
    let b = save.rogue.as_ref().unwrap().bounty.clone().unwrap();
    assert!((50..=120).contains(&b.reward));
    assert!(b.id != "fusion_summon" && b.id != "ritual_summon", "the card pool can't: {}", b.id);
    // Every roll a possible one, never the last.
    for seed in 0..30 {
        let mut run = save.rogue.clone().unwrap();
        run.last_bounty = Some((Bounty { id: "five_monsters".into(), title: String::new(), description: String::new(), reward: 0 }, false));
        run.roll_bounty(&db, &data, &[SILVER_FANG], seed);
        let id = run.bounty.unwrap().id;
        assert!(["eleven_activations", "over_3000_atk"].contains(&id.as_str()), "{id}");
    }
    assert!(bounty_possible(&db, &[SILVER_FANG], "five_monsters"));
    assert!(!bounty_possible(&db, &[SILVER_FANG], "fusion_summon"));

    let run = save.rogue.as_mut().unwrap();
    run.bounty = Some(Bounty { id: "over_3000_atk".into(), title: "Heavy Hitter".into(), description: String::new(), reward: 77 });
    let met = stats(|s| { s.highest_atk = 3100; });
    let short = stats(|s| { s.highest_atk = 3000; });
    let mut score = scorecard(true, false, &met);
    let base = score.total;
    run.sigil_coins(&data, true, &met, &mut score);
    assert_eq!(score.total, base + 77);
    let mut score = scorecard(true, false, &short);
    let base = score.total;
    run.sigil_coins(&data, true, &short, &mut score);
    assert_eq!(score.total, base);
    let b = |id: &str| Bounty { id: id.into(), title: String::new(), description: String::new(), reward: 50 };
    assert!(bounty_met(&b("five_monsters"), &stats(|s| { s.most_monsters = 5; })));
    assert!(!bounty_met(&b("five_monsters"), &stats(|s| { s.most_monsters = 4; })));
    assert!(bounty_met(&b("eleven_activations"), &stats(|s| { s.spells = 6; s.traps = 2; s.monster_effects = 3; })));
    assert!(bounty_met(&b("fusion_summon"), &stats(|s| { s.fusion_summons = 1; })));
    assert!(bounty_met(&b("ritual_summon"), &stats(|s| { s.ritual_summons = 1; })));
    // Without Bounty List, none is kept.
    let mut save = save_with(&[], &[SILVER_FANG; 20]);
    save.prepare_run(&db, &data);
    assert!(save.rogue.as_ref().unwrap().bounty.is_none());
}

// Upstream: prepare_duel, Protection Charm removes 1 random curse (with
// duplicates, one copy) for the duel, unless Relic Seal is among them.
#[test]
fn protection_charm_lifts_one_curse_unless_relic_seal() {
    let data = data();
    let mut run = run_with(&data, &["protection_charm"]);
    run.curses = vec!["frailty".into(), "tax".into(), "frailty".into()];
    run.curse_seed = 42;
    let lifted = run.warded_curses(&data);
    assert_eq!(lifted.len(), 1);
    assert_eq!(run.duel_curses(&data).len(), 2);
    run.curses.push("relic_seal".into());
    assert!(run.warded_curses(&data).is_empty());
    assert_eq!(run.duel_curses(&data).len(), 4);
    // Not a Shadow Duel: nothing to lift.
    run.curses.clear();
    assert!(run.warded_curses(&data).is_empty());
    // Without the charm, all stay.
    let mut run = run_with(&data, &[]);
    run.curses = vec!["frailty".into()];
    assert_eq!(run.duel_curses(&data), vec!["frailty".to_string()]);
}

#[test]
fn choice_texts_show_on_the_sigil() {
    let data = data();
    let db = db();
    let mut run = run_with(&data, &["dna_rewrite", "magic_mirror", "merchant_urn"]);
    run.chosen.insert("dna_rewrite".into(), Chosen::Race("winged".into()));
    run.mirror_copy = Some("merchant_urn".into());
    let dna = data.sigil("dna_rewrite").unwrap();
    assert!(run.sigil_text(&data, Some(&db), dna).ends_with("Chosen: Winged Beast."));
    let mirror = data.sigil("magic_mirror").unwrap();
    assert!(run.sigil_text(&data, Some(&db), mirror).contains("Copying \"Merchant Urn\""));
}

// The duel gets the run's choices for the player only (set by the UI from
// `duel_rules`); under Relic Seal a sealed choice sigil's choice is gone
// too (upstream: a sealed relic's `has` is false).
#[test]
fn relic_seal_drops_a_sealed_choice() {
    let data = data();
    let db = db();
    let mut run = run_with(&data, &["dna_rewrite", "weighted_coins", "merchant_urn"]);
    run.chosen.insert("dna_rewrite".into(), Chosen::Race("dragon".into()));
    run.chosen.insert("weighted_coins".into(), Chosen::Coin(true));
    run.curses = vec!["relic_seal".into()];
    for seed in 0..12 {
        run.curse_seed = seed;
        let mut cfg = DuelConfig::default();
        (cfg.treat_as[1], cfg.luck[1]) = run.duel_rules(&data);
        apply_curses(&run, &data, &db, 1, &mut cfg, &mut Default::default());
        let kept: Vec<String> = run.unsealed(&data, &sealed(3, seed, run.round)).iter().map(|s| s.id.clone()).collect();
        assert_eq!(cfg.treat_as[1].race.is_some(), kept.contains(&"dna_rewrite".to_string()), "{kept:?}");
        assert_eq!(cfg.luck[1].coin.is_some(), kept.contains(&"weighted_coins".to_string()));
        assert!(cfg.treat_as[0].is_empty());
        assert_eq!(cfg.luck[0], Luck::default());
    }
}
