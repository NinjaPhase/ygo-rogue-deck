//! OCG Series 2's first cards as YGOScript: `core/scripts/series2/`
//! (Magic Ruler, Pharaoh's Servant, Curse of Anubis, Thousand Eyes Bible).
//! Beyond Vol.7: `ask(...)` (a yes/no answer), `lp(player)`, `+` and `-`,
//! `boost(cards, atk, def, until = end_of_turn)`, `cannot_attack(<filter>[,
//! whose])`, `boost(<filter>, ...)` on any filter, `piercing(this |
//! equipped)`, `attack_cost($user | $opp, n)`, `summoned(this, ...)`,
//! `position = set | other`, `to_deck`, the `equips` property, the
//! `ritual`, `effect` and `this_card` tests, a summon procedure with a
//! condition, and Standby Phase triggers of Spells and Traps.
//! Wave 2: `link(...)` and `equip(..., control = true, destroy_when =
//! ...)`, `cannot_attack(linked)`, `lock_position(linked)`, `attacks(this,
//! n)`, `attack_cost($opp, deck = n)`, `flip(..., flip_effects = false)`,
//! `destroy(..., banish = true)` and from the hand and Deck, `set_card`,
//! `skip_next`, `turn_player()`, `from: field;`, `this.equipped`,
//! `.controller`, `count(cards)`, per-card `boost` numbers,
//! `original_atk`, `destroy_at(..., end_of_turn)`, the `flip` and `owned`
//! tests, and either player's summons and Standby Phases.

use crate::common::*;
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;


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

// Wave 2.
const SNATCH_STEAL: CardId = 45986603;
const SPELLBINDING_CIRCLE: CardId = 18807108;
const GRAVEKEEPERS_SERVANT: CardId = 16762927;
const MAGICAL_LABYRINTH: CardId = 64389297;
const WALL_SHADOW: CardId = 63162310;
const LABYRINTH_WALL: CardId = 67284908;
const KARATE_MAN: CardId = 23289281; // 1000
const CALL_OF_THE_HAUNTED: CardId = 97077563;
const PREMATURE_BURIAL: CardId = 70828912;
const TIME_SEAL: CardId = 35316708;
const SOLOMONS_LAWBOOK: CardId = 23471572;
const CHAIN_DESTRUCTION: CardId = 1248895;
const NOBLEMAN_OF_CROSSOUT: CardId = 71044499;
const NOBLEMAN_OF_EXTERMINATION: CardId = 17449108;
const DUST_TORNADO: CardId = 60082869;
const CEASEFIRE: CardId = 36468556;
const BOMBARDMENT_BEETLE: CardId = 57409948;
const HAYABUSA_KNIGHT: CardId = 21015833;
const INVITATION_TO_A_DARK_SLEEP: CardId = 52675689; // Level 5
const LIMITER_REMOVAL: CardId = 23171610;
const BURNING_LAND: CardId = 24294108;
const MONSTER_RECOVERY: CardId = 93108433;
const TYPE_ZERO_MAGIC_CRUSHER: CardId = 21237481;
const MAN_EATER_BUG: CardId = 54652250; // FLIP, Effect
const MECHANICALCHASER: CardId = 7359741; // 1850, Machine

// Wave 3.
const ELECTRIC_SNAKE: CardId = 11324436;
const MINAR: CardId = 32539892;
const AMEBA: CardId = 95174353;
const GRIGGLE: CardId = 95744531;
const DARK_ZEBRA: CardId = 59784896; // 1800/400
const GUST: CardId = 73079365;
const DRIVING_SNOW: CardId = 473469;
const NUMINOUS_HEALER: CardId = 2130625;
const MICHIZURE: CardId = 37580756;
const ATTACK_AND_RECEIVE: CardId = 63689843;
const SOLEMN_WISHES: CardId = 35346968;
const INFINITE_DISMISSAL: CardId = 54109233;
const SHADOW_OF_EYES: CardId = 58621589;
const GEARFRIED: CardId = 423705;
// Wave 4.
const JINZO: CardId = 77585513; // 2400, Level 6
const IMPERIAL_ORDER: CardId = 61740673;
const MYSTIC_PROBE: CardId = 49251811;
const ARMORED_GLASS: CardId = 36868108;
const LIGHT_OF_INTERVENTION: CardId = 62867251;
const BANISHER_OF_THE_LIGHT: CardId = 61528025;
const CURSE_OF_FIEND: CardId = 12470447;
const COLD_WAVE: CardId = 60682203;
// Wave 5.
const HIROS_SHADOW_SCOUT: CardId = 81863068;
const INVADER_OF_THE_THRONE: CardId = 3056267;
const DELINQUENT_DUO: CardId = 44763025;
const PAINFUL_CHOICE: CardId = 74191942;
const CEREMONIAL_BELL: CardId = 20228463;
const THE_EYE_OF_TRUTH: CardId = 34694160;
const RESPECT_PLAY: CardId = 8951260;
const THE_SHALLOW_GRAVE: CardId = 43434803;
const INSPECTION: CardId = 16227556;
const APPROPRIATE: CardId = 48539234;
const GAMBLE: CardId = 37313786;
const DRILL_BUG: CardId = 88733579; // 1100
const PARASITE_PARACIDE: CardId = 27911549;
const POT_OF_GREED: CardId = 55144522;
// Wave 6.
const RELINQUISHED: CardId = 64631466;
const THOUSAND_EYES_RESTRICT: CardId = 63519819;
const GOBLIN_ATTACK_FORCE: CardId = 78658564; // 2300/0
const VAMPIRE_BABY: CardId = 56387350; // 700
const SWORD_HUNTER: CardId = 51345461; // 2450
// Wave 7.
const DNA_SURGERY: CardId = 74701381;
const THE_REGULATION_OF_TRIBE: CardId = 296499;
const SEVEN_COMPLETED: CardId = 86198326;
const MEGAMORPH: CardId = 22046459;
const SKULL_INVITATION: CardId = 98139712;
const DEEPSEA_WARRIOR: CardId = 24128274;
const THE_LEGENDARY_FISHERMAN: CardId = 3643300; // 1850
const UMI: CardId = 22702055;
// Wave 8.
const PENGUIN_KNIGHT: CardId = 36039163;
const SPEAR_CRETIN: CardId = 58551308;
const CYBER_JAR: CardId = 34124316;
const EARTHSHAKER: CardId = 60866277;
const LIGHTFORCE_SWORD: CardId = 49587034;
const MIRROR_WALL: CardId = 22359980;
const INSECT_IMITATION: CardId = 96965364;
const DIMENSIONHOLE: CardId = 22959079;
const MAGIC_DRAIN: CardId = 59344077;
const NEO_BUG: CardId = 16587243; // Insect, Level 4
const BATTLE_OX_8: CardId = 5053103; // 1700, EARTH Level 4
// Wave 9.
const FAIRYS_HAND_MIRROR: CardId = 17653779;
const TAILOR_OF_THE_FICKLE: CardId = 43641473;
const CHAIN_ENERGY: CardId = 79323590;
const JIGEN_BAKUDAN: CardId = 90020065;
const KOTODAMA: CardId = 19406822;
const MAJOR_RIOT: CardId = 9074847;
const SHIFT: CardId = 59560625;
const HANE_HANE_9: CardId = 7089711;
// Wave 10.
const TOON_WORLD: CardId = 15259703;
const TOON_MERMAID: CardId = 65458948; // 1400
const TOON_SUMMONED_SKULL: CardId = 91842653;
const MANGA_RYU_RAN: CardId = 38369349;
const BLUE_EYES_TOON_DRAGON: CardId = 53183600;
// Wave 11.
const KISEITAI: CardId = 4266839;
const MORPHING_JAR_2: CardId = 79106360;
const WEATHER_REPORT: CardId = 72053645;
const GROUND_COLLAPSE: CardId = 90502999;
const SWORDS_OF_REVEALING_LIGHT_11: CardId = 72302403;
// Wave 12.
const FORCED_REQUISITION: CardId = 74923978;
const GRAVEROBBER: CardId = 61705417;
const TRIBUTE_TO_THE_DOOMED_12: CardId = 79759861;
// Wave 13.
const PROHIBITION: CardId = 43711255;
const MAGICAL_HATS: CardId = 81210420;
// Shortcuts fixed.
const LEGENDARY_SWORD: CardId = 61854111;
const CELTIC_GUARDIAN: CardId = 91152256; // Warrior
const GAIA_THE_FIERCE_KNIGHT: CardId = 6368038; // Warrior
const POLYMERIZATION: CardId = 24094653;
const FLAME_SWORDSMAN: CardId = 45231177;
const FLAME_MANIPULATOR: CardId = 34460851;
const MASAKI: CardId = 44287299;

