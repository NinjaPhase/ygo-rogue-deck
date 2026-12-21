//! The OCG sets from EX-R to Spell of Mask as YGOScript:
//! `core/scripts/series1/ex_r_starter_box/`, `series2/` (the Duel Monsters 4
//! promos, The Valuable Book 3, The Thousand Rule Bible, Premium Pack 4) and
//! `series3/spell_of_mask/`. Beyond Series 2: `summon_tokens`,
//! `tribute_as_own` and `no_battle_phase` (Soul Exchange), `no_tributes()`,
//! `no_summons_except(...)`, `gain_damage(n)`, `no_hand_limit()`,
//! `attribute_becomes(declared())`, `summoned_from_graveyard(...)`,
//! `link(..., destroyed_with = leaves)`, `set_atk(..., until =
//! battle_phase_end)` and a face-up Trap's `when(attack_declared($opp))`.
use duel_core::action::AttackTarget;
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const SILVER_FANG: CardId = 90357090; // 1200/800, EARTH Level 3 Normal
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200, DARK Level 6
const MONSTER_REBORN: CardId = 83764718;
const RED_MEDICINE: CardId = 38199696; // gain 500 LP
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
const UMI: CardId = 22702055;
const KURIBOH: CardId = 40640057;

const SOUL_EXCHANGE: CardId = 68005187;
const MULTIPLY: CardId = 40703222;
const KURIBOH_TOKEN: CardId = 40703223;
const ROCKET_WARRIOR: CardId = 30860696;
const MASK_OF_RESTRICT: CardId = 29549364;
const JAM_BREEDING_MACHINE: CardId = 21770260;
const SLIME_TOKEN: CardId = 21770261;
const FIRE_PRINCESS: CardId = 64752646;
const CARD_OF_SAFE_RETURN: CardId = 57953380;
const INFINITE_CARDS: CardId = 94163677;
const SCROLL_OF_BEWITCHMENT: CardId = 10352095;
const MASK_OF_DISPEL: CardId = 20765952;
const TORNADO_WALL: CardId = 18605135;
const FAIRY_BOX: CardId = 21598948;
const VALKYRION: CardId = 75347539;
const ALPHA: CardId = 99785935;
const BETA: CardId = 39256679;
const GAMMA: CardId = 11549357;
const TORRENTIAL_TRIBUTE: CardId = 53582587;
const CHAIN_DESTRUCTION: CardId = 1248895;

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

/// A Spell or Trap face-up in `p`'s zone `zone`.
fn place_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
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

/// Player 0's Normal Summons of the card in hand: their Tributes.
fn summons(d: &Duel, id: CardId) -> Vec<Vec<usize>> {
    let k = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if hand_idx == k => Some(tributes),
            _ => None,
        })
        .collect()
}

#[test]
fn soul_exchange_makes_the_opponents_monster_the_tribute_and_ends_the_battle_phase() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![SOUL_EXCHANGE, SUMMONED_SKULL].into();
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceDownDefense);
    assert_eq!(summons(&d, SUMMONED_SKULL), vec![vec![0]]);
    activate(&mut d, SOUL_EXCHANGE, vec![CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    // Their face-down monster, as if the player controlled it: it must be
    // the one.
    assert_eq!(summons(&d, SUMMONED_SKULL), vec![vec![2 + 5]]);
    let k = hand_ref(&d, 0, SUMMONED_SKULL).idx;
    d.apply(Action::NormalSummon { hand_idx: k, tributes: vec![2 + 5] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 2), None);
    assert_eq!(d.players[1].graveyard.last().map(|c| c == &SILVER_FANG), Some(true));
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
    // No Battle Phase: Main Phase 1 goes to the End Phase.
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::End);
}

#[test]
fn soul_exchange_cannot_be_activated_past_main_phase_1() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main2);
    d.players[0].hand = vec![SOUL_EXCHANGE].into();
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, SOUL_EXCHANGE)).is_empty());
}

#[test]
fn mask_of_restrict_stops_tribute_summons_and_tribute_costs() {
    let mut d = duel(&[SUMMONED_SKULL, MULTIPLY]);
    place(&mut d, 0, 0, KURIBOH, Position::FaceUpAttack);
    assert!(!summons(&d, SUMMONED_SKULL).is_empty());
    assert!(!options_at(&d, hand_ref(&d, 0, MULTIPLY)).is_empty());
    place_up(&mut d, 1, 0, MASK_OF_RESTRICT);
    assert!(summons(&d, SUMMONED_SKULL).is_empty());
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { tributes, .. } if !tributes.is_empty())));
    assert!(options_at(&d, hand_ref(&d, 0, MULTIPLY)).is_empty());
}

