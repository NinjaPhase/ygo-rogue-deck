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

/// The start of a Duel player 0 plays as another Duel Spirit, player 0's Deck
/// `mine` besides FANG and player 1's all FANG.
fn duel_as(card: CardId, races: &[&str], ids: &[&str], mine: &[CardId]) -> Duel {
    let (list, groups) = cards(ids);
    let mut main = vec![FANG; 40 - mine.len()];
    main.extend(mine);
    let who = DuelSpirit { card, races: races.iter().map(|r| r.to_string()).collect(), groups, ..Default::default() };
    let cfg = DuelConfig { sigils: [list, Vec::new()], spirits: [Some(who), None], ..Default::default() };
    Duel::new(db(), [main, vec![FANG; 40]], cfg).unwrap().0
}

/// [`duel_as`] in Main Phase 1 of turn 3, holding `hand`, both GYs empty.
fn mid_duel_as(card: CardId, races: &[&str], ids: &[&str], hand: &[CardId]) -> Duel {
    let mut d = duel_as(card, races, ids, &[]);
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    for p in &mut d.players {
        p.graveyard.clear();
    }
    d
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

/// The choice of 2 effects: the second one, or the first.
fn choose(d: &mut Duel, second: bool) {
    let all = d.legal_actions();
    assert_eq!(all.len(), 2, "{:?} {all:?}", d.prompt());
    d.apply(all[usize::from(second)].clone()).unwrap();
}

/// [`answering`], what is Summoned in Attack Position.
fn playing_out(d: &mut Duel, yes: bool) -> Vec<Event> {
    let mut ev = answering(d, yes);
    while let PromptKind::ChoosePosition { .. } = d.prompt().kind {
        ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap());
        ev.extend(answering(d, yes));
    }
    ev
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

// -------------------------------------------- Conduit and its sigils

const BREAKER: CardId = 71413901; // Breaker the Magical Warrior: holds 1
const BABEL: CardId = 94256039; // Tower of Babel: destroyed by the 4th
const TO_SPIRIT: &str = "Move from that card to your Duel Spirit";
const TO_CARD: &str = "Move from your Duel Spirit to that card";

/// Player 0's monster in zone `z`, with `n` Spell Counters.
fn holding(d: &mut Duel, z: usize, id: CardId, n: u32) {
    place(d, 0, z, id, ATT);
    d.players[0].monsters[z].as_mut().unwrap().spell_counters = n;
}

fn on_monster(d: &Duel, z: usize) -> u32 {
    d.players[0].monsters[z].as_ref().unwrap().spell_counters
}

/// Conduit (the first sigil) is used on its first target, each choice shown
/// answered from `says`: what was offered each time.
fn conduct(d: &mut Duel, says: &[&str]) -> Vec<Vec<String>> {
    use_sigil(d, 0);
    let (mut says, mut seen) = (says.iter(), Vec::new());
    loop {
        match d.prompt().kind {
            PromptKind::Declare { .. } => {
                let options = d.declare_options().unwrap().1.to_vec();
                let say = says.next().unwrap_or_else(|| panic!("{options:?}"));
                let index = options.iter().position(|o| o == say).unwrap_or_else(|| panic!("{say}: {options:?}")) as u8;
                seen.push(options);
                d.apply(Action::Declare { index }).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => break,
        }
    }
    assert!(says.next().is_none(), "{seen:?}");
    seen
}

#[test]
fn conduit_moves_counters_either_way() {
    let mut d = spirit(&["conduit:1", PASSIVE], &[]);
    counters(&mut d, 1);
    place(&mut d, 0, 1, FANG, ATT);
    assert!(!usable(&d, 0), "nothing can hold one");
    holding(&mut d, 0, LIBRARY, 2);
    // One each time at Rank I: only the way is chosen.
    assert_eq!(conduct(&mut d, &[TO_SPIRIT]).len(), 1);
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (1, 2));
    assert!(!usable(&d, 0), "once per turn");
    d.turn += 2;
    conduct(&mut d, &[TO_CARD]);
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (2, 1));
}

#[test]
fn conduit_moves_as_many_as_its_rank_and_no_more_than_fit() {
    let mut d = spirit(&["conduit:3", PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, LIBRARY, 1);
    // The Spirit is full, and 2 more fit on the monster.
    let seen = conduct(&mut d, &["2"]);
    assert_eq!(seen, [["1", "2"]], "one way: not asked");
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (3, 1));
    // 2 fit on the Spirit, though 3 could move.
    d.turn += 2;
    assert_eq!(conduct(&mut d, &["2"]), [["1", "2"]], "the monster is full");
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (1, 3));
    // Rank II's most is 2.
    let mut d = spirit(&["conduit:2", PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, LIBRARY, 0);
    assert_eq!(conduct(&mut d, &["1"]), [["1", "2"]]);
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (1, 2));
}

#[test]
fn conduit_isnt_offered_when_nothing_can_move() {
    let mut d = spirit(&["conduit:3", PASSIVE], &[]);
    holding(&mut d, 0, BREAKER, 0);
    assert!(!usable(&d, 0), "no counters");
    counters(&mut d, 3);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 1;
    assert!(!usable(&d, 0), "both full");
    // The opponent's and face-down ones aren't targets.
    let mut d = spirit(&["conduit:3", PASSIVE], &[]);
    counters(&mut d, 1);
    place(&mut d, 1, 0, LIBRARY, ATT);
    place(&mut d, 0, 0, LIBRARY, SET);
    assert!(!usable(&d, 0));
}

#[test]
fn a_moved_counter_was_removed() {
    let mut d = spirit(&["conduit:2", PASSIVE, "mana_prism"], &[]);
    holding(&mut d, 0, LIBRARY, 3);
    let lp = d.players[1].lp;
    conduct(&mut d, &["2"]);
    assert_eq!((d.spirit_counters(0), d.players[1].lp), (2, lp - 300));
}

/// The 4th on Tower of Babel destroys it; no Spell Card put it there, so
/// no one takes damage.
#[test]
fn conduit_fills_tower_of_babel() {
    let mut d = spirit(&["conduit:2", PASSIVE], &[]);
    counters(&mut d, 2);
    let mut tower = duel_core::state::FieldCard::new(BABEL, ATT, 0);
    tower.spell_counters = 3;
    d.players[0].spell_traps[0] = Some(tower);
    let lp = [d.players[0].lp, d.players[1].lp];
    conduct(&mut d, &[TO_CARD, "2"]);
    run(&mut d);
    assert!(d.players[0].spell_traps[0].is_none(), "3 to 5 passes the 4th");
    assert_eq!([d.players[0].lp, d.players[1].lp], lp);
}

#[test]
fn spare_battery_starts_with_two() {
    let mut d = new_duel(&["spare_battery"], &[]);
    run(&mut d);
    assert_eq!(d.spirit_counters(0), 2);
}

#[test]
fn candelabra_counts_each_monsters_own() {
    let mut d = spirit(&["candelabra"], &[]);
    holding(&mut d, 0, LIBRARY, 3);
    holding(&mut d, 1, SKILLED, 1);
    place(&mut d, 0, 2, FANG, ATT);
    place(&mut d, 1, 0, LIBRARY, ATT);
    d.players[1].monsters[0].as_mut().unwrap().spell_counters = 2;
    let now = |d: &Duel, r| (d.atk(r), d.def(r));
    assert_eq!(now(&d, CardRef::monster(0, 0)), (600, 2600));
    assert_eq!(now(&d, CardRef::monster(0, 1)), (2100, 1900));
    assert_eq!(now(&d, CardRef::monster(0, 2)), (1200, 800));
    assert_eq!(now(&d, CardRef::monster(1, 0)), (0, 2000));
}

#[test]
fn inlaid_gem_fills_equip_cards() {
    let mut d = spirit(&["inlaid_gem"], &[POT, POT, POT, SWORD]);
    d.players[0].spell_traps[4] = None;
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    let (mine, theirs) = (CardRef::monster(0, 0), CardRef::monster(1, 0));
    // One on each monster, both player 0's.
    equip(&mut d, 0, 0, AXE, mine);
    equip(&mut d, 0, 1, PENDANT, theirs);
    // The opponent's own.
    equip(&mut d, 1, 0, PENDANT, mine);
    let on = |d: &Duel| -> Vec<u32> { d.players[0].spell_traps.iter().flatten().map(|c| c.spell_counters).collect() };
    let was = (d.atk(mine), d.atk(theirs));
    for n in [1, 2, 2] {
        cast(&mut d, POT);
        assert_eq!(on(&d), [n, n], "no more than 2");
        assert_eq!((d.atk(mine), d.atk(theirs)), (was.0 + 100 * n as i32, was.1 + 100 * n as i32));
        assert_eq!(d.players[1].spell_traps[0].as_ref().unwrap().spell_counters, 0);
        d.players[0].hand.retain(|&c| c == POT || c == SWORD);
    }
    // One being activated isn't equipped yet.
    d.players[1].monsters[0] = None;
    d.players[0].spell_traps[1] = None;
    cast(&mut d, SWORD);
    assert_eq!(on(&d).iter().sum::<u32>(), 2);
}

