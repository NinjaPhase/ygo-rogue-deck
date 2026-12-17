//! The duel log (a line per step, and the recorder's file), the result
//! text, and card names and text.

use duel_core::*;
use duel_core::engine::opponent;

use crate::scene::HUMAN;
use super::Battle;

pub(crate) const LOG_LINES: usize = 300;

/// A card's name and text for the detail panels (its kind and stats are
/// drawn with icons: `crate::widgets::card_icons::card_meta`).
pub struct CardInfo {
    pub name: String,
    pub text: String,
}

pub fn describe(c: &CardData) -> CardInfo {
    CardInfo {
        name: c.name.clone(),
        text: c.text.clone(),
    }
}

impl Battle {
    /// Cards the human has seen this duel: on the field face-up, in either
    /// Graveyard or banished, in their own hand and Deck list.
    pub(crate) fn seen_cards(&self) -> Vec<CardId> {
        let d = &self.duel;
        let mut seen = Vec::new();
        for (p, pl) in d.players.iter().enumerate() {
            seen.extend(pl.graveyard.iter().chain(&pl.banished).copied());
            seen.extend(pl.monsters.iter().chain(&pl.spell_traps).flatten().filter(|f| f.position.is_face_up()).map(|f| f.card));
            if p == HUMAN || d.hand_revealed(p) {
                seen.extend(pl.hand.iter().copied());
            }
        }
        seen
    }

    pub(crate) fn card_name(&self, id: CardId) -> String {
        self.duel
            .card(id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| format!("#{id}"))
    }

    pub fn result_text(&self) -> Option<String> {
        Some(match self.duel.result? {
            DuelResult::Draw => "Draw".into(),
            DuelResult::Win { winner, reason } => {
                let why = match reason {
                    WinReason::LifePoints => "LP reached 0",
                    WinReason::DeckOut => "deck out",
                    WinReason::TurnLimit => "turn limit",
                    WinReason::Exodia => "Exodia the Forbidden One",
                    WinReason::FinalCountdown => "Final Countdown",
                    WinReason::DestinyBoard => "Destiny Board",
                    WinReason::CardEffect => "card effect",
                    WinReason::Surrender if winner == HUMAN => "opponent surrendered",
                    WinReason::Surrender => "surrendered",
                };
                let who = if winner == HUMAN { "You win!" } else { "You lose" };
                format!("{who} ({why})")
            }
        })
    }