const SILVER_FANG: CardId = 90357090; // 1200/800, EARTH Level 3 Normal
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200, DARK Level 6
const BLUE_EYES: CardId = 89631139; // Dragon
const DARK_HOLE: CardId = 53129443;
const MIRROR_FORCE: CardId = 44095762;

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, with `deck` for
/// both; player 1's hand is empty.
fn duel_with(hand: &[CardId], deck: Vec<CardId>) -> Duel {
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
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

/// Activate the card in hand with `targets`; cards picked for its cost
/// come first in the activation (Darkness Approaches' two discards), and
/// the first legal choice of those is taken.
fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    let opts = options_at(d, source);
    let targets = if opts.contains(&targets) { targets } else { opts.into_iter().find(|o| o.ends_with(&targets)).unwrap_or(targets) };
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
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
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

/// Activate the card on the field at `source` with its first choice.
fn activate_at(d: &mut Duel, source: CardRef) {
    let targets = options_at(d, source).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// The Monster Zone `id` is in on `p`'s field (zones fill from the
/// center, so a summoned or taken monster isn't in zone 0).
fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    (0..5).find(|&z| monster(d, p, z) == Some(id)).unwrap_or_else(|| panic!("{id} isn't on player {p}'s field"))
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
    d.players[0].hand.push(duel_core::pile::Card::from(SILVER_FANG));
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    // The five to discard are picked as it activates.
    let source = hand_ref(&d, 0, FINAL_DESTINY);
    let opts = options_at(&d, source);
    assert_eq!(opts.len(), 1);
    assert_eq!(opts[0].len(), 5);
    d.apply(Action::Activate { source, targets: opts[0].clone() }).unwrap();
    run(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].spell_traps[0].is_none());
}

#[test]
fn confiscation_and_the_forceful_sentry_take_a_card_from_the_hand() {
    let mut d = duel(&[CONFISCATION, THE_FORCEFUL_SENTRY]);
    d.players[1].hand = vec![SUMMONED_SKULL, BLUE_EYES].into();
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
    // The two to discard and the monster, picked as it activates.
    let source = hand_ref(&d, 0, DARKNESS_APPROACHES);
    let opts = options_at(&d, source);
    assert_eq!(opts, vec![vec![CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::monster(1, 0)]]);
    d.apply(Action::Activate { source, targets: opts[0].clone() }).unwrap();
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
    // On to its Standby Phase effect's question, left for the test to answer.
    for _ in 0..20 {
        match d.prompt().kind {
            PromptKind::Ask { .. } => break,
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
                d.apply(Action::Activate { source, targets }).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => {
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
        d.players[1].hand = vec![if weak { BITE_SHOES } else { SILVER_FANG }].into();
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
    d.players[0].hand = vec![SILVER_FANG, SILVER_FANG].into();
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
    d.players[1].graveyard = vec![BLUE_EYES, BLUE_EYES, SILVER_FANG].into();
    d.players[0].graveyard = vec![BLUE_EYES].into();
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2600 + 1500);
}

#[test]
fn ladybug_of_doom_destroys_level_4_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LADYBUG_OF_DOOM, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack); // Level 4
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 2, BATTLE_OX_8, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 1, 1), Some(SUMMONED_SKULL));
    assert_eq!(monster(&d, 1, 2), Some(BATTLE_OX_8), "face-down");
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
    d.players[0].graveyard = vec![SILVER_FANG, SILVER_FANG, SUMMONED_SKULL, BITE_SHOES].into();
    let source = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, source).is_empty(), "4 in the GY");
    d.players[0].graveyard.push(duel_core::pile::Card::from(SILVER_FANG));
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
    place(&mut d, 0, 0, BATTLE_OX_8, Position::FaceUpAttack); // Level 4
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

// Wave 2: cards tied to a monster.

#[test]
fn snatch_steal_takes_the_monster_and_gives_back_1000_each_standby() {
    let mut d = duel(&[SNATCH_STEAL, MYSTICAL_SPACE_TYPHOON]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    assert_eq!((on_field(&d, 0, SUMMONED_SKULL), on_field(&d, 1, SUMMONED_SKULL)), (1, 0));
    // Its monster goes back when it leaves.
    let st = (0..5).find(|&z| d.players[0].spell_traps[z].as_ref().is_some_and(|f| f.card == SNATCH_STEAL)).unwrap();
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, st)]);
    pass_windows(&mut d);
    assert_eq!((on_field(&d, 0, SUMMONED_SKULL), on_field(&d, 1, SUMMONED_SKULL)), (0, 1));
}

#[test]
fn snatch_steal_gives_the_opponent_1000_in_their_standby_phase() {
    let mut d = duel(&[SNATCH_STEAL]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 9000);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 9000, "not in the user's");
}

#[test]
fn spellbinding_circle_holds_its_monster_and_goes_with_it() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, SPELLBINDING_CIRCLE);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
    to_phase(&mut d, Phase::Battle);
    assert!(attackers(&d).is_empty());
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(d.players[0].graveyard.contains(&SPELLBINDING_CIRCLE));
}

#[test]
fn call_of_the_haunted_brings_one_back_and_takes_it_when_it_goes() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_HAUNTED);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(on_field(&d, 0, SUMMONED_SKULL), 1);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpAttack));
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert_eq!(on_field(&d, 0, SUMMONED_SKULL), 0);
    assert!(d.players[0].graveyard.contains(&SUMMONED_SKULL));
}

#[test]
fn call_of_the_haunted_goes_when_its_monster_is_destroyed() {
    let mut d = duel(&[DARK_HOLE]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_HAUNTED);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    pass_windows(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(d.players[0].spell_traps[0].is_none());
    assert!(d.players[0].graveyard.contains(&CALL_OF_THE_HAUNTED));
}

#[test]
fn premature_burial_costs_800_and_takes_its_monster_when_destroyed() {
    let mut d = duel(&[PREMATURE_BURIAL, MYSTICAL_SPACE_TYPHOON]);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    activate(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    assert_eq!(on_field(&d, 0, SUMMONED_SKULL), 1);
    let st = (0..5).find(|&z| d.players[0].spell_traps[z].is_some()).unwrap();
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, st)]);
    run(&mut d);
    assert_eq!(on_field(&d, 0, SUMMONED_SKULL), 0);
}

#[test]
fn magical_labyrinth_tributes_its_wall_for_wall_shadow() {
    let mut d = duel_with(&[MAGICAL_LABYRINTH], deck_with(WALL_SHADOW, 3));
    d.players[0].deck.push(duel_core::pile::Card::from(WALL_SHADOW));
    place(&mut d, 0, 0, LABYRINTH_WALL, Position::FaceUpDefense);
    activate(&mut d, MAGICAL_LABYRINTH, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    let st = (0..5).find(|&z| d.players[0].spell_traps[z].is_some()).unwrap();
    activate_at(&mut d, CardRef::spell_trap(0, st));
    pass_windows(&mut d);
    assert_eq!(on_field(&d, 0, LABYRINTH_WALL), 0);
    assert_eq!(on_field(&d, 0, WALL_SHADOW), 1);
    assert!(d.players[0].graveyard.contains(&MAGICAL_LABYRINTH));
}

#[test]
fn wall_shadow_cant_be_normal_summoned() {
    let d = duel(&[WALL_SHADOW]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

// Wave 2: monsters.

#[test]
fn karate_man_doubles_its_original_atk_then_goes_at_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KARATE_MAN, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::monster(0, 0));
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "once per turn");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, 0), None);
}

#[test]
fn hayabusa_knight_attacks_twice() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HAYABUSA_KNIGHT, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    d.players[1].monsters = Default::default();
    for _ in 0..2 {
        assert!(attackers(&d).contains(&0));
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
        run(&mut d);
    }
    assert_eq!(attackers(&d), vec![1]);
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn invitation_to_a_dark_sleep_stops_the_monster_it_picks() {
    let mut d = duel(&[INVITATION_TO_A_DARK_SLEEP]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its trigger") };
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![1]);
}

#[test]
fn bombardment_beetle_destroys_a_face_down_effect_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BOMBARDMENT_BEETLE, Position::FaceDownDefense);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "no FLIP effect");
    // Not an Effect Monster: it stays as it was.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BOMBARDMENT_BEETLE, Position::FaceDownDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].monsters[1].as_ref().map(|m| m.position), Some(Position::FaceDownDefense));
}

// Wave 2: Spells.

#[test]
fn gravekeepers_servant_mills_one_for_each_attack() {
    let mut d = duel(&[GRAVEKEEPERS_SERVANT]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, GRAVEKEEPERS_SERVANT, vec![]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    let deck = d.players[1].deck.len();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].deck.len(), deck - 1);
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
}

#[test]
fn limiter_removal_doubles_machines_then_destroys_them() {
    let mut d = duel(&[LIMITER_REMOVAL]);
    let source = hand_ref(&d, 0, LIMITER_REMOVAL);
    assert!(options_at(&d, source).is_empty(), "no Machine");
    place(&mut d, 0, 0, MECHANICALCHASER, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, LIMITER_REMOVAL, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3700);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1200);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
}

/// Pass windows until the card at `source` can be activated; its choices.
fn answers(d: &mut Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    loop {
        let opts = options_at(d, source);
        if !opts.is_empty() || !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            return opts;
        }
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn limiter_removal_is_a_quick_play_for_the_battle_phase() {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, MECHANICALCHASER, Position::FaceUpAttack);
    d.players[0].hand = vec![LIMITER_REMOVAL].into();
    let lp = d.players[1].lp;
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: duel_core::action::AttackTarget::Direct }).unwrap();
    let source = hand_ref(&d, 0, LIMITER_REMOVAL);
    assert_eq!(answers(&mut d, source), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, lp - 3700);
}

#[test]
fn tailor_and_monster_recovery_can_be_used_in_the_opponents_turn() {
    for id in [TAILOR_OF_THE_FICKLE, MONSTER_RECOVERY] {
        let mut d = duel(&[]);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.turn_player, 1);
        d.players[0].spell_traps[0] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
        place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
        place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
        d.players[1].hand = vec![BLACK_PENDANT].into();
        let source = CardRef::hand(1, 0);
        d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 0)] }).unwrap();
        // After the Pendant resolves, or on its chain.
        let set = CardRef::spell_trap(0, 0);
        assert!(!answers(&mut d, set).is_empty(), "{id}");
    }
}

