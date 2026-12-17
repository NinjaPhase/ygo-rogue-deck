//! Labyrinth of Nightmare card effects, against the real card database.

use std::sync::OnceLock;

use duel_core::card::{CardKind, Subtype};
use duel_core::effects::EffectDecl;
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::{FieldCard, GraveMark};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

/// The id of the card with this name.
fn id(name: &str) -> CardId {
    let db = db();
    let mut ids: Vec<CardId> = db.ids().into_iter().filter(|&i| db.get(i).unwrap().name == name).collect();
    ids.sort();
    *ids.first().unwrap_or_else(|| panic!("no card named {name}"))
}

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon L8 3000/2500
const GEMINI: CardId = 69140098; // EARTH spellcaster L4 1900/900
const SKULL: CardId = 70781052; // DARK fiend L6 2500/1200
const FERAL_IMP: CardId = 41392891; // DARK fiend L4 1300/1400
const KURIBOH: CardId = 40640057; // DARK fiend L1 300/200
const ELF: CardId = 15025844; // LIGHT spellcaster L4 800/2000
const MAN_EATER: CardId = 54652250; // flip: destroy a monster
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const POLY: CardId = 24094653;
const REBORN: CardId = 83764718;
const SOLEMN: CardId = 41420027;
const MIRROR_FORCE: CardId = 44095762;
const HEAVY_STORM: CardId = 19613556;
const UMI: CardId = 22702055;

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    duel_seeded(hand, 0)
}

fn duel_seeded(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up Continuous Spell/Trap.
fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn card_at(d: &Duel, r: CardRef) -> Option<CardId> {
    d.card_at(r)
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Play on (passing every window, ending every turn) until `stop` holds;
/// the events on the way.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..800 {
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

fn main1_of(turn: u32) -> impl Fn(&Duel) -> bool {
    move |d: &Duel| d.turn == turn && d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
}

fn grave_mark(card: CardId, turn: u32) -> GraveMark {
    GraveMark {
        card,
        turn,
        battle: false,
        destroyed: false,
        by_opponent: false,
        from_monster_zone: false,
        fusion_material: false,
        by_continuous_spell: false,
    }
}

// ------------------------------------------------------------------ data

#[test]
fn every_labyrinth_effect_card_has_effects() {
    let db = db();
    let lon = db.set("LON").expect("LON is in the database");
    assert_eq!(lon.cards.len(), 105);
    for (id, _) in &lon.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
    }
    // The Slime Token is a card, but never in a pack or a deck.
    let token = db.get(21770261).expect("Slime Token");
    assert!(token.is_token());
    assert!(!db.ids().contains(&21770261));
}

/// Every key written in a card's effects is one the engine reads (serde
/// skips unknown keys, which would hide a misspelt one).
#[test]
fn effect_scripts_have_no_unknown_keys() {
    fn check(src: &serde_json::Value, back: &serde_json::Value, path: &str, errs: &mut Vec<String>) {
        match (src, back) {
            (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
                for (k, v) in a {
                    match b.get(k) {
                        Some(w) => check(v, w, &format!("{path}.{k}"), errs),
                        None => errs.push(format!("{path}.{k}")),
                    }
                }
            }
            (serde_json::Value::Array(a), serde_json::Value::Array(b)) => {
                for (i, (v, w)) in a.iter().zip(b).enumerate() {
                    check(v, w, &format!("{path}[{i}]"), errs);
                }
            }
            _ => {}
        }
    }
    let conn = rusqlite::Connection::open(DB_PATH).unwrap();
    let mut stmt = conn.prepare("SELECT name, effects FROM cards").unwrap();
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap();
    let mut errs = Vec::new();
    for row in rows {
        let (name, json) = row.unwrap();
        let src: serde_json::Value = serde_json::from_str(&json).unwrap();
        let effects: Vec<EffectDecl> = serde_json::from_value(src.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let back = serde_json::to_value(&effects).unwrap();
        check(&src, &back, &name, &mut errs);
    }
    assert!(errs.is_empty(), "unknown keys: {errs:?}");
}

// ------------------------------------------------------------- summoning

#[test]
fn curse_of_the_masked_beast_ritual_summons_with_eight_levels() {
    let beast = id("The Masked Beast");
    let curse = id("Curse of the Masked Beast");
    let mut d = duel(&[curse, beast, GEMINI, CELTIC, BEWD]);
    // The Masked Beast can't be Normal Summoned or Set.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 1, .. } | Action::SetMonster { hand_idx: 1, .. })));
    let opts: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if source == CardRef::hand(0, 0) => Some(targets),
            _ => None,
        })
        .collect();
    // Blue-Eyes alone, or Gemini Elf + Celtic Guardian; nothing spare.
    assert_eq!(opts.len(), 2, "{opts:?}");
    let two = vec![CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::hand(0, 3)];
    assert!(opts.contains(&two));
    activate(&mut d, curse, two);
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == beast).expect("summoned");
    assert!(m.proper && m.special);
    assert!(d.players[0].graveyard.contains(&GEMINI) && d.players[0].graveyard.contains(&CELTIC));
    assert_eq!(d.players[0].hand, vec![BEWD]);
}

