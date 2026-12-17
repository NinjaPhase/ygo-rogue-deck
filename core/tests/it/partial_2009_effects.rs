//! Effects of the opponent cards first printed from 2009 on (Dandylion to
//! Tiki Peace), imported as partial sets, against the real card database.

use duel_core::action::AttackTarget;
use duel_core::*;
use duel_core::state::FieldCard;

use super::effect_helpers::*;

// Cards from earlier sets.
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const THOUSAND_DRAGON: CardId = 41462083; // a Fusion Monster
const ROOT_WATER: CardId = 39004808; // WATER fish 900/800, Level 3
const KURIBOH: CardId = 40640057;
const DARK_MAGICIAN: CardId = 46986414;
const AMAZONESS_FIGHTER: CardId = 55821894; // 1500, Level 4
const AMAZONESS_PALADIN: CardId = 47480070; // Level 4
const DARK_HOLE: CardId = 53129443;
const WABOKU: CardId = 12607053;

// The partial sets.
const DANDYLION: CardId = 15341821;
const FLUFF_TOKEN: CardId = 15341822;
const MULTIPLY: CardId = 40703222;
const KURIBOH_TOKEN: CardId = 40703223;
const WATER_HAZARD: CardId = 49669730;
const AEGIS: CardId = 7935043;
const OBELISK: CardId = 10000000;
const RA: CardId = 10000010;
const SLIFER: CardId = 10000020;
const VISER_DES: CardId = 56043446;
const FORGOTTEN_TEMPLE: CardId = 43889633;
const MOOYAN_CURRY: CardId = 58074572;
const AMAZONESS_VILLAGE: CardId = 712559;
const SERKET: CardId = 89194033;
const TEMPLE_OF_THE_KINGS: CardId = 29762407;
const HOURGLASS: CardId = 43530283; // 1100/1200
const TIKI_CURSE: CardId = 3129635;
const ANCIENT_DRAGON: CardId = 38520918; // Level 4, 1400
const SEAL_OF_ORICHALCOS: CardId = 48179391;
const SOUL_CHARGE: CardId = 54447022;
const SWAMP_MIRRORER: CardId = 50277973;
const DARK_RENEWAL: CardId = 9287078;
const PROTON_BLAST: CardId = 49511705;
const BARREL_DRAGON: CardId = 81480460; // tosses 3 coins
const TIME_WIZARD: CardId = 71625222; // calls one coin
const TIKI_SOUL: CardId = 49514333;
const TIKI_PEACE: CardId = 14554127;
const APOPHIS: CardId = 28649820; // Embodiment of Apophis: a Trap Monster, 1600
const HAMMER_SHOT: CardId = 26412047; // destroys the top ATK in Attack Position

/// Where `p`'s monster `id` is.
fn at(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::monster(p, d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap())
}

/// Take the optional effect offered now.
fn accept(d: &mut Duel) {
    settle(d);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("an effect to take");
    d.apply(a).unwrap();
}

/// The products from 2009 on: every card has effects but the Normal and
/// Ritual Monsters.
#[test]
fn every_2009_partial_card_has_effects_but_those_still_to_do() {
    // With Fiend's Mirror (Ritual), Firewing Pegasus and Kanan the
    // Swordmistress (Normal).
    let empty = [64428736, 65393205, 31890399, 27054370, 12829151];
    let codes = [
        "rgbt", "jump09", "crms", "sdsc", "anpr", "sovr", "jump10", "abpf", "wcpp", "drev", "sdma", "stbl", "jump11", "stor",
        "gld4", "genf", "orcs", "prc1", "gaov", "jump12", "lc03", "lcyw", "ap01", "abyr", "cblz", "ap02", "ap03", "numh", "lcjw",
        "lval", "ap04", "drlg", "ap05", "bp03", "cros", "nech", "drl2", "ap08", "ap06", "op01", "ap07", "op02", "tdil", "dpbc",
        "ygld", "op05", "op03", "op04", "bllr", "led2", "alin", "jump09a", "mil1", "kc01",
    ];
    let db = db();
    let mut n = 0;
    for c in db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| codes.contains(&c.set_code.as_str())) {
        n += 1;
        assert_eq!(c.effects.is_empty(), empty.contains(&c.id), "{}", c.name);
    }
    assert_eq!(n, 90);
}