#[test]
fn burning_land_clears_field_spells_and_burns_each_turn_player() {
    let mut d = duel(&[BURNING_LAND]);
    d.players[1].field_zone = Some(FieldCard::new(GAIA_POWER, Position::FaceUpAttack, 0));
    activate(&mut d, BURNING_LAND, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].graveyard, vec![GAIA_POWER]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (8000, 7500));
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7500, 7500));
}

#[test]
fn monster_recovery_shuffles_the_monster_and_hand_and_draws_as_many() {
    let mut d = duel(&[MONSTER_RECOVERY, DARK_HOLE, MIRROR_FORCE]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let deck = d.players[0].deck.len();
    activate(&mut d, MONSTER_RECOVERY, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].deck.len(), deck + 1);
}

#[test]
fn nobleman_of_crossout_banishes_a_flip_monster_and_its_copies() {
    let mut d = duel_with(&[NOBLEMAN_OF_CROSSOUT], deck_with(MAN_EATER_BUG, 3));
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    activate(&mut d, NOBLEMAN_OF_CROSSOUT, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    assert!(d.players[1].banished.contains(&MAN_EATER_BUG));
    assert!(!d.players[1].graveyard.contains(&MAN_EATER_BUG));
    assert!(d.players.iter().all(|p| !p.deck.contains(&MAN_EATER_BUG)));
}

#[test]
fn nobleman_of_crossout_leaves_the_decks_for_a_non_flip_monster() {
    let mut d = duel(&[NOBLEMAN_OF_CROSSOUT]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    let decks = (d.players[0].deck.len(), d.players[1].deck.len());
    activate(&mut d, NOBLEMAN_OF_CROSSOUT, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].banished, vec![SILVER_FANG]);
    assert_eq!((d.players[0].deck.len(), d.players[1].deck.len()), decks);
}

#[test]
fn nobleman_of_extermination_banishes_a_trap_and_its_copies() {
    let mut d = duel_with(&[NOBLEMAN_OF_EXTERMINATION], deck_with(MIRROR_FORCE, 3));
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, NOBLEMAN_OF_EXTERMINATION, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert!(d.players[1].banished.contains(&MIRROR_FORCE));
    assert!(d.players.iter().all(|p| !p.deck.contains(&MIRROR_FORCE)));
}

// Wave 2: Traps.

#[test]
fn time_seal_skips_the_opponents_next_draw() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, TIME_SEAL);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].hand.is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), 1, "only the next one");
}

#[test]
fn solomons_lawbook_skips_the_users_next_standby_phase() {
    let mut d = duel(&[BURNING_LAND]);
    set_trap(&mut d, 0, 0, SOLOMONS_LAWBOOK);
    activate(&mut d, BURNING_LAND, vec![]);
    pass_windows(&mut d);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 7500);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "skipped");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7500);
}

#[test]
fn chain_destruction_destroys_every_copy_in_hand_and_deck() {
    let mut d = duel(&[SILVER_FANG, SILVER_FANG]);
    set_trap(&mut d, 0, 0, CHAIN_DESTRUCTION);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    let source = CardRef::spell_trap(0, 0);
    let fang = CardRef::monster(0, zone_of(&d, 0, SILVER_FANG));
    assert_eq!(options_at(&d, source), vec![vec![fang]]);
    d.apply(Action::Activate { source, targets: vec![fang] }).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert!(d.players[0].deck.is_empty());
    assert_eq!(on_field(&d, 0, SILVER_FANG), 1, "not the one on the field");
    assert_eq!(d.players[1].deck.len(), 35, "nor the opponent's");
}

#[test]
fn dust_tornado_destroys_then_may_set_from_the_hand() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 0, 0, DUST_TORNADO);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::spell_trap(1, 0)] }).unwrap();
    pass_answering(&mut d, true);
    assert_eq!(d.players[1].graveyard, vec![MIRROR_FORCE]);
    assert!(d.players[0].hand.is_empty());
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == MYSTICAL_SPACE_TYPHOON && !f.position.is_face_up()));
}

#[test]
fn ceasefire_flips_without_flip_effects_and_burns_per_effect_monster() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CEASEFIRE);
    place(&mut d, 0, 0, LADYBUG_OF_DOOM, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpDefense));
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "no FLIP effect");
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn type_zero_magic_crusher_burns_500_per_spell_discarded() {
    let mut d = duel(&[DARK_HOLE, MIRROR_FORCE]);
    set_trap(&mut d, 0, 0, TYPE_ZERO_MAGIC_CRUSHER);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.players[0].graveyard, vec![DARK_HOLE]);
    assert!(d.players[0].spell_traps[0].is_some(), "it stays");
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "no Spell left");
}

// Wave 2: a monster tied to a card needs a zone, and turned face-down is a
// new card to it.

#[test]
fn snatch_steal_premature_burial_and_call_of_the_haunted_need_a_free_monster_zone() {
    let mut d = duel(&[SNATCH_STEAL, PREMATURE_BURIAL]);
    for z in 0..5 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    set_trap(&mut d, 0, 0, CALL_OF_THE_HAUNTED);
    let sources = [hand_ref(&d, 0, SNATCH_STEAL), hand_ref(&d, 0, PREMATURE_BURIAL), CardRef::spell_trap(0, 0)];
    for s in sources {
        assert!(options_at(&d, s).is_empty(), "{s:?} with no free zone");
    }
    d.players[0].monsters[4] = None;
    for s in sources {
        assert!(!options_at(&d, s).is_empty(), "{s:?} with a free zone");
    }
}

#[test]
fn snatch_steals_monster_turned_face_down_goes_back_and_snatch_steal_is_destroyed() {
    let mut d = duel(&[SNATCH_STEAL, DARKNESS_APPROACHES, SILVER_FANG, SILVER_FANG]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    activate(&mut d, DARKNESS_APPROACHES, vec![CardRef::monster(0, z)]);
    pass_windows(&mut d);
    assert!(d.players[0].graveyard.contains(&SNATCH_STEAL));
    assert_eq!(on_field(&d, 0, SUMMONED_SKULL), 0);
    // Back to its owner, into a free zone (from the center).
    let z = zone_of(&d, 1, SUMMONED_SKULL);
    assert_eq!(d.players[1].monsters[z].as_ref().map(|m| m.position), Some(Position::FaceDownDefense));
}

#[test]
fn premature_burials_monster_turned_face_down_stays_when_it_is_destroyed() {
    let mut d = duel(&[PREMATURE_BURIAL, DARKNESS_APPROACHES, SILVER_FANG, SILVER_FANG]);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    activate(&mut d, PREMATURE_BURIAL, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    activate(&mut d, DARKNESS_APPROACHES, vec![CardRef::monster(0, z)]);
    pass_windows(&mut d);
    assert!(d.players[0].graveyard.contains(&PREMATURE_BURIAL));
    assert_eq!(d.players[0].monsters[z].as_ref().map(|m| (m.card, m.position)), Some((SUMMONED_SKULL, Position::FaceDownDefense)));
}

#[test]
fn call_of_the_haunted_stays_when_its_monster_is_turned_face_down_and_no_longer_takes_it() {
    let mut d = duel(&[DARKNESS_APPROACHES, SILVER_FANG, SILVER_FANG]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_HAUNTED);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    pass_windows(&mut d);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    activate(&mut d, DARKNESS_APPROACHES, vec![CardRef::monster(0, z)]);
    pass_windows(&mut d);
    let call = d.players[0].spell_traps[0].as_ref().unwrap();
    assert_eq!((call.card, call.equipped_to), (CALL_OF_THE_HAUNTED, None), "stays, linked to nothing");
    d.players[0].hand.push(duel_core::pile::Card::from(MYSTICAL_SPACE_TYPHOON));
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert!(d.players[0].graveyard.contains(&CALL_OF_THE_HAUNTED));
    assert_eq!(monster(&d, 0, z), Some(SUMMONED_SKULL), "the face-down monster stays");
}

#[test]
fn magical_labyrinth_can_tribute_its_wall_with_every_zone_full() {
    let mut d = duel_with(&[MAGICAL_LABYRINTH], deck_with(WALL_SHADOW, 3));
    place(&mut d, 0, 0, LABYRINTH_WALL, Position::FaceUpDefense);
    for z in 1..5 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    let source = hand_ref(&d, 0, MAGICAL_LABYRINTH);
    assert_eq!(options_at(&d, source), vec![vec![CardRef::monster(0, 0)]], "the Wall, picked");
    activate(&mut d, MAGICAL_LABYRINTH, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    let st = (0..5).find(|&z| d.players[0].spell_traps[z].is_some()).unwrap();
    activate_at(&mut d, CardRef::spell_trap(0, st));
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(WALL_SHADOW));
}

#[test]
fn spellbinding_circle_goes_when_mirror_force_destroys_its_monster() {
    // Their Spellbinding Circle on your Mechanicalchaser in your Main
    // Phase 1, then your attack answered by their Mirror Force.
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 0, 3, MECHANICALCHASER, Position::FaceUpAttack);
    set_trap(&mut d, 1, 3, SPELLBINDING_CIRCLE);
    set_trap(&mut d, 1, 4, MIRROR_FORCE);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::NormalSummon { hand_idx: d.players[0].hand.iter().position(|&c| c == SILVER_FANG).unwrap(), tributes: vec![] }).unwrap();
    // Their window after the summon: Spellbinding Circle.
    while !matches!(d.prompt().kind, PromptKind::Window { .. }) || d.prompt().player != 1 {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 3), targets: vec![CardRef::monster(0, 3)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].spell_traps[3].as_ref().and_then(|f| f.equipped_to), d.tracked(CardRef::monster(0, 3)));
    to_phase(&mut d, Phase::Battle);
    let attacker = (0..5).find(|&z| monster(&d, 0, z) == Some(SILVER_FANG)).unwrap();
    d.apply(Action::Attack { attacker, target: AttackTarget::Direct }).unwrap();
    while !matches!(d.prompt().kind, PromptKind::Window { .. }) || d.prompt().player != 1 {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 4), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 3), None);
    assert!(d.players[1].spell_traps[3].is_none(), "Spellbinding Circle went with it");
    assert!(d.players[1].graveyard.contains(&SPELLBINDING_CIRCLE));
}

