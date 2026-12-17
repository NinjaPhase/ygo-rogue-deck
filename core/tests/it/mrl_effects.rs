//! Spell Ruler card effects, against the real card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const DARK_HOLE: CardId = 53129443;
const CHANGE_OF_HEART: CardId = 4031928;
const SWORDS: CardId = 72302403;
const LABYRINTH_WALL: CardId = 67284908;
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster L4 800/2000

const AMEBA: CardId = 95174353;
const GRIGGLE: CardId = 95744531;
const AXE: CardId = 40619825;
const BANISHER: CardId = 61528025;
const BLACK_ILLUSION: CardId = 41426869;
const BOAR_SOLDIER: CardId = 21340051;
const CEREMONIAL_BELL: CardId = 20228463;
const CHAIN_ENERGY: CardId = 79323590;
const CONFISCATION: CardId = 17375316;
const CURSE_OF_FIEND: CardId = 12470447;
const CYBER_JAR: CardId = 34124316;
const DARKNESS_APPROACHES: CardId = 80168720;
const DELINQUENT_DUO: CardId = 44763025;
const EATGABOON: CardId = 42578427;
const ELECTRIC_SNAKE: CardId = 11324436;
const FAIRYS_MIRROR: CardId = 17653779;
const GIANT_TRUNADE: CardId = 42703248;
const GRAVEKEEPERS_SERVANT: CardId = 16762927;
const HAMBURGER_RECIPE: CardId = 80811661;
const HUNGRY_BURGER: CardId = 30243636;
const HIROS_SCOUT: CardId = 81863068;
const INVADER: CardId = 3056267;
const JIGEN_BAKUDAN: CardId = 90020065;
const KARATE_MAN: CardId = 23289281;
const KOTODAMA: CardId = 19406822;
const MAGICAL_LABYRINTH: CardId = 64389297;
const MAHA_VAILO: CardId = 93013676;
const MEGAMORPH: CardId = 22046459;
const MESSENGER: CardId = 44656491;
const MINAR: CardId = 32539892;
const MST: CardId = 5318639;
const MYSTIC_TOMATO: CardId = 83011277;
const PAINFUL_CHOICE: CardId = 74191942;
const PENGUIN_KNIGHT: CardId = 36039163;
const RELINQUISHED: CardId = 64631466;
const RUSH_RECKLESSLY: CardId = 70046172;
const SENJU: CardId = 23401839;
const SNATCH_STEAL: CardId = 45986603;
const SPEAR_CRETIN: CardId = 58551308;
const SPELLBINDING: CardId = 18807108;
const TAILOR: CardId = 43641473;
const TOLL: CardId = 82003859;
const TOON_MERMAID: CardId = 65458948;
const TOON_SKULL: CardId = 91842653;
const TOON_WORLD: CardId = 15259703;
const UMIIRUKA: CardId = 82999629;
const WALL_SHADOW: CardId = 63162310;
const WEATHER_REPORT: CardId = 72053645;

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

/// A face-up Spell/Trap (activated before this turn).
fn place_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// The targets offered for activating `source`.
fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Answer the current pick prompt with `targets` (a resolving effect's
/// pick takes them one at a time).
fn pick(d: &mut Duel, targets: Vec<CardRef>) -> Vec<Event> {
    match d.prompt().kind {
        PromptKind::ChooseTargets { source } => d.apply(Action::Activate { source, targets }).unwrap(),
        PromptKind::Pick { .. } => {
            let mut ev = Vec::new();
            for card in targets {
                ev.extend(d.apply(Action::Pick { card }).unwrap());
            }
            ev
        }
        _ => panic!("not choosing: {:?}", d.prompt()),
    }
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

/// A pick the player may stop (`Action::Pass`): "any number of".
fn choosing_optional(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. }) && d.legal_actions().contains(&Action::Pass)
}

/// Pass every window (but not a pick) until something else is asked.
fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || d.prompt().kind == PromptKind::Idle {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
}

/// Play on (passing every window and pick, ending every turn) until `stop`
/// holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) {
    for _ in 0..500 {
        if stop(d) {
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        d.apply(a).unwrap();
    }
    panic!("never got there");
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn attacks(d: &Duel) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Attack { .. })).collect()
}