    pub(crate) fn record(&mut self, events: &[Event]) {
        self.stats.tally(events, HUMAN, self.duel.db());
        self.stats.observe(&self.duel, HUMAN);
        let names = [0, 1].map(|p| self.name(p));
        for e in events {
            let n = |p: &PlayerId| names[*p].clone();
            let line = match e {
                Event::DuelStart { first_player } => format!("Duel start — {} go first", n(first_player)),
                Event::TurnStart { turn, player } => format!("── Turn {turn}: {} ──", n(player)),
                Event::PhaseChanged { phase, .. } => format!("{} Phase", phase.label()),
                Event::Draw { .. } if self.duel.turn == 0 => continue,
                Event::Draw { player, .. } => format!("{} drew a card", n(player)),
                Event::Summon { player, card, set: true, .. } => {
                    if *player == HUMAN {
                        format!("You set {}", self.card_name(*card))
                    } else {
                        "Opponent set a monster".into()
                    }
                }
                Event::Summon { player, card, .. } => {
                    format!("{} summoned {}", n(player), self.card_name(*card))
                }
                Event::FlipSummon { player, card, .. } => {
                    format!("{} flip summoned {}", n(player), self.card_name(*card))
                }
                Event::PositionChanged { player, zone, position } => {
                    let c = self
                        .duel
                        .card_at(CardRef::monster(*player, *zone))
                        .map(|id| self.card_name(id))
                        .unwrap_or_default();
                    let pos = if position.is_attack() { "Attack" } else { "Defense" };
                    format!("{} changed {c} to {pos} Position", n(player))
                }
                Event::SetSpellTrap { player, .. } => format!("{} set a card", n(player)),
                Event::Activate { player, card, .. } => {
                    format!("{} activated {}", n(player), self.card_name(*card))
                }
                Event::Equip { card, to, .. } => {
                    let target = self.duel.card_at(*to).map(|id| self.card_name(id)).unwrap_or_default();
                    format!("{} equipped to {target}", self.card_name(*card))
                }
                Event::Tribute { player, card } => format!("{} tributed {}", n(player), self.card_name(*card)),
                Event::Attack { player, attacker, target } => {
                    let a = self
                        .duel
                        .card_at(CardRef::monster(*player, *attacker))
                        .map(|id| self.card_name(id))
                        .unwrap_or_default();
                    match target {
                        AttackTarget::Direct => format!("{a} attacks directly"),
                        AttackTarget::Monster(z) => {
                            let t = self
                                .duel
                                .card_at(CardRef::monster(opponent(*player), *z))
                                .and_then(|id| {
                                    let face_up = self
                                        .duel
                                        .field_card(CardRef::monster(opponent(*player), *z))
                                        .is_some_and(|m| m.position.is_face_up());
                                    face_up.then(|| self.card_name(id))
                                })
                                .unwrap_or_else(|| "a set monster".into());
                            format!("{a} attacks {t}")
                        }
                    }
                }
                Event::Flip { card, .. } => format!("{} was flipped face-up", self.card_name(*card)),
                Event::Destroyed { card, .. } => format!("{} was destroyed", self.card_name(*card)),
                Event::SentToGrave { card, .. } => format!("{} went to the GY", self.card_name(*card)),
                Event::Discard { player, card } => format!("{} discarded {}", n(player), self.card_name(*card)),
                Event::LpChanged { player, delta, lp, .. } => format!("{} LP {delta:+} → {lp}", n(player)),
                Event::SpecialSummon { player, card, .. } => {
                    format!("{} Special Summoned {}", n(player), self.card_name(*card))
                }
                Event::ReturnedToHand { card, .. } => format!("{} returned to the hand", self.card_name(*card)),
                Event::Banished { card, .. } => format!("{} was banished", self.card_name(*card)),
                Event::FieldActivated { .. } => continue,
                Event::Placed { player, card } => format!("{} placed {} face-up", n(player), self.card_name(*card)),
                Event::FusionSummon { player, card, .. } => {
                    format!("{} Fusion Summoned {}", n(player), self.card_name(*card))
                }
                Event::RitualSummon { player, card, .. } => {
                    format!("{} Ritual Summoned {}", n(player), self.card_name(*card))
                }
                Event::HandRevealed { player, cards } => {
                    let list: Vec<String> = cards.iter().map(|&c| self.card_name(c)).collect();
                    let list = if list.is_empty() { "nothing".to_string() } else { list.join(", ") };
                    format!("{}'s hand was revealed: {list}", n(player))
                }
                Event::ReturnedToExtra { card, .. } => format!("{} returned to the Extra Deck", self.card_name(*card)),
                Event::Revealed { card, .. } => format!("{} was revealed", self.card_name(*card)),
                Event::ChainResolving { links } if *links > 1 => format!("Chain of {links} resolves"),
                Event::ChainResolving { .. } => continue,
                Event::DuelEnd { .. } => self.result_text().unwrap_or_default(),
                Event::CoinToss { results, .. } => format!("Coin result: {}", crate::fx::coin_faces(results, ", ")),
                Event::CoinCalled { player, heads } => format!("{} called {}", n(player), crate::fx::coin_face(*heads)),
                Event::Declared { player, label, .. } => format!("{} declared {}", n(player), crate::fx::declared_label(*player, label)),
                Event::TurnSkipped { player } => format!("{}'s turn is skipped", n(player)),
                Event::ControlChanged { player, card, .. } => {
                    format!("{} took control of {}", n(player), self.card_name(*card))
                }
                Event::Negated { card, .. } => format!("{} was negated", self.card_name(*card)),
                Event::AddedToHand { player, card } => {
                    if *player == HUMAN {
                        format!("You added {} to your hand", self.card_name(*card))
                    } else {
                        format!("{} added {} to their hand", n(player), self.card_name(*card))
                    }
                }
                Event::ReturnedToDeck { player, card, bottom } => {
                    let shown = if *player == HUMAN { self.card_name(*card) } else { "a card".into() };
                    format!("{} put {shown} {} their Deck", n(player), if *bottom { "under" } else { "on top of" })
                }
                Event::DeckShuffled { player } => format!("{} shuffled their Deck", n(player)),
                Event::BattlePhaseEnded { .. } => "The Battle Phase ended".into(),
                Event::DiceRolled { player, result } => format!("{} rolled a {result}", n(player)),
                Event::AttackNegated { .. } => "The attack was negated".into(),
                Event::AttackChanged { player, attacker, target } => {
                    let name = self.duel.card_at(CardRef::monster(*player, *attacker)).map(|c| self.card_name(c));
                    let name = name.unwrap_or_else(|| "A monster".into());
                    match target {
                        AttackTarget::Direct => format!("{name} now attacks directly"),
                        AttackTarget::Monster(z) => {
                            let t = self.duel.card_at(CardRef::monster(opponent(*player), *z)).map(|c| self.card_name(c));
                            format!("{name} now attacks {}", t.unwrap_or_else(|| "a monster".into()))
                        }
                    }
                }
            };
            self.log.push(line);
        }
        if self.log.len() > LOG_LINES {
            let extra = self.log.len() - LOG_LINES;
            self.log.drain(..extra);
        }
    }

    pub fn card_info(&self, id: CardId) -> Option<CardInfo> {
        self.duel.card(id).map(describe)
    }
}
