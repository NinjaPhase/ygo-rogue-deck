//! Starter Deck: Yugi and Starter Deck: Kaiba card effects, against the real
//! card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::{FieldCard, MONSTER_ZONES};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const KOUMORI: CardId = 67724379; // DARK dragon 1500/1200, Level 4
const FERAL_IMP: CardId = 41392891; // DARK fiend 1300/1400, Level 4
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const TRAP_HOLE: CardId = 4206964;
const SOGEN: CardId = 86318356;
const DRAGON_TREASURE: CardId = 1435851; // Dragon equip +300/+300
const MONSTER_REBORN: CardId = 83764718;
const MAN_EATER: CardId = 54652250; // EARTH insect 450/600, Flip

// Starter Deck: Yugi / Kaiba.
const SWORD_OF_DARK: CardId = 37120512;
const INVIGORATION: CardId = 98374133;
const DIAN_KETO: CardId = 84257639;
const OOKAZI: CardId = 19523799;
const DE_SPELL: CardId = 19159413;
const TRAP_MASTER: CardId = 46461247;
const CASTLE_WALLS: CardId = 44209392;
const REINFORCEMENTS: CardId = 17814387;
const JUST_DESSERTS: CardId = 24068492;
const SPY: CardId = 81820689;
const TELESCOPE: CardId = 17092736;
const PUPPETEER: CardId = 54098121;
const STERN_MYSTIC: CardId = 87557188;
const WALL_OF_ILLUSION: CardId = 13945283;
const WORM_BEAST: CardId = 6285791;
const LORD_OF_D: CardId = 17985575;
const FLUTE: CardId = 43973174;
const WABOKU: CardId = 12607053;
const CARD_DESTRUCTION: CardId = 72892473;
const LAST_WILL: CardId = 85602018;
const SOUL_EXCHANGE: CardId = 68005187;
const ULTIMATE_OFFERING: CardId = 80604091;
const REVERSE_TRAP: CardId = 77622396;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A Spell/Trap already face-up in a Spell & Trap Zone.
fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).expect("in hand"))
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn activate_set(d: &mut Duel, p: PlayerId, zone: usize, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source: CardRef::spell_trap(p, zone), targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Every target list offered for activating the card at `source`.
fn target_lists(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Pass every response window (both players) until something else is asked,
/// collecting the events.
fn pass(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        ev.extend(d.apply(Action::Pass).unwrap());
    }
    ev
}

/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) -> Vec<Event> {
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "not picking: {:?}", d.prompt().kind);
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap()
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 1's Battle Phase on turn 2, ready to attack.
fn to_opponent_battle(d: &mut Duel) {
    play_until(d, |d| d.turn == 2 && d.phase == Phase::Battle && idle(d));
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
}

/// Pass windows until the card at `r` may be activated.
fn until_can_activate(d: &mut Duel, r: CardRef) {
    for _ in 0..50 {
        if has_activation(d, r) {
            return;
        }
        assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "no window for {r:?}: {:?}", d.prompt().kind);
        d.apply(Action::Pass).unwrap();
    }
    panic!("never offered {r:?}");
}

/// Pass windows until a mandatory effect (a flip effect) picks its targets.
fn until_choosing(d: &mut Duel) {
    for _ in 0..50 {
        if matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }) {
            return;
        }
        assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "not choosing: {:?}", d.prompt().kind);
        d.apply(Action::Pass).unwrap();
    }
    panic!("never chose");
}

fn revealed(ev: &[Event]) -> Vec<(PlayerId, CardId)> {
    ev.iter()
        .filter_map(|e| match e {
            Event::Revealed { player, card } => Some((*player, *card)),
            _ => None,
        })
        .collect()
}

#[test]
fn every_starter_deck_effect_card_has_effects() {
    let db = db();
    for code in ["SDY", "SDK"] {
        let set = db.set(code).unwrap_or_else(|| panic!("{code} is in the database"));
        assert_eq!(set.cards.len(), 50, "{code}");
        for (id, _) in &set.cards {
            let c = db.get(*id).unwrap();
            let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
            assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
        }
    }
}

// ------------------------------------------------------------------ equips

