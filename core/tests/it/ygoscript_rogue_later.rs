//! Later cards Rogue Mode uses, scripted after the two batches: Gold
//! Sarcophagus, Batteryman Micro-Cell, Mist Archfiend, Tour of Doom and
//! Cybernetic Zone.
use super::ygoscript_rogue_s4::*;
use super::ygoscript_the_new_ruler::*;
use duel_core::state::FieldCard;
use duel_core::*;

const METAL_DRAGON: CardId = 9293977; // machine fusion 1850

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn banished(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].banished.iter().copied().collect()
}

#[test]
fn gold_sarcophagus_returns_the_card_in_the_second_standby_phase() {
    let mut d = duel(&[GOLD_SARCOPHAGUS]);
    d.players[0].deck = std::iter::once(BLUE_EYES_WHITE_DRAGON).chain(std::iter::repeat_n(SILVER_FANG, 10)).collect::<Vec<_>>().into();
    play(&mut d, hand0(), |_| true);
    let gone = banished(&d, 0);
    assert_eq!(gone.len(), 1);
    let card = gone[0];
    assert!(in_grave(&d, 0, GOLD_SARCOPHAGUS));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(banished(&d, 0), vec![card], "the 1st Standby Phase");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].hand.contains(&card), "the 2nd Standby Phase");
    assert!(banished(&d, 0).is_empty());
}

#[test]
fn batteryman_micro_cell_summons_a_batteryman_when_flipped() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![BATTERYMAN_MICRO_CELL, BATTERYMAN_C, BATTERYMAN_CHARGER].into();
    place(&mut d, 0, 0, BATTERYMAN_MICRO_CELL, Position::FaceDownDefense);
    d.players[0].monsters[0].as_mut().unwrap().placed_turn = 0;
    flip(&mut d, 0);
    // Level 4 or lower, not itself: only Batteryman C.
    assert!(monsters(&d, 0).contains(&BATTERYMAN_C), "{:?}", monsters(&d, 0));
    assert!(!monsters(&d, 0).contains(&BATTERYMAN_CHARGER));
}

#[test]
fn batteryman_micro_cell_draws_only_once_it_has_been_flipped() {
    for flipped in [false, true] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
        atk_pos(&mut d, 1, 0, BATTERYMAN_MICRO_CELL);
        if flipped {
            d.players[1].monsters[0].as_mut().unwrap().flipped_turn = Some(1);
        }
        let hand = d.players[1].hand.len();
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, BATTERYMAN_MICRO_CELL));
        assert_eq!(d.players[1].hand.len(), hand + flipped as usize, "flipped: {flipped}");
    }
}

#[test]
fn mist_archfiend_is_summoned_without_tributes_and_destroys_itself() {
    let mut d = duel(&[MIST_ARCHFIEND]);
    let actions = d.legal_actions();
    assert!(actions.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    assert!(!actions.contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }), "not Set without Tributes");
    summon(&mut d, vec![]);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(in_grave(&d, 0, MIST_ARCHFIEND));
    assert_eq!(lp(&d)[0], 7000);
}

#[test]
fn mist_archfiend_tribute_summoned_stays() {
    let mut d = duel(&[MIST_ARCHFIEND]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    summon(&mut d, vec![0]);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&MIST_ARCHFIEND));
    assert_eq!(lp(&d)[0], 8000);
}

#[test]
fn tour_of_doom_locks_the_opponents_or_its_users_normal_summons() {
    let mut seen = [false, false];
    for seed in 0..40 {
        let mut d = seeded(&[], seed);
        d.players[0].spell_traps[0] = Some(FieldCard::new(TOUR_OF_DOOM, Position::FaceUpAttack, 0));
        // Player 1's turn: the coin is tossed in their Standby Phase.
        next_turn(&mut d, Phase::Main1);
        d.players[1].hand = vec![SILVER_FANG].into();
        let actions = d.legal_actions();
        let heads = !actions.iter().any(|a| matches!(a, Action::NormalSummon { .. }));
        if heads {
            assert!(actions.iter().any(|a| matches!(a, Action::SetMonster { .. })), "a Set is still allowed");
            seen[0] = true;
        } else {
            // Tails: its user can't Normal Summon in their next turn.
            next_turn(&mut d, Phase::Main1);
            d.players[0].hand = vec![SILVER_FANG].into();
            let mine = d.legal_actions();
            assert!(!mine.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
            assert!(mine.iter().any(|a| matches!(a, Action::SetMonster { .. })));
            seen[1] = true;
        }
    }
    assert_eq!(seen, [true, true], "both faces of the coin");
}

#[test]
fn cybernetic_zone_returns_the_fusion_doubled_then_destroys_it() {
    let mut d = duel(&[CYBERNETIC_ZONE]);
    atk_pos(&mut d, 0, 0, METAL_DRAGON);
    let base = atk(&d, 0, 0);
    play(&mut d, hand0(), any);
    assert_eq!(banished(&d, 0), vec![METAL_DRAGON]);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(METAL_DRAGON)).expect("back on the field");
    assert_eq!(atk(&d, 0, z), base * 2);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, z), Some(METAL_DRAGON), "the opponent's Standby Phase doesn't count");
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, METAL_DRAGON), "destroyed in its controller's next Standby Phase");
}

