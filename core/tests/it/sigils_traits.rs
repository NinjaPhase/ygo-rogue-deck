//! Sigils that change what monsters are, wherever they are: Types,
//! Attributes and archetypes (rule `sigils-that-change-what-monsters-are`).

use duel_core::rogue::*;
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const LUSTER_DRAGON: CardId = 11091375; // WIND dragon L4 1900/1600
const GRAPPLER: CardId = 2906250; // WATER reptile L4 1300/1200
const OBELISK: CardId = 10000000; // DIVINE
const FIVE_HEADED: CardId = 99267150; // 5 Dragon monsters
const POLYMERIZATION: CardId = 24094653;
const REINFORCEMENT: CardId = 32807846; // a Level 4 or lower Warrior from the Deck
const POT_OF_GREED: CardId = 55144522;
const DNA_SURGERY: CardId = 74701381;
const DNA_TRANSPLANT: CardId = 56769674;
const RIVALRY: CardId = 90846359;
const TOON_WORLD: CardId = 15259703;
const TOON_GOBLIN: CardId = 15270885;
const WASTELAND: CardId = 23424603;
const UMI: CardId = 22702055;
const TERRORKING: CardId = 35975813;
const EMBRYONIC_BEAST: CardId = 64154377;
const APOPHIS: CardId = 28649820; // Trap Monster: EARTH reptile L4 1600/1800

const ATT: Position = Position::FaceUpAttack;
const SET: Position = Position::FaceDownDefense;

/// Each place a card of `p`'s can be, with `id` in it (one card in each).
fn everywhere(d: &mut Duel, p: PlayerId, id: CardId) -> Vec<CardRef> {
    let l = &mut d.players[p];
    l.hand = vec![id].into();
    l.deck = vec![id].into();
    l.graveyard = vec![id].into();
    l.extra = vec![id].into();
    l.banished = vec![id].into();
    place(d, p, 0, id, ATT);
    place(d, p, 1, id, SET);
    let at = |loc| CardRef { player: p, loc, idx: 0 };
    vec![at(Location::Monster), CardRef::monster(p, 1), at(Location::Hand), at(Location::Deck), at(Location::Grave), at(Location::Extra), at(Location::Banished)]
}

/// All but the face-down one of [`everywhere`], which no sigil changes.
fn face_up(at: Vec<CardRef>) -> Vec<CardRef> {
    at.into_iter().filter(|&r| r != CardRef::monster(r.player, 1)).collect()
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// [`sigil_duel`], with what was chosen for one of player 0's sigils.
fn chosen(mine: &[&str], sigil: &str, choice: &str) -> Duel {
    let mut cards = sigil_cards(mine);
    cards.iter_mut().find(|c| c.id == sigil).unwrap().choice = Some(choice.into());
    start([cards, Vec::new()], &[])
}

/// A Duel at its start, player 0 going first.
fn start(sigils: [Vec<SigilCard>; 2], extra: &[CardId]) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let cfg = DuelConfig { sigils, extra: [extra.to_vec(), Vec::new()], ..Default::default() };
    let mut d = Duel::new(db(), [deck.clone(), deck], cfg).unwrap().0;
    if d.declare_options().is_none() {
        to_phase(&mut d, Phase::Main1);
    }
    d
}

fn declare(d: &mut Duel, who: PlayerId, label: &str) {
    assert_eq!(d.prompt().player, who);
    let index = d.declare_options().expect("a declaration").1.iter().position(|o| o.eq_ignore_ascii_case(label)).unwrap_or_else(|| panic!("no {label}"));
    d.apply(Action::Declare { index: index as u8 }).unwrap();
}

// ----------------------------------------------------------- Attributes