#[test]
fn sword_of_dark_destruction_equips_only_dark_monsters() {
    let mut d = duel(&[SWORD_OF_DARK]);
    place(&mut d, 0, 0, FERAL_IMP, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    let src = hand_ref(&d, 0, SWORD_OF_DARK);
    assert_eq!(target_lists(&d, src), vec![vec![CardRef::monster(0, 0)]], "only the DARK monster");
    activate(&mut d, SWORD_OF_DARK, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200);
}

#[test]
fn invigoration_equips_only_earth_monsters() {
    let mut d = duel(&[INVIGORATION]);
    place(&mut d, 0, 0, FERAL_IMP, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    let src = hand_ref(&d, 0, INVIGORATION);
    assert_eq!(target_lists(&d, src), vec![vec![CardRef::monster(0, 1)]], "only the EARTH monster");
    activate(&mut d, INVIGORATION, vec![CardRef::monster(0, 1)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1800);
    assert_eq!(d.def(CardRef::monster(0, 1)), 1000);
}

// ------------------------------------------------------------ burn and LP

#[test]
fn dian_keto_gains_1000_and_ookazi_burns_800() {
    let mut d = duel(&[DIAN_KETO, OOKAZI]);
    activate(&mut d, DIAN_KETO, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    activate(&mut d, OOKAZI, vec![]);
    pass(&mut d);
    assert_eq!(d.players[1].lp, 7200);
}

#[test]
fn just_desserts_burns_500_per_opponent_monster() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUST_DESSERTS);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "no monsters: nothing to burn");
    for z in 0..3 {
        place(&mut d, 1, z, SILVER_FANG, Position::FaceUpAttack);
    }
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.players[1].lp, 6500, "3 monsters x 500");
    assert_eq!(d.players[0].lp, 8000);
}

// ---------------------------------------------------------- Spell/Trap removal

#[test]
fn de_spell_destroys_a_spell() {
    let mut d = duel(&[DE_SPELL]);
    set_card(&mut d, 1, 0, POT);
    d.players[1].field_zone = Some(FieldCard::new(SOGEN, Position::FaceUpAttack, 0));
    face_up(&mut d, 1, 1, ULTIMATE_OFFERING);
    let src = hand_ref(&d, 0, DE_SPELL);
    let lists = target_lists(&d, src);
    assert!(lists.contains(&vec![CardRef::spell_trap(1, 0)]), "a Set card");
    assert!(lists.contains(&vec![CardRef::field_zone(1)]), "a face-up Field Spell");
    assert!(!lists.contains(&vec![CardRef::spell_trap(1, 1)]), "not a face-up Trap");
    activate(&mut d, DE_SPELL, vec![CardRef::field_zone(1)]);
    pass(&mut d);
    assert!(d.players[1].field_zone.is_none());
    assert!(d.players[1].graveyard.contains(&SOGEN));
    // A Set Spell is revealed by being destroyed.
    d.players[0].hand.push(DE_SPELL);
    activate(&mut d, DE_SPELL, vec![CardRef::spell_trap(1, 0)]);
    pass(&mut d);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].graveyard.contains(&POT));
}

#[test]
fn de_spell_reveals_a_set_trap_and_leaves_it_set() {
    let mut d = duel(&[DE_SPELL]);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    let mut ev = activate(&mut d, DE_SPELL, vec![CardRef::spell_trap(1, 0)]);
    ev.extend(pass(&mut d));
    assert_eq!(revealed(&ev), vec![(1, TRAP_HOLE)]);
    let st = d.players[1].spell_traps[0].as_ref().expect("still there");
    assert_eq!(st.position, Position::FaceDownDefense, "still Set");
    assert!(d.players[0].graveyard.contains(&DE_SPELL));
}

#[test]
fn trap_master_destroys_a_trap() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRAP_MASTER, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    face_up(&mut d, 1, 1, ULTIMATE_OFFERING);
    d.players[1].field_zone = Some(FieldCard::new(SOGEN, Position::FaceUpAttack, 0));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d);
    let lists = target_lists(&d, CardRef::monster(0, 0));
    assert!(lists.contains(&vec![CardRef::spell_trap(1, 1)]), "a face-up Trap");
    assert!(!lists.contains(&vec![CardRef::field_zone(1)]), "not a face-up Spell");
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::spell_trap(1, 1)] }).unwrap();
    pass(&mut d);
    assert!(d.players[1].spell_traps[1].is_none());
    assert!(d.players[1].graveyard.contains(&ULTIMATE_OFFERING));
    assert!(d.players[1].spell_traps[0].is_some(), "the other one stays");
}

