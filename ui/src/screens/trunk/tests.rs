

// Not `super::*`: gpui's `test` macro would shadow the built-in one.
use duel_core::card::{CardKind, Subtype};
use duel_core::{CardData, CardDb, CardId};

use super::{FilterKind, SortBy, TrunkFilter, sort_key_by};

fn card(id: CardId, kind: CardKind, attr: Option<&str>, race: Option<&str>, atk: i32, def: i32, sub: Subtype) -> CardData {
    CardData {
        id,
        name: format!("Card {id}"),
        kind,
        subtypes: vec![sub],
        attribute: attr.map(String::from),
        race: race.map(String::from),
        level: 4,
        atk,
        def,
        text: String::new(),
        effects: vec![],
        set_code: "t".into(),
    }
}

fn db() -> CardDb {
    CardDb::from_cards([
        card(1, CardKind::Monster, Some("DARK"), Some("Dragon"), 1500, 2000, Subtype::Normal),
        card(2, CardKind::Monster, Some("LIGHT"), Some("Warrior"), 2500, 1000, Subtype::Effect),
        card(3, CardKind::Spell, None, None, 0, 0, Subtype::Equip),
        card(4, CardKind::Trap, None, None, 0, 0, Subtype::Normal),
        card(5, CardKind::Monster, Some("DARK"), Some("Warrior"), 1800, 1200, Subtype::Normal),
        card(6, CardKind::Monster, Some("DARK"), Some("Dragon"), 3000, 2500, Subtype::Fusion),
        card(7, CardKind::Monster, Some("DARK"), Some("Dragon"), 2800, 2900, Subtype::Ritual),
    ])
}

fn shown(f: &TrunkFilter) -> Vec<CardId> {
    let db = db();
    (1..=5).filter(|&id| f.matches(db.get(id).unwrap())).collect()
}

fn pick(f: &mut TrunkFilter, k: FilterKind, v: &str) {
    f.picks[k as usize].insert(v.into());
}

#[test]
fn filters_or_within_and_across() {
    let mut f = TrunkFilter::default();
    assert!(f.is_empty());
    assert_eq!(shown(&f), vec![1, 2, 3, 4, 5]);
    pick(&mut f, FilterKind::Attribute, "DARK");
    assert_eq!(shown(&f), vec![1, 5]);
    pick(&mut f, FilterKind::Attribute, "LIGHT");
    assert_eq!(shown(&f), vec![1, 2, 5]);
    pick(&mut f, FilterKind::MonsterType, "warrior");
    assert_eq!(shown(&f), vec![2, 5]);

    let mut f = TrunkFilter::default();
    pick(&mut f, FilterKind::SpellTrap, "normal");
    assert_eq!(shown(&f), vec![4]);
    pick(&mut f, FilterKind::Kind, "spell");
    assert_eq!(shown(&f), Vec::<CardId>::new());

    // Level bands: monsters only.
    let mut f = TrunkFilter::default();
    pick(&mut f, FilterKind::Level, "1-4");
    assert_eq!(shown(&f), vec![1, 2, 5]);
    pick(&mut f, FilterKind::Level, "7+");
    assert_eq!(shown(&f), vec![1, 2, 5]);
    f.picks[FilterKind::Level as usize].remove("1-4");
    assert_eq!(shown(&f), Vec::<CardId>::new());
}

#[test]
fn options_come_from_the_database() {
    let db = db();
    assert_eq!(FilterKind::Attribute.options(&db), vec!["DARK", "LIGHT"]);
    assert_eq!(FilterKind::MonsterType.options(&db), vec!["dragon", "warrior"]);
    assert_eq!(FilterKind::SpellTrap.option_label("quickplay"), "Quick-Play");
    assert_eq!(FilterKind::MonsterType.option_label("warrior"), "Warrior");
}

#[test]
fn attack_and_defense_put_monsters_first() {
    let db = db();
    let order = |by| {
        let mut v: Vec<CardId> = vec![3, 4, 1, 2, 5];
        v.sort_by_cached_key(|&id| sort_key_by(by, &db, id, 0, (0, 0)));
        v
    };
    assert_eq!(order(SortBy::Attack), vec![2, 5, 1, 3, 4]);
    assert_eq!(order(SortBy::Defense), vec![1, 5, 2, 3, 4]);
    assert_eq!(order(SortBy::Attribute), vec![5, 1, 2, 3, 4]);
    assert_eq!(SortBy::Name.next(), SortBy::CardType);
}

