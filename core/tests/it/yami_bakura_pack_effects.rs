//! Effects of the cards in Yami Bakura's booster
//! (`assets/data/cards/packs/YAMI-BAKURA.json`) that no other test file
//! covers, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH Warrior, Level 4, 1400/1200
const BEWD: CardId = 89631139;
const KURIBOH: CardId = 40640057; // 300/200
const MAN_EATER: CardId = 54652250; // FLIP: destroy 1 monster (targets), 450/600
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;

// The booster cards.
const WHITE_MAGICAL_HAT: CardId = 15150365; // 1000/700
const BISTRO_BUTCHER: CardId = 71107816; // 1800/1000
const GERNIA: CardId = 77936940;
const DOOMCALIBER_KNIGHT: CardId = 78700060;
const FLASH_ASSAILANT: CardId = 96890582; // 2000/2000

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

// ------------------------------------------------------------------ monsters

#[test]
fn white_magical_hat_makes_the_opponent_discard_at_random_on_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, WHITE_MAGICAL_HAT);
    d.players[1].hand = vec![BEWD, POT_OF_GREED];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
    assert_eq!(hand(&d, 1).len(), 1);
    assert_eq!(grave(&d, 1).len(), 1);
}

#[test]
fn white_magical_hat_needs_to_deal_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, WHITE_MAGICAL_HAT);
    set_monster(&mut d, 1, 0, CELTIC);
    d.players[1].hand = vec![BEWD];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(hand(&d, 1), vec![BEWD], "no damage to the opponent");
}

#[test]
fn the_bistro_butcher_makes_the_opponent_draw_two_on_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BISTRO_BUTCHER);
    to_battle(&mut d);
    let deck = d.players[1].deck.len();
    let held = hand(&d, 1).len();
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1800);
    assert_eq!(hand(&d, 1).len(), held + 2);
    assert_eq!(d.players[1].deck.len(), deck - 2);
    assert!(hand(&d, 0).is_empty(), "not its controller");
}

#[test]
fn gernia_comes_back_in_the_next_standby_phase_only_if_the_opponent_destroyed_it() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, GERNIA);
    up(&mut d, 1, 0, GERNIA);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    // Player 1's Gernia was destroyed by the opponent's Dark Hole.
    to(&mut d, 2, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![GERNIA]);
    assert!(!grave(&d, 1).contains(&GERNIA));
    // Player 0 destroyed their own.
    to(&mut d, 3, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert!(grave(&d, 0).contains(&GERNIA));
}

#[test]
fn gernia_destroyed_by_battle_stays_in_the_gy() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, GERNIA);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    to(&mut d, 4, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
    assert!(grave(&d, 1).contains(&GERNIA));
}

#[test]
fn doomcaliber_knight_tributes_itself_to_negate_a_monster_effect_and_destroy_that_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, KURIBOH);
    up(&mut d, 0, 1, DOOMCALIBER_KNIGHT);
    set_monster(&mut d, 1, 0, MAN_EATER);
    to_battle(&mut d);
    // Kuriboh can't beat Man-Eater Bug's 600 DEF; it flips and targets.
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 1 && matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    act(&mut d, CardRef::monster(1, 0), vec![M0(0)]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, M0(1)));
    act(&mut d, M0(1), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![KURIBOH], "Kuriboh survives");
    assert!(grave(&d, 0).contains(&DOOMCALIBER_KNIGHT), "tributed");
    assert!(monsters(&d, 1).is_empty());
    assert!(grave(&d, 1).contains(&MAN_EATER), "destroyed");
}

#[test]
fn doomcaliber_knight_cannot_be_special_summoned() {
    let d = db();
    let c = d.get(DOOMCALIBER_KNIGHT).unwrap();
    assert!(c.effects.iter().any(|e| e.trigger == duel_core::effects::Trigger::NoSpecial));
    assert!(c.can_normal_summon());
}

#[test]
fn flash_assailant_loses_400_for_each_card_in_its_controllers_hand() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, FLASH_ASSAILANT);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2000, 2000));
    d.players[0].hand = vec![CELTIC, BEWD, POT_OF_GREED];
    d.players[1].hand = vec![CELTIC];
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (800, 800), "only its controller's hand");
}