/// Conduit moves them on and off Equip Cards too.
#[test]
fn conduit_reaches_an_inlaid_equip_card() {
    let mut d = spirit(&["conduit:3", PASSIVE, "inlaid_gem"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    equip(&mut d, 0, 0, PENDANT, CardRef::monster(0, 0));
    counters(&mut d, 1);
    d.players[0].spell_traps[0].as_mut().unwrap().spell_counters = 0;
    conduct(&mut d, &[]);
    assert_eq!((d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, d.spirit_counters(0)), (1, 0));
    // Not without Inlaid Gem.
    let mut d = spirit(&["conduit:3", PASSIVE], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    equip(&mut d, 0, 0, PENDANT, CardRef::monster(0, 0));
    counters(&mut d, 1);
    assert!(!usable(&d, 0));
}

#[test]
fn moonlit_basin_catches_what_leaves() {
    let mut d = spirit(&["moonlit_basin", "inlaid_gem"], &[]);
    holding(&mut d, 0, LIBRARY, 1);
    equip(&mut d, 0, 0, PENDANT, CardRef::monster(0, 0));
    d.players[0].spell_traps[0].as_mut().unwrap().spell_counters = 1;
    place(&mut d, 1, 0, LIBRARY, ATT);
    d.players[1].monsters[0].as_mut().unwrap().spell_counters = 3;
    d.players[0].hand = vec![RAIGEKI].into();
    cast(&mut d, RAIGEKI);
    assert_eq!(d.spirit_counters(0), 0, "the opponent's is not yours");
    // Raigeki gave the Equip Card its second: 1 and 2, all at once.
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    let targets = options_at(&d, CardRef::hand(1, 0)).remove(0);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters[0].is_none() && d.players[0].spell_traps[0].is_none());
    assert_eq!(d.spirit_counters(0), 3, "the Equip Card's 2 as well");
}

/// The card at `source` is activated; each choice shown is answered from
/// `says` (a card's by its place), and all of it resolves.
fn paying(d: &mut Duel, source: CardRef, says: &[&str]) -> Vec<Vec<String>> {
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
    answers(d, says)
}

fn answers(d: &mut Duel, says: &[&str]) -> Vec<Vec<String>> {
    let (mut says, mut seen) = (says.iter(), Vec::new());
    loop {
        match d.prompt().kind {
            PromptKind::Declare { .. } => {
                let options = d.declare_options().unwrap().1.to_vec();
                let say = says.next().unwrap_or_else(|| panic!("{options:?}"));
                let index = options.iter().position(|o| o == say).unwrap_or_else(|| panic!("{say}: {options:?}")) as u8;
                seen.push(options);
                d.apply(Action::Declare { index }).unwrap();
            }
            PromptKind::Ask { .. } => {
                let yes = *says.next().expect("a question") == "yes";
                d.apply(Action::Answer { yes }).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::ChoosePosition { .. } => {
                d.apply(Action::ChoosePosition { defense: false }).unwrap();
            }
            _ => break,
        }
    }
    assert!(says.next().is_none(), "{seen:?} {:?}", d.prompt());
    seen
}

const RESTORING: CardId = 68334074; // Miracle Restoring: removes 2
const EXHAUSTING: CardId = 95451366; // Exhausting Spell: removes them all
const BLAST: CardId = 21051146; // Blast Magician: any number
const STONE: CardId = 34029630; // Pitch-Black Power Stone
const EXE: CardId = 7180418; // Armor Exe

#[test]
fn ley_line_pays_from_the_spirit_for_one_more() {
    let library = CardRef::monster(0, 0);
    let mut d = spirit(&["ley_line", PASSIVE, "mana_prism"], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, LIBRARY, 3);
    let lp = d.players[1].lp;
    let seen = paying(&mut d, library, &["Remove 2 from \"Royal Magical Library\" and 2 from your Duel Spirit"]);
    assert_eq!(seen[0].len(), 3, "0, 1 or 2 of the 3: {seen:?}");
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0), d.players[0].hand.len()), (1, 1, 1));
    assert_eq!(d.players[1].lp, lp - 300, "one removal");
    // 1 on each is not enough: the 1 more takes the Spirit's.
    assert!(options_at(&d, library).is_empty());
    // None from it costs nothing more.
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    counters(&mut d, 2);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    paying(&mut d, library, &["Remove 3 from \"Royal Magical Library\""]);
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (0, 3));
}

#[test]
fn ley_line_pays_all_of_it() {
    let breaker = CardRef::monster(0, 0);
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 1);
    holding(&mut d, 0, BREAKER, 0);
    set_trap(&mut d, 1, 0, JAR);
    assert!(options_at(&d, breaker).is_empty(), "1 on the Spirit is too few");
    counters(&mut d, 1);
    // One way only: nothing to say.
    paying(&mut d, breaker, &[]);
    assert!(d.players[1].spell_traps[0].is_none());
    assert_eq!(d.spirit_counters(0), 0);
    // Without Ley Line the Spirit's are no use.
    let mut d = spirit(&[PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, BREAKER, 0);
    set_trap(&mut d, 1, 0, JAR);
    assert!(options_at(&d, breaker).is_empty());
}

/// From the field: which cards the others come from is still chosen.
#[test]
fn ley_line_pays_for_the_whole_field() {
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 3);
    set_trap(&mut d, 0, 0, RESTORING);
    d.players[0].graveyard = vec![DM].into();
    let source = CardRef::spell_trap(0, 0);
    paying(&mut d, source, &[]);
    assert_eq!(d.spirit_counters(0), 0, "2 and 1 more");
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == DM));

    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, LIBRARY, 1);
    holding(&mut d, 1, LIBRARY, 1);
    set_trap(&mut d, 0, 0, RESTORING);
    d.players[0].graveyard = vec![DM].into();
    let targets = options_at(&d, source).remove(0);
    d.apply(Action::Activate { source, targets }).unwrap();
    let options = d.declare_options().unwrap().1.to_vec();
    assert_eq!(options, ["Remove 2 from your field", "Remove 1 from your field and 2 from your Duel Spirit", "Remove 3 from your Duel Spirit"]);
    d.apply(Action::Declare { index: 1 }).unwrap();
    assert_eq!(picks(&d), [LIBRARY, LIBRARY], "one card's");
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    assert_eq!((on_monster(&d, 0), on_monster(&d, 1), d.spirit_counters(0)), (1, 0, 1));
}

#[test]
fn ley_line_and_blast_magician() {
    let blast = CardRef::monster(0, 0);
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, BLAST, 1);
    place(&mut d, 1, 0, DM, ATT);
    // 2500 ATK takes 4, and 3 is the most: 1 and 2 (with 1 more).
    let on_dm = |d: &Duel| options_at(d, blast).iter().any(|t| t.contains(&CardRef::monster(1, 0)));
    assert!(!on_dm(&d));
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 2;
    assert!(on_dm(&d));
    d.apply(Action::Activate { source: blast, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    // 4 is the only number that is enough, and the only way to pay it.
    answers(&mut d, &["4"]);
    assert!(d.players[1].monsters[0].is_none());
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (0, 0));
}

#[test]
fn ley_line_and_effects_that_remove() {
    // Pitch-Black Power Stone keeps its own.
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 2);
    let mut stone = duel_core::state::FieldCard::new(STONE, ATT, 0);
    stone.spell_counters = 1;
    d.players[0].spell_traps[0] = Some(stone);
    holding(&mut d, 0, LIBRARY, 0);
    paying(&mut d, CardRef::spell_trap(0, 0), &["yes"]);
    assert_eq!((on_monster(&d, 0), d.spirit_counters(0)), (1, 0));
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, 1);

    // Armor Exe, with none on the field.
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 2);
    place(&mut d, 0, 0, EXE, ATT);
    while !matches!(d.prompt().kind, PromptKind::Ask { .. }) {
        let all = d.legal_actions();
        let on = [Action::Pass, Action::EndTurn, Action::NextPhase].into_iter().find(|a| all.contains(a)).expect("on to the Standby Phase");
        d.apply(on).unwrap();
    }
    assert_eq!(d.phase, Phase::Standby);
    d.apply(Action::Answer { yes: true }).unwrap();
    assert!(d.players[0].monsters[0].is_some());
    assert_eq!(d.spirit_counters(0), 0);
}