#[test]
fn dandylion_leaves_two_fluff_tokens() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, DANDYLION);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![FLUFF_TOKEN, FLUFF_TOKEN]);
}

#[test]
fn multiply_fills_the_field_with_kuriboh_tokens_that_cant_be_tributed() {
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, KURIBOH);
    set_card(&mut d, 0, 0, MULTIPLY);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![KURIBOH_TOKEN; 5]);
    assert!(!can_summon(&d, BEWD, vec![0, 1]));
}

#[test]
fn water_hazard_summons_a_water_monster_while_you_have_none() {
    let mut d = duel(&[ROOT_WATER]);
    face_up(&mut d, 0, 0, WATER_HAZARD);
    use_at(&mut d, CardRef::spell_trap(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ROOT_WATER]);
    d.players[0].hand.push(ROOT_WATER);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn aegis_shields_small_water_monsters_from_card_effects() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, ROOT_WATER);
    up(&mut d, 0, 1, CELTIC);
    set_card(&mut d, 0, 0, AEGIS);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    resolve(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ROOT_WATER]);
}

#[test]
fn the_egyptian_gods_need_three_tributes() {
    let mut d = duel(&[OBELISK]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    assert!(!can_summon(&d, OBELISK, vec![0, 1]));
    assert!(can_summon(&d, OBELISK, vec![0, 1, 2]));
}

#[test]
fn obelisk_tributes_two_to_destroy_every_opponent_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, OBELISK);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 0, 2, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    activate_at(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1), CardRef::monster(0, 2)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![OBELISK]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn the_winged_dragon_of_ra_takes_all_but_100_lp() {
    let mut d = duel(&[RA]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    summon(&mut d, RA, vec![0, 1, 2]);
    accept(&mut d);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 100);
    assert_eq!(d.atk(at(&d, 0, RA)), 7900);
}

#[test]
fn slifer_is_1000_per_card_in_hand_and_weakens_new_attackers() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SLIFER);
    d.players[0].hand = vec![CELTIC, CELTIC, CELTIC];
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (3000, 3000));
    to(&mut d, 2, Phase::Main1);
    let hand_idx = d.players[1].hand.len();
    d.players[1].hand.push(BEWD);
    d.players[1].hand.push(CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![0, 1] }).unwrap();
    resolve(&mut d);
    assert_eq!(d.atk(at(&d, 1, BEWD)), 1000);
}

#[test]
fn slifer_destroys_a_monster_brought_to_0_atk() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SLIFER);
    to(&mut d, 2, Phase::Main1);
    let hand_idx = d.players[1].hand.len();
    d.players[1].hand.push(CELTIC);
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(grave(&d, 1).contains(&CELTIC));
}

#[test]
fn viser_des_dooms_its_target_in_your_third_turn_after() {
    let mut d = duel(&[VISER_DES]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, VISER_DES, vec![]);
    resolve(&mut d);
    to(&mut d, 7, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
    to(&mut d, 8, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn forgotten_temple_of_the_deep_brings_the_banished_monster_back_at_the_end_phase() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, FORGOTTEN_TEMPLE);
    up(&mut d, 0, 0, ROOT_WATER);
    use_at(&mut d, CardRef::spell_trap(0, 0));
    resolve(&mut d);
    assert_eq!(banished(&d, 0), vec![ROOT_WATER]);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![ROOT_WATER]);
}

#[test]
fn amazoness_village_boosts_and_replaces_a_destroyed_amazoness() {
    let mut d = duel_with(&[DARK_HOLE], &[AMAZONESS_PALADIN]);
    d.players[0].field_zone = Some(FieldCard::new(AMAZONESS_VILLAGE, Position::FaceUpAttack, 0));
    up(&mut d, 0, 0, AMAZONESS_FIGHTER);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    activate(&mut d, DARK_HOLE, vec![]);
    accept(&mut d);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![AMAZONESS_PALADIN]);
}

