//! Labyrinth of Nightmare (OCG, 2001-07-21) and the promos up to it: V
//! Jump July 2001 (Cyber Harpie Lady), Structure Deck: Yugi (Swift Gaia the
//! Fierce Knight, Obnoxious Celtic Guard), Expert 1 First Volume (The Mask
//! of Remnants). New here: name aliases ("always treated as"),
//! `summon_without_tributes_alone()`, `no_special_summons()`,
//! `no_summons()`, `no_grave_banish(...)`, `boost(..., until =
//! end_of_opponents_turn | face_up)`, `equip_monster(..., control = true)`,
//! `destroyed_by_opponent(...)`, `destroys_by_battle(this)`,
//! `fusion_material` and `fusion_materials(...)`, `collect_equips(...)`,
//! `change_attacker(...)`, `declare(level, max = n)`, `limit:
//! once_per_chain;`, `keep(...)`, `destroy_at_damage_step_end(...)`,
//! `leave_together(...)`, `place_face_up(...)`, `win(...)` on the field,
//! `cannot_be_negated: true;`, `one_attacker()`,
//! `controller_turns_equipped(...)`, `fusion_summon(banish = true)` and
//! `either_player: true;`.
#![allow(dead_code)]
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const SILVER_FANG: CardId = 90357090; // 1200/800
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const BLUE_EYES: CardId = 89631139; // 3000/2500 Dragon
const KURIBOH: CardId = 40640057; // 300/200


fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
fn duel(hand: &[CardId]) -> Duel {
    seeded(hand, DuelConfig::default().seed)
}

fn seeded(hand: &[CardId], seed: u64) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig { seed, ..DuelConfig::default() }).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Activate the card in hand with its first choice ending in `targets`.
fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    let opts = options_at(d, source);
    let targets = opts.into_iter().find(|o| o.ends_with(&targets)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card, a question is
/// answered yes. The events.
fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            _ => return ev,
        }
    }
}

/// Pass windows and use every trigger with its first choice.
fn run(d: &mut Duel) {
    pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        pass_windows(d);
    }
}

fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// On to the next turn's phase `to`, using every trigger on the way.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// Player 0's turn 3, Main Phase 1 (so they can attack).
fn third_turn(hand: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d
}



const HARPIE_LADY: CardId = 76812113;
const CYBER_HARPIE: CardId = 80316585;
const SWIFT_GAIA: CardId = 16589042; // 2300/2100 Level 7
const CELTIC_GUARD: CardId = 52077741; // 1400/1200
const MYSTICAL_ELF: CardId = 15025844; // 800/2000 LIGHT
const FERAL_IMP: CardId = 41392891; // 1300/1400 Fiend
const RYU_RAN: CardId = 2964201; // FIRE
const POLYMERIZATION: CardId = 24094653;
const MAGIC_JAMMER: CardId = 77414722;
const AXE_OF_DESPAIR: CardId = 40619825;
const GRADIUS: CardId = 10992251;
const JOWGEN: CardId = 41855169;
const KYCOO: CardId = 88240808;
const BAZOO: CardId = 40133511; // 1600/900
const NECROFEAR: CardId = 31829185; // 2200/2800
const SPIRIT_OF_FLAMES: CardId = 13522325; // 1700/1000
const DREAMSPRITE: CardId = 8687195;
const ZOMBYRA: CardId = 88472456; // 2100/500
const MARYOKUTAI: CardId = 71466592;
const SUPPLY: CardId = 44072894;
const LAST_WARRIOR: CardId = 86099788;
const COLLECTED_POWER: CardId = 7565547;
const DARK_SPIRIT: CardId = 93599951;
const SKULL_LAIR: CardId = 6733059;
const DESTINY_BOARD: CardId = 94212438;
const MESSAGE_I: CardId = 31893528;
const MESSAGE_N: CardId = 67287533;
const MESSAGE_A: CardId = 94772232;
const MESSAGE_L: CardId = 30170981;
const DARK_DOOR: CardId = 30606547;
const SPIRITUALISM: CardId = 15866454;
const CYCLON_LASER: CardId = 5494820;
const DE_FUSION: CardId = 95286165;
const FUSION_GATE: CardId = 33550694;
const EKIBYO: CardId = 69954399;
const VENGEFUL_BOG: CardId = 95220856;
const GILASAURUS: CardId = 45894482;
const SPIRIT_ELIMINATION: CardId = 69832741;
const BAIT_DOLL: CardId = 7165085;
const REINFORCEMENTS: CardId = 17814387;
const TRAP_HOLE: CardId = 4206964;
const MST: CardId = 5318639;

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn attack(d: &Duel, p: PlayerId, z: usize) -> i32 {
    d.atk(CardRef::monster(p, z))
}