#[test]
fn a_transplant_reaches_the_hand_deck_gy_and_field_only() {
    let mut d = sigil_duel(&["dark_transplant"], &[]);
    let at = everywhere(&mut d, 0, SILVER_FANG);
    let have: Vec<Vec<String>> = at.iter().map(|&r| d.attributes_of(r)).collect();
    // Not the face-down one on the field, the Extra Deck or banished.
    let have: Vec<&str> = have.iter().map(|a| a[0].as_str()).collect();
    assert_eq!(have, ["dark", "earth", "dark", "dark", "dark", "earth", "earth"]);
    for r in everywhere(&mut d, 1, SILVER_FANG) {
        assert_eq!(d.attributes_of(r), ["earth"], "the opponent's at {r:?}");
    }
    d.players[0].hand = vec![POT_OF_GREED].into();
    assert!(d.attributes_of(CardRef::hand(0, 0)).is_empty(), "a Spell has none");
}

#[test]
fn transplants_add_up_and_the_orbs_see_them() {
    let mut d = sigil_duel(&["dark_transplant", "light_transplant", "dark_orb"], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    assert_eq!(sorted(d.attributes_of(CardRef::monster(0, 0))), ["dark", "light"], "not EARTH any more");
    assert!(atk(&d, 0, 0) > 1200, "Dark Orb");
    assert_eq!(atk(&d, 1, 0), 1200);
}

#[test]
fn attribute_mutation_gives_every_one_everywhere_unless_a_transplant_replaces_them() {
    let mut d = sigil_duel(&["attribute_mutation", "dark_transplant"], &[]);
    let at = everywhere(&mut d, 0, SILVER_FANG);
    let have: Vec<usize> = at.iter().map(|&r| d.attributes_of(r).len()).collect();
    assert_eq!(have, [1, 1, 1, 1, 1, 7, 7], "the second is face-down; a Transplant doesn't reach the Extra Deck or banished");
    let mut d = sigil_duel(&["attribute_mutation"], &[]);
    for r in face_up(everywhere(&mut d, 0, SILVER_FANG)) {
        assert_eq!(sorted(d.attributes_of(r)), ["dark", "divine", "earth", "fire", "light", "water", "wind"], "{r:?}");
        assert_eq!(d.races_of(r), ["beast"]);
    }
}

#[test]
fn a_card_on_the_field_changes_what_a_transplant_gave() {
    for sigil in ["dark_transplant", "attribute_mutation"] {
        let mut d = sigil_duel(&[sigil], &[]);
        place(&mut d, 0, 0, SILVER_FANG, ATT);
        up(&mut d, 1, 0, DNA_TRANSPLANT);
        let wind = duel_core::effects::ATTRIBUTES.iter().position(|a| *a == "wind").unwrap();
        d.players[1].spell_traps[0].as_mut().unwrap().declared = Some(wind as u16);
        assert_eq!(d.attributes_of(CardRef::monster(0, 0)), ["wind"]);
    }
}

#[test]
fn a_trap_monsters_own_type_and_attribute_are_added() {
    for (sigils, choice, want) in [(&["dark_transplant"][..], None, (vec!["reptile"], vec!["dark", "earth"])), (&["dna_rewrite"], Some("dragon"), (vec!["dragon", "reptile"], vec!["earth"]))] {
        let mut cards = sigil_cards(sigils);
        cards[0].choice = choice.map(String::from);
        let mut d = start([cards, Vec::new()], &[]);
        set_trap(&mut d, 0, 0, APOPHIS);
        d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
        run(&mut d);
        let r = CardRef::monster(0, zone_of(&d, 0, APOPHIS));
        assert_eq!((sorted(d.races_of(r)), sorted(d.attributes_of(r))), (want.0.iter().map(|x| x.to_string()).collect(), want.1.iter().map(|x| x.to_string()).collect()));
    }
}

// ----------------------------------------------------------------- Types

#[test]
fn dna_rewrite_changes_every_monster_of_its_player_everywhere() {
    let mut d = chosen(&["dna_rewrite"], "dna_rewrite", "dragon");
    for r in face_up(everywhere(&mut d, 0, SILVER_FANG)) {
        assert_eq!(d.races_of(r), ["dragon"], "{r:?}");
        assert_eq!(d.attributes_of(r), ["earth"]);
    }
    for r in everywhere(&mut d, 1, SILVER_FANG) {
        assert_eq!(d.races_of(r), ["beast"], "{r:?}");
    }
    // DNA Surgery, declared later, on the field only.
    up(&mut d, 1, 0, DNA_SURGERY);
    let zombie = duel_core::effects::RACES.iter().position(|a| *a == "zombie").unwrap();
    d.players[1].spell_traps[0].as_mut().unwrap().declared = Some(zombie as u16);
    assert_eq!(d.races_of(CardRef::monster(0, 0)), ["zombie"]);
    assert_eq!(d.races_of(CardRef::hand(0, 0)), ["dragon"]);
}

#[test]
fn searches_and_fusion_materials_see_the_type() {
    // Reinforcement of the Army finds a Beast in the Deck.
    for (choice, finds) in [("warrior", true), ("dragon", false)] {
        let mut d = chosen(&["dna_rewrite"], "dna_rewrite", choice);
        d.players[0].hand = vec![REINFORCEMENT].into();
        // With nothing to add, it can't be activated.
        assert_eq!(!options_at(&d, CardRef::hand(0, 0)).is_empty(), finds, "{choice}");
        if !finds {
            continue;
        }
        activate(&mut d, REINFORCEMENT, Vec::new());
        run(&mut d);
        assert!(d.players[0].hand.iter().any(|&c| c == SILVER_FANG));
    }
    // Five-Headed Dragon: 5 Dragon monsters.
    for (choice, fuses) in [("dragon", true), ("warrior", false)] {
        let mut cards = sigil_cards(&["dna_rewrite"]);
        cards[0].choice = Some(choice.into());
        let mut d = start([cards, Vec::new()], &[FIVE_HEADED]);
        d.players[0].hand = vec![POLYMERIZATION, SILVER_FANG, SILVER_FANG, SILVER_FANG, CELTIC, CELTIC].into();
        assert_eq!(!options_at(&d, CardRef::hand(0, 0)).is_empty(), fuses, "{choice}");
        if fuses {
            activate(&mut d, POLYMERIZATION, Vec::new());
            run(&mut d);
            assert_eq!(monsters(&d, 0), [FIVE_HEADED]);
        }
    }
}

#[test]
fn rivalry_of_warlords_goes_by_the_types_they_are() {
    // All Dragons: any monster of theirs can join.
    for (sigils, choice, may) in [(&["dna_rewrite"][..], Some("dragon"), true), (&["genetic_override"], None, true), (&[], None, false)] {
        let mut cards = sigil_cards(sigils);
        if let Some(c) = cards.first_mut() {
            c.choice = choice.map(String::from);
        }
        let mut d = start([cards, Vec::new()], &[]);
        run(&mut d);
        to_phase(&mut d, Phase::Main1);
        place(&mut d, 0, 0, LUSTER_DRAGON, ATT);
        up(&mut d, 1, 0, RIVALRY);
        d.players[0].hand = vec![CELTIC].into();
        let summons = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { .. }));
        assert_eq!(summons.is_some(), may, "{sigils:?}");
        if let Some(a) = summons {
            d.apply(a).unwrap();
            run(&mut d);
            assert_eq!(monsters(&d, 0).len(), 2, "both stay: {sigils:?}");
        }
    }
}