#[test]
fn cybernetic_zone_needs_a_machine_fusion() {
    let mut d = duel(&[CYBERNETIC_ZONE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
}

const BOOK_OF_MOON: CardId = 14087893;
const POT_OF_GREED: CardId = 55144522;
const POLYMERIZATION: CardId = 24094653;
const QUEENS_KNIGHT: CardId = 25652259;
const JACKS_KNIGHT: CardId = 90876561;
const KINGS_KNIGHT: CardId = 64788463;
const THE_SEAL_OF_ORICHALCOS: CardId = 48179391;

/// Pass every window until `source` can be activated, and activate it.
fn answer_with(d: &mut Duel, source: CardRef) {
    for _ in 0..20 {
        if let Some(a) = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source)) {
            d.apply(a).unwrap();
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("{source:?} was never offered");
}

#[test]
fn arcana_knight_joker_negates_a_spell_that_targets_it_by_discarding_a_spell() {
    let mut d = duel(&[BOOK_OF_MOON, POT_OF_GREED]);
    atk_pos(&mut d, 0, 0, ARCANA_KNIGHT_JOKER);
    start(&mut d, hand0(), |t| t.contains(&m(0, 0)));
    answer_with(&mut d, m(0, 0));
    run(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack, "Book of Moon negated");
    assert!(in_grave(&d, 0, POT_OF_GREED), "a Spell discarded for a Spell");
}

#[test]
fn arcana_knight_joker_needs_a_card_of_the_same_type() {
    let mut d = duel(&[BOOK_OF_MOON, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, ARCANA_KNIGHT_JOKER);
    start(&mut d, hand0(), |t| t.contains(&m(0, 0)));
    for _ in 0..6 {
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == m(0, 0))), "only a monster to discard");
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
}

fn seal(d: &mut Duel, p: PlayerId) {
    d.players[p].field_zone = Some(FieldCard::new(THE_SEAL_OF_ORICHALCOS, Position::FaceUpAttack, 0));
}

#[test]
fn the_seal_of_orichalcos_destroys_special_summoned_monsters_and_boosts() {
    let mut d = duel(&[THE_SEAL_OF_ORICHALCOS]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    d.players[0].monsters[1].as_mut().unwrap().special = true;
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(atk(&d, 0, 0), 3500);
}

#[test]
fn the_seal_of_orichalcos_stops_fusion_summons() {
    for sealed in [false, true] {
        let mut d = duel(&[POLYMERIZATION, QUEENS_KNIGHT, JACKS_KNIGHT, KINGS_KNIGHT]);
        d.players[0].extra = vec![ARCANA_KNIGHT_JOKER].into();
        if sealed {
            seal(&mut d, 0);
        }
        assert_eq!(options_at(&d, hand0()).is_empty(), sealed);
    }
}

#[test]
fn the_seal_of_orichalcos_shields_the_lowest_atk_with_two_attackers() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
    seal(&mut d, 1);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, BLUE_EYES_WHITE_DRAGON, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Monster(0)), "one face-up Attack Position monster");
    atk_pos(&mut d, 1, 1, BLUE_EYES_WHITE_DRAGON);
    let options = attack_options(&d, 0);
    assert!(!options.contains(&AttackTarget::Monster(0)), "{options:?}");
    assert!(options.contains(&AttackTarget::Monster(1)));
}

#[test]
fn the_seal_of_orichalcos_survives_one_destruction_a_turn() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON, MYSTICAL_SPACE_TYPHOON]);
    seal(&mut d, 0);
    play(&mut d, hand0(), |t| t.contains(&CardRef::field_zone(0)));
    assert!(d.players[0].field_zone.is_some(), "the first time");
    play(&mut d, hand0(), |t| t.contains(&CardRef::field_zone(0)));
    assert!(d.players[0].field_zone.is_none(), "the second time this turn");
}

const LEGION_THE_FIEND_JESTER: CardId = 25280974;
const MAUSOLEUM_OF_THE_EMPEROR: CardId = 80921533;
const DARK_MAGICIAN_GIRL: CardId = 38033121;
const DARK_MAGICIAN_DB: CardId = 36996508;

fn summon_of(d: &Duel, id: CardId) -> Vec<Action> {
    let at = hand_ref(d, 0, id).idx;
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } if *hand_idx == at)).collect()
}

#[test]
fn legion_gives_one_more_tribute_summon_of_a_spellcaster() {
    let mut d = duel(&[SILVER_FANG, DARK_MAGICIAN_GIRL, SUMMONED_SKULL]);
    atk_pos(&mut d, 0, 0, LEGION_THE_FIEND_JESTER);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    let fang = hand_ref(&d, 0, SILVER_FANG).idx;
    d.apply(Action::NormalSummon { hand_idx: fang, tributes: vec![] }).unwrap();
    run(&mut d);
    assert!(summon_of(&d, SUMMONED_SKULL).is_empty(), "not a Fiend");
    let girl = summon_of(&d, DARK_MAGICIAN_GIRL);
    assert!(!girl.is_empty() && girl.iter().all(|a| matches!(a, Action::NormalSummon { tributes, .. } if !tributes.is_empty())), "{girl:?}");
    let tribute_fang = girl.into_iter().find(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes == &vec![1])).unwrap();
    d.apply(tribute_fang).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&DARK_MAGICIAN_GIRL));
    assert!(summon_of(&d, SUMMONED_SKULL).is_empty(), "once a turn");
}

#[test]
fn legion_used_first_keeps_the_normal_summon() {
    let mut d = duel(&[DARK_MAGICIAN_GIRL, SUMMONED_SKULL]);
    atk_pos(&mut d, 0, 0, LEGION_THE_FIEND_JESTER);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    let girl = hand_ref(&d, 0, DARK_MAGICIAN_GIRL).idx;
    d.apply(Action::NormalSummon { hand_idx: girl, tributes: vec![1] }).unwrap();
    run(&mut d);
    assert!(!summon_of(&d, SUMMONED_SKULL).is_empty(), "the Normal Summon is still there");
}

#[test]
fn legion_sent_from_the_field_adds_a_spellcaster_normal_monster() {
    let mut d = duel(&[DARK_MAGICIAN_GIRL]);
    d.players[0].deck = vec![SILVER_FANG, DARK_MAGICIAN_DB, SILVER_FANG].into();
    atk_pos(&mut d, 0, 0, LEGION_THE_FIEND_JESTER);
    let girl = hand_ref(&d, 0, DARK_MAGICIAN_GIRL).idx;
    d.apply(Action::NormalSummon { hand_idx: girl, tributes: vec![0] }).unwrap();
    run(&mut d);
    assert!(d.players[0].hand.contains(&DARK_MAGICIAN_DB));
}

