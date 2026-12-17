//! Effects of Tournament Packs 2 to 5 (TP2-TP5), against the real card
//! database.

use duel_core::action::AttackTarget;
use duel_core::card::Subtype;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const POLYMERIZATION: CardId = 24094653;
const MONSTER_REBORN: CardId = 83764718;
const RAIGEKI: CardId = 12580477;
const CARD_DESTRUCTION: CardId = 72892473;
const TRAP_HOLE: CardId = 4206964;

// Tournament Pack: 2nd Season.
const MORPHING_JAR: CardId = 33508719;
const DRAGON_SEEKER: CardId = 28563545; // DARK fiend 2000/2100, Level 6
const MYSTICAL_SHEEP_1: CardId = 30451366;
const SONIC_MAID: CardId = 38942059;
const BEAUTIFUL_HEADHUNTRESS: CardId = 16899564;
const WARRIOR_OF_TRADITION: CardId = 56413937;
const SOUL_OF_THE_PURE: CardId = 47852924;
const EXILE_OF_THE_WICKED: CardId = 26725158;
const REVIVAL_OF_DOKURORIDER: CardId = 31066283;
const DOKURORIDER: CardId = 99721536; // Level 6
const NOVOXS_PRAYER: CardId = 43694075;
const SKULL_GUARDIAN: CardId = 3627449; // Level 7
const CALL_OF_THE_GRAVE: CardId = 16970158;
// Tournament Pack: 3rd Season.
const NEEDLE_WORM: CardId = 81843628;
const ANTI_RAIGEKI: CardId = 42364257;
// Tournament Pack 4.
const ROYAL_DECREE: CardId = 51452091;
// Tournament Pack 5.
const LUMINOUS_SOLDIER: CardId = 57482479; // LIGHT 2100/1400
const MAGICAL_THORN: CardId = 53119267;

/// Every card first printed in these packs has effects but the Normal and
/// (effect-less) Ritual Monsters.
#[test]
fn every_tournament_pack_effect_card_has_effects() {
    let db = db();
    for (code, n) in [("tp2", 30), ("tp3", 2), ("tp4", 1), ("tp5", 2)] {
        let cards: Vec<_> = db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.set_code == code).collect();
        assert_eq!(cards.len(), n, "{code}");
        for c in cards {
            let plain = c.is_monster()
                && (c.subtypes.contains(&Subtype::Normal) || (c.subtypes.contains(&Subtype::Ritual) && !c.subtypes.contains(&Subtype::Effect)));
            assert_eq!(c.effects.is_empty(), plain, "{}", c.name);
        }
    }
    let tp2 = db.set("TP2").unwrap();
    assert!(tp2.is_pack());
    assert_eq!((tp2.price, tp2.pack_size, tp2.cards.len()), (100, 3, 30));
}

// ----------------------------------------------------------------- TP2

#[test]
fn morphing_jar_makes_both_players_discard_their_hands_and_draw_five() {
    let mut d = duel(&[CELTIC, BEWD]);
    d.players[1].hand = vec![CELTIC, CELTIC, CELTIC];
    set_monster(&mut d, 0, 0, MORPHING_JAR);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!((hand(&d, 0).len(), hand(&d, 1).len()), (5, 5));
    assert_eq!((grave(&d, 0).len(), grave(&d, 1).len()), (2, 3));
}

#[test]
fn dragon_seeker_destroys_a_face_up_dragon_when_summoned() {
    let mut d = duel(&[DRAGON_SEEKER]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, DRAGON_SEEKER, vec![0]);
    settle(&mut d);
    if choosing(&d) {
        pick(&mut d, vec![M1(0)]);
    }
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn warrior_of_tradition_and_mystical_sheep_1() {
    // Sonic Maid + Beautiful Headhuntress.
    let mut d = duel(&[POLYMERIZATION, SONIC_MAID, BEAUTIFUL_HEADHUNTRESS]);
    d.players[0].extra = vec![WARRIOR_OF_TRADITION];
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    activate_at(&mut d, CardRef::hand(0, 0), fusion);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![WARRIOR_OF_TRADITION]);
    // Mystical Sheep #1 stands in for one of them.
    let mut d = duel(&[POLYMERIZATION, SONIC_MAID, MYSTICAL_SHEEP_1]);
    d.players[0].extra = vec![WARRIOR_OF_TRADITION];
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    assert!(options(&d, CardRef::hand(0, 0)).contains(&fusion));
    activate_at(&mut d, CardRef::hand(0, 0), fusion);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![WARRIOR_OF_TRADITION]);
}