/// Pass windows until `source` can be activated with targets `pick`
/// takes, then activate it. Whether it was.
fn respond(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) -> bool {
    for _ in 0..20 {
        if let Some(targets) = options_at(d, source).into_iter().find(|t| pick(t)) {
            d.apply(Action::Activate { source, targets }).unwrap();
            return true;
        }
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => return false,
        }
    }
    false
}

#[test]
fn cyber_harpie_lady_is_harpie_lady() {
    let db = db();
    assert_eq!(db.alt_art(CYBER_HARPIE), HARPIE_LADY);
    // It shares Harpie Lady's copy limit, and keeps its own card.
    assert_eq!(db.name_key(CYBER_HARPIE), db.name_key(HARPIE_LADY));
    assert_eq!(db.get(CYBER_HARPIE).unwrap().name, "Cyber Harpie Lady");
}

#[test]
fn swift_gaia_is_normal_summoned_without_tributes_only_alone() {
    let d = duel(&[SWIFT_GAIA]);
    let acts = d.legal_actions();
    assert!(acts.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    assert!(!acts.contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }), "not Set this way");
    let d = duel(&[SWIFT_GAIA, SILVER_FANG]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, tributes } if tributes.is_empty())));
}

#[test]
fn obnoxious_celtic_guard_survives_1900_or_more_atk() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC_GUARD, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(CELTIC_GUARD));
    assert_eq!(d.players[1].lp, 8000 - 1100, "the damage still");
}

#[test]
fn jowgen_destroys_special_summoned_monsters_and_stops_special_summons() {
    let mut d = duel(&[SILVER_FANG, SPIRIT_OF_FLAMES]);
    d.players[0].graveyard = vec![RYU_RAN].into();
    place(&mut d, 0, 0, JOWGEN, Position::FaceUpAttack);
    let mut f = FieldCard::new(SUMMONED_SKULL, Position::FaceDownDefense, 0);
    f.special = true;
    d.players[1].monsters[0] = Some(f);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, SPIRIT_OF_FLAMES)).is_empty(), "no Special Summon while Jowgen is face-up");
    let source = CardRef::monster(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("Jowgen's effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None, "the Set Special Summoned monster is destroyed");
    assert_eq!(monster(&d, 1, 1), Some(SILVER_FANG));
    assert_eq!(d.players[0].hand.len(), 1, "1 random card discarded");
}

#[test]
fn kycoo_stops_the_opponent_banishing_from_a_graveyard() {
    let mut d = duel(&[SPIRIT_OF_FLAMES]);
    d.players[0].graveyard = vec![RYU_RAN].into();
    assert!(!options_at(&d, hand_ref(&d, 0, SPIRIT_OF_FLAMES)).is_empty(), "Spirit of Flames by banishing a FIRE monster");
    place(&mut d, 1, 0, KYCOO, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, SPIRIT_OF_FLAMES)).is_empty(), "not under Kycoo");
}

#[test]
fn spirit_of_flames_gains_300_in_its_battle_phase_only() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SPIRIT_OF_FLAMES, Position::FaceUpAttack);
    assert_eq!(attack(&d, 0, 0), 1700);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack(&d, 0, 0), 2000);
}

#[test]
fn bazoo_keeps_its_atk_until_the_end_of_the_opponents_turn() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG, SILVER_FANG].into();
    place(&mut d, 0, 0, BAZOO, Position::FaceUpAttack);
    let source = CardRef::monster(0, 0);
    // Up to 3, picked as it activates: 2 of them.
    let t = options_at(&d, source).into_iter().find(|t| t.len() == 2).expect("Bazoo's effect, banishing 2");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(attack(&d, 0, 0), 2200);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(attack(&d, 0, 0), 2200, "through the opponent's turn");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(attack(&d, 0, 0), 1600);
}