#[test]
fn polymerization_fuses_humanoid_worm_drake_and_supply_returns_its_materials() {
    let drake = id("Worm Drake");
    let slime = id("Humanoid Slime");
    let fusion = id("Humanoid Worm Drake");
    let supply = id("Supply");
    let mut d = duel(&[POLY, drake, slime]);
    d.players[0].extra = vec![fusion];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(fusion));
    let mut mats = d.players[0].monsters[2].as_ref().unwrap().materials.clone();
    mats.sort();
    assert_eq!(mats, vec![slime, drake]);
    // Supply flipped: both materials back to the hand.
    place(&mut d, 0, 1, supply, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let both: Vec<CardRef> = [drake, slime]
        .iter()
        .map(|c| CardRef::grave(0, d.players[0].graveyard.iter().position(|g| g == c).unwrap()))
        .collect();
    let both = d
        .legal_actions()
        .into_iter()
        .find_map(|a| match a {
            Action::Activate { targets, .. } if targets.len() == 2 && both.iter().all(|r| targets.contains(r)) => Some(targets),
            _ => None,
        })
        .expect("both materials");
    act(&mut d, CardRef::monster(0, 1), both);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn de_fusion_returns_the_fusion_and_summons_its_materials() {
    let drake = id("Worm Drake");
    let slime = id("Humanoid Slime");
    let fusion = id("Humanoid Worm Drake");
    let defusion = id("De-Fusion");
    let mut d = duel(&[POLY, drake, slime, defusion]);
    d.players[0].extra = vec![fusion];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    activate(&mut d, defusion, vec![CardRef::monster(0, 2)]);
    assert_eq!(d.players[0].extra, vec![fusion]);
    let on_field: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert_eq!(on_field.len(), 2);
    assert!(on_field.contains(&drake) && on_field.contains(&slime));
}

#[test]
fn fusion_gate_fuses_by_banishing_materials() {
    let drake = id("Worm Drake");
    let slime = id("Humanoid Slime");
    let fusion = id("Humanoid Worm Drake");
    let gate = id("Fusion Gate");
    let mut d = duel(&[gate, drake, slime]);
    d.players[0].extra = vec![fusion];
    activate(&mut d, gate, vec![]);
    assert_eq!(d.players[0].field_zone.as_ref().map(|f| f.card), Some(gate));
    let src = CardRef::field_zone(0);
    act(&mut d, src, vec![CardRef::extra(0, 0), CardRef::hand(0, 0), CardRef::hand(0, 1)]);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(fusion));
    assert_eq!(d.players[0].banished.len(), 2);
    assert!(d.players[0].graveyard.is_empty());
}

#[test]
fn the_last_warrior_destroys_your_monsters_and_stops_all_summons() {
    let zombyra = id("Zombyra the Dark");
    let maryo = id("Maryokutai");
    let warrior = id("The Last Warrior from Another Planet");
    let mut d = duel(&[POLY, zombyra, maryo, GEMINI]);
    d.players[0].extra = vec![warrior];
    up(&mut d, 0, 1, CELTIC);
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].monster_count(), 1, "Celtic Guardian was destroyed");
    assert!(d.players[0].graveyard.contains(&CELTIC));
    let legal = d.legal_actions();
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(legal.iter().any(|a| matches!(a, Action::SetMonster { .. })), "Setting is still allowed");
    assert!(!d.may_summon(1, GEMINI, true));
}

#[test]
fn spirit_monsters_are_summoned_by_banishing_from_the_gy() {
    let flames = id("Spirit of Flames");
    let dancer = id("Flame Dancer");
    let mut d = duel(&[flames]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "no FIRE monster in the GY");
    d.players[0].graveyard = vec![dancer];
    activate(&mut d, flames, vec![CardRef::grave(0, 0)]);
    let r = CardRef::monster(0, 2);
    assert_eq!(card_at(&d, r), Some(flames));
    assert_eq!(d.players[0].banished, vec![dancer]);
    assert_eq!(d.atk(r), 1700);
    // +300 during your own Battle Phase only.
    d.turn = 3;
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
    assert_eq!(d.atk(r), 2000);
}

#[test]
fn soul_of_purity_and_light_and_the_rock_spirit_in_the_opponents_battle_phase() {
    let soul = id("Soul of Purity and Light");
    let rock = id("The Rock Spirit");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, soul);
    up(&mut d, 0, 1, rock);
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3000);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1700);
    d.turn_player = 1;
    d.phase = Phase::Battle;
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2700);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 2000);
}

#[test]
fn dark_necrofear_takes_the_monster_it_equips_until_the_equip_leaves() {
    let necro = id("Dark Necrofear");
    let mut d = duel(&[necro]);
    d.players[0].graveyard = vec![SKULL, FERAL_IMP, KURIBOH];
    activate(&mut d, necro, vec![CardRef::grave(0, 0), CardRef::grave(0, 1), CardRef::grave(0, 2)]);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(necro));
    assert_eq!(d.players[0].banished.len(), 3);

    // Destroyed by the opponent this turn: in the End Phase it equips.
    let mut d = duel(&[]);
    up(&mut d, 1, 0, BEWD);
    d.players[0].graveyard = vec![necro];
    d.players[0].grave_marks =
        vec![GraveMark { destroyed: true, by_opponent: true, from_monster_zone: true, ..grave_mark(necro, 1) }];
    d.apply(Action::NextPhase).unwrap(); // Main 1 -> End
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::grave(0, 0), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, |d| d.turn == 1 && d.prompt().kind == PromptKind::Idle);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(BEWD), "taken");
    assert_eq!(d.players[0].spell_traps[2].as_ref().map(|s| s.card), Some(necro));
    // Heavy Storm destroys the equip: Blue-Eyes goes back.
    play_until(&mut d, main1_of(2));
    d.players[1].hand.push(HEAVY_STORM);
    let i = d.players[1].hand.len() - 1;
    act(&mut d, CardRef::hand(1, i), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == BEWD));
    assert_eq!(d.players[0].monster_count(), 0);
}

#[test]
fn gilasaurus_lets_the_opponent_revive_a_monster() {
    let gila = id("Gilasaurus");
    let mut d = duel(&[gila]);
    d.players[1].graveyard = vec![BEWD];
    activate(&mut d, gila, vec![]);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(gila));
    assert_eq!(d.prompt().player, 1);
    assert!(d.legal_actions().contains(&Action::Pass), "the opponent can decline");
    let a = d.legal_actions()[0].clone();
    d.apply(a).unwrap();
    assert_eq!(card_at(&d, CardRef::monster(1, 2)), Some(BEWD));
}

#[test]
fn nuvia_destroys_itself_when_normal_summoned_and_shrinks() {
    let nuvia = id("Nuvia the Wicked");
    let mut d = duel(&[nuvia]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&nuvia));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, nuvia);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, ELF);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600);
}