#[test]
fn cold_blood_reads_the_field_spells_types() {
    let mut d = sigil_duel(&["cold_blood"], &[]);
    for p in 0..2 {
        place(&mut d, p, 0, GRAPPLER, ATT);
        place(&mut d, p, 1, SILVER_FANG, ATT);
    }
    assert_eq!((stats(&d, 0, 0), d.races_of(CardRef::monster(0, 0))), ((1300, 1200), vec!["reptile".to_string()]));
    // Wasteland, on either side: 200 of its own, 300 of the sigil.
    let field = |d: &mut Duel, p: PlayerId, id| d.players[p].field_zone = Some(duel_core::state::FieldCard::new(id, ATT, 0));
    field(&mut d, 1, WASTELAND);
    assert_eq!(sorted(d.races_of(CardRef::monster(0, 0))), ["dinosaur", "reptile", "rock", "zombie"]);
    assert_eq!(stats(&d, 0, 0), (1800, 1700));
    assert_eq!((stats(&d, 0, 1), stats(&d, 1, 0)), ((1200, 800), (1300, 1200)), "a Beast, the opponent's Reptile");
    // Both players' Field Spells; not the Types Umi weakens.
    field(&mut d, 0, UMI);
    let have = d.races_of(CardRef::monster(0, 0));
    assert!(have.contains(&"fish".to_string()) && have.contains(&"zombie".to_string()) && !have.contains(&"machine".to_string()), "{have:?}");
    // Replaced Types get none, but a Reptile it is.
    let mut d = chosen(&["cold_blood", "dna_rewrite"], "dna_rewrite", "reptile");
    place(&mut d, 0, 0, GRAPPLER, ATT);
    field(&mut d, 0, WASTELAND);
    assert_eq!((stats(&d, 0, 0), d.races_of(CardRef::monster(0, 0))), ((1600, 1500), vec!["reptile".to_string()]));
}

