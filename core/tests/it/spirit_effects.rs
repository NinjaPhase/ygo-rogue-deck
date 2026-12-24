//! Spirit Mode in a Duel (`core/scripts/spirit`): the Duel Spirit's Spell
//! Counters, its passive, each group at each Rank, the sigils and the buffs.

use duel_core::*;

use crate::common::*;

const DM: CardId = 46986414; // DARK spellcaster L7 2500/2100
const SKILLED: CardId = 73752131; // DARK spellcaster L4 1900/1700
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const FANG: CardId = 90357090; // EARTH beast L3 1200/800
const BLUE_EYES: CardId = 89631139;
const RELINQUISHED: CardId = 64631466; // spellcaster ritual L1
const RITE: CardId = 41426869; // Black Illusion Ritual
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const AXE: CardId = 40619825; // Axe of Despair, +1000
const SWORD: CardId = 61854111; // Legendary Sword, Warriors +300/+300
const LIBRARY: CardId = 70791313; // Royal Magical Library: removes 3 counters
const CANNON: CardId = 32062913; // Mega Ton Magical Cannon: removes 10
const JAMMER: CardId = 77414722;
const JAR: CardId = 83968380;

const ATT: Position = Position::FaceUpAttack;
const SET: Position = Position::FaceDownDefense;
const PASSIVE: &str = "violet_arcanist";
const KNIGHT: &str = "knights_command";
const DRAGON: &str = "untapped_power";

/// What `ids` are in a Duel: `arcana:2` is Arcana at Rank II.
fn cards(ids: &[&str]) -> (Vec<SigilCard>, Vec<String>) {
    let (data, db) = (spirit_data(), db());
    let mut groups = Vec::new();
    let of = |id: &&str| {
        let (id, rank) = id.split_once(':').map_or((*id, 0), |(a, n)| (a, n.parse().unwrap()));
        if rank > 0 {
            groups.push(id.to_string());
        }
        SigilCard { carried: rank, ..data.sigil(id).unwrap().duel_card(&db).unwrap_or_else(|| panic!("{id} has no script")) }
    };
    let list = ids.iter().map(of).collect();
    (list, groups)
}

fn dark_magician(groups: Vec<String>) -> DuelSpirit {
    DuelSpirit { card: DM, races: vec!["spellcaster".into()], groups, ..Default::default() }
}

/// The start of a Duel player 0 plays as Dark Magician with `ids`, both
/// Decks `deck`.
fn new_duel(ids: &[&str], deck: &[CardId]) -> Duel {
    rich_duel(ids, deck, 0, &[])
}

/// [`new_duel`], player 0 bringing `coins` and having won the cards `won`
/// from the card roulette.
fn rich_duel(ids: &[&str], deck: &[CardId], coins: u32, won: &[CardId]) -> Duel {
    let (mine, groups) = cards(ids);
    let mut main = vec![FANG; 40 - deck.len()];
    main.extend(deck);
    let cfg = DuelConfig { sigils: [mine, Vec::new()], spirits: [Some(DuelSpirit { coins, won: won.to_vec(), ..dark_magician(groups) }), None], ..Default::default() };
    Duel::new(db(), [main.clone(), main], cfg).unwrap().0
}

/// Player 0's Main Phase 1 in turn 3, holding `hand`.
fn spirit(ids: &[&str], hand: &[CardId]) -> Duel {
    rich(ids, hand, 0, &[])
}

/// [`spirit`], with `coins` and the cards `won`.
fn rich(ids: &[&str], hand: &[CardId], coins: u32, won: &[CardId]) -> Duel {
    let mut d = rich_duel(ids, &[], coins, won);
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// Player 0 activates the card in their hand, and it all resolves.
fn cast(d: &mut Duel, id: CardId) {
    activate(d, id, vec![]);
    run(d);
}

fn sigil(i: usize) -> CardRef {
    CardRef::sigil(0, i)
}

fn usable(d: &Duel, i: usize) -> bool {
    !options_at(d, sigil(i)).is_empty()
}

fn use_sigil(d: &mut Duel, i: usize) {
    let targets = options_at(d, sigil(i)).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source: sigil(i), targets }).unwrap();
}

/// Everything resolves; each question is answered `yes`, each pick takes
/// its first card.
fn answering(d: &mut Duel, yes: bool) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        let a = match d.prompt().kind {
            PromptKind::Ask { .. } => Action::Answer { yes },
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Pick { .. } | PromptKind::ChooseTargets { .. } => d.legal_actions().remove(0),
            _ => return ev,
        };
        ev.extend(d.apply(a).unwrap());
    }
}

/// `n` counters on player 0's Spirit, by its passive, one a turn's worth at
/// a time.
fn counters(d: &mut Duel, n: usize) {
    let hand = d.players[0].hand.clone();
    for _ in 0..n {
        d.players[0].hand = vec![RAIGEKI].into();
        place(d, 1, 4, FANG, ATT);
        cast(d, RAIGEKI);
        d.turn += 2;
    }
    d.players[0].hand = hand;
    d.players[0].graveyard.clear();
}

/// Pass the windows, using what triggered, until a card is to be picked.
fn run_to_pick(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => d.apply(Action::Pass).unwrap(),
            PromptKind::ChooseTargets { source } => d.apply(Action::Activate { source, targets: vec![] }).unwrap(),
            _ => break,
        };
    }
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "{:?}", d.prompt());
}

/// The cards that can be picked now.
fn picks(d: &Duel) -> Vec<CardId> {
    d.legal_actions().iter().filter_map(|a| match a { Action::Pick { card } => d.card_at(*card), _ => None }).collect()
}

fn deck_has(d: &mut Duel, ids: &[CardId]) {
    for &c in ids {
        d.players[0].deck.push(duel_core::pile::Card::from(c));
    }
}

// ------------------------------------ Command Knight, Baby Dragon, their sigils

const BUSTER: CardId = 78193831; // Buster Blader: warrior L7, an Effect Monster
const WASTELAND: CardId = 5438492; // Warrior Lady of the Wasteland: EARTH warrior L4
const SKULL: CardId = 70781052; // Summoned Skull: Normal L6
const HAYABUSA: CardId = 21015833; // Hayabusa Knight: warrior L3, attacks twice

/// The Tributes `id`, in player 0's hand, can be Normal Summoned with.
fn tributes_for(d: &Duel, id: CardId) -> Vec<Vec<usize>> {
    let at = hand_ref(d, 0, id).idx;
    d.legal_actions().into_iter().filter_map(|a| match a { Action::NormalSummon { hand_idx, tributes } if hand_idx == at => Some(tributes), _ => None }).collect()
}