#[test]
fn every_spell_ruler_effect_card_has_effects() {
    let db = db();
    let mrl = db.set("MRL").expect("MRL is in the database");
    assert_eq!(mrl.cards.len(), 104);
    for (id, _) in &mrl.cards {
        let c = db.get(*id).unwrap();
        let plain = c.kind == CardKind::Monster && !c.subtypes.contains(&Subtype::Effect);
        assert!(plain || !c.effects.is_empty(), "{} has no effects", c.name);
    }
    let toon = db.get(TOON_MERMAID).unwrap();
    assert!(toon.subtypes.contains(&Subtype::Toon));
    assert!(!db.get(HUNGRY_BURGER).unwrap().can_normal_summon(), "Ritual Monsters aren't Normal Summoned");
}

#[test]
fn ritual_summon_tributes_enough_levels_from_hand_and_field() {
    let mut d = duel(&[HAMBURGER_RECIPE, HUNGRY_BURGER, SILVER_FANG]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 1, .. })));
    let recipe = hand_ref(&d, 0, HAMBURGER_RECIPE);
    assert!(!has_activation(&d, recipe), "one Level 3 isn't enough for Level 6");
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    let opts = options(&d, recipe);
    let burger = hand_ref(&d, 0, HUNGRY_BURGER);
    let fang_hand = CardRef::hand(0, 2);
    let field = CardRef::monster(0, 0);
    assert!(opts.contains(&vec![burger, fang_hand, field]) || opts.contains(&vec![burger, field, fang_hand]), "{opts:?}");
    let targets = opts.into_iter().find(|o| o.contains(&field)).unwrap();
    let ev = activate(&mut d, HAMBURGER_RECIPE, targets);
    settle(&mut d);
    assert!(ev.iter().any(|e| matches!(e, Event::RitualSummon { .. })) || monsters(&d, 0) == vec![HUNGRY_BURGER]);
    assert_eq!(monsters(&d, 0), vec![HUNGRY_BURGER]);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SILVER_FANG).count(), 2);
    // Properly summoned: it can be revived later.
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.proper));
}

#[test]
fn toons_need_toon_world_and_attack_directly_past_non_toons() {
    let mut d = duel(&[TOON_MERMAID]);
    let mermaid = hand_ref(&d, 0, TOON_MERMAID);
    assert!(!has_activation(&d, mermaid), "needs Toon World");
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    place_st(&mut d, 0, 0, TOON_WORLD);
    d.turn = 3;
    activate(&mut d, TOON_MERMAID, vec![]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![TOON_MERMAID]);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
    assert!(attacks(&d).is_empty(), "can't attack the turn it is summoned");

    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MERMAID, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    assert!(attacks(&d).contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 8000 - 500, "pays 500 to attack");
    assert_eq!(d.players[1].lp, 8000 - 1400);

    // Against a Toon, only the Toon.
    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MERMAID, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, TOON_SKULL, Position::FaceUpAttack);
    to_battle(&mut d);
    assert_eq!(attacks(&d), vec![Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }]);
}

#[test]
fn toons_are_destroyed_with_toon_world_by_a_quick_play() {
    let mut d = duel(&[MST]);
    place_st(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MERMAID, Position::FaceUpAttack);
    place(&mut d, 1, 0, TOON_SKULL, Position::FaceUpAttack);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty(), "the Toon goes with Toon World");
    assert_eq!(monsters(&d, 1), vec![TOON_SKULL], "not the opponent's Toon");
    assert!(d.players[0].graveyard.contains(&TOON_WORLD));
}

