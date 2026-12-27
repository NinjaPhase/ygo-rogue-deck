//! Controller, keyboard and mouse input, and where the controller's
//! highlight goes.

use std::time::Duration;

use duel_core::rogue::Stage;
use duel_core::save::{Mode, SLOTS, SlotInfo};
use gpui_kit::*;
use crate::scale::px;

use crate::battle::{ChainMode, off_field};
use crate::gamepad::{self, PadButton, PadEvent};
use crate::screens::duel::scene::card_key;
use crate::screens::settings::PausePane;
use crate::screens::slots::slot_key;
use crate::screens::trunk::{self, Popup};
use crate::screens;
use crate::sound::Sfx;
use crate::widgets::nav::{self, PadNav};
use super::{AppView, Screen};

/// How often controller input is read into the UI.
const PAD_POLL: Duration = Duration::from_millis(16);

/// Holding Y this long on the trunk (or the shop's pack window) opens the
/// list of sorts (a tap cycles).
const HOLD: Duration = Duration::from_millis(400);

impl AppView {
    /// Start reading controllers (once, when there is a window).
    pub(crate) fn start_pad(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self._pad.is_some() {
            return;
        }
        let rx = gamepad::spawn();
        self._pad = Some(cx.spawn_in(window, async move |this, cx| {
            let mut reader_gone = false;
            loop {
                cx.background_executor().timer(PAD_POLL).await;
                let mut events: Vec<PadEvent> = Vec::new();
                loop {
                    match rx.try_recv() {
                        Ok(ev) => events.push(ev),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            if !reader_gone {
                                reader_gone = true;
                                gamepad::log!("input thread has stopped; no more controller input");
                            }
                            break;
                        }
                    }
                }
                let alive = this
                    .update_in(cx, |view, window, cx| {
                        for ev in events {
                            view.on_pad(ev, window, cx);
                        }
                        view.settle_focus(window, cx);
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        }));
    }

    fn on_pad(&mut self, ev: PadEvent, window: &mut Window, cx: &mut Context<Self>) {
        let nav = cx.global_mut::<PadNav>();
        // (Scrolling arrives every poll: too many to log.)
        if !matches!(ev, PadEvent::Scroll(_)) {
            gamepad::log!("ui got {ev:?} (mode {:?}, highlight {:?})", nav.mode, nav.focused);
        }
        match ev {
            PadEvent::Connected { sony } => {
                nav.connected = true;
                nav.sony = sony;
            }
            PadEvent::Disconnected { any_left } => {
                if !any_left {
                    nav.connected = false;
                    self.leave_gamepad(cx);
                }
            }
            PadEvent::Nav(_) | PadEvent::Press(_) => {
                nav.connected = true;
                nav.keyboard = false;
                // The first input only wakes the highlight up (not the
                // pause menu's button: it opens at once).
                let duel = matches!(self.screen, Screen::Battle(_));
                if nav.use_gamepad() && !opens_at_once(ev, duel) {
                    gamepad::log!("mode -> gamepad");
                } else {
                    self.pad_input(ev, window, cx);
                }
            }
            // The right stick scrolls card text (or the win modal's
            // scorecard, the run-over screen's sigils).
            PadEvent::Scroll(v) => {
                nav.connected = true;
                self.scroll_reward(v);
            }
            // A release only finishes a press made in gamepad mode.
            PadEvent::Release(_) => {
                if nav.gamepad() {
                    self.pad_input(ev, window, cx);
                }
            }
        }
        cx.notify();
    }

    /// Trunk screen: highlight the trunk card last highlighted (from the
    /// deck, with LB or RB).
    fn pad_to_trunk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nav = cx.global::<PadNav>();
        let entries = nav.entries();
        if let Some(key) = nav::group_target(&entries, &["trunk"], &nav.group_last)
            && nav.focused.as_ref() != Some(&key)
        {
            gamepad::log!("highlight -> {key:?} (to trunk)");
            self.set_pad_focus(key, window, cx);
        }
    }

    /// A key standing in for a controller button was let go.
    pub(crate) fn on_key_up(&mut self, ev: &KeyUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let button = match ev.keystroke.key.as_str() {
            "s" => PadButton::Y,
            "z" => PadButton::A,
            "x" => PadButton::B,
            _ => return,
        };
        if cx.global::<PadNav>().gamepad() {
            self.pad_input(PadEvent::Release(button), window, cx);
        }
    }

    /// Arrow keys and Z/X/A/S/Enter act as a controller (for testing
    /// without one, or playing on the keyboard).
    pub(crate) fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let m = &k.modifiers;
        // The profiler: F3 shows it (and starts timing), F4 saves its report.
        match k.key.as_str() {
            "f3" if !ev.is_held => {
                crate::widgets::profiler::toggle();
                return cx.notify();
            }
            "f4" if !ev.is_held => {
                match crate::widgets::profiler::save() {
                    Ok(p) => self.toast(crate::widgets::toast::ToastKind::Info, format!("Profile saved: {}", p.display())),
                    Err(e) => self.toast(crate::widgets::toast::ToastKind::Warn, e),
                }
                return cx.notify();
            }
            _ => {}
        }
        if m.control || m.alt || m.platform || m.function {
            return;
        }
        let duel = matches!(self.screen, Screen::Battle(_));
        // A sigil's choice that searches by name takes typed letters, as
        // does a seeded duel's card search.
        if crate::screens::duel::seed_search::type_key(self, k.key.as_str()) || crate::screens::rogue::choice::type_key(self, k.key.as_str()) {
            return cx.notify();
        }
        let pad = match k.key.as_str() {
            "up" => PadEvent::Nav(gamepad::Dir::Up),
            "down" => PadEvent::Nav(gamepad::Dir::Down),
            "left" => PadEvent::Nav(gamepad::Dir::Left),
            "right" => PadEvent::Nav(gamepad::Dir::Right),
            // Buttons fire once per press; directions repeat while held.
            _ if ev.is_held => return,
            "z" => PadEvent::Press(PadButton::A),
            "x" => PadEvent::Press(PadButton::B),
            "a" => PadEvent::Press(PadButton::X),
            "s" => PadEvent::Press(PadButton::Y),
            "enter" if crate::screens::rogue::choice::typing(self) => PadEvent::Press(PadButton::A),
            // In a duel Escape is the pause menu (Start there) and Enter
            // the sigil drawer (Select); the key caps follow (nav's
            // `duel_keys`).
            "enter" if duel => PadEvent::Press(PadButton::Select),
            "escape" if duel => PadEvent::Press(PadButton::Start),
            "enter" => PadEvent::Press(PadButton::Start),
            "escape" => PadEvent::Press(PadButton::Select),
            "q" => PadEvent::Press(PadButton::Lb),
            "w" => PadEvent::Press(PadButton::Rb),
            "1" => PadEvent::Press(PadButton::Lt),
            "2" => PadEvent::Press(PadButton::Rt),
            _ => return,
        };
        gamepad::log!("key {:?} -> {pad:?}", k.key);
        let nav = cx.global_mut::<PadNav>();
        nav.keyboard = true;
        // Escape (the pause menu, or the trunk's details) works on the first
        // press too.
        if nav.use_gamepad() && !opens_at_once(pad, duel) {
            gamepad::log!("mode -> gamepad (keyboard)");
        } else {
            self.pad_input(pad, window, cx);
        }
        cx.notify();
    }

