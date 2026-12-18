//! Effects of the cards ygo-rogue-duelist's shop packs brought in
//! (once listed in docs/rogue/SHOP_PACK_CARDS_MISSING.md), against the real card database. They
//! are imported with the products they were first printed in (promos.json,
//! partial_sets.json); their tests are here, together.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

// Cards from earlier sets.
const CELTIC: CardId = 91152256; // EARTH Warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT Dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend 2500/1200, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT Spellcaster 800/2000
const GIANT_SOLDIER: CardId = 13039848; // EARTH Rock 1300/2000
const MECHANICALCHASER: CardId = 7359741; // DARK Machine 1850/800
const ARCHFIEND_SOLDIER: CardId = 49881766; // DARK Fiend 1900/1500
const LUSTER_DRAGON: CardId = 11091375; // WIND Dragon 1900/1600
const BLAZING_INPACHI: CardId = 5464695; // FIRE Pyro 1850/0
const KABAZAULS: CardId = 51934376; // WATER Dinosaur 1700/1500
const TRIPWIRE_BEAST: CardId = 45042329; // EARTH Thunder 1200/1300
const SKULL_SERVANT: CardId = 32274490;
const BATTLE_WARRIOR: CardId = 55550921;
const POLYMERIZATION: CardId = 24094653;
const MONSTER_REBORN: CardId = 83764718;
const POT_OF_GREED: CardId = 55144522;
const HINOTAMA: CardId = 46130346; // 500 damage
const TOON_WORLD: CardId = 15259703;
const MARSHMALLON: CardId = 31305911;
const ZOA: CardId = 24311372;
const METALMORPH: CardId = 68540058;
const REBD: CardId = 74677422;
const LEVIA_DRAGON: CardId = 37721209;
const UMI: CardId = 22702055;
const PETIT_MOTH: CardId = 58192742;
const COCOON: CardId = 40240595;

// The shop-pack cards.
const ZOMBIE_WARRIOR: CardId = 31339260;
const ZERA_RITUAL: CardId = 81756897;
const ZERA: CardId = 69123138;
const ACID_RAIN: CardId = 21323861;
const ERADICATING_AEROSOL: CardId = 94716515;
const SALAMANDRA: CardId = 32268901;
const JURASSIC_WORLD: CardId = 10080320;
const SHIELD_CRUSH: CardId = 30683373;
const SOUL_TAKER: CardId = 81510157;
const RESTRUCTER: CardId = 99518961;
const STONE_EXCAVATION: CardId = 98494543;
const DARK_PIERCING_LIGHT: CardId = 45895206;
const SEAL_OF_THE_ANCIENTS: CardId = 97809599;
const MESMERIC_CONTROL: CardId = 48642904;
const SHIFTING_SHADOWS: CardId = 59237154;
const TWINHEADED_BEAST: CardId = 82035781;
const LEGENDARY_FIEND: CardId = 99747800;
const EMES: CardId = 43580269;
const DES_VOLSTGALPH: CardId = 81059524;
const KARAKURI_SPIDER: CardId = 45688586;
const NEEDLE_BALL: CardId = 94230224;
const MONSTER_EYE: CardId = 84133008;
const GALE_DOGRA: CardId = 16229315;
const DARK_EYES: CardId = 38247752;
const TEVA: CardId = 16469012;
const HIDDEN_SOLDIERS: CardId = 2047519;
const PUPPET_MASTER: CardId = 41442341;
const INFERNO_HAMMER: CardId = 17185260;
const RAIZA: CardId = 73125233;
const OXYGEDDON: CardId = 58071123;
const RETURN_ZOMBIE: CardId = 3072077;
const RELIEVE_MONSTER: CardId = 37507488;
const METALZOA: CardId = 50705071;
const RED_EYES_DARKNESS: CardId = 96561011;
const NEO_DAEDALUS: CardId = 10485110;
const BATTERYMAN_D: CardId = 55401221;
const HIERACOSPHINX: CardId = 82260502;
const GEMINI_IMPS: CardId = 67688478;
const BATTERY_CHARGER: CardId = 61181383;
const BATTERYMAN_AA: CardId = 63142001;
const BATTERYMAN_C: CardId = 19733961;
const BATTERYMAN_CHARGER: CardId = 83446909;
const MICRO_CELL: CardId = 56839613;
const DES_WOMBAT: CardId = 9637706;
const GUARDIAN_STATUE: CardId = 75209824;
const GREAT_SPIRIT: CardId = 92736188;
const CYBER_ARCHFIEND: CardId = 59907935;
const FIRE_DARTS: CardId = 43061293;
const TOON_MASKED_SORCERER: CardId = 16392422;
const TOON_CANNON_SOLDIER: CardId = 79875176;
const TOON_DEFENSE: CardId = 43509019;
const TOON_BRIEFCASE: CardId = 5832914;
const SWORDSMAN: CardId = 85255550;
const CALL_OF_THE_EARTHBOUND: CardId = 65743242;
const MAGICAL_ARM_SHIELD: CardId = 96008713;
const FIENDISH_ENGINE: CardId = 82556058;
const ENGINE_TOKEN: CardId = 82556059;
const RED_EYES_WYVERN: CardId = 67300516;
const DESTROYERSAURUS: CardId = 80186010;
const FISH_AND_KICKS: CardId = 32703716;
const MARSHMALLON_GLASSES: CardId = 66865880;
const PUGM: CardId = 48579379;
const SPELL_OF_PAIN: CardId = 76714458;
const CYBERNETIC_ZONE: CardId = 47295267;
const SIXTH_SENSE: CardId = 3280747;
const XY_DRAGON_CANNON: CardId = 2111707; // LIGHT Machine Fusion 2200/1900