fn mausoleum(d: &mut Duel, p: PlayerId) {
    d.players[p].field_zone = Some(FieldCard::new(MAUSOLEUM_OF_THE_EMPEROR, Position::FaceUpAttack, 0));
}

#[test]
fn mausoleum_summons_a_level_6_for_1000_lp_without_tributes() {
    let mut d = duel(&[SUMMONED_SKULL]);
    mausoleum(&mut d, 0);
    let lp = d.players[0].lp;
    play(&mut d, CardRef::field_zone(0), any);
    assert_eq!(d.players[0].lp, lp - 1000);
    assert!(matches!(d.prompt().kind, PromptKind::SummonOrSet { .. }), "{:?}", d.prompt());
    assert_eq!(d.legal_actions(), vec![Action::NormalSummon { hand_idx: 0, tributes: vec![] }], "no Set");
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SUMMONED_SKULL]);
    d.players[0].hand = vec![SILVER_FANG].into();
    assert!(summon_of(&d, SILVER_FANG).is_empty(), "it was the Normal Summon");
}

#[test]
fn mausoleum_needs_a_monster_that_takes_that_many_tributes() {
    let mut d = duel(&[SILVER_FANG]);
    mausoleum(&mut d, 0);
    assert!(options_at(&d, CardRef::field_zone(0)).is_empty());
    d.players[0].hand = vec![DARK_MAGICIAN_DB].into();
    let lp = d.players[0].lp;
    play(&mut d, CardRef::field_zone(0), any);
    assert_eq!(d.players[0].lp, lp - 2000, "2 Tributes: 2000");
}

#[test]
fn mausoleum_is_the_turn_players() {
    let mut d = duel(&[]);
    mausoleum(&mut d, 1);
    d.players[0].hand = vec![SUMMONED_SKULL].into();
    assert!(!options_at(&d, CardRef::field_zone(1)).is_empty());
}

const VANDALGYON: CardId = 24857466;
const MAGIC_JAMMER: CardId = 77414722;
const SEVEN_TOOLS: CardId = 3819470;
const JAR_OF_GREED: CardId = 83968380;

/// Player 1 activates `card` from `from`; player 0 answers with the Counter
/// Trap at `st(0, 0)`, discarding (if it costs a discard) the card that
/// isn't Van'Dalgyon.
fn counter(d: &mut Duel, from: CardRef) {
    d.apply(Action::Activate { source: from, targets: vec![] }).unwrap();
    let keep = hand_ref(d, 0, VANDALGYON);
    assert!(respond(d, st(0, 0), |t| !t.contains(&keep)), "{:?}", d.prompt());
}

#[test]
fn vandalgyon_after_a_counter_trap_negates_a_spell_deals_1500() {
    let mut d = theirs(&[VANDALGYON, SILVER_FANG], &[POT_OF_GREED]);
    set_trap(&mut d, 0, 0, MAGIC_JAMMER);
    let lp = d.players[1].lp;
    counter(&mut d, CardRef::hand(1, 0));
    let van = hand_ref(&d, 0, VANDALGYON);
    assert!(respond(&mut d, van, any), "offered from the hand: {:?}", d.prompt());
    run(&mut d);
    assert!(monsters(&d, 0).contains(&VANDALGYON));
    assert_eq!(d.players[1].lp, lp - 1500);
}

#[test]
fn vandalgyon_after_a_trap_is_negated_destroys_a_card() {
    let mut d = theirs(&[VANDALGYON], &[]);
    set_trap(&mut d, 0, 0, SEVEN_TOOLS);
    set_trap(&mut d, 1, 0, JAR_OF_GREED);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    let lp = d.players[1].lp;
    counter(&mut d, st(1, 0));
    let van = hand_ref(&d, 0, VANDALGYON);
    assert!(respond(&mut d, van, any), "{:?}", d.prompt());
    run(&mut d);
    assert!(monsters(&d, 0).contains(&VANDALGYON));
    assert!(in_grave(&d, 1, SILVER_FANG), "the Trap part destroyed it");
    assert_eq!(d.players[1].lp, lp, "no Spell negated");
}

#[test]
fn vandalgyon_not_without_a_counter_trap() {
    let mut d = theirs(&[VANDALGYON], &[POT_OF_GREED]);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    for _ in 0..6 {
        assert!(options_at(&d, hand_ref(&d, 0, VANDALGYON)).is_empty());
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn only_one_vandalgyon_uses_a_negation() {
    let mut d = theirs(&[VANDALGYON, VANDALGYON, SILVER_FANG], &[POT_OF_GREED]);
    set_trap(&mut d, 0, 0, MAGIC_JAMMER);
    counter(&mut d, CardRef::hand(1, 0));
    let van = hand_ref(&d, 0, VANDALGYON);
    assert!(respond(&mut d, van, any));
    run(&mut d);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == VANDALGYON).count(), 1);
}

const GIGAPLANT_ID: CardId = 53257892;
const BASIC_INSECT: CardId = 89091579;