#[test]
fn summoner_of_illusions_summons_a_fusion_until_the_end_phase() {
    let summoner = id("Summoner of Illusions");
    let fusion = id("Humanoid Worm Drake");
    let mut d = duel(&[]);
    d.players[0].extra = vec![fusion];
    place(&mut d, 0, 0, summoner, Position::FaceDownDefense);
    up(&mut d, 0, 1, CELTIC);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1), CardRef::extra(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == fusion));
    d.apply(Action::NextPhase).unwrap(); // End
    assert!(!d.players[0].monsters.iter().flatten().any(|m| m.card == fusion));
    assert!(d.players[0].graveyard.contains(&fusion));
}

// ---------------------------------------------------------------- battle

#[test]
fn magic_cylinder_negates_the_attack_and_burns_its_atk() {
    let cyl = id("Magic Cylinder");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, cyl);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 5000);
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(CELTIC));
}

#[test]
fn torrential_tribute_answers_either_players_summon() {
    let torrential = id("Torrential Tribute");
    // The opponent's.
    let mut d = duel(&[CELTIC]);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, torrential);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 0);
    // Your own.
    let mut d = duel(&[CELTIC]);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 0, torrential);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0);
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Summon(_) }));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].monster_count(), 0);
}

#[test]
fn revival_jam_pays_to_come_back_in_its_next_standby_phase() {
    let jam = id("Revival Jam");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, jam);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    assert_eq!(d.prompt().player, 1);
    assert!(d.legal_actions().contains(&Action::Pass));
    let g = d.players[1].graveyard.iter().position(|&c| c == jam).unwrap();
    act(&mut d, CardRef::grave(1, g), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].lp, 8000 - 1500 - 1000);
    play_until(&mut d, main1_of(4));
    let m = d.players[1].monsters.iter().flatten().find(|m| m.card == jam).expect("revived");
    assert_eq!(m.position, Position::FaceUpDefense);
}

#[test]
fn dreamsprite_and_jam_defender_move_the_attack() {
    let sprite = id("Dreamsprite");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, sprite);
    place(&mut d, 1, 1, ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::monster(1, 0), vec![CardRef::monster(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(sprite));
    assert!(d.players[1].graveyard.contains(&ELF));

    let jam = id("Revival Jam");
    let defender = id("Jam Defender");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, jam);
    face_up_st(&mut d, 1, 0, defender);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::monster(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind != PromptKind::Window { cause: WindowCause::Chain } && !matches!(d.prompt().kind, PromptKind::Window { .. }));
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(CELTIC));
    assert!(d.players[1].graveyard.contains(&jam));
}

#[test]
fn dark_spirit_of_the_silent_makes_another_monster_attack() {
    let spirit = id("Dark Spirit of the Silent");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, FERAL_IMP);
    set_card(&mut d, 1, 0, spirit);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    let opts: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
    assert_eq!(opts, vec![Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::monster(0, 1)] }]);
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::monster(0, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].graveyard.contains(&FERAL_IMP));
    assert_eq!(d.players[1].lp, 7900, "Celtic Guardian's 1400 against 1300");
    assert!(d.players[0].monsters[1].as_ref().unwrap().attacked_this_turn);
}

#[test]
fn destruction_punch_destroys_a_weaker_attacker_after_damage() {
    let punch = id("Destruction Punch");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    set_card(&mut d, 1, 0, punch);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 7400);
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn mask_of_weakness_shrinks_the_attacker() {
    let weak = id("Mask of Weakness");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, ELF);
    set_card(&mut d, 1, 0, weak);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&CELTIC), "700 ATK against 800");
}

#[test]
fn fairy_box_calls_a_coin_on_each_attack() {
    let box_ = id("Fairy Box");
    let mut outcomes = [false; 2];
    for seed in 0..10 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, BEWD);
        up(&mut d, 1, 0, CELTIC);
        face_up_st(&mut d, 1, 0, box_);
        to_battle(&mut d);
        // A forced effect: no choice to use it.
        attack(&mut d, 0, AttackTarget::Monster(0));
        play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::CallCoin { .. }));
        assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::CallCoin { card: box_ } });
        d.apply(Action::CallCoin { heads: true }).unwrap();
        play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
        let right = d.players[0].graveyard.contains(&BEWD);
        if right {
            assert_eq!(d.players[0].lp, 8000 - 1400);
        } else {
            assert!(d.players[1].graveyard.contains(&CELTIC));
            // ATK 0 until the end of the Battle Phase, then back.
            assert_eq!(d.atk(CardRef::monster(0, 0)), 3000);
        }
        outcomes[right as usize] = true;
        assert!(d.players[1].spell_traps[0].is_some(), "Fairy Box stays");
    }
    assert_eq!(outcomes, [true, true]);

    // The right call: the attacker's ATK is 0 for the rest of the Battle Phase.
    for seed in 0..10 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, BEWD);
        place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
        face_up_st(&mut d, 1, 0, box_);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::CallCoin { .. }));
        d.apply(Action::CallCoin { heads: true }).unwrap();
        play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
        if d.players[0].lp == 8000 - 2000 {
            assert_eq!(d.phase, Phase::Battle);
            assert_eq!(d.atk(CardRef::monster(0, 0)), 0);
            d.apply(Action::NextPhase).unwrap();
            assert_eq!(d.atk(CardRef::monster(0, 0)), 3000);
            return;
        }
    }
    panic!("never called right");
}

#[test]
fn maintenance_costs_are_paid_without_a_chain() {
    let box_ = id("Fairy Box");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, box_);
    set_card(&mut d, 1, 0, id("Jar of Greed"));
    play_until(&mut d, |d| d.turn == 3 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let ev = act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    assert!(!ev.iter().any(|e| matches!(e, Event::Activate { .. })), "{ev:?}");
    assert_eq!(d.players[0].lp, 7500);
    assert_ne!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Chain });
}

#[test]
fn zombyra_cant_attack_directly_and_weakens_when_it_wins() {
    let zombyra = id("Zombyra the Dark");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, zombyra);
    to_battle(&mut d);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
    up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
}