#[test]
fn multiply_fills_the_zones_with_tokens_that_cannot_be_tributed_for_a_summon() {
    let mut d = duel(&[MULTIPLY, SUMMONED_SKULL]);
    place(&mut d, 0, 2, KURIBOH, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, MULTIPLY, vec![]);
    pass_windows(&mut d);
    assert!(d.players[0].graveyard.iter().any(|c| c == &KURIBOH));
    let tokens: Vec<_> = d.players[0].monsters.iter().flatten().filter(|m| m.card == KURIBOH_TOKEN).collect();
    assert_eq!(tokens.len(), 4);
    assert!(tokens.iter().all(|m| m.position == Position::FaceUpDefense));
    // Only Silver Fang can be the Tribute.
    assert_eq!(summons(&d, SUMMONED_SKULL), vec![vec![0]]);
}

#[test]
fn jam_breeding_machine_lets_its_player_set_but_summon_only_slime_tokens() {
    let mut d = duel(&[SILVER_FANG, MONSTER_REBORN]);
    d.players[0].graveyard.push(duel_core::pile::Card::from(SUMMONED_SKULL));
    place_up(&mut d, 0, 0, JAM_BREEDING_MACHINE);
    let actions = d.legal_actions();
    assert!(!actions.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(actions.iter().any(|a| matches!(a, Action::SetMonster { .. })));
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let slimes: Vec<_> = d.players[0].monsters.iter().flatten().filter(|m| m.card == SLIME_TOKEN).collect();
    assert_eq!(slimes.len(), 1);
    assert_eq!(slimes[0].position, Position::FaceUpAttack);
}

#[test]
fn fire_princess_burns_the_opponent_each_time_her_player_gains_lp() {
    let mut d = duel(&[RED_MEDICINE]);
    place(&mut d, 0, 0, FIRE_PRINCESS, Position::FaceUpAttack);
    let (mine, theirs) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, RED_MEDICINE, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, mine + 500);
    assert_eq!(d.players[1].lp, theirs - 500);
}

#[test]
fn card_of_safe_return_draws_when_a_monster_comes_back_from_its_players_gy() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard.push(duel_core::pile::Card::from(SUMMONED_SKULL));
    place_up(&mut d, 0, 0, CARD_OF_SAFE_RETURN);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL));
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn card_of_safe_return_misses_a_revival_from_the_opponents_gy() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[1].graveyard.push(duel_core::pile::Card::from(SUMMONED_SKULL));
    place_up(&mut d, 0, 0, CARD_OF_SAFE_RETURN);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(1, 0)]);
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL));
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn infinite_cards_lifts_every_hand_size_limit() {
    let mut d = duel(&[]);
    assert!(d.hand_limit_of(0).is_some());
    place_up(&mut d, 1, 0, INFINITE_CARDS);
    assert_eq!(d.hand_limit_of(0), None);
    assert_eq!(d.hand_limit_of(1), None);
}

#[test]
fn scroll_of_bewitchment_gives_its_monster_the_declared_attribute() {
    let mut d = duel(&[SCROLL_OF_BEWITCHMENT]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, SCROLL_OF_BEWITCHMENT, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    let (_, options) = d.declare_options().expect("an Attribute to declare");
    let index = options.iter().position(|o| o.eq_ignore_ascii_case("light")).unwrap() as u8;
    d.apply(Action::Declare { index }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.attributes_of(CardRef::monster(0, 0)), vec!["light".to_string()]);
}

#[test]
fn mask_of_dispel_burns_the_spells_controller_and_goes_with_it() {
    let mut d = duel(&[]);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    set_trap(&mut d, 0, 1, MASK_OF_DISPEL);
    let source = CardRef::spell_trap(0, 1);
    let targets = options_at(&d, source).into_iter().next().expect("it can be activated");
    assert_eq!(targets, vec![CardRef::field_zone(1)]);
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    let theirs = d.players[1].lp;
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, theirs);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, theirs - 500);
    // Umi goes: so does Mask of Dispel.
    d.players[0].hand = vec![MYSTICAL_SPACE_TYPHOON].into();
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::field_zone(1)]);
    run(&mut d);
    assert!(d.players[1].field_zone.is_none());
    assert!(d.players[0].spell_traps[1].is_none());
    assert!(d.players[0].graveyard.contains(&MASK_OF_DISPEL));
}

/// Player 0 attacks with the monster in zone `z` at `target`.
fn attack(d: &mut Duel, z: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker: z, target }).unwrap();
    run(d);
}

