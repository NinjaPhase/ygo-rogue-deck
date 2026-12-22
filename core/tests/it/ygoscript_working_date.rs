//! The cards up to the OCG working date (2001-04-19) as YGOScript: G2,
//! TDM, DCE, VB2, DM3, VJ0101, WJ0111 and OLE3. New here:
//! `attack_in_defense(this)` (Total Defense Shogun), the
//! `destroyed_by_it` test (Insect Queen), `destroy_flip_summoned(...)`
//! (Goblin Fan), `at_end_phase(...)` with `from: later;` (Sinister
//! Serpent), `set_stats(...)` (Copycat), `boost(linked, ...)` (Shadow
//! Spell), and `equip_monster` to an opponent's monster (Archfiend of
//! Gilfer).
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


const SHOGUN: CardId = 75372290; // 1550/2500
const INSECT_QUEEN: CardId = 91512835; // 2200/2400 Insect
const INSECT_TOKEN: CardId = 91512836;
const HERCULES_BEETLE: CardId = 52584282; // 1500/2000 Insect
const PETIT_MOTH: CardId = 58192742; // 300/200 Level 1
const GOBLIN_FAN: CardId = 4149689;
const SERPENT: CardId = 8131171;
const GILFER: CardId = 50287060;
const COPYCAT: CardId = 26376390;
const SHADOW_SPELL: CardId = 29267084;
const PET_DRAGON: CardId = 52040216; // 2000/2500
const HARPIE_LADY: CardId = 76812113;
const SCAPEGOAT: CardId = 73915051;
const SHEEP_TOKEN: CardId = 73915052;

fn face_up_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

#[test]
fn total_defense_shogun_attacks_from_defense_position_with_its_atk() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SHOGUN, Position::FaceUpDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].lp, 8000 - 350);
    assert!(d.players[0].monsters[0].as_ref().is_some_and(|m| m.position == Position::FaceUpDefense));
    // Without its effect a Defense Position monster can't attack.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn total_defense_shogun_turns_to_defense_when_normal_summoned() {
    let mut d = third_turn(&[SHOGUN, SILVER_FANG]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    let summon = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if d.players[0].hand[*hand_idx] == SHOGUN))
        .expect("Tribute Summon");
    d.apply(summon).unwrap();
    if let PromptKind::Pick { .. } = d.prompt().kind {
        d.apply(Action::Pick { card: CardRef::monster(0, 0) }).unwrap();
    }
    run(&mut d);
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == SHOGUN).expect("summoned");
    assert_eq!(m.position, Position::FaceUpDefense);
}

#[test]
fn insect_queen_counts_insects_and_makes_a_token_after_a_win() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, INSECT_QUEEN, Position::FaceUpAttack);
    let queen = CardRef::monster(0, 0);
    assert_eq!(d.atk(queen), 2400, "itself");
    place(&mut d, 1, 0, HERCULES_BEETLE, Position::FaceUpAttack);
    assert_eq!(d.atk(queen), 2600, "the opponent's Insect too");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Pick { card: INSECT_QUEEN }), "{:?}", d.prompt());
    assert_eq!(d.legal_actions(), vec![Action::Pick { card: CardRef::monster(0, 1) }], "not itself");
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    to_phase(&mut d, Phase::End);
    let tokens = d.players[0].monsters.iter().flatten().filter(|m| m.card == INSECT_TOKEN).count();
    assert_eq!(tokens, 1);
    // A turn with no win: no Token.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, INSECT_QUEEN, Position::FaceUpAttack);
    to_phase(&mut d, Phase::End);
    assert!(!d.players[0].monsters.iter().flatten().any(|m| m.card == INSECT_TOKEN));
}

#[test]
fn goblin_fan_destroys_a_low_level_monster_as_it_is_flip_summoned() {
    let mut d = third_turn(&[]);
    face_up_trap(&mut d, 1, 0, GOBLIN_FAN);
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceDownDefense);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert!(d.players[0].graveyard.iter().any(|c| c == &PETIT_MOTH));
    // Level 4: it stays.
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
}

#[test]
fn sinister_serpent_returns_and_a_serpent_is_banished_later() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(SERPENT.into());
    // Player 1's turn: nothing; player 0's next turn, its Standby Phase.
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].graveyard.iter().any(|c| c == &SERPENT), "not in the opponent's Standby Phase");
    d.players[0].graveyard.push(SERPENT.into());
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].hand.contains(&SERPENT), "back to the hand");
    assert_eq!(d.players[0].graveyard.iter().filter(|c| *c == &SERPENT).count(), 1, "once per turn");
    // The opponent's next End Phase: the other Serpent is banished.
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].graveyard.iter().filter(|c| *c == &SERPENT).count(), 1, "not yet");
    to_phase(&mut d, Phase::End);
    assert!(!d.players[0].graveyard.iter().any(|c| c == &SERPENT));
    assert!(d.players[0].banished.iter().any(|c| c == &SERPENT));
}

#[test]
fn archfiend_of_gilfer_equips_itself_from_the_gy() {
    // Destroyed by battle, it can equip itself to the other monster.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, GILFER, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let opts = options_at(&d, source);
        let pick = opts.into_iter().find(|o| o.ends_with(&[CardRef::monster(1, 1)])).unwrap_or_default();
        d.apply(Action::Activate { source, targets: pick }).unwrap();
        pass_windows(&mut d);
    }
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == GILFER), "an Equip Card in its user's zone");
    assert_eq!(d.atk(CardRef::monster(1, 1)), 2000);
}

#[test]
fn copycat_takes_the_original_atk_and_def() {
    let mut d = duel(&[COPYCAT]);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    let summon = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { .. }))
        .expect("summon");
    d.apply(summon).unwrap();
    run(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == COPYCAT)).unwrap();
    assert_eq!(d.atk(CardRef::monster(0, z)), 3000);
    assert_eq!(d.def(CardRef::monster(0, z)), 2500);
}

#[test]
fn shadow_spell_weakens_and_locks_its_monster() {
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 0, SHADOW_SPELL);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let source = CardRef::spell_trap(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("Shadow Spell");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1800);
    // Its controller's turn: it can't attack or change position.
    next_turn(&mut d, Phase::Main1);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { zone: 0 })));
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));
}

#[test]
fn harpies_pet_dragon_gains_for_each_harpie_lady() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PET_DRAGON, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    place(&mut d, 0, 1, HARPIE_LADY, Position::FaceUpAttack);
    place(&mut d, 1, 0, HARPIE_LADY, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2600);
    assert_eq!(d.def(CardRef::monster(0, 0)), 3100);
}

#[test]
fn scapegoat_summons_4_sheep_and_no_more_summons() {
    let mut d = duel(&[SCAPEGOAT]);
    activate(&mut d, SCAPEGOAT, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == SHEEP_TOKEN).count(), 4);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}
