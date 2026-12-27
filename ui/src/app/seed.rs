//! `duel_ui seed <file.json>`: open the game straight into a Rogue duel (or
//! the run's prep screen, `"screen": "prep"`) set up by a seed file, to play through by hand (see `crate::seed` and
//! `docs/SEEDS.md`).
//!
//! The run (round, sigils, curses, opponent, deck) is a real one, and the
//! duel starts the way a round's does (`AppView::start_battle`), so sigils,
//! curses, Challenge levels and LP all behave as in a run. A `board` then
//! lays out the duel's turn, phase and zones (`duel_core::scenario`).

use duel_core::rogue::{Offer, SigilKind, Stage};
use duel_core::scenario::{PlacedMonster, PlacedSpell, Setup, Side, build_with};
use duel_core::{CardDb, CardId, Mode, Phase, Position, SaveData, StartKind};
use gpui_kit::*;
use serde_json::Value;

use std::path::{Path, PathBuf};

use gpui_kit::base::v_flex;
use gpui_kit::prelude::FluentBuilder as _;

use crate::battle::AI_SEAT;
use crate::scale::px;
use crate::screens::settings::PausePane;
use crate::theme;
use crate::widgets::nav::{self, Target};
use crate::widgets::text::heading;
use crate::scene::HUMAN;
use super::{AppView, Screen, now_seed};

/// A seed without a `deck`: this many random cards.
const RANDOM_DECK: usize = 40;

/// The pause menu's seed list: its rows and height (it scrolls), on the
/// pause menu's layer.
const SEED_ROW_W: f32 = 360.0;
const SEED_ROW_H: f32 = 40.0;
const SEED_LIST_H: f32 = 420.0;
const SEED_LAYER: u8 = 3;

thread_local! {
    /// The pause menu's seed list, which scrolls: a highlighted row
    /// scrolls into view.
    static SEED_SCROLL: ScrollHandle = ScrollHandle::new();
}

fn seed_scroll() -> ScrollHandle {
    SEED_SCROLL.with(ScrollHandle::clone)
}

impl AppView {
    /// Start the duel `seed` describes; on failure, the title screen shows
    /// why.
    pub(crate) fn start_seed(&mut self, seed: &Value, cx: &mut Context<Self>) {
        self.open_seed(seed, false, cx);
    }

    /// Back to the start of the seed (the pause menu's Restart): the same
    /// run, board and shuffle, the duel thrown away (never quick-saved),
    /// with no VS screen.
    pub(crate) fn restart_seed(&mut self, cx: &mut Context<Self>) {
        let Some(seed) = self.seed_file.clone() else { return };
        self._ticker = None;
        self.reward = None;
        self.save = None;
        self.open_seed(&seed, true, cx);
    }