/// Exhausting Spell: how many stay for the Spirit's, and on which card.
#[test]
fn ley_line_and_exhausting_spell() {
    let mut d = spirit(&["ley_line", PASSIVE], &[]);
    counters(&mut d, 3);
    holding(&mut d, 0, LIBRARY, 2);
    holding(&mut d, 1, LIBRARY, 1);
    place(&mut d, 1, 0, LIBRARY, ATT);
    d.players[1].monsters[0].as_mut().unwrap().spell_counters = 3;
    set_trap(&mut d, 0, 0, EXHAUSTING);
    // 3 on the Spirit: 2 can stay, for 1 more.
    let seen = paying(
        &mut d,
        CardRef::spell_trap(0, 0),
        &["Remove 1 from your field and 3 from your Duel Spirit", "Keep 1 on \"Royal Magical Library\" (Monster Zone 2)"],
    );
    assert_eq!(seen[0].len(), 3);
    assert_eq!(d.spirit_counters(0), 0);
    assert_eq!((on_monster(&d, 0), on_monster(&d, 1)), (1, 1));
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn midnight_ink_is_for_dark_monsters() {
    let mut d = spirit(&["midnight_ink"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    let all = [CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(1, 0)].map(|r| (d.atk(r), d.def(r)));
    assert_eq!(all, [(2100, 1900), (1200, 800), (1900, 1700)]);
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
fn fast_learner_is_for_any_monster() {
    let mut d = spirit(&[DRAGON, "fast_learner"], &[BLUE_EYES, BUSTER]);
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!((tributes_for(&d, BLUE_EYES), tributes_for(&d, BUSTER)), (vec![vec![0]], vec![vec![0]]));
    // Level 4 ones are still 1 Tribute.
    place(&mut d, 0, 0, CELTIC, ATT);
    assert!(tributes_for(&d, BUSTER).is_empty());
}

const WIZARD: CardId = 71625222; // Time Wizard, L2
const CHAMPION: CardId = 66889139; // Gaia the Dragon Champion, Fusion L7

/// [`answering`] yes, and in Attack Position.
fn upright(d: &mut Duel) {
    answering(d, true);
    while matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
        answering(d, true);
    }
}

#[test]
fn a_thousand_years_brings_a_giant_from_anywhere() {
    // From the hand, the Deck and the Extra Deck, the two on the field or in the hand.
    for (from, on_field) in [(Location::Hand, true), (Location::Deck, false), (Location::Extra, true), (Location::Extra, false)] {
        let mut d = spirit(&[DRAGON, "a_thousand_years"], &[WIZARD, SKULL]);
        assert!(!usable(&d, 1), "no Baby Dragon");
        if on_field {
            place(&mut d, 0, 0, BABY, ATT);
        } else {
            d.players[0].hand = vec![WIZARD, BABY, SKULL].into();
        }
        assert!(!usable(&d, 1), "no Level 7 or higher monster");
        let giant = if from == Location::Extra { CHAMPION } else { BLUE_EYES };
        match from {
            Location::Hand => d.players[0].hand = vec![WIZARD, SKULL, BLUE_EYES].into(),
            Location::Deck => deck_has(&mut d, &[BLUE_EYES]),
            _ => d.players[0].extra = vec![CHAMPION].into(),
        }
        use_sigil(&mut d, 1);
        upright(&mut d);
        assert_eq!(monsters(&d, 0), [giant], "{from:?}");
        assert!(in_grave(&d, 0, BABY) && in_grave(&d, 0, WIZARD) && d.players[0].hand.contains(&SKULL));
        d.players[0].hand = vec![BABY, WIZARD, BLUE_EYES].into();
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        assert!(!usable(&d, 1), "once per Duel");
    }
    // A full field: only if one of the two leaves it.
    let mut d = spirit(&[DRAGON, "a_thousand_years"], &[BABY, WIZARD, BLUE_EYES]);
    (0..5).for_each(|z| place(&mut d, 0, z, FANG, ATT));
    assert!(!usable(&d, 1));
    place(&mut d, 0, 2, BABY, ATT);
    let all = options_at(&d, sigil(1));
    assert!(!all.is_empty() && all.iter().all(|t| t.contains(&CardRef::monster(0, 2))), "{all:?}");
    // Not one that can't be Special Summoned so.
    let mut d = spirit(&[DRAGON, "a_thousand_years"], &[BABY, WIZARD, 5405694]);
    assert!(!usable(&d, 1), "Black Luster Soldier");
    d.players[0].hand = vec![BABY, WIZARD].into();
    assert!(!usable(&d, 1));
}

#[test]
fn big_sibling_comes_when_a_small_one_falls() {
    let fall = |small: CardId, hand: &[CardId]| {
        let mut d = spirit(&[DRAGON, "big_sibling"], hand);
        place(&mut d, 0, 0, small, ATT);
        let source = CardRef::hand(0, 0);
        d.apply(Action::Activate { source, targets: vec![] }).unwrap();
        upright(&mut d);
        monsters(&d, 0)
    };
    assert_eq!(fall(FANG, &[DARK_HOLE, BLUE_EYES]), [BLUE_EYES]);
    assert!(fall(CELTIC, &[DARK_HOLE, BLUE_EYES]).is_empty() && fall(FANG, &[DARK_HOLE, BUSTER, CELTIC]).is_empty());
    // By battle in the opponent's turn, once.
    let mut d = spirit(&[DRAGON, "big_sibling"], &[BLUE_EYES, BLUE_EYES]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    place(&mut d, 1, 0, SKULL, ATT);
    place(&mut d, 1, 1, SKULL, ATT);
    next_turn(&mut d, Phase::Battle);
    for zone in 0..2 {
        d.apply(Action::Attack { attacker: zone, target: AttackTarget::Monster(zone) }).unwrap();
        upright(&mut d);
    }
    assert_eq!(monsters(&d, 0), [BLUE_EYES]);
}

#[test]
fn baby_steps_saves_the_first_each_turn() {
    let mut d = spirit(&[DRAGON, "baby_steps"], &[]);
    d.players[0].lp = 8000;
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    (0..3).for_each(|z| place(&mut d, 1, z, SKULL, ATT));
    next_turn(&mut d, Phase::Battle);
    d.players[0].lp = 8000;
    let hit = |d: &mut Duel, by: usize, zone: usize| {
        d.apply(Action::Attack { attacker: by, target: AttackTarget::Monster(zone) }).unwrap();
        answering(d, true);
    };
    hit(&mut d, 0, 1);
    assert_eq!(monsters(&d, 0), [FANG], "not a Level 4 one");
    let lp = d.players[0].lp;
    hit(&mut d, 1, 0);
    assert_eq!((monsters(&d, 0), d.players[0].lp), (vec![FANG], lp - 1300), "the damage is taken");
    hit(&mut d, 2, 0);
    assert!(monsters(&d, 0).is_empty(), "once each turn");
    // Not by a card effect.
    let mut d = spirit(&[DRAGON, "baby_steps"], &[DARK_HOLE]);
    place(&mut d, 0, 0, FANG, ATT);
    cast(&mut d, DARK_HOLE);
    assert!(monsters(&d, 0).is_empty());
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
fn watering_can_grows_a_small_monster_through_the_opponents_turn() {
    for (def, grown) in [(false, (1700, 800)), (true, (1200, 1300))] {
        let mut d = spirit(&["watering_can"], &[]);
        place(&mut d, 0, 0, FANG, ATT);
        place(&mut d, 0, 1, CELTIC, ATT);
        place(&mut d, 0, 2, FANG, SET);
        place(&mut d, 1, 0, FANG, ATT);
        assert_eq!(options_at(&d, sigil(0)), [vec![CardRef::monster(0, 0)]]);
        use_sigil(&mut d, 0);
        choose(&mut d, def);
        run(&mut d);
        assert_eq!(stats(&d, 0, 0), grown);
        assert!(!usable(&d, 0));
        next_turn(&mut d, Phase::Main1);
        assert_eq!(stats(&d, 0, 0), grown, "still there in the opponent's turn");
        next_turn(&mut d, Phase::Main1);
        assert_eq!(stats(&d, 0, 0), (1200, 800), "gone as that turn ended");
        assert!(usable(&d, 0), "so it never adds up on one monster");
    }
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

/// `id` face-up in `p`'s Spell & Trap Zone `z`, equipped to `host`.
fn equip(d: &mut Duel, p: PlayerId, z: usize, id: CardId, host: CardRef) {
    let mut e = duel_core::state::FieldCard::new(id, ATT, 0);
    e.equipped_to = d.tracked(host);
    if id == AXE {
        e.script_equip = [1000, 0];
    }
    d.players[p].spell_traps[z] = Some(e);
}

/// Windows passed: the Equip Cards Dented Shield offers then (none: it asks
/// nothing, and all that is left is done).
fn shield_offers(d: &mut Duel) -> Vec<CardRef> {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    if d.pick_prompt().is_none_or(|(p, _)| !p.contains("would be destroyed")) {
        run(d);
        return Vec::new();
    }
    assert!(d.legal_actions().contains(&Action::Pass), "it can be declined");
    d.pick_options()
}

/// Dented Shield, Celtic Guardian with Axe of Despair and Black Pendant,
/// Silver Fang with nothing.
fn shielded(hand: &[CardId]) -> Duel {
    let mut d = spirit(&["dented_shield"], hand);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    equip(&mut d, 0, 1, PENDANT, CardRef::monster(0, 0));
    d
}

const PENDANT: CardId = 65169794; // Black Pendant: 500 damage when sent to the GY
const STORM: CardId = 19613556; // Heavy Storm
const TYPHOON: CardId = 5318639; // Mystical Space Typhoon
const HAUNTED: CardId = 97077563; // Call of the Haunted

#[test]
fn dented_shield_sends_an_equip_card_instead_of_a_card_effect() {
    let mut d = shielded(&[DARK_HOLE, DARK_HOLE]);
    let lp = d.players[1].lp;
    activate(&mut d, DARK_HOLE, vec![]);
    // Both Equip Cards of the Warrior; nothing is destroyed yet.
    assert_eq!(shield_offers(&mut d), vec![CardRef::spell_trap(0, 0), CardRef::spell_trap(0, 1)]);
    assert_eq!(monsters(&d, 0), vec![CELTIC, FANG]);
    d.apply(Action::Pick { card: CardRef::spell_trap(0, 1) }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(d.players[0].graveyard.contains(&PENDANT) && d.players[0].graveyard.contains(&DARK_HOLE));
    assert_eq!(d.players[1].lp, lp - 500, "it was sent to the GY");
    // Once per turn.
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(shield_offers(&mut d).is_empty() && monsters(&d, 0).is_empty());
    assert!(d.players[0].graveyard.contains(&AXE));
}

#[test]
fn dented_shield_can_be_declined_and_is_not_used_then() {
    let mut d = shielded(&[DARK_HOLE, DARK_HOLE]);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(shield_offers(&mut d).len(), 2);
    d.apply(Action::Pass).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    place(&mut d, 0, 0, CELTIC, ATT);
    equip(&mut d, 0, 0, SWORD, CardRef::monster(0, 0));
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(shield_offers(&mut d), vec![CardRef::spell_trap(0, 0)]);
}

#[test]
fn dented_shield_in_battle() {
    for save in [true, false] {
        let mut d = shielded(&[]);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        to_phase(&mut d, Phase::Battle);
        let lp = d.players[0].lp;
        attack_monster(&mut d, 0, 0);
        assert_eq!(shield_offers(&mut d).len(), 2);
        d.apply(if save { Action::Pick { card: CardRef::spell_trap(0, 1) } } else { Action::Pass }).unwrap();
        run(&mut d);
        assert_eq!(monster(&d, 0, 0), save.then_some(CELTIC));
        // 1400 + 1000 against 3000 (the Pendant placed here adds nothing): the
        // damage is still taken.
        assert_eq!(d.players[0].lp, lp - 600);
        assert_eq!(monsters(&d, 1), vec![BLUE_EYES]);
        assert!(d.players[0].graveyard.contains(&PENDANT));
        assert_eq!(d.players[0].spell_traps[0].is_some(), save);
    }
}

#[test]
fn dented_shield_does_not_ask_for_what_is_already_safe_or_not_equipped() {
    // Unbroken saves the Duel Spirit first; the next time, the shield asks.
    let mut d = spirit(&["unbroken", "dented_shield"], &[DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, DM, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(shield_offers(&mut d).is_empty());
    assert_eq!(monsters(&d, 0), vec![DM]);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(shield_offers(&mut d).len(), 1);
    // Not an opponent's monster, nor one with no Equip Card.
    let mut d = spirit(&["dented_shield"], &[DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    equip(&mut d, 0, 0, AXE, CardRef::monster(1, 0));
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(shield_offers(&mut d).is_empty() && monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
}

#[test]
fn dented_shield_saves_a_monster_a_leaving_card_takes_with_it() {
    let haunted = |hand: &[CardId]| {
        let mut d = spirit(&["dented_shield"], hand);
        set_trap(&mut d, 0, 0, HAUNTED);
        d.players[0].graveyard = vec![CELTIC].into();
        let source = CardRef::spell_trap(0, 0);
        let targets = options_at(&d, source).remove(0);
        d.apply(Action::Activate { source, targets }).unwrap();
        run(&mut d);
        let z = (0..5).find(|&z| monster(&d, 0, z) == Some(CELTIC)).unwrap();
        equip(&mut d, 0, 1, SWORD, CardRef::monster(0, z));
        d
    };
    for save in [true, false] {
        let mut d = haunted(&[TYPHOON]);
        activate(&mut d, TYPHOON, vec![CardRef::spell_trap(0, 0)]);
        assert_eq!(shield_offers(&mut d), vec![CardRef::spell_trap(0, 1)]);
        d.apply(if save { Action::Pick { card: CardRef::spell_trap(0, 1) } } else { Action::Pass }).unwrap();
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), usize::from(save));
        assert!(d.players[0].graveyard.contains(&SWORD) && d.players[0].graveyard.contains(&HAUNTED));
        assert_eq!(d.prompt().player, 0);
    }
    // Heavy Storm takes the Equip Card too: nothing is left to send.
    let mut d = haunted(&[STORM]);
    activate(&mut d, STORM, vec![]);
    assert!(shield_offers(&mut d).is_empty() && monsters(&d, 0).is_empty());
}

#[test]
fn violet_staff_alone_and_with_an_equip() {
    let mut d = spirit(&["violet_staff"], &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1)), ((2100, 1900), (1200, 800)));
    activate(&mut d, AXE, vec![CardRef::monster(0, 1)]);
    run(&mut d);
    assert_eq!(stats(&d, 0, 1), (1200 + 1000, 800));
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
fn whetstone_answers_an_equip_card_that_goes() {
    let mut d = spirit(&["whetstone"], &[AXE]);
    place(&mut d, 0, 0, SKILLED, ATT);
    let lp = d.players[1].lp;
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(d.players[1].lp, lp);
    // The equipped monster goes: so does the Axe.
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![DARK_HOLE].into();
    let source = CardRef::hand(1, 0);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, AXE));
    assert_eq!(d.players[1].lp, lp - 300);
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
    // Loyal Return is used up for the whole Duel.
    d.players[0].hand.clear();
    d.players[0].graveyard = vec![DM].into();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::End);
    assert!(in_grave(&d, 0, DM) && !d.players[0].hand.contains(&DM));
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

// ---------------------------------------------------------------- Manifest

#[test]
fn manifest_reaches_further_with_each_rank_once_per_duel() {
    // Where from, at Ranks I, II and III.
    for (zone, ranks) in [("hand", [true, true, true]), ("GY", [false, true, true]), ("Deck", [false, false, true])] {
        for (rank, can) in ["manifest:1", "manifest:2", "manifest:3"].into_iter().zip(ranks) {
            let mut d = spirit(&[rank], &[]);
            assert!(!usable(&d, 0), "none anywhere");
            match zone {
                "hand" => d.players[0].hand = vec![SKILLED, DM].into(),
                "GY" => d.players[0].graveyard = vec![SKILLED, DM].into(),
                _ => deck_has(&mut d, &[DM]),
            }
            assert_eq!(usable(&d, 0), can, "{rank}, {zone}");
            if !can {
                continue;
            }
            use_sigil(&mut d, 0);
            run(&mut d);
            assert_eq!(monsters(&d, 0), [DM], "{rank}, {zone}");
            d.players[0].hand = vec![DM].into();
            next_turn(&mut d, Phase::Main1);
            next_turn(&mut d, Phase::Main1);
            assert!(!usable(&d, 0), "once per Duel");
        }
    }
    // With no free zone it can't.
    let mut d = spirit(&["manifest:1"], &[DM]);
    (0..5).for_each(|z| place(&mut d, 0, z, FANG, ATT));
    assert!(!usable(&d, 0));
}

#[test]
fn name_tag_puts_the_spirits_monster_on_top() {
    // Whatever else starts the Duel, and in either order: Roll Call
    // shuffles the Deck.
    for ids in [&["name_tag"][..], &["name_tag", "roll_call"], &["roll_call", "name_tag"]] {
        for seed in 0..6 {
            let (mine, groups) = cards(ids);
            let mut main = vec![FANG; 34];
            main.extend([DM, CELTIC, CELTIC, WASTELAND, WASTELAND, BUSTER]);
            let cfg = DuelConfig { seed, sigils: [mine, Vec::new()], spirits: [Some(dark_magician(groups)), None], ..Default::default() };
            let mut d = Duel::new(db(), [main.clone(), main], cfg).unwrap().0;
            if d.players[0].hand.contains(&DM) {
                continue;
            }
            run(&mut d);
            next_turn(&mut d, Phase::Main1);
            assert!(!d.players[0].hand.contains(&DM));
            next_turn(&mut d, Phase::Main1);
            assert!(d.players[0].hand.contains(&DM), "{ids:?}: the first card drawn");
        }
    }
}

#[test]
fn lantern_and_locket() {
    let mut d = spirit(&["lantern", "locket"], &[DARK_HOLE]);
    place(&mut d, 0, 0, DM, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    place(&mut d, 1, 0, DM, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1), stats(&d, 1, 0)), ((2800, 2400), (1900, 1700), (2500, 2100)));
    let lp = [d.players[0].lp, d.players[1].lp];
    cast(&mut d, DARK_HOLE);
    assert_eq!([d.players[0].lp, d.players[1].lp], [lp[0], lp[1] - 300], "yours only");
}

#[test]
fn welcome_mat_greets_each_special_summon_this_turn() {
    let mut d = spirit(&["welcome_mat", "manifest:1"], &[DM, FANG]);
    summon(&mut d, FANG);
    run(&mut d);
    use_sigil(&mut d, 1);
    run(&mut d);
    let (dm, fang) = (zone_of(&d, 0, DM), zone_of(&d, 0, FANG));
    assert_eq!((atk(&d, 0, dm), atk(&d, 0, fang)), (2800, 1200));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, dm), 2500);
}

// --------------------------------------------------------------- Lone Wolf

#[test]
fn lone_wolf_helps_a_warrior_alone() {
    let mut d = spirit(&["lone_wolf:1"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    assert_eq!(atk(&d, 0, 0), 1800);
    place(&mut d, 0, 1, FANG, SET);
    assert_eq!(atk(&d, 0, 0), 1400, "a face-down one is another monster");
    // A focus monster too, no other.
    for (id, now) in [(SKILLED, 2300), (FANG, 1200)] {
        let mut d = spirit(&["lone_wolf:1"], &[]);
        place(&mut d, 0, 0, id, ATT);
        assert_eq!(atk(&d, 0, 0), now);
    }
}

#[test]
fn lone_wolf_two_survives_the_opponents_effects() {
    for (rank, other, left) in [("lone_wolf:1", false, 0), ("lone_wolf:2", false, 1), ("lone_wolf:2", true, 0)] {
        let mut d = spirit(&[rank], &[]);
        if other {
            place(&mut d, 0, 1, FANG, ATT);
        }
        dark_hole(&mut d, CELTIC);
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), left, "{rank}, {other}");
    }
    // Your own destroy it.
    let mut d = spirit(&["lone_wolf:2"], &[DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, ATT);
    cast(&mut d, DARK_HOLE);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn lone_wolf_three_attacks_each_monster_once() {
    let mut d = spirit(&["lone_wolf:3"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    (0..3).for_each(|z| place(&mut d, 1, z, FANG, ATT));
    to_battle(&mut d);
    for z in 0..3 {
        attack(&mut d, 0, AttackTarget::Monster(z));
        run(&mut d);
    }
    assert!(monsters(&d, 1).is_empty());
    assert!(!can_attack(&d, 0), "not directly after them");
}

// ------------------------------------------------------------- Round Table

#[test]
fn round_table_counts_the_other_knights() {
    let mut d = spirit(&["round_table:1"], &[]);
    let expect = [1400, 1600, 1800, 1800];
    for (z, id) in [CELTIC, SKILLED, CELTIC, CELTIC].into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
        assert_eq!(atk(&d, 0, 0), expect[z]);
    }
    assert_eq!(atk(&d, 0, 1), 1900 + 400);
    place(&mut d, 0, 4, FANG, ATT);
    assert_eq!(atk(&d, 0, 4), 1200);
}

/// Player 0's `mine` attacks player 1's `theirs` and all is answered.
fn battled(ids: &[&str], mine: CardId, theirs: CardId, pos: Position, before: impl Fn(&mut Duel)) -> Duel {
    let mut d = spirit(ids, &[]);
    place(&mut d, 0, 0, mine, ATT);
    place(&mut d, 1, 0, theirs, pos);
    before(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    d
}

#[test]
fn round_table_two_finds_the_next_knight() {
    let fallen = |rank: &str, mine: CardId| {
        let mut d = battled(&[rank], mine, BLUE_EYES, ATT, |d| d.players[0].deck = vec![BUSTER, FANG, WASTELAND].into());
        run(&mut d);
        assert!(in_grave(&d, 0, mine));
        d.players[0].hand.to_vec()
    };
    assert_eq!(fallen("round_table:2", CELTIC), [WASTELAND]);
    assert_eq!(fallen("round_table:2", SKILLED), [WASTELAND], "a focus monster");
    assert!(fallen("round_table:2", FANG).is_empty());
    assert!(fallen("round_table:1", CELTIC).is_empty());
}

#[test]
fn round_table_three_brings_one_from_hand_or_gy() {
    let mut d = spirit(&["round_table:3"], &[CELTIC, WASTELAND]);
    d.players[0].graveyard = vec![HAYABUSA, BUSTER, FANG].into();
    summon(&mut d, CELTIC);
    run_to_pick(&mut d);
    let mut found = picks(&d);
    found.sort_unstable();
    assert_eq!(found, [WASTELAND, HAYABUSA]);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    let mut d = spirit(&["round_table:2"], &[CELTIC, WASTELAND]);
    summon(&mut d, CELTIC);
    assert!(!use_trigger(&mut d));
}

// -------------------------------------------------------------------- Rift

#[test]
fn rift_banishes_up_to_two_after_a_win() {
    let mut d = battled(&["rift:1"], CELTIC, FANG, ATT, |d| d.players[1].graveyard = vec![POT, AXE].into());
    run_to_pick(&mut d);
    assert_eq!(picks(&d).len(), 3, "the beaten monster is there too");
    let first = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
    d.apply(first).unwrap();
    let done = d.legal_actions().into_iter().find(|a| !matches!(a, Action::Pick { .. })).expect("one is enough");
    d.apply(done).unwrap();
    run(&mut d);
    assert_eq!((d.players[1].banished.len(), d.players[1].graveyard.len()), (1, 2));
    let mut d = battled(&["rift:1"], FANG, SOUL, ATT, |d| d.players[1].graveyard = vec![POT, AXE].into());
    assert!(!use_trigger(&mut d), "neither a Warrior nor a focus monster");
}

#[test]
fn rift_two_grows_with_the_banished_and_three_takes_one_along() {
    let mut d = spirit(&["rift:2"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    d.players[1].banished = vec![POT; 3].into();
    d.players[0].banished = vec![POT; 3].into();
    assert_eq!(atk(&d, 0, 0), 1700);
    d.players[1].banished = vec![POT; 8].into();
    assert_eq!(atk(&d, 0, 0), 1900);

    for (rank, gone) in [("rift:2", 0), ("rift:3", 1)] {
        let mut d = battled(&[rank], CELTIC, BLUE_EYES, ATT, |_| ());
        run(&mut d);
        assert!(in_grave(&d, 0, CELTIC));
        assert_eq!((d.players[1].banished.len(), monsters(&d, 1).len()), (gone, 1 - gone), "{rank}");
    }
}

// -------------------------------------------------------------------- Dojo

#[test]
fn dojo_pierces_defenders() {
    let mut d = battled(&["dojo:1"], CELTIC, FANG, Position::FaceUpDefense, |_| ());
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000 - 600);
    let mut d = battled(&["dojo:1"], FANG, SOUL, Position::FaceUpDefense, |_| ());
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000);
}

#[test]
fn dojo_two_destroys_what_hides_before_the_battle() {
    // Blue-Eyes' DEF would win.
    let mut d = battled(&["dojo:2"], CELTIC, BLUE_EYES, SET, |_| ());
    run(&mut d);
    assert!(in_grave(&d, 1, BLUE_EYES));
    assert_eq!((monsters(&d, 0), d.players[0].lp), (vec![CELTIC], d.players[0].lp));
    for (rank, pos) in [("dojo:1", SET), ("dojo:2", Position::FaceUpDefense)] {
        let mut d = battled(&[rank], CELTIC, BLUE_EYES, pos, |_| ());
        run(&mut d);
        assert_eq!(monsters(&d, 1), [BLUE_EYES], "{rank}");
    }
}

#[test]
fn dojo_three_lets_one_attack_directly() {
    let mut d = spirit(&["dojo:3"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    place(&mut d, 0, 2, FANG, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_battle(&mut d);
    let direct = |d: &Duel, z: usize| attack_options(d, z).contains(&AttackTarget::Direct);
    assert_eq!([0, 1, 2].map(|z| direct(&d, z)), [true, true, false]);
    attack(&mut d, 0, AttackTarget::Direct);
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000 - 1400);
    assert!(!direct(&d, 1), "one a turn");
    // An open field needs none of it.
    let mut d = spirit(&["dojo:3"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    run(&mut d);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    assert!(direct(&d, 1), "not used up");
    // Rank II can't.
    let mut d = spirit(&["dojo:2"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_battle(&mut d);
    assert!(!direct(&d, 0));
}

/// The hidden monster is destroyed before it is flipped: no FLIP effect. The
/// attack can go on at what is left.
#[test]
fn dojo_two_leaves_no_flip_effect_and_a_replay() {
    const BUG: CardId = 54652250; // Man-Eater Bug
    let mut d = battled(&["dojo:2"], CELTIC, BUG, SET, |d| place(d, 1, 1, FANG, ATT));
    answering(&mut d, true);
    assert!(in_grave(&d, 1, BUG));
    assert_eq!(monsters(&d, 0), [CELTIC]);
    let again: Vec<Action> = d.legal_actions();
    let at = again.iter().find(|a| matches!(a, Action::Attack { attacker: 0, target: AttackTarget::Monster(1) })).cloned();
    d.apply(at.unwrap_or_else(|| panic!("a replay: {:?}, {again:?}", d.prompt()))).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 1, FANG));
    assert!(!can_attack(&d, 0), "the same attack");
}

#[test]
fn a_hidden_warrior_can_be_flipped_again() {
    let mut d = battled(&["smoke_pellet"], CELTIC, FANG, ATT, |_| ());
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, SET);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::FlipSummon { .. })));
}

// ----------------------------------------------------------- Warrior sigils

#[test]
fn battle_standard_anvil_and_thrown_gauntlet() {
    let mut d = spirit(&["battle_standard"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1)), ((1600, 1400), (1900, 1700)));

    let mut d = spirit(&["anvil"], &[AXE, AXE, AXE, AXE]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    for n in 1..=4 {
        activate(&mut d, AXE, vec![CardRef::monster(0, 1)]);
        run(&mut d);
        assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (1400 + 200 * n.min(3), 1200 + 1000 * n));
    }

    let mut d = spirit(&["thrown_gauntlet"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    assert_eq!(atk(&d, 0, 0), 2000);
    place(&mut d, 0, 1, CELTIC, ATT);
    assert_eq!(atk(&d, 0, 0), 1400);
}

#[test]
fn rift_blade_and_notched_blade() {
    let mut d = battled(&["rift_blade", "notched_blade"], CELTIC, FANG, ATT, |_| ());
    run(&mut d);
    assert_eq!((d.players[1].banished.to_vec(), d.players[1].graveyard.len()), (vec![FANG], 0));
    assert_eq!(atk(&d, 0, 0), 1500);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1500, "for good");
    let mut d = battled(&["rift_blade", "notched_blade"], SKILLED, FANG, ATT, |_| ());
    run(&mut d);
    assert_eq!((d.players[1].graveyard.to_vec(), atk(&d, 0, 0)), (vec![FANG], 1900));
}

#[test]
fn notched_blade_stops_at_400_apart_from_beanstalk() {
    // Hayabusa Knight, a Level 3 Warrior that has won 5 times.
    let mut d = spirit(&["notched_blade", "beanstalk:2"], &[]);
    place(&mut d, 0, 0, HAYABUSA, ATT);
    let first = atk(&d, 0, 0);
    let mut gained = Vec::new();
    for _ in 0..5 {
        d.players[1].monsters = Default::default();
        place(&mut d, 1, 0, 40640057, ATT); // Kuriboh
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        run(&mut d);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        gained.push(atk(&d, 0, 0) - first);
    }
    // 100 a win up to 400, and 100 a Standby Phase up to 300.
    assert_eq!(gained, [200, 400, 600, 700, 700]);
    // Only Beanstalk's 300 pass on to a Tribute Summon.
    d.players[0].hand = vec![SKULL].into();
    d.players[1].monsters = Default::default();
    let summon = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { tributes, .. } if !tributes.is_empty())).unwrap();
    d.apply(summon).unwrap();
    run(&mut d);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(SKULL)).unwrap();
    assert_eq!(atk(&d, 0, z), 2500 + 300);
}

#[test]
fn challenge_letter_calls_a_defender_out() {
    let mut d = spirit(&["challenge_letter"], &[]);
    place(&mut d, 1, 0, FANG, ATT);
    assert!(!usable(&d, 0), "in Attack Position already");
    place(&mut d, 1, 1, SKILLED, SET);
    place(&mut d, 1, 2, FANG, Position::FaceUpDefense);
    place(&mut d, 0, 0, FANG, SET);
    assert_eq!(options_at(&d, sigil(0)), [vec![CardRef::monster(1, 1)], vec![CardRef::monster(1, 2)]]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, ATT);
    assert!(!usable(&d, 0));
}

#[test]
fn victory_march_draws_in_your_end_phase() {
    let drew = |sigil: &str, field: &[(CardId, Position)]| {
        let mut d = spirit(&[sigil], &[]);
        for (z, &(id, pos)) in field.iter().enumerate() {
            place(&mut d, 0, z, id, pos);
        }
        to_phase(&mut d, Phase::End);
        run(&mut d);
        d.players[0].hand.len()
    };
    assert_eq!(drew("victory_march", &[(CELTIC, ATT); 2]), 1);
    assert_eq!(drew("victory_march", &[(CELTIC, ATT); 1]), 0);
    assert_eq!(drew("victory_march", &[(CELTIC, ATT), (CELTIC, SET), (SKILLED, ATT)]), 0);
}

#[test]
fn straw_hat_broom_and_signpost() {
    for (id, gone) in [(CELTIC, 1), (SKILLED, 0)] {
        let mut d = spirit(&["straw_hat"], &[]);
        place(&mut d, 0, 0, id, ATT);
        to_battle(&mut d);
        let deck = d.players[1].deck.len();
        attack(&mut d, 0, AttackTarget::Direct);
        run(&mut d);
        assert_eq!((d.players[1].banished.len(), deck - d.players[1].deck.len()), (gone, gone));
    }

    let mut d = spirit(&["broom"], &[]);
    d.players[1].graveyard = vec![POT, AXE].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].banished.len(), 0, "your Standby Phase only");
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.players[1].banished.len(), d.players[1].graveyard.len()), (1, 1));

    let mut d = spirit(&["signpost"], &[]);
    d.players[0].banished = vec![POT, SKILLED, CELTIC].into();
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!((d.players[0].hand.to_vec(), d.players[0].banished.len()), (vec![CELTIC], 2));
}

#[test]
fn wooden_sword_strikes_at_defenders() {
    // 1400 + 500 beats a DEF of 1700, face-up or face-down.
    for pos in [Position::FaceUpDefense, SET] {
        let mut d = battled(&["wooden_sword"], CELTIC, SKILLED, pos, |_| ());
        run(&mut d);
        assert!(in_grave(&d, 1, SKILLED), "{pos:?}");
        assert_eq!(atk(&d, 0, 0), 1400, "over");
    }
    let mut d = battled(&["wooden_sword"], CELTIC, SKILLED, ATT, |_| ());
    run(&mut d);
    assert!(in_grave(&d, 0, CELTIC));
}

#[test]
fn smoke_pellet_hides_a_warrior_after_its_attack() {
    let position = |d: &Duel| d.players[0].monsters[0].as_ref().map(|m| m.position);
    let mut d = battled(&["smoke_pellet"], CELTIC, FANG, ATT, |_| ());
    run(&mut d);
    assert_eq!(position(&d), Some(SET));
    // A direct attack as well; it can be left; no other Type.
    for (id, yes, then) in [(CELTIC, true, SET), (CELTIC, false, ATT), (SKILLED, true, ATT)] {
        let mut d = spirit(&["smoke_pellet"], &[]);
        place(&mut d, 0, 0, id, ATT);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Direct);
        if yes {
            run(&mut d);
        }
        pass_windows(&mut d);
        assert_eq!(position(&d), Some(then), "{id}, {yes}");
    }
    // One destroyed by its attack has nothing to hide.
    let mut d = battled(&["smoke_pellet"], CELTIC, BLUE_EYES, ATT, |_| ());
    run(&mut d);
    assert!(in_grave(&d, 0, CELTIC));
    // Once per turn.
    let mut d = spirit(&["smoke_pellet"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    to_battle(&mut d);
    for z in 0..2 {
        attack(&mut d, z, AttackTarget::Direct);
        run(&mut d);
    }
    assert_eq!([0, 1].map(|z| d.players[0].monsters[z].as_ref().unwrap().position), [SET, ATT]);
}

// ------------------------------------------------- Command Knight's own buffs

#[test]
fn second_order_reaches_the_gy() {
    for (ids, from) in [(&[KNIGHT][..], vec![WASTELAND]), (&[KNIGHT, "second_order"][..], vec![WASTELAND, HAYABUSA])] {
        let mut d = spirit(ids, &[CELTIC, WASTELAND]);
        d.players[0].graveyard = vec![HAYABUSA, BUSTER].into();
        summon(&mut d, CELTIC);
        run_to_pick(&mut d);
        let mut found = picks(&d);
        found.sort_unstable();
        assert_eq!(found, from);
    }
    // With nothing in hand to bring.
    for (ids, can) in [(&[KNIGHT][..], false), (&[KNIGHT, "second_order"][..], true)] {
        let mut d = spirit(ids, &[CELTIC]);
        d.players[0].graveyard = vec![HAYABUSA].into();
        summon(&mut d, CELTIC);
        assert_eq!(use_trigger(&mut d), can);
    }
}

#[test]
fn outnumbered_while_they_have_more() {
    let mut d = spirit(&["outnumbered"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!(atk(&d, 0, 0), 1400);
    place(&mut d, 1, 1, FANG, SET);
    assert_eq!(atk(&d, 0, 0), 1900);
    place(&mut d, 0, 1, SKILLED, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (1400, 1900));
}

#[test]
fn reserves_bring_a_small_warrior_from_the_deck() {
    let deck = [BUSTER, FANG, WASTELAND, HAYABUSA];
    let fallen = |victim: CardId| {
        let mut d = spirit(&["reserves"], &[]);
        d.players[0].deck = deck.to_vec().into();
        dark_hole(&mut d, victim);
        run(&mut d);
        assert!(in_grave(&d, 0, victim));
        monsters(&d, 0)
    };
    assert_eq!(fallen(CELTIC), [HAYABUSA]);
    assert!(fallen(SKILLED).is_empty());
    // In battle too, and into the zone the fallen one leaves.
    let mut d = battled(&["reserves"], CELTIC, BLUE_EYES, ATT, |d| {
        d.players[0].deck = deck.to_vec().into();
        (1..5).for_each(|z| place(d, 0, z, FANG, ATT));
    });
    run(&mut d);
    assert_eq!((monsters(&d, 0).len(), monster(&d, 0, 0)), (5, Some(HAYABUSA)));
    // Not one that is only Tributed.
    let mut d = spirit(&["reserves"], &[SKULL]);
    d.players[0].deck = deck.to_vec().into();
    place(&mut d, 0, 0, CELTIC, ATT);
    summon(&mut d, SKULL);
    assert!(!use_trigger(&mut d));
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

// ------------------------------------------------ Level 3 or lower monsters

const BABY: CardId = 88819587; // Baby Dragon: Normal L3 1200/700
const KURI: CardId = 40640057; // Kuriboh: L1 300/200
const EATER: CardId = 54652250; // Man-Eater Bug: FLIP L2 450/600
const BOOK_OF_MOON: CardId = 14087893;

fn flip_summon(d: &mut Duel, zone: usize) {
    d.apply(Action::FlipSummon { zone }).unwrap();
}

/// Player 1's `theirs` attacks player 0's `mine`, in player 1's turn.
fn defended(ids: &[&str], mine: CardId, pos: Position, theirs: CardId, before: impl Fn(&mut Duel)) -> Duel {
    let mut d = spirit(ids, &[]);
    place(&mut d, 0, 0, mine, pos);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand.clear();
    place(&mut d, 1, 0, theirs, ATT);
    d.players[0].lp = 50_000;
    d.players[1].lp = 50_000;
    before(&mut d);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    d
}

#[test]
fn little_army_calls_small_monsters_back() {
    let used = |rank: &str, mine: usize| {
        let mut d = spirit(&[rank], &[]);
        for z in 0..mine {
            place(&mut d, 0, z, FANG, if z == 0 { SET } else { ATT });
        }
        d.players[0].graveyard = vec![KURI, CELTIC, POT].into();
        usable(&d, 0)
    };
    let when = |rank: &str| (0..6).filter(|&n| used(rank, n)).collect::<Vec<_>>();
    assert_eq!((when("little_army:1"), when("little_army:2"), when("little_army:3")), (vec![0, 1], vec![0, 1, 2, 3], vec![0, 1, 2, 3, 4]));

    let mut d = spirit(&["little_army:1"], &[FANG]);
    place(&mut d, 0, 0, CELTIC, ATT);
    assert!(!usable(&d, 0), "none in the GY");
    d.players[0].graveyard = vec![KURI, CELTIC, POT, FANG].into();
    use_sigil(&mut d, 0);
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [KURI, FANG]);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    d.players[0].monsters[0] = None;
    assert!(!usable(&d, 0), "once per turn");
}

/// With 4 monsters only Rank III is left: from the hand too.
#[test]
fn little_army_three_reaches_the_hand() {
    let mut d = spirit(&["little_army:3"], &[FANG, CELTIC]);
    for z in 0..4 {
        place(&mut d, 0, z, CELTIC, ATT);
    }
    d.players[0].graveyard = vec![KURI].into();
    use_sigil(&mut d, 0);
    run_to_pick(&mut d);
    let mut got = picks(&d);
    got.sort();
    assert_eq!(got, [KURI, FANG]);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 5);
    // Rank II's is another use.
    d.players[0].monsters = Default::default();
    d.players[0].graveyard = vec![KURI].into();
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [KURI]);
    assert!(!usable(&d, 0));
}

#[test]
fn giant_slayers_fight_big_monsters() {
    // 1200 + 500 against 2500: 800. Against a Level 4: nothing more.
    let lost = |d: &Duel, was: i32| was - d.players[0].lp;
    let mut d = battled(&["giant_slayers:1"], FANG, SKULL, ATT, |d| d.players[0].lp = 50_000);
    run(&mut d);
    assert_eq!(lost(&d, 50_000), 800);
    let mut d = battled(&["giant_slayers:1"], FANG, SKILLED, ATT, |d| d.players[0].lp = 50_000);
    run(&mut d);
    assert_eq!(lost(&d, 50_000), 700);
    // Attacked, too; and a Level 4 of yours gains none.
    for (mine, damage) in [(FANG, 800), (CELTIC, 1100)] {
        let mut d = defended(&["giant_slayers:1"], mine, ATT, SKULL, |_| ());
        run(&mut d);
        assert_eq!(lost(&d, 50_000), damage);
    }
    // One face-down: its Level counts once it is flipped. 1700 beats 1200 DEF.
    let mut d = battled(&["giant_slayers:1"], FANG, SKULL, SET, |_| ());
    run(&mut d);
    assert!(in_grave(&d, 1, SKULL));
}

/// No Mirror Force as the attack is declared, no Michizure once a monster is
/// destroyed; the next battle is another matter.
#[test]
fn giant_slayers_two_leaves_no_time_for_traps() {
    const MIRROR_FORCE: CardId = 44095762;
    const MICHIZURE: CardId = 37580756;
    let answered = |rank: &str, trap: CardId, mine: CardId, theirs: CardId, pos: Position| {
        let mut d = spirit(&[rank], &[]);
        place(&mut d, 0, 0, mine, ATT);
        d.players[0].monsters[0].as_mut().unwrap().boosts.push((5000, 0, u32::MAX));
        place(&mut d, 1, 0, theirs, pos);
        set_trap(&mut d, 1, 0, trap);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        let could = respond(&mut d, CardRef::spell_trap(1, 0), |_| true);
        assert!(could || in_grave(&d, 1, theirs));
        could
    };
    for trap in [MIRROR_FORCE, MICHIZURE] {
        assert!(!answered("giant_slayers:2", trap, FANG, SKULL, ATT));
        assert!(answered("giant_slayers:1", trap, FANG, SKULL, ATT));
        assert!(answered("giant_slayers:2", trap, FANG, CELTIC, ATT), "Level 4");
        assert!(answered("giant_slayers:2", trap, CELTIC, SKULL, ATT), "a Level 4 of yours");
    }
    // One face-down: unknown as the attack is declared, a Level 6 after.
    assert!(answered("giant_slayers:2", MIRROR_FORCE, FANG, SKULL, SET));
    assert!(!answered("giant_slayers:2", MICHIZURE, FANG, SKULL, SET));

    // Yours destroyed in it, or attacked by it: the same. The lock ends there.
    let mut d = spirit(&["giant_slayers:2"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 1, 0, SKULL, ATT);
    place(&mut d, 1, 1, SKULL, ATT);
    d.players[0].monsters[0].as_mut().unwrap().boosts.push((800, 0, u32::MAX));
    set_trap(&mut d, 1, 0, MICHIZURE);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(!respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    assert_eq!((monsters(&d, 0), monsters(&d, 1)), (vec![CELTIC], vec![SKULL]), "both destroyed");
    d.players[0].monsters[1].as_mut().unwrap().boosts.push((5000, 0, u32::MAX));
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(1) }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
}

#[test]
fn giant_slayers_three_destroys_a_spell_or_trap() {
    let mut d = spirit(&["giant_slayers:3"], &[]);
    place(&mut d, 1, 0, SKULL, ATT);
    set_trap(&mut d, 0, 0, JAR);
    assert!(!usable(&d, 0), "not your own");
    set_trap(&mut d, 1, 0, JAR);
    set_trap(&mut d, 1, 1, JAR);
    assert_eq!(options_at(&d, sigil(0)).len(), 2);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);
    assert!(!usable(&d, 0));
    let mut d = spirit(&["giant_slayers:2"], &[]);
    set_trap(&mut d, 1, 0, JAR);
    assert!(!usable(&d, 0));
}

#[test]
fn hornet_nest_tributes_small_monsters_for_damage() {
    const STONE: CardId = 13039848; // Giant Soldier of Stone: L3 1300/2000
    for (rank, damage) in [("hornet_nest:1", 1300 + 1700), ("hornet_nest:2", 2000 + 1700)] {
        let mut d = spirit(&[rank], &[]);
        place(&mut d, 0, 0, CELTIC, ATT);
        place(&mut d, 0, 1, FANG, SET);
        assert!(!usable(&d, 0), "a Level 4, and one face-down");
        place(&mut d, 0, 2, STONE, ATT);
        place(&mut d, 0, 3, FANG, ATT);
        d.players[0].monsters[3].as_mut().unwrap().boosts.push((500, 0, u32::MAX));
        let lp = d.players[1].lp;
        // As often as there is one.
        for _ in 0..2 {
            use_sigil(&mut d, 0);
            run(&mut d);
        }
        assert_eq!(lp - d.players[1].lp, damage, "{rank}: as they were on the field");
        assert!(!usable(&d, 0));
        assert_eq!(monsters(&d, 0).len(), 2);
    }
}

#[test]
fn hornet_nest_three_burns_for_one_destroyed_by_battle() {
    const STONE: CardId = 13039848;
    let burnt = |rank: &str, mine: CardId, atk: i32| {
        let mut d = battled(&[rank], mine, BLUE_EYES, ATT, |d| d.players[0].monsters[0].as_mut().unwrap().boosts.push((atk, 0, u32::MAX)));
        run(&mut d);
        assert!(in_grave(&d, 0, mine));
        50_000 - d.players[1].lp
    };
    assert_eq!((burnt("hornet_nest:3", FANG, 0), burnt("hornet_nest:3", STONE, 0)), (1200, 2000));
    assert_eq!(burnt("hornet_nest:3", STONE, 1000), 2300, "as it was destroyed");
    assert_eq!((burnt("hornet_nest:2", FANG, 0), burnt("hornet_nest:3", CELTIC, 0)), (0, 0));
    // Not by an effect.
    let mut d = spirit(&["hornet_nest:3"], &[]);
    let lp = d.players[1].lp;
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert_eq!(d.players[1].lp, lp);
}

#[test]
fn beanstalk_grows_in_your_standby_phases_up_to_300() {
    let mut d = spirit(&["beanstalk:1"], &[]);
    for (z, id, pos) in [(0, FANG, ATT), (1, CELTIC, ATT), (2, KURI, SET)] {
        place(&mut d, 0, z, id, pos);
    }
    place(&mut d, 1, 0, FANG, ATT);
    let mut seen = Vec::new();
    for turn in 0..10 {
        next_turn(&mut d, Phase::Main1);
        if turn % 2 == 1 {
            seen.push(atk(&d, 0, 0));
        }
        if turn == 5 {
            // One that came later has its own 300.
            place(&mut d, 0, 3, FANG, ATT);
        }
    }
    assert_eq!(seen, [1300, 1400, 1500, 1500, 1500]);
    assert_eq!((atk(&d, 0, 1), atk(&d, 0, 3), atk(&d, 1, 0)), (1400, 1400, 1200));
    // It is that monster's: gone once it is turned face-down, and it grows anew.
    d.players[0].monsters[0].as_mut().unwrap().renew();
    assert_eq!(atk(&d, 0, 0), 1200);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1300);
}

#[test]
fn beanstalk_passes_its_growth_on_to_a_tribute_summon() {
    // Two small monsters and a Level 4 in play for 2 of your Standby Phases.
    let grown = |rank: &str| {
        let mut d = spirit(&[rank, "watering_can"], &[]);
        for (z, id) in [(0, FANG), (1, KURI), (2, CELTIC)] {
            place(&mut d, 0, z, id, ATT);
        }
        for _ in 0..4 {
            next_turn(&mut d, Phase::Main1);
        }
        d
    };
    let summoned = |rank: &str, id: CardId, tributes: &[usize]| {
        let mut d = grown(rank);
        d.players[0].hand = vec![id].into();
        // Watering Can's 500 isn't growth.
        use_sigil(&mut d, 1);
        choose(&mut d, false);
        run(&mut d);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: tributes.to_vec() }).unwrap();
        run(&mut d);
        let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap();
        (d, z)
    };
    for (rank, id, tributes, want) in [
        ("beanstalk:1", BLUE_EYES, vec![0, 1], 3000),
        ("beanstalk:2", BLUE_EYES, vec![0, 1], 3400),
        ("beanstalk:3", BLUE_EYES, vec![0, 1], 3800),
        ("beanstalk:2", SKULL, vec![0], 2700),
        ("beanstalk:2", SKULL, vec![2], 2500),
    ] {
        let (mut d, z) = summoned(rank, id, &tributes);
        assert_eq!(atk(&d, 0, z), want, "{rank} {tributes:?}");
        next_turn(&mut d, Phase::Main1);
        assert_eq!(atk(&d, 0, z), want, "it stays");
    }
    // Not a Tribute Set, though it is flipped later.
    let mut d = grown("beanstalk:3");
    d.players[0].hand = vec![SKULL].into();
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![0] }).unwrap();
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == SKULL)).unwrap();
    flip_summon(&mut d, z);
    run(&mut d);
    assert_eq!(atk(&d, 0, z), 2500);
}