#[test]
fn attack_and_defense_count_the_sigils() {
    let db = db();
    // Card 1 sorts after 2 and 5 on its printed ATK; a big enough sigil
    // bonus puts it first.
    let bonus = |id: CardId| if id == 1 { (5000, 5000) } else { (0, 0) };
    for by in [SortBy::Attack, SortBy::Defense] {
        let mut v: Vec<CardId> = vec![3, 4, 2, 5, 1];
        v.sort_by_cached_key(|&id| sort_key_by(by, &db, id, 0, bonus(id)));
        assert_eq!(v[0], 1, "{by:?}");
    }
}

#[test]
fn fusion_and_ritual_monsters_follow_the_others() {
    let db = db();
    let order = |by| {
        let mut v: Vec<CardId> = vec![6, 3, 7, 4, 1, 2, 5];
        v.sort_by_cached_key(|&id| sort_key_by(by, &db, id, 0, (0, 0)));
        v
    };
    // Normal and Effect together by ATK, then Fusion/Ritual, then the rest.
    assert_eq!(order(SortBy::Attack), vec![2, 5, 1, 6, 7, 3, 4]);
    assert_eq!(order(SortBy::Defense), vec![1, 5, 2, 7, 6, 3, 4]);
    assert_eq!(order(SortBy::MonsterType), vec![1, 2, 5, 6, 7, 3, 4]);
    // Card Type: Normal (by level, then ATK), Effect, Fusion, Ritual.
    assert_eq!(order(SortBy::CardType), vec![5, 1, 2, 6, 7, 3, 4]);
}

#[test]
fn newest_puts_the_last_received_first() {
    let db = db();
    let stamp = |id: CardId| match id {
        4 => 9,
        1 => 7,
        _ => 0,
    };
    let mut v: Vec<CardId> = vec![3, 4, 1, 2, 5];
    v.sort_by_cached_key(|&id| sort_key_by(SortBy::Newest, &db, id, stamp(id), (0, 0)));
    // The rest (never stamped) by name, whatever their type.
    assert_eq!(v, [4, 1, 2, 3, 5]);
}

#[test]
fn a_card_in_two_arts_gets_a_tile_each() {
    use duel_core::save::{Mode, SaveData, StartKind};
    let db = db();
    let mut save = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    // Card 1: two standard copies and one SDK copy; card 2: one copy.
    save.trunk.insert(1, 3);
    save.trunk.insert(2, 1);
    save.arts.entry(1).or_default().insert("SDK".into(), 1);
    let mut tiles = super::trunk_entries(&save);
    tiles.sort();
    assert_eq!(tiles, vec![(1, None, 2), (1, Some("SDK".into()), 1), (2, None, 1)]);
    // Every SDK copy in the deck: its tile stays as a ghost.
    save.add_to_deck_as(&db, 1, Some("SDK")).unwrap();
    let mut tiles = super::trunk_entries(&save);
    tiles.sort();
    assert_eq!(tiles, vec![(1, None, 2), (1, Some("SDK".into()), 0), (2, None, 1)]);
    // A card in one art only: one tile.
    save.remove_from_deck_as(1, Some("SDK")).unwrap();
    save.arts.clear();
    assert_eq!(super::trunk_entries(&save).iter().filter(|t| t.0 == 1).count(), 1);
}

#[test]
fn the_detail_steps_round_the_ends() {
    use super::state::{Zoom, ZoomCard};
    let cards = (1..=3).map(|id| ZoomCard { id, art: None, key: ("trunk", id as usize).into() }).collect();
    let mut z = Zoom::new(cards, 0);
    z.step(-1);
    assert_eq!(z.card().map(|c| c.id), Some(3));
    z.step(1);
    z.step(1);
    assert_eq!(z.card().map(|c| c.id), Some(2));
    // Opened past the end: on the last card.
    let z = Zoom::new(vec![ZoomCard { id: 9, art: None, key: "x".into() }], 5);
    assert_eq!(z.at, 0);
}

