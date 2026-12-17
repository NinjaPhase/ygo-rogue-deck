//! Effects of the cards in Joey Wheeler's booster
//! (`assets/data/cards/packs/JOEY-WHEELER.json`) that no other test file
//! covers, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139; // LIGHT Dragon, 3000/2500
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend, 2500/1200
const KURIBOH: CardId = 40640057; // 300/200
const MST: CardId = 5318639;
const RED_EYES: CardId = 74677422; // DARK Dragon, 2400/2000
const BABY_DRAGON: CardId = 88819587; // WIND Dragon, 1200/700

// The booster cards.
const ROULETTE_SPIDER: CardId = 36708764;
const MAXIMUM_SIX: CardId = 30707994; // 1900/1600
const NUZZLER: CardId = 99597615;
const PANTHER: CardId = 42035044; // 2000/1600
const ALLIGATORS_SWORD_DRAGON: CardId = 3366982; // 1700/1500
const SHIELD_AND_SWORD: CardId = 52097679;
const DANGEROUS_MACHINE: CardId = 76895648;
const KUNAI: CardId = 37390589;
const DRAGON_MASTER_KNIGHT: CardId = 62873545; // 5000/5000

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, each player's dice
/// landing on `dice[p]` (if any) all but always.
fn duel_rolling(hand: &[CardId], dice: [Option<u8>; 2]) -> Duel {
    let luck = dice.map(|n| Luck { coin: None, die: n.map(|n| (n, 1_000_000)) });
    let cfg = DuelConfig { luck, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

/// Player 0 attacks with zone `from` into `target`; player 1 answers with
/// the Roulette Spider Set in their first Spell & Trap Zone.
fn spider_answers(d: &mut Duel, from: usize, target: AttackTarget) -> Vec<Event> {
    set_card(d, 1, 0, ROULETTE_SPIDER);
    to_battle(d);
    attack(d, from, target);
    play_until(d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    let mut ev = act(d, ST1(0), vec![]);
    ev.extend(resolve(d));
    ev
}

// ------------------------------------------------------------------ Roulette Spider

#[test]
fn roulette_spider_4_makes_the_attacker_fight_its_own_side() {
    let mut d = duel_rolling(&[], [None, Some(4)]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 1, 0, KURIBOH);
    let ev = spider_answers(&mut d, 0, AttackTarget::Monster(0));
    assert!(ev.iter().any(|e| matches!(e, Event::DiceRolled { player: 1, result: 4 })));
    assert_eq!(monsters(&d, 0), vec![BEWD], "Celtic Guardian ran into Blue-Eyes");
    assert_eq!(d.players[0].lp, 8000 - 1600);
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(monsters(&d, 1), vec![KURIBOH], "the attack on Kuriboh is over");
}

#[test]
fn roulette_spider_4_with_no_other_monster_does_nothing() {
    let mut d = duel_rolling(&[], [None, Some(4)]);
    up(&mut d, 0, 0, CELTIC);
    spider_answers(&mut d, 0, AttackTarget::Direct);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(d.players[1].lp, 8000 - 1400, "the direct attack goes on");
}

#[test]
fn roulette_spider_5_negates_and_burns_by_the_attackers_atk() {
    let mut d = duel_rolling(&[], [None, Some(5)]);
    up(&mut d, 0, 0, CELTIC);
    spider_answers(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(d.players[0].lp, 8000 - 1400);
}

#[test]
fn roulette_spider_6_destroys_the_attacker() {
    let mut d = duel_rolling(&[], [None, Some(6)]);
    up(&mut d, 0, 0, CELTIC);
    spider_answers(&mut d, 0, AttackTarget::Direct);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].lp, 8000);
}

// ------------------------------------------------------------------ monsters

#[test]
fn maximum_six_tribute_summoned_gains_200_per_pip() {
    let mut d = duel_rolling(&[MAXIMUM_SIX], [Some(6), None]);
    up(&mut d, 0, 0, KURIBOH);
    summon(&mut d, MAXIMUM_SIX, vec![0]);
    resolve(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == MAXIMUM_SIX)).unwrap();
    assert_eq!(d.atk(M0(z)), 1900 + 1200);
}

#[test]
fn panther_warrior_tributes_another_monster_to_attack() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, PANTHER);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0), "nothing to Tribute");

    let mut d = duel(&[]);
    up(&mut d, 0, 0, PANTHER);
    up(&mut d, 0, 1, KURIBOH);
    to_battle(&mut d);
    assert!(can_attack(&d, 0));
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    if matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. }) {
        let offered = d.legal_actions();
        assert!(
            !offered.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&M0(0)))),
            "Panther Warrior can't Tribute itself"
        );
        pick(&mut d, vec![M0(1)]);
    }
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![PANTHER]);
    assert!(d.players[0].graveyard.contains(&KURIBOH));
    assert_eq!(d.players[1].lp, 8000 - 2000);
}