#[test]
fn jack_in_the_box_hides_one_again() {
    let mut d = spirit(&["jack_in_the_box:1"], &[]);
    place(&mut d, 0, 0, EATER, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 0, 2, FANG, SET);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!(options_at(&d, sigil(0)), [vec![CardRef::monster(0, 0)]]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, SET);
    assert!(!usable(&d, 0));
}

#[test]
fn jack_in_the_box_two_burns_for_flip_monsters() {
    let flipped = |rank: &str| {
        let mut d = spirit(&[rank], &[]);
        d.players[1].lp = 50_000;
        place(&mut d, 0, 0, EATER, SET);
        place(&mut d, 0, 1, FANG, SET);
        for z in [1, 0] {
            flip_summon(&mut d, z);
            run(&mut d);
        }
        50_000 - d.players[1].lp
    };
    assert_eq!((flipped("jack_in_the_box:1"), flipped("jack_in_the_box:2")), (0, 300), "not for a monster that isn't FLIP");
    // By an attack, even if it is destroyed; not the opponent's.
    let mut d = defended(&["jack_in_the_box:2"], EATER, SET, SKULL, |_| ());
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000 - 300);
    let mut d = battled(&["jack_in_the_box:2"], SKULL, EATER, SET, |_| ());
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000);
}