/// Their Spellbinding Circle chained to your `card` (from the hand, with
/// `targets`) onto your Mechanicalchaser; then Mirror Force answers an
/// attack. Spellbinding Circle must go with it.
fn spellbinding_then_mirror_force(card: CardId, targets: Vec<CardRef>) {
    let mut d = duel(&[card]);
    place(&mut d, 0, 3, MECHANICALCHASER, Position::FaceUpAttack);
    place(&mut d, 0, 2, HAYABUSA_KNIGHT, Position::FaceUpAttack);
    place(&mut d, 1, 3, MECHANICALCHASER, Position::FaceUpAttack);
    set_trap(&mut d, 1, 3, SPELLBINDING_CIRCLE);
    set_trap(&mut d, 1, 4, MIRROR_FORCE);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![card].into();
    activate(&mut d, card, targets);
    while !matches!(d.prompt().kind, PromptKind::Window { .. }) || d.prompt().player != 1 {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 3), targets: vec![CardRef::monster(0, 3)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].spell_traps[3].as_ref().and_then(|f| f.equipped_to), d.tracked(CardRef::monster(0, 3)), "linked in Main Phase 1");
    to_phase(&mut d, Phase::Battle);
    let target = if d.players[1].monsters.iter().any(Option::is_some) { AttackTarget::Monster(3) } else { AttackTarget::Direct };
    d.apply(Action::Attack { attacker: 2, target }).unwrap();
    while !matches!(d.prompt().kind, PromptKind::Window { .. }) || d.prompt().player != 1 {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 4), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!(!d.players[0].monsters.iter().flatten().any(|m| m.card == MECHANICALCHASER), "destroyed");
    assert!(d.players[1].spell_traps[3].is_none(), "Spellbinding Circle went with it");
}

#[test]
fn spellbinding_chained_to_limiter_removal_goes_with_its_monster() {
    spellbinding_then_mirror_force(LIMITER_REMOVAL, vec![]);
}

#[test]
fn spellbinding_chained_to_snatch_steal_goes_with_its_monster() {
    spellbinding_then_mirror_force(SNATCH_STEAL, vec![CardRef::monster(1, 3)]);
}

// Wave 3.

/// Pass until `p` is offered a window for what just happened.
fn to_happened_window(d: &mut Duel, p: PlayerId) {
    while !(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Happened { .. } }) && d.prompt().player == p) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Player 0's turn 3 Battle Phase, with `mine` on their field and their
/// opponent's `traps` Set.
fn battle_with(mine: &[(usize, CardId)], theirs: &[(usize, CardId)], traps: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    for &(z, id) in mine {
        place(&mut d, 0, z, id, Position::FaceUpAttack);
    }
    for &(z, id) in theirs {
        place(&mut d, 1, z, id, Position::FaceUpAttack);
    }
    for (z, &id) in traps.iter().enumerate() {
        set_trap(&mut d, 1, z, id);
    }
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    d
}

#[test]
fn numinous_healer_answers_damage_taken() {
    let mut d = battle_with(&[(0, SILVER_FANG)], &[], &[NUMINOUS_HEALER]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    to_happened_window(&mut d, 1);
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1200 + 1000);
}

#[test]
fn attack_and_receive_answers_damage_taken() {
    let mut d = battle_with(&[(0, SILVER_FANG)], &[], &[ATTACK_AND_RECEIVE]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    to_happened_window(&mut d, 1);
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 700);
}

#[test]
fn numinous_healer_waits_for_damage() {
    let d = battle_with(&[(0, SILVER_FANG)], &[], &[NUMINOUS_HEALER]);
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty());
}

#[test]
fn michizure_destroys_a_monster_when_yours_goes_to_the_gy() {
    let mut d = battle_with(&[(0, SUMMONED_SKULL)], &[(0, SILVER_FANG)], &[MICHIZURE]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    to_happened_window(&mut d, 1);
    let opts = options_at(&d, CardRef::spell_trap(1, 0));
    assert_eq!(opts, vec![vec![CardRef::monster(0, 0)]], "the monster on the field");
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: opts[0].clone() }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert!(d.players[0].graveyard.contains(&SUMMONED_SKULL));
}

/// Their Set Spell (or Trap) destroyed by your Mystical Space Typhoon,
/// with their `trap` Set and your Mirror Force Set.
fn destroyed_by_mst(theirs: CardId, trap: CardId) -> Duel {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 1, 0, trap);
    set_trap(&mut d, 1, 1, theirs);
    set_trap(&mut d, 0, 2, MIRROR_FORCE);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![MYSTICAL_SPACE_TYPHOON].into();
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(1, 1)]);
    d
}

#[test]
fn gust_answers_your_spell_destroyed_by_the_opponent() {
    let mut d = destroyed_by_mst(DARK_HOLE, GUST);
    to_happened_window(&mut d, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::spell_trap(0, 2)] }).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].graveyard.contains(&MIRROR_FORCE));
}

#[test]
fn gust_ignores_a_destroyed_trap_and_driving_snow_answers_it() {
    let mut d = destroyed_by_mst(MIRROR_FORCE, GUST);
    pass_windows(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty(), "Gust: no Spell was destroyed");
    let mut d = destroyed_by_mst(MIRROR_FORCE, DRIVING_SNOW);
    to_happened_window(&mut d, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::spell_trap(0, 2)] }).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].graveyard.contains(&MIRROR_FORCE));
}

#[test]
fn electric_snake_and_minar_answer_a_discard_by_the_opponent() {
    for (card, lp, hand) in [(ELECTRIC_SNAKE, 7000, 2), (MINAR, 6000, 0)] {
        let mut d = duel(&[CONFISCATION]);
        d.players[1].hand = vec![card].into();
        activate(&mut d, CONFISCATION, vec![]);
        run(&mut d);
        assert!(d.players[1].graveyard.contains(&card));
        assert_eq!(d.players[0].lp, lp, "{card}");
        assert_eq!(d.players[1].hand.len(), hand, "{card}");
    }
}

#[test]
fn ameba_and_griggle_answer_their_control_taken() {
    for (card, lps) in [(AMEBA, [6000, 8000]), (GRIGGLE, [8000, 11000])] {
        let mut d = duel(&[SNATCH_STEAL]);
        place(&mut d, 1, 0, card, Position::FaceUpAttack);
        activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
        run(&mut d);
        assert_eq!(on_field(&d, 0, card), 1, "taken");
        assert_eq!([d.players[0].lp, d.players[1].lp], lps, "{card}");
    }
}

#[test]
fn solemn_wishes_gains_for_each_draw() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(SOLEMN_WISHES, Position::FaceUpAttack, 0));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "their draw");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 8500);
}

#[test]
fn gearfried_destroys_an_equip_card() {
    let mut d = duel(&[AXE_OF_DESPAIR]);
    place(&mut d, 0, 0, GEARFRIED, Position::FaceUpAttack);
    activate(&mut d, AXE_OF_DESPAIR, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    // Gearfried's trigger destroys it...
    let gearfried = CardRef::monster(0, 0);
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: gearfried });
    let targets = options_at(&d, gearfried).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source: gearfried, targets }).unwrap();
    // ...and the Axe's own "Tribute 1 monster to go back" is turned down.
    pass_answering(&mut d, false);
    assert!(d.players[0].graveyard.contains(&AXE_OF_DESPAIR));
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.card), Some(GEARFRIED));
}

#[test]
fn dark_zebra_alone_goes_to_defense_and_stays() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ZEBRA, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpDefense));
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
    // Not alone: it stays in Attack Position.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ZEBRA, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpAttack));
}

#[test]
fn infinite_dismissal_destroys_low_level_monsters_summoned_this_turn() {
    let mut d = duel(&[LADYBUG_OF_DOOM]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(INFINITE_DISMISSAL, Position::FaceUpAttack, 0));
    place(&mut d, 0, 1, BITE_SHOES, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].graveyard.contains(&LADYBUG_OF_DOOM));
    assert_eq!(monster(&d, 0, 1), Some(BITE_SHOES), "not summoned this turn");
}

#[test]
fn shadow_of_eyes_flips_a_set_monster_without_its_flip_effect() {
    let mut d = duel(&[MAN_EATER_BUG]);
    set_trap(&mut d, 1, 0, SHADOW_OF_EYES);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![MAN_EATER_BUG].into();
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    to_happened_window(&mut d, 1);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(MAN_EATER_BUG)).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::monster(0, z)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].monsters[z].as_ref().map(|m| m.position), Some(Position::FaceUpAttack));
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "no FLIP effect");
    assert_eq!(monster(&d, 1, 1), Some(SILVER_FANG));
}

// Wave 4.

fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

#[test]
fn jinzo_stops_traps_and_negates_them() {
    let mut d = battle_with(&[(0, JINZO)], &[], &[MIRROR_FORCE]);
    face_up_st(&mut d, 1, 1, GRAVITY_BIND);
    assert!(attackers(&d).contains(&0), "Gravity Bind is negated");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty(), "no Mirror Force");
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2400);
}