// ----------------------------------------------- declared for the Duel

#[test]
fn unstable_dna_changes_both_players_monsters_everywhere() {
    let mut d = start([sigil_cards(&["dark_transplant", "unstable_dna"]), Vec::new()], &[]);
    let (_, races) = d.declare_options().unwrap();
    assert!(!races.iter().any(|r| r.eq_ignore_ascii_case("divine-beast")));
    declare(&mut d, 0, "Dragon");
    assert!(!d.declare_options().unwrap().1.iter().any(|a| a.eq_ignore_ascii_case("divine")));
    declare(&mut d, 0, "Fire");
    to_phase(&mut d, Phase::Main1);
    for p in 0..2 {
        for r in face_up(everywhere(&mut d, p, SILVER_FANG)) {
            assert_eq!((d.races_of(r), d.attributes_of(r)), (vec!["dragon".to_string()], vec!["fire".to_string()]), "{r:?}");
        }
    }
    // 2 face-up on the field; the face-down ones don't count.
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1400, 1200));
}

#[test]
fn genetic_override_gives_every_one_and_the_opponent_one() {
    let mut d = start([sigil_cards(&["genetic_override"]), Vec::new()], &[]);
    declare(&mut d, 0, "Plant");
    declare(&mut d, 0, "Divine");
    to_phase(&mut d, Phase::Main1);
    for r in face_up(everywhere(&mut d, 0, SILVER_FANG)) {
        assert_eq!((d.races_of(r).len(), d.attributes_of(r).len()), (21, 7), "{r:?}");
    }
    for r in face_up(everywhere(&mut d, 1, SILVER_FANG)) {
        assert_eq!((d.races_of(r), d.attributes_of(r)), (vec!["plant".to_string()], vec!["divine".to_string()]), "{r:?}");
    }
    // Every monster on the field counts, face-down ones too.
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1200 + 4 * 300, 1200));
}