    /// The pause menu's Seeds: list the seed files beside this one (each by
    /// its `name`, else its file name), by file name.
    pub(crate) fn open_seed_list(&mut self, cx: &mut Context<Self>) {
        let dir = self.seed_path.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("seeds"));
        let dir = if dir.as_os_str().is_empty() { PathBuf::from(".") } else { dir };
        let mut list: Vec<(PathBuf, String)> = std::fs::read_dir(&dir)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .map(|p| {
                let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let name = std::fs::read_to_string(&p)
                    .ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .and_then(|v| v.get("name").and_then(Value::as_str).map(str::to_string))
                    .unwrap_or(stem);
                (p, name)
            })
            .collect();
        list.sort_by(|a, b| a.0.file_name().cmp(&b.0.file_name()));
        self.seed_list = list;
        self.seed_error = None;
        self.set_pause(Some(PausePane::Seeds), cx);
    }

    /// Switch to the seed at `path`: its duel from the start, as Restart
    /// would (Restart then goes back to it). One that can't be read stays
    /// listed, with why.
    pub(crate) fn switch_seed(&mut self, path: &Path, cx: &mut Context<Self>) {
        let seed = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
        let seed = match seed {
            Ok(s) => s,
            Err(e) => {
                self.seed_error = Some(format!("{}: {e}", path.display()));
                return cx.notify();
            }
        };
        self.seed_path = Some(path.to_path_buf());
        self.seed_file = Some(seed.clone());
        self._ticker = None;
        self.reward = None;
        self.save = None;
        self.open_seed(&seed, true, cx);
    }

    /// The pause menu's Seeds pane: the seed files, the one playing lit; a
    /// click switches to one.
    pub(crate) fn seed_list_pane(&self, cx: &mut Context<Self>) -> Div {
        let current = self.seed_path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_owned());
        let rows: Vec<_> = self
            .seed_list
            .iter()
            .enumerate()
            .map(|(i, (path, name))| {
                let on = current.as_deref() == path.file_name();
                let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let content = v_flex()
                    .size_full()
                    .px_3()
                    .justify_center()
                    .border_l_2()
                    .border_color(if on { theme::cy() } else { transparent_black() })
                    .when(on, |d| d.bg(theme::cya(0.16)))
                    .child(div().text_sm().truncate().text_color(if on { theme::cy() } else { theme::fg() }).child(name.clone()))
                    .child(div().font_family(theme::MONO).text_xs().text_color(theme::muted()).child(stem));
                let path = path.clone();
                let target = Target::new(("pause-seed", i)).layer(SEED_LAYER).primary_if(on).scroll(&seed_scroll());
                nav::item(target, SEED_ROW_W, SEED_ROW_H, content, false, cx, move |this, _, cx| this.switch_seed(&path, cx))
            })
            .collect();
        let list = div()
            .relative()
            .w(px(SEED_ROW_W + 16.0))
            .h(px(SEED_LIST_H))
            .child(
                div()
                    .id("pause-seeds")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&seed_scroll())
                    .child(v_flex().gap_1().children(rows)),
            )
            .children(crate::widgets::card_detail::scrollbar(&seed_scroll()).map(|b| b.right(px(-4.0))));
        v_flex()
            .gap_2()
            .items_center()
            .child(heading("Seeds"))
            .child(list)
            .children(self.seed_error.clone().map(|e| div().text_xs().text_color(theme::muted()).child(e)))
            .child(nav::menu_item(Target::new("pause-seeds-back").layer(SEED_LAYER), "Back", false, cx, |this, _, cx| {
                this.set_pause(Some(PausePane::Menu), cx)
            }))
            .child(div().text_sm().text_color(theme::muted()).child("Its duel starts over from the seed."))
    }

    fn open_seed(&mut self, seed: &Value, restart: bool, cx: &mut Context<Self>) {
        if let Err(e) = self.seed_run(seed) {
            eprintln!("duel_ui seed: {e}");
            self.screen = Screen::Title { error: Some(format!("Seed: {e}")) };
            return cx.notify();
        }
        self.seeded = true;
        match seed.get("screen").and_then(Value::as_str) {
            // The run's prep screen (build the deck, the shop, the next duel).
            Some("prep" | "buff" | "roulette") => self.show_hub(None, cx),
            // The run's shop (from the prep screen, as its Shop button).
            Some("shop") => {
                self.show_hub(None, cx);
                crate::screens::rogue::actions::enter_shop(self);
            }
            _ if restart => self.restart_battle(cx),
            _ => self.start_battle(cx),
        }
    }

    /// The duel at once, with no VS screen. Its own function: a `Battle`
    /// is big, and the seed's start runs deep on the main thread's stack.
    #[inline(never)]
    fn restart_battle(&mut self, cx: &mut Context<Self>) {
        match self.new_battle() {
            Ok(battle) => self.begin_battle(battle, cx),
            Err(e) => self.show_hub(Some(e), cx),
        }
    }

    /// Make the save and run `seed` describes, and the board to lay out.
    fn seed_run(&mut self, seed: &Value) -> Result<(), String> {
        let obj = seed.as_object().ok_or("the seed must be a JSON object")?;
        if let Some(k) = obj.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(format!("unknown key {k:?} (keys: {})", KEYS.join(", ")));
        }
        let db = self.card_db()?;
        let mode = match str_of(seed, "mode")?.as_deref() {
            None | Some("rogue") => Mode::Rogue,
            Some("spirit") => Mode::Spirit,
            Some(x) => return Err(format!("mode: \"rogue\" or \"spirit\", not {x:?}")),
        };
        let data = self.data_for(mode)?;
        let rng = seed.get("seed").map(|v| v.as_u64().ok_or("seed: a number")).transpose()?.unwrap_or_else(now_seed);
        // Restart deals the same again, even a seed timed from the clock.
        let mut kept = seed.clone();
        kept["seed"] = rng.into();
        self.seed_file = Some(kept);

        let mut save = SaveData::new(mode, 0, StartKind::Scratch, &db, Some(&data), rng);
        let run = save.rogue.as_mut().ok_or("no Rogue data")?;
        run.stage = Stage::Ready;
        if seed.get("round").is_some() && seed.get("shadow").is_some() {
            return Err("give round or shadow, not both (the round decides it)".into());
        }
        run.round = match (seed.get("round"), seed.get("shadow").and_then(Value::as_bool)) {
            (Some(r), _) => r.as_u64().ok_or("round: a number (rounds won before this duel)")? as u32,
            (None, Some(true)) => {
                data.rounds.iter().position(|r| r.shadow).ok_or("the Rogue data has no Shadow Duel round")? as u32
            }
            _ => 0,
        };
        let screen = seed.get("screen").and_then(Value::as_str).unwrap_or("duel");
        // The shop opens once a duel is won.
        if screen == "shop" && run.round == 0 {
            if seed.get("round").is_some() {
                return Err("screen \"shop\": round must be 1 or more (the shop opens after a win)".into());
            }
            run.round = 1;
        }
        if let Some(level) = seed.get("challenge") {
            let level = level.as_u64().ok_or("challenge: a number")? as u8;
            run.set_challenge(&data, level, rng);
        }
        if let Some(id) = str_of(seed, "character")? {
            data.character(&id).ok_or_else(|| format!("character: no duelist {id:?}"))?;
            run.character = Some(id);
        }
        if let Some(lp) = seed.get("lp") {
            run.lp = lp.as_i64().ok_or("lp: a number")? as i32;
        }
        if let Some(list) = seed.get("sigils") {
            run.sigils = ids(list, "sigils", |id| data.sigil(id).is_some())?;
        }
        if let Some(list) = seed.get("curses") {
            run.curses = ids(list, "curses", |id| data.curses.iter().any(|c| c.id == id))?;
        }
        if mode == Mode::Spirit {
            // As a run at this round: a Spirit, and the slots its won Shadow
            // Duels opened.
            run.bosses_beaten = data.rounds.iter().take(run.round as usize).filter(|r| r.shadow).count() as u32;
            if run.character.is_none() {
                run.character = data.characters.iter().find(|c| c.playable()).map(|c| c.id.clone());
            }
            let kind = |id: &str, k: SigilKind| data.sigil(id).is_some_and(|s| s.kind == k);
            let spirit = run.spirit.get_or_insert_default();
            if let Some(list) = seed.get("buffs") {
                spirit.buffs = ids(list, "buffs", |id| kind(id, SigilKind::Buff))?;
            }
            if let Some(list) = seed.get("spares") {
                spirit.spares = ids(list, "spares", |id| kind(id, SigilKind::Sigil))?;
            }
            let slots = run.slots(&data);
            if run.sigils.len() > slots {
                return Err(format!("sigils: {} for {slots} slots (a later round has more)", run.sigils.len()));
            }
        } else if seed.get("buffs").is_some() || seed.get("spares").is_some() {
            return Err("buffs and spares: only with mode \"spirit\"".into());
        }
        run.offers.clear();
        run.opponent_pick = 0;
        if let Some(id) = str_of(seed, "opponent")? {
            let opp = data.opponent_by_id(&id).ok_or_else(|| format!("opponent: no duelist {id:?}"))?;
            let deck = seed.get("opponent_deck").map(|v| v.as_u64().ok_or("opponent_deck: a number")).transpose()?.unwrap_or(0) as usize;
            if deck >= opp.decks.len() {
                return Err(format!("opponent_deck: {id} has {} decks (0-{})", opp.decks.len(), opp.decks.len() - 1));
            }
            run.offers = vec![Offer { opponent: id, deck }];
        }
        // Anything else of the run, by its saved field names.
        if let Some(more) = seed.get("run") {
            let more = more.as_object().ok_or("run: an object of RogueRun fields")?;
            let mut v = serde_json::to_value(&*run).map_err(|e| e.to_string())?;
            let fields = v.as_object_mut().ok_or("the run isn't an object")?;
            for (k, x) in more {
                if !fields.contains_key(k) {
                    return Err(format!("run: no field {k:?}"));
                }
                fields.insert(k.clone(), x.clone());
            }
            *run = serde_json::from_value(v).map_err(|e| format!("run: {e}"))?;
        }
        // Opponents on offer, and a Shadow Duel's curses, when not given.
        run.normalize(Some(&data));

        save.deck = match seed.get("deck") {
            Some(list) => cards(&db, list, "deck")?,
            None => db.random_deck(RANDOM_DECK, 3, rng),
        };
        if let Some(list) = seed.get("extra") {
            save.extra = cards(&db, list, "extra")?;
        }
        // Cards added to the trunk (on top of what the run started with).
        if let Some(list) = seed.get("trunk") {
            for id in cards(&db, list, "trunk")? {
                *save.trunk.entry(id).or_insert(0) += 1;
            }
        }
        if !["duel", "prep", "shop", "buff", "roulette"].contains(&screen) {
            return Err(format!("screen: \"duel\", \"prep\", \"shop\", \"buff\" or \"roulette\", not {screen:?}"));
        }
        // The choice of a buff, as after a won Shadow Duel.
        if screen == "buff" {
            let run = save.rogue.as_mut().filter(|r| r.spirit.is_some()).ok_or("screen \"buff\": only with mode \"spirit\"")?;
            run.offer_buffs(&data, rng);
        }
        // The card roulette, as after winning this round's Duel with 3
        // monsters destroyed by battle (Trophy Shelf).
        if screen == "roulette" {
            let run = save.rogue.as_mut().ok_or("screen \"roulette\": no run")?;
            let mut stats = duel_core::rogue::DuelStats::new(8000);
            stats.destroyed_battle = 3;
            run.spoils = run.roll_spoils(&db, &data, &stats, rng);
            for id in run.spoils.iter().flat_map(|s| s.cards.clone()).collect::<Vec<_>>() {
                *save.trunk.entry(id).or_insert(0) += 1;
            }
        }
        if screen != "duel" && seed.get("board").is_some() {
            return Err("board: only for screen \"duel\"".into());
        }
        if let Some(c) = seed.get("coins") {
            save.coins = c.as_u64().ok_or("coins: a number")? as u32;
        }
        // The shop's stock, rolled as after a win (no guidance).
        let stocked = screen == "shop" || (screen == "prep" && mode == Mode::Spirit && save.rogue.as_ref().is_some_and(|r| r.round > 0));
        if let Some(run) = save.rogue.as_mut().filter(|_| stocked) {
            run.note_fought();
        }
        if stocked && save.rogue.as_ref().is_some_and(|r| r.shop.is_none()) {
            let offer = {
                let aff = save.affinity(&db, &data).ok_or("no Rogue run")?;
                let run = save.rogue.as_ref().ok_or("no Rogue run")?;
                duel_core::rogue::ShopOffer::roll_guided(&db, &data, None, &aff.at_shop(run.round, &run.sigil_skips), true, rng)
            };
            if let Some(run) = save.rogue.as_mut() {
                run.shop = Some(offer);
            }
        }
        // Sigils the shop must stock: each one not rolled takes a rolled
        // sigil's place (from the last), or is added past them.
        if let Some(list) = seed.get("shop_sigils") {
            if screen != "shop" {
                return Err("shop_sigils: only for screen \"shop\"".into());
            }
            let list = list.as_array().ok_or("shop_sigils: a list of sigil ids")?;
            let mut want = Vec::new();
            for s in list {
                let id = s.as_str().ok_or("shop_sigils: sigil ids")?;
                if data.sigil(id).is_none() {
                    return Err(format!("shop_sigils: no sigil {id:?}"));
                }
                want.push(id.to_string());
            }
            if let Some(offer) = save.rogue.as_mut().and_then(|r| r.shop.as_mut()) {
                let missing: Vec<String> = want.iter().filter(|w| !offer.sigils.iter().any(|(s, _)| s == *w)).cloned().collect();
                let mut slot = offer.sigils.len();
                for id in missing {
                    // Replace a rolled sigil that wasn't asked for, else add.
                    match (0..slot).rev().find(|&k| !want.contains(&offer.sigils[k].0)) {
                        Some(k) => {
                            offer.sigils[k] = (id, false);
                            slot = k;
                        }
                        None => offer.sigils.push((id, false)),
                    }
                }
            }
        }
        self.save = Some(save);
        self.seed_board = seed.get("board").map(|b| board(&db, b, rng)).transpose()?;
        Ok(())
    }
}

