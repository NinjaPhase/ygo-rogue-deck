//! What a card can do: the command menu's items, and the phase buttons'
//! actions.

use duel_core::*;

use crate::scene::HUMAN;
use crate::scene::hud::PHASES;
use super::{Battle, SelKind, Selection, action_subject, activation};

#[derive(Debug, Clone)]
pub enum Then {
    Apply(Action),
    Select(Selection),
    /// Ask whether to give up the duel.
    Surrender,
    /// List the cards of a pile (your Extra Deck).
    Check(CardRef),
    /// Seeds only: search every card for one to add to this player's hand.
    SeedAdd(PlayerId),
    /// Seeds only: show (or hide again) this player's hand.
    ToggleHand(PlayerId),
}

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub label: String,
    pub then: Then,
}

/// What the phase overlay can go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseChoice {
    Phase(Phase),
    EndTurn,
}

/// One row of the phase overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseRow {
    pub choice: PhaseChoice,
    /// Legal now (else the row is greyed).
    pub enabled: bool,
    /// The duel is in this phase.
    pub current: bool,
}

/// A card's commands, open (the duel screen shows them next to the card).
#[derive(Debug, Clone)]
pub struct Menu {
    /// The card or zone the menu was opened for.
    pub at: CardRef,
    pub items: Vec<MenuItem>,
}

/// Sigils that Summon from the Extra Deck, or reveal a card in it: its menu
/// has a "Relic" button for them ([`Battle::called`]).
const EXTRA_DECK_SIGILS: &[&str] = &["fusion_time", "soul_fusion", "oblivion_fusion_destruction", "dragon_blood_fusion", "tainted_goddess_blessing"];

/// Sigils with a button where they belong that the Sigils list (RB) leaves
/// out.
const MOVED: &[&str] = &["fusion_time"];

impl Battle {
    /// The commands the human can give for the card/zone `r`.
    pub(crate) fn commands_for(&self, r: CardRef) -> Vec<MenuItem> {
        let legal = self.legal();
        let mine: Vec<Action> = legal
            .into_iter()
            .filter(|a| action_subject(a) == Some(r))
            .collect();
        let mut items = Vec::new();
        let name = |r: CardRef| {
            self.duel
                .card_at(r)
                .and_then(|id| self.duel.card(id))
                .map(|c| c.name.clone())
                .unwrap_or_default()
        };

        // Summon / Set monster (possibly with tributes).
        for (label, kind) in [("Summon", 0), ("Set", 1)] {
            let group: Vec<Action> = mine
                .iter()
                .filter(|a| match a {
                    Action::NormalSummon { .. } => kind == 0,
                    Action::SetMonster { .. } => kind == 1,
                    _ => false,
                })
                .cloned()
                .collect();
            let tributes = |a: &Action| match a {
                Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } => tributes.len(),
                _ => 0,
            };
            // One command per number of Tributes (Gilford the Lightning
            // with 2 or 3, a LIGHT monster with Kaiser Sea Horse or two
            // others).
            // Those that remove Spell Counters from the Duel Spirit in place
            // of Tributes apart.
            let ways_of = |a: &Action| (tributes(a), self.duel.counters_for_tributes(HUMAN, a));
            let mut counts: Vec<(usize, u32)> = group.iter().map(ways_of).collect();
            counts.sort_unstable();
            counts.dedup();
            for &(n, counters) in &counts {
                let ways: Vec<Action> = group.iter().filter(|a| ways_of(a) == (n, counters)).cloned().collect();
                let then = if n == 0 {
                    Then::Apply(ways[0].clone())
                } else {
                    Then::Select(Selection::new(
                        format!("Choose {n} monster(s) to tribute for {}", name(r)),
                        SelKind::Tributes(n),
                        ways,
                    ))
                };
                let label = match n {
                    0 if counters > 0 => format!("{label} (remove {counters} Spell Counters)"),
                    1 if counters > 0 => format!("{label} (1 Tribute, remove {counters} Spell Counters)"),
                    _ if counters > 0 => format!("{label} ({n} Tributes, remove {counters} Spell Counters)"),
                    _ if counts.len() == 1 => label.into(),
                    0 => format!("{label} (no Tribute)"),
                    1 => format!("{label} (1 Tribute)"),
                    n => format!("{label} ({n} Tributes)"),
                };
                items.push(MenuItem { label, then });
            }
        }

