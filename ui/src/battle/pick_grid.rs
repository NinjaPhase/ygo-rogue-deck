//! A card to pick while an effect resolves, from piles (the Deck, the
//! Extra Deck, a GY...): a grid of the cards rather than a list of names.
//! Copies in the same place share a cell; cards from more than one place
//! say where they are, and a long list splits into a tab for each place.

use duel_core::*;
use duel_core::card::CardKind;

use crate::scene::HUMAN;
use super::Battle;

/// More cells than this (2 rows of 6) from more than one place: tabs.
pub const TABS_OVER: usize = 12;

/// One cell of the grid: the card, and how many copies of it in that place.
#[derive(Debug, Clone, PartialEq)]
pub struct PickCell {
    /// The copy picked when the cell is chosen.
    pub card: CardRef,
    pub id: CardId,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct PickGrid {
    /// What the pick is for ("Choose a "Dark Magician" monster in your Deck
    /// to Special Summon").
    pub title: String,
    /// Where the cards come from ("From your Deck or Extra Deck").
    pub from: String,
    /// The card whose effect is picking (a sigil: its icon and name head
    /// the grid).
    pub source: CardId,
    /// Every cell, the strongest first.
    pub cells: Vec<PickCell>,
    /// The places the cards are in, in tab order.
    pub places: Vec<Location>,
    /// The tab showing (`None`: all of them).
    pub tab: Option<Location>,
    /// The pick may stop here ("up to", "any number of").
    pub can_pass: bool,
    /// The order matters (Big Eye): clicking numbers the cards 1, 2, 3...
    /// and Done sends them.
    pub ordered: bool,
    /// One card is marked by a click (another takes its place), and Done
    /// sends it (see [`Battle::pick_held`]).
    pub held: bool,
    /// An ordered pick's cards so far, first first; a held one's card.
    pub order: Vec<CardRef>,
    /// How many cards it takes.
    pub needed: usize,
}

impl PickGrid {
    /// The cells the tab showing holds.
    pub fn shown(&self) -> Vec<&PickCell> {
        self.cells.iter().filter(|c| self.tab.is_none_or(|t| c.card.loc == t)).collect()
    }

    /// Cards from more than one place: each says where it is (in All).
    pub fn tagged(&self) -> bool {
        self.places.len() > 1 && self.tab.is_none()
    }

    /// A tab for each place (and All), switched with LB / RB.
    pub fn tabs(&self) -> bool {
        self.places.len() > 1 && self.cells.len() > TABS_OVER
    }

    /// The tabs, All (`None`) first, with how many cells each holds.
    pub fn tab_list(&self) -> Vec<(Option<Location>, usize)> {
        std::iter::once((None, self.cells.len()))
            .chain(self.places.iter().map(|&l| (Some(l), self.cells.iter().filter(|c| c.card.loc == l).count())))
            .collect()
    }

    /// "From your hand", "From your opponent's GY"...
    pub fn place_from(player: PlayerId, places: &[Location]) -> String {
        let whose = if player == HUMAN { "your" } else { "your opponent's" };
        let names: Vec<&str> = places.iter().map(|&l| place_name(l)).collect();
        let list = match names.as_slice() {
            [] => String::new(),
            [one] => one.to_string(),
            [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
        };
        format!("From {whose} {list}")
    }
}

/// The places a pick can come from, in tab order.
const PLACES: [Location; 5] = [Location::Hand, Location::Deck, Location::Extra, Location::Grave, Location::Banished];

/// A place as a sentence names it.
fn place_name(l: Location) -> &'static str {
    match l {
        Location::Hand => "hand",
        Location::Deck => "Deck",
        Location::Extra => "Extra Deck",
        Location::Grave => "GY",
        Location::Banished => "banished cards",
        _ => "field",
    }
}

/// A place as its tag (and tab) names it.
pub fn place_tag(l: Location) -> &'static str {
    match l {
        Location::Hand => "Hand",
        Location::Deck => "Deck",
        Location::Extra => "Extra",
        Location::Grave => "GY",
        Location::Banished => "Banished",
        _ => "Field",
    }
}

impl Battle {
    /// The pick asked for now is one a sigil makes from the human's Extra
    /// Deck (Fusion Time's Fusion Monster): it is always shown, even with
    /// one card, and waits for Done.
    pub fn pick_held(&self) -> bool {
        let prompt = self.duel.prompt();
        let PromptKind::Pick { card } = prompt.kind else { return false };
        let options = self.duel.pick_options();
        prompt.player == HUMAN
            && self.duel.sigil_id(card).is_some()
            && self.duel.pick_progress().is_some_and(|p| (p.min, p.max) == (1, 1))
            && !options.is_empty()
            && options.iter().all(|r| r.player == HUMAN && r.loc == Location::Extra)
    }