#[test]
fn the_dark_door_allows_one_attack_and_bog_spirit_none_from_new_monsters() {
    let door = id("The Dark Door");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    face_up_st(&mut d, 0, 0, door);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));

    let bog = id("Vengeful Bog Spirit");
    let mut d = duel(&[CELTIC]);
    face_up_st(&mut d, 0, 0, bog);
    d.turn = 3;
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    play_until(&mut d, |d| d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn tornado_wall_stops_battle_damage_while_umi_stays() {
    let wall = id("Tornado Wall");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, wall);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "needs Umi");
    d.players[0].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, main1_of(2));
    up(&mut d, 1, 0, BEWD);
    d.players[1].monsters[0].as_mut().unwrap().placed_turn = 0;
    d.apply(Action::NextPhase).unwrap();
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 8000);
    // Umi gone: Tornado Wall goes too.
    d.players[0].field_zone = None;
    d.apply(Action::NextPhase).unwrap();
    assert!(d.players[0].spell_traps[0].is_none());
}

// ----------------------------------------------------------- lasting cards

#[test]
fn mask_of_restrict_stops_tributes() {
    let restrict = id("Mask of Restrict");
    let mut d = duel(&[SKULL]);
    up(&mut d, 0, 0, CELTIC);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    face_up_st(&mut d, 1, 0, restrict);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn jam_breeding_machine_makes_slime_tokens_that_vanish() {
    let machine = id("Jam Breeding Machine");
    let mut d = duel(&[machine, CELTIC, DARK_HOLE]);
    activate(&mut d, machine, vec![]);
    let legal = d.legal_actions();
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(legal.iter().any(|a| matches!(a, Action::SetMonster { .. })));
    play_until(&mut d, main1_of(3));
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(21770261));
    assert_eq!(d.atk(CardRef::monster(0, 2)), 500);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(d.players[0].monster_count(), 0);
    assert!(!d.players[0].graveyard.contains(&21770261), "Tokens leave no card");
}

#[test]
fn infinite_cards_lifts_the_hand_limit() {
    let infinite = id("Infinite Cards");
    let mut d = duel(&[CELTIC; 8]);
    face_up_st(&mut d, 0, 0, infinite);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::EndTurn).unwrap();
    assert!(!matches!(d.prompt().kind, PromptKind::Pick { .. }), "no discard is asked");
    assert_eq!(d.turn, 2);
    assert_eq!(d.players[0].hand.len(), 8);
}

#[test]
fn royal_command_negates_flip_effects() {
    let royal = id("Royal Command");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER, Position::FaceDownDefense);
    up(&mut d, 1, 0, BEWD);
    face_up_st(&mut d, 1, 0, royal);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(BEWD));
}

#[test]
fn the_emperors_holiday_negates_equip_cards() {
    let united = id("United We Stand");
    let holiday = id("The Emperor's Holiday");
    let mut d = duel(&[united]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    activate(&mut d, united, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 1600);
    face_up_st(&mut d, 1, 0, holiday);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn mage_power_counts_your_spells_and_traps() {
    let mage = id("Mage Power");
    let mut d = duel(&[mage]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 1, POT);
    set_card(&mut d, 0, 2, MIRROR_FORCE);
    activate(&mut d, mage, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 1500);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1200 + 1500);
}

#[test]
fn lightning_blade_and_dragonic_attack_on_warriors() {
    let blade = id("Lightning Blade");
    let dragonic = id("Dragonic Attack");
    let jam = id("Revival Jam"); // WATER
    let mut d = duel(&[blade, dragonic]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 1, 0, jam);
    assert!(!d
        .legal_actions()
        .contains(&Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::monster(0, 1)] }));
    activate(&mut d, blade, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1000);
    activate(&mut d, dragonic, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.race_of(CardRef::monster(0, 0)).as_deref(), Some("dragon"));
    // No longer a Warrior: Lightning Blade's equip limit destroys it
    // (EDOPro); Dragonic Attack keeps the monster it made a Dragon.
    assert!(d.players[0].graveyard.contains(&blade));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 500);
}

#[test]
fn scroll_of_bewitchment_changes_the_attribute_announced() {
    let scroll = id("Scroll of Bewitchment");
    let mut d = duel(&[scroll]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, scroll, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.prompt().kind, PromptKind::Declare { card: scroll, index: 0 });
    let options = d.declare_options();
    assert_eq!(options.len(), 6);
    let water = options.iter().find(|(_, l)| l == "WATER").unwrap().0;
    let ev = d.apply(Action::Declare { value: water }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::Declared { .. })));
    assert_eq!(d.attribute_of(CardRef::monster(0, 0)).as_deref(), Some("water"));
}