fn summon(d: &mut Duel, id: CardId) {
    let (hand_idx, tributes) = (hand_ref(d, 0, id).idx, tributes_for(d, id).remove(0));
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

/// Player 0's monster in `zone` can declare an attack now.
fn can_attack(d: &Duel, zone: usize) -> bool {
    !attack_options(d, zone).is_empty()
}

/// Player 0's Battle Phase, the opponent with an open field and many LP.
fn to_battle(d: &mut Duel) {
    d.players[1].lp = 50_000;
    to_phase(d, Phase::Battle);
}

fn attack(d: &mut Duel, zone: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker: zone, target }).unwrap();
    pass_windows(d);
}

#[test]
fn command_knight_gives_warriors_atk() {
    let mut d = spirit(&[KNIGHT], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1), stats(&d, 1, 0)), ((1600, 1200), (1200, 800), (1400, 1200)));
}

#[test]
fn command_knight_brings_a_second_warrior_once_per_turn() {
    let hand = [CELTIC, WASTELAND, SKILLED, WASTELAND, BUSTER, FANG];
    let mut d = spirit(&[KNIGHT], &hand);
    summon(&mut d, CELTIC);
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [WASTELAND; 2], "Level 4 or lower Warriors only");
    run(&mut d);
    // Zones fill from the centre.
    assert_eq!(monsters(&d, 0), [WASTELAND, CELTIC]);
    // Another Normal Summon the same turn: used up.
    d.players[0].normal_summoned_this_turn = false;
    d.players[0].hand = vec![CELTIC, WASTELAND].into();
    summon(&mut d, CELTIC);
    assert!(!use_trigger(&mut d));

    // Not for another Type, and not with no Warrior to bring.
    let mut d = spirit(&[KNIGHT], &hand);
    summon(&mut d, FANG);
    assert!(!use_trigger(&mut d));
    let mut d = spirit(&[KNIGHT], &[CELTIC, FANG, BUSTER]);
    summon(&mut d, CELTIC);
    assert!(!use_trigger(&mut d));
    // It may be passed on.
    let mut d = spirit(&[KNIGHT], &hand);
    summon(&mut d, CELTIC);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [CELTIC]);
}

#[test]
fn baby_dragons_small_monsters_are_two_tributes_for_a_normal_monster() {
    let mut d = spirit(&[DRAGON], &[BLUE_EYES, BUSTER, SKULL]);
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!(tributes_for(&d, BLUE_EYES), [vec![0]]);
    assert!(tributes_for(&d, BUSTER).is_empty(), "an Effect Monster");
    assert_eq!(tributes_for(&d, SKULL), [vec![0]]);
    summon(&mut d, BLUE_EYES);
    pass_windows(&mut d);
    assert_eq!((monsters(&d, 0), d.players[0].graveyard.to_vec()), (vec![BLUE_EYES], vec![FANG]));

    // Level 4, face-down, the opponent's: 1 Tribute, or none.
    let mut d = spirit(&[DRAGON], &[BLUE_EYES]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, FANG, SET);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!(tributes_for(&d, BLUE_EYES), [vec![0, 1]]);
    place(&mut d, 0, 2, FANG, SET);
    d.players[0].monsters[1].as_mut().unwrap().position = Position::FaceUpDefense;
    assert!(tributes_for(&d, BLUE_EYES).contains(&vec![1]), "one of any number");
    // Only its own player's.
    let mut d = spirit(&[], &[BLUE_EYES]);
    place(&mut d, 0, 0, FANG, ATT);
    assert!(tributes_for(&d, BLUE_EYES).is_empty());
}

#[test]
fn baby_dragon_attacks_again_in_a_row_once_per_turn() {
    let mut d = spirit(&[DRAGON], &[]);
    for (z, id) in [(0, FANG), (1, FANG), (2, CELTIC)] {
        place(&mut d, 0, z, id, ATT);
    }
    to_battle(&mut d);
    // Not a Level 4 one.
    attack(&mut d, 2, AttackTarget::Direct);
    assert!(!can_attack(&d, 2));
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(can_attack(&d, 0) && can_attack(&d, 1), "again, or another");
    attack(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 50_000 - 1400 - 1200 * 2);
    assert!(!can_attack(&d, 0), "once again");
    attack(&mut d, 1, AttackTarget::Direct);
    assert!(!can_attack(&d, 1), "once per turn");
}