#[test]
fn gigaplant_needs_a_gemini_summon_for_its_effect() {
    let mut d = duel(&[BASIC_INSECT, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, GIGAPLANT_ID);
    // Only the Gemini Summon: no targets, no chain.
    assert_eq!(options_at(&d, m(0, 0)), [Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert!(d.chain().is_empty());
    assert!(d.players[0].monsters[0].as_ref().unwrap().gemini);
    assert!(summon_of(&d, SILVER_FANG).is_empty(), "it was the Normal Summon");
    // Now its effect.
    play(&mut d, m(0, 0), any);
    assert!(monsters(&d, 0).contains(&BASIC_INSECT));
    assert!(options_at(&d, m(0, 0)).is_empty(), "once per turn");
}

#[test]
fn gigaplant_no_gemini_summon_once_the_normal_summon_is_used() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, GIGAPLANT_ID);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn gigaplant_turned_face_down_is_a_normal_monster_again() {
    let mut d = duel(&[BOOK_OF_MOON]);
    atk_pos(&mut d, 0, 0, GIGAPLANT_ID);
    d.players[0].monsters[0].as_mut().unwrap().gemini = true;
    play(&mut d, hand0(), |t| t.contains(&m(0, 0)));
    assert!(!d.players[0].monsters[0].as_ref().unwrap().gemini);
}

const CYBERNETIC_FUSION_SUPPORT: CardId = 58199906;
const STEEL_OGRE_GROTTO_1: CardId = 29172562;
const LESSER_DRAGON: CardId = 55444629;

#[test]
fn cybernetic_fusion_support_fuses_a_machine_from_the_graveyard_banishing_the_materials() {
    let mut d = duel(&[CYBERNETIC_FUSION_SUPPORT, POLYMERIZATION]);
    d.players[0].extra = vec![METAL_DRAGON].into();
    d.players[0].graveyard = vec![STEEL_OGRE_GROTTO_1, LESSER_DRAGON].into();
    assert!(options_at(&d, hand_ref(&d, 0, POLYMERIZATION)).is_empty(), "not before it resolves");
    let lp = d.players[0].lp;
    let at = hand_ref(&d, 0, CYBERNETIC_FUSION_SUPPORT);
    play(&mut d, at, any);
    assert_eq!(d.players[0].lp, lp / 2);
    let at = hand_ref(&d, 0, POLYMERIZATION);
    play(&mut d, at, any);
    assert_eq!(monsters(&d, 0), vec![METAL_DRAGON]);
    assert!(d.players[0].graveyard.iter().all(|&c| c != STEEL_OGRE_GROTTO_1 && c != LESSER_DRAGON), "banished, not in the GY");
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn cybernetic_fusion_support_is_for_machines_only_and_once() {
    let mut d = duel(&[CYBERNETIC_FUSION_SUPPORT, POLYMERIZATION, POLYMERIZATION]);
    d.players[0].extra = vec![ARCANA_KNIGHT_JOKER, METAL_DRAGON].into();
    d.players[0].graveyard = vec![QUEENS_KNIGHT, JACKS_KNIGHT, KINGS_KNIGHT, STEEL_OGRE_GROTTO_1, LESSER_DRAGON, STEEL_OGRE_GROTTO_1, LESSER_DRAGON].into();
    let at = hand_ref(&d, 0, CYBERNETIC_FUSION_SUPPORT);
    play(&mut d, at, any);
    let options = options_at(&d, hand_ref(&d, 0, POLYMERIZATION));
    assert!(!options.is_empty() && options.iter().all(|t| t[0] == CardRef::extra(0, 1)), "the Warrior can't: {options:?}");
    let at = hand_ref(&d, 0, POLYMERIZATION);
    play(&mut d, at, any);
    assert!(options_at(&d, hand_ref(&d, 0, POLYMERIZATION)).is_empty(), "used up");
}

const LUCKY_CHANCE: CardId = 96012004;
const MS_JUDGE: CardId = 86767655;
const PROTON_BLAST: CardId = 49511705;
const WIZARD: CardId = 71625222; // Time Wizard: 1 called coin
const BARREL: CardId = 81480460; // Barrel Dragon: 3 coins

/// Player 0's Main Phase 1 of turn 1, Decks of Silver Fang, no hands,
/// coins from `seed`.
fn coin_duel(seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..DuelConfig::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand.clear();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn face_up_trap(d: &mut Duel, p: PlayerId, z: usize, id: CardId) {
    d.players[p].spell_traps[z] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// Answer everything till the chain is done: Heads, the first declaration,
/// yes, the first pick.
fn settle(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
        let a = match d.prompt().kind {
            PromptKind::Idle => break,
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: true },
            PromptKind::Declare { .. } => Action::Declare { index: 0 },
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            _ => {
                let actions = d.legal_actions();
                actions.iter().find(|a| !matches!(a, Action::Pass)).or(actions.first()).cloned().expect("an answer")
            }
        };
        ev.extend(d.apply(a).unwrap());
    }
    ev
}

fn tosses(ev: &[Event]) -> Vec<Vec<bool>> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results.clone()),
            _ => None,
        })
        .collect()
}

fn activated(ev: &[Event], id: CardId) -> bool {
    ev.iter().any(|e| matches!(e, Event::Activate { card, .. } if *card == id))
}