#[test]
fn imperial_order_negates_spells_and_costs_700_each_standby() {
    let mut d = duel(&[UPSTART_GOBLIN]);
    face_up_st(&mut d, 1, 0, IMPERIAL_ORDER);
    activate(&mut d, UPSTART_GOBLIN, vec![]);
    pass_windows(&mut d);
    assert!(d.players[0].hand.is_empty(), "no draw");
    assert_eq!(d.players[1].lp, 8000, "no LP gained");
    assert!(d.players[0].graveyard.contains(&UPSTART_GOBLIN));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn mystic_probe_negates_a_continuous_spell_this_turn() {
    let mut d = duel(&[MESSENGER_OF_PEACE]);
    set_trap(&mut d, 1, 0, MYSTIC_PROBE);
    activate(&mut d, MESSENGER_OF_PEACE, vec![]);
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    let z = (0..5).find(|&z| d.players[0].spell_traps[z].as_ref().is_some_and(|f| f.card == MESSENGER_OF_PEACE)).expect("it stays");
    assert!(d.negated_at(CardRef::spell_trap(0, z)));
    next_turn(&mut d, Phase::Main1);
    assert!(!d.negated_at(CardRef::spell_trap(0, z)), "this turn only");
}

#[test]
fn armored_glass_negates_equips_this_turn() {
    let mut d = duel(&[AXE_OF_DESPAIR]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, ARMORED_GLASS);
    activate(&mut d, AXE_OF_DESPAIR, vec![CardRef::monster(0, 0)]);
    to_happened_window(&mut d, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
}

#[test]
fn light_of_intervention_turns_a_set_into_a_face_up_defense_summon() {
    let mut d = duel(&[MAN_EATER_BUG]);
    face_up_st(&mut d, 1, 0, LIGHT_OF_INTERVENTION);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    pass_windows(&mut d);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(MAN_EATER_BUG)).unwrap();
    assert_eq!(d.players[0].monsters[z].as_ref().map(|m| m.position), Some(Position::FaceUpDefense));
    assert_eq!(monster(&d, 1, 1), Some(SILVER_FANG), "no FLIP effect");
}

#[test]
fn banisher_of_the_light_banishes_what_would_go_to_the_gy() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    place(&mut d, 0, 0, BANISHER_OF_THE_LIGHT, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert!(d.players[1].banished.contains(&MIRROR_FORCE));
    assert!(d.players[0].banished.contains(&MYSTICAL_SPACE_TYPHOON));
    assert!(d.players[0].graveyard.is_empty() && d.players[1].graveyard.is_empty());
}

#[test]
fn curse_of_fiend_switches_positions_in_your_standby_phase_only() {
    let mut d = duel(&[CURSE_OF_FIEND]);
    assert!(options_at(&d, hand_ref(&d, 0, CURSE_OF_FIEND)).is_empty(), "not in the Main Phase");
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, MECHANICALCHASER, Position::FaceUpDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Standby);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == CURSE_OF_FIEND).count(), 1);
    activate(&mut d, CURSE_OF_FIEND, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpDefense));
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpAttack));
    to_phase(&mut d, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
}

#[test]
fn cold_wave_stops_spells_and_traps_till_your_next_turn() {
    let mut d = duel(&[COLD_WAVE, MYSTICAL_SPACE_TYPHOON, SILVER_FANG]);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, COLD_WAVE, vec![]);
    pass_windows(&mut d);
    let st = |d: &Duel| d.legal_actions().into_iter().any(|a| matches!(a, Action::SetSpellTrap { .. } | Action::Activate { .. }));
    assert!(!st(&d), "no Spell/Trap now");
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![MYSTICAL_SPACE_TYPHOON].into();
    assert!(!st(&d), "nor in their turn");
    next_turn(&mut d, Phase::Main1);
    assert!(st(&d), "your next turn");
}

#[test]
fn cold_wave_only_at_the_start_of_main_phase_1() {
    let mut d = duel(&[COLD_WAVE, SILVER_FANG]);
    d.apply(Action::NormalSummon { hand_idx: 1, tributes: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!(options_at(&d, hand_ref(&d, 0, COLD_WAVE)).is_empty());
}

// Wave 5.

#[test]
fn hiros_shadow_scout_discards_the_spells_drawn() {
    let mut d = duel(&[]);
    d.players[1].deck.extend([SILVER_FANG, UPSTART_GOBLIN, MYSTICAL_SPACE_TYPHOON].map(duel_core::pile::Card::from));
    place(&mut d, 0, 0, HIROS_SHADOW_SCOUT, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].hand, vec![SILVER_FANG]);
    assert!(d.players[1].graveyard.contains(&UPSTART_GOBLIN) && d.players[1].graveyard.contains(&MYSTICAL_SPACE_TYPHOON));
}

#[test]
fn invader_of_the_throne_switches_control_outside_the_battle_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, INVADER_OF_THE_THRONE, Position::FaceDownDefense);
    place(&mut d, 1, 2, MECHANICALCHASER, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(MECHANICALCHASER));
    assert_eq!(monster(&d, 1, 2), Some(INVADER_OF_THE_THRONE));
}

#[test]
fn delinquent_duo_discards_one_at_random_and_one_they_choose() {
    let mut d = duel(&[DELINQUENT_DUO]);
    d.players[1].hand = vec![SILVER_FANG, MECHANICALCHASER, UPSTART_GOBLIN].into();
    activate(&mut d, DELINQUENT_DUO, vec![]);
    let mut picker = None;
    loop {
        match d.prompt().kind {
            PromptKind::Pick { .. } => {
                picker = Some(d.prompt().player);
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(picker, Some(1), "they choose the second");
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn painful_choice_adds_the_card_they_pick_and_sends_the_rest() {
    let five = [UPSTART_GOBLIN, MYSTICAL_SPACE_TYPHOON, GIANT_TRUNADE, TOLL, SNAKE_FANG];
    let mut d = duel(&[PAINFUL_CHOICE]);
    // The 5 first in the Deck (set after it was shuffled), picked in order.
    let mut deck = five.to_vec();
    deck.extend(vec![SILVER_FANG; 35]);
    d.players[0].deck = deck.into();
    activate(&mut d, PAINFUL_CHOICE, vec![]);
    loop {
        match d.prompt().kind {
            // They pick the last of the 5 (the others leave the Deck before it).
            PromptKind::Pick { .. } if d.prompt().player == 1 => {
                let last = d.pick_options().into_iter().max_by_key(|r| r.idx).unwrap();
                d.apply(Action::Pick { card: last }).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(d.players[0].hand, vec![SNAKE_FANG]);
    for c in &five[..4] {
        assert!(d.players[0].graveyard.contains(c));
    }
    assert_eq!(d.players[0].deck.len(), 35);
}

#[test]
fn revealed_hands() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CEREMONIAL_BELL, Position::FaceUpDefense);
    assert!(d.hand_revealed(0) && d.hand_revealed(1));
    let mut d = duel(&[]);
    face_up_st(&mut d, 1, 0, RESPECT_PLAY);
    assert!(d.hand_revealed(0) && !d.hand_revealed(1), "the turn player's");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, THE_EYE_OF_TRUTH);
    assert!(!d.hand_revealed(0) && d.hand_revealed(1));
}

#[test]
fn the_eye_of_truth_gives_1000_for_a_spell_in_their_hand() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, THE_EYE_OF_TRUTH);
    d.players[1].hand = vec![UPSTART_GOBLIN].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn the_shallow_grave_sets_a_monster_from_each_gy() {
    let mut d = duel(&[THE_SHALLOW_GRAVE]);
    d.players[0].graveyard = vec![SILVER_FANG].into();
    d.players[1].graveyard = vec![MECHANICALCHASER].into();
    activate(&mut d, THE_SHALLOW_GRAVE, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    let set = |d: &Duel, p: PlayerId, id: CardId| d.players[p].monsters.iter().flatten().any(|m| m.card == id && m.position == Position::FaceDownDefense);
    assert!(set(&d, 0, SILVER_FANG));
    assert!(set(&d, 1, MECHANICALCHASER));
}

#[test]
fn inspection_pays_500_to_look_in_their_standby_phase() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, INSPECTION);
    d.players[1].hand = vec![SILVER_FANG].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7500);
}

#[test]
fn appropriate_draws_2_when_they_draw_outside_the_draw_phase() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, APPROPRIATE);
    next_turn(&mut d, Phase::Main1);
    assert!(d.prompt().player == 1);
    assert_eq!(d.players[0].hand.len(), 0, "their Draw Phase's draw isn't answered");
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    to_happened_window(&mut d, 0);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 0, "activating it draws nothing");
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn gamble_draws_to_5_or_skips_your_next_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GAMBLE);
    d.players[1].hand = vec![SILVER_FANG; 6].into();
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    d.apply(Action::CallCoin { heads: true }).unwrap();
    pass_windows(&mut d);
    if d.players[0].hand.len() != 5 {
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.turn_player, 1);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.turn_player, 1, "your turn was skipped");
    }
}

#[test]
fn drill_bug_puts_parasite_paracide_on_top() {
    let mut d = battle_with(&[(0, DRILL_BUG)], &[], &[]);
    d.players[0].deck.insert(0, duel_core::pile::Card::from(PARASITE_PARACIDE));
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1100);
    assert_eq!(d.players[0].deck.last(), Some(&PARASITE_PARACIDE));
}

// Wave 6.