/// Where `p`'s monster `id` is.
fn at(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::monster(p, d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap())
}

fn atk(d: &Duel, r: CardRef) -> i32 {
    d.atk(r)
}

/// Take the optional effect offered now.
fn take(d: &mut Duel) {
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("an effect to take");
    d.apply(a).unwrap();
}

// Fusion and Ritual Monsters.

#[test]
fn the_fusion_monsters_name_their_two_materials() {
    let db = db();
    for (fusion, a, b) in [
        (40173854, 58314394, 85448931), // Amphibious Bugroth: Ground Attacker Bugroth + Sentinel of the Seas
        (46696593, 75582395, 10202894),
        (41544074, 15025844, 22026707),
        (59036972, 72842870, 92944626),
        (32751480, 13039848, 93221206),
        (33691040, 42348802, 2830619),
        (32485271, 41392891, 29802344),
        (32355828, 29491031, 87564352),
        (8327462, 3170832, 732302),
        (35752363, 62403074, 71407486),
        (ZOMBIE_WARRIOR, SKULL_SERVANT, BATTLE_WARRIOR),
    ] {
        let c = db.get(fusion).unwrap();
        assert!(db.get(a).is_some() && db.get(b).is_some(), "{}'s materials", c.name);
        let mats: Vec<_> = c.effects[0].materials.iter().map(|m| m.ids.clone()).collect();
        assert_eq!(mats, vec![vec![a], vec![b]], "{}", c.name);
    }
}

#[test]
fn polymerization_fuses_zombie_warrior() {
    let mut d = duel(&[POLYMERIZATION, SKULL_SERVANT, BATTLE_WARRIOR]);
    d.players[0].extra = vec![ZOMBIE_WARRIOR];
    activate(&mut d, POLYMERIZATION, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ZOMBIE_WARRIOR]);
}

#[test]
fn zera_ritual_ritual_summons_zera_the_mant_with_eight_levels() {
    let mut d = duel(&[ZERA_RITUAL, ZERA, BEWD]);
    activate(&mut d, ZERA_RITUAL, vec![CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ZERA]);
    assert!(grave(&d, 0).contains(&BEWD));
}

// Spells.

#[test]
fn acid_rain_destroys_the_face_up_machines_only() {
    let mut d = duel(&[ACID_RAIN]);
    up(&mut d, 0, 0, MECHANICALCHASER);
    up(&mut d, 1, 0, MECHANICALCHASER);
    up(&mut d, 1, 1, CELTIC);
    set_monster(&mut d, 1, 2, MECHANICALCHASER);
    activate(&mut d, ACID_RAIN, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), Vec::<CardId>::new());
    assert_eq!(monsters(&d, 1), vec![CELTIC, MECHANICALCHASER]);
}

#[test]
fn eradicating_aerosol_needs_a_face_up_insect() {
    let mut d = duel(&[ERADICATING_AEROSOL]);
    up(&mut d, 1, 0, CELTIC);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn salamandra_equips_only_a_fire_monster_for_700() {
    let mut d = duel(&[SALAMANDRA]);
    up(&mut d, 0, 0, BLAZING_INPACHI);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(options(&d, CardRef::hand(0, 0)), vec![vec![M0(0)]]);
    activate(&mut d, SALAMANDRA, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(atk(&d, M0(0)), 2550);
}

#[test]
fn jurassic_world_powers_up_dinosaurs() {
    let mut d = duel(&[JURASSIC_WORLD]);
    up(&mut d, 0, 0, KABAZAULS);
    up(&mut d, 1, 0, KABAZAULS);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, JURASSIC_WORLD, vec![]);
    resolve(&mut d);
    assert_eq!((atk(&d, M0(0)), atk(&d, M1(0)), atk(&d, M1(1))), (2000, 2000, 1400));
}

#[test]
fn shield_crush_destroys_a_defense_position_monster() {
    let mut d = duel(&[SHIELD_CRUSH]);
    up(&mut d, 1, 0, CELTIC);
    set_monster(&mut d, 1, 1, MYSTICAL_ELF);
    assert_eq!(options(&d, CardRef::hand(0, 0)), vec![vec![M1(1)]]);
    activate(&mut d, SHIELD_CRUSH, vec![M1(1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}

#[test]
fn soul_taker_destroys_and_heals_the_opponent_1000() {
    let mut d = duel(&[SOUL_TAKER]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, SOUL_TAKER, vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn restructer_revolution_burns_200_per_card_in_the_opponents_hand() {
    let mut d = duel(&[RESTRUCTER]);
    d.players[1].hand = vec![CELTIC, CELTIC, CELTIC];
    activate(&mut d, RESTRUCTER, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7400);
}

#[test]
fn magical_stone_excavation_discards_two_for_a_spell_in_the_gy() {
    let mut d = duel(&[STONE_EXCAVATION, CELTIC, BEWD]);
    d.players[0].graveyard = vec![POT_OF_GREED];
    activate(&mut d, STONE_EXCAVATION, vec![CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(hand(&d, 0), vec![POT_OF_GREED]);
    assert!(grave(&d, 0).contains(&CELTIC) && grave(&d, 0).contains(&BEWD));
}

#[test]
fn dark_piercing_light_flips_the_opponents_set_monsters() {
    let mut d = duel(&[DARK_PIERCING_LIGHT]);
    set_monster(&mut d, 1, 0, CELTIC);
    set_monster(&mut d, 1, 1, MYSTICAL_ELF);
    set_monster(&mut d, 0, 0, CELTIC);
    activate(&mut d, DARK_PIERCING_LIGHT, vec![]);
    resolve(&mut d);
    assert!(d.players[1].monsters.iter().flatten().all(|m| m.position == Position::FaceUpDefense));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn seal_of_the_ancients_pays_1000() {
    let mut d = duel(&[SEAL_OF_THE_ANCIENTS]);
    set_monster(&mut d, 1, 0, CELTIC);
    activate(&mut d, SEAL_OF_THE_ANCIENTS, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn mesmeric_control_locks_positions_in_the_opponents_next_turn() {
    let mut d = duel(&[MESMERIC_CONTROL]);
    up(&mut d, 1, 0, CELTIC);
    activate(&mut d, MESMERIC_CONTROL, vec![]);
    resolve(&mut d);
    to(&mut d, 2, Phase::Main1);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. })));
    to(&mut d, 4, Phase::Main1);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. })));
}

#[test]
fn shifting_shadows_pays_300_to_shuffle_set_monsters() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, SHIFTING_SHADOWS);
    set_monster(&mut d, 0, 0, CELTIC);
    assert!(!has_activation(&d, ST0(0)));
    set_monster(&mut d, 0, 1, MYSTICAL_ELF);
    use_at(&mut d, ST0(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 7700);
    assert!(!has_activation(&d, ST0(0)), "once per turn");
}

// Monsters.

#[test]
fn twinheaded_beast_attacks_twice() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TWINHEADED_BEAST);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert!(can_attack(&d, 0));
}