#[test]
fn mask_of_brutality_costs_lp_each_standby_or_goes() {
    let brutality = id("Mask of Brutality");
    let mut d = duel(&[brutality]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, brutality, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
    assert_eq!(d.def(CardRef::monster(0, 0)), 200);
    play_until(&mut d, |d| d.turn == 3 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::spell_trap(0, 2), vec![]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 7000);
    assert!(d.players[0].spell_traps[2].is_some());
    // Declined (play_until passes): destroyed.
    play_until(&mut d, main1_of(5));
    assert!(d.players[0].spell_traps[2].is_none());
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn mask_of_the_accursed_and_mask_of_dispel_burn_each_standby() {
    let accursed = id("Mask of the Accursed");
    let dispel = id("Mask of Dispel");
    let infinite = id("Infinite Cards");
    let mut d = duel(&[accursed, dispel]);
    up(&mut d, 1, 0, BEWD);
    face_up_st(&mut d, 1, 0, infinite);
    activate(&mut d, accursed, vec![CardRef::monster(1, 0)]);
    activate(&mut d, dispel, vec![CardRef::spell_trap(1, 0)]);
    assert!(!d.may_attack(CardRef::monster(1, 0)));
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[1].lp, 7000);
    // Infinite Cards leaves: Mask of Dispel is destroyed.
    d.players[1].spell_traps[0] = None;
    d.apply(Action::NextPhase).unwrap();
    assert!(!d.players[0].spell_traps.iter().flatten().any(|s| s.card == dispel));
}

#[test]
fn ekibyo_drakmord_destroys_after_two_turns_and_returns() {
    let ekibyo = id("Ekibyo Drakmord");
    let mut d = duel(&[ekibyo]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, ekibyo, vec![CardRef::monster(1, 0)]);
    assert!(!d.may_attack(CardRef::monster(1, 0)));
    play_until(&mut d, main1_of(4));
    assert!(d.players[1].monsters[0].is_some(), "still there in its controller's 2nd turn");
    play_until(&mut d, main1_of(5));
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert!(d.players[0].hand.contains(&ekibyo));
}

#[test]
fn marks_count_timers_down_and_show_spell_counters() {
    let ekibyo = id("Ekibyo Drakmord");
    let swords = id("Swords of Revealing Light");
    let library = id("Royal Magical Library");
    let mut d = duel(&[ekibyo, swords]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, ekibyo, vec![CardRef::monster(1, 0)]);
    activate(&mut d, swords, vec![]);
    let zone = |d: &Duel, c: CardId| {
        CardRef::spell_trap(0, d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == c)).unwrap())
    };
    // Drakmord: its monster's 2 turns, on the monster and on the equip.
    let two = Some(Timer { left: 2, of: 2 });
    assert_eq!(d.marks(CardRef::monster(1, 0)).doom, two);
    assert_eq!(d.marks(zone(&d, ekibyo)).timer, two);
    assert_eq!(d.marks(zone(&d, swords)).timer, Some(Timer { left: 3, of: 3 }));
    // The opponent's turn 2 has passed: one of each counted.
    play_until(&mut d, main1_of(3));
    assert_eq!(d.marks(CardRef::monster(1, 0)).doom, Some(Timer { left: 1, of: 2 }));
    assert_eq!(d.marks(zone(&d, swords)).timer, Some(Timer { left: 2, of: 3 }));
    assert_eq!(d.marks(zone(&d, swords)).spell, None);

    up(&mut d, 1, 1, library);
    assert_eq!(d.marks(CardRef::monster(1, 1)).spell, None, "no badge at 0");
    d.players[1].monsters[1].as_mut().unwrap().spell_counters = 2;
    assert_eq!(d.marks(CardRef::monster(1, 1)).spell, Some((2, Some(3))));
    assert_eq!(d.marks(CardRef::monster(1, 1)).other, None);
}

#[test]
fn destiny_board_spells_final_and_wins() {
    let board = id("Destiny Board");
    let msgs = [31893528, 67287533, 94772232, 30170981];
    let mut d = duel(&msgs);
    // Spirit Messages can't be Set or activated.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetSpellTrap { .. } | Action::Activate { .. })));
    face_up_st(&mut d, 0, 0, board);
    play_until(&mut d, |d| d.is_over());
    assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::DestinyBoard }));
    assert_eq!(d.turn, 8);
}

#[test]
fn destiny_board_and_its_messages_leave_together() {
    let board = id("Destiny Board");
    let mut d = duel(&[31893528, 67287533]);
    face_up_st(&mut d, 0, 0, board);
    play_until(&mut d, main1_of(5));
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 3);
    let msg_zone = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == 31893528)).unwrap();
    d.players[0].spell_traps[msg_zone] = None;
    d.apply(Action::NextPhase).unwrap();
    assert!(d.players[0].spell_traps.iter().all(|s| s.is_none()));
    assert!(d.players[0].graveyard.contains(&board));

    // Destiny Board destroyed: the messages are sent to the GY, not destroyed.
    let mut d = duel(&[31893528]);
    face_up_st(&mut d, 0, 0, board);
    play_until(&mut d, main1_of(3));
    // Spiritualism (player 1) returns Destiny Board to the hand.
    play_until(&mut d, main1_of(4));
    let spiritualism = id("Spiritualism");
    d.players[1].hand.push(spiritualism);
    let i = d.players[1].hand.len() - 1;
    let b = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == board)).unwrap();
    let mut ev = act(&mut d, CardRef::hand(1, i), vec![CardRef::spell_trap(0, b)]);
    ev.extend(play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle));
    assert!(d.players[0].hand.contains(&board));
    assert!(d.players[0].graveyard.contains(&31893528));
    assert!(!ev.iter().any(|e| matches!(e, Event::Destroyed { card: 31893528, .. })), "{ev:?}");
}

#[test]
fn skull_lair_banishes_as_many_monsters_as_the_level() {
    let lair = id("Skull Lair");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, lair);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG, SILVER_FANG];
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "Level 4 needs 4");
    d.players[0].graveyard.push(SILVER_FANG);
    let g: Vec<CardRef> = (0..4).map(|i| CardRef::grave(0, i)).collect();
    let mut targets = vec![CardRef::monster(1, 0)];
    targets.extend(g);
    act(&mut d, CardRef::spell_trap(0, 0), targets);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert_eq!(d.players[0].banished.len(), 4);
    assert!(d.players[0].spell_traps[0].is_some(), "Skull Lair stays");
}

#[test]
fn blind_destruction_destroys_the_rolled_level() {
    let blind = id("Blind Destruction");
    for seed in 0..4 {
        let mut d = duel_seeded(&[], seed);
        face_up_st(&mut d, 0, 0, blind);
        for (z, c) in [KURIBOH, 7089711, SILVER_FANG, CELTIC, SKULL].into_iter().enumerate() {
            up(&mut d, 1, z, c);
        }
        let ev = play_until(&mut d, main1_of(3));
        let roll = ev
            .iter()
            .find_map(|e| match e {
                Event::DiceRolled { result, .. } => Some(*result),
                _ => None,
            })
            .expect("rolled");
        let left = d.players[1].monster_count();
        assert_eq!(left, if roll == 5 { 5 } else { 4 }, "roll {roll}");
    }
}

#[test]
fn graverobbers_retribution_burns_for_banished_monsters() {
    let robber = id("Graverobber's Retribution");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, robber);
    d.players[1].banished = vec![CELTIC, BEWD, POT];
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[1].lp, 7800);
}