#[test]
fn lucky_chance_draws_after_its_right_call() {
    let mut seen = [false; 2];
    for seed in 0..32 {
        let mut d = coin_duel(seed);
        face_up_trap(&mut d, 0, 0, LUCKY_CHANCE);
        atk_pos(&mut d, 0, 0, WIZARD);
        let mut ev = d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
        assert!(activated(&ev, LUCKY_CHANCE), "its effect is activated in chain");
        ev.extend(settle(&mut d));
        let t = tosses(&ev);
        assert_eq!(t.len(), 1, "{t:?}");
        // Heads called for Lucky Chance (the first declaration).
        let right = t[0][0];
        assert_eq!(d.players[0].hand.len(), right as usize, "seed {seed}: {t:?}");
        seen[right as usize] = true;
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn lucky_chance_not_for_three_coins_or_twice_a_chain() {
    let mut d = coin_duel(1);
    face_up_trap(&mut d, 0, 0, LUCKY_CHANCE);
    atk_pos(&mut d, 0, 0, BARREL);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    let ev = d.apply(Action::Activate { source: m(0, 0), targets: vec![m(1, 0)] }).unwrap();
    assert!(!activated(&ev, LUCKY_CHANCE), "Barrel Dragon tosses 3");
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn lucky_chance_activated_in_chain_may_call() {
    let mut seen = [false; 2];
    for seed in 0..32 {
        let mut d = coin_duel(seed);
        d.players[0].spell_traps[0] = Some(FieldCard::new(LUCKY_CHANCE, Position::FaceDownDefense, 0));
        atk_pos(&mut d, 0, 0, WIZARD);
        d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
        answer_with(&mut d, st(0, 0));
        let ev = settle(&mut d);
        let t = tosses(&ev);
        let right = t[0][0];
        assert_eq!(d.players[0].hand.len(), right as usize, "seed {seed}");
        seen[right as usize] = true;
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn ms_judge_negates_on_two_heads_once_a_turn() {
    let mut seen = [false; 2];
    for seed in 0..32 {
        let mut d = coin_duel(seed);
        atk_pos(&mut d, 1, 0, MS_JUDGE);
        d.players[0].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
        let mut ev = d.apply(Action::Activate { source: hand0(), targets: vec![] }).unwrap();
        ev.extend(settle(&mut d));
        let t = tosses(&ev);
        assert_eq!(t.len(), 1, "2 coins before Pot of Greed resolves");
        assert_eq!(t[0].len(), 2);
        let negated = t[0] == [true, true];
        // 1 Pot of Greed left, and 2 drawn unless negated.
        assert_eq!(d.players[0].hand.len(), 1 + if negated { 0 } else { 2 }, "seed {seed}");
        seen[negated as usize] = true;
        let at = hand_ref(&d, 0, POT_OF_GREED);
        let mut ev = d.apply(Action::Activate { source: at, targets: vec![] }).unwrap();
        ev.extend(settle(&mut d));
        assert!(tosses(&ev).is_empty(), "once per turn");
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn ms_judge_leaves_its_own_players_effects() {
    let mut d = coin_duel(0);
    atk_pos(&mut d, 0, 1, MS_JUDGE);
    d.players[0].hand = vec![POT_OF_GREED].into();
    let mut ev = d.apply(Action::Activate { source: hand0(), targets: vec![] }).unwrap();
    ev.extend(settle(&mut d));
    assert!(tosses(&ev).is_empty());
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn proton_blast_applies_its_heads_after_the_coin_effect() {
    let mut seen = [false; 4];
    for seed in 0..48 {
        let mut d = coin_duel(seed);
        face_up_trap(&mut d, 0, 0, PROTON_BLAST);
        atk_pos(&mut d, 0, 0, BARREL);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        atk_pos(&mut d, 1, 1, SILVER_FANG);
        d.players[1].hand = vec![SILVER_FANG].into();
        let mut ev = d.apply(Action::Activate { source: m(0, 0), targets: vec![m(1, 0)] }).unwrap();
        ev.extend(settle(&mut d));
        let t = tosses(&ev);
        assert_eq!(t.len(), 1);
        let heads = t[0].iter().filter(|&&h| h).count();
        seen[heads] = true;
        assert_eq!(lp(&d)[1], if heads >= 1 { 7500 } else { 8000 }, "seed {seed}: {t:?}");
        // Barrel Dragon's target, then Proton Blast's pick.
        let left = (0..5).filter(|&z| monster(&d, 1, z).is_some()).count();
        assert_eq!(left, match heads { 0 | 1 => 2, _ => 0 }, "seed {seed}");
        assert_eq!(d.players[1].hand.len(), (heads < 3) as usize, "seed {seed}");
    }
    assert!(seen[1] && seen[2] && seen[3], "{seen:?}");
}

#[test]
fn proton_blast_once_a_turn() {
    let mut d = coin_duel(3);
    face_up_trap(&mut d, 0, 0, PROTON_BLAST);
    atk_pos(&mut d, 0, 0, BARREL);
    atk_pos(&mut d, 0, 1, BARREL);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    let mut hits = 0;
    for z in 0..2 {
        let before = lp(&d)[1];
        let ev = d.apply(Action::Activate { source: m(0, z), targets: vec![m(1, 0)] }).unwrap();
        let mut ev = ev;
        ev.extend(settle(&mut d));
        let heads = tosses(&ev)[0].iter().filter(|&&h| h).count();
        if heads > 0 {
            hits += 1;
            if hits == 2 {
                assert_eq!(lp(&d)[1], before, "used this turn");
            }
        }
        // A new target if the first was destroyed.
        if monster(&d, 1, 0).is_none() {
            atk_pos(&mut d, 1, 0, SILVER_FANG);
        }
    }
    assert!(lp(&d)[1] >= 7500);
}

#[test]
fn proton_blast_from_the_graveyard_makes_every_coin_heads() {
    for seed in 0..8 {
        let mut d = coin_duel(seed);
        d.players[0].graveyard = vec![PROTON_BLAST].into();
        atk_pos(&mut d, 0, 0, BARREL);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        d.apply(Action::Activate { source: m(0, 0), targets: vec![m(1, 0)] }).unwrap();
        answer_with(&mut d, CardRef::new(0, Location::Grave, 0));
        let ev = settle(&mut d);
        assert!(banished(&d, 0).contains(&PROTON_BLAST));
        assert!(monster(&d, 1, 0).is_none(), "seed {seed}: {:?}", tosses(&ev));
    }
}

#[test]
fn proton_blast_graveyard_effect_needs_two_coins() {
    let mut d = coin_duel(0);
    d.players[0].graveyard = vec![PROTON_BLAST].into();
    atk_pos(&mut d, 0, 0, WIZARD);
    d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
    for _ in 0..4 {
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Grave)));
        d.apply(Action::Pass).unwrap();
    }
}

const TIKI_PEACE: CardId = 14554127;
const ROYAL_DECREE: CardId = 51452091;
const SPELL_PURIFICATION: CardId = 1669772; // a Normal Trap

/// Tiki Peace Special Summoned by its own effect in player 0's zone 0.
fn tiki_peace(d: &mut Duel) {
    let mut f = FieldCard::new(TIKI_PEACE, Position::FaceUpAttack, 0);
    f.trap_monster = Some(duel_core::state::TrapMonster { race: 0, attribute: 0, level: 4, atk: 1800, def: 1800, effect: true, not_trap: false, name: 0 });
    d.players[0].monsters[0] = Some(f);
}

fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect()
}

#[test]
fn tiki_peace_summons_a_continuous_trap_named_tiki_peace() {
    let mut d = coin_duel(0);
    tiki_peace(&mut d);
    d.players[0].graveyard = vec![SPELL_PURIFICATION, TIKI_PEACE, ROYAL_DECREE].into();
    d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let options = picks(&d);
    assert_eq!(options, vec![CardRef::new(0, Location::Grave, 2)], "Royal Decree alone");
    settle(&mut d);
    assert_eq!(lp(&d)[0], 7200);
    let z = (1..5).find(|&z| monster(&d, 0, z) == Some(ROYAL_DECREE)).expect("summoned");
    let f = d.players[0].monsters[z].as_ref().unwrap();
    let t = f.trap_monster.expect("a Trap Card as a monster");
    assert!(t.not_trap && !t.effect);
    assert_eq!(t.name, TIKI_PEACE);
    assert_eq!((d.atk(m(0, z)), t.level), (1000, 4));
    // Once per turn.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == m(0, 0))));
}

#[test]
fn tiki_peace_needs_a_continuous_trap() {
    let mut d = coin_duel(0);
    tiki_peace(&mut d);
    d.players[0].graveyard = vec![SPELL_PURIFICATION, TIKI_PEACE].into();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == m(0, 0))));
}

#[test]
fn a_continuous_trap_summoned_by_tiki_peace_has_no_effects() {
    let mut d = coin_duel(0);
    tiki_peace(&mut d);
    d.players[0].banished = vec![ROYAL_DECREE].into();
    d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
    settle(&mut d);
    assert!(d.players[0].banished.is_empty(), "from banishment");
    // Royal Decree as a Normal Monster doesn't negate Traps: Tiki Peace's
    // effect is a Trap Card's, and works next turn.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].graveyard = vec![ROYAL_DECREE].into();
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == m(0, 0))));
}