#[test]
fn baby_dragons_second_attack_is_in_a_row() {
    let mut d = spirit(&[DRAGON], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    attack(&mut d, 1, AttackTarget::Direct);
    assert!(!can_attack(&d, 0), "another attacked in between");
    assert!(can_attack(&d, 1), "not used yet");
    // The next turn it can again.
    attack(&mut d, 1, AttackTarget::Direct);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(can_attack(&d, 0));
}

#[test]
fn baby_dragons_attack_comes_after_the_monsters_own() {
    let mut d = spirit(&[DRAGON], &[]);
    place(&mut d, 0, 0, HAYABUSA, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    to_battle(&mut d);
    for _ in 0..2 {
        attack(&mut d, 0, AttackTarget::Direct);
    }
    // Its own two didn't use the Spirit's: the other can have it, or it.
    let mut other = d.clone();
    attack(&mut other, 1, AttackTarget::Direct);
    assert!(can_attack(&other, 1));
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(!can_attack(&d, 0));
    attack(&mut d, 1, AttackTarget::Direct);
    assert!(!can_attack(&d, 1));
}

#[test]
fn roll_call_lets_you_choose_the_warrior() {
    let mut d = new_duel(&["roll_call"], &[CELTIC, WASTELAND, BUSTER, POT]);
    run_to_pick(&mut d);
    let mut from = picks(&d);
    // Those drawn in the opening hand aren't in the Deck.
    let drawn = |id: CardId| d.players[0].hand.to_vec().contains(&id);
    let mut want: Vec<CardId> = [WASTELAND, CELTIC].into_iter().filter(|&c| !drawn(c)).collect();
    from.sort();
    want.sort();
    assert_eq!(from, want);
    let (hand, deck) = (d.players[0].hand.len(), d.players[0].deck.len());
    let (n, last) = (from.len() - 1, d.legal_actions());
    d.apply(last[n].clone()).unwrap();
    answering(&mut d, true);
    assert_eq!((d.players[0].hand.len(), d.players[0].deck.len()), (hand + 1, deck - 1));

    // With none in the Deck nothing is asked.
    let mut d = new_duel(&["roll_call"], &[BUSTER]);
    assert!(!matches!(d.prompt().kind, PromptKind::Pick { .. }));
    pass_windows(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::Pick { .. }));
}

#[test]
fn watering_can_grows_a_small_monster_for_good() {
    let mut d = spirit(&["watering_can"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 0, 2, FANG, SET);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!(options_at(&d, sigil(0)), [vec![CardRef::monster(0, 0)]]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(stats(&d, 0, 0), (1500, 1100));
    assert!(!usable(&d, 0));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(stats(&d, 0, 0), (1500, 1100));
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(stats(&d, 0, 0), (1800, 1400));
}

/// Baby Dragon's focus is a Level: Level 3 or lower, of any Type.
#[test]
fn a_focus_can_be_a_level() {
    let (mine, groups) = cards(&["stand_together"]);
    let baby = DuelSpirit { card: 88819587, max_level: Some(3), groups, ..Default::default() };
    let cfg = DuelConfig { sigils: [mine, Vec::new()], spirits: [Some(baby), None], ..Default::default() };
    let mut d = Duel::new(db(), [vec![FANG; 40], vec![FANG; 40]], cfg).unwrap().0;
    to_phase(&mut d, Phase::Main1);
    for (z, id) in [(0, 88819587), (1, FANG), (2, CELTIC), (3, RELINQUISHED)] {
        place(&mut d, 0, z, id, ATT);
    }
    assert_eq!((0..4).map(|z| atk(&d, 0, z)).collect::<Vec<_>>(), [1200, 1700, 1400, 500]);
}

// ------------------------------------------------- the Spirit and its passive

#[test]
fn the_passive_counts_the_first_spell_of_each_turn_up_to_three() {
    let mut d = spirit(&[PASSIVE], &[POT, POT]);
    cast(&mut d, POT);
    assert_eq!(d.spirit_counters(0), 1);
    cast(&mut d, POT);
    assert_eq!(d.spirit_counters(0), 1, "the second this turn");
    d.turn += 2;
    counters(&mut d, 4);
    assert_eq!((d.spirit_counters(0), d.spirit_counter_max(0)), (3, 3));
    assert_eq!(d.spirit_counters(1), 0);
}

#[test]
fn the_passive_trades_three_counters_for_a_spell_once_per_turn() {
    let mut d = spirit(&[PASSIVE], &[]);
    counters(&mut d, 2);
    d.players[0].graveyard = vec![POT, FANG].into();
    assert!(!usable(&d, 0), "2 counters");
    counters(&mut d, 1);
    assert!(!usable(&d, 0), "no Spell in the GY");
    d.players[0].graveyard = vec![POT, FANG].into();
    use_sigil(&mut d, 0);
    assert_eq!(d.spirit_counters(0), 0, "removed as its cost");
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), vec![POT]);
    assert!(!usable(&d, 0));
}

#[test]
fn a_negated_spell_was_still_the_first_but_never_resolves() {
    let mut d = spirit(&[PASSIVE, "spellbook:2"], &[POT, POT]);
    set_trap(&mut d, 1, 2, JAMMER);
    d.players[1].hand = vec![FANG].into();
    activate(&mut d, POT, vec![]);
    // The passive's counter, which no chain waits for.
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    }
    assert!(respond(&mut d, CardRef::spell_trap(1, 2), |_| true));
    run(&mut d);
    assert_eq!(d.spirit_counters(0), 1);
    assert_eq!(d.players[0].hand.len(), 1, "no draw");
    cast(&mut d, POT);
    assert_eq!((d.spirit_counters(0), d.players[0].hand.len()), (1, 2), "the second Spell is no first");
}

// ------------------------------------------------------------------ Arcana

#[test]
fn arcana_counts_every_spell_and_makes_spellcasters_stronger() {
    let mut d = spirit(&["arcana:1"], &[POT, POT, POT, POT]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    cast(&mut d, POT);
    assert_eq!((d.spirit_counters(0), atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 1, 0)), (1, 2000, 1200, 1900));
    for _ in 0..3 {
        cast(&mut d, POT);
    }
    assert_eq!((d.spirit_counters(0), atk(&d, 0, 0)), (3, 2200));
    assert!(!usable(&d, 0), "Rank I has no other effect");
}

#[test]
fn arcana_and_the_passive_each_count_the_first_spell() {
    let mut d = spirit(&["arcana:1", PASSIVE], &[POT, POT]);
    cast(&mut d, POT);
    assert_eq!(d.spirit_counters(0), 2);
}