#[test]
fn card_of_safe_return_draws_when_a_monster_comes_back() {
    let safe = id("Card of Safe Return");
    let mut d = duel(&[REBORN]);
    face_up_st(&mut d, 0, 0, safe);
    d.players[0].graveyard = vec![CELTIC];
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn cure_mermaid_spirit_of_the_breeze_dancing_fairy_and_darklord_marie_heal() {
    let mermaid = id("Cure Mermaid");
    let breeze = id("Spirit of the Breeze");
    let dancing = id("Dancing Fairy");
    let marie = id("Darklord Marie");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, mermaid);
    up(&mut d, 0, 1, breeze);
    up(&mut d, 0, 2, dancing); // Attack Position: no gain
    d.players[0].graveyard = vec![marie];
    d.players[0].lp = 1000;
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 1000 + 800 + 1000 + 200);
}

#[test]
fn fire_princess_burns_when_you_gain_lp() {
    let princess = id("Fire Princess");
    let hysteric = id("Hysteric Fairy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, princess);
    up(&mut d, 0, 1, hysteric);
    up(&mut d, 0, 2, CELTIC);
    up(&mut d, 0, 3, SILVER_FANG);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 2), CardRef::monster(0, 3)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 9000);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn amazoness_archer_burns_and_the_unfriendly_amazon_needs_a_tribute() {
    let archer = id("Amazoness Archer");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, archer);
    up(&mut d, 0, 1, CELTIC);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].lp, 6800);

    let amazon = id("The Unfriendly Amazon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, amazon);
    up(&mut d, 0, 1, CELTIC);
    play_until(&mut d, |d| d.turn == 3 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1)]);
    play_until(&mut d, main1_of(3));
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(amazon));
    // Nothing left to tribute: it is destroyed.
    play_until(&mut d, main1_of(5));
    assert!(d.players[0].graveyard.contains(&amazon));
}

#[test]
fn lady_panther_crimson_sentry_and_the_forgiving_maiden_bring_back_the_fallen() {
    for (name, check) in [
        ("Lady Panther", 0u8), // top of the Deck
        ("Crimson Sentry", 1), // bottom of the Deck
        ("The Forgiving Maiden", 2), // hand
    ] {
        let saver = id(name);
        let mut d = duel(&[]);
        up(&mut d, 0, 0, CELTIC);
        up(&mut d, 0, 1, saver);
        up(&mut d, 1, 0, BEWD);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
        d.apply(Action::NextPhase).unwrap(); // Main 2
        let g = d.players[0].graveyard.iter().position(|&c| c == CELTIC).unwrap();
        act(&mut d, CardRef::monster(0, 1), vec![CardRef::grave(0, g)]);
        play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
        match check {
            0 => assert_eq!(d.players[0].deck.last(), Some(&CELTIC), "{name}"),
            1 => assert_eq!(d.players[0].deck.first(), Some(&CELTIC), "{name}"),
            _ => assert!(d.players[0].hand.contains(&CELTIC), "{name}"),
        }
        assert!(d.players[0].graveyard.contains(&saver));
    }
}

#[test]
fn return_of_the_doomed_brings_back_a_fallen_monster_at_the_end() {
    let rod = id("Return of the Doomed");
    let mut d = duel(&[rod, GEMINI]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    d.apply(Action::NextPhase).unwrap(); // Main 2
    let g = d.players[0].graveyard.iter().position(|&c| c == CELTIC).unwrap();
    activate(&mut d, rod, vec![CardRef::hand(0, 1), CardRef::grave(0, g)]);
    assert!(!d.players[0].hand.contains(&CELTIC));
    d.apply(Action::NextPhase).unwrap(); // End
    assert!(d.players[0].hand.contains(&CELTIC));
    assert!(d.players[0].graveyard.contains(&GEMINI));
}

#[test]
fn fairy_guardian_returns_a_spell_the_opponent_sent_to_the_gy() {
    let guardian = id("Fairy Guardian");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, guardian);
    d.players[0].graveyard = vec![POT, DARK_HOLE];
    d.players[0].grave_marks = vec![grave_mark(POT, 1), GraveMark { by_opponent: true, ..grave_mark(DARK_HOLE, 1) }];
    let opts: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
    assert_eq!(opts, vec![Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::grave(0, 1)] }]);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].deck.first(), Some(&DARK_HOLE));
}

#[test]
fn bazoo_grows_until_the_end_of_the_opponents_turn() {
    let bazoo = id("Bazoo the Soul-Eater");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, bazoo);
    d.players[0].graveyard = vec![CELTIC, GEMINI, SILVER_FANG];
    act(&mut d, CardRef::monster(0, 0), (0..3).map(|i| CardRef::grave(0, i)).collect());
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2500);
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "once per turn");
    play_until(&mut d, main1_of(2));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2500);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600);
}

#[test]
fn jowgen_destroys_special_summoned_monsters_and_stops_special_summons() {
    let jowgen = id("Jowgen the Spiritualist");
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard = vec![BEWD];
    assert!(has_activation(&d, CardRef::hand(0, 0)));
    up(&mut d, 0, 0, jowgen);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "no Special Summons");
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SKULL);
    d.players[1].monsters[1].as_mut().unwrap().special = true;
    act(&mut d, CardRef::monster(0, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].hand.is_empty(), "discarded at random");
    assert!(d.players[1].graveyard.contains(&SKULL));
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(CELTIC));
}

