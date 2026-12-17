//! Effects of the opponent cards first printed from Hobby League 5 to
//! Crossroads of Chaos (2007-2008), imported as partial sets, against the
//! real card database.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

// Cards from earlier sets.
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const FIREGRASS: CardId = 53293545; // EARTH plant 700/600
const DARK_HOLE: CardId = 53129443;
const MST: CardId = 5318639;
const CHANGE_OF_HEART: CardId = 4031928;

// The partial sets.
const CRUSH_CARD_VIRUS: CardId = 57728570;
const GAMBLER_OF_LEGEND: CardId = 2196767; // DARK 500/1400
const MIST_ARCHFIEND: CardId = 28601770; // Level 5, 2400/0
const GOLD_SARCOPHAGUS: CardId = 75500286;
const WICKED_ERASER: CardId = 57793869;
const WICKED_AVATAR: CardId = 21208154;
const WICKED_DREADROOT: CardId = 62180201;
const SILENT_DOOM: CardId = 42534368;
const FIENDS_SANCTUARY: CardId = 24874630;
const METAL_FIEND_TOKEN: CardId = 24874631;
const COPYCAT: CardId = 26376390;
const GAIA_THE_FIERCE_KNIGHT: CardId = 6368038; // a Warrior
const GIGAPLANT: CardId = 53257892; // Level 6, 2400/1200
const GOBLIN_ZOMBIE: CardId = 63665875; // 1100/1050
const METAL_REFLECT_SLIME: CardId = 26905245;
const OWNERS_SEAL: CardId = 9720537;
const THE_SELECTION: CardId = 30888983;
const CEPHALOTUS: CardId = 82116191; // 1850/700
const WORLD_TREE: CardId = 5973663;
const LUCKY_CHANCE: CardId = 96012004;
const TIME_WIZARD: CardId = 71625222; // calls one coin
const BARREL_DRAGON: CardId = 81480460; // tosses 3 coins
const DES_GARDIUS: CardId = 48948935;
const MASK_OF_REMNANTS: CardId = 22610082;
const GRAND_TIKI_ELDER: CardId = 13676474;
const MELCHID: CardId = 86569121;

/// Where `p`'s monster `id` is.
fn at(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::monster(p, d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap())
}

/// The products of this era: every card has effects but the Normal and
/// Ritual Monsters.
#[test]
fn every_2007_partial_card_has_effects_but_those_still_to_do() {
    // With the Ritual Monsters Javelin Beetle, Zera the Mant and Super
    // War-Lion.
    let empty = [48766543, 30208479, 38445524, 26932788, 69123138, 33951077];
    let codes = [
        "jump07b", "cp02", "hl05", "sd10", "sjcs", "ston", "fotb", "ysdj", "pp01", "sjcs07", "jump07", "cp04", "taev", "sdrl",
        "jump07a", "glas", "jump08", "cp05", "le1", "jump08b", "ptdn", "sjcs08", "ptdnse", "sdde", "cp06", "lodt", "lodtse", "pp02",
        "tdgs", "sdzw", "csoc", "gx06",
    ];
    let db = db();
    let mut n = 0;
    for c in db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| codes.contains(&c.set_code.as_str())) {
        n += 1;
        assert_eq!(c.effects.is_empty(), empty.contains(&c.id), "{}", c.name);
    }
    assert_eq!(n, 96);
}

#[test]
fn crush_card_virus_destroys_the_opponents_strong_monsters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GAMBLER_OF_LEGEND);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    d.players[1].hand = vec![SUMMONED_SKULL, FIREGRASS];
    set_card(&mut d, 0, 0, CRUSH_CARD_VIRUS);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    assert_eq!(hand(&d, 1), vec![FIREGRASS]);
}