#[test]
fn trap_master_reveals_a_set_spell_and_leaves_it_set() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRAP_MASTER, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, POT);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d);
    let ev = d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::spell_trap(1, 0)] }).unwrap();
    let mut ev = ev;
    ev.extend(pass(&mut d));
    assert_eq!(revealed(&ev), vec![(1, POT)]);
    assert_eq!(d.players[1].spell_traps[0].as_ref().map(|s| s.position), Some(Position::FaceDownDefense));
}

// ------------------------------------------------------------- stat tricks

#[test]
fn castle_walls_and_reinforcements_last_until_the_end_of_the_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, CASTLE_WALLS);
    set_card(&mut d, 0, 1, REINFORCEMENTS);
    let celtic = CardRef::monster(0, 0);
    activate_set(&mut d, 0, 0, vec![celtic]);
    pass(&mut d);
    activate_set(&mut d, 0, 1, vec![celtic]);
    pass(&mut d);
    assert_eq!((d.atk(celtic), d.def(celtic)), (1900, 1700));
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!((d.atk(celtic), d.def(celtic)), (1400, 1200));
}

#[test]
fn reverse_trap_reverses_gains_and_losses_until_the_end_of_the_turn() {
    let mut d = duel(&[DRAGON_TREASURE, SWORD_OF_DARK]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 1, KOUMORI, Position::FaceUpAttack);
    set_card(&mut d, 0, 4, REVERSE_TRAP);
    let (bewd, koumori) = (CardRef::monster(0, 0), CardRef::monster(0, 1));
    activate(&mut d, DRAGON_TREASURE, vec![bewd]);
    pass(&mut d);
    activate(&mut d, SWORD_OF_DARK, vec![koumori]);
    pass(&mut d);
    assert_eq!((d.atk(bewd), d.def(bewd)), (3300, 2800));
    assert_eq!((d.atk(koumori), d.def(koumori)), (1900, 1000));
    activate_set(&mut d, 0, 4, vec![]);
    pass(&mut d);
    assert_eq!((d.atk(bewd), d.def(bewd)), (2700, 2200), "the equip's gain is a loss");
    assert_eq!((d.atk(koumori), d.def(koumori)), (1100, 1400), "and its loss a gain");
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.atk(bewd), 3300, "only this turn");
    assert_eq!(d.def(koumori), 1000);
}

// ------------------------------------------------------------ hidden cards

#[test]
fn the_inexperienced_spy_looks_at_a_chosen_card_in_the_opponents_hand() {
    let mut d = duel(&[SPY]);
    d.players[1].hand.clear();
    assert!(!has_activation(&d, hand_ref(&d, 0, SPY)), "an empty hand has nothing to see");
    d.players[1].hand = vec![POT, DARK_HOLE];
    let mut ev = activate(&mut d, SPY, vec![]);
    ev.extend(pass(&mut d));
    assert_eq!(d.prompt().player, 0);
    let opts = d.pick_options();
    assert_eq!(opts, vec![CardRef::hand(1, 0), CardRef::hand(1, 1)], "any card in that hand");
    assert!(!d.legal_actions().contains(&Action::Pass), "1 must be chosen");
    ev.extend(pick_card(&mut d, DARK_HOLE));
    ev.extend(play_until(&mut d, idle));
    assert_eq!(revealed(&ev), vec![(1, DARK_HOLE)]);
    let mut hand = d.players[1].hand.clone();
    hand.sort_unstable();
    let mut both = vec![POT, DARK_HOLE];
    both.sort_unstable();
    assert_eq!(hand, both, "it stays in the (shuffled) hand");
}