#[test]
fn serket_is_destroyed_without_the_temple_of_the_kings() {
    let mut d = duel(&[MOOYAN_CURRY]);
    up(&mut d, 0, 0, SERKET);
    face_up(&mut d, 0, 0, TEMPLE_OF_THE_KINGS);
    activate(&mut d, MOOYAN_CURRY, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SERKET]);
    assert_eq!(d.players[0].lp, 8200);

    let mut d = duel(&[MOOYAN_CURRY]);
    up(&mut d, 0, 0, SERKET);
    activate(&mut d, MOOYAN_CURRY, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn temple_of_the_kings_lets_traps_be_activated_the_turn_they_are_set() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[1] = Some(FieldCard::new(WABOKU, Position::FaceDownDefense, d.turn));
    assert!(!has_activation(&d, CardRef::spell_trap(0, 1)));
    face_up(&mut d, 0, 0, TEMPLE_OF_THE_KINGS);
    assert!(has_activation(&d, CardRef::spell_trap(0, 1)));
}

#[test]
fn hourglass_of_courage_is_halved_then_doubled() {
    let mut d = duel(&[HOURGLASS]);
    summon(&mut d, HOURGLASS, vec![]);
    resolve(&mut d);
    let r = at(&d, 0, HOURGLASS);
    assert_eq!((d.atk(r), d.def(r)), (550, 600));
    to(&mut d, 3, Phase::Main1);
    assert_eq!(d.atk(r), 550);
    to(&mut d, 4, Phase::Main1);
    assert_eq!((d.atk(r), d.def(r)), (2200, 2400));
}

#[test]
fn tiki_curse_destroys_what_another_trap_monster_battles() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, TIKI_CURSE);
    set_card(&mut d, 0, 1, TIKI_CURSE);
    for z in 0..2 {
        activate_at(&mut d, CardRef::spell_trap(0, z), vec![]);
        resolve(&mut d);
    }
    assert_eq!(monsters(&d, 0), vec![TIKI_CURSE, TIKI_CURSE]);
    up_def(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let r = at(&d, 0, TIKI_CURSE);
    attack(&mut d, r.idx, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[0].lp, 8000 - 700);
}

#[test]
fn ancient_dragon_levels_up_after_a_direct_hit() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ANCIENT_DRAGON);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    accept(&mut d);
    resolve(&mut d);
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 5);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
}

#[test]
fn the_seal_of_orichalcos_destroys_special_summons_and_boosts_the_rest() {
    let mut d = duel(&[SEAL_OF_ORICHALCOS]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, BEWD);
    d.players[0].monsters[1].as_mut().unwrap().special = true;
    activate(&mut d, SEAL_OF_ORICHALCOS, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    assert!(!d.may_summon(0, THOUSAND_DRAGON, true));
    assert!(d.may_summon(0, BEWD, true));
}

#[test]
fn the_seal_of_orichalcos_shields_your_weakest_attacker() {
    let mut d = duel(&[]);
    d.players[0].field_zone = Some(FieldCard::new(SEAL_OF_ORICHALCOS, Position::FaceUpAttack, 0));
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 1, 0, BEWD);
    to(&mut d, 2, Phase::Main1);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    let targets: Vec<AttackTarget> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { target, .. } => Some(target),
            _ => None,
        })
        .collect();
    assert_eq!(targets, vec![AttackTarget::Monster(1)]);
}

#[test]
fn soul_charge_revives_for_1000_lp_each() {
    let mut d = duel(&[SOUL_CHARGE]);
    d.players[0].graveyard = vec![CELTIC, BEWD];
    activate(&mut d, SOUL_CHARGE, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert_eq!(d.players[0].lp, 6000);
}

#[test]
fn swamp_mirrorer_takes_the_declared_type_and_attribute() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SWAMP_MIRRORER);
    activate_at(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    declare(&mut d, "Dragon");
    declare(&mut d, "FIRE");
    resolve(&mut d);
    let r = at(&d, 0, SWAMP_MIRRORER);
    assert_eq!(d.race_of(r).as_deref(), Some("dragon"));
    assert_eq!((d.atk(r), d.level_of(r)), (1800, 4));
}

#[test]
fn dark_renewal_trades_a_spellcaster_for_the_summoned_monster() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 1, 0, DARK_MAGICIAN);
    set_card(&mut d, 1, 0, DARK_RENEWAL);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| has_activation(d, CardRef::spell_trap(1, 0)));
    use_at(&mut d, CardRef::spell_trap(1, 0));
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![DARK_MAGICIAN]);
}

