//! OCG Series 2's first cards as YGOScript: `core/scripts/series2/`
//! (Magic Ruler, Pharaoh's Servant, Curse of Anubis, Thousand Eyes Bible).
//! Beyond Vol.7: `ask(...)` (a yes/no answer), `lp(player)`, `+` and `-`,
//! `boost(cards, atk, def, until = end_of_turn)`, `cannot_attack(<filter>[,
//! whose])`, `boost(<filter>, ...)` on any filter, `piercing(this |
//! equipped)`, `attack_cost($user | $opp, n)`, `summoned(this, ...)`,
//! `position = set | other`, `to_deck`, the `equips` property, the
//! `ritual`, `effect` and `this_card` tests, a summon procedure with a
//! condition, and Standby Phase triggers of Spells and Traps.

use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

// Magic Ruler.
const AXE_OF_DESPAIR: CardId = 40619825;
const BLACK_PENDANT: CardId = 65169794;
const HORN_OF_LIGHT: CardId = 38552107;
const MALEVOLENT_NUZZLER: CardId = 99597615;
const MAHA_VAILO: CardId = 93013676; // 1550/1400
const UPSTART_GOBLIN: CardId = 70368879;
const FINAL_DESTINY: CardId = 18591904;
const CONFISCATION: CardId = 17375316;
const THE_FORCEFUL_SENTRY: CardId = 42829885;
const DARKNESS_APPROACHES: CardId = 80168720;
const GIANT_TRUNADE: CardId = 42703248;
const RUSH_RECKLESSLY: CardId = 70046172;
const THE_RELIABLE_GUARDIAN: CardId = 16430187;
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
const CHORUS_OF_SANCTUARY: CardId = 81380218;
const TOLL: CardId = 82003859;
const SNAKE_FANG: CardId = 596051;
// Pharaoh's Servant.
const HORN_OF_THE_UNICORN: CardId = 64047146;
const ETERNAL_REST: CardId = 95051344;
const COMMENCEMENT_DANCE: CardId = 43417563;
const PERFORMANCE_OF_SWORD: CardId = 4849037;
const SENJU_OF_THE_THOUSAND_HANDS: CardId = 23401839;
const SONIC_BIRD: CardId = 57617178;
const EATGABOON: CardId = 42578427;
const HOUSE_OF_ADHESIVE_TAPE: CardId = 15083728;
const GIANT_RAT: CardId = 97017120; // 1400, EARTH
const MYSTIC_TOMATO: CardId = 83011277;
const GIANT_GERM: CardId = 95178994; // 1000, DARK
const NIMBLE_MOMONGA: CardId = 22567609; // 1000
const FLASH_ASSAILANT: CardId = 96890582; // 2000/2000
const BOAR_SOLDIER: CardId = 21340051; // 2000
const GAIA_POWER: CardId = 56594520;
const MESSENGER_OF_PEACE: CardId = 44656491;
// Curse of Anubis.
const GIFT_OF_THE_MYSTICAL_ELF: CardId = 98299011;
const BACKUP_SOLDIER: CardId = 36280194;
const ENCHANTED_JAVELIN: CardId = 96355986;
const BUSTER_BLADER: CardId = 78193831; // 2600
// Thousand Eyes Bible.
const RAIN_OF_MERCY: CardId = 66719324;
const FAIRY_METEOR_CRUSH: CardId = 97687912;
const MAD_SWORD_BEAST: CardId = 79870141; // 1400
const MINOR_GOBLIN_OFFICIAL: CardId = 1918087;
const GRAVITY_BIND: CardId = 85742772;
const INSECT_BARRIER: CardId = 23615409;
const LADYBUG_OF_DOOM: CardId = 83994646; // Level 3 Insect
const BITE_SHOES: CardId = 50122883; // 500/300
const BUBONIC_VERMIN: CardId = 6104968;
const THE_FIEND_MEGACYBER: CardId = 66362965;

const SILVER_FANG: CardId = 90357090; // 1200/800, EARTH Level 4 Normal
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200, DARK Level 6
const BLUE_EYES: CardId = 89631139; // Dragon
const DARK_HOLE: CardId = 53129443;
const MIRROR_FORCE: CardId = 44095762;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, with `deck` for
/// both; player 1's hand is empty.
fn duel_with(hand: &[CardId], deck: Vec<CardId>) -> Duel {
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, vec![SILVER_FANG; 40])
}