#[test]
fn ancient_telescope_shows_the_declared_number_from_the_top_of_the_opponents_deck() {
    let mut d = duel(&[TELESCOPE, TELESCOPE]);
    let top: Vec<CardId> = d.players[1].deck.iter().rev().take(3).copied().collect();
    let before = d.players[1].deck.clone();
    let mut ev = activate(&mut d, TELESCOPE, vec![]);
    ev.extend(pass(&mut d));
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "{:?}", d.prompt().kind);
    let opts: Vec<u32> = d.declare_options().into_iter().map(|(v, _)| v).collect();
    assert_eq!(opts, vec![1, 2, 3, 4, 5]);
    ev.extend(d.apply(Action::Declare { value: 3 }).unwrap());
    ev.extend(play_until(&mut d, idle));
    let shown = revealed(&ev);
    assert!(shown.iter().all(|&(p, _)| p == 1));
    assert_eq!(shown.iter().map(|&(_, c)| c).collect::<Vec<_>>(), top);
    assert_eq!(d.players[1].deck, before, "same order");
    // No more than the Deck holds.
    d.players[1].deck.truncate(2);
    activate(&mut d, TELESCOPE, vec![]);
    pass(&mut d);
    let opts: Vec<u32> = d.declare_options().into_iter().map(|(v, _)| v).collect();
    assert_eq!(opts, vec![1, 2]);
    // An empty Deck: nothing to look at.
    let mut d = duel(&[TELESCOPE]);
    d.players[1].deck.clear();
    assert!(!has_activation(&d, hand_ref(&d, 0, TELESCOPE)));
}

#[test]
fn the_stern_mystic_reveals_the_opponents_face_down_cards_and_leaves_them() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, STERN_MYSTIC, Position::FaceDownDefense);
    place(&mut d, 1, 0, TRAP_MASTER, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    set_card(&mut d, 0, 0, POT);
    let mut ev = d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    ev.extend(play_until(&mut d, idle));
    let mut shown = revealed(&ev);
    shown.sort_unstable();
    assert_eq!(shown, vec![(1, TRAP_HOLE), (1, TRAP_MASTER)]);
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceDownDefense));
    assert_eq!(d.players[1].spell_traps[0].as_ref().map(|s| s.position), Some(Position::FaceDownDefense));
    assert!(d.players[1].spell_traps[0].is_some(), "Trap Master's flip effect didn't happen");
}

#[test]
fn the_stern_mystic_needs_a_face_down_card_to_look_at() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, STERN_MYSTIC, Position::FaceDownDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let mut ev = d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    ev.extend(play_until(&mut d, idle));
    assert!(revealed(&ev).is_empty());
    assert!(!ev.iter().any(|e| matches!(e, Event::ChainResolving { .. })), "not activated: {ev:?}");
}

// ---------------------------------------------------------- effect monsters

#[test]
fn mysterious_puppeteer_gains_500_for_each_normal_or_flip_summon() {
    let mut d = duel(&[PUPPETEER, CELTIC]);
    place(&mut d, 0, 1, FERAL_IMP, Position::FaceDownDefense);
    let idx = d.players[0].hand.iter().position(|&c| c == PUPPETEER).unwrap();
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000, "not for itself");
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8500, "a Flip Summon");
    // The opponent's Normal Summon.
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    d.players[1].hand = vec![CELTIC];
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 9000);
    assert_eq!(d.players[1].lp, 8000);
    // Not for a Set.
    d.players[1].hand = vec![SILVER_FANG];
    d.players[1].normal_summoned_this_turn = false;
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn wall_of_illusion_returns_its_attacker_to_the_hand() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WALL_OF_ILLUSION, Position::FaceUpDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[1].monsters[0].is_none(), "bounced");
    assert!(d.players[1].hand.contains(&CELTIC));
    assert_eq!(d.players[1].lp, 7550, "after damage calculation: 1850 - 1400");
    assert!(d.players[0].monsters[0].is_some());
}

#[test]
fn wall_of_illusion_does_nothing_to_an_attacker_destroyed_by_battle() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WALL_OF_ILLUSION, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAN_EATER, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[1].graveyard.contains(&MAN_EATER), "destroyed, not bounced");
    assert!(!d.players[1].hand.contains(&MAN_EATER));
    assert!(d.players[1].monsters[0].is_none());
}

