//! The last sigils: Ritual Summons (Ritual Archive, Corpse Ritual,
//! Thousand-Hand Rite), Fusion Gate, Illusionary Tribute, Gadget Call,
//! Narrow Gate, Spell Sanctuary and Spell Ambush.

use crate::common::*;
use duel_core::action::SPELL_TRAP_TRIBUTE;
use duel_core::state::FieldCard;
use duel_core::*;

const BLS: CardId = 5405694; // Black Luster Soldier, Ritual, Level 8
const BLS_RITUAL: CardId = 55761792;
const BEWD: CardId = 89631139; // Level 8
const SUMMONED_SKULL: CardId = 70781052; // Level 6
const DARK_MAGICIAN: CardId = 46986414; // Level 7
const SILVER_FANG: CardId = 90357090; // Level 3
const MYSTICAL_ELF: CardId = 15025844; // Level 4
const BEUD: CardId = 23995346; // 3 "Blue-Eyes White Dragon", 4500/3800
const POLYMERIZATION: CardId = 24094653;
const DE_FUSION: CardId = 95286165;
const RED_GADGET: CardId = 86445415; // adds Yellow
const YELLOW_GADGET: CardId = 13839120; // adds Green
const GREEN_GADGET: CardId = 41172955; // adds Red
const RAIGEKI: CardId = 12580477;
const OOKAZI: CardId = 19523799; // 800 damage
const AXE: CardId = 40619825;
const YAMI: CardId = 59197169;
const SWORDS: CardId = 72302403;
const POT: CardId = 55144522;
const MST: CardId = 5318639;
const IMPERIAL_ORDER: CardId = 61740673;
const JAR: CardId = 83968380;

/// A face-up monster in `p`'s zone.
fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

fn duel_with(mine: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, &[]);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

fn started(mine: &[&str], main: &[CardId], extra: &[CardId]) -> Duel {
    let mut deck = main.to_vec();
    deck.resize(40, SILVER_FANG);
    let cfg = DuelConfig { sigils: [sigil_cards(mine), Vec::new()], extra: [extra.to_vec(), Vec::new()], ..Default::default() };
    Duel::new(db(), [deck, vec![SILVER_FANG; 40]], cfg).unwrap().0
}

fn from(d: &Duel, loc: Location) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == loc && source.player == 0)).collect()
}

/// Answers picks with the first of `want` offered, else Done, else the
/// first; the rest as [`run`].
fn answer(d: &mut Duel, want: &[CardId]) {
    loop {
        let legal = d.legal_actions();
        let wanted = |a: &&Action| matches!(a, Action::Pick { card } if d.card_at(*card).is_some_and(|c| want.contains(&c)));
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => legal.iter().find(wanted).or_else(|| legal.iter().find(|a| **a == Action::Pass)).unwrap_or(&legal[0]).clone(),
            PromptKind::ChooseTargets { .. } => legal[0].clone(),
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            _ => return,
        };
        d.apply(a).unwrap();
    }
}

fn tribute_lists(d: &Duel, id: CardId) -> Vec<Vec<usize>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if d.players[0].hand[hand_idx] == id => Some(tributes),
            _ => None,
        })
        .collect()
}

// ----------------------------------------------------------------- Rituals

#[test]
fn ritual_archive_finds_the_monster_in_the_deck() {
    let with_deck = |mine: &[&str]| {
        let mut d = duel_with(mine, &[BLS_RITUAL, BEWD]);
        d.players[0].deck = vec![SILVER_FANG, BLS, SILVER_FANG].into();
        d
    };
    assert!(from(&with_deck(&[]), Location::Hand).is_empty());
    let mut d = with_deck(&["ritual_archive"]);
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[BEWD]);
    assert_eq!(monsters(&d, 0), vec![BLS]);
    assert!(in_grave(&d, 0, BEWD) && in_grave(&d, 0, BLS_RITUAL), "Tributed");
    assert_eq!(d.players[0].deck.len(), 2);
}

#[test]
fn corpse_ritual_banishes_from_the_graveyard_and_mixes() {
    let mut d = duel_with(&["corpse_ritual"], &[BLS_RITUAL, BLS]);
    d.players[0].graveyard = vec![MYSTICAL_ELF].into();
    assert!(from(&d, Location::Hand).is_empty(), "Level 4 isn't enough");
    up(&mut d, 0, 0, MYSTICAL_ELF);
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[MYSTICAL_ELF]);
    assert_eq!(monsters(&d, 0), vec![BLS]);
    assert!(in_grave(&d, 0, MYSTICAL_ELF), "the one on the field was Tributed");
    assert_eq!(d.players[0].banished, vec![MYSTICAL_ELF], "the other banished");
    // Without it, only the field and the hand.
    let mut d = duel_with(&[], &[BLS_RITUAL, BLS]);
    d.players[0].graveyard = vec![BEWD].into();
    assert!(from(&d, Location::Hand).is_empty());
}