/// A deck of Silver Fangs with `n` of `id`.
fn deck_with(id: CardId, n: usize) -> Vec<CardId> {
    let mut deck = vec![SILVER_FANG; 40 - n];
    deck.extend(std::iter::repeat_n(id, n));
    deck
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

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card, a question is
/// answered `yes`. The events.
fn pass_answering(d: &mut Duel, yes: bool) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes }).unwrap()),
            _ => return ev,
        }
    }
}

fn pass_windows(d: &mut Duel) -> Vec<Event> {
    pass_answering(d, true)
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

/// Pass windows and use every trigger.
fn run(d: &mut Duel) {
    pass_windows(d);
    while use_trigger(d) {}
}

fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// Go on to the next turn's phase `to`, using every trigger on the way.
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

fn on_field(d: &Duel, p: PlayerId, id: CardId) -> usize {
    (0..5).filter(|&z| monster(d, p, z) == Some(id)).count()
}

/// The zones of the monsters that may attack now.
fn attackers(d: &Duel) -> Vec<usize> {
    let mut out: Vec<usize> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, .. } => Some(attacker),
            _ => None,
        })
        .collect();
    out.dedup();
    out
}

#[test]
fn series_2s_cards_load() {
    let db = db();
    for id in [AXE_OF_DESPAIR, BLACK_PENDANT, HORN_OF_LIGHT, MALEVOLENT_NUZZLER, HORN_OF_THE_UNICORN, BOAR_SOLDIER, MESSENGER_OF_PEACE, MINOR_GOBLIN_OFFICIAL] {
        assert_eq!(db.get(id).unwrap().effects.len(), 2, "{id}");
    }
    for id in [
        MAHA_VAILO, UPSTART_GOBLIN, FINAL_DESTINY, CONFISCATION, THE_FORCEFUL_SENTRY, DARKNESS_APPROACHES, GIANT_TRUNADE, RUSH_RECKLESSLY,
        THE_RELIABLE_GUARDIAN, MYSTICAL_SPACE_TYPHOON, CHORUS_OF_SANCTUARY, TOLL, SNAKE_FANG, ETERNAL_REST, COMMENCEMENT_DANCE,
        SENJU_OF_THE_THOUSAND_HANDS, SONIC_BIRD, EATGABOON, HOUSE_OF_ADHESIVE_TAPE, GIANT_RAT, MYSTIC_TOMATO, GIANT_GERM, NIMBLE_MOMONGA,
        FLASH_ASSAILANT, GAIA_POWER, GIFT_OF_THE_MYSTICAL_ELF, BACKUP_SOLDIER, ENCHANTED_JAVELIN, BUSTER_BLADER, RAIN_OF_MERCY,
        FAIRY_METEOR_CRUSH, MAD_SWORD_BEAST, GRAVITY_BIND, INSECT_BARRIER, LADYBUG_OF_DOOM, BITE_SHOES, BUBONIC_VERMIN, THE_FIEND_MEGACYBER,
    ] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert!(db.script(PERFORMANCE_OF_SWORD).is_some());
}

// Equip Spells.

#[test]
fn black_pendant_burns_500_when_it_leaves_the_field() {
    let mut d = duel(&[BLACK_PENDANT, DARK_HOLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, BLACK_PENDANT, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn horn_of_the_unicorn_goes_back_on_top_of_the_deck() {
    let mut d = duel(&[HORN_OF_THE_UNICORN, DARK_HOLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, HORN_OF_THE_UNICORN, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1900, 1500));
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&HORN_OF_THE_UNICORN));
}

#[test]
fn malevolent_nuzzler_and_horn_of_light_pay_500_to_go_back() {
    for (card, atk, def) in [(MALEVOLENT_NUZZLER, 1900, 800), (HORN_OF_LIGHT, 1200, 1600)] {
        let mut d = duel(&[card, DARK_HOLE]);
        place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
        activate(&mut d, card, vec![CardRef::monster(0, 0)]);
        pass_windows(&mut d);
        assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (atk, def));
        activate(&mut d, DARK_HOLE, vec![]);
        run(&mut d);
        assert_eq!(d.players[0].lp, 7500, "{card}");
        assert_eq!(d.players[0].deck.last(), Some(&card));
    }
}

#[test]
fn axe_of_despair_tributes_a_monster_to_go_back() {
    let mut d = duel(&[AXE_OF_DESPAIR, MYSTICAL_SPACE_TYPHOON]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, AXE_OF_DESPAIR, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
    let axe = (0..5).find(|&z| d.players[0].spell_traps[z].as_ref().is_some_and(|c| c.card == AXE_OF_DESPAIR)).unwrap();
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, axe)]);
    run(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&AXE_OF_DESPAIR));
    assert_eq!((0..5).filter(|&z| monster(&d, 0, z).is_some()).count(), 1, "one Tributed");
}