#[test]
fn mist_archfiend_summoned_without_tributes_dies_in_the_end_phase() {
    let mut d = duel(&[MIST_ARCHFIEND]);
    summon(&mut d, MIST_ARCHFIEND, vec![]);
    resolve(&mut d);
    assert_eq!(d.atk(at(&d, 0, MIST_ARCHFIEND)), 2400);
    to(&mut d, 2, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn gold_sarcophagus_brings_the_card_to_the_hand_two_standbys_later() {
    let mut d = duel_with(&[GOLD_SARCOPHAGUS], &[BEWD]);
    let bewd = CardRef::new(0, Location::Deck, d.players[0].deck.iter().position(|&c| c == BEWD).unwrap());
    activate(&mut d, GOLD_SARCOPHAGUS, vec![bewd]);
    resolve(&mut d);
    assert!(banished(&d, 0).contains(&BEWD));
    to(&mut d, 3, Phase::Main1);
    assert!(!hand(&d, 0).contains(&BEWD));
    to(&mut d, 5, Phase::Main1);
    assert!(hand(&d, 0).contains(&BEWD));
}

#[test]
fn the_wicked_gods_need_three_tributes() {
    let mut d = duel(&[WICKED_ERASER]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    assert!(!can_summon(&d, WICKED_ERASER, vec![0, 1]));
    assert!(can_summon(&d, WICKED_ERASER, vec![0, 1, 2]));
}

#[test]
fn the_wicked_eraser_is_1000_per_opponent_card() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, WICKED_ERASER);
    assert_eq!(d.atk(M0(0)), 0);
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, MST);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2000, 2000));
}

#[test]
fn the_wicked_avatar_is_100_above_the_top_atk_and_locks_spells_and_traps() {
    let mut d = duel(&[WICKED_AVATAR]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, WICKED_AVATAR, vec![0, 1, 2]);
    resolve(&mut d);
    let r = at(&d, 0, WICKED_AVATAR);
    assert_eq!((d.atk(r), d.def(r)), (3100, 3100));
    // The opponent's next turn: their Set Spell can't be activated.
    set_card(&mut d, 1, 0, MST);
    to(&mut d, 2, Phase::Main1);
    assert!(!has_activation(&d, ST1(0)));
}

#[test]
fn the_wicked_dreadroot_halves_every_other_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, WICKED_DREADROOT);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(M0(0)), 4000);
    assert_eq!(d.atk(M0(1)), 700);
    assert_eq!((d.atk(M1(0)), d.def(M1(0))), (1500, 1250));
}

#[test]
fn silent_doom_revives_a_normal_monster_that_cant_attack() {
    let mut d = duel(&[SILENT_DOOM]);
    d.players[0].graveyard = vec![CELTIC];
    activate(&mut d, SILENT_DOOM, vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    let r = at(&d, 0, CELTIC);
    assert_eq!(d.players[0].monsters[r.idx].as_ref().unwrap().position, Position::FaceUpDefense);
    to(&mut d, 3, Phase::Main1);
    let r = at(&d, 0, CELTIC);
    d.apply(Action::ChangePosition { zone: r.idx }).unwrap();
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    assert!(!can_attack(&d, r.idx));
}

#[test]
fn fiends_sanctuarys_token_cant_attack_and_passes_its_battle_damage_on() {
    let mut d = duel(&[FIENDS_SANCTUARY]);
    activate(&mut d, FIENDS_SANCTUARY, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![METAL_FIEND_TOKEN]);
    // The opponent attacks it: they take the damage.
    up(&mut d, 1, 0, CELTIC);
    let r = at(&d, 0, METAL_FIEND_TOKEN);
    d.players[0].monsters[r.idx].as_mut().unwrap().position = Position::FaceUpAttack;
    to(&mut d, 2, Phase::Main1);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    attack(&mut d, 0, AttackTarget::Monster(r.idx));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[1].lp, 8000 - 1400);
}

#[test]
fn copycat_takes_the_original_stats_of_an_opponents_monster() {
    let mut d = duel(&[COPYCAT]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, COPYCAT, vec![]);
    resolve(&mut d);
    let r = at(&d, 0, COPYCAT);
    assert_eq!((d.atk(r), d.def(r)), (3000, 2500));
}

#[test]
fn gigaplant_summoned_again_special_summons_a_plant() {
    let mut d = duel(&[FIREGRASS]);
    up(&mut d, 0, 0, GIGAPLANT);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(monsters(&d, 0).contains(&FIREGRASS));
}

#[test]
fn goblin_zombie_mills_the_opponent_when_it_deals_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GOBLIN_ZOMBIE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(grave(&d, 1).len(), 1);
}

