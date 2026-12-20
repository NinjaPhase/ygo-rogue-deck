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

impl Battle {
    /// The commands the human can give for the card/zone `r`.
    pub(crate) fn commands_for(&self, r: CardRef) -> Vec<MenuItem> {
        let legal = self.duel.legal_actions();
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

        // Summon / Set monster (possibly with tributes); Summon in face-up
        // Defense Position with the Anime Rule #1 sigil.
        for (label, kind) in [("Summon", 0), ("Set", 1), ("Summon in DEF", 2)] {
            let group: Vec<Action> = mine
                .iter()
                .filter(|a| match a {
                    Action::NormalSummon { .. } => kind == 0,
                    Action::SetMonster { .. } => kind == 1,
                    Action::SummonDefense { .. } => kind == 2,
                    _ => false,
                })
                .cloned()
                .collect();
            let Some(first) = group.first() else { continue };
            let n = match first {
                Action::NormalSummon { tributes, .. }
                | Action::SetMonster { tributes, .. }
                | Action::SummonDefense { tributes, .. } => tributes.len(),
                _ => 0,
            };
            // Illusionary Tribute: Spells/Traps may be among them.
            let spell_traps = group.iter().any(|a| match a {
                Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } => {
                    tributes.iter().any(|&z| z >= duel_core::action::SPELL_TRAP_TRIBUTE)
                }
                _ => false,
            });
            let what = if spell_traps { "card(s)" } else { "monster(s)" };
            let then = if n == 0 {
                Then::Apply(first.clone())
            } else {
                Then::Select(Selection::new(
                    format!("Choose {n} {what} to tribute for {}", name(r)),
                    SelKind::Tributes(n),
                    group,
                ))
            };
            items.push(MenuItem {
                label: label.into(),
                then,
            });
        }

        // Mausoleum of the Emperor: without Tributing, paying LP.
        for a in &mine {
            if let Action::LpSummon { hand_idx, set } = a {
                let lp = self.duel.lp_summon_cost(HUMAN, *hand_idx).unwrap_or(0);
                items.push(MenuItem {
                    label: format!("{} (pay {lp} LP)", if *set { "Set" } else { "Summon" }),
                    then: Then::Apply(a.clone()),
                });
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
        if let Some(then) = activation(r, acts, self.always_select(r)) {
            items.insert(0, MenuItem {
                label: "Activate".into(),
                then,
            });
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
        let legal = self.duel.legal_actions();
        let d = &self.duel;
        let a = match (d.phase, target) {
            (Phase::Draw, Phase::Standby) => Action::NextPhase,
            (Phase::Standby, Phase::Main1) => Action::NextPhase,
            (Phase::Main1, Phase::Battle) if d.turn > 1 => Action::NextPhase,
            (Phase::Battle, Phase::Main2) => Action::NextPhase,
            (Phase::Main1, Phase::End) if d.turn == 1 => Action::NextPhase,
            (Phase::Main2, Phase::End) => Action::NextPhase,
            // Weather Report: a second Battle Phase.
            (Phase::Main2, Phase::Battle) => Action::BattleAgain,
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
        self.duel.legal_actions().contains(&Action::EndTurn).then_some(Action::EndTurn)
    }

    /// The action `choice` stands for, if legal now.
    pub fn phase_choice_action(&self, choice: PhaseChoice) -> Option<Action> {
        match choice {
            PhaseChoice::Phase(p) => self.phase_action(p),
            PhaseChoice::EndTurn => self.end_turn_action(),
        }
    }

    /// Your Extra Deck's menu: Activate (when one of its cards can be,
    /// now: pick which, then what it asks for, such as XY-Dragon Cannon's
    /// materials), then Check (list its cards).
    pub(crate) fn extra_menu(&self) -> Vec<MenuItem> {
        let pile = CardRef::new(HUMAN, Location::Extra, 0);
        let mut items = Vec::new();
        if self.human_to_act() && self.duel.prompt().kind == PromptKind::Idle {
            let acts: Vec<Action> = self
                .duel
                .legal_actions()
                .into_iter()
                .filter(|a| matches!(a, Action::Activate { source, .. } if source.player == HUMAN && source.loc == Location::Extra))
                .collect();
            if !acts.is_empty() {
                items.push(MenuItem {
                    label: "Activate".into(),
                    then: Then::Select(Selection::new("Choose a card to activate".into(), SelKind::Activation, acts)),
                });
            }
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
        if m.at.player == HUMAN && m.at.loc == Location::Extra {
            let items = self.extra_menu();
            if items.len() != m.items.len() {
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