#[test]
fn dark_necrofear_takes_the_monster_that_destroyed_it() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, NECROFEAR, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(d.players[0].graveyard.contains(&NECROFEAR));
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == BLUE_EYES), "Blue-Eyes is player 0's while Necrofear equips it");
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == NECROFEAR));
}

#[test]
fn zombyra_cant_attack_directly_and_loses_200_for_each_kill() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, ZOMBYRA, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(attack(&d, 0, 0), 1900);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(attack(&d, 0, 0), 1900, "for good");
}

#[test]
fn de_fusion_brings_back_the_materials_and_supply_finds_them() {
    let mut d = duel(&[POLYMERIZATION, ZOMBYRA, MARYOKUTAI, DE_FUSION]);
    d.players[0].extra = vec![LAST_WARRIOR].into();
    activate(&mut d, POLYMERIZATION, vec![]);
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == LAST_WARRIOR));
    assert!(options_at(&d, hand_ref(&d, 0, DE_FUSION)).iter().any(|t| !t.is_empty()));
    activate(&mut d, DE_FUSION, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].extra.len(), 1, "back in the Extra Deck");
    let back: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert!(back.contains(&ZOMBYRA) && back.contains(&MARYOKUTAI), "{back:?}");
}

#[test]
fn supply_returns_fusion_materials_only() {
    let mut d = duel(&[POLYMERIZATION, ZOMBYRA, MARYOKUTAI]);
    d.players[0].extra = vec![LAST_WARRIOR].into();
    activate(&mut d, POLYMERIZATION, vec![]);
    run(&mut d);
    d.players[0].graveyard.push(SILVER_FANG.into());
    place(&mut d, 0, 4, SUPPLY, Position::FaceDownDefense);
    // The Last Warrior stops Flip Summons: an attack flips it.
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(4) }).unwrap();
    run(&mut d);
    let hand: Vec<CardId> = d.players[0].hand.iter().copied().collect();
    assert!(hand.contains(&ZOMBYRA) && hand.contains(&MARYOKUTAI), "{hand:?}");
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
}

#[test]
fn the_dark_door_lets_one_monster_attack() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    up(&mut d, 1, 0, DARK_DOOR);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn skull_lair_banishes_as_many_as_the_level_it_destroys() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SILVER_FANG; 5].into();
    up(&mut d, 0, 0, SKULL_LAIR);
    place(&mut d, 1, 0, MARYOKUTAI, Position::FaceUpAttack); // Level 3
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack); // Level 6
    let source = CardRef::spell_trap(0, 0);
    // 3 for Level 3 only: 5 in the GY is too few for Level 6.
    let opts = options_at(&d, source);
    assert!(!opts.is_empty() && opts.iter().all(|t| t.len() == 3), "{opts:?}");
    d.apply(Action::Activate { source, targets: opts[0].clone() }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 3);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 1, 1), Some(SUMMONED_SKULL));
}

#[test]
fn collected_power_gathers_the_equips() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let mut axe = FieldCard::new(AXE_OF_DESPAIR, Position::FaceUpAttack, 0);
    axe.equipped_to = d.tracked(CardRef::monster(1, 0));
    axe.script_equip = [1000, 0];
    d.players[1].spell_traps[0] = Some(axe);
    set_trap(&mut d, 0, 0, COLLECTED_POWER);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().find(|t| t.contains(&CardRef::monster(0, 0))).expect("targets Silver Fang");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert_eq!(attack(&d, 0, 0), 2200);
    assert_eq!(attack(&d, 1, 0), 2500);
}

#[test]
fn dark_spirit_of_the_silent_changes_the_attacker() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpDefense);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    set_trap(&mut d, 1, 0, DARK_SPIRIT);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |t| t.contains(&CardRef::monster(0, 1))));
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(MYSTICAL_ELF), "Silver Fang (1200) attacked instead");
    assert_eq!(d.players[0].monsters[1].as_ref().map(|m| m.position), Some(Position::FaceUpAttack));
    assert_eq!(d.players[0].lp, 8000 - 800, "against 2000 DEF");
}