#[test]
fn metal_reflect_slime_is_a_defending_wall_that_cant_attack() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, METAL_REFLECT_SLIME);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    let r = at(&d, 0, METAL_REFLECT_SLIME);
    assert_eq!(d.players[0].monsters[r.idx].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(d.def(r), 3000);
    to(&mut d, 3, Phase::Main1);
    let r = at(&d, 0, METAL_REFLECT_SLIME);
    d.apply(Action::ChangePosition { zone: r.idx }).unwrap();
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    assert!(!can_attack(&d, r.idx));
}

#[test]
fn owners_seal_returns_every_monster_to_its_owner() {
    let mut d = duel(&[CHANGE_OF_HEART, OWNERS_SEAL]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    activate(&mut d, OWNERS_SEAL, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn the_selection_negates_a_summon_sharing_a_type_with_the_field() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 1, 0, GAIA_THE_FIERCE_KNIGHT);
    set_card(&mut d, 1, 0, THE_SELECTION);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| has_activation(d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert!(!monsters(&d, 0).contains(&CELTIC));
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn the_world_tree_counts_destroyed_plants() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, CEPHALOTUS);
    up(&mut d, 1, 0, FIREGRASS);
    face_up(&mut d, 0, 0, WORLD_TREE);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, 2);
}

#[test]
fn gigantic_cephalotus_counts_plants_going_to_the_gy() {
    let mut d = duel(&[MST]);
    up(&mut d, 0, 0, CEPHALOTUS);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    up(&mut d, 1, 0, FIREGRASS);
    d.players[1].monsters[0].as_mut().unwrap().position = Position::FaceUpAttack;
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2050);
}

const ZOMA: CardId = 79852326;
const BLAST_SPHERE: CardId = 26302522;
const TIME_MACHINE: CardId = 80987696;

#[test]
fn zoma_the_spirit_destroyed_by_battle_hits_back_with_the_attackers_atk() {
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, ZOMA);
    up(&mut d, 0, 0, BEWD);
    d.turn_player = 1;
    d.players[1].spell_traps[0].as_mut().unwrap().placed_turn = 0;
    d.turn_player = 0;
    to(&mut d, 2, Phase::Main1);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![ZOMA]);
    to(&mut d, 3, Phase::Main1);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    let z = at(&d, 1, ZOMA);
    attack(&mut d, 0, AttackTarget::Monster(z.idx));
    resolve(&mut d);
    assert!(grave(&d, 1).contains(&ZOMA));
    assert_eq!(d.players[0].lp, 8000 - 3000);
}

#[test]
fn blast_sphere_takes_the_attacker_down_in_its_next_standby_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    set_monster(&mut d, 1, 0, BLAST_SPHERE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![BLAST_SPHERE]);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    to(&mut d, 5, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 5000);
}

#[test]
fn time_machine_brings_back_a_monster_destroyed_by_battle() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, TIME_MACHINE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| has_activation(d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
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

/// The results of each coin toss among `ev`.
fn tosses(ev: &[Event]) -> Vec<Vec<bool>> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn lucky_chance_draws_when_its_call_matches_a_monsters_one_coin() {
    let mut outcomes = [false; 2];
    for seed in 0..16 {
        let mut d = seeded(seed);
        up(&mut d, 0, 0, TIME_WIZARD);
        face_up(&mut d, 1, 0, LUCKY_CHANCE);
        let hand_before = d.players[1].hand.len();
        activate_at(&mut d, CardRef::monster(0, 0), vec![]);
        settle(&mut d);
        // Time Wizard's own call, then Lucky Chance's controller's.
        assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::CallCoin { card: TIME_WIZARD } });
        d.apply(Action::CallCoin { heads: true }).unwrap();
        assert_eq!(d.prompt().player, 1);
        assert!(matches!(d.prompt().kind, PromptKind::CallCoin { .. }));
        let lucky = seed % 2 == 0;
        let ev = d.apply(Action::CallCoin { heads: lucky }).unwrap();
        assert!(ev.contains(&Event::CoinCalled { player: 1, heads: lucky }));
        let t = tosses(&ev);
        assert_eq!(t.len(), 1);
        let right = t[0][0] == lucky;
        outcomes[right as usize] = true;
        // Time Wizard's call (heads) still decides its own effect.
        if t[0][0] {
            assert!(d.players[1].monsters.iter().all(|m| m.is_none()));
        }
        assert_eq!(d.players[1].hand.len(), hand_before + right as usize, "seed {seed}");
    }
    assert_eq!(outcomes, [true, true], "both a right and a wrong call");
}