#[test]
fn tornado_wall_spares_its_player_attacks_while_umi_is_face_up() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    place_up(&mut d, 1, 0, TORNADO_WALL);
    let theirs = d.players[1].lp;
    to_phase(&mut d, Phase::Battle);
    attack(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, theirs);
    // Without Umi it is destroyed as soon as rules are checked.
    d.players[1].field_zone = None;
    to_phase(&mut d, Phase::Main2);
    assert!(d.players[1].spell_traps[0].is_none());
}

/// Player 0's Summoned Skull attacks directly into player 1's face-up
/// Fairy Box, Heads called; the coin and player 1's LP after the battle.
fn into_fairy_box(seed: u64) -> (bool, i32) {
    let mut d = seeded(&[], seed);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place_up(&mut d, 1, 0, FAIRY_BOX);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let mut ev = pass_windows(&mut d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(&mut d));
    }
    let heads = ev
        .iter()
        .find_map(|e| match e {
            Event::CoinToss { player: 1, results } => results.first().copied(),
            _ => None,
        })
        .expect("Fairy Box tossed the coin");
    (heads, d.players[1].lp)
}

#[test]
fn fairy_box_called_right_leaves_the_attacker_no_atk() {
    let outcomes: Vec<_> = (0..16).map(into_fairy_box).collect();
    assert!(outcomes.iter().any(|o| o.0) && outcomes.iter().any(|o| !o.0), "both sides came up: {outcomes:?}");
    for (heads, lp) in outcomes {
        assert_eq!(lp, if heads { 8000 } else { 8000 - 2500 });
    }
}

#[test]
fn fairy_box_set_is_activated_at_the_attack_with_its_coin() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    set_trap(&mut d, 1, 0, FAIRY_BOX);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let source = CardRef::spell_trap(1, 0);
    let PromptKind::Window { .. } = d.prompt().kind else { panic!("a window: {:?}", d.prompt()) };
    let targets = options_at(&d, source).into_iter().next().expect("Fairy Box answers the attack");
    let mut ev = d.apply(Action::Activate { source, targets }).unwrap();
    ev.extend(pass_windows(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::CoinToss { player: 1, .. })));
    assert!(d.players[1].spell_traps[0].as_ref().is_some_and(|f| f.position.is_face_up()));
}

#[test]
fn rocket_warrior_is_not_destroyed_in_its_battle_phase_and_spares_its_player() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, ROCKET_WARRIOR, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let mine = d.players[0].lp;
    to_phase(&mut d, Phase::Battle);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monster(&d, 0, 0), Some(ROCKET_WARRIOR));
    assert_eq!(d.players[0].lp, mine);
    // The Skull lost 500 ATK till the end of the turn.
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2000);
}

// Monsters summoned at the same time are one summon.

#[test]
fn card_of_safe_return_draws_once_for_monsters_revived_together() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, VALKYRION, Position::FaceUpAttack);
    for id in [ALPHA, BETA, GAMMA] {
        d.players[0].graveyard.push(duel_core::pile::Card::from(id));
    }
    place_up(&mut d, 0, 0, CARD_OF_SAFE_RETURN);
    let source = CardRef::monster(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("Valkyrion's effect");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    for id in [ALPHA, BETA, GAMMA] {
        assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == id));
    }
    assert_eq!(d.players[0].hand.len(), 1, "one draw for one summon");
}

/// Player 0 activates Multiply with player 1's `trap` Set: the summon
/// windows player 1 gets, and the choices `trap` has in the first.
fn multiply_against(trap: CardId) -> (usize, usize) {
    let mut d = duel(&[MULTIPLY]);
    place(&mut d, 0, 2, KURIBOH, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, trap);
    activate(&mut d, MULTIPLY, vec![]);
    let (mut windows, mut choices) = (0, None);
    loop {
        match d.prompt().kind {
            PromptKind::Window { cause: WindowCause::Summon(_) } if d.prompt().player == 1 => {
                windows += 1;
                choices.get_or_insert(options_at(&d, CardRef::spell_trap(1, 0)).len());
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == KURIBOH_TOKEN).count(), 5);
    (windows, choices.unwrap_or(0))
}

#[test]
fn tokens_summoned_together_open_one_window() {
    let (windows, choices) = multiply_against(TORRENTIAL_TRIBUTE);
    assert_eq!(windows, 1);
    assert_eq!(choices, 1, "Torrential Tribute answers it once");
}

#[test]
fn chain_destruction_targets_any_one_of_the_monsters_summoned_together() {
    let (windows, choices) = multiply_against(CHAIN_DESTRUCTION);
    assert_eq!(windows, 1);
    assert_eq!(choices, 5, "any of the 5 Tokens");
}