#[test]
fn destiny_board_places_the_next_message_and_wins() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    up(&mut d, 0, 0, DESTINY_BOARD);
    up(&mut d, 0, 1, MESSAGE_I);
    up(&mut d, 0, 2, MESSAGE_N);
    up(&mut d, 0, 3, MESSAGE_A);
    d.players[0].deck.push(MESSAGE_L.into());
    let d0 = d.clone();
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == MESSAGE_L));
    assert!(d.is_over(), "all 4 Messages with the Board: a win");
    // A Message leaving takes the rest with it.
    let mut d = d0;
    // The rules see the group once something happens with it on the field.
    d.apply(Action::NextPhase).unwrap();
    d.players[1].hand = vec![MST].into();
    let source = hand_ref(&d, 1, MST);
    let t = options_at(&d, source).into_iter().find(|t| t.ends_with(&[CardRef::spell_trap(0, 2)])).expect("MST on Spirit Message N");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().all(Option::is_none), "all sent to the GY");
    assert!(d.players[0].graveyard.contains(&DESTINY_BOARD));
}

#[test]
fn spirit_messages_cant_be_set() {
    let d = duel(&[MESSAGE_I]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetSpellTrap { .. } | Action::Activate { .. })));
}

#[test]
fn spiritualism_cant_be_negated() {
    let mut d = duel(&[SPIRITUALISM]);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![SILVER_FANG].into();
    set_trap(&mut d, 1, 1, SKULL_LAIR);
    activate(&mut d, SPIRITUALISM, vec![CardRef::spell_trap(1, 1)]);
    // Magic Jammer may answer it, and negates nothing.
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    run(&mut d);
    assert!(d.players[1].graveyard.contains(&MAGIC_JAMMER));
    assert!(d.players[1].hand.contains(&SKULL_LAIR));
}

#[test]
fn cyclon_laser_equips_only_gradius() {
    let mut d = duel(&[CYCLON_LASER]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, CYCLON_LASER)).is_empty());
    place(&mut d, 0, 1, GRADIUS, Position::FaceUpAttack);
    activate(&mut d, CYCLON_LASER, vec![CardRef::monster(0, 1)]);
    run(&mut d);
    assert_eq!(attack(&d, 0, 1), 1500);
}

#[test]
fn fusion_gate_lets_the_turn_player_banish_materials() {
    let mut d = duel(&[ZOMBYRA, MARYOKUTAI]);
    d.players[0].extra = vec![LAST_WARRIOR].into();
    d.players[1].field_zone = Some(FieldCard::new(FUSION_GATE, Position::FaceUpAttack, 0));
    let source = CardRef::field_zone(1);
    let t = options_at(&d, source).into_iter().next().expect("the opponent's Fusion Gate is the turn player's");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == LAST_WARRIOR));
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn ekibyo_drakmord_destroys_after_two_of_its_controllers_turns() {
    let mut d = duel(&[EKIBYO]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, EKIBYO, vec![CardRef::monster(1, 0)]);
    run(&mut d);
    // Its controller's End Phases: turns 2 and 4.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 1, 0), Some(SUMMONED_SKULL), "after the 1st");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 1, 0), Some(SUMMONED_SKULL));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 1, 0), None, "destroyed at the end of the 2nd");
    assert!(d.players[0].hand.contains(&EKIBYO));
}

#[test]
fn vengeful_bog_spirit_stops_attacks_the_turn_of_summoning() {
    let mut d = third_turn(&[SILVER_FANG]);
    up(&mut d, 1, 0, VENGEFUL_BOG);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn gilasaurus_lets_the_opponent_revive() {
    let mut d = duel(&[GILASAURUS]);
    d.players[1].graveyard = vec![SUMMONED_SKULL].into();
    let t = options_at(&d, hand_ref(&d, 0, GILASAURUS)).into_iter().next().expect("its summon");
    d.apply(Action::Activate { source: hand_ref(&d, 0, GILASAURUS), targets: t }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GILASAURUS));
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL));
}