#[test]
fn kycoo_stops_the_opponent_banishing_from_the_gy() {
    let kycoo = id("Kycoo the Ghost Destroyer");
    let flames = id("Spirit of Flames");
    let mut d = duel(&[flames]);
    d.players[0].graveyard = vec![id("Flame Dancer")];
    assert!(has_activation(&d, CardRef::hand(0, 0)));
    up(&mut d, 1, 0, kycoo);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn aqua_spirit_and_garuda_switch_the_opponents_monsters() {
    let aqua = id("Aqua Spirit");
    let garuda = id("Garuda the Wind Spirit");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, aqua);
    up(&mut d, 0, 1, garuda);
    up(&mut d, 1, 0, BEWD);
    play_until(&mut d, |d| d.turn == 2 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    assert_eq!(d.phase, Phase::Standby);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, main1_of(2));
    let m = d.players[1].monsters[0].as_ref().unwrap();
    assert_eq!(m.position, Position::FaceUpDefense);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }), "locked for the turn");
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::End && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn flip_effects_of_the_set() {
    // Lady Assailant of Flames: banish the top 3, 800 damage.
    let lady = id("Lady Assailant of Flames");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, lady, Position::FaceDownDefense);
    let deck = d.players[0].deck.len();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].deck.len(), deck - 3);
    assert_eq!(d.players[0].banished.len(), 3);
    assert_eq!(d.players[1].lp, 7200);

    // Fire Sorcerer: 2 random cards from the hand.
    let sorcerer = id("Fire Sorcerer");
    let mut d = duel(&[CELTIC, GEMINI, POT]);
    place(&mut d, 0, 0, sorcerer, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].hand.len(), 1);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[1].lp, 7200);

    // Tornado Bird: 2 Spells/Traps back to the hand.
    let bird = id("Tornado Bird");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, bird, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 1, POT);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::spell_trap(1, 0), CardRef::spell_trap(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].hand.len(), 7, "5 + 2");
    assert!(d.players[1].spell_traps.iter().all(|s| s.is_none()));
}

// ---------------------------------------------------------------- spells