#[test]
fn arcana_two_holds_six_and_draws_for_three() {
    let mut d = spirit(&["arcana:2"], &[]);
    assert_eq!(d.spirit_counter_max(0), 6);
    counters(&mut d, 7);
    assert_eq!(d.spirit_counters(0), 6);
    place(&mut d, 1, 0, FANG, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((d.spirit_counters(0), d.players[0].hand.len()), (3, 1));
    assert!(d.players[1].monsters[0].is_some(), "Rank II can't destroy");
    assert!(!usable(&d, 0), "once per turn");
}

#[test]
fn arcana_three_destroys_a_card_or_draws() {
    for destroy in [true, false] {
        let mut d = spirit(&["arcana:3"], &[]);
        counters(&mut d, 3);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        d.players[1].monsters[4] = None;
        use_sigil(&mut d, 0);
        answering(&mut d, destroy);
        assert_eq!(d.players[1].monsters[0].is_none(), destroy);
        assert_eq!(d.players[0].hand.len(), usize::from(!destroy));
    }
}

#[test]
fn counters_over_a_fallen_maximum_stay() {
    let mut d = spirit(&["arcana:1", "true_form"], &[]);
    place(&mut d, 0, 0, DM, ATT);
    assert_eq!(d.ranks(0), vec![("arcana".to_string(), 2)]);
    counters(&mut d, 5);
    d.players[0].monsters[0] = None;
    assert_eq!((d.spirit_counters(0), d.spirit_counter_max(0)), (5, 3));
    counters(&mut d, 1);
    assert_eq!(d.spirit_counters(0), 5, "none can be added");
}

// ------------------------------------------------------------------ Armory

#[test]
fn armory_strengthens_equipped_warriors_and_focus_monsters() {
    let mut d = spirit(&["armory:1"], &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!(atk(&d, 0, 0), 1900);
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 1900 + 1000 + 300);
    assert_eq!(atk(&d, 0, 1), 1200);
}

#[test]
fn armory_two_takes_an_equip_spell_back_in_your_end_phase() {
    for (rank, back) in [("armory:1", false), ("armory:2", true)] {
        let mut d = spirit(&[rank], &[]);
        d.players[0].graveyard = vec![AXE, POT].into();
        to_phase(&mut d, Phase::End);
        assert_eq!(d.players[0].hand.contains(&AXE), back, "{rank}");
        assert!(!d.players[0].hand.contains(&POT));
    }
}

#[test]
fn armory_three_equips_from_the_deck() {
    let mut d = spirit(&["armory:3"], &[]);
    deck_has(&mut d, &[SWORD, POT]);
    place(&mut d, 0, 0, SKILLED, ATT);
    assert!(!usable(&d, 0), "Legendary Sword only fits a Warrior");
    place(&mut d, 0, 1, FANG, ATT);
    assert!(!usable(&d, 0));
    place(&mut d, 0, 2, CELTIC, SET);
    assert!(!usable(&d, 0), "face-down");
    place(&mut d, 0, 2, CELTIC, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(atk(&d, 0, 2), 1400 + 300 + 300);
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 1);
    assert!(!usable(&d, 0));
    // With no free zone it can't.
    let mut d = spirit(&["armory:3"], &[]);
    deck_has(&mut d, &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    assert!(usable(&d, 0));
    for z in 0..5 {
        set_trap(&mut d, 0, z, JAR);
    }
    assert!(!usable(&d, 0));
}

// --------------------------------------------------------------- Spellbook

#[test]
fn spellbook_strengthens_focus_monsters_this_turn() {
    let mut d = spirit(&["spellbook:1"], &[POT, POT]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    cast(&mut d, POT);
    cast(&mut d, POT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (2200, 1200));
    assert_eq!(d.players[0].hand.len(), 4, "Rank I draws nothing");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1900);
}

#[test]
fn spellbook_two_draws_after_the_first_spell_resolved() {
    let mut d = spirit(&["spellbook:2"], &[POT, POT]);
    cast(&mut d, POT);
    assert_eq!(d.players[0].hand.len(), 1 + 2 + 1);
    cast(&mut d, POT);
    assert_eq!(d.players[0].hand.len(), 3 + 2, "only the first");
}

#[test]
fn spellbook_three_sets_that_spell() {
    for yes in [true, false] {
        let mut d = spirit(&["spellbook:3"], &[POT]);
        activate(&mut d, POT, vec![]);
        answering(&mut d, yes);
        let set: Vec<CardId> = d.players[0].spell_traps.iter().flatten().map(|c| c.card).collect();
        assert_eq!(set, if yes { vec![POT] } else { vec![] });
        assert_eq!(in_grave(&d, 0, POT), !yes);
        assert_eq!(d.players[0].hand.len(), 3, "Rank II's draw too");
    }
}

#[test]
fn spellbook_three_asks_nothing_of_a_spell_that_stays() {
    let mut d = spirit(&["spellbook:3"], &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    answering(&mut d, true);
    assert_eq!(atk(&d, 0, 0), 1900 + 1000 + 300);
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 1);
}

// ------------------------------------------------------- Reflection Mirror

/// Player 1 destroys player 0's `victim` with Dark Hole.
fn dark_hole(d: &mut Duel, victim: CardId) {
    place(d, 0, 0, victim, ATT);
    next_turn(d, Phase::Main1);
    d.players[1].hand = vec![DARK_HOLE].into();
    let source = CardRef::hand(1, 0);
    let targets = options_at(d, source).remove(0);
    d.apply(Action::Activate { source, targets }).unwrap();
}

#[test]
fn reflection_mirror_destroys_as_its_rank_says() {
    for (rank, spells, monsters_left) in [("reflection_mirror:1", 1, 1), ("reflection_mirror:2", 0, 1), ("reflection_mirror:3", 1, 0)] {
        let mut d = spirit(&[rank], &[]);
        set_trap(&mut d, 1, 0, JAR);
        set_trap(&mut d, 1, 1, JAR);
        dark_hole(&mut d, SKILLED);
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "{rank}: {:?}", d.prompt());
        place(&mut d, 1, 0, FANG, ATT);
        run(&mut d);
        assert_eq!(d.players[1].spell_traps.iter().flatten().count(), spells, "{rank}");
        assert_eq!(monsters(&d, 1).len(), monsters_left, "{rank}");
    }
}

#[test]
fn reflection_mirror_isnt_offered_with_nothing_to_destroy() {
    let mut d = spirit(&["reflection_mirror:3"], &[]);
    dark_hole(&mut d, SKILLED);
    pass_windows(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "{:?}", d.prompt().kind);
}

#[test]
fn reflection_mirror_answers_only_focus_monsters() {
    let mut d = spirit(&["reflection_mirror:3"], &[]);
    set_trap(&mut d, 1, 0, JAR);
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);
}

// ------------------------------------------------------------------ sigils

#[test]
fn violet_staff_and_runed_blade() {
    let mut d = spirit(&["violet_staff", "runed_blade"], &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1)), ((2100, 1900), (1200, 800)));
    activate(&mut d, AXE, vec![CardRef::monster(0, 1)]);
    run(&mut d);
    assert_eq!(stats(&d, 0, 1), (1200 + 1000 + 300, 800));
}

#[test]
fn the_sigils_that_add_a_card_as_the_duel_starts() {
    for (id, card) in [("endless_inkwell", POT), ("chalk_circle", RITE), ("quartermasters_crate", AXE), ("drill_manual", CELTIC)] {
        let held = |ids: &[&str]| {
            let mut d = new_duel(ids, &[card; 12]);
            run(&mut d);
            d.players[0].hand.iter().filter(|&&c| c == card).count()
        };
        assert_eq!(held(&[id]), held(&[]) + 1, "{id}");
        let mut d = new_duel(&[id], &[]);
        run(&mut d);
        assert_eq!(d.players[0].hand.iter().filter(|&&c| c != FANG).count(), 0, "{id}: none in the Deck");
    }
}

#[test]
fn mana_prism_answers_each_removal_wherever_the_counters_were() {
    let mut d = spirit(&[PASSIVE, "mana_prism"], &[]);
    counters(&mut d, 3);
    d.players[0].graveyard = vec![POT].into();
    let lp = d.players[1].lp;
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, lp - 300, "once for the three");
    assert_eq!(d.players[0].hand.to_vec(), vec![POT]);
    // Royal Magical Library's own cost.
    place(&mut d, 0, 0, LIBRARY, Position::FaceUpDefense);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    let source = CardRef::monster(0, 0);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, lp - 600);
}