#[test]
fn quick_play_spells_work_in_the_battle_phase() {
    let mut d = duel(&[RUSH_RECKLESSLY]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    let rush = hand_ref(&d, 0, RUSH_RECKLESSLY);
    assert!(has_activation(&d, rush));
    activate(&mut d, RUSH_RECKLESSLY, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2100);
}

/// Player 0's monster in zone 0 attacks player 1's BEWD and is destroyed.
fn suicide(d: &mut Duel) {
    place(d, 1, 0, BEWD, Position::FaceUpAttack);
    to_battle(d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    for _ in 0..50 {
        if choosing(d) || d.prompt().kind == PromptKind::Idle {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn mystic_tomato_may_summon_a_dark_monster_from_the_deck() {
    let mut d = duel(&[]);
    d.players[0].deck.push(MYSTIC_TOMATO);
    place(&mut d, 0, 0, MYSTIC_TOMATO, Position::FaceUpAttack);
    suicide(&mut d);
    assert!(choosing(&d), "an optional trigger asks");
    assert!(d.legal_actions().contains(&Action::Pass));
    let deck_idx = d.players[0].deck.len() - 1;
    pick(&mut d, vec![CardRef::new(0, Location::Deck, deck_idx)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_TOMATO]);

    let mut d = duel(&[]);
    d.players[0].deck.push(MYSTIC_TOMATO);
    place(&mut d, 0, 0, MYSTIC_TOMATO, Position::FaceUpAttack);
    suicide(&mut d);
    d.apply(Action::Pass).unwrap();
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty(), "declined");
}

#[test]
fn electric_snake_draws_only_when_the_opponent_discards_it() {
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![ELECTRIC_SNAKE, SILVER_FANG];
    activate(&mut d, CONFISCATION, vec![]);
    settle(&mut d);
    assert!(d.hand_revealed(1));
    assert_eq!(d.players[0].lp, 7000);
    pick(&mut d, vec![CardRef::hand(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].graveyard, vec![ELECTRIC_SNAKE]);
    assert_eq!(d.players[1].hand.len(), 1 + 2, "drew 2");

    // Discarded by its owner's own card: nothing.
    let mut d = duel(&[DARKNESS_APPROACHES, ELECTRIC_SNAKE, SILVER_FANG]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let targets = vec![CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::monster(1, 0)];
    activate(&mut d, DARKNESS_APPROACHES, targets);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn delinquent_duo_discards_minar_which_burns_back() {
    let mut d = duel(&[DELINQUENT_DUO]);
    d.players[1].hand = vec![MINAR];
    activate(&mut d, DELINQUENT_DUO, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].graveyard, vec![MINAR]);
    assert_eq!(d.players[0].lp, 8000 - 1000 - 1000);
}

#[test]
fn gravekeepers_servant_mills_as_a_cost_so_penguin_knight_stays() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, GRAVEKEEPERS_SERVANT);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    d.players[0].deck.push(PENGUIN_KNIGHT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].graveyard, vec![PENGUIN_KNIGHT]);
    assert_eq!(d.players[1].lp, 8000 - 1400);
}

#[test]
fn banisher_of_the_light_banishes_instead() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, BANISHER, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    // Destroyed together: Banisher still sends them all away, itself too.
    assert!(d.players[1].graveyard.is_empty());
    assert!(d.players[1].banished.contains(&BEWD));
    assert!(d.players[0].banished.contains(&BANISHER));
    assert_eq!(d.players[0].graveyard, vec![DARK_HOLE], "Banisher was gone by then");

    let mut d = duel(&[MST]);
    place(&mut d, 0, 0, BANISHER, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, TOLL);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].banished, vec![TOLL]);
    assert_eq!(d.players[0].banished, vec![MST]);
}

#[test]
fn kotodama_destroys_a_newer_duplicate() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KOTODAMA, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    // Anything happening sees the field as it stands.
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![KOTODAMA]);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
}

#[test]
fn chain_energy_charges_for_cards_from_the_hand() {
    let mut d = duel(&[SILVER_FANG, MST]);
    place_st(&mut d, 1, 0, CHAIN_ENERGY);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    assert_eq!(d.players[0].lp, 7000);
}

/// Chain Energy's charge and a card's own LP cost are paid together: with
/// 900 LP, Premature Burial (800) can't also pay 500 from the hand, and
/// with 1300 it can (self-play found the engine offering it, then failing
/// to activate it).
#[test]
fn chain_energy_counts_toward_lp_costs() {
    const PREMATURE: CardId = 70828912;
    let premature = |d: &Duel| {
        d.legal_actions().into_iter().any(|a| matches!(a, Action::Activate { source, .. } if d.card_at(source) == Some(PREMATURE)))
    };
    let mut d = duel(&[PREMATURE]);
    d.players[0].graveyard.push(CELTIC);
    place_st(&mut d, 1, 0, CHAIN_ENERGY);
    d.players[0].lp = 900;
    assert!(!premature(&d), "900 LP can't pay 500 + 800");
    d.players[0].lp = 1300;
    assert!(premature(&d));
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].lp, 0, "both costs paid");
}