#[test]
fn maha_vailo_gains_500_for_each_equip() {
    let mut d = duel(&[BLACK_PENDANT, HORN_OF_THE_UNICORN]);
    place(&mut d, 0, 0, MAHA_VAILO, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1550);
    activate(&mut d, BLACK_PENDANT, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    activate(&mut d, HORN_OF_THE_UNICORN, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1550 + 500 + 700 + 1000);
}

#[test]
fn eternal_rest_destroys_only_equipped_monsters() {
    let mut d = duel(&[BLACK_PENDANT, ETERNAL_REST]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, ETERNAL_REST)).is_empty(), "nothing equipped");
    activate(&mut d, BLACK_PENDANT, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    activate(&mut d, ETERNAL_REST, vec![]);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), Some(SUMMONED_SKULL));
    assert_eq!(d.players[1].lp, 7500, "and Black Pendant went with it");
}

#[test]
fn fairy_meteor_crush_and_mad_sword_beast_pierce() {
    let mut d = duel(&[FAIRY_METEOR_CRUSH]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, MAD_SWORD_BEAST, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpDefense);
    activate(&mut d, FAIRY_METEOR_CRUSH, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1700);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(1) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1700 - 600);
}

// Normal and Quick-Play Spells.

#[test]
fn upstart_goblin_draws_and_gives_1000() {
    let mut d = duel(&[UPSTART_GOBLIN]);
    activate(&mut d, UPSTART_GOBLIN, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn final_destiny_discards_five_to_destroy_every_card() {
    let mut d = duel(&[FINAL_DESTINY, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG]);
    assert!(options_at(&d, hand_ref(&d, 0, FINAL_DESTINY)).is_empty(), "four to discard");
    d.players[0].hand.push(SILVER_FANG);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, FINAL_DESTINY, vec![]);
    run(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].spell_traps[0].is_none());
}

#[test]
fn confiscation_and_the_forceful_sentry_take_a_card_from_the_hand() {
    let mut d = duel(&[CONFISCATION, THE_FORCEFUL_SENTRY]);
    d.players[1].hand = vec![SUMMONED_SKULL, BLUE_EYES];
    activate(&mut d, CONFISCATION, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[1].graveyard.len(), 1);
    let deck = d.players[1].deck.len();
    activate(&mut d, THE_FORCEFUL_SENTRY, vec![]);
    pass_windows(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[1].deck.len(), deck + 1, "into the Deck");
}

#[test]
fn darkness_approaches_sets_a_face_up_monster() {
    let mut d = duel(&[DARKNESS_APPROACHES, SILVER_FANG, SILVER_FANG]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, DARKNESS_APPROACHES, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SILVER_FANG).count(), 2);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn giant_trunade_returns_every_other_spell_and_trap() {
    let mut d = duel(&[GIANT_TRUNADE]);
    set_trap(&mut d, 0, 0, MIRROR_FORCE);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, GIANT_TRUNADE, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand, vec![MIRROR_FORCE]);
    assert_eq!(d.players[1].hand, vec![MIRROR_FORCE]);
    assert_eq!(d.players[0].graveyard, vec![GIANT_TRUNADE]);
}

#[test]
fn rush_recklessly_and_the_reliable_guardian_last_the_turn() {
    let mut d = duel(&[RUSH_RECKLESSLY, THE_RELIABLE_GUARDIAN]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, RUSH_RECKLESSLY, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    activate(&mut d, THE_RELIABLE_GUARDIAN, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1900, 1500));
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1200, 800));
}

#[test]
fn mystical_space_typhoon_destroys_a_set_card() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].graveyard, vec![MIRROR_FORCE]);
}

#[test]
fn gift_of_the_mystical_elf_gains_300_per_monster() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GIFT_OF_THE_MYSTICAL_ELF);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 8900);
}

// Field and Continuous Spells.

#[test]
fn gaia_power_boosts_earth_and_lowers_its_def() {
    let mut d = duel(&[GAIA_POWER]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, GAIA_POWER, vec![]);
    pass_windows(&mut d);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1700, 400));
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500);
}

#[test]
fn chorus_of_sanctuary_raises_defense_position_monsters_def() {
    let mut d = duel(&[CHORUS_OF_SANCTUARY]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpDefense);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, CHORUS_OF_SANCTUARY, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1300);
    assert_eq!(d.def(CardRef::monster(1, 0)), 1200);
}