#[test]
fn cards_cant_remove_the_spirits_counters() {
    let mut d = spirit(&["arcana:2", "mana_prism"], &[CANNON]);
    counters(&mut d, 6);
    let source = hand_ref(&d, 0, CANNON);
    assert!(options_at(&d, source).is_empty());
}

#[test]
fn cracked_orb_answers_your_spellcasters_only() {
    for (victim, dealt) in [(SKILLED, 300), (FANG, 0)] {
        let mut d = spirit(&["cracked_orb"], &[]);
        let lp = d.players[1].lp;
        dark_hole(&mut d, victim);
        run(&mut d);
        assert_eq!(d.players[1].lp, lp - dealt);
    }
    // Not one discarded, nor the opponent's.
    let mut d = spirit(&["cracked_orb"], &[RAIGEKI]);
    place(&mut d, 1, 0, SKILLED, ATT);
    let lp = d.players[1].lp;
    cast(&mut d, RAIGEKI);
    assert_eq!(d.players[1].lp, lp);
}

#[test]
fn ritual_bell_draws_once_per_turn() {
    let mut d = spirit(&["ritual_bell"], &[]);
    for drawn in [1, 0] {
        d.players[0].monsters = Default::default();
        d.players[0].hand = vec![RITE, RELINQUISHED, FANG].into();
        cast(&mut d, RITE);
        assert_eq!((monsters(&d, 0), d.players[0].hand.len()), (vec![RELINQUISHED], drawn));
    }
}

#[test]
fn runesmiths_hammer_and_whetstone() {
    let mut d = spirit(&["runesmiths_hammer", "whetstone"], &[AXE, POT]);
    place(&mut d, 0, 0, SKILLED, ATT);
    let lp = [d.players[0].lp, d.players[1].lp];
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    cast(&mut d, POT);
    assert_eq!([d.players[0].lp, d.players[1].lp], [lp[0] + 300, lp[1]]);
    // The equipped monster goes: so does the Axe.
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![DARK_HOLE].into();
    let source = CardRef::hand(1, 0);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, AXE));
    assert_eq!(d.players[1].lp, lp[1] - 300);
}

// ------------------------------------------------------------------- buffs

#[test]
fn true_form_raises_every_rank_while_you_control_dark_magician() {
    let mut d = spirit(&["arcana:1", "armory:3", "true_form", "shared_strength"], &[]);
    assert_eq!(d.ranks(0), vec![("arcana".into(), 1), ("armory".into(), 3)]);
    place(&mut d, 0, 0, DM, SET);
    assert_eq!(d.ranks(0)[0].1, 1, "face-down");
    place(&mut d, 0, 0, DM, ATT);
    assert_eq!(d.ranks(0), vec![("arcana".into(), 2), ("armory".into(), 3)]);
    assert_eq!(atk(&d, 0, 0), 2500 + 200 * 5, "Shared Strength counts them");
    place(&mut d, 1, 0, DM, ATT);
    d.players[0].monsters[0] = None;
    assert_eq!(d.ranks(0)[0].1, 1, "the opponent's doesn't count");
}

#[test]
fn quick_recall_removes_two() {
    let mut d = spirit(&[PASSIVE, "quick_recall"], &[]);
    counters(&mut d, 2);
    d.players[0].graveyard = vec![POT].into();
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((d.spirit_counters(0), d.players[0].hand.len()), (0, 1));
}

#[test]
fn knife_storm_counts_each_card_a_group_destroys() {
    let mut d = spirit(&["reflection_mirror:2", "knife_storm"], &[]);
    set_trap(&mut d, 1, 0, JAR);
    set_trap(&mut d, 1, 1, JAR);
    let lp = d.players[1].lp;
    dark_hole(&mut d, SKILLED);
    run(&mut d);
    assert_eq!(d.players[1].lp, lp - 800);
    // Not what a card of yours destroys.
    let mut d = spirit(&["arcana:3", "knife_storm"], &[RAIGEKI]);
    place(&mut d, 1, 0, FANG, ATT);
    let lp = d.players[1].lp;
    cast(&mut d, RAIGEKI);
    assert_eq!(d.players[1].lp, lp);
}

#[test]
fn masters_lesson_teaches_low_level_spellcasters() {
    let mut d = spirit(&[PASSIVE, "masters_lesson"], &[]);
    counters(&mut d, 3);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, DM, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (2200, 2500));
}

#[test]
fn manifest_summons_the_spirit_once_per_duel() {
    let mut d = spirit(&["manifest"], &[]);
    assert!(!usable(&d, 0), "none anywhere");
    deck_has(&mut d, &[DM]);
    d.players[0].graveyard = vec![DM].into();
    use_sigil(&mut d, 0);
    pass_windows(&mut d);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![DM]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!usable(&d, 0));
}

#[test]
fn stand_together_strengthens_the_others() {
    let mut d = spirit(&["stand_together"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    assert_eq!(atk(&d, 0, 0), 1900);
    place(&mut d, 0, 1, DM, ATT);
    place(&mut d, 0, 2, FANG, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2)), (2400, 2500, 1200));
    place(&mut d, 0, 3, DM, ATT);
    assert_eq!((atk(&d, 0, 1), atk(&d, 0, 3)), (3000, 3000), "each is the other's");
}

#[test]
fn unbroken_saves_the_spirits_monster_once_per_turn() {
    let mut d = spirit(&["unbroken"], &[DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, DM, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    cast(&mut d, DARK_HOLE);
    assert_eq!(monsters(&d, 0), vec![DM]);
    cast(&mut d, DARK_HOLE);
    assert!(monsters(&d, 0).is_empty());
    // By battle too.
    let mut d = spirit(&["unbroken"], &[]);
    place(&mut d, 0, 0, DM, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![DM]);
}

#[test]
fn loyal_return_and_keen_focus() {
    let mut d = spirit(&["loyal_return", "keen_focus"], &[SKILLED, CELTIC]);
    d.players[0].graveyard = vec![DM, SKILLED].into();
    let lp = d.players[0].lp;
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, lp + 500);
    to_phase(&mut d, Phase::End);
    assert!(d.players[0].hand.contains(&DM) && !d.players[0].hand.contains(&SKILLED));
    // Not a Warrior.
    let mut d = spirit(&["keen_focus"], &[CELTIC]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, lp);
}

#[test]
fn always_ready_and_lifeline() {
    let mut plain = new_duel(&[], &[]);
    let mut d = new_duel(&["always_ready"], &[]);
    run(&mut plain);
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), plain.players[0].hand.len() + 1);
    let mut d = spirit(&["lifeline"], &[]);
    d.players[0].lp = 200;
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: action::AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 100);
}

