//! What happened in a run, kept in its save for the telemetry server
//! (`crate::log::RunRecord`): each shop's stock and what was bought from it,
//! the buffs and cursed sigils offered and taken, and each Duel with the
//! build it was fought with. No clock and no random numbers in here, so two
//! runs played alike have the same journal.

use serde::{Deserialize, Serialize};

use super::data::RogueData;
use super::run::RogueRun;
use super::shop::ShopOffer;
use super::stats::{DuelStats, FinalBlow};
use crate::card::CardId;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunLog {
    /// Empty until the game first logs the run ([`RunLog::begin`]).
    #[serde(default)]
    pub id: String,
    /// UTC, RFC 3339.
    #[serde(default)]
    pub started_at: String,
    /// The run was under way when its journal began: its first rounds are
    /// missing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub partial: bool,
    #[serde(default)]
    pub events: Vec<RunEvent>,
}

impl RunLog {
    /// Name the run, once.
    pub fn begin(&mut self, id: String, now: String, round: u32) {
        if self.id.is_empty() {
            self.id = id;
            self.started_at = now;
            // Its Duels so far, if the journal has them all.
            let known = self.events.iter().filter(|e| matches!(e, RunEvent::Duel(_))).count() as u32;
            self.partial = known < round;
        }
    }

    /// The Duel just recorded is log `id`.
    pub fn name_duel(&mut self, id: &str) {
        if let Some(RunEvent::Duel(d)) = self.events.iter_mut().rev().find(|e| matches!(e, RunEvent::Duel(_))) {
            d.duel_id = id.to_string();
        }
    }
}

/// Something offered, and whether it was taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offered<T> {
    pub id: T,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub taken: bool,
}

/// `round` is that of the next Duel (0-based), or of the Duel itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum RunEvent {
    /// A shop's stock as it was left: at the next Duel, or at a reroll.
    Shop {
        round: u32,
        cards: Vec<Offered<CardId>>,
        packs: Vec<Offered<String>>,
        sigils: Vec<Offered<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        deck: Option<Offered<String>>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        rerolled: bool,
    },
    /// A Spirit buff offer: one taken, or none (rerolled).
    Buffs { round: u32, options: Vec<Offered<String>> },
    /// A cursed sigil offer, likewise.
    Cursed { round: u32, options: Vec<Offered<String>> },
    Duel(Box<RunDuel>),
}

/// The build a Duel is fought with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Build {
    /// Sigil slots (`None`: a Rogue run, which has no limit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
    /// The sigils in force: in Spirit Mode, those in slots.
    #[serde(default)]
    pub sigils: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spares: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buffs: Vec<String>,
    /// The active groups and their Ranks (1 to 3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<(String, u32)>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunDuel {
    pub round: u32,
    pub duel_id: String,
    pub opponent: String,
    pub shadow: bool,
    pub won: bool,
    pub turns: u32,
    /// The player's LP as it began and ended, and the opponent's.
    pub lp: [i32; 2],
    pub opponent_lp: [i32; 2],
    pub coins: u32,
    pub deck: u32,
    pub build: Build,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_blow: Option<FinalBlow>,
}

fn offered<T: PartialEq>(options: impl IntoIterator<Item = T>, taken: Option<&T>) -> Vec<Offered<T>> {
    options.into_iter().map(|id| Offered { taken: taken == Some(&id), id }).collect()
}

impl RogueRun {
    /// What the run goes into a Duel with now.
    pub fn build(&self, data: &RogueData) -> Build {
        Build {
            slots: self.spirit.as_ref().map(|_| self.slots(data) as u32),
            sigils: self.sigils.clone(),
            spares: self.spares().to_vec(),
            buffs: self.buffs(data).map(|b| b.id.clone()).collect(),
            groups: if self.spirit.is_some() {
                self.group_ranks(data).iter().filter(|g| g.rank > 0).map(|g| (g.group.id.clone(), g.rank)).collect()
            } else {
                Vec::new()
            },
        }
    }

    /// Note the stock of the shop that is about to go.
    pub(crate) fn log_shop(&mut self, rerolled: bool) {
        let Some(shop) = &self.shop else { return };
        let of = |(id, sold): &(String, bool)| Offered { id: id.clone(), taken: *sold };
        self.log.events.push(RunEvent::Shop {
            round: self.round,
            cards: shop.cards.iter().map(|(id, _, sold)| Offered { id: *id, taken: *sold }).collect(),
            packs: shop.packs.iter().enumerate().map(|(i, sold)| Offered { id: ShopOffer::pack_set(shop, i).to_string(), taken: *sold }).collect(),
            sigils: shop.sigils.iter().map(of).collect(),
            deck: shop.deck.as_ref().map(of),
            rerolled,
        });
    }

    pub(crate) fn log_buffs(&mut self, options: Vec<String>, taken: Option<&String>) {
        self.log.events.push(RunEvent::Buffs { round: self.round, options: offered(options, taken) });
    }

    pub(crate) fn log_cursed(&mut self, options: Vec<String>, taken: Option<&String>) {
        self.log.events.push(RunEvent::Cursed { round: self.round, options: offered(options, taken) });
    }

    /// Note the finished Duel, before anything of it changes the run.
    pub(crate) fn log_duel(&mut self, won: bool, stats: &DuelStats, data: &RogueData, coins: u32, deck: u32) {
        self.log_shop(false);
        let lp = self.duel_lp(data);
        let duel = RunDuel {
            round: self.round,
            duel_id: String::new(),
            opponent: self.opponent(data).name.clone(),
            shadow: self.is_shadow(data),
            won,
            turns: stats.turn,
            lp: [lp[0], stats.my_lp.unwrap_or(lp[0])],
            opponent_lp: [lp[1], stats.opponent_lp],
            coins,
            deck,
            build: self.build(data),
            final_blow: stats.final_blow.filter(|_| !won),
        };
        self.log.events.push(RunEvent::Duel(Box::new(duel)));
    }
}