#[test]
fn toll_costs_500_to_attack() {
    let mut d = duel(&[TOLL]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, TOLL, vec![]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.players[0].lp = 499;
    assert!(attackers(&d).is_empty(), "not enough LP");
    d.players[0].lp = 8000;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[1].lp, 6800);
}

#[test]
fn messenger_of_peace_stops_1500_atk_and_costs_100_each_standby() {
    let mut d = duel(&[MESSENGER_OF_PEACE]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, BITE_SHOES, Position::FaceUpAttack);
    activate(&mut d, MESSENGER_OF_PEACE, vec![]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(d.players[0].lp, 8000, "not the opponent's Standby Phase");
    next_turn(&mut d, Phase::Battle);
    assert_eq!(d.players[0].lp, 7900, "kept");
    assert_eq!(attackers(&d), vec![1]);
    // Next time: no, and it goes.
    next_turn(&mut d, Phase::Main1);
    let turn = d.turn;
    while d.turn == turn {
        run(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    for _ in 0..20 {
        if matches!(d.prompt().kind, PromptKind::Ask { .. }) {
            break;
        }
        if !use_trigger(&mut d) {
            if matches!(d.prompt().kind, PromptKind::Window { .. }) {
                d.apply(Action::Pass).unwrap();
            } else {
                d.apply(Action::NextPhase).unwrap();
            }
        }
    }
    assert!(matches!(d.prompt().kind, PromptKind::Ask { .. }));
    d.apply(Action::Answer { yes: false }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7900);
    assert!(d.players[0].graveyard.contains(&MESSENGER_OF_PEACE));
}

// Monsters.

#[test]
fn senju_and_sonic_bird_search_a_ritual_card() {
    let mut deck = vec![SILVER_FANG; 34];
    deck.extend([PERFORMANCE_OF_SWORD; 3]);
    deck.extend([COMMENCEMENT_DANCE; 3]);
    for (card, finds) in [(SENJU_OF_THE_THOUSAND_HANDS, PERFORMANCE_OF_SWORD), (SONIC_BIRD, COMMENCEMENT_DANCE)] {
        let mut d = duel_with(&[card], deck.clone());
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        run(&mut d);
        assert_eq!(d.players[0].hand, vec![finds], "{card}");
    }
}

#[test]
fn eatgaboon_and_house_of_adhesive_tape_take_a_weak_summon() {
    for (trap, weak) in [(EATGABOON, true), (HOUSE_OF_ADHESIVE_TAPE, true), (EATGABOON, false)] {
        let mut d = duel(&[]);
        set_trap(&mut d, 0, 0, trap);
        next_turn(&mut d, Phase::Main1);
        d.players[1].hand = vec![if weak { BITE_SHOES } else { SILVER_FANG }];
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        let options = options_at(&d, CardRef::spell_trap(0, 0));
        assert_eq!(options.is_empty(), !weak, "{trap}");
        if weak {
            d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: options[0].clone() }).unwrap();
            run(&mut d);
            assert_eq!(monster(&d, 1, 0), None);
        }
    }
}

#[test]
fn the_recruiters_bring_out_one_from_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GIANT_RAT, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(on_field(&d, 0, SILVER_FANG), 1);
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn mystic_tomato_finds_nothing_without_a_dark_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MYSTIC_TOMATO, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    assert!(d.players[0].monsters.iter().all(|m| m.is_none()));
}

#[test]
fn giant_germ_burns_and_calls_more_germs() {
    let mut d = duel_with(&[], deck_with(GIANT_GERM, 10));
    place(&mut d, 0, 0, GIANT_GERM, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.players[0].lp, 8000 - 1500);
    assert_eq!(on_field(&d, 0, GIANT_GERM), 2);
}

#[test]
fn giant_germ_may_call_none() {
    let mut d = duel_with(&[], deck_with(GIANT_GERM, 10));
    place(&mut d, 0, 0, GIANT_GERM, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_answering(&mut d, false);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        pass_answering(&mut d, false);
    }
    assert_eq!(d.players[1].lp, 7500, "the damage all the same");
    assert_eq!(on_field(&d, 0, GIANT_GERM), 0);
}

#[test]
fn nimble_momonga_gains_1000_and_sets_more() {
    let mut d = duel_with(&[], deck_with(NIMBLE_MOMONGA, 10));
    place(&mut d, 0, 0, NIMBLE_MOMONGA, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1500 + 1000);
    assert_eq!(on_field(&d, 0, NIMBLE_MOMONGA), 2);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceDownDefense));
}