/// The seed file's keys.
const KEYS: &[&str] = &[
    "name", "desc", "seed", "round", "shadow", "challenge", "character", "lp", "sigils", "curses", "opponent",
    "opponent_deck", "deck", "extra", "trunk", "coins", "screen", "run", "board", "shop_sigils",
    "mode", "buffs", "spares",
];

const SIDE_KEYS: &[&str] = &["lp", "hand", "deck", "extra", "grave", "banished", "monsters", "spell_traps", "field"];

fn str_of(v: &Value, key: &str) -> Result<Option<String>, String> {
    v.get(key).map(|x| x.as_str().map(str::to_string).ok_or(format!("{key}: a string"))).transpose()
}

/// A list of ids, each checked with `known`.
fn ids(list: &Value, what: &str, known: impl Fn(&str) -> bool) -> Result<Vec<String>, String> {
    let list = list.as_array().ok_or(format!("{what}: a list of ids"))?;
    list.iter()
        .map(|v| {
            let id = v.as_str().ok_or(format!("{what}: a list of ids"))?;
            if known(id) { Ok(id.to_string()) } else { Err(format!("{what}: unknown id {id:?}")) }
        })
        .collect()
}

/// A card by name (case ignored) or id.
fn card(db: &CardDb, v: &Value, what: &str) -> Result<CardId, String> {
    let id = match v {
        Value::String(name) => db.find_by_name(name).map_err(|e| format!("{what}: {e}"))?,
        Value::Number(n) => n.as_u64().ok_or(format!("{what}: bad card id {n}"))? as CardId,
        _ => return Err(format!("{what}: a card is a name or an id, not {v}")),
    };
    db.get(id).ok_or(format!("{what}: unknown card id {id}"))?;
    Ok(id)
}

