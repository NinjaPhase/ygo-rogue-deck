//! Story Mode's content, after Yu-Gi-Oh! The Eternal Duelist Soul: the
//! Initial Deck the player picks (Black, Red or Green, each rolled from
//! eleven pools) and the duelists of the character select, each with a
//! fixed Deck.
//!
//! Data, loaded from a directory (`assets/data/story/` in the repo):
//! `starters.json` and `opponents/*.json` (one duelist per file, in file
//! order). Both are written by `tools/story/import_eds.py`, which also lists
//! the cards still missing in `docs/story/STORY_CARDS_MISSING.md`.

use std::collections::BTreeMap;
use std::path::Path;

use rand::SeedableRng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::DuelError;
use crate::card::{CardDb, CardId};
use crate::rogue::{DeckEntry, OpponentDeck, Spoils};

/// One of the Initial Deck's colours.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StarterDef {
    /// `black`, `red` or `green`: the key of each pool's `picks`.
    pub id: String,
    pub name: String,
    /// Cards it holds when every pool is whole.
    #[serde(default)]
    pub size: usize,
}

/// A pool the Initial Deck takes cards from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StarterPool {
    pub name: String,
    /// Every card of the pool is taken.
    #[serde(default)]
    pub fixed: bool,
    /// How many cards each colour takes from it.
    pub picks: BTreeMap<String, u32>,
    pub cards: Vec<DeckEntry>,
    /// Its cards not in the card database yet: never dealt.
    #[serde(default)]
    pub pending: Vec<DeckEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Starters {
    pub decks: Vec<StarterDef>,
    pub pools: Vec<StarterPool>,
}

impl Starters {
    /// Roll colour `id`'s Initial Deck: from each pool, as many of its
    /// cards (each copy once) as the colour takes, at random, of those the
    /// database has. Sorted. Empty for an unknown colour.
    pub fn roll(&self, id: &str, db: &CardDb, seed: u64) -> Vec<CardId> {
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed ^ 0x5354_4152_5445_5231);
        let mut deck = Vec::new();
        for pool in &self.pools {
            let Some(&n) = pool.picks.get(id) else { continue };
            let mut copies: Vec<CardId> = pool
                .cards
                .iter()
                .filter(|e| db.is_ready(e.id))
                .flat_map(|e| std::iter::repeat_n(e.id, e.count as usize))
                .collect();
            copies.shuffle(&mut rng);
            copies.truncate(n as usize);
            deck.extend(copies);
        }
        deck.sort_unstable();
        deck
    }

    /// The cards colour `id` leans on: those of the pool it takes the most
    /// more of than the other colours do (Red's Pool 6), in file order.
    pub fn signature(&self, id: &str) -> Vec<&DeckEntry> {
        self.pools
            .iter()
            .filter(|p| !p.fixed)
            .max_by_key(|p| {
                let mine = p.picks.get(id).copied().unwrap_or(0) as i64;
                let least = p.picks.values().copied().min().unwrap_or(0) as i64;
                mine - least
            })
            .map(|p| p.cards.iter().collect())
            .unwrap_or_default()
    }
}

/// A duelist of the character select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryOpponent {
    pub id: String,
    pub name: String,
    /// File name in the duelists' portraits folder.
    #[serde(default)]
    pub portrait: Option<String>,
    /// EDS's stage (1: there from the start).
    #[serde(default = "one")]
    pub stage: u32,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub source: String,
    pub deck: OpponentDeck,
}

fn one() -> u32 {
    1
}