#[test]
fn chosen_one_summons_the_monster_one_time_in_three() {
    let chosen = id("Chosen One");
    let mut seen = [false; 2];
    for seed in 0..12 {
        let mut d = duel_seeded(&[chosen, CELTIC, POT, DARK_HOLE], seed);
        activate(&mut d, chosen, vec![CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::hand(0, 3)]);
        assert!(d.players[0].hand.is_empty());
        let summoned = card_at(&d, CardRef::monster(0, 2)) == Some(CELTIC);
        assert_eq!(d.players[0].graveyard.len(), if summoned { 3 } else { 4 });
        seen[summoned as usize] = true;
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn offerings_to_the_doomed_skips_your_next_draw() {
    let offerings = id("Offerings to the Doomed");
    let mut d = duel(&[offerings]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, offerings, vec![CardRef::monster(1, 0)]);
    assert!(d.players[1].graveyard.contains(&BEWD));
    play_until(&mut d, main1_of(3));
    assert!(d.players[0].hand.is_empty(), "no draw on turn 3");
    play_until(&mut d, main1_of(5));
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn spiritualism_returns_a_spell_trap_and_cant_be_negated() {
    let spiritualism = id("Spiritualism");
    let mut d = duel(&[spiritualism]);
    set_card(&mut d, 1, 0, SOLEMN);
    set_card(&mut d, 1, 1, MIRROR_FORCE);
    activate(&mut d, spiritualism, vec![CardRef::spell_trap(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].hand.contains(&MIRROR_FORCE));
    assert!(d.players[1].spell_traps[0].as_ref().is_some_and(|s| s.card == SOLEMN), "Solemn had nothing to negate");
}

#[test]
fn bait_doll_destroys_a_trap_that_cant_activate_and_goes_into_the_deck() {
    let doll = id("Bait Doll");
    let jar = id("Jar of Greed");
    let mut d = duel(&[doll]);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    let deck = d.players[0].deck.len();
    activate(&mut d, doll, vec![CardRef::spell_trap(1, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert_eq!(d.players[0].deck.len(), deck + 1);
    assert!(!d.players[0].graveyard.contains(&doll));
    // A trap that can be activated now resolves (Jar of Greed draws).
    let mut d = duel(&[doll]);
    set_card(&mut d, 1, 0, jar);
    let hand = d.players[1].hand.len();
    activate(&mut d, doll, vec![CardRef::spell_trap(1, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].hand.len(), hand + 1);
    assert!(d.players[1].graveyard.contains(&jar));
}

#[test]
fn bait_doll_lets_the_traps_controller_choose_its_targets() {
    let doll = id("Bait Doll");
    let deal = id("Deal of Phantom");
    let mut d = duel(&[doll]);
    set_card(&mut d, 1, 0, deal);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    up(&mut d, 0, 0, BEWD);
    d.players[1].graveyard = vec![KURIBOH, FERAL_IMP];
    activate(&mut d, doll, vec![CardRef::spell_trap(1, 0)]);
    play_until(&mut d, |d| d.prompt().player == 1 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: CardRef::spell_trap(1, 0) });
    assert!(!d.legal_actions().contains(&Action::Pass), "forced");
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::monster(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.atk(CardRef::monster(1, 1)), 1400);
    assert!(d.players[1].graveyard.contains(&deal));
    assert!(!d.players[0].graveyard.contains(&doll), "into the Deck");
    // A Set Spell is just revealed and stays.
    let mut d = duel(&[doll]);
    set_card(&mut d, 1, 0, POT);
    activate(&mut d, doll, vec![CardRef::spell_trap(1, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].spell_traps[0].as_ref().is_some_and(|s| s.card == POT && !s.position.is_face_up()));
}

#[test]
fn fusion_gate_is_usable_by_either_player() {
    let drake = id("Worm Drake");
    let slime = id("Humanoid Slime");
    let fusion = id("Humanoid Worm Drake");
    let gate = id("Fusion Gate");
    let mut d = duel(&[gate]);
    activate(&mut d, gate, vec![]);
    play_until(&mut d, main1_of(2));
    d.players[1].hand = vec![drake, slime];
    d.players[1].extra = vec![fusion];
    let src = CardRef::field_zone(0);
    act(&mut d, src, vec![CardRef::extra(1, 0), CardRef::hand(1, 0), CardRef::hand(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == fusion));
    assert_eq!(d.players[1].banished.len(), 2);
}

#[test]
fn grave_marks_follow_each_copy() {
    let panther = id("Lady Panther");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, panther);
    up(&mut d, 1, 0, BEWD);
    d.players[0].graveyard = vec![CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].graveyard, vec![CELTIC, CELTIC]);
    d.apply(Action::NextPhase).unwrap(); // Main 2
    let opts: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
    assert_eq!(opts, vec![Action::Activate { source: CardRef::monster(0, 1), targets: vec![CardRef::grave(0, 1)] }]);
    // The older copy leaves: the mark stays with the newer one.
    d.players[0].hand.push(REBORN);
    let i = d.players[0].hand.len() - 1;
    act(&mut d, CardRef::hand(0, i), vec![CardRef::grave(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].graveyard.len(), 2, "Monster Reborn + the newer Celtic");
    let g = d.players[0].graveyard.iter().position(|&c| c == CELTIC).unwrap();
    assert!(d.legal_actions().contains(&Action::Activate { source: CardRef::monster(0, 1), targets: vec![CardRef::grave(0, g)] }));
}

#[test]
fn miracle_dig_returns_three_banished_monsters() {
    let dig = id("Miracle Dig");
    let mut d = duel(&[dig]);
    d.players[0].banished = vec![CELTIC; 4];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    d.players[0].banished.push(GEMINI);
    activate(&mut d, dig, (0..3).map(|i| CardRef::new(0, Location::Banished, i)).collect());
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == CELTIC).count(), 3);
}

#[test]
fn spirit_elimination_makes_gy_banishes_use_the_field() {
    let elim = id("Spirit Elimination");
    let flames = id("Spirit of Flames");
    let dancer = id("Flame Dancer");
    let soul_release = id("Soul Release");
    let mut d = duel(&[elim, flames, soul_release]);
    d.players[0].graveyard = vec![dancer, POT];
    up(&mut d, 0, 0, dancer);
    place(&mut d, 0, 1, dancer, Position::FaceDownDefense);
    up(&mut d, 0, 2, CELTIC);
    activate(&mut d, elim, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    // Spirit of Flames: a face-up FIRE monster on the field, not the GY.
    let opts: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if d.card_at(source) == Some(flames) => Some(targets),
            _ => None,
        })
        .collect();
    assert_eq!(opts, vec![vec![CardRef::monster(0, 0)]]);
    // Soul Release: Spells/Traps in the GY still, monsters only on the field.
    let i = d.players[0].hand.iter().position(|&c| c == soul_release).unwrap();
    let release: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if source == CardRef::hand(0, i) => Some(targets),
            _ => None,
        })
        .collect();
    let all: Vec<CardRef> = release.iter().flatten().copied().collect();
    assert!(all.contains(&CardRef::grave(0, 1)), "Pot of Greed");
    assert!(!all.contains(&CardRef::grave(0, 0)), "not the monster in the GY");
    assert!(all.contains(&CardRef::monster(0, 2)));
    let f = d.players[0].hand.iter().position(|&c| c == flames).unwrap();
    act(&mut d, CardRef::hand(0, f), vec![CardRef::monster(0, 0)]);
    assert!(d.players[0].banished.contains(&dancer));
    assert!(d.players[0].graveyard.contains(&dancer));
    // Next turn it is over: the GY again.
    play_until(&mut d, main1_of(2));
    assert!(!d.spirit_eliminated(0));
}

#[test]
fn cyclon_laser_needs_gradius() {
    let laser = id("Cyclon Laser");
    let mut d = duel(&[laser]);
    up(&mut d, 0, 0, CELTIC);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn cyclon_laser_gives_gradius_300_and_piercing() {
    let laser = id("Cyclon Laser");
    let gradius = id("Gradius");
    let mut d = duel(&[laser]);
    up(&mut d, 0, 0, gradius);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    activate(&mut d, laser, vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.players[1].monsters[0].is_none());
    // 1500 ATK against 1200 DEF: 300 piercing damage.
    assert_eq!(d.players[1].lp, 7700);
}

#[test]
fn jar_of_greed_draws_and_deal_of_phantom_counts_the_gy() {
    let jar = id("Jar of Greed");
    let deal = id("Deal of Phantom");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, jar);
    set_card(&mut d, 0, 1, deal);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![BEWD, GEMINI, POT];
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].hand.len(), 1);
    act(&mut d, CardRef::spell_trap(0, 1), vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600);
    play_until(&mut d, main1_of(2));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn collected_power_moves_every_equip_and_destroys_the_wrong_ones() {
    let collected = id("Collected Power");
    let blade = id("Lightning Blade");
    let united = id("United We Stand");
    let mut d = duel(&[blade, united]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 4, collected);
    activate(&mut d, blade, vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    activate(&mut d, united, vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    act(&mut d, CardRef::spell_trap(0, 4), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&blade), "Lightning Blade only equips Warriors");
    let eq = d.equips_of(CardRef::monster(1, 0));
    assert_eq!(eq.len(), 1);
    assert_eq!(eq[0].0, united);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn riryoku_field_negates_a_spell_targeting_one_monster() {
    let riryoku = id("Riryoku Field");
    let mut d = duel(&[REBORN, POT]);
    set_card(&mut d, 1, 0, riryoku);
    activate(&mut d, POT, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)), "Pot of Greed targets nothing");
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    up(&mut d, 1, 0, BEWD);
    let change = id("Change of Heart");
    d.players[0].hand.push(change);
    activate(&mut d, change, vec![CardRef::monster(1, 0)]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(BEWD));
    assert!(d.players[0].graveyard.contains(&change));
}

#[test]
fn maryokutai_tributes_itself_to_negate_a_spell_in_the_opponents_turn() {
    let maryo = id("Maryokutai");
    let mut d = duel(&[POT]);
    up(&mut d, 1, 0, maryo);
    activate(&mut d, POT, vec![]);
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::monster(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].hand.is_empty());
    assert!(d.players[1].graveyard.contains(&maryo));
}

#[test]
fn kycoo_banishes_after_battle_damage() {
    let kycoo = id("Kycoo the Ghost Destroyer");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, kycoo);
    d.players[1].graveyard = vec![BEWD, CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(1, 0), CardRef::grave(1, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].banished.len(), 2);
}