fn cards(db: &CardDb, list: &Value, what: &str) -> Result<Vec<CardId>, String> {
    list.as_array().ok_or(format!("{what}: a list of cards"))?.iter().map(|v| card(db, v, what)).collect()
}

/// `board`: the turn, the phase and both sides, as a scenario's.
fn board(db: &CardDb, b: &Value, rng: u64) -> Result<super::BoardBuilder, String> {
    let obj = b.as_object().ok_or("board: an object")?;
    if let Some(k) = obj.keys().find(|k| !["turn", "active", "phase", "you", "them"].contains(&k.as_str())) {
        return Err(format!("board: unknown key {k:?} (turn, active, phase, you, them)"));
    }
    let mut setup = Setup { seed: rng, ..Default::default() };
    if let Some(t) = b.get("turn") {
        setup.turn = t.as_u64().ok_or("board.turn: a number")? as u32;
    }
    setup.active = match str_of(b, "active")?.as_deref() {
        None | Some("you") => HUMAN,
        Some("them") => AI_SEAT,
        Some(x) => return Err(format!("board.active: \"you\" or \"them\", not {x:?}")),
    };
    if let Some(p) = str_of(b, "phase")? {
        setup.phase = Phase::ALL
            .into_iter()
            .find(|ph| format!("{ph:?}").eq_ignore_ascii_case(&p))
            .ok_or(format!("board.phase: one of draw, standby, main1, battle, main2, end, not {p:?}"))?;
    }
    // Each side's Deck and Extra Deck, when the board leaves them out: the
    // duel's own (less the cards the board puts elsewhere), shuffled.
    let mut given = [(false, false); 2];
    let mut equips: [Vec<Equip>; 2] = Default::default();
    for (key, seat) in [("you", HUMAN), ("them", AI_SEAT)] {
        if let Some(s) = b.get(key) {
            (setup.players[seat], equips[seat]) = side(db, s, &format!("board.{key}"))?;
            given[seat] = (s.get("deck").is_some(), s.get("extra").is_some());
        }
    }
    Ok(Box::new(move |db, decks, cfg| {
        let mut setup = setup;
        for seat in [HUMAN, AI_SEAT] {
            let side = &mut setup.players[seat];
            let (deck_given, extra_given) = given[seat];
            if !extra_given {
                side.extra = cfg.extra[seat].clone();
            }
            if !deck_given {
                let mut deck = decks[seat].clone();
                let placed = side
                    .hand
                    .iter()
                    .chain(side.grave.iter().map(|(id, _)| id))
                    .chain(&side.banished)
                    .chain(side.monsters.iter().map(|m| &m.card))
                    .chain(side.spell_traps.iter().map(|s| &s.card))
                    .chain(&side.field);
                for id in placed {
                    if let Some(i) = deck.iter().position(|d| d == id) {
                        deck.remove(i);
                    }
                }
                shuffle(&mut deck, rng ^ seat as u64);
                side.deck = Some(deck);
            }
        }
        let mut duel = build_with(db, &setup, cfg)?;
        // Equip cards onto their monsters (which came out by a Special
        // Summon, as by Call of the Haunted).
        for seat in [HUMAN, AI_SEAT] {
            for &(st, m, turns) in &equips[seat] {
                let pl = &mut duel.players[seat];
                let Some(mz) = pl.monsters.iter().position(|f| f.as_ref().is_some_and(|f| f.card == m)) else { continue };
                let Some(sz) = pl.spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == st && f.equipped_to.is_none())) else { continue };
                if let Some(f) = pl.monsters[mz].as_mut() {
                    f.special = true;
                }
                // As its own resolution leaves it: its ATK/DEF, its ties.
                let (at, to) = (duel_core::CardRef::spell_trap(seat, sz), duel_core::CardRef::monster(seat, mz));
                duel.attach_equip(at, to).map_err(|e| format!("board equip: {e}"))?;
                if let Some(f) = duel.players[seat].spell_traps[sz].as_mut() {
                    f.equip_turns = turns;
                }
            }
        }
        Ok(duel)
    }))
}