impl StoryOpponent {
    /// The Main Deck's card count the database has.
    pub fn deck_size(&self, db: &CardDb) -> usize {
        crate::rogue::opponent_deck(db, &self.deck).len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryData {
    pub starters: Starters,
    pub opponents: Vec<StoryOpponent>,
}

fn bad(msg: String) -> DuelError {
    DuelError::StoryData(msg)
}

impl StoryData {
    pub fn load(dir: impl AsRef<Path>) -> Result<Self, DuelError> {
        let dir = dir.as_ref();
        let text = crate::plat::fs::read_to_string(dir.join("starters.json")).map_err(|e| bad(format!("starters.json: {e}")))?;
        let starters: Starters = serde_json::from_str(&text).map_err(|e| bad(format!("starters.json: {e}")))?;
        let mut files: Vec<_> = crate::plat::fs::read_dir(dir.join("opponents"))
            .map_err(|e| bad(format!("opponents: {e}")))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        let mut opponents = Vec::new();
        for f in files {
            let text = crate::plat::fs::read_to_string(&f)?;
            let opp: StoryOpponent = serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", f.display())))?;
            opponents.push(opp);
        }
        if starters.decks.is_empty() {
            return Err(bad("starters.json: no decks".into()));
        }
        Ok(Self { starters, opponents })
    }

    pub fn opponent(&self, id: &str) -> Option<&StoryOpponent> {
        self.opponents.iter().find(|o| o.id == id)
    }
}

/// A Story save's progress.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryProgress {
    /// The Initial Deck's colour picked (a [`StarterDef`] id).
    #[serde(default)]
    pub starter: Option<String>,
    /// The duelist of the duel being played (an id), until it is recorded.
    #[serde(default)]
    pub opponent: Option<String>,
    /// Duels won and lost against each duelist, by id.
    #[serde(default)]
    pub wins: BTreeMap<String, u32>,
    #[serde(default)]
    pub losses: BTreeMap<String, u32>,
    /// A won duel's card roulette, until accepted.
    #[serde(default)]
    pub spoils: Option<Spoils>,
}

impl StoryProgress {
    pub fn record(&self, id: &str) -> (u32, u32) {
        (self.wins.get(id).copied().unwrap_or(0), self.losses.get(id).copied().unwrap_or(0))
    }
}

/// Cards a won Story duel gives on the roulette.
pub const STORY_SPOILS_CARDS: usize = 1;

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: CardId, count: u32) -> DeckEntry {
        DeckEntry { id, count, name: String::new() }
    }

    #[test]
    fn a_roll_takes_each_colours_picks_from_each_pool() {
        let db = CardDb::load(format!("{}/../assets/data/cards/cards.db", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let ids: Vec<CardId> = db.ids().into_iter().filter(|&id| !db.get(id).unwrap().is_extra_deck()).take(8).collect();
        let pool = |cards: Vec<DeckEntry>, red: u32, green: u32| StarterPool {
            name: String::new(),
            fixed: false,
            picks: [("red".to_string(), red), ("green".to_string(), green)].into_iter().collect(),
            cards,
            pending: Vec::new(),
        };
        let starters = Starters {
            decks: Vec::new(),
            pools: vec![
                pool(vec![entry(ids[0], 2), entry(ids[1], 1)], 3, 3),
                pool(ids[2..8].iter().map(|&id| entry(id, 1)).collect(), 4, 1),
                // Not in the database: never dealt.
                pool(vec![entry(1, 1)], 1, 1),
            ],
        };
        let red = starters.roll("red", &db, 7);
        assert_eq!(red.len(), 7);
        assert_eq!(red.iter().filter(|&&id| id == ids[0]).count(), 2, "the fixed copies");
        assert_eq!(starters.roll("green", &db, 7).len(), 4);
        assert_eq!(starters.roll("red", &db, 7), red, "the same seed, the same deck");
        assert!(starters.roll("blue", &db, 7).is_empty());
        assert_eq!(starters.signature("red").len(), 6, "red takes 3 more from the second pool");
    }

    #[test]
    fn a_won_story_duel_counts_and_puts_a_card_of_their_deck_on_the_roulette() {
        let root = env!("CARGO_MANIFEST_DIR");
        let db = CardDb::load(format!("{root}/../assets/data/cards/cards.db")).unwrap();
        let data = StoryData::load(format!("{root}/../assets/data/story")).unwrap();
        let mut save = crate::SaveData::new_story(0, "red", &db, &data, 3);
        assert_eq!(save.deck.len(), 40);
        assert_eq!(save.story.as_ref().unwrap().starter.as_deref(), Some("red"));
        let coins = save.coins;
        save.story_mut().opponent = Some("yugi_muto".into());
        save.record_story_result(true, &db, &data, 9);
        assert_eq!(save.coins, coins + crate::save::WIN_REWARD);
        let story = save.story.as_ref().unwrap();
        assert_eq!(story.record("yugi_muto"), (1, 0));
        assert!(story.opponent.is_none());
        let card = save.spoils().expect("a roulette").cards[0];
        let yugi = crate::rogue::deck_copies(&db, &data.opponent("yugi_muto").unwrap().deck);
        assert!(yugi.contains(&card));
        assert_eq!(save.in_trunk(card), 1);
        let new = save.reroll_spoils(0).unwrap();
        assert_eq!(save.coins, coins + crate::save::WIN_REWARD - crate::rogue::SPOILS_REROLL_PRICE);
        assert_eq!(save.in_trunk(new), 1, "the old card swapped for the new");
        save.accept_spoils(&db);
        assert!(save.spoils().is_none());
        // A loss: coins and the record, no roulette.
        save.story_mut().opponent = Some("joey_wheeler".into());
        save.record_story_result(false, &db, &data, 10);
        assert_eq!(save.story.as_ref().unwrap().record("joey_wheeler"), (0, 1));
        assert!(save.spoils().is_none());
    }

    #[test]
    fn the_eds_data_loads_with_three_40_card_starters() {
        let dir = format!("{}/../assets/data/story", env!("CARGO_MANIFEST_DIR"));
        let data = StoryData::load(&dir).unwrap();
        let ids: Vec<&str> = data.starters.decks.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["black", "red", "green"]);
        assert!(data.starters.decks.iter().all(|d| d.size == 40));
        assert_eq!(data.opponents.len(), 5);
        assert!(data.opponent("yugi_muto").is_some());
    }
}