#[test]
fn wall_of_illusion_destroyed_by_battle_still_returns_its_attacker() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WALL_OF_ILLUSION, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[0].graveyard.contains(&WALL_OF_ILLUSION), "1200 beats 1000");
    assert!(d.players[1].monsters[0].is_none(), "bounced all the same (EVENT_BATTLED)");
    assert!(d.players[1].hand.contains(&SILVER_FANG));
}

#[test]
fn the_wicked_worm_beast_returns_to_the_hand_at_the_end_of_its_controllers_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WORM_BEAST, Position::FaceUpAttack);
    place(&mut d, 1, 0, WORM_BEAST, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].monsters[0].is_none(), "back in the hand");
    assert!(d.players[0].hand.contains(&WORM_BEAST));
    assert!(d.players[1].monsters[0].is_some(), "not in the opponent's End Phase");
    play_until(&mut d, |d| d.turn == 3);
    assert!(d.players[1].monsters[0].is_none());
    assert!(d.players[1].hand.contains(&WORM_BEAST));
}

#[test]
fn lord_of_d_stops_card_effects_targeting_dragons_on_the_field() {
    let mut d = duel(&[DRAGON_TREASURE, MONSTER_REBORN]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, KOUMORI, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, REINFORCEMENTS);
    assert!(has_activation(&d, hand_ref(&d, 0, DRAGON_TREASURE)), "without Lord of D.");
    place(&mut d, 0, 1, LORD_OF_D, Position::FaceUpAttack);
    assert!(!has_activation(&d, hand_ref(&d, 0, DRAGON_TREASURE)), "no Dragon can be targeted");
    let lists = target_lists(&d, CardRef::spell_trap(0, 0));
    assert_eq!(lists, vec![vec![CardRef::monster(0, 1)]], "only Lord of D. itself, not either Dragon");
    // A Dragon in the GY isn't on the field.
    d.players[1].graveyard.push(BEWD);
    let reborn = target_lists(&d, hand_ref(&d, 0, MONSTER_REBORN));
    assert_eq!(reborn, vec![vec![CardRef::grave(1, 0)]]);
    // Face-down, Lord of D. protects nothing.
    d.players[0].monsters[1].as_mut().unwrap().position = Position::FaceDownDefense;
    assert!(has_activation(&d, hand_ref(&d, 0, DRAGON_TREASURE)));
}

#[test]
fn the_flute_of_summoning_dragon_summons_two_dragons_with_lord_of_d() {
    let mut d = duel(&[FLUTE, KOUMORI, BEWD, CELTIC]);
    assert!(!has_activation(&d, hand_ref(&d, 0, FLUTE)), "needs Lord of D.");
    // The opponent's Lord of D. counts too.
    place(&mut d, 1, 0, LORD_OF_D, Position::FaceUpAttack);
    activate(&mut d, FLUTE, vec![]);
    pass(&mut d);
    let opts: Vec<CardId> = d.pick_options().into_iter().filter_map(|r| d.card_at(r)).collect();
    assert_eq!(opts.len(), 2, "only the Dragons: {opts:?}");
    pick_card(&mut d, KOUMORI);
    pick_card(&mut d, BEWD);
    play_until(&mut d, idle);
    let mine: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert!(mine.contains(&KOUMORI) && mine.contains(&BEWD), "{mine:?}");
    assert_eq!(d.players[0].hand, vec![CELTIC]);
}

#[test]
fn the_flute_of_summoning_dragon_does_nothing_if_lord_of_d_is_gone() {
    let mut d = duel(&[FLUTE, KOUMORI]);
    place(&mut d, 0, 0, LORD_OF_D, Position::FaceUpAttack);
    // The opponent stops to answer it.
    d.set_full_chain(1, true);
    activate(&mut d, FLUTE, vec![]);
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }));
    // Remove Lord of D. before it resolves.
    d.players[0].monsters[0] = None;
    pass(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::Pick { .. }));
    assert!(d.players[0].hand.contains(&KOUMORI));
}