#[test]
fn jack_in_the_box_three_flips_it_twice_in_a_turn() {
    let flips = |d: &Duel, z: usize| d.legal_actions().contains(&Action::FlipSummon { zone: z });
    // Man-Eater Bug's effect, on one of the opponent's monsters.
    let flip = |d: &mut Duel| {
        flip_summon(d, 0);
        loop {
            let all = d.legal_actions();
            let theirs = all.iter().find(|a| match a {
                Action::Pick { card } => card.player == 1,
                Action::Activate { targets, .. } => targets.first().is_some_and(|t| t.player == 1),
                _ => false,
            });
            let a = match d.prompt().kind {
                PromptKind::Window { .. } => Action::Pass,
                PromptKind::Pick { .. } | PromptKind::ChooseTargets { .. } => theirs.expect("one of theirs").clone(),
                _ => break,
            };
            d.apply(a).unwrap();
        }
    };
    for (rank, again) in [("jack_in_the_box:2", false), ("jack_in_the_box:3", true)] {
        let mut d = spirit(&[rank], &[]);
        d.players[1].lp = 50_000;
        place(&mut d, 0, 0, EATER, SET);
        for z in 0..3 {
            place(&mut d, 1, z, FANG, ATT);
        }
        flip(&mut d);
        use_sigil(&mut d, 0);
        run(&mut d);
        assert_eq!(flips(&d, 0), again, "{rank}");
        if again {
            flip(&mut d);
            assert_eq!((monsters(&d, 1).len(), d.players[1].lp), (1, 50_000 - 600), "its effect twice");
            assert!(!usable(&d, 0));
        }
    }
    // One Normal Summoned this turn waits for the next.
    let mut d = spirit(&["jack_in_the_box:3"], &[EATER]);
    summon(&mut d, EATER);
    run(&mut d);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    use_sigil(&mut d, 0);
    run(&mut d);
    assert!(!flips(&d, z));
}