#[test]
fn legendary_fiend_gains_700_each_standby() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, LEGENDARY_FIEND);
    to(&mut d, 3, Phase::Main1);
    assert_eq!(atk(&d, M0(0)), 2200);
    to(&mut d, 5, Phase::Main1);
    assert_eq!(atk(&d, M0(0)), 2900);
}

#[test]
fn emes_the_infinity_gains_700_per_battle_kill() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, EMES);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(atk(&d, M0(0)), 3200);
}

#[test]
fn des_volstgalph_burns_500_and_grows_with_spells() {
    let mut d = duel(&[POT_OF_GREED]);
    up(&mut d, 0, 0, DES_VOLSTGALPH);
    activate(&mut d, POT_OF_GREED, vec![]);
    resolve(&mut d);
    assert_eq!(atk(&d, M0(0)), 2400);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000 - 500);
}

#[test]
fn karakuri_spider_destroys_a_dark_monster_it_attacks() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, KARAKURI_SPIDER);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn needle_ball_pays_2000_to_burn_1000() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, NEEDLE_BALL);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (6000, 7000));
}

#[test]
fn monster_eye_pays_1000_for_polymerization() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MONSTER_EYE);
    d.players[0].graveyard = vec![POLYMERIZATION];
    activate_at(&mut d, M0(0), vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(hand(&d, 0), vec![POLYMERIZATION]);
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn gale_dogra_pays_3000_to_send_an_extra_deck_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GALE_DOGRA);
    d.players[0].extra = vec![ZOMBIE_WARRIOR];
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(grave(&d, 0), vec![ZOMBIE_WARRIOR]);
    assert_eq!(d.players[0].lp, 5000);
}

#[test]
fn dark_eyes_illusionist_stops_a_monster_attacking() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, DARK_EYES);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    to(&mut d, 2, Phase::Battle);
    assert!(!can_attack(&d, 0));
}

#[test]
fn teva_tribute_summoned_stops_the_opponents_next_attacks() {
    let mut d = duel(&[TEVA]);
    up(&mut d, 0, 0, CELTIC);
    summon(&mut d, TEVA, vec![0]);
    resolve(&mut d);
    up(&mut d, 1, 0, BEWD);
    to(&mut d, 2, Phase::Battle);
    assert!(!can_attack(&d, 0));
    to(&mut d, 4, Phase::Battle);
    assert!(can_attack(&d, 0));
}

#[test]
fn hidden_soldiers_answers_a_summon_with_a_dark_monster() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, HIDDEN_SOLDIERS);
    d.players[1].hand = vec![ARCHFIEND_SOLDIER];
    summon(&mut d, CELTIC, vec![]);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![ARCHFIEND_SOLDIER]);
}

#[test]
fn puppet_master_revives_two_fiends_that_cant_attack() {
    let mut d = duel(&[PUPPET_MASTER]);
    d.turn = 3;
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![ARCHFIEND_SOLDIER, SUMMONED_SKULL];
    summon(&mut d, PUPPET_MASTER, vec![0]);
    settle(&mut d);
    pick(&mut d, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).len(), 3);
    assert_eq!(d.players[0].lp, 6000);
    to_battle(&mut d);
    assert!(!can_attack(&d, at(&d, 0, SUMMONED_SKULL).idx));
}

#[test]
fn inferno_hammer_flips_a_monster_face_down_after_a_kill() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, INFERNO_HAMMER);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    pick(&mut d, vec![M1(1)]);
    resolve(&mut d);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn raiza_puts_a_card_on_top_of_the_deck() {
    let mut d = duel(&[RAIZA]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, RAIZA, vec![0]);
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&BEWD));
}

#[test]
fn oxygeddon_burns_both_players_when_a_pyro_kills_it() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BLAZING_INPACHI);
    up(&mut d, 1, 0, OXYGEDDON);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7200, 8000 - 50 - 800));
}