#[test]
fn alligators_sword_dragon_attacks_directly_past_earth_water_and_fire() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ALLIGATORS_SWORD_DRAGON);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));

    let mut d = duel(&[]);
    up(&mut d, 0, 0, ALLIGATORS_SWORD_DRAGON);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SUMMONED_SKULL);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }), "a DARK monster stops it");
}

#[test]
fn dragon_master_knight_gains_500_per_other_dragon() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, DRAGON_MASTER_KNIGHT);
    assert_eq!(d.atk(M0(0)), 5000);
    up(&mut d, 0, 1, RED_EYES);
    up(&mut d, 0, 2, BABY_DRAGON);
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(M0(0)), 6000, "only the Dragons you control");
}

// ------------------------------------------------------------------ spells and traps

#[test]
fn malevolent_nuzzler_gives_700_and_returns_to_the_top_of_the_deck_for_500() {
    let mut d = duel(&[NUZZLER, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, NUZZLER, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2100);
    let nuzzler = CardRef::spell_trap(0, d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == NUZZLER)).unwrap());
    activate(&mut d, MST, vec![nuzzler]);
    settle(&mut d);
    // Its optional effect: pay 500 to put it back on top.
    let take = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("Nuzzler offers its effect");
    d.apply(take).unwrap();
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[0].deck.last(), Some(&NUZZLER), "on top of the Deck");
    assert!(!d.players[0].graveyard.contains(&NUZZLER));
}

#[test]
fn shield_and_sword_swaps_every_face_up_monsters_atk_and_def() {
    let mut d = duel(&[SHIELD_AND_SWORD]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate(&mut d, SHIELD_AND_SWORD, vec![]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1200, 1400));
    assert_eq!((d.atk(M1(0)), d.def(M1(0))), (1200, 2500));
}

#[test]
fn kunai_with_chain_equips_for_500() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 0, KUNAI);
    act(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1900);
}

#[test]
fn kunai_with_chain_turns_an_attacker_to_defense() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    set_card(&mut d, 1, 0, KUNAI);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    let opts = options(&d, ST1(0));
    let attacker_mode = opts.iter().find(|t| t.is_empty()).cloned().unwrap_or_default();
    act(&mut d, ST1(0), attacker_mode);
    resolve(&mut d);
    assert!(!d.players[0].monsters[0].as_ref().unwrap().position.is_attack());
    assert_eq!(d.players[1].lp, 8000, "the attack stops");
}

#[test]
fn dangerous_machine_type_6_rolls_each_standby_phase() {
    // A 3: draw a card.
    let mut d = duel_rolling(&[], [Some(3), None]);
    face_up(&mut d, 0, 0, DANGEROUS_MACHINE);
    let before = d.players[0].hand.len();
    to(&mut d, 3, Phase::Main1);
    // The normal draw, and the die's.
    assert_eq!(d.players[0].hand.len(), before + 2);

    // A 6: it destroys itself.
    let mut d = duel_rolling(&[], [Some(6), None]);
    face_up(&mut d, 0, 0, DANGEROUS_MACHINE);
    to(&mut d, 3, Phase::Main1);
    assert!(spell_traps(&d, 0).is_empty());
    assert!(d.players[0].graveyard.contains(&DANGEROUS_MACHINE));
}