// ------------------------------------------------ coins and the card roulette

#[test]
fn treasury_two_gives_100_atk_for_each_100_coins_up_to_300() {
    for (rank, coins, gain) in [("treasury:1", 500, 0), ("treasury:2", 99, 0), ("treasury:2", 100, 100), ("treasury:2", 299, 200), ("treasury:2", 1000, 300)] {
        let mut d = rich(&[rank], &[], coins, &[]);
        place(&mut d, 0, 0, FANG, ATT);
        place(&mut d, 1, 0, FANG, ATT);
        assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1200 + gain, 1200), "{rank}, {coins} coins");
    }
}

#[test]
fn treasury_three_pays_50_coins_once_per_duel() {
    assert!(!usable(&rich(&["treasury:3"], &[], 49, &[]), 0), "too few coins");
    assert!(!usable(&rich(&["treasury:2"], &[], 500, &[]), 0), "Rank III's");
    let mut d = rich(&["treasury:3"], &[], 120, &[]);
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!(atk(&d, 0, 0), 1300);
    use_sigil(&mut d, 0);
    assert_eq!((d.coins(0), d.coins_paid(0)), (70, 50), "its cost");
    assert_eq!(atk(&d, 0, 0), 1200, "the coins left count");
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!usable(&d, 0), "once per Duel");
}

#[test]
fn souvenir_strengthens_your_own_cards_you_won() {
    let mut d = rich(&["souvenir"], &[], 0, &[FANG]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 1, 0)), (1500, 1400, 1200));
    // The opponent's copy, taken, isn't one you won.
    d.players[0].monsters[0].as_mut().unwrap().owner = Some(1);
    assert_eq!(atk(&d, 0, 0), 1200);
}

#[test]
fn doggy_bag_adds_a_card_you_won() {
    let mut d = rich_duel(&["doggy_bag"], &[POT], 0, &[POT]);
    run(&mut d);
    assert!(d.players[0].hand.contains(&POT));
    // None won: nothing happens.
    let mut d = rich_duel(&["doggy_bag"], &[], 0, &[POT]);
    let mut plain = new_duel(&[], &[]);
    run(&mut d);
    run(&mut plain);
    assert_eq!(d.players[0].hand.len(), plain.players[0].hand.len());
}

/// Player 0's `mine` attacks player 1's `theirs`: the coins promised after.
fn battle(id: &str, mine: CardId, theirs: CardId, pos: Position) -> Vec<(String, u32)> {
    let mut d = spirit(&[id], &[]);
    place(&mut d, 0, 0, mine, ATT);
    place(&mut d, 1, 0, theirs, pos);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    d.coins_if_won(0)
}

#[test]
fn prize_belt_pays_for_level_4_monsters_kills() {
    let five = vec![("prize_belt".to_string(), 5)];
    assert_eq!(battle("prize_belt", SKILLED, FANG, ATT), five);
    assert_eq!(battle("prize_belt", DM, FANG, ATT), [], "Level 7");
    assert_eq!(battle("prize_belt", FANG, SKILLED, ATT), [], "it lost");
    assert_eq!(battle("prize_belt", SKILLED, SKILLED, ATT), five, "both destroyed");
    // Attacked, it counts too; and never over 25.
    let mut d = spirit(&["prize_belt"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    for n in 1..=6 {
        next_turn(&mut d, Phase::Main1);
        if d.turn_player == 0 {
            next_turn(&mut d, Phase::Main1);
        }
        place(&mut d, 1, 0, FANG, ATT);
        d.players[0].lp = 8000;
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        run(&mut d);
        assert_eq!(d.coins_if_won(0), [("prize_belt".to_string(), (5 * n).min(25))]);
    }
    assert_eq!(d.coins_if_won(1), []);
}

#[test]
fn wanted_poster_pays_for_monsters_weak_to_the_attribute() {
    const ELF: CardId = 15025844; // Mystical Elf, LIGHT L4 800/2000
    const HINOTAMA: CardId = 96851799; // Hinotama Soul, FIRE L2 600/500
    let five = vec![("wanted_poster".to_string(), 5)];
    assert_eq!(battle("wanted_poster", SKILLED, ELF, ATT), five, "DARK beats LIGHT");
    assert_eq!(battle("wanted_poster", BLUE_EYES, SKILLED, ATT), five, "LIGHT beats DARK");
    assert_eq!(battle("wanted_poster", CELTIC, HINOTAMA, SET), five, "EARTH beats FIRE, face-down before");
    assert_eq!(battle("wanted_poster", CELTIC, FANG, ATT), [], "EARTH and EARTH");
    assert_eq!(battle("wanted_poster", SKILLED, HINOTAMA, ATT), [], "DARK and FIRE");
}

/// Each of the six beats one other, and is beaten by one.
#[test]
fn each_attribute_beats_one_and_divine_none() {
    let all = ["light", "dark", "water", "earth", "fire", "wind", "divine"];
    for a in &all[..6] {
        assert_eq!(all.iter().filter(|b| engine::beats(a, b)).count(), 1, "{a}");
        assert_eq!(all.iter().filter(|b| engine::beats(b, a)).count(), 1, "{a}");
    }
    assert!(all.iter().all(|b| !engine::beats("divine", b)));
    assert!(engine::beats("WATER", "earth") && engine::beats("wind", "water") && !engine::beats("water", "fire"));
}

#[test]
fn pawn_ticket_pays_for_each_card_you_banish_from_your_gy() {
    const SOUL_RELEASE: CardId = 5758500;
    let mut d = spirit(&["pawn_ticket"], &[SOUL_RELEASE]);
    d.players[0].graveyard = vec![FANG, POT].into();
    d.players[1].graveyard = vec![FANG].into();
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 0), CardRef::grave(0, 1), CardRef::grave(1, 0)]);
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.coins_if_won(0), [("pawn_ticket".to_string(), 10)], "not for the opponent's card");
    // Banished by the opponent: nothing.
    let mut d = spirit(&["pawn_ticket"], &[]);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SOUL_RELEASE].into();
    d.players[0].graveyard = vec![FANG].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 1);
    assert_eq!(d.coins_if_won(0), []);
}

// ------------------------------------------------- Old Guard and Storybook