#[test]
fn return_zombie_comes_back_to_an_empty_hand() {
    let mut d = duel_with(&[], &[]);
    d.players[0].graveyard = vec![RETURN_ZOMBIE];
    d.players[0].deck.clear();
    d.players[0].deck.push(CELTIC);
    to(&mut d, 3, Phase::Standby);
    // The draw filled the hand: nothing to do.
    assert!(grave(&d, 0).contains(&RETURN_ZOMBIE));
}

#[test]
fn relieve_monster_bounces_and_summons_a_level_4() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    set_card(&mut d, 1, 0, RELIEVE_MONSTER);
    d.players[1].hand = vec![CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    activate_at(&mut d, ST1(0), vec![M1(0)]);
    resolve(&mut d);
    assert!(hand(&d, 1).contains(&MYSTICAL_ELF));
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}

// Summoning procedures.

#[test]
fn metalzoa_comes_from_the_deck_for_a_zoa_with_metalmorph() {
    let mut d = duel_with(&[], &[METALZOA]);
    up(&mut d, 0, 0, ZOA);
    set_card(&mut d, 0, 0, METALMORPH);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    let deck = CardRef { player: 0, loc: Location::Deck, idx: d.players[0].deck.iter().position(|&c| c == METALZOA).unwrap() };
    use_at(&mut d, deck);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![METALZOA]);
}

#[test]
fn red_eyes_darkness_dragon_tributes_red_eyes_and_counts_dragons() {
    let mut d = duel(&[RED_EYES_DARKNESS, MONSTER_REBORN]);
    up(&mut d, 0, 0, REBD);
    d.players[0].graveyard = vec![LUSTER_DRAGON, BEWD];
    use_at(&mut d, CardRef::hand(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![RED_EYES_DARKNESS]);
    // Red-Eyes Black Dragon is in the GY now too: 3 Dragons.
    assert_eq!(atk(&d, at(&d, 0, RED_EYES_DARKNESS)), 2400 + 900);
    // Never Special Summoned another way.
    let z = at(&d, 0, RED_EYES_DARKNESS).idx;
    d.players[0].monsters[z] = None;
    d.players[0].graveyard.push(RED_EYES_DARKNESS);
    let reborn = options(&d, hand_ref(&d, 0, MONSTER_REBORN));
    assert!(reborn.iter().all(|t| t.iter().all(|r| d.card_at(*r) != Some(RED_EYES_DARKNESS))));
}

#[test]
fn neo_daedalus_sends_everything_else_to_the_gy_for_umi() {
    let mut d = duel(&[NEO_DAEDALUS, CELTIC]);
    up(&mut d, 0, 0, LEVIA_DRAGON);
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(UMI, Position::FaceUpAttack, 0));
    up(&mut d, 1, 0, BEWD);
    d.players[1].hand = vec![CELTIC];
    use_at(&mut d, CardRef::hand(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![NEO_DAEDALUS]);
    let neo = at(&d, 0, NEO_DAEDALUS);
    use_at(&mut d, neo);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![NEO_DAEDALUS]);
    assert!(monsters(&d, 1).is_empty() && hand(&d, 0).is_empty() && hand(&d, 1).is_empty());
}

#[test]
fn perfectly_ultimate_great_moth_needs_six_turns_of_cocoon() {
    let mut d = duel(&[PUGM]);
    up(&mut d, 0, 0, PETIT_MOTH);
    let mut cocoon = duel_core::state::FieldCard::new(COCOON, Position::FaceUpAttack, 0);
    cocoon.equipped_to = Some(M0(0));
    cocoon.counter = 5;
    d.players[0].spell_traps[0] = Some(cocoon);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    d.players[0].spell_traps[0].as_mut().unwrap().counter = 6;
    use_at(&mut d, CardRef::hand(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![PUGM]);
}

// Statics.

#[test]
fn batteryman_d_keeps_other_thunders_from_attacks() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BATTERYMAN_D);
    up(&mut d, 1, 1, TRIPWIRE_BEAST);
    to_battle(&mut d);
    let targets: Vec<_> = d.legal_actions().into_iter().filter_map(|a| match a {
        Action::Attack { target, .. } => Some(target),
        _ => None,
    }).collect();
    assert_eq!(targets, vec![AttackTarget::Monster(0)]);
}

#[test]
fn hieracosphinx_keeps_face_down_monsters_from_attacks() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, HIERACOSPHINX);
    set_monster(&mut d, 1, 1, MYSTICAL_ELF);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }));
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
}

#[test]
fn gemini_imps_negates_a_discard_and_draws() {
    let mut d = duel_with(&[POT_OF_GREED], &[]);
    let charity = 79571449; // Graceful Charity: draw 3, discard 2
    d.players[0].hand = vec![charity];
    d.players[1].hand = vec![GEMINI_IMPS];
    activate(&mut d, charity, vec![]);
    // Graceful Charity makes its user discard, not Gemini Imps' owner.
    assert!(!has_activation(&d, CardRef::hand(1, 0)));
}

// The Batterymen.

#[test]
fn battery_charger_revives_a_batteryman_for_500() {
    let mut d = duel(&[BATTERY_CHARGER]);
    d.players[0].graveyard = vec![BATTERYMAN_AA];
    activate(&mut d, BATTERY_CHARGER, vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BATTERYMAN_AA]);
    assert_eq!(d.players[0].lp, 7500);
}