#[test]
fn spirit_elimination_banishes_from_the_field_instead() {
    let mut d = duel(&[SPIRIT_ELIMINATION, SPIRIT_OF_FLAMES]);
    place(&mut d, 0, 0, RYU_RAN, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, SPIRIT_OF_FLAMES)).is_empty(), "no FIRE monster in the GY");
    activate(&mut d, SPIRIT_ELIMINATION, vec![]);
    run(&mut d);
    let source = hand_ref(&d, 0, SPIRIT_OF_FLAMES);
    let t = options_at(&d, source).into_iter().next().expect("a FIRE monster on the field will do");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(d.players[0].banished.contains(&RYU_RAN));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SPIRIT_OF_FLAMES));
}

#[test]
fn bait_doll_forces_a_trap_and_destroys_a_mistimed_one() {
    let mut d = duel(&[BAIT_DOLL]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, REINFORCEMENTS);
    activate(&mut d, BAIT_DOLL, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }) && d.prompt().player == 1, "{:?}", d.prompt());
    assert!(!d.legal_actions().contains(&Action::Pass), "forced");
    run(&mut d);
    assert_eq!(attack(&d, 1, 0), 3000);
    assert!(d.players[0].deck.contains(&BAIT_DOLL), "shuffled into the Deck");
    assert!(!d.players[0].graveyard.contains(&BAIT_DOLL));

    let mut d = duel(&[BAIT_DOLL]);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    set_trap(&mut d, 1, 1, MST);
    activate(&mut d, BAIT_DOLL, vec![CardRef::spell_trap(1, 0)]);
    run(&mut d);
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE), "its timing is wrong");
}

#[test]
fn bait_doll_leaves_a_spell_set() {
    let mut d = duel(&[BAIT_DOLL]);
    set_trap(&mut d, 1, 1, MST);
    activate(&mut d, BAIT_DOLL, vec![CardRef::spell_trap(1, 1)]);
    run(&mut d);
    assert_eq!(d.players[1].spell_traps[1].as_ref().map(|f| (f.card, f.position)), Some((MST, Position::FaceDownDefense)));
}

const POT_OF_GREED: CardId = 55144522;
const GILFER: CardId = 50287060;
const LESSER_FIEND: CardId = 16475472;
const MANGA_RYU_RAN: CardId = 38369349;
const TOON_WORLD: CardId = 15259703;

#[test]
fn an_archetype_is_in_the_name_or_always_treated_as() {
    let db = db();
    assert!(db.is_archetype(GILFER, "Archfiend"), "by its name");
    assert!(db.is_archetype(LESSER_FIEND, "Archfiend"), "always treated as one");
    assert!(db.is_archetype(AXE_OF_DESPAIR, "Archfiend"));
    assert!(db.is_archetype(MANGA_RYU_RAN, "Toon") && db.is_archetype(TOON_WORLD, "Toon"));
    assert!(db.is_archetype(CYBER_HARPIE, "Harpie Lady"));
    assert!(!db.is_archetype(FERAL_IMP, "Archfiend"));
    assert!(!db.is_archetype(LESSER_FIEND, "Toon"));
}

#[test]
fn archetype_filters_cards() {
    // Pot of Greed, made to need an "Archfiend" card in the hand.
    let src = "card pot_of_greed { effect { label: \"x\"; condition: [ count(archetype(\"Archfiend\"), $user.hand) > 0 ]; resolve: [ draw($user, 2) ]; } }";
    let mut db = db();
    let (dat, idx) = duel_core::script::compile_sources(&[("t.ygo".into(), src.into())], &duel_core::script::Idents::from_db(&db)).unwrap();
    db.load_scripts(dat, idx).unwrap();
    let with = |hand: Vec<CardId>| {
        let deck = vec![SILVER_FANG; 40];
        let (mut d, _) = Duel::new(db.clone(), [deck.clone(), deck], DuelConfig::default()).unwrap();
        d.players[0].hand = hand.into();
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        !options_at(&d, hand_ref(&d, 0, POT_OF_GREED)).is_empty()
    };
    assert!(!with(vec![POT_OF_GREED, FERAL_IMP]));
    assert!(with(vec![POT_OF_GREED, LESSER_FIEND]), "always treated as an \"Archfiend\" card");
    assert!(with(vec![POT_OF_GREED, GILFER]), "\"Archfiend\" in its name");
}
