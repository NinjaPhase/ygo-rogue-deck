//! The controls ribbon's buttons for what's on screen.

use duel_core::rogue::Stage;
use duel_core::save::{SLOTS, SlotInfo};

use crate::battle::SelKind;
use crate::gamepad::PadButton;
use crate::screens::settings::PausePane;
use crate::screens::slots::slot_key;
use crate::screens::trunk::Popup;
use crate::settings::Slider;
use crate::widgets::nav::PadNav;
use super::{AppView, Screen};

impl AppView {
    /// What the controller's buttons do now, for the ribbon.
    pub(crate) fn pad_controls(&self, nav: &PadNav) -> Vec<(PadButton, &'static str)> {
        if let Screen::Rogue(r) = &self.screen
            && let Some(f) = &r.fusion
        {
            return if f.can_close() { vec![(PadButton::A, "Continue"), (PadButton::B, "Continue")] } else { vec![] };
        }
        if matches!(self.screen, Screen::Unlock(_)) {
            return vec![(PadButton::A, "Continue")];
        }
        if let Screen::Update(job) = &self.screen {
            return if job.status().skippable() { vec![(PadButton::A, "Select"), (PadButton::B, "Skip")] } else { vec![] };
        }
        if matches!(self.screen, Screen::Versus(_)) {
            return vec![(PadButton::A, "Skip")];
        }
        let opening = match &self.screen {
            Screen::Shop(s) => s.opening.as_ref(),
            Screen::Rogue(s) => s.opening.as_ref(),
            _ => None,
        };
        if let Some(o) = opening {
            return if o.done {
                vec![(PadButton::Dpad, "Move"), (PadButton::A, "Select"), (PadButton::B, "Close")]
            } else {
                vec![(PadButton::A, "Hold: speed up"), (PadButton::X, "Open all")]
            };
        }
        let mut v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Select")];
        match &self.screen {
            Screen::Slots { confirm_delete: Some(_), .. } => v.push((PadButton::B, "Cancel")),
            &Screen::Slots { mode, .. } => {
                let slots = self.store.list(mode);
                let deletable =
                    (0..SLOTS).any(|s| nav.focused == Some(slot_key(s)) && !matches!(slots[s], SlotInfo::Empty));
                v[1] = (PadButton::A, "Open");
                if deletable {
                    v.push((PadButton::X, "Delete"));
                }
                v.push((PadButton::B, "Back"));
            }
            Screen::Shop(s) if s.pack_view.is_some() => v = vec![(PadButton::Y, "Sort (hold: list)"), (PadButton::B, "Close")],
            Screen::Shop(s) => {
                if s.hovered.is_some() {
                    v.push((PadButton::X, "Check"));
                }
                v.push((PadButton::B, "Back"));
            }
            Screen::NewSave { .. } | Screen::StorySelect(_) => v.push((PadButton::B, "Back")),
            Screen::StorySpoils(_) => {
                v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Spin"), (PadButton::X, "Reroll"), (PadButton::Y, "Spin all"), (PadButton::Start, "Continue")];
            }
            Screen::Collection(s) => v = crate::screens::collection::controls(self, s),
            Screen::Settings(_) => {
                let focused = nav.focused.as_ref().map(|k| k.to_string());
                if focused.as_deref().and_then(Slider::from_key).is_some() {
                    v.push((PadButton::Dpad, "Change"));
                }
                v.push((PadButton::B, "Back"));
            }
            Screen::Rogue(_) if crate::screens::spirit::controls(self, nav).is_some() => v = crate::screens::spirit::controls(self, nav).unwrap_or_default(),
            // A sigil's choice: pick (Relic Picker: reroll; Card Picker: type to search).
            Screen::Rogue(r) if r.opening.is_none() && r.fusion.is_none() && crate::screens::rogue::choice::on_screen(self) => {
                v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Choose")];
                let kind = self.save.as_ref().and_then(|s| s.rogue.as_ref()?.pending_choice()).map(|p| p.kind);
                if kind == Some(duel_core::rogue::ChoiceKind::Sigil) {
                    v.push((PadButton::Y, "Reroll"));
                }
            }
            // The card roulette: spin, reroll, spin all, continue.
            Screen::Rogue(_) if crate::screens::rogue::spoils::on_screen(self) => {
                v = vec![(PadButton::Dpad, "Move"), (PadButton::A, if crate::screens::rogue::spoils::on_side(nav) { "Take" } else { "Spin" }), (PadButton::X, "Reroll"), (PadButton::Y, "Spin all"), (PadButton::Start, "Continue")];
            }
            // As the mockup's cursed sigil pick, with upstream's reroll.
            Screen::Rogue(r) if r.opening.is_none() && r.fusion.is_none() && self.cursed_rerolls().is_some() => {
                v = vec![(PadButton::A, "Take relic")];
                // Dice Jar: more than one.
                if let Some(n) = self.cursed_rerolls().filter(|&n| n > 0) {
                    v.push((PadButton::Y, if n == 1 { "Reroll (1)" } else { "Reroll (2)" }));
                }
            }
            Screen::Rogue(r) if r.opening.is_none() && r.fusion.is_none() && self.set_it_up_pending() => {
                v = vec![(PadButton::A, "Choose card")];
            }
            Screen::Rogue(r) if r.checking => {
                v.truncate(1);
                v.push((PadButton::B, "Back"));
            }
            // As the mockup's shop: buy, reroll, back.
            Screen::Rogue(r) if r.in_shop && r.pack_view.is_some() => v = vec![(PadButton::Y, "Sort (hold: list)"), (PadButton::B, "Close")],
            Screen::Rogue(r) if r.in_shop => {
                v = vec![(PadButton::A, "Buy"), (PadButton::Y, "Reroll"), (PadButton::B, "Back")];
                if matches!(r.hovered, Some(crate::screens::rogue::ShopItem::Pack(_))) {
                    v.insert(1, (PadButton::X, "Check"));
                }
            }
            Screen::Rogue(r) if r.guiding && (r.path_info.is_some() || r.deck_view.is_some()) => v = vec![(PadButton::B, "Close")],
            // As the mockup's Shadow Duel: duel, reroll, sigil info, back.
            Screen::Rogue(r) if r.guiding && self.shadow_guiding() => {
                v = vec![(PadButton::A, "Duel"), (PadButton::Y, "Reroll")];
                let data = self.rogue_data().ok();
                let run = self.save.as_ref().and_then(|s| s.rogue.as_ref());
                if let (Some(data), Some(run)) = (data, run)
                    && run.paths(&data).first().is_some_and(|p| p.guidance.as_ref().is_some_and(|g| g.sigil.is_some()))
                {
                    v.push((PadButton::X, run.called().info));
                }
                v.push((PadButton::B, "Back"));
            }
            // As the mockup: challenge, reveal (a hidden duelist), sigil info, back.
            Screen::Rogue(r) if r.guiding => {
                v = vec![(PadButton::A, "Challenge")];
                let data = self.rogue_data().ok();
                let run = self.save.as_ref().and_then(|s| s.rogue.as_ref());
                if let (Some(data), Some(run)) = (data, run) {
                    let paths = run.paths(&data);
                    let i = crate::screens::rogue::path::focused_path(nav, paths.len());
                    let at = i.and_then(|i| paths.get(i));
                    if i.is_some() && run.sees_decks(&data) {
                        v.push((PadButton::Y, "Deck"));
                    } else if i.is_some_and(|i| !run.sees(&data, i)) {
                        v.push((PadButton::Y, "Reveal"));
                    }
                    if at.is_some_and(|p| p.guidance.as_ref().is_some_and(|g| g.sigil.is_some())) {
                        v.push((PadButton::X, run.called().info));
                    }
                }
                v.push((PadButton::B, "Back"));
            }
            Screen::Rogue(r) if self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|run| run.stage == Stage::ChooseCharacter) => {
                let who = self.rogue_data().ok().and_then(|d| d.characters.get(r.duelist).cloned());
                let open = who.as_ref().is_some_and(|c| c.open(&self.profile));
                v = vec![(PadButton::Dpad, "Move")];
                // A locked duelist: only Move and Back, as the design has it.
                if open {
                    if who.as_ref().is_some_and(|c| c.loadout_open(r.loadout, &self.profile)) {
                        v.push((PadButton::A, "Start run"));
                    }
                    if who.as_ref().is_some_and(|c| c.loadouts.len() > 1) {
                        v.push((PadButton::X, "Loadout"));
                    }
                    v.push((PadButton::Lb, "Level −"));
                    v.push((PadButton::Rb, "Level +"));
                }
                v.push((PadButton::B, "Back"));
            }
            Screen::Rogue(r) if r.opening.is_none() && r.fusion.is_none() => {
                if let Some(run) = self.save.as_ref().and_then(|s| s.rogue.as_ref()).filter(|run| !run.sigils.is_empty() && run.stage == Stage::Ready) {
                    v.push((PadButton::Y, run.called().info));
                }
            }
            Screen::Trunk(t) if t.zoom.is_some() => {
                v = vec![(PadButton::Dpad, "Prev / Next"), (PadButton::Select, "Back"), (PadButton::B, "Back")];
            }
            Screen::Trunk(t) if t.related.as_ref().is_some_and(|r| !r.is_closing()) => {
                let owned = t.related.as_ref().is_some_and(|r| r.owned);
                v = Vec::new();
                if owned {
                    v.push((PadButton::A, "Add to deck"));
                }
                v.push((PadButton::X, if owned { "Unowned" } else { "Owned" }));
                v.push((PadButton::Dpad, "Move"));
                v.push((PadButton::B, "Close"));
            }
            Screen::Trunk(t) => match t.popup {
                Some(p) => {
                    v = vec![
                        (PadButton::A, if matches!(p, Popup::Sort(_)) { "Sort by" } else { "Pick" }),
                        (PadButton::Dpad, "Move"),
                        (PadButton::B, "Close"),
                    ];
                }
                None if t.filter_bar => {
                    v = vec![(PadButton::A, "Open"), (PadButton::Dpad, "Move"), (PadButton::X, "Back to cards"), (PadButton::B, "Back to cards")];
                }
                None => {
                    // On a trunk card: A adds it, LB its Related cards, RB
                    // jumps to the deck. On a deck card: A puts it back,
                    // LB or RB jump back to the trunk.
                    let in_deck = nav.focused.as_ref().and_then(|k| nav.entry(k)).is_some_and(|e| matches!(e.group, Some("deck" | "extra")));
                    v = if in_deck {
                        vec![(PadButton::A, "Back to trunk"), (PadButton::Lb, "To trunk"), (PadButton::Rb, "To trunk")]
                    } else {
                        vec![(PadButton::A, "Add to deck"), (PadButton::Lb, "Related"), (PadButton::Rb, "To deck")]
                    };
                    v.extend([
                        (PadButton::X, "Filter"),
                        (PadButton::Y, if in_deck { "Sort deck (hold: list)" } else { "Sort trunk (hold: list)" }),
                        (PadButton::Select, "Details"),
                        (PadButton::B, "Back"),
                    ]);
                }
            },
            Screen::Battle(b) if b.pause.is_some() => {
                let on_slider = nav.focused.as_ref().is_some_and(|k| Slider::from_key(&k.to_string()).is_some());
                if on_slider {
                    v.push((PadButton::Dpad, "Change"));
                }
                v.push((PadButton::B, if b.pause != Some(PausePane::Menu) { "Back" } else { "Resume" }));
            }
            Screen::Battle(b) if b.log_view.is_some() => {
                let log = b.log_view.is_some_and(|l| l.tab == crate::battle::LogTab::Log);
                v = vec![(PadButton::Lb, "Prev tab"), (PadButton::Rb, "Next tab")];
                if log {
                    v.push((PadButton::Dpad, "Step / turn"));
                }
                v.push((PadButton::B, "Close"));
            }
            Screen::Battle(b) => {
                if b.result_text().is_some() && !b.fx.busy() {
                    v.push((PadButton::B, "Back"));
                } else if b.confirm_surrender {
                    v.push((PadButton::B, "Cancel"));
                } else if b.confirm_pick || b.optional_ask().is_some() {
                    v.push((PadButton::B, "No"));
                } else if b.phase_overlay {
                    v[1] = (PadButton::A, "Go to phase");
                    v.push((PadButton::B, "Close"));
                    v.push((PadButton::X, "Close"));
                } else {
                    let forced = b.selection.as_ref().is_some_and(|s| s.forced);
                    if b.materials_held() {
                        v.push((PadButton::B, "Cancel"));
                    } else if forced {
                        // A on a card already picked in the hand takes it back.
                        if let Some(sel) = b.selection.as_ref()
                            && matches!(sel.kind, SelKind::HandPick { .. } | SelKind::FieldPick { .. })
                            && b.hover.is_some_and(|r| sel.picked.contains(&r))
                        {
                            v[1] = (PadButton::A, "Deselect");
                        }
                        v.push((PadButton::B, "Undo pick"));
                    } else if b.menu.is_some() || b.selection.is_some() {
                        if !b.list_sides().is_empty() {
                            v.push((PadButton::Lb, "Other side"));
                        }
                        v.push((PadButton::B, "Cancel"));
                    } else if let Some(g) = b.pick_grid() {
                        // The pick grid: no cancel (the effect is resolving).
                        v[1] = (PadButton::A, "Choose");
                        if g.tabs() {
                            v.push((PadButton::Lb, "Prev place"));
                            v.push((PadButton::Rb, "Next place"));
                        }
                    } else if b.viewer.is_some() {
                        v.push((PadButton::B, "Close"));
                    } else {
                        // Not while no phase can be chosen in the human's
                        // turn (Berserker's Pact: an attack must be made).
                        if !(b.human_to_act() && !b.phase_choices().iter().any(|r| r.enabled)) {
                            v.push((PadButton::X, "Phases"));
                        }
                        if b.usable_sigils().is_some() {
                            v.push((PadButton::Rb, b.called().using));
                        }
                        v.push((PadButton::A, "Hold: full chain"));
                        if b.window_prompt().is_some_and(|w| w.no_index().is_some()) {
                            v.push((PadButton::B, "No"));
                        } else {
                            v.push((PadButton::B, "Hold: no chain"));
                        }
                    }
                    v.push((PadButton::Y, "Duel info"));
                    // The sigil drawer, while the card shown has sigils.
                    if b.sigil_panel && !self.detail_sigils(b).is_empty() {
                        v.push((PadButton::Select, "Close"));
                    } else if !self.detail_sigils(b).is_empty() {
                        v.push((PadButton::Select, b.called().titles));
                    }
                    v.push((PadButton::Start, "Menu"));
                }
            }
            Screen::Update(_) | Screen::Title { .. } | Screen::Hub { .. } | Screen::Rogue(_) | Screen::Versus(_) | Screen::Unlock(_) => {}
        }
        // A sigil's info with fusions: RB steps through their recipes.
        if let Some(id) = crate::screens::rogue::actions::info_sigil(self)
            && self.rogue_data().is_ok_and(|d| !d.fusions_of(&id).is_empty())
        {
            let at = v.iter().position(|(b, _)| *b == PadButton::B).unwrap_or(v.len());
            v.insert(at, (PadButton::Rb, "Fusions"));
        }
        v
    }
}