const TIKI_SOUL: CardId = 49514333;
const TIKI_CURSE: CardId = 3129635;
const RAIGEKI_: CardId = 12580477;

/// A Trap Card Special Summoned by its own effect as an Effect Monster.
fn trap_monster(d: &mut Duel, p: PlayerId, z: usize, id: CardId, atk: i32, def: i32) {
    let mut f = FieldCard::new(id, Position::FaceUpAttack, 0);
    f.trap_monster = Some(duel_core::state::TrapMonster { race: 0, attribute: 0, level: 4, atk, def, effect: true, not_trap: false, name: 0 });
    d.players[p].monsters[z] = Some(f);
}

fn set_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().filter(|f| !f.position.is_face_up()).map(|f| f.card).collect()
}

#[test]
fn tiki_soul_sets_a_trap_monster_an_opponents_effect_destroys() {
    for yes in [true, false] {
        let mut d = coin_duel(0);
        trap_monster(&mut d, 1, 0, TIKI_SOUL, 1000, 1800);
        trap_monster(&mut d, 1, 1, TIKI_CURSE, 1800, 1000);
        d.players[0].hand = vec![RAIGEKI_].into();
        d.apply(Action::Activate { source: hand0(), targets: vec![] }).unwrap();
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert_eq!(d.prompt().player, 1, "{:?}", d.prompt());
        assert!(matches!(d.prompt().kind, PromptKind::Ask { card: TIKI_SOUL }), "{:?}", d.prompt());
        d.apply(Action::Answer { yes }).unwrap();
        settle(&mut d);
        assert!(in_grave(&d, 1, TIKI_SOUL), "not itself");
        assert_eq!(set_traps(&d, 1), if yes { vec![TIKI_CURSE] } else { vec![] });
        assert_eq!(in_grave(&d, 1, TIKI_CURSE), !yes);
    }
}

#[test]
fn tiki_soul_sets_a_trap_monster_destroyed_by_battle() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
    trap_monster(&mut d, 1, 0, TIKI_CURSE, 1800, 1000);
    trap_monster(&mut d, 1, 1, TIKI_SOUL, 1000, 1800);
    // Yes, when asked.
    fight(&mut d, 0, 0);
    assert_eq!(set_traps(&d, 1), vec![TIKI_CURSE]);
    assert!(!in_grave(&d, 1, TIKI_CURSE));
    assert_eq!(lp(&d)[1], 8000 - 1200, "the battle damage stands");
}

#[test]
fn tiki_soul_not_for_its_own_players_cards_or_itself() {
    // Its own player's Raigeki: nothing asked.
    let mut d = coin_duel(0);
    trap_monster(&mut d, 0, 0, TIKI_SOUL, 1000, 1800);
    trap_monster(&mut d, 0, 1, TIKI_CURSE, 1800, 1000);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    d.players[0].hand = vec![RAIGEKI_].into();
    d.apply(Action::Activate { source: hand0(), targets: vec![] }).unwrap();
    settle(&mut d);
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert!(monster(&d, 0, 1).is_some());
    // Alone, it doesn't save itself.
    let mut d = coin_duel(0);
    trap_monster(&mut d, 1, 0, TIKI_SOUL, 1000, 1800);
    d.players[0].hand = vec![RAIGEKI_].into();
    d.apply(Action::Activate { source: hand0(), targets: vec![] }).unwrap();
    let ev = settle(&mut d);
    let _ = ev;
    assert!(in_grave(&d, 1, TIKI_SOUL));
}

const OBELISK: CardId = 10000000;
const SLIFER: CardId = 10000020;
const RA: CardId = 10000010;
const TRAP_HOLE_: CardId = 4206964;
const REBORN: CardId = 83764718;
const MOON: CardId = 14087893;

/// Player 0's turn 1 Main Phase 1: `god` in hand, 3 Silver Fang to
/// Tribute, the opponent with a Set Trap Hole.
fn god_duel(god: CardId) -> Duel {
    let mut d = coin_duel(0);
    d.players[0].hand = vec![god].into();
    for z in 0..3 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE_, Position::FaceDownDefense, 0));
    d
}

fn god_at(d: &Duel, id: CardId) -> Option<usize> {
    (0..5).find(|&z| monster(d, 0, z) == Some(id))
}

#[test]
fn the_egyptian_gods_need_three_tributes_and_are_never_set() {
    for god in [OBELISK, SLIFER, RA] {
        let d = god_duel(god);
        let actions = d.legal_actions();
        assert!(actions.iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.len() == 3)), "{god}");
        assert!(!actions.iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.len() != 3)), "{god}");
        assert!(!actions.iter().any(|a| matches!(a, Action::SetMonster { .. })), "{god}");
    }
}