#[test]
fn the_flute_of_summoning_dragon_summons_at_least_one_and_no_more_than_the_free_zones() {
    let mut d = duel(&[FLUTE, KOUMORI, BEWD]);
    place(&mut d, 0, 0, LORD_OF_D, Position::FaceUpAttack);
    for z in 1..4 {
        place(&mut d, 0, z, CELTIC, Position::FaceUpAttack);
    }
    activate(&mut d, FLUTE, vec![]);
    pass(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    assert!(!d.legal_actions().contains(&Action::Pass), "at least 1");
    pick_card(&mut d, BEWD);
    play_until(&mut d, idle);
    assert_eq!(d.players[0].hand, vec![KOUMORI], "1 free zone: only 1");
    // No free zone: it can't be activated.
    d.players[0].hand.push(FLUTE);
    assert!(!has_activation(&d, hand_ref(&d, 0, FLUTE)));
    // With 2 zones, the player may stop after 1.
    let mut d = duel(&[FLUTE, KOUMORI, BEWD]);
    place(&mut d, 0, 0, LORD_OF_D, Position::FaceUpAttack);
    activate(&mut d, FLUTE, vec![]);
    pass(&mut d);
    pick_card(&mut d, KOUMORI);
    assert!(d.legal_actions().contains(&Action::Pass));
    d.apply(Action::Pass).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].hand, vec![BEWD]);
}

// -------------------------------------------------------------- battle tricks

#[test]
fn waboku_stops_battle_damage_and_destruction_for_the_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, WABOKU);
    to_opponent_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_some(), "not destroyed by battle");
    assert_eq!(d.players[0].lp, 8000);
    // The rest of the turn too.
    attack(&mut d, 1, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_some());
    assert_eq!(d.players[0].lp, 8000);
    // Not next turn.
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Battle && idle(d));
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.players[0].lp, 6400);
}

#[test]
fn waboku_protects_its_users_attackers_in_their_own_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, WABOKU);
    to_battle(&mut d);
    activate_set(&mut d, 0, 0, vec![]);
    play_until(&mut d, idle);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, idle);
    assert!(d.players[0].monsters[0].is_some());
    assert_eq!(d.players[0].lp, 8000);
}

// -------------------------------------------------------------------- hands

#[test]
fn card_destruction_discards_both_hands_and_redraws() {
    let mut d = duel(&[CARD_DESTRUCTION, POT, DARK_HOLE]);
    d.players[1].hand = vec![CELTIC, CELTIC, CELTIC];
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[1].hand.len(), 3);
    assert!(d.players[0].graveyard.contains(&POT) && d.players[0].graveyard.contains(&DARK_HOLE));
    assert_eq!(d.players[1].graveyard.iter().filter(|&&c| c == CELTIC).count(), 3);
    assert!(d.players[0].hand.iter().all(|&c| c == SILVER_FANG));
}

#[test]
fn card_destruction_with_an_empty_hand_draws_nothing_for_that_player() {
    let mut d = duel(&[CARD_DESTRUCTION, POT]);
    d.players[1].hand.clear();
    let deck = d.players[1].deck.len();
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[1].deck.len(), deck);
    // Only Card Destruction in hand, and an empty opposing hand: nothing to do.
    let mut d = duel(&[CARD_DESTRUCTION]);
    d.players[1].hand.clear();
    assert!(!has_activation(&d, hand_ref(&d, 0, CARD_DESTRUCTION)));
}

// ----------------------------------------------------------------- summoning

/// The monster cards on `p`'s field.
fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

/// Answer the follow-up summon (Last Will's delayed effect) with `id`.
fn choose_follow_up(d: &mut Duel, id: CardId) {
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "not choosing: {:?}", d.prompt().kind);
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets.len() == 1 && d.card_at(targets[0]) == Some(id)))
        .expect("can choose it");
    d.apply(a).unwrap();
}