#[test]
fn the_detail_names_the_print_of_its_art() {
    use duel_core::card::{CardSet, Rarity};
    let set = |code: &str, name: &str, cards: Vec<(CardId, Rarity)>, arts: Vec<(CardId, String)>| CardSet {
        code: code.into(),
        name: name.into(),
        cards,
        arts,
        ..CardSet::default()
    };
    let db = db()
        .with_set(set("t", "Test Set", vec![(2, Rarity::Common), (1, Rarity::Ultra)], vec![]))
        .with_set(set("sdk", "Starter Deck: Kaiba", vec![(1, Rarity::Common)], vec![(1, "SDK".into())]));
    let c = db.get(1).unwrap();
    assert_eq!(super::zoom::card_print(&db, c, None), (Rarity::Ultra, Some("T-002 · Test Set".into())));
    assert_eq!(super::zoom::card_print(&db, c, Some("SDK")), (Rarity::Common, Some("SDK-001 · Starter Deck: Kaiba".into())));
    // In no set: its own set's code.
    let lone = db.get(3).unwrap();
    assert_eq!(super::zoom::card_print(&db, lone, None).1, Some("T".into()));
}

#[test]
fn the_detail_names_a_tcg_print_before_an_ocg_one() {
    use duel_core::card::{CardSet, Rarity, Region};
    let set = |code: &str, name: &str, region, cards: Vec<(CardId, Rarity)>| CardSet {
        code: code.into(),
        name: name.into(),
        region,
        cards,
        ..CardSet::default()
    };
    // Card 1's own set is the OCG one, but it is also in a TCG pack; card 2
    // is only in the OCG set.
    let db = db()
        .with_set(set("t", "Vol.T", Region::Ocg, vec![(2, Rarity::Common), (1, Rarity::Rare)]))
        .with_set(set("TCG", "TCG Pack", Region::Tcg, vec![(1, Rarity::Common)]));
    let print = |id| super::zoom::card_print(&db, db.get(id).unwrap(), None);
    assert_eq!(print(1), (Rarity::Common, Some("TCG-001 · TCG Pack".into())));
    assert_eq!(print(2), (Rarity::Common, Some("T-001 · Vol.T (OCG)".into())));
}

#[test]
fn deck_details_list_each_card_once() {
    use duel_core::save::{Mode, SaveData, StartKind};
    let db = db();
    let mut save = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    save.deck = vec![1, 1, 2];
    let state = super::TrunkState::default();
    let cards = super::zoom::zoom_cards(&state, &save, &db, None, "deck");
    // In the deck's order (card 2 sorts first), each keyed by its first
    // copy's tile.
    assert_eq!(cards.iter().map(|c| c.id).collect::<Vec<_>>(), vec![2, 1]);
    let key = |i: usize| -> gpui_kit::ElementId { ("deck", i).into() };
    assert_eq!(cards.iter().map(|c| c.key.clone()).collect::<Vec<_>>(), vec![key(0), key(1)]);
}

#[test]
fn related_sections_keep_order_split_by_owned_and_skip_empty_ones() {
    use duel_core::card::{Link, Relation};
    use duel_core::save::{Mode, SaveData, StartKind};
    use super::related::{marks, sections};

    let rel = |id: CardId, link: Link, rank: i32| (1, Relation { id, link, param: None, rank, matched: vec![] });
    // Card 1's relations: 2 by name, 3 and 4 any monster, 5 by Type.
    let db = db().with_relations([rel(4, Link::AnyMonster, 0), rel(2, Link::Name, 0), rel(3, Link::AnyMonster, -1), rel(5, Link::Race, 0)]);
    let mut save = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    save.trunk.clear();
    save.deck.clear();
    save.extra.clear();
    save.trunk.insert(2, 1);
    save.trunk.insert(3, 2);

    let owned = sections(&db, &save, 1, true);
    let got: Vec<_> = owned.iter().map(|s| (s.link, s.cards.iter().map(|r| r.id).collect::<Vec<_>>())).collect();
    // Race has no owned card: left out, so "Any monster" comes second.
    assert_eq!(got, vec![(Link::Name, vec![2]), (Link::AnyMonster, vec![3])]);

    let unowned = sections(&db, &save, 1, false);
    let got: Vec<_> = unowned.iter().map(|s| (s.link, s.cards.iter().map(|r| r.id).collect::<Vec<_>>())).collect();
    assert_eq!(got, vec![(Link::Race, vec![5]), (Link::AnyMonster, vec![4])]);

    assert!(sections(&db, &save, 2, true).is_empty(), "no relations");

    // Lit words: every match, none overlapping, in order.
    let text = "Target 1 \"Dark Magician\"; Dark Magician gains 500.";
    let m = marks(text, &["\"Dark Magician\"".into(), "Dark Magician".into()]);
    assert_eq!(m.iter().map(|r| &text[r.clone()]).collect::<Vec<_>>(), vec!["\"Dark Magician\"", "Dark Magician"]);
}