#[test]
fn ceremonial_bell_reveals_both_hands() {
    let mut d = duel(&[]);
    assert!(!d.hand_revealed(0) && !d.hand_revealed(1));
    place(&mut d, 1, 0, CEREMONIAL_BELL, Position::FaceUpAttack);
    assert!(d.hand_revealed(0) && d.hand_revealed(1));
}

#[test]
fn fairys_hand_mirror_redirects_change_of_heart() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, FAIRYS_MIRROR);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 1)]);
    let mirror = CardRef::spell_trap(1, 0);
    assert_eq!(d.prompt().player, 1);
    assert_eq!(options(&d, mirror), vec![vec![CardRef::monster(1, 0)]]);
    d.apply(Action::Activate { source: mirror, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG], "took the new target");
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn snatch_steal_takes_control_until_it_leaves_and_tailor_moves_equips() {
    let mut d = duel(&[SNATCH_STEAL, MST]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    assert!(monsters(&d, 1).is_empty());
    let st = (0..5).find(|&z| d.players[0].spell_traps[z].is_some()).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, st)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD], "back to its owner");

    // The opponent gains 1000 in their Standby Phase.
    let mut d = duel(&[SNATCH_STEAL]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.players[1].lp, 9000);

    // Tailor of the Fickle: Axe of Despair to another monster.
    let mut d = duel(&[TAILOR]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.players[0].spell_traps[0] =
        Some(FieldCard { equipped_to: Some(CardRef::monster(0, 0)), ..FieldCard::new(AXE, Position::FaceUpAttack, 0) });
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
    activate(&mut d, TAILOR, vec![CardRef::spell_trap(0, 0), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2200);
}

#[test]
fn relinquished_equips_copies_substitutes_and_reflects() {
    let mut d = duel(&[BLACK_ILLUSION, RELINQUISHED, SILVER_FANG]);
    let ritual = hand_ref(&d, 0, BLACK_ILLUSION);
    let opts = options(&d, ritual);
    assert!(!opts.is_empty());
    activate(&mut d, BLACK_ILLUSION, opts[0].clone());
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![RELINQUISHED]);
    let rel = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.is_some()).unwrap());

    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    assert!(has_activation(&d, rel));
    d.apply(Action::Activate { source: rel, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!((d.atk(rel), d.def(rel)), (1400, 1200));
    assert!(!has_activation(&d, rel), "max. 1");

    // The opponent's BEWD attacks it: Celtic is destroyed instead, and both
    // players take the damage.
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(rel.idx) }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(monsters(&d, 0), vec![RELINQUISHED]);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert_eq!(d.players[0].lp, 8000 - 1600);
    assert_eq!(d.players[1].lp, 8000 - 1600);
    assert_eq!(d.atk(rel), 0);
}

#[test]
fn cyber_jar_resets_the_field_from_the_top_of_both_decks() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CYBER_JAR, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.players[1].deck.push(DARK_HOLE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    for _ in 0..50 {
        if d.prompt().kind == PromptKind::Idle {
            break;
        }
        // Keep every summoned monster face-up.
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG; 5]);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG; 4]);
    assert!(d.players[1].hand.contains(&DARK_HOLE), "not a monster: to the hand");
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert!(d.players[0].graveyard.contains(&CYBER_JAR));
}