#[test]
fn batteryman_aa_counts_its_copies_while_all_share_a_position() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BATTERYMAN_AA);
    up(&mut d, 0, 1, BATTERYMAN_AA);
    assert_eq!((atk(&d, M0(0)), d.def(M0(0))), (2000, 0));
    up_def(&mut d, 0, 1, BATTERYMAN_AA);
    assert_eq!((atk(&d, M0(0)), d.def(M0(0))), (0, 0));
    up_def(&mut d, 0, 0, BATTERYMAN_AA);
    assert_eq!((atk(&d, M0(0)), d.def(M0(0))), (0, 2000));
}

#[test]
fn batteryman_c_powers_up_machines() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BATTERYMAN_C);
    up(&mut d, 0, 1, BATTERYMAN_C);
    up(&mut d, 0, 2, MECHANICALCHASER);
    up(&mut d, 1, 0, MECHANICALCHASER);
    // Each copy gives 500 per copy: 2 copies, 2000.
    assert_eq!((atk(&d, M0(2)), atk(&d, M1(0))), (3850, 1850));
}

#[test]
fn batteryman_charger_summons_a_batteryman_and_counts_thunders() {
    let mut d = duel_with(&[BATTERYMAN_CHARGER], &[BATTERYMAN_D]);
    up(&mut d, 0, 0, CELTIC);
    summon(&mut d, BATTERYMAN_CHARGER, vec![0]);
    settle(&mut d);
    take(&mut d);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert_eq!(atk(&d, at(&d, 0, BATTERYMAN_CHARGER)), 1800 + 600);
}

#[test]
fn batteryman_micro_cell_summons_a_batteryman_from_the_deck() {
    let mut d = duel_with(&[], &[BATTERYMAN_AA]);
    set_monster(&mut d, 0, 0, MICRO_CELL);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MICRO_CELL, BATTERYMAN_AA]);
}

// Sphinx Rock.

#[test]
fn des_wombat_makes_effect_damage_zero() {
    let mut d = duel(&[HINOTAMA]);
    up(&mut d, 1, 0, DES_WOMBAT);
    activate(&mut d, HINOTAMA, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn guardian_statue_flips_down_and_bounces_on_its_flip_summon() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GUARDIAN_STATUE);
    up(&mut d, 1, 0, BEWD);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    to(&mut d, 3, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(hand(&d, 1).contains(&BEWD));
}

#[test]
fn great_spirit_switches_an_earth_monsters_atk_and_def() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, GREAT_SPIRIT);
    up(&mut d, 0, 1, GIANT_SOLDIER);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    take_target(&mut d, M0(1));
    resolve(&mut d);
    assert_eq!((atk(&d, M0(1)), d.def(M0(1))), (2000, 1300));
}

/// Answer the trigger asking now with `target`.
fn take_target(d: &mut Duel, target: CardRef) {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets == &vec![target]))
        .unwrap_or_else(|| panic!("no {target:?} in {:?}", d.legal_actions()));
    d.apply(a).unwrap();
}

// Cybernetic Revolution.

#[test]
fn cyber_archfiend_draws_more_with_an_empty_hand_and_dies_with_a_full_one() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CYBER_ARCHFIEND);
    to(&mut d, 3, Phase::Main1);
    assert_eq!(hand(&d, 0).len(), 2);
    to(&mut d, 4, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn fire_darts_rolls_three_dice_for_damage() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, FIRE_DARTS);
    use_at(&mut d, ST0(0));
    resolve(&mut d);
    let taken = 8000 - d.players[1].lp;
    assert!((300..=1800).contains(&taken) && taken % 100 == 0, "{taken}");
}

// Toons.

#[test]
fn toon_masked_sorcerer_draws_after_a_direct_hit() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 0, 0, TOON_MASKED_SORCERER);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7100);
    assert_eq!(hand(&d, 0).len(), 1);
}

#[test]
fn toon_cannon_soldier_tributes_for_500_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_CANNON_SOLDIER);
    up(&mut d, 0, 1, CELTIC);
    activate_at(&mut d, M0(0), vec![M0(1)]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn toon_defense_turns_an_attack_on_a_small_toon_into_a_direct_one() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, TOON_MASKED_SORCERER);
    face_up(&mut d, 1, 0, TOON_DEFENSE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    if !idle(&d) {
        take(&mut d);
    }
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 5000);
    assert_eq!(monsters(&d, 1), vec![TOON_MASKED_SORCERER]);
}

#[test]
fn toon_briefcase_shuffles_a_summoned_monster_into_the_deck() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 1, 0, TOON_MASKED_SORCERER);
    set_card(&mut d, 1, 0, TOON_BRIEFCASE);
    summon(&mut d, CELTIC, vec![]);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(d.players[0].deck.contains(&CELTIC));
}

// Battle.