#[test]
fn marching_boots_and_toy_drum_count_your_monsters() {
    let mut d = spirit(&["marching_boots"], &[]);
    place(&mut d, 0, 0, SKULL, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    assert_eq!(stats(&d, 0, 0), (2600, 1200));
    place(&mut d, 0, 1, FANG, SET);
    place(&mut d, 0, 2, FANG, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 2), atk(&d, 1, 0)), ((2800, 1200), (1500, 800), 1200), "one face-down counts");

    let mut d = spirit(&["toy_drum"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!(atk(&d, 0, 0), 1200, "not for itself");
    for (z, id, pos) in [(1, KURI, ATT), (2, CELTIC, ATT), (3, FANG, SET)] {
        place(&mut d, 0, z, id, pos);
    }
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2)), (1400, 500, 1400));
}

#[test]
fn keen_eyes_negates_a_trap_aimed_at_a_small_monster() {
    const BREAK: CardId = 4178474; // Raigeki Break
    // The opponent answers Pot of Greed with Raigeki Break on `at`.
    let shoot = |d: &mut Duel, zone: usize, at: usize| {
        d.players[0].hand = vec![POT].into();
        d.players[1].hand = vec![FANG].into();
        set_trap(d, 1, zone, BREAK);
        activate(d, POT, vec![]);
        while !matches!(d.prompt().kind, PromptKind::Window { .. }) || d.prompt().player != 1 {
            d.apply(Action::Pass).unwrap();
        }
        let source = CardRef::spell_trap(1, zone);
        let targets = options_at(d, source).into_iter().find(|t| t.contains(&CardRef::monster(0, at))).expect("it can target it");
        d.apply(Action::Activate { source, targets }).unwrap();
        run(d);
        assert!(in_grave(d, 1, BREAK));
        d.players[0].monsters[at].is_some()
    };
    let field = || {
        let mut d = spirit(&["keen_eyes"], &[]);
        for (z, id, pos) in [(0, FANG, ATT), (1, KURI, ATT), (2, CELTIC, ATT), (3, FANG, SET)] {
            place(&mut d, 0, z, id, pos);
        }
        d
    };
    let mut d = field();
    assert!(!shoot(&mut d, 0, 2), "Level 4");
    assert!(shoot(&mut d, 0, 0), "negated");
    assert!(!shoot(&mut d, 1, 1), "once per turn");
    assert!(!shoot(&mut field(), 0, 3), "one face-down");
}