#[test]
fn lucky_chance_ignores_effects_tossing_more_than_one_coin() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BARREL_DRAGON);
    up(&mut d, 1, 0, CELTIC);
    face_up(&mut d, 0, 0, LUCKY_CHANCE);
    let hand_before = d.players[0].hand.len();
    let mut ev = activate_at(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    ev.extend(resolve(&mut d));
    assert!(!ev.iter().any(|e| matches!(e, Event::CoinCalled { .. })));
    assert_eq!(tosses(&ev).len(), 1);
    assert_eq!(d.players[0].hand.len(), hand_before);
}

#[test]
fn masked_beast_des_gardius_is_summoned_by_tributing_grand_tiki_elder_or_melchid() {
    let mut d = duel(&[DES_GARDIUS]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, FIREGRASS);
    let src = hand_ref(&d, 0, DES_GARDIUS);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    assert!(!has_activation(&d, src));
    up(&mut d, 0, 1, MELCHID);
    assert!(options(&d, src).iter().all(|t| t.contains(&M0(1)) && t.len() == 2));
    up(&mut d, 0, 1, GRAND_TIKI_ELDER);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![DES_GARDIUS]);
    assert_eq!(grave(&d, 0).len(), 2);
}

#[test]
fn masked_beast_des_gardius_leaving_equips_the_mask_and_takes_a_monster_until_it_goes() {
    let mut d = duel_with(&[SUMMONED_SKULL, MST], &[MASK_OF_REMNANTS]);
    up(&mut d, 0, 0, DES_GARDIUS);
    up(&mut d, 1, 0, CELTIC);
    summon(&mut d, SUMMONED_SKULL, vec![0]);
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&DES_GARDIUS));
    assert!(!d.players[0].deck.contains(&MASK_OF_REMNANTS));
    assert_eq!(spell_traps(&d, 0), vec![MASK_OF_REMNANTS]);
    assert!(monsters(&d, 1).is_empty());
    let celtic = at(&d, 0, CELTIC);
    let z = d.players[0].spell_traps.iter().position(|s| s.is_some()).unwrap();
    assert_eq!(d.field_card(ST0(z)).unwrap().equipped_to, Some(celtic));
    // Control goes back once the Mask leaves the field.
    activate(&mut d, MST, vec![ST0(z)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SUMMONED_SKULL]);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}

#[test]
fn the_mask_of_remnants_from_the_hand_shuffles_itself_into_the_deck() {
    let mut d = duel(&[MASK_OF_REMNANTS]);
    activate(&mut d, MASK_OF_REMNANTS, vec![]);
    resolve(&mut d);
    assert!(hand(&d, 0).is_empty());
    assert!(spell_traps(&d, 0).is_empty());
    assert!(grave(&d, 0).is_empty());
    assert!(d.players[0].deck.contains(&MASK_OF_REMNANTS));
}

const VANDALGYON: CardId = 24857466;
const POT: CardId = 55144522;
const MAGIC_JAMMER: CardId = 77414722;
const SEVEN_TOOLS: CardId = 3819470;
const DIVINE_WRATH: CardId = 49010598;
const JUST_DESSERTS: CardId = 24068492; // 500 per monster the opponent controls
const REINFORCEMENTS: CardId = 17814387; // +500 ATK
const TRAP_OF_DARKNESS: CardId = 79766336;
const UNION_ATTACK: CardId = 60399954;

/// Take the effect offered (an optional trigger).
fn accept(d: &mut Duel) {
    settle(d);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("an effect to take");
    d.apply(a).unwrap();
}

#[test]
fn vandalgyon_after_a_counter_trap_negates_a_spell_burns_1500() {
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![VANDALGYON, CELTIC];
    activate(&mut d, POT, vec![]);
    d.apply(Action::Activate { source: ST1(0), targets: vec![CardRef::hand(1, 1)] }).unwrap();
    accept(&mut d);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![VANDALGYON]);
    assert_eq!(d.players[0].lp, 8000 - 1500);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed was negated");
}