const ELF: CardId = 15025844; // Mystical Elf, LIGHT L4 800/2000
const SOUL: CardId = 96851799; // Hinotama Soul, FIRE L2 600/500
const MADOOR: CardId = 85639257; // Aqua Madoor, WATER L4
const RAIDER: CardId = 14898066; // Vorse Raider, DARK L4 1900/1200
const ALT_DM: CardId = 36996508; // Dark Magician, other art
// Every one a Normal Monster, SKILLED isn't; POT is a Normal Spell.

#[test]
fn old_guard_strengthens_normal_monsters() {
    let mut d = spirit(&["old_guard:1"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1), stats(&d, 1, 0)), ((1400, 1000), (1900, 1700), (1200, 800)));
    // A Token is one; a Fusion Monster with no effect isn't.
    const LAMB: CardId = 60764582; // 0/0
    const CHARUBIN: CardId = 37421579; // 1100/800
    place(&mut d, 0, 2, LAMB, ATT);
    place(&mut d, 0, 3, CHARUBIN, ATT);
    assert_eq!((stats(&d, 0, 2), stats(&d, 0, 3)), ((200, 200), (1100, 800)));
}

#[test]
fn old_guard_two_takes_a_normal_monster_back_in_your_standby_phase() {
    for (rank, back) in [("old_guard:1", false), ("old_guard:2", true)] {
        let mut d = spirit(&[rank], &[]);
        d.players[0].graveyard = vec![POT, SKILLED, CELTIC].into();
        next_turn(&mut d, Phase::End);
        assert!(!d.players[0].hand.contains(&CELTIC), "{rank}: the opponent's Standby Phase");
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.players[0].hand.contains(&CELTIC), back, "{rank}");
        assert_eq!((in_grave(&d, 0, POT), in_grave(&d, 0, SKILLED)), (true, true));
    }
}

#[test]
fn old_guard_three_protects_normal_monsters_from_card_effects() {
    for (rank, left) in [("old_guard:2", vec![]), ("old_guard:3", vec![CELTIC])] {
        let mut d = spirit(&[rank], &[]);
        place(&mut d, 0, 1, SKILLED, ATT);
        place(&mut d, 1, 0, FANG, ATT);
        dark_hole(&mut d, CELTIC);
        run(&mut d);
        assert_eq!((monsters(&d, 0), monsters(&d, 1)), (left, vec![]), "{rank}");
    }
    // Not from battle.
    let mut d = spirit(&["old_guard:3"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn storybook_counts_different_names_up_to_five() {
    let mut d = spirit(&["storybook:1"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    for (grave, more) in [
        (vec![], 0),
        (vec![POT, SKILLED], 0),
        (vec![FANG, FANG, CELTIC], 200),
        (vec![DM, ALT_DM], 100),
        (vec![FANG, CELTIC, ELF, SOUL, MADOOR], 500),
        (vec![FANG, CELTIC, ELF, SOUL, MADOOR, RAIDER, DM], 500),
    ] {
        d.players[1].graveyard = vec![BLUE_EYES].into();
        d.players[0].graveyard = grave.clone().into();
        assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1900 + more, 1900), "{grave:?}");
    }
}

#[test]
fn storybook_two_trades_three_for_a_card_once_per_turn() {
    let mut d = spirit(&["storybook:2"], &[]);
    d.players[0].graveyard = vec![POT, SKILLED, FANG, CELTIC].into();
    assert!(!usable(&d, 0), "two of them");
    d.players[0].graveyard = vec![POT, SKILLED, FANG, CELTIC, FANG, ELF, ELF, ELF].into();
    let deck = d.players[0].deck.len();
    use_sigil(&mut d, 0);
    answering(&mut d, true);
    assert_eq!((d.players[0].graveyard.len(), d.players[0].hand.len(), d.players[0].deck.len()), (5, 1, deck + 3 - 1));
    assert!(in_grave(&d, 0, POT) && in_grave(&d, 0, SKILLED));
    assert!(!usable(&d, 0), "once per turn");
    let mut d = spirit(&["storybook:1"], &[]);
    d.players[0].graveyard = vec![FANG, CELTIC, ELF].into();
    assert!(!usable(&d, 0), "Rank I");
}

#[test]
fn storybook_three_summons_from_the_gy_once_per_duel() {
    let mut d = spirit(&["storybook:3"], &[]);
    d.players[0].graveyard = vec![SKILLED].into();
    assert!(!usable(&d, 0));
    d.players[0].graveyard = vec![SKILLED, BLUE_EYES].into();
    for z in 0..5 {
        place(&mut d, 0, z, SKILLED, ATT);
    }
    assert!(!usable(&d, 0), "no free zone");
    d.players[0].monsters = Default::default();
    use_sigil(&mut d, 0);
    answering(&mut d, true);
    // Its position is the player's too.
    let position = d.legal_actions().remove(0);
    assert!(matches!(position, Action::ChoosePosition { .. }), "{position:?}");
    d.apply(position).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), [BLUE_EYES]);
    d.players[0].graveyard = vec![FANG].into();
    d.turn += 2;
    assert!(!usable(&d, 0), "once per Duel");
}

/// With both effects to use, its player says which.
#[test]
fn storybook_three_asks_which_effect() {
    for (index, summoned, grave) in [(0, 0, 0), (1, 1, 2)] {
        let mut d = spirit(&["storybook:3"], &[]);
        d.players[0].graveyard = vec![FANG, CELTIC, ELF].into();
        use_sigil(&mut d, 0);
        let options = d.declare_options().expect("a choice").1.to_vec();
        assert_eq!(options.len(), 2);
        assert!(options[0].starts_with("Shuffle 3") && options[1].starts_with("Special Summon 1"), "{options:?}");
        d.apply(Action::Declare { index }).unwrap();
        answering(&mut d, true);
        run(&mut d);
        assert_eq!((monsters(&d, 0).len(), d.players[0].graveyard.len()), (summoned, grave));
    }
}

#[test]
fn plain_steel_and_old_photograph() {
    let mut d = spirit(&["plain_steel", "old_photograph"], &[]);
    for (z, id) in [FANG, SKILLED, RAIDER, ELF].into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    place(&mut d, 1, 0, ELF, ATT);
    let all: Vec<_> = (0..4).map(|z| stats(&d, 0, z)).collect();
    assert_eq!(all, [(1500, 800), (1900, 1700), (2600, 1200), (1500, 2000)]);
    assert_eq!(atk(&d, 1, 0), 800);
}

#[test]
fn matching_scarves_counts_the_others_of_that_attribute() {
    let mut d = spirit(&["matching_scarves"], &[]);
    place(&mut d, 0, 0, RAIDER, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (1900, 1200), "alone");
    // Any monster counts, only a Normal Monster gains; not one face-down.
    place(&mut d, 0, 2, SKILLED, ATT);
    place(&mut d, 0, 3, DM, SET);
    place(&mut d, 1, 0, RAIDER, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2), atk(&d, 1, 0)), (2100, 1200, 1900, 1900));
    place(&mut d, 0, 3, DM, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 3)), (2300, 2900));
}