    /// Back to the mouse: no highlight, no hover left behind by it.
    fn leave_gamepad(&mut self, cx: &mut Context<Self>) {
        if cx.global_mut::<PadNav>().use_mouse() {
            gamepad::log!("mode -> mouse");
            self.clear_pad_hover();
            cx.notify();
        }
    }

    /// Drop what highlighting a battle card set.
    fn clear_pad_hover(&mut self) {
        // A card's command menu is open: its card stays raised.
        if let Some(b) = self.battle_mut()
            && b.menu.is_none()
        {
            b.set_hover(None);
        }
    }

    /// The mouse moved to `pos` (or was pressed): it takes over from the
    /// controller once it really moves.
    pub(crate) fn mouse_seen(&mut self, pos: Point<Pixels>, pressed: bool, cx: &mut Context<Self>) {
        let nav = cx.global_mut::<PadNav>();
        if nav.gamepad() && (pressed || nav.mouse_at(pos)) {
            self.leave_gamepad(cx);
        }
    }

    /// Keep the highlight on something reachable (after the screen or a
    /// modal changed).
    pub(crate) fn settle_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !cx.global::<PadNav>().gamepad() {
            self.pending_focus = None;
            return;
        }
        self.battle_focus();
        let nav = cx.global_mut::<PadNav>();
        let entries = nav.entries();
        if let Some(at) = nav.focused.as_ref().and_then(|f| nav::locate(&entries, f)) {
            nav.last_at = Some(at);
        }
        // A choice that just started: go to its first target.
        if let Some(want) = self.pending_focus.clone()
            && nav::reachable(&entries).iter().any(|e| e.key == want)
        {
            self.pending_focus = None;
            if nav.focused.as_ref() != Some(&want) {
                gamepad::log!("highlight -> {want:?} (first choice)");
                return self.set_pad_focus(want, window, cx);
            }
        }
        let (focused, last_at) = (nav.focused.clone(), nav.last_at);
        if let Some(key) = nav::recover(&entries, focused.as_ref(), last_at, &mut nav.returns) {
            gamepad::log!("highlight -> {key:?} (previous one not reachable; {} element(s) on screen)", entries.len());
            self.set_pad_focus(key, window, cx);
        }
    }

    /// Duel-specific moves of the highlight: after an attack, on to the
    /// next monster that can attack; the phase overlay closes once the
    /// human can no longer use it (the turn passed, a prompt came up).
    fn battle_focus(&mut self) {
        let Some(b) = self.battle_mut() else { return };
        if b.phase_overlay && !b.can_open_phase_overlay() {
            b.phase_overlay = false;
        }
        b.drop_stale_menu();
        if b.duel.is_over() {
            b.attacked_from = None;
        }
        // A target choice just started: to its first card (in the card
        // list if it isn't on the field).
        if let Some(r) = b.focus_request.take() {
            let key = if off_field(r) {
                b.card_list().and_then(|(_, cards)| cards.iter().position(|c| c.0 == r)).map(|i| ElementId::from(("pick-card", i)))
            } else {
                Some(card_key(r))
            };
            if let Some(key) = key {
                self.pending_focus = Some(key);
            }
            return;
        }
        if let Some(from) = b.attacked_from
            && b.human_to_act()
        {
            b.attacked_from = None;
            if let Some(next) = b.next_attacker(from) {
                self.pending_focus = Some(card_key(next));
            }
        }
    }

    pub(crate) fn set_pad_focus(&mut self, key: ElementId, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_pad_hover();
        let nav = cx.global_mut::<PadNav>();
        let entry = nav.entry(&key);
        // Going up into a menu or modal: remember where to come back to.
        // Coming down: forget the places above.
        let old = nav.focused.as_ref().and_then(|f| nav.entry(f)).and_then(|e| {
            let at = nav::locate(std::slice::from_ref(&e), &e.key)?;
            Some((e.key.clone(), at))
        });
        if let Some(e) = &entry {
            match old {
                Some((k, at)) if at.2 < e.layer => nav.returns.push((k, at)),
                _ => nav.returns.retain(|(_, at)| at.2 < e.layer),
            }
            if let Some(g) = e.group {
                nav.group_last.insert(g, key.clone());
            }
        }
        nav.focused = Some(key.clone());
        if let Some(e) = entry {
            if let Some((x, y, l)) = nav::locate(std::slice::from_ref(&e), &key) {
                nav.last_at = Some((x, y, l));
            }
            nav::scroll_into_view(&e);
            if let Some(f) = &e.focus {
                f(self, window, cx);
            }
        }
        cx.notify();
    }

    /// A press while the duel information screen is open.
    fn log_view_input(&mut self, ev: PadEvent, cx: &mut Context<Self>) {
        let Some(b) = self.battle_mut() else { return };
        let moved = match ev {
            PadEvent::Nav(gamepad::Dir::Up) => b.step_log(-1),
            PadEvent::Nav(gamepad::Dir::Down) => b.step_log(1),
            PadEvent::Nav(gamepad::Dir::Left) => b.step_log_turn(-1),
            PadEvent::Nav(gamepad::Dir::Right) => b.step_log_turn(1),
            PadEvent::Press(PadButton::Lb) => {
                b.cycle_log_tab(-1);
                true
            }
            PadEvent::Press(PadButton::Rb) => {
                b.cycle_log_tab(1);
                true
            }
            PadEvent::Press(PadButton::B | PadButton::Y) => {
                b.toggle_log_view();
                true
            }
            _ => false,
        };
        if moved {
            self.audio.play(Sfx::Button);
        }
        cx.notify();
    }

    pub(crate) fn pad_input(&mut self, ev: PadEvent, window: &mut Window, cx: &mut Context<Self>) {
        // On the trunk, Select (Escape) opens the highlighted card's details
        // and closes them; while they are open, left / right step through
        // the cards, X marks a Golden Card Sleeve card and A or B closes them.
        if self.trunk_mut().is_some() {
            let open = self.trunk_mut().is_some_and(|(t, _)| t.zoom.is_some());
            let related = self.trunk_mut().is_some_and(|(t, _)| t.related.is_some());
            match ev {
                // No details over the Related panel.
                PadEvent::Press(PadButton::Select) if related && !open => {}
                PadEvent::Press(PadButton::Select) if open => trunk::close_zoom(self),
                PadEvent::Press(PadButton::Select) => self.open_trunk_zoom(cx),
                _ if !open => return self.pad_input_main(ev, window, cx),
                PadEvent::Nav(gamepad::Dir::Left) => trunk::step_zoom(self, -1),
                PadEvent::Nav(gamepad::Dir::Right) => trunk::step_zoom(self, 1),
                // Golden Card Sleeve: mark the card shown.
                PadEvent::Press(PadButton::X) => {
                    if trunk::mark_zoomed_golden(self) {
                        self.audio.play(Sfx::Button);
                    }
                }
                PadEvent::Press(PadButton::A | PadButton::B) => {
                    self.audio.play(Sfx::Button);
                    trunk::close_zoom(self);
                }
                PadEvent::Release(PadButton::Y) => {
                    self._y_timer = None;
                    self.y_hold = None;
                }
                _ => {}
            }
            return cx.notify();
        }
        self.pad_input_main(ev, window, cx)
    }

    /// Select on the trunk: the details of the card highlighted (in its
    /// section: trunk, deck or extra deck), else of the card shown.
    fn open_trunk_zoom(&mut self, cx: &mut Context<Self>) {
        let nav = cx.global::<PadNav>();
        let on = nav.focused.as_ref().and_then(|k| nav.entry(k)).and_then(|e| e.group.filter(|g| matches!(*g, "trunk" | "deck" | "extra")).map(|g| (g, e.key)));
        let opened = on.is_some_and(|(g, key)| trunk::open_zoom(self, g, &key));
        if opened || trunk::open_zoom_on_selected(self) {
            self.y_hold = None;
            self._y_timer = None;
            self.audio.play(Sfx::Button);
        }
    }

    fn pad_input_main(&mut self, ev: PadEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Start (Escape) opens and closes the duel's pause menu.
        if ev == PadEvent::Press(PadButton::Start)
            && let Some(b) = self.battle_mut()
        {
            if b.result_text().is_none() {
                let pane = if b.pause.is_some() { None } else { Some(PausePane::Menu) };
                self.set_pause(pane, cx);
            }
            return;
        }
        // Select (Enter) opens and closes the sigil drawer, not while paused.
        if ev == PadEvent::Press(PadButton::Select) {
            if self.battle_mut().is_some_and(|b| b.pause.is_none() && b.result_text().is_none()) {
                self.toggle_sigil_drawer();
                self.audio.play(Sfx::Button);
            }
            return;
        }
        // Paused: only moving, A (choose) and B (back) work; the duel waits.
        if let Some(pane) = self.battle_mut().and_then(|b| b.pause) {
            match ev {
                PadEvent::Nav(dir) if self.adjust_focused(dir, cx) => return,
                PadEvent::Nav(_) => {}
                PadEvent::Press(PadButton::A) => {
                    let nav = cx.global::<PadNav>();
                    if let Some(f) = nav.focused.as_ref().and_then(|k| nav.entry(k)).and_then(|e| e.activate) {
                        f(self, window, cx);
                    }
                    return;
                }
                PadEvent::Press(PadButton::B) => {
                    if pane == PausePane::Settings {
                        self.revert_settings();
                        self.set_pause(Some(PausePane::Menu), cx);
                    } else if pane != PausePane::Menu {
                        // The seed list: back to the menu.
                        self.set_pause(Some(PausePane::Menu), cx);
                    } else {
                        self.set_pause(None, cx);
                    }
                    return;
                }
                _ => return,
            }
        }
        // The duel information screen (Y): LB / RB its tabs, up / down the
        // log's steps, left / right its turns; B or Y closes it.
        if self.battle_mut().is_some_and(|b| b.log_view.is_some()) && !matches!(ev, PadEvent::Release(_)) {
            self.log_view_input(ev, cx);
            return;
        }
        match ev {
            PadEvent::Nav(dir) if self.adjust_focused(dir, cx) => {}
            PadEvent::Nav(dir) => {
                let nav = cx.global_mut::<PadNav>();
                let entries = nav.entries();
                let reachable = nav
                    .focused
                    .as_ref()
                    .is_some_and(|f| nav::reachable(&entries).iter().any(|e| &e.key == f));
                let next = match nav.focused.clone() {
                    Some(f) if reachable => nav::step_remembering(&entries, &f, dir, &nav.group_last),
                    f => {
                        let last_at = nav.last_at;
                        nav::recover(&entries, f.as_ref(), last_at, &mut nav.returns)
                    }
                };
                match next {
                    Some(key) => {
                        gamepad::log!("highlight -> {key:?}");
                        self.set_pad_focus(key, window, cx);
                    }
                    None => gamepad::log!("nothing {dir:?} of the highlight ({} element(s) on screen)", entries.len()),
                }
            }
            // Spirit Mode's screens' own buttons.
            PadEvent::Press(b) if screens::spirit::press(self, b, cx) => {}
            PadEvent::Press(b) if screens::collection::press(self, b, cx) => {}
            // Opening packs: A held speeds the reveal up.
            PadEvent::Press(PadButton::A) if screens::pack_open::press_a(self) => {}
            PadEvent::Press(PadButton::A) => {
                self.hold_chain(PadButton::A, cx);
                let nav = cx.global::<PadNav>();
                let action = nav.focused.as_ref().and_then(|k| nav.entry(k)).and_then(|e| e.activate);
                match action {
                    Some(f) => f(self, window, cx),
                    None => gamepad::log!("A: nothing to activate (highlight {:?})", cx.global::<PadNav>().focused),
                }
            }
            PadEvent::Press(PadButton::B) => {
                self.hold_chain(PadButton::B, cx);
                self.pad_back(cx);
            }
            PadEvent::Press(PadButton::X) => {
                let shadow = self.shadow_guiding();
                if let Some(Some(o)) = self.opening_mut()
                    && !o.done
                {
                    o.skip();
                } else if screens::rogue::spoils::on_screen(self) {
                    // The card roulette: reroll the highlighted reel.
                    if let Some(i) = screens::rogue::spoils::focused(cx) {
                        screens::rogue::spoils::reroll(self, i);
                    }
                } else if screens::rogue::choice::on_screen(self) {
                    // Nothing under a sigil's choice.
                } else if let Some((s, _)) = self.shop_mut() {
                    // The card shop: X checks the pack highlighted.
                    if s.pack_view.is_none()
                        && s.opening.is_none()
                        && let Some(i) = s.hovered
                    {
                        screens::shop::open_pack_view(self, i);
                        self.audio.play(Sfx::Button);
                    }
                } else if let Some((r, _)) = self.rogue_mut()
                    && r.in_shop
                {
                    // The shop: X checks the pack shown.
                    if r.pack_view.is_none()
                        && r.opening.is_none()
                        && let Some(screens::rogue::ShopItem::Pack(i)) = r.hovered.clone()
                    {
                        screens::rogue::actions::open_pack_view(self, i);
                        self.audio.play(Sfx::Button);
                    }
                } else if let Some((r, _)) = self.rogue_mut()
                    && r.guiding
                {
                    match r.path_info {
                        _ if r.deck_view.is_some() => {}
                        Some(i) => screens::rogue::actions::close_path_info(self, i),
                        // A Shadow Duel's one boss: their boost, whatever is highlighted.
                        None if shadow => screens::rogue::actions::open_path_info(self, 0),
                        None => {
                            if let Some(i) = self.focused_path(cx) {
                                screens::rogue::actions::open_path_info(self, i);
                            }
                        }
                    }
                } else if matches!(self.screen, Screen::Rogue(_))
                    && self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| r.stage == Stage::ChooseCharacter)
                {
                    // Choosing a duelist: their next loadout.
                    if screens::rogue::actions::next_loadout(self) {
                        self.audio.play(Sfx::Button);
                    }
                    cx.notify();
                } else if let Screen::Slots { mode, confirm_delete: None, .. } = self.screen {
                    // Delete the highlighted save (asks first).
                    let focused = cx.global::<PadNav>().focused.clone();
                    let slots = self.store.list(mode);
                    if let Some(slot) = (0..SLOTS).find(|&s| focused == Some(slot_key(s)))
                        && !matches!(slots[slot], SlotInfo::Empty)
                    {
                        self.screen = Screen::Slots { mode, confirm_delete: Some(slot), error: None };
                    }
                } else if let Some((t, _)) = self.trunk_mut() {
                    if t.related.is_some() {
                        trunk::flip_related(self);
                    } else {
                        t.toggle_filter_bar();
                    }
                } else {
                    // The duel's phase overlay.
                    self.toggle_phase_overlay(cx);
                }
            }
            PadEvent::Press(PadButton::Y) => {
                if screens::rogue::choice::pad_y(self) {
                    // A sigil's choice: Y rerolls Relic Picker's offer.
                } else if screens::rogue::spoils::on_screen(self) {
                    screens::rogue::spoils::spin_all(self);
                } else if let Some(b) = self.battle_mut() {
                    b.toggle_log_view();
                    self.audio.play(Sfx::Button);
                } else if self.cursed_rerolls().is_some() {
                    if self.rogue_mut().is_some_and(|(r, _)| r.opening.is_none() && r.fusion.is_none()) {
                        screens::rogue::actions::reroll_cursed(self);
                    }
                } else if let Some(v) = screens::pack_view::open_mut(self) {
                    // The pack window (either shop's): a tap of Y steps its
                    // sort, a hold opens its list of sorts (no reroll under
                    // it).
                    if v.sort_open {
                        v.sort_open = false;
                    } else {
                        self.hold_y(cx);
                    }
                } else if let Some((r, _)) = self.rogue_mut()
                    && r.in_shop
                {
                    if r.opening.is_none() && r.fusion.is_none() {
                        screens::rogue::reroll(self);
                    }
                } else if let Some((r, _)) = self.rogue_mut()
                    && r.guiding
                {
                    if r.path_info.is_some() || r.deck_view.is_some() {
                    } else if self.shadow_guiding() {
                        screens::rogue::actions::reroll_boss(self);
                    } else if let Some(i) = self.focused_path(cx) {
                        // Deck Spyglass: every duelist is shown, Y shows their deck.
                        let spyglass = self.rogue_data().ok().zip(self.save.as_ref().and_then(|s| s.rogue.as_ref())).is_some_and(|(d, run)| run.sees_decks(&d));
                        if spyglass {
                            screens::rogue::actions::open_deck_view(self, i);
                        } else {
                            screens::rogue::actions::reveal_path(self, i);
                        }
                    }
                } else if let Some((r, save)) = self.rogue_mut() {
                    if r.checking {
                        r.stop_check();
                    } else {
                        r.start_check(save);
                    }
                } else if let Some((t, _)) = self.trunk_mut() {
                    match t.popup {
                        Some(Popup::Sort(_)) => t.popup = None,
                        Some(Popup::Filter(_)) => {}
                        None => self.hold_y(cx),
                    }
                }
            }
            PadEvent::Release(PadButton::Y) => {
                self._y_timer = None;
                // Let go before the hold opened the list: a tap.
                if self.y_hold.take() == Some(false) {
                    if let Some((t, _)) = self.trunk_mut() {
                        let side = t.sort_side();
                        t.set_sort(side, t.sort_of(side).next());
                    } else if let Some(v) = screens::pack_view::open_mut(self) {
                        let next = v.sort.next();
                        screens::pack_view::set_sort(self, next);
                        self.audio.play(Sfx::Button);
                    }
                }
            }
            PadEvent::Release(button @ (PadButton::A | PadButton::B)) => {
                if button == PadButton::A {
                    screens::pack_open::release_a(self);
                }
                if self.chain_hold == Some(button) {
                    self.chain_hold = None;
                    self._chain_timer = None;
                    if let Some(b) = self.battle_mut() {
                        b.set_chain_mode(None);
                    }
                }
            }
            PadEvent::Release(_) => {}
            PadEvent::Press(b @ (PadButton::Lb | PadButton::Rb))
                if self.battle_mut().is_some_and(|bt| bt.cycle_pick_tab(if b == PadButton::Lb { -1 } else { 1 })) =>
            {
                // The duel's pick grid: the place before / after.
                self.pick_scroll.set_offset(point(px(0.0), px(0.0)));
                self.audio.play(Sfx::Button);
                cx.notify();
            }
            // The sigils the human can use now, in a list.
            PadEvent::Press(PadButton::Rb) if self.battle_mut().is_some_and(|b| b.open_sigils()) => cx.notify(),
            PadEvent::Press(PadButton::Lb | PadButton::Rb) if self.battle_mut().is_some_and(|b| !b.list_sides().is_empty()) => {
                // Picking from both players' piles (Monster Reborn): LB / RB
                // the other side's cards.
                if self.battle_mut().is_some_and(|b| b.step_list_side()) {
                    self.list_scroll.set_offset(point(px(0.0), px(0.0)));
                    cx.global_mut::<PadNav>().focused = None;
                    self.audio.play(Sfx::Button);
                }
                cx.notify();
            }
            PadEvent::Press(pb @ (PadButton::Lb | PadButton::Rb))
                if matches!(self.screen, Screen::Rogue(_))
                    && self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| r.stage == Stage::ChooseCharacter) =>
            {
                // Choosing a duelist: LB / RB the Challenge level.
                if screens::rogue::actions::step_challenge(self, if pb == PadButton::Lb { -1 } else { 1 }) {
                    self.audio.play(Sfx::Button);
                }
                cx.notify();
            }
            PadEvent::Press(PadButton::Rb) if screens::rogue::actions::cycle_fusion(self) => {
                // A sigil's info: RB the next fusion's recipe.
                self.audio.play(Sfx::Button);
                cx.notify();
            }
            PadEvent::Press(PadButton::Lb) => {
                // Trunk screen: a trunk card's Related cards, slid in over
                // the trunk; LB again closes them. On a deck card, LB goes
                // back to the trunk instead. Not from a popup or the filter
                // buttons.
                let Some((t, _)) = self.trunk_mut() else { return cx.notify() };
                if t.popup.is_some() || t.filter_bar {
                    return cx.notify();
                }
                if t.related.as_ref().is_some_and(|r| !r.is_closing()) {
                    trunk::close_related(self);
                } else if t.related.is_none() {
                    let focused = cx.global::<PadNav>().focused.clone();
                    let group = focused.as_ref().and_then(|k| cx.global::<PadNav>().entry(k)).and_then(|e| e.group);
                    match group {
                        Some("deck" | "extra") => self.pad_to_trunk(window, cx),
                        Some("trunk") if trunk::open_related(self, focused) => self.audio.play(Sfx::Button),
                        _ => {}
                    }
                }
            }
            PadEvent::Press(b @ PadButton::Rb) => {
                // Trunk screen: RB to the deck, back to the card last
                // highlighted there; from a deck card, back to the trunk.
                // Not from a popup or the filter buttons (the cards aren't
                // reachable from there).
                let Some((t, _)) = self.trunk_mut() else { return cx.notify() };
                if t.popup.is_some() || t.filter_bar {
                    return cx.notify();
                }
                let nav = cx.global::<PadNav>();
                let in_deck = nav.focused.as_ref().and_then(|k| nav.entry(k)).is_some_and(|e| matches!(e.group, Some("deck" | "extra")));
                if in_deck {
                    self.pad_to_trunk(window, cx);
                    return cx.notify();
                }
                let Some((t, _)) = self.trunk_mut() else { return cx.notify() };
                let deck = t.deck_group.unwrap_or("deck");
                let groups: &[&str] = if deck == "extra" {
                    &["extra", "deck"]
                } else {
                    &["deck", "extra"]
                };
                let nav = cx.global::<PadNav>();
                let entries = nav.entries();
                let key = nav::group_target(&entries, groups, &nav.group_last).or_else(|| {
                    // An empty deck: its Back button.
                    let back = ElementId::from("trunk-back");
                    (b == PadButton::Rb && nav::reachable(&entries).iter().any(|e| e.key == back)).then_some(back)
                });
                match key {
                    Some(key) if nav.focused.as_ref() != Some(&key) => {
                        gamepad::log!("highlight -> {key:?} ({b:?})");
                        self.set_pad_focus(key, window, cx);
                    }
                    _ => {}
                }
            }
            PadEvent::Press(PadButton::Start) if matches!(self.screen, Screen::Versus(_)) => self.skip_versus(cx),
            // (In a duel Start is the pause menu; End Turn is in the phase
            // overlay, X.)
            PadEvent::Press(PadButton::Start) if screens::rogue::spoils::on_screen(self) => screens::rogue::spoils::accept(self),
            PadEvent::Press(PadButton::Start) => {
                if let Some((r, _)) = self.rogue_mut()
                    && r.fusion.is_some()
                {
                    r.close_fusion();
                } else if let Some(Some(o)) = self.opening_mut() {
                    o.skip();
                }
            }
            PadEvent::Press(PadButton::Dpad | PadButton::Select | PadButton::Lt | PadButton::Rt)
            | PadEvent::Scroll(_)
            | PadEvent::Connected { .. }
            | PadEvent::Disconnected { .. } => {}
        }
        cx.notify();
    }

    /// Y went down on the trunk (or the shop's pack window): a tap cycles
    /// the sort (on release; the trunk's of the side the highlight is on),
    /// a hold opens the list of sorts.
    fn hold_y(&mut self, cx: &mut Context<Self>) {
        self.y_hold = Some(false);
        self._y_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = this.update(cx, |view, cx| {
                if view.y_hold != Some(false) {
                    return;
                }
                if let Some((t, _)) = view.trunk_mut() {
                    t.filter_bar = false;
                    t.popup = Some(Popup::Sort(t.sort_side()));
                } else if let Some(v) = screens::pack_view::open_mut(view) {
                    // A shop's pack window: its list of sorts.
                    v.sort_open = true;
                } else {
                    return;
                }
                view.y_hold = Some(true);
                cx.notify();
            });
        }));
    }

    /// A or B went down in a duel: held long enough, it turns on FULL
    /// CHAIN (A) or NO CHAIN (B) until it is let go.
    fn hold_chain(&mut self, button: PadButton, cx: &mut Context<Self>) {
        if self.battle_mut().is_none_or(|b| b.duel.is_over()) {
            return;
        }
        self.chain_hold = Some(button);
        self._chain_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = this.update(cx, |view, cx| {
                if view.chain_hold == Some(button)
                    && let Some(b) = view.battle_mut()
                {
                    b.set_chain_mode(Some(if button == PadButton::A { ChainMode::Full } else { ChainMode::Skip }));
                    cx.notify();
                }
            });
        }));
    }

    /// B: close, cancel or go back, by screen.
    fn pad_back(&mut self, cx: &mut Context<Self>) {
        if matches!(self.screen, Screen::Update(_)) {
            return self.skip_update(cx);
        }
        if matches!(self.screen, Screen::Versus(_)) {
            return self.skip_versus(cx);
        }
        if let Some((r, _)) = self.rogue_mut()
            && r.fusion.is_some()
        {
            r.close_fusion();
            return;
        }
        if let Some(slot) = self.opening_mut()
            && let Some(o) = slot
        {
            if o.done {
                *slot = None;
            }
            return;
        }
        match &mut self.screen {
            Screen::Slots { confirm_delete: c @ Some(_), .. } => *c = None,
            Screen::Settings(sec) => {
                // From a setting: back to its section button; else out.
                let key = cx.global::<PadNav>().focused.clone();
                if key.as_ref().is_some_and(|k| screens::settings::in_panel(&k.to_string())) {
                    let back = ElementId::from(sec.key());
                    cx.global_mut::<PadNav>().focused = Some(back);
                } else {
                    self.close_settings(cx);
                }
            }
            Screen::Slots { .. } => self.screen = Screen::Title { error: None },
            &mut Screen::NewSave { mode, .. } => self.show_slots(mode, cx),
            Screen::Trunk(t) if t.related.as_ref().is_some_and(|r| !r.is_closing()) => trunk::close_related(self),
            Screen::Trunk(t) if t.popup.is_some() => t.popup = None,
            Screen::Trunk(t) if t.filter_bar => t.leave_filter_bar(),
            Screen::Trunk(_) => self.leave_trunk(cx),
            Screen::Shop(s) if s.pack_view.is_some() && s.pack.sort_open => s.pack.sort_open = false,
            Screen::Shop(s) if s.pack_view.is_some() => screens::pack_view::close(self),
            Screen::Shop(s) if s.opening.is_none() => self.leave_shop(cx),
            Screen::Shop(_) => {}
            Screen::Rogue(r) if r.checking => r.stop_check(),
            Screen::Rogue(r) if r.spirit.viewing.is_some() => {
                screens::spirit::leave_build(self);
            }
            Screen::Rogue(r) if r.spirit.loadout && r.opening.is_none() => screens::spirit::close_loadout(self),
            // Card Picker's "Are you sure?": No.
            Screen::Rogue(r) if r.pick_confirm.is_some() => r.pick_confirm = None,
            Screen::Rogue(r) if r.in_shop && r.pack_view.is_some() && r.pack.sort_open => r.pack.sort_open = false,
            Screen::Rogue(r) if r.in_shop && r.pack_view.is_some() => crate::screens::rogue::actions::close_pack_view(self),
            Screen::Rogue(r) if r.in_shop && r.opening.is_none() => crate::screens::rogue::actions::leave_shop(self),
            // The sigil modal closes first, back on its card.
            Screen::Rogue(r) if r.guiding && r.deck_view.is_some() => {
                let i = r.deck_view.take().unwrap_or(0);
                self.pending_focus = Some(screens::rogue::path::path_key(i));
            }
            Screen::Rogue(r) if r.guiding && r.path_info.is_some() => {
                let i = r.path_info.take().unwrap_or(0);
                self.pending_focus = Some(screens::rogue::actions::info_return_key(self, i));
            }
            Screen::Rogue(r) if r.guiding => {
                r.guiding = false;
                r.message = None;
            }
            // Choosing a duelist: from Start run back to the duelist picked;
            // from the duelists, back to the saves (the run waits here).
            Screen::Rogue(r) if self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| r.stage == Stage::ChooseCharacter) => {
                let start = ElementId::from(screens::rogue::character::START_RUN);
                let nav = cx.global_mut::<PadNav>();
                if nav.focused.as_ref() == Some(&start) {
                    nav.focused = Some(screens::rogue::character::tile_key(r.duelist));
                } else {
                    let _ = self.write_save();
                    self.show_slots(self.save.as_ref().map_or(Mode::Rogue, |s| s.mode), cx);
                }
            }
            Screen::Battle(b) => {
                if b.result_text().is_some() && !b.fx.busy() {
                    // Story: on to the roulette or the character select.
                    if self.save.as_ref().is_some_and(|s| s.rogue.is_none() && s.story.is_some()) {
                        return self.after_reward(cx);
                    }
                    self.go_hub(cx);
                } else if b.phase_overlay {
                    b.phase_overlay = false;
                } else if b.sigil_panel && b.menu.is_none() && b.selection.is_none() {
                    b.sigil_panel = false;
                } else {
                    b.cancel();
                }
            }
            Screen::StorySelect(_) => {
                self.go_hub(cx);
                self.pending_focus = Some(ElementId::from("duel"));
            }
            Screen::Update(_)
            | Screen::Title { .. }
            // (Its B is its own: `screens::collection::press`.)
            | Screen::Collection(_)
            | Screen::Hub { .. }
            | Screen::Rogue(_)
            | Screen::Versus(_)
            | Screen::Unlock(_)
            | Screen::StorySpoils(_) => {}
        }
    }
}

/// Whether `ev` acts on the very first press, even while the controller's
/// highlight is still asleep: the pause menu's button (Start in a duel,
/// Select elsewhere, where it is the trunk's details).
fn opens_at_once(ev: PadEvent, duel: bool) -> bool {
    ev == PadEvent::Press(if duel { PadButton::Start } else { PadButton::Select })
}