#[test]
fn goblin_attack_force_goes_to_defense_and_stays_till_your_next_turn_ends() {
    let mut d = battle_with(&[(0, GOBLIN_ATTACK_FORCE)], &[], &[]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|m| m.position), Some(Position::FaceUpDefense));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }), "not in your next turn");
}

#[test]
fn vampire_baby_summons_the_monster_it_destroyed() {
    let mut d = battle_with(&[(0, VAMPIRE_BABY)], &[(0, BITE_SHOES)], &[]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(d.players[1].graveyard.contains(&BITE_SHOES));
    to_phase(&mut d, Phase::Main2);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == BITE_SHOES));
}

#[test]
fn sword_hunter_equips_the_monsters_it_destroyed() {
    let mut d = battle_with(&[(0, SWORD_HUNTER)], &[(0, SILVER_FANG)], &[]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == SILVER_FANG && f.equipped_to == d.tracked(CardRef::monster(0, 0))));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2650);
}

/// Relinquished on the field, Summoned Skull equipped to it.
fn relinquished_with_skull(theirs: CardId) -> Duel {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, RELINQUISHED, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, theirs, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let targets = vec![CardRef::monster(1, 0)];
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets }).unwrap();
    pass_windows(&mut d);
    d
}

#[test]
fn relinquished_takes_a_monster_and_its_atk() {
    let d = relinquished_with_skull(SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2500);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "max. 1");
}

#[test]
fn relinquished_loses_the_equipped_monster_instead() {
    let mut d = relinquished_with_skull(SUMMONED_SKULL);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(RELINQUISHED));
    assert!(d.players[0].spell_traps.iter().flatten().next().is_none());
    assert_eq!(d.players[1].graveyard.iter().filter(|&&c| c == SUMMONED_SKULL).count(), 2);
}

#[test]
fn relinquished_deals_the_battle_damage_it_takes() {
    let mut d = relinquished_with_skull(BLUE_EYES);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn thousand_eyes_restrict_stops_other_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THOUSAND_EYES_RESTRICT, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 1 }));
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![0]);
}

// Wave 7.

/// Declare the option named `label` at the prompt.
fn declare(d: &mut Duel, label: &str) {
    let (_, options) = d.declare_options().expect("a declaration");
    let index = options.iter().position(|o| o == label).expect("an option") as u8;
    d.apply(Action::Declare { index }).unwrap();
}

#[test]
fn dna_surgery_makes_every_face_up_monster_the_declared_type() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DNA_SURGERY);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, MECHANICALCHASER, Position::FaceDownDefense);
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }));
    declare(&mut d, "dragon");
    pass_windows(&mut d);
    assert_eq!(d.races_of(CardRef::monster(0, 0)), vec!["dragon".to_string()]);
    assert_ne!(d.races_of(CardRef::monster(1, 0)), vec!["dragon".to_string()], "face-down: as printed");
}

#[test]
fn the_regulation_of_tribe_stops_the_declared_type_attacking() {
    let mut d = duel(&[]);
    set_trap(&mut d, 1, 0, THE_REGULATION_OF_TRIBE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, MECHANICALCHASER, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    pass_windows(&mut d);
    declare(&mut d, "beast");
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attackers(&d), vec![1]);
}

#[test]
fn seven_completed_gives_700_atk_or_def() {
    let mut d = duel(&[SEVEN_COMPLETED]);
    place(&mut d, 0, 0, MECHANICALCHASER, Position::FaceUpAttack);
    activate(&mut d, SEVEN_COMPLETED, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    declare(&mut d, "DEF");
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1850);
    assert_eq!(d.def(CardRef::monster(0, 0)), d.base_def(CardRef::monster(0, 0)) + 700);
}

#[test]
fn megamorph_doubles_or_halves_by_lp() {
    let mut d = duel(&[MEGAMORPH]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, MEGAMORPH, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200, "equal LP");
    d.players[0].lp = 4000;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
    d.players[0].lp = 9000;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 600);
}

#[test]
fn skull_invitation_burns_each_card_sent_to_the_gy() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    face_up_st(&mut d, 0, 1, SKULL_INVITATION);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7700, "Mirror Force");
    assert_eq!(d.players[0].lp, 7700, "Mystical Space Typhoon");
}

#[test]
fn umi_keeps_deepsea_warrior_from_spells() {
    let mut d = duel(&[DARK_HOLE]);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    place(&mut d, 1, 0, DEEPSEA_WARRIOR, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1600, "not Umi's boost either");
    activate(&mut d, DARK_HOLE, vec![]);
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(DEEPSEA_WARRIOR));
    assert_eq!(monster(&d, 1, 1), None);
}

#[test]
fn the_legendary_fisherman_cant_be_attacked_with_umi() {
    let mut d = battle_with(&[(0, SILVER_FANG)], &[(0, THE_LEGENDARY_FISHERMAN)], &[]);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    let targets: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Attack { .. })).collect();
    assert_eq!(targets, vec![Action::Attack { attacker: 0, target: AttackTarget::Direct }]);
}

// Wave 8.

#[test]
fn insect_imitation_tributes_only_what_has_an_insect_one_level_up() {
    let mut d = duel_with(&[INSECT_IMITATION], deck_with(NEO_BUG, 2));
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack); // Level 3
    place(&mut d, 0, 1, BATTLE_OX_8, Position::FaceUpAttack); // Level 4: no Level 5 Insect
    let source = hand_ref(&d, 0, INSECT_IMITATION);
    assert_eq!(options_at(&d, source), vec![vec![CardRef::monster(0, 0)]]);
    activate(&mut d, INSECT_IMITATION, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(on_field(&d, 0, NEO_BUG), 1);
}

#[test]
fn earthshaker_lets_the_opponent_pick_one_of_two_attributes() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack); // EARTH
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack); // EARTH
    place(&mut d, 1, 1, MECHANICALCHASER, Position::FaceUpAttack); // DARK
    // A Trap: Set first.
    set_trap(&mut d, 0, 0, EARTHSHAKER);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    declare(&mut d, "earth");
    declare(&mut d, "dark");
    assert_eq!(d.prompt().player, 1);
    assert_eq!(d.declare_options().unwrap().1, ["earth".to_string(), "dark".to_string()]);
    declare(&mut d, "dark");
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 1), None);
    assert_eq!(monster(&d, 1, 0), Some(BATTLE_OX_8));
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
}

#[test]
fn lightforce_sword_returns_the_card_at_their_4th_standby() {
    let mut d = duel(&[]);
    d.players[1].hand = vec![BATTLE_OX_8].into();
    // A Trap: Set first.
    set_trap(&mut d, 0, 0, LIGHTFORCE_SWORD);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].banished, vec![BATTLE_OX_8]);
    for _ in 0..6 {
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!(d.turn, 7);
    assert_eq!(d.players[1].banished, vec![BATTLE_OX_8], "3 of their Standby Phases");
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].banished.is_empty());
    assert!(d.players[1].hand.contains(&BATTLE_OX_8));
}

#[test]
fn mirror_wall_halves_an_attacker() {
    let mut d = battle_with(&[(0, BATTLE_OX_8)], &[], &[]);
    face_up_st(&mut d, 1, 0, MIRROR_WALL);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 850);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 850);
    d.players[1].spell_traps[0] = None;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700, "Mirror Wall gone");
}

#[test]
fn dimensionhole_banishes_till_your_next_standby_and_keeps_the_zone() {
    let mut d = duel(&[DIMENSIONHOLE]);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpDefense);
    activate(&mut d, DIMENSIONHOLE, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 2), None);
    assert_eq!(d.players[0].free_monster_zones(), 4);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, 2), Some(SILVER_FANG));
    assert_eq!(d.players[0].monsters[2].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.players[0].locked, 0);
}

#[test]
fn cyber_jar_summons_the_revealed_monsters_and_hands_the_rest() {
    let mut d = duel(&[]);
    // The top 5 of each Deck (its end): 3 Silver Fangs and 2 Dark Holes
    // (the Decks are shuffled as the duel starts).
    for p in 0..2 {
        let deck = &mut d.players[p].deck;
        let n = deck.len();
        deck.truncate(n - 5);
        deck.extend([SILVER_FANG, DARK_HOLE, SILVER_FANG, DARK_HOLE, SILVER_FANG].map(duel_core::pile::Card::from));
    }
    place(&mut d, 0, 0, CYBER_JAR, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    for p in 0..2 {
        assert_eq!(on_field(&d, p, SILVER_FANG), 3, "player {p}");
        assert_eq!(d.players[p].hand.iter().filter(|&&c| c == DARK_HOLE).count(), 2, "player {p}");
    }
    assert_eq!(on_field(&d, 1, BATTLE_OX_8), 0);
    assert_eq!(on_field(&d, 0, CYBER_JAR), 0);
}

#[test]
fn spear_cretin_revives_one_monster_each_once_flipped() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, SPEAR_CRETIN, Position::FaceDownDefense);
    d.players[1].graveyard = vec![BATTLE_OX_8].into();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(on_field(&d, 1, BATTLE_OX_8), 1);
    assert_eq!(on_field(&d, 0, SPEAR_CRETIN), 1, "its own GY's one monster: itself");
}

#[test]
fn magic_drain_negates_unless_they_discard_a_spell() {
    for discard in [false, true] {
        let mut d = duel(&[DARK_HOLE, MYSTICAL_SPACE_TYPHOON]);
        place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
        set_trap(&mut d, 1, 1, MAGIC_DRAIN);
        activate(&mut d, DARK_HOLE, vec![]);
        activate_at(&mut d, CardRef::spell_trap(1, 1));
        pass_answering(&mut d, discard);
        assert_eq!(monster(&d, 1, 0).is_none(), discard, "Dark Hole resolved: {discard}");
        assert_eq!(d.players[0].graveyard.contains(&MYSTICAL_SPACE_TYPHOON), discard);
    }
}