#[test]
fn last_will_summons_at_once_if_a_monster_went_to_the_graveyard_this_turn() {
    let mut d = duel(&[LAST_WILL, DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    activate(&mut d, LAST_WILL, vec![]);
    pass(&mut d);
    let opts: Vec<CardId> = d.pick_options().into_iter().filter_map(|r| d.card_at(r)).collect();
    assert!(!opts.is_empty() && opts.iter().all(|&c| c == SILVER_FANG), "1500 ATK or less: {opts:?}");
    assert!(d.legal_actions().contains(&Action::Pass), "you may");
    let deck = d.players[0].deck.len();
    pick_card(&mut d, SILVER_FANG);
    play_until(&mut d, idle);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    assert_eq!(d.players[0].deck.len(), deck - 1);
}

#[test]
fn last_will_waits_for_a_monster_to_go_to_the_graveyard_later_in_the_turn() {
    let mut d = duel(&[LAST_WILL, DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    // An old monster in the GY doesn't count, but it can be activated.
    d.players[0].graveyard.push(FERAL_IMP);
    activate(&mut d, LAST_WILL, vec![]);
    play_until(&mut d, idle);
    assert!(d.players[0].graveyard.contains(&LAST_WILL));
    assert_eq!(monsters(&d, 0), vec![CELTIC], "nothing yet");
    // Dark Hole sends Celtic to the GY: Last Will's summon happens then.
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    choose_follow_up(&mut d, SILVER_FANG);
    play_until(&mut d, idle);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    // Only once.
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, idle);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn last_will_counts_only_monsters_from_your_monster_zone_this_turn() {
    let mut d = duel(&[LAST_WILL, DARK_HOLE]);
    // The opponent's monster going to their GY doesn't count.
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    activate(&mut d, LAST_WILL, vec![]);
    play_until(&mut d, idle);
    assert!(monsters(&d, 0).is_empty());
    // Nor one of yours sent there last turn.
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1 && idle(d));
    d.players[0].hand.push(LAST_WILL);
    activate(&mut d, LAST_WILL, vec![]);
    play_until(&mut d, idle);
    assert!(monsters(&d, 0).is_empty());
    // The delayed effect ends with the turn.
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 5 && d.phase == Phase::Main1 && idle(d));
    d.players[0].hand.push(DARK_HOLE);
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, idle);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn soul_exchange_tributes_an_opponents_monster_and_skips_the_battle_phase() {
    let mut d = duel(&[SOUL_EXCHANGE, SUMMONED_SKULL]);
    d.turn = 3;
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, CELTIC, Position::FaceUpAttack);
    activate(&mut d, SOUL_EXCHANGE, vec![CardRef::monster(1, 2)]);
    pass(&mut d);
    // A Tribute Summon must tribute it (the opponent's zone 2 is 5 + 2).
    let skull = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    let tributes: Vec<Vec<usize>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if hand_idx == skull => Some(tributes),
            _ => None,
        })
        .collect();
    assert_eq!(tributes, vec![vec![MONSTER_ZONES + 2]]);
    d.apply(Action::NormalSummon { hand_idx: skull, tributes: vec![MONSTER_ZONES + 2] }).unwrap();
    play_until(&mut d, idle);
    assert!(d.players[1].monsters[2].is_none());
    assert!(d.players[1].graveyard.contains(&CELTIC), "to its owner's GY");
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL));
    assert!(d.players[0].monsters[0].is_some(), "the own monster stays");
    // No Battle Phase this turn.
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::End);
}

#[test]
fn soul_exchange_only_in_main_phase_1() {
    let mut d = duel(&[SOUL_EXCHANGE]);
    d.turn = 3;
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    assert!(has_activation(&d, hand_ref(&d, 0, SOUL_EXCHANGE)));
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Main2);
    assert!(!has_activation(&d, hand_ref(&d, 0, SOUL_EXCHANGE)));
}

#[test]
fn ultimate_offering_gives_an_extra_summon_in_the_main_phase() {
    let mut d = duel(&[CELTIC, FERAL_IMP]);
    face_up(&mut d, 0, 0, ULTIMATE_OFFERING);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), "summon used");
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.prompt().player, 0);
    let legal = d.legal_actions();
    assert!(legal.contains(&Action::Pass));
    assert!(legal.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    assert!(!legal.contains(&Action::NextPhase), "only the summon now");
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 2);
    assert!(d.legal_actions().contains(&Action::NextPhase), "back to the Main Phase");
    // Nothing left to summon: it can't be used.
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn ultimate_offering_sets_a_monster_in_the_opponents_battle_phase() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, ULTIMATE_OFFERING);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1 && idle(d));
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "not in the opponent's Main Phase");
    d.players[0].hand = vec![FERAL_IMP];
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Battle && idle(d));
    attack(&mut d, 0, AttackTarget::Direct);
    until_can_activate(&mut d, CardRef::spell_trap(0, 0));
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    assert_eq!(d.prompt().player, 0, "{:?}", d.prompt());
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| (m.card, m.position)), Some((FERAL_IMP, Position::FaceDownDefense)));
    assert!(!d.players[0].normal_summoned_this_turn, "an extra summon");
    // The attack is replayed (or not) now that there is a monster.
    play_until(&mut d, |d| d.turn == 3);
}