    /// The grid the human picks from, if the engine is asking them to pick
    /// from piles whose cards they can see (anything else stays a hand
    /// pick, or a window prompt's list).
    pub fn pick_grid(&self) -> Option<PickGrid> {
        let prompt = self.duel.prompt();
        let PromptKind::Pick { card } = prompt.kind else { return None };
        if self.scripted || prompt.player != HUMAN || self.hand_pick_options().is_some() {
            return None;
        }
        let options = self.duel.pick_options();
        let shown = self.duel.pick_shown();
        let seen = |r: &CardRef| match r.loc {
            Location::Hand | Location::Deck | Location::Extra => r.player == HUMAN || shown,
            Location::Grave | Location::Banished => true,
            _ => false,
        };
        // One owner's piles (a GY of either player is still one list).
        if options.is_empty() || !options.iter().all(seen) || options.iter().any(|r| r.player != options[0].player) {
            return None;
        }
        // Copies in one place share a cell (not when ordering them: each
        // gets its own number, in the order they are now).
        let (ordered, held) = (self.duel.pick_ordered(), self.pick_held());
        let mut cells: Vec<PickCell> = Vec::new();
        for r in options.iter().copied() {
            let Some(id) = self.duel.card_at(r) else { continue };
            match cells.iter_mut().find(|c| !ordered && c.id == id && c.card.loc == r.loc) {
                Some(c) => c.count += 1,
                None => cells.push(PickCell { card: r, id, count: 1 }),
            }
        }
        // Monsters first, highest Level then ATK, then by name.
        let key = |c: &PickCell| {
            let d = self.duel.card(c.id);
            let monster = d.is_some_and(|d| d.kind == CardKind::Monster);
            let level = d.map_or(0, |d| d.level as i32);
            let atk = d.map_or(0, |d| d.atk);
            (!monster, -level, -atk, d.map(|d| d.name.clone()).unwrap_or_default(), c.card.loc as u8)
        };
        if !ordered {
            cells.sort_by_key(key);
        }
        let places: Vec<Location> = PLACES.into_iter().filter(|&l| cells.iter().any(|c| c.card.loc == l)).collect();
        let title = self
            .duel
            .pick_prompt()
            .map(|(p, _)| p.to_string())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| format!("{}: choose a card", self.card_name(card)));
        let tab = self.pick_tab.as_ref().filter(|(t, _)| *t == title).map(|&(_, l)| l).filter(|l| places.contains(l));
        let mut grid = PickGrid {
            from: PickGrid::place_from(options[0].player, &places),
            source: card,
            cells,
            tab: None,
            title,
            can_pass: self.legal().contains(&Action::Pass),
            places,
            ordered,
            held,
            order: if ordered || held { self.pick_order.iter().copied().filter(|r| options.contains(r)).collect() } else { Vec::new() },
            needed: self.duel.pick_progress().map_or(0, |p| p.max),
        };
        if grid.tabs() {
            grid.tab = tab;
        }
        Some(grid)
    }

    /// An ordered pick's card clicked: numbered next, or (numbered
    /// already) taken back, those after it moving down one. A held pick's:
    /// marked in place of the one before, or taken back.
    pub fn toggle_pick_order(&mut self, r: CardRef) {
        let options = self.duel.pick_options();
        self.pick_order.retain(|o| options.contains(o));
        if let Some(i) = self.pick_order.iter().position(|&o| o == r) {
            self.pick_order.remove(i);
        } else if self.pick_held() {
            self.pick_order = vec![r];
        } else if self.pick_order.len() < self.duel.pick_progress().map_or(0, |p| p.max) {
            self.pick_order.push(r);
        }
        self.version += 1;
    }

    /// An ordered (or held) pick's Done: its cards, in order, once all are
    /// numbered.
    pub fn finish_pick_order(&mut self) {
        let options = self.duel.pick_options();
        let order: Vec<CardRef> = self.pick_order.iter().copied().filter(|r| options.contains(r)).collect();
        if order.len() < self.duel.pick_progress().map_or(usize::MAX, |p| p.max) {
            return;
        }
        self.pick_order.clear();
        for r in order {
            if !self.duel.pick_options().contains(&r) {
                break;
            }
            self.apply(Action::Pick { card: r });
        }
    }

    /// LB / RB: the tab before or after the one showing (wrapping round).
    pub fn cycle_pick_tab(&mut self, step: i32) -> bool {
        let Some(grid) = self.pick_grid().filter(|g| g.tabs()) else { return false };
        let tabs: Vec<Option<Location>> = grid.tab_list().into_iter().map(|(t, _)| t).collect();
        let at = tabs.iter().position(|&t| t == grid.tab).unwrap_or(0) as i32;
        let next = tabs[(at + step).rem_euclid(tabs.len() as i32) as usize];
        self.set_pick_tab(&grid.title, next);
        true
    }

    /// Show tab `tab` (`None`: All) of the pick titled `title`.
    pub fn set_pick_tab(&mut self, title: &str, tab: Option<Location>) {
        self.pick_tab = tab.map(|l| (title.to_string(), l));
        self.version += 1;
    }
}