#[test]
fn swordsman_from_a_distant_land_dooms_what_it_attacked() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SWORDSMAN);
    up_def(&mut d, 1, 0, GIANT_SOLDIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    // The 5th End Phase from turn 3's: turn 7's.
    to(&mut d, 7, Phase::Main2);
    assert_eq!(monsters(&d, 1), vec![GIANT_SOLDIER]);
    to(&mut d, 8, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn call_of_the_earthbound_picks_the_attack_target() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up_def(&mut d, 1, 1, GIANT_SOLDIER);
    set_card(&mut d, 1, 0, CALL_OF_THE_EARTHBOUND);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    activate_at(&mut d, ST1(0), vec![M1(1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn magical_arm_shield_takes_a_monster_to_be_attacked_instead() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    set_card(&mut d, 1, 0, MAGICAL_ARM_SHIELD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    activate_at(&mut d, ST1(0), vec![M0(1)]);
    resolve(&mut d);
    // Blue-Eyes destroyed its own Celtic Guardian; Mystical Elf is untouched.
    assert_eq!(monsters(&d, 1), vec![MYSTICAL_ELF]);
    assert!(grave(&d, 0).contains(&CELTIC));
}

// Others.

#[test]
fn fiendish_engine_omega_makes_a_token_and_burns_out_after_its_boost() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, FIENDISH_ENGINE);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(atk(&d, M0(0)), 3800);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![ENGINE_TOKEN]);
}

#[test]
fn red_eyes_wyvern_revives_a_red_eyes_if_nothing_was_normal_summoned() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![RED_EYES_WYVERN, REBD];
    to(&mut d, 1, Phase::End);
    // Its one Red-Eyes is picked as it resolves.
    pick(&mut d, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![REBD]);
    assert_eq!(banished(&d, 0), vec![RED_EYES_WYVERN]);
}

#[test]
fn destroyersaurus_discards_itself_for_jurassic_world() {
    let mut d = duel_with(&[DESTROYERSAURUS], &[JURASSIC_WORLD]);
    use_at(&mut d, CardRef::hand(0, 0));
    resolve(&mut d);
    assert_eq!(hand(&d, 0), vec![JURASSIC_WORLD]);
}

#[test]
fn fish_and_kicks_needs_three_banished_water_types() {
    let mut d = duel(&[FISH_AND_KICKS]);
    up(&mut d, 1, 0, BEWD);
    d.players[0].banished = vec![23771716, 36119641];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    d.players[0].banished.push(3732747); // Water Element (Aqua)
    activate(&mut d, FISH_AND_KICKS, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(banished(&d, 1), vec![BEWD]);
}

#[test]
fn marshmallon_glasses_draws_every_attack_to_marshmallon() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, MARSHMALLON);
    up(&mut d, 1, 1, CELTIC);
    face_up(&mut d, 1, 0, MARSHMALLON_GLASSES);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }));
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
}

#[test]
fn spell_of_pain_sends_burn_damage_back() {
    let mut d = duel(&[HINOTAMA]);
    set_card(&mut d, 1, 0, SPELL_OF_PAIN);
    activate(&mut d, HINOTAMA, vec![]);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7500, 8000));
}

#[test]
fn cybernetic_zone_returns_a_machine_fusion_at_double_atk() {
    let mut d = duel(&[CYBERNETIC_ZONE]);
    up(&mut d, 0, 0, XY_DRAGON_CANNON);
    activate(&mut d, CYBERNETIC_ZONE, vec![M0(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    to(&mut d, 1, Phase::End);
    resolve(&mut d);
    assert_eq!(atk(&d, at(&d, 0, XY_DRAGON_CANNON)), 4400);
    to(&mut d, 3, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn sixth_sense_draws_on_a_declared_number_or_mills() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SIXTH_SENSE);
    use_at(&mut d, ST0(0));
    settle(&mut d);
    declare(&mut d, "1");
    assert!(!d.declare_options().iter().any(|(_, l)| l == "1"));
    declare(&mut d, "2");
    resolve(&mut d);
    let drawn = hand(&d, 0).len();
    let milled = grave(&d, 0).iter().filter(|&&c| c == SILVER_FANG).count();
    assert!(drawn == 1 || drawn == 2 || (3..=6).contains(&milled), "drew {drawn}, milled {milled}");
}

// The cards that needed new words.

const DARK_ARTIST: CardId = 72520073;
const TOTAL_DEFENSE_SHOGUN: CardId = 75372290;
const EXARION_UNIVERSE: CardId = 63749102;
const VICTORY_DRAGON: CardId = 44910027;
const EXXOD: CardId = 55737443;
const GOBLIN_FAN: CardId = 4149689;
const CALL_OF_DARKNESS: CardId = 78637313;
const INFERNO_TEMPEST: CardId = 14391920;
const CRIOSPHINX: CardId = 18654201;
const LEVEL_CONVERSION_LAB: CardId = 84397023;
const PREPARE_TO_STRIKE_BACK: CardId = 4483989;
const DNA_CHECKUP: CardId = 27340877;
const AMAZONESS_SCOUTS: CardId = 71209500;
const CYBERNETIC_FUSION_SUPPORT: CardId = 58199906;
const TOON_MASK: CardId = 79447365;
const TOON_DARK_MAGICIAN: CardId = 21296502;
const ATTACK_GUIDANCE_ARMOR: CardId = 3103067;
const MAN_EATER_BUG: CardId = 54652250; // Level 2 flip
const EVACUATION_DEVICE: CardId = 94192409;
const AMAZONESS_SWORDS_WOMAN: CardId = 94004268;
const DARK_HOLE: CardId = 53129443;
const METAL_DRAGON: CardId = 9293977; // Steel Ogre Grotto #1 + Lesser Dragon
const STEEL_OGRE: CardId = 29172562;
const LESSER_DRAGON: CardId = 55444629;

#[test]
fn dark_artist_halves_its_def_against_light_attackers() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MYSTICAL_ELF); // LIGHT, 800
    up(&mut d, 0, 1, CELTIC); // EARTH, 1400
    up_def(&mut d, 1, 0, DARK_ARTIST); // DEF 1400
    to_battle(&mut d);
    attack(&mut d, 1, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![DARK_ARTIST], "1400 against 1400");
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty(), "800 against 700");
}