#[test]
fn ultimate_offering_can_be_declined() {
    let mut d = duel(&[CELTIC]);
    face_up(&mut d, 0, 0, ULTIMATE_OFFERING);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    d.apply(Action::Pass).unwrap();
    assert!(idle(&d));
    assert!(d.legal_actions().contains(&Action::NextPhase));
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }), "the Normal Summon is still there");
}

#[test]
fn ultimate_offering_summons_as_its_link_resolves_and_chains_once_per_monster() {
    let mut d = duel(&[CELTIC, FERAL_IMP, SILVER_FANG]);
    d.players[0].hand = vec![CELTIC, FERAL_IMP];
    face_up(&mut d, 0, 0, ULTIMATE_OFFERING);
    d.set_full_chain(0, true);
    let uo = CardRef::spell_trap(0, 0);
    activate_set(&mut d, 0, 0, vec![]);
    // Its user may chain it again: 2 monsters to summon.
    until_can_activate(&mut d, uo);
    activate_set(&mut d, 0, 0, vec![]);
    assert_eq!(d.players[0].lp, 7000);
    // A third link would have nothing left to summon.
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        assert!(!has_activation(&d, uo), "only 2 monsters");
        d.apply(Action::Pass).unwrap();
    }
    // Link 2 resolves: its summon, then link 1 resumes the chain.
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(d.prompt().kind, PromptKind::Idle, "link 1's summon");
    assert_eq!(d.legal_actions(), vec![Action::Pass, Action::NormalSummon { hand_idx: 0, tributes: vec![] }, Action::SetMonster { hand_idx: 0, tributes: vec![] }]);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(monsters(&d, 0), vec![FERAL_IMP, CELTIC]);
    assert!(!d.players[0].normal_summoned_this_turn);
}

#[test]
fn ultimate_offering_summon_triggers_wait_for_the_chain() {
    let mut d = duel(&[CELTIC]);
    face_up(&mut d, 0, 0, ULTIMATE_OFFERING);
    place(&mut d, 0, 4, PUPPETEER, Position::FaceUpAttack);
    activate_set(&mut d, 0, 0, vec![]);
    pass(&mut d);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, idle);
    assert_eq!(d.players[0].lp, 8000, "paid 500, gained 500 (Mysterious Puppeteer)");
}

// -------------------------------------------------------------- equip limits

#[test]
fn an_equip_restricted_to_a_type_is_destroyed_when_the_monster_changes_type() {
    const DNA_SURGERY: CardId = 74701381;
    let mut d = duel(&[DRAGON_TREASURE]);
    place(&mut d, 0, 0, KOUMORI, Position::FaceUpAttack);
    set_card(&mut d, 0, 4, DNA_SURGERY);
    activate(&mut d, DRAGON_TREASURE, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800);
    activate_set(&mut d, 0, 4, vec![]);
    pass(&mut d);
    let fiend = d.declare_options().into_iter().find(|(_, l)| l == "Fiend").expect("Fiend").0;
    d.apply(Action::Declare { value: fiend }).unwrap();
    play_until(&mut d, idle);
    assert!(d.players[0].graveyard.contains(&DRAGON_TREASURE), "no longer a Dragon");
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500);
}

#[test]
fn sword_of_dark_destruction_is_destroyed_when_its_monster_stops_being_dark() {
    let mut d = duel(&[SWORD_OF_DARK, POT]);
    place(&mut d, 0, 0, FERAL_IMP, Position::FaceUpAttack);
    activate(&mut d, SWORD_OF_DARK, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    // Stand-in for an Attribute change: an EARTH monster where it was.
    d.players[0].monsters[0].as_mut().unwrap().card = CELTIC;
    activate(&mut d, POT, vec![]);
    play_until(&mut d, idle);
    assert!(d.players[0].graveyard.contains(&SWORD_OF_DARK));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}