#[test]
fn penguin_knight_waits_for_an_opponents_mill() {
    let d = duel(&[]);
    let id = d.card(PENGUIN_KNIGHT).unwrap();
    assert!(id.effects.iter().any(|e| e.trigger == duel_core::effects::Trigger::MilledByOpp));
}

// Wave 9.

#[test]
fn chain_energy_charges_500_for_each_card_from_the_hand() {
    let mut d = duel(&[SILVER_FANG]);
    face_up_st(&mut d, 1, 0, CHAIN_ENERGY);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.players[0].lp, 7500);
    let mut d = duel(&[SILVER_FANG]);
    face_up_st(&mut d, 1, 0, CHAIN_ENERGY);
    d.players[0].lp = 400;
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

#[test]
fn kotodama_destroys_a_newcomer_with_the_same_name() {
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 1, 0, KOTODAMA, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    // The duel goes on a while with both there, so the Silver Fang is the
    // one already on the field (placed together, both would go).
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let hand_idx = d.players[0].hand.iter().position(|&c| c == SILVER_FANG).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(on_field(&d, 0, SILVER_FANG), 1);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG), "the one already there stays");
}

#[test]
fn tailor_of_the_fickle_moves_an_equip_card() {
    let mut d = duel(&[TAILOR_OF_THE_FICKLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    let mut axe = FieldCard::new(AXE_OF_DESPAIR, Position::FaceUpAttack, 0);
    axe.equipped_to = d.tracked(CardRef::monster(1, 0));
    axe.script_equip = [1000, 0];
    d.players[1].spell_traps[0] = Some(axe);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2700);
    activate(&mut d, TAILOR_OF_THE_FICKLE, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].spell_traps[0].as_ref().unwrap().equipped_to, d.tracked(CardRef::monster(0, 0)));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1700);
}

#[test]
fn fairys_hand_mirror_moves_a_spells_target() {
    let mut d = duel(&[AXE_OF_DESPAIR]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    set_trap(&mut d, 1, 1, FAIRYS_HAND_MIRROR);
    activate(&mut d, AXE_OF_DESPAIR, vec![CardRef::monster(0, 0)]);
    activate_at(&mut d, CardRef::spell_trap(1, 1));
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2700);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200);
}

#[test]
fn shift_moves_an_attack_to_another_monster() {
    let mut d = battle_with(&[(0, SILVER_FANG)], &[(0, BATTLE_OX_8), (1, MECHANICALCHASER)], &[SHIFT]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), None, "Silver Fang ran into Mechanicalchaser");
    assert_eq!(d.players[0].lp, 8000 - 650);
    assert_eq!(monster(&d, 1, 0), Some(BATTLE_OX_8));
}

#[test]
fn jigen_bakudan_tributes_itself_to_burn_half_your_monsters_atk() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, JIGEN_BAKUDAN, Position::FaceDownDefense);
    place(&mut d, 0, 1, BATTLE_OX_8, Position::FaceUpAttack);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 8000 - (1700 + 1200) / 2);
    assert_eq!((0..3).filter(|&z| monster(&d, 0, z).is_some()).count(), 0);
}

#[test]
fn major_riot_answers_a_bounce_with_face_down_summons() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    d.players[0].hand = vec![BATTLE_OX_8].into();
    d.players[1].hand = vec![SILVER_FANG].into();
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX_8, Position::FaceUpAttack);
    place(&mut d, 1, 0, HANE_HANE_9, Position::FaceDownDefense);
    set_trap(&mut d, 0, 0, MAJOR_RIOT);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    while !matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Activate { source: CardRef::monster(1, 0), targets: vec![CardRef::monster(0, 0)] }).unwrap();
    for _ in 0..10 {
        if !options_at(&d, CardRef::spell_trap(0, 0)).is_empty() {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    for p in 0..2 {
        let down: Vec<Position> = (0..5).filter_map(|z| d.players[p].monsters[z].as_ref().map(|m| m.position)).collect();
        assert_eq!(down, vec![Position::FaceDownDefense], "player {p}");
    }
}

// Wave 10: the Toons.

/// The attacks the monster in zone `z` may declare.
fn attack_targets_of(d: &Duel, z: usize) -> Vec<AttackTarget> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, target } if attacker == z => Some(target),
            _ => None,
        })
        .collect()
}

#[test]
fn toon_world_costs_1000_lp() {
    let mut d = duel(&[TOON_WORLD]);
    activate(&mut d, TOON_WORLD, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == TOON_WORLD));
}

#[test]
fn a_toon_is_summoned_by_its_procedure_and_cant_attack_that_turn() {
    let mut d = duel(&[TOON_MERMAID, TOON_SUMMONED_SKULL]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    let mermaid = hand_ref(&d, 0, TOON_MERMAID);
    assert!(options_at(&d, mermaid).is_empty(), "no Toon World");
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == mermaid.idx)));
    face_up_st(&mut d, 0, 0, TOON_WORLD);
    let skull = hand_ref(&d, 0, TOON_SUMMONED_SKULL);
    assert_eq!(options_at(&d, skull), vec![vec![CardRef::monster(0, 0)]]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let mermaid = hand_ref(&d, 0, TOON_MERMAID);
    d.apply(Action::Activate { source: mermaid, targets: vec![] }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    pass_windows(&mut d);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(TOON_MERMAID)).expect("summoned");
    to_phase(&mut d, Phase::Battle);
    assert!(!attackers(&d).contains(&z));
}

#[test]
fn a_toon_attacks_directly_for_500_lp_unless_they_have_a_toon() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MERMAID, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(attack_targets_of(&d, 0), vec![AttackTarget::Direct, AttackTarget::Monster(0)]);
    place(&mut d, 1, 1, TOON_MERMAID, Position::FaceUpAttack);
    assert_eq!(attack_targets_of(&d, 0), vec![AttackTarget::Monster(1)]);
    d.players[1].monsters[1] = None;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[1].lp, 8000 - 1400);
}

#[test]
fn toons_are_destroyed_with_toon_world() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    face_up_st(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MERMAID, Position::FaceUpAttack);
    place(&mut d, 0, 1, BLUE_EYES_TOON_DRAGON, Position::FaceUpAttack);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 0, 1), None);
    assert_eq!(monster(&d, 0, 2), Some(SILVER_FANG));
    assert!(d.card(MANGA_RYU_RAN).is_some());
}

// Wave 11.

#[test]
fn kiseitai_becomes_an_equip_on_its_attacker_and_drains_lp() {
    let mut d = battle_with(&[(0, BATTLE_OX_8)], &[], &[]);
    place(&mut d, 1, 0, KISEITAI, Position::FaceDownDefense);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    let st = d.players[1].spell_traps.iter().flatten().find(|f| f.card == KISEITAI).expect("an equip");
    assert_eq!(st.equipped_to, d.tracked(CardRef::monster(0, 0)));
    assert_eq!(monster(&d, 0, 0), Some(BATTLE_OX_8), "no damage calculation");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 8000 + 850);
}

#[test]
fn morphing_jar_2_shuffles_and_excavates_as_many_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MORPHING_JAR_2, Position::FaceDownDefense);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    let down = |p: PlayerId| d.players[p].monsters.iter().flatten().filter(|m| m.position == Position::FaceDownDefense).count();
    assert_eq!(down(0), 2);
    assert_eq!(down(1), 1);
}

#[test]
fn weather_report_destroys_swords_for_a_second_battle_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WEATHER_REPORT, Position::FaceDownDefense);
    place(&mut d, 0, 1, BATTLE_OX_8, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    face_up_st(&mut d, 1, 0, SWORDS_OF_REVEALING_LIGHT_11);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(d.players[1].spell_traps[0].is_none());
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert_eq!(d.phase, Phase::Battle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2 * 1700);
}

#[test]
fn ground_collapse_locks_two_empty_zones() {
    let mut d = duel(&[GROUND_COLLAPSE, SILVER_FANG]);
    place(&mut d, 0, 0, BATTLE_OX_8, Position::FaceUpAttack);
    activate(&mut d, GROUND_COLLAPSE, vec![]);
    pass_windows(&mut d);
    let (_, options) = d.declare_options().unwrap();
    assert_eq!(options.len(), 9, "not the occupied zone");
    declare(&mut d, "Opponent's Monster Zone 1");
    declare(&mut d, "Your Monster Zone 2");
    pass_windows(&mut d);
    assert_eq!(d.players[1].locked, 1);
    assert_eq!(d.players[0].locked, 1 << 1);
    assert_eq!(d.players[0].free_monster_zones(), 3);
}

// Wave 12.

#[test]
fn parasite_paracide_goes_into_their_deck_and_bites_when_drawn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PARASITE_PARACIDE, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    let before = d.players[1].deck.len();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].deck.len(), before + 1);
    // On top, for their next draw.
    let i = d.players[1].deck.iter().position(|&c| c == PARASITE_PARACIDE).unwrap();
    let c = d.players[1].deck.remove(i);
    d.players[1].deck.push(duel_core::pile::Card::from(c));
    next_turn(&mut d, Phase::Main1);
    let z = (0..5).find(|&z| monster(&d, 1, z) == Some(PARASITE_PARACIDE)).expect("summoned to their side");
    let m = d.players[1].monsters[z].as_ref().unwrap();
    assert_eq!(m.position, Position::FaceUpDefense);
    assert_eq!(m.owner, Some(0));
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.races_of(CardRef::monster(1, 0)), vec!["insect".to_string()]);
}