#[test]
fn spear_cretin_lets_each_player_revive_a_monster() {
    let mut d = duel(&[DARK_HOLE]);
    d.players[0].monsters[0] = Some(FieldCard { flipped: true, ..FieldCard::new(SPEAR_CRETIN, Position::FaceUpAttack, 0) });
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.players[0].graveyard.push(CELTIC);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    // Player 0 picks Celtic (not Spear Cretin itself), in face-down
    // Defense Position.
    assert_eq!(d.prompt().player, 0);
    assert_eq!(d.legal_actions().len(), 1, "only Celtic");
    pick(&mut d, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    // Picking it again: face-down (passing: face-up Attack).
    assert!(choosing_optional(&d));
    pick(&mut d, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert_eq!(d.prompt().player, 1);
    pick(&mut d, vec![CardRef::grave(1, 0)]);
    settle(&mut d);
    d.apply(Action::Pass).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().map(|m| (m.card, m.position)).collect::<Vec<_>>(),
               vec![(CELTIC, Position::FaceDownDefense)]);
    assert_eq!(d.players[1].monsters.iter().flatten().map(|m| (m.card, m.position)).collect::<Vec<_>>(),
               vec![(BEWD, Position::FaceUpAttack)]);
}

#[test]
fn weather_report_gives_a_second_battle_phase() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, SWORDS);
    place(&mut d, 0, 0, WEATHER_REPORT, Position::FaceDownDefense);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&SWORDS));
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Main2);
    assert!(d.legal_actions().contains(&Action::BattleAgain));
    d.apply(Action::BattleAgain).unwrap();
    assert_eq!(d.phase, Phase::Battle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].lp, 8000 - 2800);
    d.apply(Action::NextPhase).unwrap();
    assert!(!d.legal_actions().contains(&Action::BattleAgain), "only twice");
}

#[test]
fn megamorph_doubles_or_halves_by_life_points() {
    let mut d = duel(&[MEGAMORPH]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, MEGAMORPH, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400, "equal LP");
    d.players[0].lp = 4000;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2800);
    d.players[0].lp = 9000;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 700);
}

#[test]
fn spellbinding_circle_locks_its_target_and_dies_with_it() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    set_card(&mut d, 0, 0, SPELLBINDING);
    let circle = CardRef::spell_trap(0, 0);
    // Activated from the field (set before this turn).
    d.apply(Action::Activate { source: circle, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    settle(&mut d);
    assert_eq!(d.field_card(circle).unwrap().target, Some((CardRef::monster(1, 0), BEWD)));
    let mut b = d.clone();
    play_until(&mut b, |d| d.turn == 2 && d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle);
    assert!(!b.legal_actions().contains(&Action::ChangePosition { zone: 0 }), "its position is locked");
    play_until(&mut b, |d| d.turn == 2 && d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
    assert_eq!(attacks(&b).len(), 1, "only Celtic can attack: {:?}", attacks(&b));
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&SPELLBINDING));
}

#[test]
fn messenger_of_peace_stops_big_attackers_and_costs_upkeep() {
    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, MESSENGER);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    assert_eq!(attacks(&d), vec![Action::Attack { attacker: 1, target: AttackTarget::Direct }]);

    let mut d = duel(&[]);
    place_st(&mut d, 0, 0, MESSENGER);
    play_until(&mut d, |d| d.turn == 3 && choosing(d));
    assert_eq!(d.phase, Phase::Standby);
    pick(&mut d, vec![]);
    assert_eq!(d.players[0].lp, 7900);
    play_until(&mut d, |d| d.turn == 5 && choosing(d));
    d.apply(Action::Pass).unwrap();
    assert!(d.players[0].graveyard.contains(&MESSENGER), "not paid: destroyed");
}

#[test]
fn eatgaboon_answers_a_weak_normal_summon() {
    let mut d = duel(&[AMEBA]);
    set_card(&mut d, 1, 0, EATGABOON);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    let trap = CardRef::spell_trap(1, 0);
    for _ in 0..10 {
        if has_activation(&d, trap) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: trap, targets: vec![] }).unwrap();
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn painful_choice_lets_the_opponent_pick_one_of_five() {
    let mut d = duel(&[PAINFUL_CHOICE]);
    d.players[0].deck = vec![CELTIC, BEWD, SILVER_FANG, AMEBA, GRIGGLE, KOTODAMA];
    activate(&mut d, PAINFUL_CHOICE, vec![]);
    settle(&mut d);
    for i in 0..5 {
        assert_eq!(d.prompt().player, 0);
        pick(&mut d, vec![CardRef::new(0, Location::Deck, i)]);
        settle(&mut d);
    }
    assert_eq!(d.prompt().player, 1);
    let opts = d.legal_actions();
    assert_eq!(opts.len(), 5, "{opts:?}");
    let bewd = CardRef::new(0, Location::Deck, 1);
    pick(&mut d, vec![bewd]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![BEWD]);
    assert_eq!(d.players[0].graveyard.len(), 5);
    assert!(d.players[0].graveyard.contains(&PAINFUL_CHOICE));
    assert_eq!(d.players[0].deck, vec![KOTODAMA]);
}