#[test]
fn lunch_box_feeds_each_normal_summon_of_a_normal_monster() {
    let summoned = |id: CardId, tributes: Vec<usize>, set: bool| {
        let mut d = spirit(&["lunch_box"], &[id]);
        for &z in &tributes {
            place(&mut d, 0, z, SKILLED, ATT);
        }
        let lp = d.players[0].lp;
        d.apply(if set { Action::SetMonster { hand_idx: 0, tributes } } else { Action::NormalSummon { hand_idx: 0, tributes } }).unwrap();
        run(&mut d);
        d.players[0].lp - lp
    };
    assert_eq!(summoned(FANG, vec![], false), 300);
    assert_eq!(summoned(BLUE_EYES, vec![0, 1], false), 300, "a Tribute Summon is one");
    assert_eq!(summoned(FANG, vec![], true), 0, "Set");
    assert_eq!(summoned(SKILLED, vec![], false), 0);
}

#[test]
fn tin_soldier_replaces_a_fallen_low_level_monster() {
    let fallen = |mine: CardId, deck: CardId| {
        let mut d = spirit(&["tin_soldier"], &[]);
        d.players[0].deck = vec![CELTIC, SKILLED, deck].into();
        place(&mut d, 0, 0, mine, ATT);
        place(&mut d, 1, 0, DM, ATT);
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        answering(&mut d, true);
        run(&mut d);
        assert!(in_grave(&d, 0, mine));
        d.players[0].hand.to_vec()
    };
    const KURIBOH: CardId = 40640057;
    assert_eq!(fallen(FANG, SOUL), [SOUL]);
    assert_eq!(fallen(KURIBOH, SOUL), [SOUL], "any Level 3 or lower monster");
    assert!(fallen(CELTIC, SOUL).is_empty(), "Level 4");
    assert!(fallen(FANG, KURIBOH).is_empty(), "none in the Deck");
    // Not one destroyed by a card effect.
    let mut d = spirit(&["tin_soldier"], &[]);
    d.players[0].deck = vec![SOUL; 5].into();
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn bookmark_and_bedtime_story() {
    let mut d = spirit(&["bookmark", "bedtime_story"], &[]);
    d.players[0].deck = vec![SKILLED, POT].into();
    assert!(!usable(&d, 0), "no Normal Monster");
    d.players[0].deck = vec![SKILLED, POT, ELF, SOUL].into();
    let lp = d.players[0].lp;
    use_sigil(&mut d, 0);
    answering(&mut d, true);
    assert_eq!((d.players[0].graveyard.len(), d.players[0].deck.len(), d.players[0].lp), (1, 3, lp + 300));
    assert!(in_grave(&d, 0, ELF) || in_grave(&d, 0, SOUL));
    assert!(!usable(&d, 0), "once per turn");
    // From the field; each of them; only yours.
    let mut d = spirit(&["bedtime_story"], &[]);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 0, 2, SKILLED, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    let lp = d.players[0].lp;
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert_eq!(d.players[0].lp, lp + 600);
}

#[test]
fn pressed_flower_takes_back_a_low_level_normal_monster() {
    let mut d = spirit(&["pressed_flower"], &[]);
    d.players[0].graveyard = vec![CELTIC, POT, SOUL].into();
    to_phase(&mut d, Phase::End);
    assert_eq!((d.players[0].hand.to_vec(), d.players[0].graveyard.len()), (vec![SOUL], 2));
}

#[test]
fn stamp_book_needs_three_attributes() {
    let mut d = spirit(&["stamp_book"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    d.players[0].graveyard = vec![FANG, CELTIC, ELF, SKILLED, POT].into();
    assert_eq!(atk(&d, 0, 0), 1900, "EARTH and LIGHT; the DARK one isn't Normal");
    d.players[0].graveyard.push(duel_core::pile::Card::from(SOUL));
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (2300, 1900));
}

// ------------------------------------------------------------------ chains

/// Every effect's label and source, by its sigil.
fn effects() -> Vec<(String, String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/spirit");
    let mut out = Vec::new();
    for (_, text) in script::read_sources(std::path::Path::new(dir)).unwrap() {
        for block in text.split("\nsigil ").skip(1) {
            let id = block.split_whitespace().next().unwrap().to_string();
            for e in block.split("    effect {").skip(1) {
                let label = e.split("label: \"").nth(1).unwrap().split("\";").next().unwrap().replace("\\\"", "\"");
                out.push((id.clone(), label, e.to_string()));
            }
        }
    }
    out
}

/// Only a Spirit whose passive or group places Spell Counters shows them.
#[test]
fn who_uses_spell_counters() {
    let mut places: Vec<String> = effects().into_iter().filter(|e| e.2.contains("add_spirit_counters(")).map(|e| e.0).collect();
    places.dedup();
    places.sort();
    let mut known = duel_core::engine::PLACES_COUNTERS;
    known.sort();
    assert_eq!(places, known);
    let uses = |id: &str| spirit(&[id], &[]).uses_spirit_counters(0);
    assert_eq!([PASSIVE, KNIGHT, DRAGON].map(uses), [true, false, false]);
}

/// Only a colon, a semicolon or "Once per turn/Duel, you can" starts a chain.
#[test]
fn what_starts_a_chain_follows_the_wording() {
    let all = effects();
    assert!(all.len() >= 50, "{}", all.len());
    for (id, label, src) in all {
        let once = label.starts_with("Once per turn, ") || label.starts_with("Once per Duel, ");
        let chains = label.contains([':', ';']) || once && label.contains("you can ");
        assert_eq!(!src.contains("continuous: [") && !src.contains("maintenance: true"), chains, "{id}: {label}");
    }
}

#[test]
fn labels_are_the_text() {
    let data = spirit_data();
    for (id, label, _) in effects() {
        let s = data.sigil(&id).unwrap_or_else(|| panic!("{id}"));
        assert!(s.text().contains(&label) || s.ranks.iter().any(|r| r.contains(&label)), "{id}: {label}");
    }
}