#[test]
fn popcorn_box_pops_one_from_the_hand() {
    let mut d = spirit(&["popcorn_box"], &[KURI, CELTIC, POT]);
    place(&mut d, 0, 0, FANG, SET);
    place(&mut d, 0, 1, EATER, SET);
    place(&mut d, 0, 2, EATER, SET);
    flip_summon(&mut d, 0);
    assert!(!use_trigger(&mut d), "not a FLIP monster");
    // Man-Eater Bug's own effect has nothing of the opponent's to destroy.
    flip_summon(&mut d, 1);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&KURI));
    assert_eq!(d.players[0].hand.to_vec(), [CELTIC, POT]);
    d.players[0].hand = vec![KURI].into();
    if d.players[0].monsters[2].is_some() {
        flip_summon(&mut d, 2);
        run(&mut d);
    }
    assert_eq!(d.players[0].hand.to_vec(), [KURI], "once per turn");
    let mut d = spirit(&["popcorn_box"], &[CELTIC]);
    place(&mut d, 0, 0, EATER, SET);
    flip_summon(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), [CELTIC]);
}

#[test]
fn overwhelming_numbers_attack_twice_in_a_row() {
    let mut d = spirit(&["overwhelming_numbers"], &[]);
    for (z, id) in [(0, FANG), (1, FANG), (2, CELTIC), (3, HAYABUSA)] {
        place(&mut d, 0, z, id, ATT);
    }
    place(&mut d, 1, 0, FANG, Position::FaceUpDefense);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 2), atk(&d, 1, 0)), (1000, 1400, 1200));
    d.players[1].monsters = Default::default();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(!can_attack(&d, 0), "twice, not more");
    // Every one of them; another's attack in between ends it.
    attack(&mut d, 1, AttackTarget::Direct);
    assert!(can_attack(&d, 1));
    attack(&mut d, 2, AttackTarget::Direct);
    assert!(!can_attack(&d, 1) && !can_attack(&d, 2), "in a row, and not a Level 4");
    // One that attacks twice by itself has no third.
    attack(&mut d, 3, AttackTarget::Direct);
    attack(&mut d, 3, AttackTarget::Direct);
    assert!(!can_attack(&d, 3));
    assert_eq!(d.players[1].lp, 50_000 - 3 * 1000 - 1400 - 2 * 800);
}

/// Baby Dragon's passive adds a third attack, once per turn.
#[test]
fn overwhelming_numbers_with_baby_dragons_passive() {
    let mut d = spirit(&["overwhelming_numbers", DRAGON], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    to_battle(&mut d);
    for (z, most) in [(0, 3), (1, 2)] {
        for _ in 0..most {
            attack(&mut d, z, AttackTarget::Direct);
        }
        assert!(!can_attack(&d, z));
    }
    assert_eq!(d.players[1].lp, 50_000 - 5 * 1000);
}

#[test]
fn tape_measure_measures_the_other_monster() {
    // Level 6: 1200 + 600 against 2500; Level 4: 1200 + 400 against 1900.
    for (theirs, damage) in [(SKULL, 700), (SKILLED, 300)] {
        let mut d = battled(&["tape_measure"], FANG, theirs, ATT, |d| d.players[0].lp = 50_000);
        run(&mut d);
        assert_eq!(d.players[0].lp, 50_000 - damage);
        let mut d = defended(&["tape_measure"], FANG, ATT, theirs, |_| ());
        run(&mut d);
        assert_eq!(d.players[0].lp, 50_000 - damage);
    }
    let mut d = battled(&["tape_measure"], CELTIC, SKULL, ATT, |d| d.players[0].lp = 50_000);
    run(&mut d);
    assert_eq!(d.players[0].lp, 50_000 - 1100);
    // Nothing to measure in a direct attack.
    let mut d = spirit(&["tape_measure"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 50_000 - 1200);
}

#[test]
fn banana_peel_trips_a_giant() {
    for (id, tributes, down) in [(SKULL, vec![0], true), (CELTIC, vec![], false)] {
        let mut d = spirit(&["banana_peel"], &[]);
        next_turn(&mut d, Phase::Main1);
        place(&mut d, 1, 0, FANG, ATT);
        d.players[1].hand = vec![id].into();
        d.apply(Action::NormalSummon { hand_idx: 0, tributes }).unwrap();
        run(&mut d);
        let at = zone_of(&d, 1, id);
        assert_eq!(d.players[1].monsters[at].as_ref().unwrap().position == Position::FaceUpDefense, down);
    }
    // Not your own.
    let mut d = spirit(&["banana_peel"], &[SKULL]);
    place(&mut d, 0, 0, FANG, ATT);
    summon(&mut d, SKULL);
    assert!(!use_trigger(&mut d));
}

#[test]
fn trophy_tooth_draws_for_a_higher_level() {
    let drawn = |mine: CardId, theirs: CardId, extra: i32| {
        let mut d = battled(&["trophy_tooth"], mine, theirs, ATT, |d| d.players[0].monsters[0].as_mut().unwrap().boosts.push((extra, 0, u32::MAX)));
        run(&mut d);
        assert!(in_grave(&d, 1, theirs));
        d.players[0].hand.len()
    };
    assert_eq!(drawn(FANG, CELTIC, 2000), 1);
    assert_eq!(drawn(FANG, BABY, 2000), 0, "the same Level");
    assert_eq!(drawn(SKULL, CELTIC, 0), 0);
    assert_eq!(drawn(FANG, CELTIC, 200), 1, "both destroyed");
}

#[test]
fn firecracker_adds_300_once_per_turn() {
    let mut d = spirit(&["firecracker", "jack_in_the_box:2"], &[]);
    d.players[1].lp = 50_000;
    place(&mut d, 0, 0, EATER, SET);
    place(&mut d, 0, 1, EATER, SET);
    flip_summon(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000 - 600);
    flip_summon(&mut d, 1);
    run(&mut d);
    assert_eq!(d.players[1].lp, 50_000 - 900);
}

#[test]
fn honey_jar_and_burr_pay_for_the_fallen() {
    let mut d = battled(&["honey_jar", "burr"], CELTIC, SKULL, ATT, |d| d.players[0].lp = 50_000);
    run(&mut d);
    assert_eq!((d.players[0].lp, atk(&d, 1, 0)), (50_000 - 1100 + 300, 2000));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 1, 0), 2000, "it stays");
    // By an effect: Honey Jar only, for each of yours.
    let mut d = spirit(&["honey_jar", "burr"], &[]);
    place(&mut d, 0, 1, CELTIC, SET);
    place(&mut d, 1, 0, FANG, ATT);
    let lp = d.players[0].lp;
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert_eq!(d.players[0].lp, lp + 600);
}