        for a in &mine {
            match a {
                Action::SetSpellTrap { .. } => items.push(MenuItem {
                    label: "Set".into(),
                    then: Then::Apply(a.clone()),
                }),
                Action::FlipSummon { .. } => items.push(MenuItem {
                    label: "Flip Summon".into(),
                    then: Then::Apply(a.clone()),
                }),
                Action::ChangePosition { zone } => {
                    let in_atk = self
                        .duel
                        .field_card(CardRef::monster(HUMAN, *zone))
                        .is_some_and(|m| m.position.is_attack());
                    items.push(MenuItem {
                        label: if in_atk { "To Defense" } else { "To Attack" }.into(),
                        then: Then::Apply(a.clone()),
                    });
                }
                _ => {}
            }
        }

        // Activate (with or without targets).
        let acts: Vec<Action> = mine
            .iter()
            .filter(|a| matches!(a, Action::Activate { .. }))
            .cloned()
            .collect();
        // A summon procedure (Larvae Moth) is a summon, not an activation.
        let procedure = self.duel.is_summon_procedure(r);
        if let Some(then) = activation(r, acts, self.always_select(r), self.duel.window_card()) {
            items.insert(0, MenuItem {
                label: if procedure { "Special Summon" } else { "Activate" }.into(),
                then,
            });
        }

        // Dragonriders, from the hand: which Dragon it rides, first in the
        // menu, before Set.
        if let Some(sel) = self.ride_selection(r) {
            items.insert(0, MenuItem { label: "Ride a Dragon".into(), then: Then::Select(sel) });
        }

        // A summon procedure from the Deck (Metalzoa): on the monster it
        // Tributes.
        if r.loc == Location::Monster {
            let mut named: Vec<duel_core::card::CardId> = Vec::new();
            for a in self.legal() {
                let Action::Activate { source, targets } = &a else { continue };
                if source.player != HUMAN || source.loc != Location::Deck || targets.first() != Some(&r) {
                    continue;
                }
                let Some(id) = self.duel.card_at(*source).filter(|id| !named.contains(id)) else { continue };
                named.push(id);
                items.insert(0, MenuItem {
                    label: format!("Special Summon {}", name(*source)),
                    then: Then::Apply(a.clone()),
                });
            }
        }