#[test]
fn ameba_burns_and_griggle_heals_when_control_changes() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, AMEBA, Position::FaceUpAttack);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![AMEBA]);
    assert_eq!(d.players[0].lp, 6000, "its new controller takes 2000");
    // Going back home: once while face-up.
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.players[1].lp, 8000);

    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, GRIGGLE, Position::FaceUpAttack);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 11000);
}

#[test]
fn invader_of_the_throne_switches_control() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, INVADER, Position::FaceDownDefense);
    place(&mut d, 1, 2, BEWD, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![CardRef::monster(1, 2)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    assert_eq!(monsters(&d, 1), vec![INVADER]);
}

#[test]
fn karate_man_doubles_then_falls_in_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KARATE_MAN, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].graveyard.contains(&KARATE_MAN));
}

#[test]
fn jigen_bakudan_blows_up_its_own_side_once_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, JIGEN_BAKUDAN, Position::FaceDownDefense);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 2, CELTIC, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].lp, 8000 - (3000 + 1400) / 2);
}

#[test]
fn boar_soldier_dies_when_normal_summoned() {
    let mut d = duel(&[BOAR_SOLDIER]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BOAR_SOLDIER, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1000);
}

#[test]
fn senju_searches_a_ritual_monster_on_normal_summon() {
    let mut d = duel(&[SENJU]);
    d.players[0].deck.push(HUNGRY_BURGER);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert!(choosing(&d));
    let deck_idx = d.players[0].deck.iter().position(|&c| c == HUNGRY_BURGER).unwrap();
    pick(&mut d, vec![CardRef::new(0, Location::Deck, deck_idx)]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![HUNGRY_BURGER]);
}

#[test]
fn hiros_shadow_scout_discards_drawn_spells() {
    let mut d = duel(&[]);
    d.players[1].deck.extend([DARK_HOLE, CELTIC, MST]);
    d.players[1].hand.clear();
    place(&mut d, 0, 0, HIROS_SCOUT, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![CELTIC]);
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn maha_vailo_grows_with_equips_and_fields_boost_by_attribute() {
    let mut d = duel(&[AXE, UMIIRUKA]);
    place(&mut d, 0, 0, MAHA_VAILO, Position::FaceUpAttack);
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1550 + 1000 + 500);
    place(&mut d, 1, 0, AMEBA, Position::FaceUpAttack);
    activate(&mut d, UMIIRUKA, vec![]);
    settle(&mut d);
    assert_eq!((d.atk(CardRef::monster(1, 0)), d.def(CardRef::monster(1, 0))), (800, 0));
}

#[test]
fn magical_labyrinth_turns_labyrinth_wall_into_wall_shadow() {
    let mut d = duel(&[MAGICAL_LABYRINTH]);
    d.players[0].deck.push(WALL_SHADOW);
    place(&mut d, 0, 0, LABYRINTH_WALL, Position::FaceUpAttack);
    activate(&mut d, MAGICAL_LABYRINTH, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    let lab = CardRef::spell_trap(0, (0..5).find(|&z| d.players[0].spell_traps[z].is_some()).unwrap());
    let opts = options(&d, lab);
    assert_eq!(opts.len(), 1, "{opts:?}");
    d.apply(Action::Activate { source: lab, targets: opts[0].clone() }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![WALL_SHADOW]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.proper));
    assert!(d.players[0].graveyard.contains(&LABYRINTH_WALL));
    assert!(d.players[0].graveyard.contains(&MAGICAL_LABYRINTH));
}

#[test]
fn toll_and_curse_of_fiend_and_giant_trunade() {
    let mut d = duel(&[]);
    place_st(&mut d, 1, 0, TOLL);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 7500);

    // Curse of Fiend: only in the Standby Phase.
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = vec![CURSE_OF_FIEND];
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceDownDefense);
    while d.phase != Phase::Standby {
        d.apply(Action::NextPhase).unwrap();
    }
    let curse = hand_ref(&d, 0, CURSE_OF_FIEND);
    assert!(has_activation(&d, curse));
    activate(&mut d, CURSE_OF_FIEND, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. })), "locked this turn");

    let mut d = duel(&[GIANT_TRUNADE]);
    place_st(&mut d, 0, 0, TOLL);
    set_card(&mut d, 1, 0, FAIRYS_MIRROR);
    activate(&mut d, GIANT_TRUNADE, vec![]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&TOLL));
    assert_eq!(d.players[1].hand.iter().filter(|&&c| c == FAIRYS_MIRROR).count(), 1);
}