/// A Spell/Trap equipped to a monster on its side: (the Spell/Trap, the
/// monster, by card; the turns it has been equipped, as Cocoon of
/// Evolution counts them).
type Equip = (CardId, CardId, u32);

fn side(db: &CardDb, s: &Value, at: &str) -> Result<(Side, Vec<Equip>), String> {
    let mut equips = Vec::new();
    let obj = s.as_object().ok_or(format!("{at}: an object"))?;
    if let Some(k) = obj.keys().find(|k| !SIDE_KEYS.contains(&k.as_str())) {
        return Err(format!("{at}: unknown key {k:?} ({})", SIDE_KEYS.join(", ")));
    }
    let list = |key: &str| -> Result<Vec<CardId>, String> {
        s.get(key).map_or(Ok(Vec::new()), |l| cards(db, l, &format!("{at}.{key}")))
    };
    let mut side = Side {
        lp: s.get("lp").map(|v| v.as_i64().ok_or(format!("{at}.lp: a number"))).transpose()?.map(|n| n as i32),
        hand: list("hand")?,
        deck: s.get("deck").map(|l| cards(db, l, &format!("{at}.deck"))).transpose()?,
        extra: list("extra")?,
        banished: list("banished")?,
        ..Default::default()
    };
    if let Some(f) = s.get("field") {
        side.field = Some(card(db, f, &format!("{at}.field"))?);
    }
    for g in s.get("grave").and_then(Value::as_array).into_iter().flatten() {
        let what = format!("{at}.grave");
        side.grave.push(match g.get("card") {
            Some(c) => (card(db, c, &what)?, g.get("proper").and_then(Value::as_bool).unwrap_or(false)),
            None => (card(db, g, &what)?, false),
        });
    }
    for m in s.get("monsters").and_then(Value::as_array).into_iter().flatten() {
        let what = format!("{at}.monsters");
        let (c, pos) = match m.get("card") {
            Some(c) => (c, m.get("pos").and_then(Value::as_str).unwrap_or("atk")),
            None => (m, "atk"),
        };
        let position = match pos {
            "atk" => Position::FaceUpAttack,
            "def" => Position::FaceUpDefense,
            "set" => Position::FaceDownDefense,
            x => return Err(format!("{what}: pos is atk, def or set, not {x:?}")),
        };
        side.monsters.push(PlacedMonster {
            zone: zone(m, &what)?,
            card: card(db, c, &what)?,
            position,
            this_turn: m.get("this_turn").and_then(Value::as_bool).unwrap_or(false),
        });
    }
    for t in s.get("spell_traps").and_then(Value::as_array).into_iter().flatten() {
        let what = format!("{at}.spell_traps");
        let c = t.get("card").unwrap_or(t);
        let id = card(db, c, &what)?;
        // Equipped to a monster of this side (Call of the Haunted and the
        // monster it brought back): face-up.
        let equip = t.get("equip").map(|m| card(db, m, &format!("{what}.equip"))).transpose()?;
        if let Some(m) = equip {
            if !side.monsters.iter().any(|x| x.card == m) {
                return Err(format!("{what}.equip: no such monster in {at}.monsters"));
            }
            let turns = t.get("turns").and_then(Value::as_u64).unwrap_or(0) as u32;
            equips.push((id, m, turns));
        }
        side.spell_traps.push(PlacedSpell {
            zone: zone(t, &what)?,
            card: id,
            face_up: equip.is_some() || t.get("up").and_then(Value::as_bool).unwrap_or(false),
            this_turn: t.get("this_turn").and_then(Value::as_bool).unwrap_or(false),
        });
    }
    Ok((side, equips))
}