#[test]
fn vandalgyon_after_a_counter_trap_negates_a_trap_destroys_a_card() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JUST_DESSERTS);
    up(&mut d, 0, 0, MYSTICAL_ELF);
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, SEVEN_TOOLS);
    d.players[1].hand = vec![VANDALGYON];
    activate_at(&mut d, ST0(0), vec![]);
    d.apply(Action::Activate { source: ST1(0), targets: vec![] }).unwrap();
    accept(&mut d);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000, "only Seven Tools' cost");
    assert_eq!(monsters(&d, 1), vec![CELTIC, VANDALGYON]);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn vandalgyon_after_a_counter_trap_negates_a_monster_effect_revives_a_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TIME_WIZARD);
    set_card(&mut d, 1, 0, DIVINE_WRATH);
    d.players[1].hand = vec![VANDALGYON, CELTIC];
    d.players[1].graveyard = vec![BEWD];
    activate_at(&mut d, M0(0), vec![]);
    d.apply(Action::Activate { source: ST1(0), targets: vec![CardRef::hand(1, 1)] }).unwrap();
    accept(&mut d);
    resolve(&mut d);
    let mut mine = monsters(&d, 1);
    mine.sort();
    let mut want = vec![VANDALGYON, BEWD];
    want.sort();
    assert_eq!(mine, want);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn vandalgyon_stays_in_the_hand_without_a_counter_trap() {
    let mut d = duel(&[POT]);
    d.players[1].hand = vec![VANDALGYON];
    activate(&mut d, POT, vec![]);
    resolve(&mut d);
    assert_eq!(hand(&d, 1), vec![VANDALGYON]);
}

#[test]
fn trap_of_darkness_pays_1000_to_use_a_normal_trap_in_the_gy() {
    let mut d = duel(&[]);
    d.players[0].lp = 3000;
    d.players[0].graveyard = vec![JUST_DESSERTS];
    set_card(&mut d, 0, 0, TRAP_OF_DARKNESS);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    activate_at(&mut d, ST0(0), vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 2000);
    assert_eq!(d.players[1].lp, 8000 - 1000);
    assert_eq!(banished(&d, 0), vec![JUST_DESSERTS]);
    assert_eq!(grave(&d, 0), vec![TRAP_OF_DARKNESS]);
}

#[test]
fn trap_of_darkness_needs_3000_lp_or_less_and_a_usable_trap() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![JUST_DESSERTS];
    set_card(&mut d, 0, 0, TRAP_OF_DARKNESS);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].lp = 3500;
    assert!(!has_activation(&d, ST0(0)));
    d.players[0].lp = 3000;
    assert!(has_activation(&d, ST0(0)));
    // Just Desserts needs an opponent's monster.
    d.players[1].monsters[0] = None;
    assert!(!has_activation(&d, ST0(0)));
}

#[test]
fn trap_of_darkness_makes_the_copied_traps_choice_as_it_resolves() {
    let mut d = duel(&[]);
    d.players[0].lp = 2000;
    d.players[0].graveyard = vec![REINFORCEMENTS];
    set_card(&mut d, 0, 0, TRAP_OF_DARKNESS);
    up(&mut d, 0, 0, CELTIC);
    activate_at(&mut d, ST0(0), vec![CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400 + 500);
    assert_eq!(banished(&d, 0), vec![REINFORCEMENTS]);
}

#[test]
fn union_attack_adds_the_others_atk_in_the_battle_phase_without_battle_damage() {
    let mut d = duel(&[UNION_ATTACK]);
    d.turn = 3;
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    up(&mut d, 0, 2, SUMMONED_SKULL);
    up_def(&mut d, 0, 3, BEWD);
    activate(&mut d, UNION_ATTACK, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1400, "not before the Battle Phase");
    to_battle(&mut d);
    assert_eq!(d.atk(M0(0)), 1400 + 800 + 2500, "not the Defense Position Blue-Eyes");
    assert!(!can_attack(&d, 1) && !can_attack(&d, 2));
    assert!(can_attack(&d, 0));
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}