#[test]
fn of_two_declarations_the_last_one_counts_and_they_beat_every() {
    // The first player declares first.
    let mut d = start([sigil_cards(&["unstable_dna"]), sigil_cards(&["unstable_dna"])], &[]);
    for (who, race, attribute) in [(0, "Dragon", "Fire"), (1, "Zombie", "Dark")] {
        declare(&mut d, who, race);
        declare(&mut d, who, attribute);
    }
    to_phase(&mut d, Phase::Main1);
    place(&mut d, 0, 0, OBELISK, ATT);
    assert_eq!((d.races_of(CardRef::monster(0, 0)), d.attributes_of(CardRef::monster(0, 0))), (vec!["zombie".to_string()], vec!["dark".to_string()]));

    let mut d = start([sigil_cards(&["attribute_mutation"]), sigil_cards(&["unstable_dna"])], &[]);
    declare(&mut d, 1, "Zombie");
    declare(&mut d, 1, "Dark");
    to_phase(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    assert_eq!((d.races_of(CardRef::monster(0, 0)), d.attributes_of(CardRef::monster(0, 0))), (vec!["zombie".to_string()], vec!["dark".to_string()]));
}

// ----------------------------------------------------------- archetypes

#[test]
fn name_changer_adds_an_archetype() {
    // Amazoness Village: 800 ATK for "Amazoness" monsters.
    let mut d = chosen(&["name_changer", "amazoness_village"], "name_changer", "Amazoness");
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (2000, 1200));
    assert_eq!(d.races_of(CardRef::monster(0, 0)), ["beast"]);

    // Terrorking Archfiend can be Normal Summoned with an "Archfiend".
    for (choice, may) in [("Archfiend", true), ("Harpie", false)] {
        let mut d = chosen(&["name_changer"], "name_changer", choice);
        place(&mut d, 0, 0, SILVER_FANG, ATT);
        d.players[0].hand = vec![TERRORKING].into();
        assert_eq!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), may, "{choice}");
    }
}

#[test]
fn toon_makes_real_toon_monsters() {
    // Toon Goblin Attack Force attacks directly unless they have a Toon.
    for (choice, direct) in [("Toon", false), ("Harpie", true)] {
        let mut cards = sigil_cards(&["name_changer"]);
        cards[0].choice = Some(choice.into());
        let mut d = start([Vec::new(), cards], &[]);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        up(&mut d, 0, 0, TOON_WORLD);
        place(&mut d, 0, 0, TOON_GOBLIN, ATT);
        place(&mut d, 1, 0, EMBRYONIC_BEAST, ATT);
        to_phase(&mut d, Phase::Battle);
        assert_eq!(attack_options(&d, 0).contains(&AttackTarget::Direct), direct, "{choice}");
    }
}

// --------------------------------------------------------------- the run

#[test]
fn the_choice_made_in_the_run_goes_into_the_duel() {
    let (data, db) = (rogue_data(), db());
    let mut run = RogueRun::new(&data, 3);
    run.offers.clear();
    run.sigils = vec!["dna_rewrite".into(), "name_changer".into()];
    run.chosen.insert("dna_rewrite".into(), Chosen::Race("warrior".into()));
    run.chosen.insert("name_changer".into(), Chosen::Archetype("Harpie".into()));
    let mut cfg = DuelConfig::default();
    apply_curses(&run, &data, &db, 0, &mut cfg, &mut [vec![SILVER_FANG; 40], vec![CELTIC; 40]]);
    let got: Vec<_> = cfg.sigils[0].iter().map(|s| (s.id.as_str(), s.choice.as_deref())).collect();
    assert_eq!(got, [("dna_rewrite", Some("warrior")), ("name_changer", Some("Harpie"))]);
}

#[test]
fn name_changer_offers_what_scripts_look_for() {
    let all = archetypes(&db(), &rogue_data());
    for a in ["Amazoness", "Archfiend", "Dark Scorpion", "Gravekeeper's", "Harpie", "LV", "Ojama", "Toon"] {
        assert!(all.iter().any(|x| x == a), "{a}: {all:?}");
    }
    let mut low: Vec<String> = all.iter().map(|a| a.to_lowercase()).collect();
    low.dedup();
    assert_eq!(low.len(), all.len(), "each once");
}

#[test]
fn the_ai_declares_what_its_deck_is() {
    let mut d = start([sigil_cards(&["unstable_dna"]), Vec::new()], &[]);
    for want in ["beast", "earth"] {
        let Action::Declare { index } = d.ai_declare() else { panic!() };
        assert!(d.declare_options().unwrap().1[index as usize].eq_ignore_ascii_case(want), "{want}");
        d.apply(Action::Declare { index }).unwrap();
    }
}