#[test]
fn forced_requisition_makes_them_discard_as_many() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED_12, SILVER_FANG]);
    face_up_st(&mut d, 0, 0, FORCED_REQUISITION);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    d.players[1].hand = vec![SILVER_FANG, BATTLE_OX_8].into();
    let fang = hand_ref(&d, 0, SILVER_FANG);
    activate(&mut d, TRIBUTE_TO_THE_DOOMED_12, vec![fang, CardRef::monster(1, 0)]);
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(monster(&d, 1, 0), None);
}

#[test]
fn graverobber_lends_a_spell_for_2000_damage() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GRAVEROBBER);
    d.players[1].graveyard = vec![DARK_HOLE].into();
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand, vec![DARK_HOLE]);
    activate(&mut d, DARK_HOLE, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].graveyard.contains(&DARK_HOLE), "back to its owner's GY");
    assert!(!d.players[0].graveyard.contains(&DARK_HOLE));
}

#[test]
fn graverobbers_card_goes_back_at_the_end_of_the_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GRAVEROBBER);
    d.players[1].graveyard = vec![DARK_HOLE].into();
    activate_at(&mut d, CardRef::spell_trap(0, 0));
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.players[0].hand.contains(&DARK_HOLE));
    assert!(d.players[1].graveyard.contains(&DARK_HOLE));
    assert_eq!(d.players[0].lp, 8000);
}

// Wave 13.

#[test]
fn prohibition_stops_the_declared_name_but_not_whats_on_the_field() {
    let mut d = duel(&[PROHIBITION, BATTLE_OX_8, DARK_HOLE]);
    place(&mut d, 0, 0, BATTLE_OX_8, Position::FaceUpAttack);
    activate(&mut d, PROHIBITION, vec![]);
    pass_windows(&mut d);
    assert!(d.declare_options().is_some_and(|(k, _)| k == duel_core::engine::DeclareKind::Name));
    assert!(d.legal_actions().contains(&Action::DeclareName { card: BATTLE_OX_8 }));
    d.apply(Action::DeclareName { card: BATTLE_OX_8 }).unwrap();
    pass_windows(&mut d);
    let ox = hand_ref(&d, 0, BATTLE_OX_8);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } if *hand_idx == ox.idx)));
    // Dark Hole wasn't declared.
    let hole = hand_ref(&d, 0, DARK_HOLE);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == hole)));
    // The one on the field still attacks (next turn: the first has no
    // Battle Phase).
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));
}

#[test]
fn magical_hats_hides_a_monster_among_two_spells_till_the_battle_phase_ends() {
    let mut d = battle_with(&[(0, BATTLE_OX_8)], &[(0, SILVER_FANG)], &[MAGICAL_HATS]);
    d.players[1].deck.extend([DARK_HOLE, DARK_HOLE].map(duel_core::pile::Card::from));
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    while d.prompt().player != 1 && matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    while matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
        d.apply(pick).unwrap();
    }
    let hats = d.players[1].monsters.iter().flatten().filter(|m| m.hat).count();
    assert_eq!(hats, 2);
    assert_eq!(d.players[1].monsters.iter().flatten().filter(|m| m.position == Position::FaceDownDefense).count(), 3);
    // Their monsters changed: the attack may be replayed. It isn't.
    assert!(matches!(d.prompt().kind, PromptKind::Replay { .. }), "{:?}", d.prompt());
    d.apply(Action::Pass).unwrap();
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[1].monsters.iter().flatten().filter(|m| m.hat).count(), 0);
    assert_eq!(d.players[1].graveyard.iter().filter(|&&c| c == DARK_HOLE).count(), 2);
}

/// The user's ruling: face-down, a Magical Hats Spell/Trap is a monster,
/// not a Spell/Trap, so "Target 1 Spell/Trap on the field" (`.field`, which
/// includes the Monster Zones) can't pick it; a Set Trap still can.
#[test]
fn a_face_down_magical_hats_spell_is_no_spell_on_the_field() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    let mut hat = FieldCard::new(DARK_HOLE, Position::FaceDownDefense, 0);
    hat.hat = true;
    d.players[1].monsters[0] = Some(hat);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, MAGICAL_HATS);
    let mst = hand_ref(&d, 0, MYSTICAL_SPACE_TYPHOON);
    assert_eq!(options_at(&d, mst), vec![vec![CardRef::spell_trap(1, 0)]]);
}

// Shortcuts fixed: correct targets, Prohibition's materials, Magical
// Hats' links.

fn equip_on(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, to: CardRef) {
    let mut f = FieldCard::new(id, Position::FaceUpAttack, 0);
    f.equipped_to = d.tracked(to);
    d.players[p].spell_traps[zone] = Some(f);
}

#[test]
fn tailor_moves_an_equip_only_to_a_correct_target() {
    let mut d = duel(&[TAILOR_OF_THE_FICKLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    equip_on(&mut d, 1, 0, LEGENDARY_SWORD, CardRef::monster(1, 0));
    let tailor = hand_ref(&d, 0, TAILOR_OF_THE_FICKLE);
    assert!(options_at(&d, tailor).is_empty(), "no other Warrior: nowhere to move the Sword");
    place(&mut d, 0, 1, GAIA_THE_FIERCE_KNIGHT, Position::FaceUpAttack);
    activate(&mut d, TAILOR_OF_THE_FICKLE, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].spell_traps[0].as_ref().unwrap().equipped_to, d.tracked(CardRef::monster(0, 1)));
}

#[test]
fn tailor_moving_snatch_steal_gives_one_back_and_takes_the_other() {
    let mut d = duel(&[TAILOR_OF_THE_FICKLE]);
    let mut stolen = FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0);
    stolen.owner = Some(1);
    d.players[0].monsters[0] = Some(stolen);
    place(&mut d, 1, 0, BATTLE_OX_8, Position::FaceUpAttack);
    equip_on(&mut d, 0, 0, SNATCH_STEAL, CardRef::monster(0, 0));
    d.players[0].spell_traps[0].as_mut().unwrap().tie.control = true;
    activate(&mut d, TAILOR_OF_THE_FICKLE, vec![CardRef::spell_trap(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(on_field(&d, 0, BATTLE_OX_8), 1, "Battle Ox taken");
    assert_eq!(on_field(&d, 1, SILVER_FANG), 1, "Silver Fang given back");
    let to = d.equipped_monster(CardRef::spell_trap(0, 0)).unwrap();
    assert_eq!(d.card_at(to), Some(BATTLE_OX_8));
}

#[test]
fn shift_needs_a_monster_the_attacker_could_attack() {
    let mut d = battle_with(&[(0, SILVER_FANG)], &[(0, BATTLE_OX_8), (1, THE_LEGENDARY_FISHERMAN)], &[SHIFT]);
    d.players[1].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    while d.prompt().player != 1 && matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty(), "The Legendary Fisherman can't be attacked with Umi");
}

#[test]
fn prohibition_stops_a_declared_fusion_material() {
    let mut d = duel(&[POLYMERIZATION, FLAME_MANIPULATOR, MASAKI]);
    d.players[0].extra = vec![FLAME_SWORDSMAN].into();
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(!options_at(&d, poly).is_empty());
    face_up_st(&mut d, 1, 0, PROHIBITION);
    d.players[1].spell_traps[0].as_mut().unwrap().named = Some(MASAKI);
    assert!(options_at(&d, poly).is_empty(), "Masaki can't be a material");
    d.players[1].spell_traps[0].as_mut().unwrap().named = Some(FLAME_SWORDSMAN);
    assert!(options_at(&d, poly).is_empty(), "Flame Swordsman can't be summoned");
}

#[test]
fn magical_hats_unlinks_call_of_the_haunted_from_the_monster_it_sets() {
    let mut d = battle_with(&[(0, BATTLE_OX_8)], &[(0, SILVER_FANG)], &[MAGICAL_HATS]);
    d.players[1].deck.extend([DARK_HOLE, DARK_HOLE].map(duel_core::pile::Card::from));
    equip_on(&mut d, 1, 1, CALL_OF_THE_HAUNTED, CardRef::monster(1, 0));
    d.players[1].spell_traps[1].as_mut().unwrap().tie = duel_core::state::Tie { link: true, bound_leaves: true, ..Default::default() };
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    while d.prompt().player != 1 && matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    activate_at(&mut d, CardRef::spell_trap(1, 0));
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    while matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
        d.apply(pick).unwrap();
    }
    assert_eq!(d.players[1].spell_traps[1].as_ref().unwrap().equipped_to, None, "linked to nothing now");
}

#[test]
fn an_attached_equip_gives_its_bonus_and_tailor_moves_it() {
    let mut d = duel(&[TAILOR_OF_THE_FICKLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, GAIA_THE_FIERCE_KNIGHT, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    face_up_st(&mut d, 1, 0, LEGENDARY_SWORD);
    assert!(d.attach_equip(CardRef::spell_trap(1, 0), CardRef::monster(0, 0)).is_err(), "Silver Fang isn't a Warrior");
    d.attach_equip(CardRef::spell_trap(1, 0), CardRef::monster(1, 0)).unwrap();
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400 + 300);
    assert_eq!(d.def(CardRef::monster(1, 0)), 1200 + 300);
    activate(&mut d, TAILOR_OF_THE_FICKLE, vec![CardRef::spell_trap(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 2300 + 300);
    assert_eq!(d.def(CardRef::monster(0, 1)), 2100 + 300);
}