#[test]
fn rule_agents_finish_and_replay_spell_ruler_duels() {
    let db = db();
    let ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let pool = db.ids_in_set("mrl");
    for seed in 0..30u64 {
        // Two different 40-card slices of the set, so every card shows up.
        let rot = |k: usize| -> Vec<CardId> { (0..40).map(|i| pool[(i + k) % pool.len()]).collect() };
        let decks = [rot(seed as usize * 7), rot(seed as usize * 13 + 50)];
        let cfg = DuelConfig { seed, max_turns: Some(30), ..Default::default() };
        let (mut d, _) = Duel::new(db.clone(), decks, cfg).unwrap();
        let mut agents = [ai.clone(), ai.clone()];
        let mut steps = 0;
        while !d.is_over() {
            let legal = d.legal_actions();
            assert!(!legal.is_empty(), "seed {seed}: stuck at {:?}", d.prompt());
            let a = agents[d.prompt().player].choose(&d, &legal);
            d.apply(a).unwrap();
            steps += 1;
            assert!(steps < 20_000, "seed {seed}: no end");
        }
        let (r, _) = Duel::replay(db.clone(), &d.record()).unwrap();
        assert_eq!(r.result, d.result, "seed {seed}");
        assert_eq!(r.players[0].lp, d.players[0].lp, "seed {seed}");
    }
}

#[test]
fn cyber_jar_asks_for_face_down_monsters_before_summoning() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CYBER_JAR, Position::FaceDownDefense);
    // A Ritual Monster can't be summoned from the Deck: to the hand.
    d.players[0].deck.push(RELINQUISHED);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert_eq!(d.prompt().player, 0);
    let top = d.players[0].deck.len();
    let deck = |i: usize| CardRef::new(0, Location::Deck, i);
    // Four Silver Fangs fit: only which go face-down is asked.
    assert!(choosing_optional(&d));
    let offered = d.pick_options();
    assert!(!offered.contains(&deck(top - 1)), "not Relinquished");
    assert_eq!(offered.len(), 4);
    assert!(d.players[0].monsters.iter().all(Option::is_none), "nothing summoned yet");
    pick(&mut d, vec![deck(top - 2), deck(top - 3)]);
    d.apply(Action::Pass).unwrap();
    settle(&mut d);
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Pass).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    let positions: Vec<Position> = d.players[0].monsters.iter().flatten().map(|m| m.position).collect();
    assert_eq!(positions.iter().filter(|p| **p == Position::FaceDownDefense).count(), 2);
    assert_eq!(positions.iter().filter(|p| **p == Position::FaceUpAttack).count(), 2);
    assert!(d.players[0].hand.contains(&RELINQUISHED));
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG; 5]);
    assert!(d.players[1].monsters.iter().flatten().all(|m| m.position == Position::FaceUpAttack));
}

#[test]
fn ai_sets_cyber_jar_monsters_that_defend_better() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CYBER_JAR, Position::FaceDownDefense);
    d.players[0].deck.push(MYSTICAL_ELF); // 800/2000
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    let mut ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    for _ in 0..20 {
        if d.prompt().kind == PromptKind::Idle {
            break;
        }
        let legal = d.legal_actions();
        let a = ai.choose(&d, &legal);
        d.apply(a).unwrap();
    }
    let elf = d.players[0].monsters.iter().flatten().find(|m| m.card == MYSTICAL_ELF).expect("summoned");
    assert_eq!(elf.position, Position::FaceDownDefense);
    let fangs = d.players[0].monsters.iter().flatten().filter(|m| m.card == SILVER_FANG);
    assert!(fangs.into_iter().all(|m| m.position == Position::FaceUpAttack));
}