#[test]
fn flash_assailant_loses_400_per_card_in_hand() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, FLASH_ASSAILANT, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    d.players[0].hand = vec![SILVER_FANG, SILVER_FANG];
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1200, 1200));
}

#[test]
fn boar_soldier_is_destroyed_when_normal_summoned_and_weak_against_monsters() {
    let mut d = duel(&[BOAR_SOLDIER]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].graveyard, vec![BOAR_SOLDIER]);
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BOAR_SOLDIER, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1000);
}

#[test]
fn buster_blader_gains_500_per_dragon() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BUSTER_BLADER, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    d.players[1].graveyard = vec![BLUE_EYES, BLUE_EYES, SILVER_FANG];
    d.players[0].graveyard = vec![BLUE_EYES];
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2600 + 1500);
}

#[test]
fn ladybug_of_doom_destroys_level_4_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LADYBUG_OF_DOOM, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 1, 1), Some(SUMMONED_SKULL));
    assert_eq!(monster(&d, 1, 2), Some(SILVER_FANG), "face-down");
}

#[test]
fn bite_shoes_changes_a_monsters_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BITE_SHOES, Position::FaceDownDefense);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("Bite Shoes' trigger") };
    assert!(options_at(&d, source).contains(&vec![CardRef::monster(1, 0)]));
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn bubonic_vermin_sets_another() {
    let mut d = duel_with(&[], deck_with(BUBONIC_VERMIN, 10));
    place(&mut d, 0, 0, BUBONIC_VERMIN, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(on_field(&d, 0, BUBONIC_VERMIN), 2);
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.position == Position::FaceDownDefense).count(), 1);
}

#[test]
fn the_fiend_megacyber_needs_two_more_monsters_on_the_other_side() {
    let mut d = duel(&[THE_FIEND_MEGACYBER]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let source = hand_ref(&d, 0, THE_FIEND_MEGACYBER);
    assert!(options_at(&d, source).is_empty());
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    assert!(!options_at(&d, source).is_empty());
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    pass_windows(&mut d);
    assert_eq!(on_field(&d, 0, THE_FIEND_MEGACYBER), 1);
}

// Traps.

#[test]
fn snake_fang_lowers_def_this_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, SNAKE_FANG);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.def(CardRef::monster(1, 0)), 300);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.def(CardRef::monster(1, 0)), 800);
}

#[test]
fn rain_of_mercy_gives_both_1000() {
    let mut d = duel(&[RAIN_OF_MERCY]);
    activate(&mut d, RAIN_OF_MERCY, vec![]);
    pass_windows(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (9000, 9000));
}

#[test]
fn backup_soldier_adds_up_to_three_normal_monsters() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, BACKUP_SOLDIER);
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG, SUMMONED_SKULL, BITE_SHOES];
    let source = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, source).is_empty(), "4 in the GY");
    d.players[0].graveyard.push(SILVER_FANG);
    let options = options_at(&d, source);
    let best = options.iter().max_by_key(|t| t.len()).unwrap().clone();
    assert_eq!(best.len(), 3);
    assert!(options.iter().flatten().all(|r| [0, 1, 4].contains(&r.idx)), "no Effect Monster nor 2500 ATK");
    d.apply(Action::Activate { source, targets: best }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG; 3]);
}

#[test]
fn enchanted_javelin_gains_the_attackers_atk() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ENCHANTED_JAVELIN);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let source = CardRef::spell_trap(0, 0);
    let mut used = false;
    for _ in 0..6 {
        if let Some(t) = options_at(&d, source).into_iter().next() {
            d.apply(Action::Activate { source, targets: t }).unwrap();
            used = true;
            break;
        }
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert!(used);
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 + 2500 - 2500);
}

#[test]
fn minor_goblin_official_needs_3000_or_less_and_burns_each_standby() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, MINOR_GOBLIN_OFFICIAL);
    let source = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, source).is_empty());
    d.players[1].lp = 3000;
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 2500);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 2500, "not in its controller's");
}

#[test]
fn gravity_bind_stops_level_4_and_up() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GRAVITY_BIND);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, LADYBUG_OF_DOOM, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![1]);
}

#[test]
fn insect_barrier_stops_the_opponents_insects() {
    let mut d = duel(&[INSECT_BARRIER]);
    place(&mut d, 0, 0, LADYBUG_OF_DOOM, Position::FaceUpAttack);
    place(&mut d, 1, 0, LADYBUG_OF_DOOM, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, INSECT_BARRIER, vec![]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![1]);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![0], "its controller's insects attack");
}