        // Attack.
        let attacks: Vec<Action> = mine
            .iter()
            .filter(|a| matches!(a, Action::Attack { .. }))
            .cloned()
            .collect();
        // Direct (no monsters to attack, or a monster that can attack
        // directly) and/or a monster to pick.
        let (direct, at_monsters): (Vec<Action>, Vec<Action>) =
            attacks.into_iter().partition(|a| matches!(a, Action::Attack { target: AttackTarget::Direct, .. }));
        if let Some(first) = direct.first() {
            items.push(MenuItem {
                label: "Direct Attack".into(),
                then: Then::Apply(first.clone()),
            });
        }
        if !at_monsters.is_empty() {
            items.push(MenuItem {
                label: "Attack".into(),
                then: Then::Select(Selection {
                    attacker: Some(r),
                    ..Selection::new(format!("Choose a monster for {} to attack", name(r)), SelKind::AttackTarget, at_monsters)
                }),
            });
        }
        items
    }

    /// The action for a phase button, if legal now.
    pub fn phase_action(&self, target: Phase) -> Option<Action> {
        if !self.human_to_act() || self.duel.prompt().kind != PromptKind::Idle {
            return None;
        }
        let legal = self.legal();
        let d = &self.duel;
        let a = match (d.phase, target) {
            (Phase::Draw, Phase::Standby) => Action::NextPhase,
            (Phase::Standby, Phase::Main1) => Action::NextPhase,
            (Phase::Main1, Phase::Battle) if d.turn > 1 => Action::NextPhase,
            (Phase::Battle, Phase::Main2) => Action::NextPhase,
            (Phase::Main1, Phase::End) if d.turn == 1 => Action::NextPhase,
            (Phase::Main2, Phase::End) => Action::NextPhase,
            (Phase::Main1 | Phase::Battle, Phase::End) => Action::ToEndPhase,
            _ => return None,
        };
        legal.contains(&a).then_some(a)
    }

    /// Ending the turn, if the human may do it now (End Phase).
    pub fn end_turn_action(&self) -> Option<Action> {
        if !self.human_to_act() || self.duel.prompt().kind != PromptKind::Idle {
            return None;
        }
        self.legal().contains(&Action::EndTurn).then_some(Action::EndTurn)
    }

    /// The action `choice` stands for, if legal now.
    pub fn phase_choice_action(&self, choice: PhaseChoice) -> Option<Action> {
        match choice {
            PhaseChoice::Phase(p) => self.phase_action(p),
            PhaseChoice::EndTurn => self.end_turn_action(),
        }
    }

    /// The human's sigils' effects they can activate now, as they act
    /// freely.
    fn sigil_acts(&self) -> Vec<Action> {
        if !self.human_to_act() || self.duel.prompt().kind != PromptKind::Idle {
            return Vec::new();
        }
        self.legal()
            .into_iter()
            .filter(|a| matches!(a, Action::Activate { source, .. } if source.player == HUMAN && source.loc == Location::Sigil))
            .collect()
    }

    /// The human's Dragonriders, to use now.
    fn dragonriders(&self) -> Option<Action> {
        self.sigil_acts().into_iter().find(|a| self.sigil_in(a, &["dragonriders"]))
    }

    /// The Dragons the monster at `r` in the hand can ride now, to pick one:
    /// nothing is used until then, so it can be cancelled.
    fn ride_selection(&self, r: CardRef) -> Option<Selection> {
        if r.player != HUMAN || r.loc != Location::Hand {
            return None;
        }
        self.dragonriders()?;
        let mounts: Vec<Action> = self.duel.mounts_for(HUMAN, r).into_iter().map(|card| Action::Pick { card }).collect();
        let name = self.duel.card_at(r).and_then(|id| self.duel.card(id)).map(|c| c.name.clone()).unwrap_or_default();
        (!mounts.is_empty()).then(|| Selection::new(format!("Choose the Dragon monster to equip with \"{name}\""), SelKind::Ride(r), mounts))
    }

    /// Use Dragonriders for `rider` to ride `dragon`: what it asks is
    /// answered with them ([`Battle::riding_pick`]).
    pub(super) fn ride(&mut self, rider: CardRef, dragon: CardRef) {
        let (Some(a), Some(to), Some(who)) = (self.dragonriders(), self.duel.tracked(dragon), self.duel.tracked(rider)) else { return };
        self.riding = vec![to, who];
        self.apply(a);
    }

    /// The card Dragonriders asks for now, already picked in the rider's
    /// menu. If it can't be picked any more, the player is asked.
    pub(super) fn riding_pick(&mut self) -> Option<CardRef> {
        if self.riding.is_empty() {
            return None;
        }
        let prompt = self.duel.prompt();
        match prompt.kind {
            PromptKind::Pick { .. } if prompt.player == HUMAN => {
                let next = self.riding.remove(0);
                let found = self.duel.pick_options().into_iter().find(|&r| self.duel.tracked(r) == Some(next));
                if found.is_none() {
                    self.riding.clear();
                }
                found
            }
            // It never got that far.
            PromptKind::Idle => {
                self.riding.clear();
                None
            }
            _ => None,
        }
    }

    /// Whether `a` is an effect of one of the sigils `ids`.
    fn sigil_in(&self, a: &Action, ids: &[&str]) -> bool {
        matches!(a, Action::Activate { source, .. } if self.duel.card_at(*source).and_then(|c| self.duel.sigil_id(c)).is_some_and(|id| ids.contains(&id)))
    }

    /// The human's sigils with an effect to activate now, but for those
    /// used from elsewhere ([`MOVED`]): which of them is picked in a list,
    /// then what it asks for.
    pub fn usable_sigils(&self) -> Option<Then> {
        if self.selection.is_some() || self.menu.is_some() || self.viewer.is_some() {
            return None;
        }
        let acts: Vec<Action> = self.sigil_acts().into_iter().filter(|a| !self.sigil_in(a, MOVED)).collect();
        (!acts.is_empty()).then(|| Then::Select(Selection::new(format!("Choose a {} to use", self.called().one), SelKind::Activation, acts)))
    }

    /// Open the list of them (the Sigils button, RB). Whether there was
    /// one.
    pub fn open_sigils(&mut self) -> bool {
        let open = !self.phase_overlay && !self.confirm_surrender && self.pause.is_none() && self.log_view.is_none() && self.window_prompt().is_none();
        let Some(then) = self.usable_sigils().filter(|_| open) else { return false };
        self.run(then);
        true
    }

    /// The menu of your Extra Deck, GY or banished cards: Activate (when
    /// one of its cards can be, now: pick which, then what it asks for, such
    /// as XY-Dragon Cannon's materials or Last Will's summon), Sigil (the
    /// Extra Deck's, when one of [`EXTRA_DECK_SIGILS`] can be used: at once
    /// when it is the only one), then Check (list its cards).
    pub(crate) fn pile_menu(&self, loc: Location) -> Vec<MenuItem> {
        let pile = CardRef::new(HUMAN, loc, 0);
        let mut items = Vec::new();
        if self.human_to_act() && self.duel.prompt().kind == PromptKind::Idle {
            let acts: Vec<Action> = self
                .legal()
                .into_iter()
                .filter(|a| matches!(a, Action::Activate { source, .. } if source.player == HUMAN && source.loc == loc))
                .collect();
            if !acts.is_empty() {
                items.push(MenuItem {
                    label: "Activate".into(),
                    then: Then::Select(Selection::new("Choose a card to activate".into(), SelKind::Activation, acts)),
                });
            }
        }
        // Skull Servant: Normal Summon one as if it were in the hand.
        if loc == Location::Grave && self.human_to_act() && self.duel.prompt().kind == PromptKind::Idle {
            let acts: Vec<Action> = self.legal().into_iter().filter(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx >= duel_core::action::GRAVE_HAND)).collect();
            if !acts.is_empty() {
                items.push(MenuItem {
                    label: "Summon".into(),
                    then: Then::Select(Selection::new("Choose a monster to Normal Summon".into(), SelKind::Activation, acts)),
                });
            }
        }
        if loc == Location::Extra {
            let acts: Vec<Action> = self.sigil_acts().into_iter().filter(|a| self.sigil_in(a, EXTRA_DECK_SIGILS)).collect();
            let mut sources = acts.iter().filter_map(super::action_subject);
            let only = sources.next().filter(|r| sources.all(|s| s == *r));
            let then = match only {
                Some(r) => super::activation(r, acts, self.always_select(r), None),
                None => (!acts.is_empty()).then(|| Then::Select(Selection::new(format!("Choose a {} to use", self.called().one), SelKind::Activation, acts))),
            };
            items.extend(then.map(|then| MenuItem { label: self.called().title.into(), then }));
        }
        items.push(MenuItem { label: "Check".into(), then: Then::Check(pile) });
        items
    }

    /// Close the card menu when its card is gone or has no commands now
    /// (the Surrender menu on the deck stays; the Extra Deck's follows what
    /// can be activated).
    pub fn drop_stale_menu(&mut self) {
        let Some(m) = &self.menu else { return };
        let deck = CardRef::new(HUMAN, Location::Deck, 0);
        if m.at.player == HUMAN && matches!(m.at.loc, Location::Extra | Location::Grave | Location::Banished) {
            // The ways to Summon the one picked in the GY stay.
            let ways = |i: &&MenuItem| i.label.starts_with("Summon");
            if m.items.len() > 1 && m.items.iter().all(|i| ways(&i)) && self.commands_for(m.at).iter().filter(ways).map(|i| &i.label).eq(m.items.iter().map(|i| &i.label)) {
                return;
            }
            let items = self.pile_menu(m.at.loc);
            if !items.iter().map(|i| &i.label).eq(m.items.iter().map(|i| &i.label)) {
                self.menu = Some(Menu { at: m.at, items });
                self.version += 1;
            }
            return;
        }
        if m.at != deck && self.commands_for(m.at).is_empty() {
            self.menu = None;
            self.version += 1;
        }
    }

    /// The phase overlay's rows: every phase in order, then End Turn, each
    /// with whether it can be chosen now (the others show greyed).
    pub fn phase_choices(&self) -> Vec<PhaseRow> {
        let phases = PHASES.iter().map(|(p, _)| PhaseChoice::Phase(*p));
        phases
            .chain([PhaseChoice::EndTurn])
            .map(|choice| PhaseRow {
                choice,
                enabled: self.phase_choice_action(choice).is_some(),
                current: choice == PhaseChoice::Phase(self.duel.phase),
            })
            .collect()
    }

    /// The row the overlay opens on: the first choice after the current
    /// phase (so opening it and pressing A moves on), else the first one
    /// there is.
    pub fn default_phase(&self) -> Option<PhaseChoice> {
        let rows = self.phase_choices();
        let now = rows.iter().position(|r| r.current).unwrap_or(0);
        rows.iter()
            .enumerate()
            .find(|(i, r)| r.enabled && *i > now)
            .map(|(_, r)| r)
            .or_else(|| rows.iter().find(|r| r.enabled))
            .map(|r| r.choice)
    }

    /// Whether the phase overlay may be open: it is the human's turn to
    /// act with nothing else being asked, and a phase or End Turn can be
    /// chosen. It closes by itself once this stops being true.
    pub fn can_open_phase_overlay(&self) -> bool {
        self.human_to_act()
            && self.duel.prompt().kind == PromptKind::Idle
            && self.result_text().is_none()
            && self.menu.is_none()
            && self.selection.is_none()
            && !self.confirm_surrender
            && self.window_prompt().is_none()
            && self.card_list().is_none()
            && self.viewer.is_none()
            && self.pause.is_none()
            && self.phase_choices().iter().any(|r| r.enabled)
    }
}