#[test]
fn black_ribbon_counts_the_monsters_in_your_gy() {
    let mut d = spirit(&["black_ribbon"], &[]);
    place(&mut d, 0, 0, SKULL, ATT);
    place(&mut d, 1, 0, SKULL, ATT);
    d.players[1].graveyard = vec![FANG; 3].into();
    assert_eq!(atk(&d, 0, 0), 2500);
    // Not the Spell Card.
    d.players[0].graveyard = vec![FANG, POT].into();
    assert_eq!(atk(&d, 0, 0), 2600);
    // No maximum, and only yours.
    d.players[0].graveyard = vec![FANG; 12].into();
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (3700, 2500));
}

#[test]
fn dominoes_lasts_through_your_next_turn() {
    // In your turn: this one, the opponent's, and your next.
    let mut d = battled(&["dominoes"], FANG, SKULL, ATT, |d| place(d, 0, 1, CELTIC, ATT));
    run(&mut d);
    let mut seen = vec![atk(&d, 0, 1)];
    for _ in 0..3 {
        next_turn(&mut d, Phase::Main1);
        seen.push(atk(&d, 0, 1));
    }
    assert_eq!(seen, [1800, 1800, 1800, 1400]);
    // In the opponent's: the rest of it, and your next.
    let mut d = defended(&["dominoes"], FANG, ATT, SKULL, |d| place(d, 0, 1, CELTIC, ATT));
    run(&mut d);
    let mut seen = vec![atk(&d, 0, 1)];
    for _ in 0..2 {
        next_turn(&mut d, Phase::Main1);
        seen.push(atk(&d, 0, 1));
    }
    assert_eq!(seen, [1800, 1800, 1400]);
}

#[test]
fn stepladder_makes_it_level_4_this_turn() {
    let ladder = || {
        let mut d = spirit(&["stepladder"], &[BOOK_OF_MOON]);
        place(&mut d, 0, 0, FANG, ATT);
        place(&mut d, 0, 1, CELTIC, ATT);
        assert_eq!(options_at(&d, sigil(0)), [vec![CardRef::monster(0, 0)]]);
        use_sigil(&mut d, 0);
        run(&mut d);
        assert_eq!(d.level_of(CardRef::monster(0, 0)), 4);
        assert!(!usable(&d, 0));
        d
    };
    let mut d = ladder();
    assert_eq!(d.sigils_on(CardRef::monster(0, 0)).len(), 1, "its info names the sigil");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 3);
    // Turned face-down, it is Level 3 again, flipped the same turn or not.
    let mut d = ladder();
    let targets = vec![CardRef::monster(0, 0)];
    activate(&mut d, BOOK_OF_MOON, targets);
    run(&mut d);
    let m = d.players[0].monsters[0].as_mut().unwrap();
    assert_eq!(m.position, SET);
    m.position = ATT;
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 3);
}

#[test]
fn growth_chart_draws_for_a_tribute_summon() {
    let mut d = spirit(&["growth_chart"], &[SKULL, CELTIC]);
    place(&mut d, 0, 0, FANG, ATT);
    let mut plain = d.clone();
    summon(&mut d, SKULL);
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    summon(&mut plain, CELTIC);
    run(&mut plain);
    assert_eq!(plain.players[0].hand.len(), 1);
}

#[test]
fn seed_packet_adds_a_level_2_or_lower_monster() {
    let mut d = new_duel(&["seed_packet"], &[KURI]);
    run(&mut d);
    let mine = &d.players[0];
    assert_eq!(mine.hand.iter().filter(|&&c| c == KURI).count(), 1);
    assert!(mine.deck.iter().all(|&c| c != KURI));
}

#[test]
fn sunflower_gives_200_lp_for_each_monster() {
    let mut d = spirit(&["sunflower"], &[]);
    place(&mut d, 0, 0, SKULL, ATT);
    place(&mut d, 0, 1, FANG, SET);
    let lp = d.players[0].lp;
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, lp, "not in the opponent's");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, lp + 400);
}

#[test]
fn pillow_fort_strengthens_defenders() {
    let mut d = spirit(&["pillow_fort"], &[]);
    place(&mut d, 0, 0, FANG, Position::FaceUpDefense);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!((stats(&d, 0, 0), stats(&d, 0, 1)), ((1200, 1300), (1200, 800)));
    // Set, it has 1300 as it is flipped: 1200 doesn't get through.
    let mut d = defended(&["pillow_fort"], FANG, SET, BABY, |_| ());
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.players[1].lp), (vec![FANG], 50_000 - 100));
}

#[test]
fn sleepover_brings_a_second_face_down_monster() {
    let start = |id: CardId, tributes: Vec<usize>, set: bool, rest: &[CardId]| {
        let mut hand = vec![id];
        hand.extend(rest);
        let mut d = spirit(&["sleepover"], &hand);
        for &z in &tributes {
            place(&mut d, 0, z, CELTIC, ATT);
        }
        d.apply(if set { Action::SetMonster { hand_idx: 0, tributes } } else { Action::NormalSummon { hand_idx: 0, tributes } }).unwrap();
        d
    };
    // A Normal Set, a Tribute Set: a small one, face-down.
    for (id, tributes) in [(CELTIC, vec![]), (SKULL, vec![0])] {
        let mut d = start(id, tributes, true, &[KURI, CELTIC, POT, KURI]);
        run_to_pick(&mut d);
        assert_eq!(picks(&d), [KURI, KURI]);
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), 2, "once per turn: its own Set brings no third");
        assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == SET));
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::FlipSummon { .. })));
    }
    // Not a Normal Summon, nor with only bigger ones.
    for (set, rest) in [(false, KURI), (true, CELTIC)] {
        let mut d = start(FANG, vec![], set, &[rest]);
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), 1);
    }
}

#[test]
fn paper_mask_saves_face_down_monsters_once_a_turn() {
    let mut d = spirit(&["paper_mask"], &[]);
    place(&mut d, 0, 1, CELTIC, SET);
    place(&mut d, 0, 2, CELTIC, SET);
    place(&mut d, 1, 0, FANG, SET);
    dark_hole(&mut d, FANG);
    run(&mut d);
    assert_eq!((monsters(&d, 0), monsters(&d, 1)), (vec![CELTIC, CELTIC], vec![]), "both at once, not one face-up");
    // Not a second time that turn; again in the next.
    for left in [0, 1] {
        d.players[0].monsters = Default::default();
        place(&mut d, 0, 1, CELTIC, SET);
        let p = d.turn_player;
        d.players[p].hand = vec![DARK_HOLE].into();
        let source = CardRef::hand(p, 0);
        let targets = options_at(&d, source).remove(0);
        d.apply(Action::Activate { source, targets }).unwrap();
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), left);
        next_turn(&mut d, Phase::Main1);
    }
    // Battle still does.
    let mut d = defended(&["paper_mask"], FANG, SET, SKULL, |_| ());
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn spring_coil_returns_what_is_flipped() {
    let field = || {
        let mut d = spirit(&["spring_coil"], &[]);
        place(&mut d, 0, 0, FANG, SET);
        place(&mut d, 0, 1, CELTIC, SET);
        flip_summon(&mut d, 0);
        d
    };
    let mut d = field();
    answering(&mut d, true);
    assert_eq!((monsters(&d, 0), d.players[0].hand.to_vec()), (vec![CELTIC], vec![FANG]));
    flip_summon(&mut d, 1);
    answering(&mut d, true);
    assert_eq!(d.players[0].hand.to_vec(), [FANG, CELTIC], "as often as one is flipped");
    // "You can".
    let mut d = field();
    while matches!(d.prompt().kind, PromptKind::Window { .. } | PromptKind::Ask { .. } | PromptKind::ChooseTargets { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(monsters(&d, 0).len(), 2);
    // Its FLIP effect is there all the same.
    let mut d = spirit(&["spring_coil"], &[]);
    place(&mut d, 0, 0, EATER, SET);
    place(&mut d, 1, 0, SKULL, ATT);
    flip_summon(&mut d, 0);
    loop {
        let all = d.legal_actions();
        let a = match d.prompt().kind {
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Pick { .. } | PromptKind::ChooseTargets { .. } => all
                .iter()
                .find(|a| match a {
                    Action::Pick { card } => card.player == 1,
                    Action::Activate { targets, .. } => targets.first().is_none_or(|t| t.player == 1),
                    _ => false,
                })
                .expect("Summoned Skull")
                .clone(),
            _ => break,
        };
        d.apply(a).unwrap();
    }
    assert_eq!((monsters(&d, 1).len(), d.players[0].hand.to_vec()), (0, vec![EATER]));
    // Not by an attack of the opponent's, whether it survives or not.
    for (theirs, left) in [(KURI, 1), (SKULL, 0)] {
        let mut d = defended(&["spring_coil"], FANG, SET, theirs, |_| ());
        answering(&mut d, true);
        assert_eq!((monsters(&d, 0).len(), d.players[0].hand.contains(&FANG)), (left, false));
    }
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
    // Conduit's go there by a proc.
    let adds = |src: &str| src.contains("add_spirit_counters(") || src.contains("conduct_to_spirit(");
    let mut places: Vec<String> = effects().into_iter().filter(|e| adds(&e.2)).map(|e| e.0).collect();
    places.dedup();
    places.sort();
    let mut known = duel_core::engine::PLACES_COUNTERS;
    known.sort();
    assert_eq!(places, known);
    let uses = |id: &str| spirit(&[id], &[]).uses_spirit_counters(0);
    assert_eq!([PASSIVE, KNIGHT, DRAGON].map(uses), [true, false, false]);
}

/// Only a colon, a semicolon or "Once per turn/Duel, you can" starts a chain,
/// and not what happens "instead" of something that would.
#[test]
fn what_starts_a_chain_follows_the_wording() {
    let all = effects();
    assert!(all.len() >= 50, "{}", all.len());
    for (id, label, src) in all {
        let once = label.starts_with("Once per turn, ") || label.starts_with("Once per Duel, ");
        let chains = label.contains([':', ';']) || once && label.contains("you can ") && !(label.contains(" would ") && label.ends_with(" instead.")) && !label.contains(" instead of sending it to the GY");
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

#[path = "spirit_dragons.rs"]
mod dragons;

#[path = "spirit_zombies.rs"]
mod zombies;

#[path = "spirit_vampire_lord.rs"]
mod vampire_lord;

#[path = "spirit_skull_servant.rs"]
mod skull_servant;

#[path = "spirit_pumpking.rs"]
mod pumpking;