#[test]
fn nothing_answers_an_egyptian_gods_normal_summon() {
    let mut d = god_duel(OBELISK);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
    // No window: Trap Hole is never offered.
    assert!(matches!(d.prompt().kind, PromptKind::Idle), "{:?}", d.prompt());
    assert!(god_at(&d, OBELISK).is_some());
    assert!(d.players[1].spell_traps[0].is_some(), "Trap Hole still Set");
}

#[test]
fn obelisk_cant_be_targeted_and_destroys_their_monsters_for_two_tributes() {
    let mut d = third(&[MOON]);
    atk_pos(&mut d, 0, 0, OBELISK);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    let moon = hand_ref(&d, 0, MOON);
    assert!(options_at(&d, moon).iter().all(|t| !t.contains(&m(0, 0))), "no target");
    // Tribute the 2 Silver Fang (Obelisk itself could be one).
    let options = options_at(&d, m(0, 0));
    assert!(options.iter().any(|t| t.contains(&m(0, 0))));
    let targets = options.into_iter().find(|t| !t.contains(&m(0, 0))).expect("2 Silver Fang");
    d.apply(Action::Activate { source: m(0, 0), targets }).unwrap();
    settle(&mut d);
    assert!(monster(&d, 1, 0).is_none() && monster(&d, 1, 1).is_none());
    assert_eq!(monster(&d, 0, 0), Some(OBELISK));
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })), "no attack this turn");
}

#[test]
fn a_special_summoned_egyptian_god_goes_to_the_graveyard_in_the_end_phase() {
    for god in [OBELISK, SLIFER] {
        let mut d = coin_duel(0);
        atk_pos(&mut d, 0, 0, god);
        d.players[0].monsters[0].as_mut().unwrap().special = true;
        atk_pos(&mut d, 0, 1, god);
        to_phase(&mut d, Phase::End);
        settle(&mut d);
        assert!(in_grave(&d, 0, god), "{god}");
        assert_eq!(monster(&d, 0, 1), Some(god), "{god}: Normal Summoned stays");
    }
}

#[test]
fn slifer_gains_atk_for_the_hand_and_shrinks_attack_position_summons() {
    let mut d = coin_duel(0);
    d.players[0].hand = vec![SILVER_FANG, SILVER_FANG].into();
    atk_pos(&mut d, 0, 0, SLIFER);
    assert_eq!((d.atk(m(0, 0)), d.def(m(0, 0))), (2000, 2000));
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SILVER_FANG].into();
    summon(&mut d, vec![]);
    settle(&mut d);
    assert!(in_grave(&d, 1, SILVER_FANG), "1200 - 2000: 0, destroyed");
    d.players[1].hand = vec![BLUE_EYES_WHITE_DRAGON].into();
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 2, SILVER_FANG);
    d.players[1].normal_summoned_this_turn = false;
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![1, 2] }).unwrap();
    settle(&mut d);
    let z = (0..5).find(|&z| monster(&d, 1, z) == Some(BLUE_EYES_WHITE_DRAGON)).expect("stays");
    assert_eq!(d.atk(m(1, z)), 1000);
}

#[test]
fn ra_pays_down_to_100_lp_for_atk_and_cant_be_special_summoned() {
    let mut d = god_duel(RA);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
    // Its optional effect: used.
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "{:?}", d.prompt());
    // Trap Hole is never offered, not even in answer to Ra's effect.
    for _ in 0..10 {
        match d.prompt().kind {
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
                d.apply(Action::Activate { source, targets }).unwrap();
            }
            PromptKind::Window { .. } => {
                assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { .. })), "{:?}", d.prompt());
                d.apply(Action::Pass).unwrap();
            }
            _ => break,
        }
    }
    let z = god_at(&d, RA).expect("summoned");
    assert_eq!(lp(&d)[0], 100);
    assert_eq!((d.atk(m(0, z)), d.def(m(0, z))), (7900, 7900));
    assert!(d.players[1].spell_traps[0].is_some());
    // Monster Reborn can't bring it back.
    let mut d = coin_duel(0);
    d.players[0].graveyard = vec![RA, SILVER_FANG].into();
    d.players[0].hand = vec![REBORN].into();
    let options = options_at(&d, hand0());
    assert!(!options.is_empty() && options.iter().all(|t| !t.contains(&CardRef::new(0, Location::Grave, 0))), "{options:?}");
}

#[test]
fn ra_pays_1000_lp_to_destroy_a_monster() {
    let mut d = coin_duel(0);
    atk_pos(&mut d, 0, 0, RA);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    d.apply(Action::Activate { source: m(0, 0), targets: vec![m(1, 0)] }).unwrap();
    settle(&mut d);
    assert_eq!(lp(&d)[0], 7000);
    assert!(in_grave(&d, 1, BLUE_EYES_WHITE_DRAGON));
}

const TRAP_OF_DARKNESS: CardId = 79766336;
const DUST_TORNADO: CardId = 60082869;
const BURST_BREATH: CardId = 80163754;

/// Player 0 at `life` LP, Trap of Darkness Set, `grave` in their GY; the
/// opponent with a Set Pot of Greed.
fn darkness_duel(life: i32, grave: Vec<CardId>) -> Duel {
    let mut d = coin_duel(0);
    d.players[0].lp = life;
    d.players[0].spell_traps[0] = Some(FieldCard::new(TRAP_OF_DARKNESS, Position::FaceDownDefense, 0));
    d.players[1].spell_traps[0] = Some(FieldCard::new(POT_OF_GREED, Position::FaceDownDefense, 0));
    d.players[0].graveyard = grave.into();
    d
}

fn darkness() -> CardRef {
    CardRef::new(0, Location::SpellTrap, 0)
}