#[test]
fn thousand_hand_rite_keeps_rituals_in_the_extra_deck_and_starts_with_one() {
    let mut d = started(&["thousand_hand_rite"], &[BLS; 3], &[]);
    let hand = d.players[0].hand.len();
    assert!(!d.players[0].deck.iter().chain(d.players[0].hand.iter()).any(|&c| c == BLS), "none is in the Deck or was drawn");
    answer(&mut d, &[]);
    assert_eq!(monsters(&d, 0), vec![BLS]);
    assert_eq!(d.players[0].extra.len(), 2);
    assert_eq!(d.players[0].hand.len(), hand + 2, "it was Special Summoned: 2 cards");
    // One shuffled back goes there at the next Draw Phase.
    d.players[0].deck.push(duel_core::state::Card::from(BLS));
    next_turn(&mut d, Phase::Main1);
    assert!(!d.players[0].deck.iter().any(|&c| c == BLS));
    assert_eq!(d.players[0].extra.len(), 3);
}

#[test]
fn thousand_hand_rite_ritual_summons_from_the_extra_deck_by_banishing() {
    let mut d = duel_with(&["thousand_hand_rite"], &[BLS_RITUAL, MYSTICAL_ELF]);
    d.players[0].extra = vec![BLS].into();
    d.players[0].graveyard = vec![MYSTICAL_ELF].into();
    d.players[0].deck = vec![SILVER_FANG; 5].into();
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[MYSTICAL_ELF]);
    assert_eq!(monsters(&d, 0), vec![BLS]);
    assert_eq!(d.players[0].banished, vec![MYSTICAL_ELF; 2], "from the hand and the GY");
    assert_eq!(d.players[0].hand.len(), 2, "drew 2");
    // Tributed from the field, not banished.
    let mut d = duel_with(&["thousand_hand_rite"], &[BLS_RITUAL]);
    d.players[0].extra = vec![BLS].into();
    up(&mut d, 0, 0, BEWD);
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[BEWD]);
    assert_eq!(monsters(&d, 0), vec![BLS]);
    assert!(in_grave(&d, 0, BEWD) && d.players[0].banished.is_empty());
}

// ------------------------------------------------------------- Fusion Gate

#[test]
fn fusion_gate_takes_any_monsters_but_as_many() {
    let mut d = duel_with(&["fusion_gate"], &[POLYMERIZATION, SILVER_FANG, MYSTICAL_ELF]);
    d.players[0].extra = vec![BEUD].into();
    assert!(from(&d, Location::Hand).is_empty(), "2 of the 3");
    up(&mut d, 0, 0, SUMMONED_SKULL);
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[SILVER_FANG, MYSTICAL_ELF, SUMMONED_SKULL]);
    assert_eq!(monsters(&d, 0), vec![BEUD]);
    assert_eq!(stats(&d, 0, zone_of(&d, 0, BEUD)), (5000, 3800), "+500 ATK");
    for c in [SILVER_FANG, MYSTICAL_ELF, SUMMONED_SKULL] {
        assert!(in_grave(&d, 0, c));
    }
}

#[test]
fn fusion_gate_fusion_summons_in_an_empty_standby_phase() {
    let go = |blocked: bool| {
        let mut d = duel_with(&["fusion_gate"], &[]);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.turn_player, 1);
        d.players[0].extra = vec![BEUD].into();
        if blocked {
            place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
        }
        while d.turn_player == 1 {
            d.apply(if d.legal_actions().contains(&Action::EndTurn) { Action::EndTurn } else { Action::NextPhase }).unwrap();
            pass_windows(&mut d);
        }
        to_phase(&mut d, Phase::Main1);
        d
    };
    let mut d = go(false);
    assert_eq!(monsters(&d, 0), vec![BEUD]);
    // Fusion Summoned with no materials: De-Fusion returns it, nothing comes.
    d.players[0].hand = vec![DE_FUSION].into();
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    answer(&mut d, &[]);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].extra, vec![BEUD]);
    // Not while they control a monster, face-down too.
    assert_eq!(monsters(&go(true), 0), vec![SILVER_FANG]);
}

// ----------------------------------------------------- Illusionary Tribute