/// A duel from `seed`, player 0 in Main Phase 1.
fn seeded(seed: u64) -> Duel {
    let (mut d, _) =
        Duel::new(db(), [vec![CELTIC; 40], vec![CELTIC; 40]], DuelConfig { seed, ..Default::default() }).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// The heads of each coin toss among `ev`.
fn heads(ev: &[Event]) -> Vec<usize> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results.iter().filter(|&&h| h).count()),
            _ => None,
        })
        .collect()
}

/// Barrel Dragon (player 0) shoots at Celtic Guardian; player 1 also has
/// Blue-Eyes and two cards in hand.
fn barrel_dragon_fires(d: &mut Duel) -> Vec<Event> {
    up(d, 0, 0, BARREL_DRAGON);
    up(d, 1, 0, CELTIC);
    up(d, 1, 1, BEWD);
    d.players[1].hand = vec![KURIBOH, DARK_HOLE];
    let mut ev = activate_at(d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    ev.extend(resolve(d));
    ev
}

#[test]
fn proton_blast_burns_destroys_and_discards_by_the_heads() {
    let mut seen = [false; 4];
    for seed in 0..60 {
        let mut d = seeded(seed);
        face_up(&mut d, 0, 0, PROTON_BLAST);
        let ev = barrel_dragon_fires(&mut d);
        let h = heads(&ev);
        assert_eq!(h.len(), 1);
        let h = h[0];
        seen[h] = true;
        let lp = if h >= 1 { 8000 - 500 } else { 8000 };
        assert_eq!(d.players[1].lp, lp, "seed {seed}: {h} heads");
        // Barrel Dragon destroys Celtic on 2+ heads, Proton Blast one more
        // card (Blue-Eyes, the only one left).
        let left = if h >= 2 { 0 } else { 2 };
        assert_eq!(d.players[1].monster_count(), left, "seed {seed}: {h} heads");
        assert_eq!(d.players[1].hand.len(), if h >= 3 { 1 } else { 2 }, "seed {seed}: {h} heads");
    }
    assert_eq!(seen, [true; 4], "every number of heads");
}

#[test]
fn proton_blast_applies_once_per_turn() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, PROTON_BLAST);
    // Two in the GY: both of Barrel Dragon's shots are all heads.
    d.players[0].graveyard = vec![PROTON_BLAST, PROTON_BLAST];
    barrel_dragon_fires(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 500);
    // A second Barrel Dragon this turn: no more damage.
    up(&mut d, 0, 1, BARREL_DRAGON);
    up(&mut d, 1, 0, CELTIC);
    let mut ev = activate_at(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(1, 0)]);
    ev.extend(resolve(&mut d));
    assert_eq!(heads(&ev), vec![3]);
    assert_eq!(d.players[0].banished, vec![PROTON_BLAST, PROTON_BLAST]);
    assert_eq!(d.players[1].lp, 8000 - 500);
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn proton_blast_banished_from_the_gy_makes_every_coin_heads() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, PROTON_BLAST);
    d.players[0].graveyard = vec![PROTON_BLAST];
    let ev = barrel_dragon_fires(&mut d);
    assert_eq!(heads(&ev), vec![3]);
    assert!(ev.contains(&Event::Banished { player: 0, card: PROTON_BLAST, by: 0 }));
    assert_eq!(d.players[0].graveyard, Vec::<CardId>::new());
    assert_eq!(d.players[0].banished, vec![PROTON_BLAST]);
    // All three heads: 500 damage, both monsters gone, a card discarded.
    assert_eq!(d.players[1].lp, 8000 - 500);
    assert_eq!(d.players[1].monster_count(), 0);
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn proton_blast_in_the_gy_stays_for_a_single_coin() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![PROTON_BLAST];
    up(&mut d, 0, 0, TIME_WIZARD);
    activate_at(&mut d, CardRef::monster(0, 0), vec![]);
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&PROTON_BLAST));
    assert!(d.players[0].banished.is_empty());
}

/// `p` activates the Trap Monsters set in their Spell & Trap Zones, in
/// order.
fn trap_monsters(d: &mut Duel, ids: &[CardId]) {
    for (z, &id) in ids.iter().enumerate() {
        set_card(d, 0, z, id);
    }
    for z in 0..ids.len() {
        activate_at(d, CardRef::spell_trap(0, z), vec![]);
        resolve(d);
    }
}