#[test]
fn total_defense_shogun_defends_once_summoned_and_attacks_with_its_atk() {
    let mut d = duel(&[TOTAL_DEFENSE_SHOGUN]);
    d.turn = 3;
    up(&mut d, 0, 0, MECHANICALCHASER);
    summon(&mut d, TOTAL_DEFENSE_SHOGUN, vec![0]);
    resolve(&mut d);
    let r = at(&d, 0, TOTAL_DEFENSE_SHOGUN);
    assert_eq!(d.players[0].monsters[r.idx].as_ref().unwrap().position, Position::FaceUpDefense);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, r.idx, AttackTarget::Monster(0));
    resolve(&mut d);
    // 1550 ATK, not 2500 DEF: Celtic Guardian is destroyed, 150 damage.
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 7850);
}

#[test]
fn exarion_universe_trades_400_atk_for_piercing() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, EXARION_UNIVERSE);
    up_def(&mut d, 1, 0, CELTIC); // DEF 1200
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    take(&mut d);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 200);
    assert_eq!(atk(&d, M0(0)), 1400);
    to(&mut d, 4, Phase::Main1);
    assert_eq!(atk(&d, M0(0)), 1800);
}

#[test]
fn victory_dragon_needs_three_dragons_and_no_special_summon() {
    let mut d = duel(&[VICTORY_DRAGON]);
    up(&mut d, 0, 0, LUSTER_DRAGON);
    up(&mut d, 0, 1, LUSTER_DRAGON);
    up(&mut d, 0, 2, CELTIC);
    assert!(!can_summon(&d, VICTORY_DRAGON, vec![0, 1, 2]));
    up(&mut d, 0, 2, LUSTER_DRAGON);
    assert!(!can_summon(&d, VICTORY_DRAGON, vec![0, 1]));
    summon(&mut d, VICTORY_DRAGON, vec![0, 1, 2]);
    assert_eq!(monsters(&d, 0), vec![VICTORY_DRAGON]);
}

#[test]
fn exxod_tributes_a_sphinx_and_burns_for_earth_flip_summons() {
    let mut d = duel(&[EXXOD]);
    up(&mut d, 0, 0, HIERACOSPHINX);
    use_at(&mut d, CardRef::hand(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![EXXOD]);
    set_monster(&mut d, 0, 1, GIANT_SOLDIER);
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn goblin_fan_destroys_a_small_flip_summon_before_its_effect() {
    let mut d = duel(&[]);
    face_up(&mut d, 1, 0, GOBLIN_FAN);
    up(&mut d, 1, 0, BEWD);
    set_monster(&mut d, 0, 0, MAN_EATER_BUG);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn call_of_darkness_stops_monster_reborn() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BEWD];
    set_card(&mut d, 1, 0, CALL_OF_DARKNESS);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    // Chained to it: the revived monster goes straight back.
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    let mut gy = grave(&d, 0);
    gy.sort();
    assert_eq!(gy, {
        let mut v = vec![MONSTER_REBORN, BEWD];
        v.sort();
        v
    });
    // Face-up, it keeps Monster Reborn from being activated.
    d.players[0].hand = vec![MONSTER_REBORN];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn inferno_tempest_answers_3000_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    set_card(&mut d, 1, 0, INFERNO_TEMPEST);
    d.players[0].graveyard = vec![CELTIC, POT_OF_GREED];
    d.players[1].graveyard = vec![MYSTICAL_ELF];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(grave(&d, 0), vec![POT_OF_GREED]);
    assert!(grave(&d, 1).iter().all(|&c| c == INFERNO_TEMPEST));
    assert!(d.players[0].deck.iter().chain(&d.players[1].deck).all(|&c| db().get(c).is_some_and(|c| !c.is_monster())));
}

#[test]
fn inferno_tempest_needs_3000() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    set_card(&mut d, 1, 0, INFERNO_TEMPEST);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    // 2500 damage: never offered.
    for _ in 0..20 {
        assert!(!(d.prompt().player == 1 && has_activation(&d, ST1(0))));
        if idle(&d) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.players[1].lp, 5500);
}

#[test]
fn criosphinx_makes_the_returned_monsters_owner_send_a_card() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CRIOSPHINX);
    up(&mut d, 1, 0, BEWD);
    d.players[1].hand = vec![CELTIC];
    set_card(&mut d, 0, 0, EVACUATION_DEVICE);
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    // Blue-Eyes back in the hand, then one card of the hand to the GY.
    assert_eq!(hand(&d, 1).len(), 1);
    assert_eq!(grave(&d, 1).len(), 1);
}

#[test]
fn level_conversion_lab_rolls_the_level_of_a_monster_in_the_hand() {
    for _ in 0..6 {
        let mut d = duel(&[BEWD]);
        set_card(&mut d, 0, 0, LEVEL_CONVERSION_LAB);
        use_at(&mut d, ST0(0));
        resolve(&mut d);
        if grave(&d, 0).contains(&BEWD) {
            continue;
        }
        let level = d.level_of(CardRef::hand(0, 0));
        assert!((2..=6).contains(&level), "{level}");
        // A Level 6 or lower needs 1 Tribute at most.
        up(&mut d, 0, 0, CELTIC);
        assert!(can_summon(&d, BEWD, vec![0]) || can_summon(&d, BEWD, vec![]));
        to(&mut d, 2, Phase::Main1);
        assert_eq!(d.level_of(CardRef::hand(0, 0)), 8);
        return;
    }
}