#[test]
fn illusionary_tribute_takes_spells_and_traps_once_per_duel() {
    let mut d = duel_with(&["illusionary_tribute"], &[SUMMONED_SKULL, DARK_MAGICIAN]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(SWORDS, Position::FaceDownDefense, 0));
    assert_eq!(tribute_lists(&d, SUMMONED_SKULL), vec![vec![SPELL_TRAP_TRIBUTE]]);
    up(&mut d, 0, 2, MYSTICAL_ELF);
    assert_eq!(tribute_lists(&d, DARK_MAGICIAN), vec![vec![2, SPELL_TRAP_TRIBUTE]], "one of each");
    // The Field Zone's too.
    d.players[0].field_zone = Some(FieldCard::new(YAMI, Position::FaceUpAttack, 0));
    assert_eq!(tribute_lists(&d, SUMMONED_SKULL).len(), 3);
    let of_yami = SPELL_TRAP_TRIBUTE + state::SPELL_TRAP_ZONES;
    let idx = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![of_yami] }).unwrap();
    pass_windows(&mut d);
    assert!(monsters(&d, 0).contains(&SUMMONED_SKULL) && d.players[0].field_zone.is_none() && in_grave(&d, 0, YAMI));
    // Used up.
    d.players[0].normal_summoned_this_turn = false;
    assert_eq!(tribute_lists(&d, DARK_MAGICIAN).len(), 1, "the two monsters");
    let mut d = duel_with(&[], &[SUMMONED_SKULL]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(SWORDS, Position::FaceDownDefense, 0));
    assert!(tribute_lists(&d, SUMMONED_SKULL).is_empty());
}

#[test]
fn illusionary_tribute_isnt_used_by_tributing_monsters_and_works_for_a_set() {
    let mut d = duel_with(&["illusionary_tribute"], &[SUMMONED_SKULL, BEWD]);
    up(&mut d, 0, 0, MYSTICAL_ELF);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass_windows(&mut d);
    d.players[0].normal_summoned_this_turn = false;
    for z in 0..2 {
        d.players[0].spell_traps[z] = Some(FieldCard::new(SWORDS, Position::FaceDownDefense, 0));
    }
    let both = vec![SPELL_TRAP_TRIBUTE, SPELL_TRAP_TRIBUTE + 1];
    d.apply(Action::SetMonster { hand_idx: 0, tributes: both }).unwrap();
    pass_windows(&mut d);
    assert!(monsters(&d, 0).contains(&BEWD));
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SWORDS).count(), 2);
}

// ------------------------------------------------------------- Gadget Call

#[test]
fn gadget_call_summons_the_first_gadget_added_instead() {
    let mut d = duel_with(&["gadget_call"], &[RED_GADGET]);
    d.players[0].deck = vec![GREEN_GADGET, YELLOW_GADGET, SILVER_FANG].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    answer(&mut d, &[]);
    let mut on = monsters(&d, 0);
    on.sort_unstable();
    assert_eq!(on, vec![YELLOW_GADGET, RED_GADGET]);
    assert_eq!(d.players[0].monsters[zone_of(&d, 0, YELLOW_GADGET)].as_ref().unwrap().position, Position::FaceUpAttack);
    assert_eq!(d.players[0].hand, vec![GREEN_GADGET], "Yellow's own search: used already this turn");
    assert_eq!(d.players[0].deck, vec![SILVER_FANG]);
}

#[test]
fn gadget_call_adds_it_with_no_free_zone() {
    let mut d = duel_with(&["gadget_call"], &[RED_GADGET]);
    d.players[0].deck = vec![YELLOW_GADGET, SILVER_FANG].into();
    for z in 0..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    answer(&mut d, &[]);
    assert_eq!(d.players[0].hand, vec![YELLOW_GADGET]);
}

// ------------------------------------------------------------- Narrow Gate

#[test]
fn narrow_gate_closes_the_outer_zones_of_both() {
    let mut d = duel_with(&["narrow_gate"], &[JAR, JAR, JAR, JAR, YAMI]);
    for p in 0..2 {
        assert_eq!((d.players[p].free_monster_zones(), d.players[p].free_spell_trap_zones()), (3, 3));
    }
    for _ in 0..3 {
        d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
        pass_windows(&mut d);
    }
    assert!(d.players[0].spell_traps[0].is_none() && d.players[0].spell_traps[4].is_none());
    let sets: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::SetSpellTrap { .. })).collect();
    assert_eq!(sets, vec![Action::SetSpellTrap { hand_idx: 1 }], "the Field Spell still");
    // From the first moment, and 3 monsters are all there is room for.
    let d = started(&["narrow_gate"], &[], &[]);
    assert_eq!(d.players[1].free_monster_zones(), 3);
    let mut d = duel_with(&["narrow_gate"], &[SILVER_FANG]);
    for z in 1..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    assert!(tribute_lists(&d, SILVER_FANG).is_empty());
}