#[test]
fn tiki_soul_sets_another_trap_monster_destroyed_by_battle() {
    let mut d = duel(&[]);
    trap_monsters(&mut d, &[TIKI_SOUL, APOPHIS]);
    assert_eq!(monsters(&d, 0).len(), 2);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let z = at(&d, 0, APOPHIS).idx;
    attack(&mut d, z, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TIKI_SOUL]);
    assert_eq!(spell_traps(&d, 0), vec![APOPHIS]);
    assert!(d.players[0].spell_traps.iter().flatten().all(|s| !s.position.is_face_up()));
    assert!(grave(&d, 0).is_empty());
    // Not itself.
    let z = at(&d, 0, TIKI_SOUL).idx;
    attack(&mut d, z, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(grave(&d, 0), vec![TIKI_SOUL]);
    assert_eq!(spell_traps(&d, 0), vec![APOPHIS]);
}

#[test]
fn tiki_soul_sets_a_trap_monster_the_opponents_card_destroys_but_not_yours() {
    let mut d = duel(&[HAMMER_SHOT]);
    trap_monsters(&mut d, &[TIKI_SOUL, APOPHIS]);
    activate(&mut d, HAMMER_SHOT, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TIKI_SOUL]);
    assert!(grave(&d, 0).contains(&APOPHIS));
    assert!(spell_traps(&d, 0).is_empty());

    let mut d = duel(&[]);
    trap_monsters(&mut d, &[TIKI_SOUL, APOPHIS]);
    to(&mut d, 2, Phase::Main1);
    d.players[1].hand.push(HAMMER_SHOT);
    d.apply(Action::Activate { source: hand_ref(&d, 1, HAMMER_SHOT), targets: vec![] }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TIKI_SOUL]);
    assert_eq!(spell_traps(&d, 0), vec![APOPHIS]);
    assert!(!grave(&d, 0).contains(&APOPHIS));
}

#[test]
fn tiki_peace_summons_a_continuous_trap_from_the_gy_as_a_normal_tiki_peace() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![TIKI_PEACE, TIKI_CURSE, APOPHIS];
    trap_monsters(&mut d, &[TIKI_PEACE]);
    let r = at(&d, 0, TIKI_PEACE);
    assert_eq!((d.atk(r), d.def(r)), (1800, 1800));
    // Not Tiki Peace itself.
    assert_eq!(options(&d, r), vec![vec![CardRef::grave(0, 1)], vec![CardRef::grave(0, 2)]]);
    activate_at(&mut d, r, vec![CardRef::grave(0, 1)]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 800);
    let t = at(&d, 0, TIKI_CURSE);
    assert_eq!((d.atk(t), d.def(t), d.level_of(t)), (1000, 1000, 4));
    assert_eq!(d.race_of(t).as_deref(), Some("rock"));
    assert_eq!(d.players[0].monsters[t.idx].as_ref().unwrap().as_normal, Some(TIKI_PEACE));
    // Once per turn.
    assert!(!has_activation(&d, r));
    // Not a Trap: this Tiki Curse doesn't back Tiki Peace's battles.
    up_def(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, r.idx, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn tiki_peace_summons_a_banished_continuous_trap_in_the_opponents_turn() {
    let mut d = duel(&[]);
    trap_monsters(&mut d, &[TIKI_PEACE]);
    d.players[0].banished = vec![APOPHIS];
    let r = at(&d, 0, TIKI_PEACE);
    play_until(&mut d, |d| d.turn == 2 && has_activation(d, r));
    activate_at(&mut d, r, vec![CardRef::new(0, Location::Banished, 0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 800);
    assert!(banished(&d, 0).is_empty());
    let t = at(&d, 0, APOPHIS);
    assert_eq!((d.atk(t), d.def(t)), (1000, 1000));
    assert_eq!(d.players[0].monsters[t.idx].as_ref().unwrap().as_normal, Some(TIKI_PEACE));
}

#[test]
fn tiki_soul_doesnt_set_a_monster_tiki_peace_summoned() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![APOPHIS];
    trap_monsters(&mut d, &[TIKI_SOUL, TIKI_PEACE]);
    let r = at(&d, 0, TIKI_PEACE);
    activate_at(&mut d, r, vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let z = at(&d, 0, APOPHIS).idx;
    attack(&mut d, z, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(grave(&d, 0), vec![APOPHIS]);
    assert!(spell_traps(&d, 0).is_empty());
}