#[test]
fn prepare_to_strike_back_calls_a_coin_on_an_attack_into_defense() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up_def(&mut d, 1, 0, GIANT_SOLDIER); // DEF 2000
    face_up(&mut d, 1, 0, PREPARE_TO_STRIKE_BACK);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::CallCoin { .. }), "{:?}", d.prompt());
    d.apply(Action::CallCoin { heads: true }).unwrap();
    let pos = d.players[1].monsters[0].as_ref().map(|m| m.position);
    let lp = d.players[1].lp;
    // Right: Giant Soldier is in Attack Position. Wrong: 3000 - 2000.
    assert!(pos == Some(Position::FaceUpAttack) || lp == 7000, "{pos:?} {lp}");
}

#[test]
fn dna_checkup_draws_for_whoever_guessed_wrong() {
    for (guess, drawer) in [(["EARTH", "WATER"], 1), (["FIRE", "WATER"], 0)] {
        let mut d = duel(&[]);
        set_monster(&mut d, 0, 0, CELTIC); // EARTH
        set_card(&mut d, 0, 0, DNA_CHECKUP);
        let before = (hand(&d, 0).len(), hand(&d, 1).len());
        activate_at(&mut d, ST0(0), vec![M0(0)]);
        settle(&mut d);
        declare(&mut d, guess[0]);
        declare(&mut d, guess[1]);
        resolve(&mut d);
        let drawn = (hand(&d, 0).len() - before.0, hand(&d, 1).len() - before.1);
        assert_eq!(drawn, if drawer == 1 { (0, 2) } else { (2, 0) });
    }
}

#[test]
fn amazoness_scouts_shields_the_amazoness_monsters_this_turn() {
    let mut d = duel(&[DARK_HOLE, CELTIC]);
    up(&mut d, 0, 0, AMAZONESS_SCOUTS);
    up(&mut d, 0, 1, AMAZONESS_SWORDS_WOMAN);
    // A Quick Effect: used in a window (full chain stops at its own summon).
    d.set_full_chain(0, true);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| has_activation(d, M0(0)));
    activate_at(&mut d, M0(0), vec![]);
    d.set_full_chain(0, false);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![AMAZONESS_SWORDS_WOMAN, CELTIC]);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![AMAZONESS_SWORDS_WOMAN]);
    // Monster effects can't target it; Spells still can.
    let mut d = duel(&[RAIZA, SHIELD_CRUSH]);
    up_def(&mut d, 0, 0, AMAZONESS_SWORDS_WOMAN);
    up(&mut d, 0, 1, CELTIC);
    d.players[0].monsters[0].as_mut().unwrap().shielded_turn = Some(d.turn);
    summon(&mut d, RAIZA, vec![1]);
    settle(&mut d);
    // Raiza's trigger has nothing it may target.
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(monsters(&d, 0), vec![AMAZONESS_SWORDS_WOMAN, RAIZA]);
    resolve(&mut d);
    assert_eq!(options(&d, hand_ref(&d, 0, SHIELD_CRUSH)), vec![vec![M0(0)]]);
}

#[test]
fn cybernetic_fusion_support_fuses_with_the_gy_and_banishes() {
    let mut d = duel(&[CYBERNETIC_FUSION_SUPPORT, POLYMERIZATION, LESSER_DRAGON]);
    d.players[0].extra = vec![METAL_DRAGON];
    d.players[0].graveyard = vec![STEEL_OGRE];
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(!options(&d, poly).iter().any(|t| t.contains(&CardRef::grave(0, 0))));
    activate(&mut d, CYBERNETIC_FUSION_SUPPORT, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 4000);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    let lesser = hand_ref(&d, 0, LESSER_DRAGON);
    activate_at(&mut d, poly, vec![CardRef::extra(0, 0), CardRef::grave(0, 0), lesser]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![METAL_DRAGON]);
    let mut gone = banished(&d, 0);
    gone.sort();
    let mut mats = vec![STEEL_OGRE, LESSER_DRAGON];
    mats.sort();
    assert_eq!(gone, mats);
}

#[test]
fn toon_mask_summons_a_toon_no_higher_than_the_target() {
    let mut d = duel_with(&[], &[TOON_CANNON_SOLDIER, BEWD]);
    face_up(&mut d, 0, 1, TOON_WORLD);
    up(&mut d, 1, 0, CELTIC); // Level 4
    set_card(&mut d, 0, 0, TOON_MASK);
    d.players[0].hand = vec![91842653]; // Toon Summoned Skull, Level 6
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TOON_CANNON_SOLDIER]);
}

#[test]
fn toon_dark_magician_discards_a_toon_card_for_a_toon_from_the_deck() {
    let mut d = duel_with(&[TOON_DEFENSE], &[TOON_MASKED_SORCERER, TOON_BRIEFCASE]);
    up(&mut d, 0, 0, TOON_DARK_MAGICIAN);
    activate_at(&mut d, M0(0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    declare(&mut d, "Special Summon a Toon monster from your Deck");
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TOON_DARK_MAGICIAN, TOON_MASKED_SORCERER]);
    assert!(grave(&d, 0).contains(&TOON_DEFENSE));
    // With Toon World and no Toon of the opponent's: a direct attack.
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    face_up(&mut d, 0, 0, TOON_WORLD);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
}

#[test]
fn attack_guidance_armor_destroys_the_attacker_or_moves_the_attack() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, MYSTICAL_ELF);
    set_card(&mut d, 1, 0, ATTACK_GUIDANCE_ARMOR);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    // The other effect: Blue-Eyes attacks Mystical Elf instead.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, MYSTICAL_ELF);
    set_card(&mut d, 1, 0, ATTACK_GUIDANCE_ARMOR);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    activate_at(&mut d, ST1(0), vec![M1(1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}