fn zone(v: &Value, what: &str) -> Result<Option<usize>, String> {
    v.get("zone").map(|z| z.as_u64().map(|n| n as usize).ok_or(format!("{what}: zone is a number"))).transpose()
}

/// Fisher-Yates with a small xorshift, so the same seed deals the same Deck.
fn shuffle(deck: &mut [CardId], seed: u64) {
    let mut x = seed | 1;
    for i in (1..deck.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        deck.swap(i, (x % (i as u64 + 1)) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::board;
    use crate::paths::ROOT;
    use duel_core::{CardDb, DuelConfig};
    use serde_json::Value;

    /// Every seed file's board lays out, and someone has something to do.
    #[test]
    fn every_seed_board_lays_out() {
        let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
        db.load_scripts_from(format!("{ROOT}/assets/data/cards")).unwrap();
        let mut bad = Vec::new();
        for e in std::fs::read_dir(format!("{ROOT}/seeds")).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let seed: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let Some(b) = seed.get("board") else { continue };
            let decks = [db.random_deck(40, 3, 1), db.random_deck(40, 3, 2)];
            let cfg = DuelConfig { seed: 1, ..Default::default() };
            match board(&db, b, 1).and_then(|build| build(db.clone(), decks, cfg)) {
                Ok(duel) if !duel.legal_actions().is_empty() => {}
                Ok(_) => bad.push(format!("{}: nothing to do", path.display())),
                Err(e) => bad.push(format!("{}: {e}", path.display())),
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