#[test]
fn trap_of_darkness_needs_3000_lp_or_less_and_a_usable_normal_trap() {
    let d = darkness_duel(3001, vec![JAR_OF_GREED]);
    assert!(options_at(&d, darkness()).is_empty());
    // Trap Hole has no summon to answer; Burst Breath's effect reads its
    // cost; Trap of Darkness itself is never a choice.
    let d = darkness_duel(3000, vec![TRAP_HOLE_, BURST_BREATH, TRAP_OF_DARKNESS, JAR_OF_GREED]);
    let g = |i| CardRef::new(0, Location::Grave, i);
    assert_eq!(options_at(&d, darkness()), vec![vec![g(3)]]);
}

#[test]
fn trap_of_darkness_resolves_a_normal_trap_then_banishes_it() {
    let mut d = darkness_duel(3000, vec![JAR_OF_GREED]);
    d.apply(Action::Activate { source: darkness(), targets: vec![CardRef::new(0, Location::Grave, 0)] }).unwrap();
    settle(&mut d);
    assert_eq!(lp(&d)[0], 2000);
    assert_eq!(d.players[0].hand.len(), 1, "Jar of Greed's draw");
    assert!(d.players[0].banished.cards().iter().any(|c| c.id == JAR_OF_GREED));
    assert!(in_grave(&d, 0, TRAP_OF_DARKNESS) && !in_grave(&d, 0, JAR_OF_GREED), "{:?} {:?}", d.players[0].graveyard, d.players[0].spell_traps);
}

#[test]
fn trap_of_darkness_chooses_its_traps_targets_as_it_is_activated() {
    let mut d = darkness_duel(2000, vec![DUST_TORNADO]);
    let g = CardRef::new(0, Location::Grave, 0);
    let st = CardRef::new(1, Location::SpellTrap, 0);
    assert_eq!(options_at(&d, darkness()), vec![vec![g, st]]);
    d.apply(Action::Activate { source: darkness(), targets: vec![g, st] }).unwrap();
    let ev = settle(&mut d);
    assert!(in_grave(&d, 1, POT_OF_GREED), "{ev:?} {:?} {:?} {:?}", d.players[0].banished, d.players[0].graveyard, lp(&d));
    assert!(d.players[0].banished.cards().iter().any(|c| c.id == DUST_TORNADO));
}

#[test]
fn trap_of_darkness_does_nothing_if_its_trap_left_the_graveyard() {
    let mut d = darkness_duel(3000, vec![JAR_OF_GREED]);
    // The opponent can answer: a window opens.
    d.players[1].spell_traps[1] = Some(FieldCard::new(DUST_TORNADO, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: darkness(), targets: vec![CardRef::new(0, Location::Grave, 0)] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }));
    // Gone before it resolves (D.D. Crow).
    let jar = d.players[0].graveyard.remove(0);
    d.players[0].banished.push(jar);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 0, "no draw");
    assert_eq!(lp(&d)[0], 2000);
}

const SKILL_DRAIN: CardId = 82732705;
const SILENT_SWORDSMAN_LV7_: CardId = 37267041;

#[test]
fn ras_gain_is_gone_for_good_once_its_effects_are_negated() {
    let mut d = god_duel(RA);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
    settle(&mut d);
    let z = god_at(&d, RA).expect("summoned");
    assert_eq!(d.atk(m(0, z)), 7900);
    face_up_trap(&mut d, 0, 1, SKILL_DRAIN);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.players[0].spell_traps[1] = None;
    next_turn(&mut d, Phase::Main1);
    assert_eq!((d.atk(m(0, z)), d.def(m(0, z))), (0, 0));
}

#[test]
fn silent_swordsman_lv7_cant_be_brought_back_from_the_graveyard() {
    let mut d = coin_duel(0);
    d.players[0].graveyard = vec![SILENT_SWORDSMAN_LV7_, SILVER_FANG].into();
    d.players[0].hand = vec![REBORN].into();
    assert_eq!(options_at(&d, hand0()), vec![vec![CardRef::new(0, Location::Grave, 1)]]);
}

const ULEVO: CardId = 501000000;
const METEO: CardId = 501000001;
const TAKUHEE: CardId = 3170832; // Winged Beast
const MOUNTAIN_WARRIOR: CardId = 4931562; // Beast-Warrior

#[test]
fn the_match_winners_need_three_tributes_of_their_type_and_win_on_a_direct_kill() {
    for (winner, kind) in [(ULEVO, TAKUHEE), (METEO, MOUNTAIN_WARRIOR)] {
        let mut d = coin_duel(0);
        d.players[0].hand = vec![winner].into();
        let tribute = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. }));
        for z in 0..3 {
            atk_pos(&mut d, 0, z, SILVER_FANG);
        }
        assert!(!tribute(&d), "{winner}");
        for z in 0..3 {
            atk_pos(&mut d, 0, z, kind);
        }
        assert!(tribute(&d), "{winner}");
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
        settle(&mut d);
        let z = (0..5).find(|&z| monster(&d, 0, z) == Some(winner)).expect("summoned");
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Battle);
        d.players[1].lp = 1000;
        d.apply(Action::Attack { attacker: z, target: AttackTarget::Direct }).unwrap();
        settle(&mut d);
        assert!(matches!(d.result, Some(DuelResult::Win { winner: 0, .. })), "{winner}");
        // Never Special Summoned.
        let mut d = coin_duel(0);
        d.players[0].graveyard = vec![winner].into();
        d.players[0].hand = vec![REBORN].into();
        assert!(options_at(&d, hand0()).is_empty(), "{winner}");
    }
}

const REINFORCEMENT_OF_THE_ARMY: CardId = 32807846;

#[test]
fn a_search_needs_something_in_the_deck_to_find() {
    // A Deck of Silver Fangs: no Warrior to add.
    let mut d = coin_duel(0);
    d.players[0].hand = vec![REINFORCEMENT_OF_THE_ARMY].into();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == hand0())));
    // One Level 4 Warrior in it: it can.
    d.players[0].deck = vec![DORON; 5].into();
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == hand0())));
}

const DORON: CardId = 756652; // a Level 2 Warrior