/// The real database plus a Spell that sends the top card of a Deck to the
/// GY (no card in the database mills by effect yet).
fn duel_with_mill(controller: &str) -> Duel {
    let real = db();
    let mut mill = real.get(DARK_HOLE).unwrap().clone();
    mill.id = 1;
    mill.name = "Test Mill".into();
    mill.effects = serde_json::from_str(&format!(
        r#"[{{"trigger":{{"on":"activate"}},"operation":[{{"op":"send_to_grave","what":{{"select":"all","filter":{{"zone":["deck"],"controller":"{controller}","top":1}}}}}}]}}]"#
    ))
    .unwrap();
    let cards = real.ids().into_iter().map(|id| real.get(id).unwrap().clone()).chain([mill]);
    let (mut d, _) =
        Duel::new(CardDb::from_cards(cards), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = vec![1];
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

#[test]
fn penguin_knight_milled_by_the_opponents_effect_shuffles_the_gy_back() {
    let mut d = duel_with_mill("opponent");
    d.players[1].deck.push(PENGUIN_KNIGHT);
    d.players[1].graveyard = vec![CELTIC];
    let deck_before = d.players[1].deck.len();
    activate(&mut d, 1, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle && d.chain().is_empty());
    assert!(d.players[1].graveyard.is_empty());
    assert_eq!(d.players[1].deck.len(), deck_before + 1);
    assert!(d.players[1].deck.contains(&PENGUIN_KNIGHT) && d.players[1].deck.contains(&CELTIC));
}

#[test]
fn penguin_knight_milled_by_your_own_effect_stays() {
    let mut d = duel_with_mill("you");
    d.players[0].deck.push(PENGUIN_KNIGHT);
    activate(&mut d, 1, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle && d.chain().is_empty());
    assert!(d.players[0].graveyard.contains(&PENGUIN_KNIGHT));
}

#[test]
fn ai_takes_the_second_battle_phase_when_it_can_attack() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    d.turn = 3;
    d.players[0].bp_twice_turn = Some(3);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Main2);
    let mut ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let legal = d.legal_actions();
    assert_eq!(ai.choose(&d, &legal), Action::BattleAgain);
    // With nothing able to attack, it doesn't.
    d.players[0].monsters[0].as_mut().unwrap().position = Position::FaceUpDefense;
    let legal = d.legal_actions();
    assert_ne!(ai.choose(&d, &legal), Action::BattleAgain);
}

/// Cyber Jar without its destroy (no card survives it in the database), so
/// monsters already on the field leave fewer free zones than monsters shown.
fn duel_with_jar_copy() -> Duel {
    let real = db();
    let mut jar = real.get(CYBER_JAR).unwrap().clone();
    jar.id = 2;
    jar.name = "Test Jar".into();
    let duel_core::effects::Operation::IfDone { then, .. } = jar.effects[0].operation[1].clone() else {
        panic!("Cyber Jar destroys, then the rest")
    };
    jar.effects[0].operation = then;
    let cards = real.ids().into_iter().map(|id| real.get(id).unwrap().clone()).chain([jar]);
    let (mut d, _) =
        Duel::new(CardDb::from_cards(cards), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

#[test]
fn cyber_jar_with_too_few_zones_asks_which_monsters_to_summon() {
    let mut d = duel_with_jar_copy();
    place(&mut d, 0, 0, 2, Position::FaceDownDefense);
    for z in 1..4 {
        place(&mut d, 0, z, CELTIC, Position::FaceUpAttack);
    }
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    // One free zone for five Silver Fangs: pick exactly one.
    assert_eq!(d.prompt().player, 0);
    assert!(!choosing_optional(&d));
    let opts = d.pick_options();
    assert_eq!(opts.len(), 5);
    pick(&mut d, vec![opts[2]]);
    settle(&mut d);
    // Its position, then player 1 (five free zones: not asked which).
    assert!(choosing_optional(&d));
    d.apply(Action::Pass).unwrap();
    settle(&mut d);
    assert_eq!(d.prompt().player, 1);
    assert!(choosing_optional(&d), "only the face-down pick");
    d.apply(Action::Pass).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == SILVER_FANG).count(), 1);
    assert_eq!(d.players[0].graveyard, vec![SILVER_FANG; 4]);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG; 5]);
}