#[test]
fn soul_of_the_pure_gains_800_and_exile_of_the_wicked_destroys_face_up_fiends() {
    let mut d = duel(&[SOUL_OF_THE_PURE, EXILE_OF_THE_WICKED]);
    activate(&mut d, SOUL_OF_THE_PURE, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8800);

    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, DRAGON_SEEKER);
    up(&mut d, 1, 1, CELTIC);
    set_monster(&mut d, 1, 2, SUMMONED_SKULL);
    activate(&mut d, EXILE_OF_THE_WICKED, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![CELTIC, SUMMONED_SKULL], "a Set Fiend is spared");
}

#[test]
fn the_tp2_rituals_summon_dokurorider_and_skull_guardian() {
    // Summoned Skull (Level 6) is enough for Dokurorider; Skull Guardian
    // (Level 7) takes Celtic Guardian (Level 4) too.
    for (ritual, monster, tributes) in
        [(REVIVAL_OF_DOKURORIDER, DOKURORIDER, vec![M0(0)]), (NOVOXS_PRAYER, SKULL_GUARDIAN, vec![M0(0), M0(1)])]
    {
        let mut d = duel(&[ritual, monster]);
        up(&mut d, 0, 0, SUMMONED_SKULL);
        up(&mut d, 0, 1, CELTIC);
        let source = hand_ref(&d, 0, ritual);
        let m = hand_ref(&d, 0, monster);
        let mut targets = vec![m];
        targets.extend(tributes);
        activate_at(&mut d, source, targets);
        resolve(&mut d);
        assert!(monsters(&d, 0).contains(&monster));
        assert!(!monsters(&d, 0).contains(&SUMMONED_SKULL));
    }
}

#[test]
fn call_of_the_grave_negates_monster_reborn() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[1].graveyard.push(BEWD);
    set_card(&mut d, 1, 0, CALL_OF_THE_GRAVE);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(1, 0)]);
    assert_eq!(d.prompt().player, 1);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(grave(&d, 1), vec![BEWD, CALL_OF_THE_GRAVE]);
}

// ----------------------------------------------------------------- TP3

#[test]
fn needle_worm_mills_five_from_the_opponents_deck() {
    let mut d = duel(&[]);
    let deck = d.players[1].deck.len();
    set_monster(&mut d, 0, 0, NEEDLE_WORM);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[1].deck.len(), deck - 5);
    assert_eq!(grave(&d, 1).len(), 5);
}

#[test]
fn anti_raigeki_turns_raigeki_back() {
    let mut d = duel(&[RAIGEKI]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    set_card(&mut d, 1, 0, ANTI_RAIGEKI);
    activate(&mut d, RAIGEKI, vec![]);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![SUMMONED_SKULL]);
}

// ----------------------------------------------------------------- TP4

#[test]
fn royal_decree_negates_other_traps() {
    let mut d = duel(&[CELTIC]);
    face_up(&mut d, 0, 0, ROYAL_DECREE);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC], "Trap Hole does nothing");
    // Without Royal Decree, Trap Hole works.
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

// ----------------------------------------------------------------- TP5

#[test]
fn luminous_soldier_gains_500_battling_a_dark_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, LUMINOUS_SOLDIER);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty(), "2600 beats 2500");
    assert_eq!(d.players[1].lp, 8000 - 100);
    assert_eq!(d.atk(M0(0)), 2100, "only in battle");
}

#[test]
fn magical_thorn_burns_500_per_card_the_opponent_discards() {
    let mut d = duel(&[CARD_DESTRUCTION, CELTIC]);
    d.players[1].hand = vec![CELTIC, CELTIC, MYSTICAL_ELF];
    face_up(&mut d, 0, 0, MAGICAL_THORN);
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1500);
    assert_eq!(d.players[0].lp, 8000, "only the opponent's discards");
}