// --------------------------------------------------------- Spell Sanctuary

#[test]
fn spell_sanctuary_uses_a_set_spell_in_the_opponents_turn() {
    let mut d = duel_with(&["spell_sanctuary"], &[RAIGEKI]);
    up(&mut d, 1, 0, SILVER_FANG);
    assert!(from(&d, Location::Hand).is_empty(), "Set first");
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    pass_windows(&mut d);
    assert!(from(&d, Location::SpellTrap).is_empty(), "not the turn it was Set");
    fire_in_their_turn(&mut d);
    assert!(monsters(&d, 1).is_empty(), "Raigeki resolved");
}

/// Goes on till player 0 can activate their Set card in player 1's turn,
/// and activates it.
fn fire_in_their_turn(d: &mut Duel) {
    for _ in 0..60 {
        let set = from(d, Location::SpellTrap);
        if d.turn_player == 1 && d.prompt().player == 0 && !set.is_empty() {
            d.apply(set[0].clone()).unwrap();
            answer(d, &[]);
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never offered in the opponent's turn");
}

#[test]
fn spell_sanctuary_waits_a_turn_with_equip_and_field_spells() {
    let mut d = duel_with(&["spell_sanctuary"], &[AXE, YAMI, MST]);
    assert!(from(&d, Location::Hand).is_empty(), "a Quick-Play one neither");
    for _ in 0..2 {
        d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
        pass_windows(&mut d);
    }
    up(&mut d, 0, 0, DARK_MAGICIAN);
    assert!(from(&d, Location::SpellTrap).is_empty() && from(&d, Location::FieldZone).is_empty());
    d.players[0].hand.clear();
    d.turn += 2;
    d.apply(from(&d, Location::SpellTrap)[0].clone()).unwrap();
    answer(&mut d, &[]);
    d.apply(from(&d, Location::FieldZone)[0].clone()).unwrap();
    answer(&mut d, &[]);
    assert_eq!(stats(&d, 0, 0).0, 2500 + 1000 + 200);
    // The opponent's Spells aren't held back.
    let mut d = sigil_duel(&[], &["spell_sanctuary"]);
    d.players[0].hand = vec![POT].into();
    assert_eq!(from(&d, Location::Hand).len(), 1);
}

// ------------------------------------------------------------ Spell Ambush

#[test]
fn spell_ambush_springs_a_set_spell_and_takes_it_back_once() {
    let mut d = duel_with(&["spell_ambush"], &[OOKAZI, OOKAZI]);
    assert!(!from(&d, Location::Hand).is_empty(), "from the hand as ever in your turn");
    for _ in 0..2 {
        d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
        pass_windows(&mut d);
    }
    fire_in_their_turn(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 800);
    assert_eq!(d.players[0].hand, vec![OOKAZI], "back to the hand");
    fire_in_their_turn(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1600);
    assert_eq!(d.players[0].graveyard, vec![OOKAZI], "once per turn");
}

#[test]
fn spell_ambush_leaves_a_spell_whose_effect_is_negated() {
    let mut d = duel_with(&["spell_ambush"], &[OOKAZI]);
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    pass_windows(&mut d);
    d.players[1].spell_traps[0] = Some(FieldCard::new(IMPERIAL_ORDER, Position::FaceUpAttack, 0));
    fire_in_their_turn(&mut d);
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(d.players[0].graveyard, vec![OOKAZI]);
}

#[test]
fn spell_ambush_does_nothing_for_a_spell_used_in_your_turn() {
    let mut d = duel_with(&["spell_ambush"], &[OOKAZI]);
    d.apply(from(&d, Location::Hand)[0].clone()).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].graveyard, vec![OOKAZI]);
}

#[test]
fn spell_ambush_returns_an_opponents_spell_or_trap_in_your_standby_phase() {
    let mut d = duel_with(&["spell_ambush"], &[]);
    next_turn(&mut d, Phase::Main1);
    set_trap(&mut d, 1, 0, JAR);
    while d.turn_player == 1 || d.phase != Phase::Main1 {
        let a = if d.legal_actions().contains(&Action::EndTurn) { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
        answer(&mut d, &[JAR]);
    }
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].hand.contains(&JAR));
}
