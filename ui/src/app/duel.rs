//! Starting, resuming, saving and recording duels, and the VS screen before one.

use std::path::PathBuf;
use duel_core::plat::time::{Duration, Instant};

use duel_core::rogue::{self, Stage};
use duel_core::save::SavedBattle;
use duel_core::{CardDb, CardId, Duel, DuelConfig};
use gpui_kit::*;
use crate::scale::px;

use crate::battle::{AI_SEAT, Battle};
use crate::fx::{Medal, SigilCue};
use crate::paths;
use crate::scene::{HUMAN, Renderer};
use crate::screens::vs_intro::{VsInfo, VsIntro};
use crate::sound::Bgm;
use super::{AppView, Screen, now_seed};
use crate::files::Files;

/// Time between automatic steps (AI actions, Draw/Standby/End Phases),
/// after the effects of the previous one have played.
const TICK: Duration = Duration::from_millis(250);

/// The AI's deck: random, from the whole card pool.
const AI_DECK_SIZE: usize = 40;

const AI_MAX_COPIES: usize = 3;

/// Pixels the right stick scrolls the win modal's scorecard per poll at
/// full tilt.
const STICK_SCROLL: f32 = 6.0;

/// Scroll `handle` by the right stick's lean `v`.
fn lean(handle: &ScrollHandle, v: f32) {
    let max = handle.max_offset().y.max(px(0.0));
    let off = handle.offset();
    let y = (off.y + px(v * STICK_SCROLL)).clamp(-max, px(0.0));
    handle.set_offset(point(off.x, y));
}

impl AppView {
    /// The right stick's lean `v` (up is positive): scrolls the win
    /// modal's scorecard, the duel's sigil drawer (while open) or card info
    /// text, the trunk's card text (the open card detail's, if any), the
    /// shop's text, a Spirit run's info box, the Collection's or the
    /// run-over screen's sigils.
    pub(crate) fn scroll_reward(&mut self, v: f32) {
        let handle = match &self.screen {
            Screen::Trunk(t) => t.zoom.as_ref().map_or(&t.desc_scroll, |z| &z.text_scroll),
            Screen::Battle(_) if self.reward.is_some() => &self.reward_scroll,
            Screen::Battle(b) if b.log_view.is_some_and(|v| v.tab == crate::battle::LogTab::Info) => &self.info_scroll,
            Screen::Battle(b) if b.log_view.is_some() => &self.log_detail_scroll,
            Screen::Battle(b) if b.sigil_panel && !self.detail_sigils(b).is_empty() => &self.sigil_scroll,
            Screen::Battle(_) => &self.detail_scroll,
            Screen::Rogue(r) if self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|run| run.is_over()) => &r.end_sigils,
            Screen::Rogue(r) if r.fusion.is_some() => &r.fusion_text,
            // Card Picker: its info pane's text.
            Screen::Rogue(r) if r.pick_card.is_some() && crate::screens::rogue::choice::picking_card(self) => &r.pick_text,
            Screen::Rogue(r) if r.in_shop && r.pack_view.is_some() => &r.pack.text,
            Screen::Shop(s) if s.pack_view.is_some() => &s.pack.text,
            Screen::Rogue(r) if r.in_shop => &r.shop_text,
            // Spirit Mode, Between Duels and the Loadout: what the info box
            // describes (the passive, a sigil, a group, a buff).
            Screen::Rogue(r) => &r.spirit.text,
            // Both of the details' boxes: seldom is more than one too long.
            Screen::Collection(s) => {
                lean(&s.notes, v);
                &s.text
            }
            _ => return,
        };
        lean(handle, v);
    }

    /// Count the finished duel in the save, once.
    pub(crate) fn record_duel(&mut self) {
        if self.reward.is_some() {
            return;
        }
        let Screen::Battle(b) = &self.screen else { return };
        let Some(result) = b.duel.result else { return };
        // A draw counts as a loss (and ends a Rogue run).
        let won = result.won_by(HUMAN);
        let stats = b.stats.clone();
        let deeds = b.duel.spirit_deeds(HUMAN);
        let opponent = b.opponent_name.clone();
        let duel_id = b.recorder.as_ref().map(|r| r.duel_id().to_string());
        let db = self.db.clone();
        let names = db.clone();
        let data = self.rogue_data().ok();
        let all = data.clone();
        if let Some(save) = &mut self.save {
            save.battle = None;
            let min_before = save.deck_min();
            // Bounty List's objective is settled by this duel.
            let had_bounty = save.rogue.as_ref().is_some_and(|r| r.bounty.is_some());
            let (kind, boss) = match (&save.rogue, &data) {
                (Some(run), Some(data)) => {
                    let boss = data.rounds.get(run.round as usize).is_some_and(|r| r.shadow);
                    (format!("Round {} · {}", run.round + 1, if boss { "Shadow duel" } else { "Duel" }), boss)
                }
                _ => (format!("{} duel", save.mode.name()), false),
            };
            let fought_boss = boss;
            self.reward_meta = Some((kind, format!("{opponent} defeated on turn {}", stats.turn), boss));
            self.reward_at = Some(Instant::now());
            let score = match (&save.rogue, db, data) {
                (Some(run), Some(db), Some(data)) => {
                    // Shadow Duels are the boss rounds.
                    let boss = data.rounds.get(run.round as usize).is_some_and(|r| r.shadow);
                    let mut score = rogue::scorecard(won, boss, &stats);
                    run.sigil_coins_with(&data, won, &stats, &save.holdings(&db), &mut score);
                    save.record_rogue_result(won, &score, &stats, &db, &data, now_seed());
                    if let (Some(run), Some(id)) = (save.rogue.as_mut(), &duel_id) {
                        run.log.name_duel(id);
                    }
                    score
                }
                _ => match (save.story.as_ref().and_then(|s| s.opponent.clone()), self.story_data.as_ref().ok(), self.db.clone()) {
                    // Story: coins, and a won duel's card roulette (shown after).
                    (Some(_), Some(story), Some(db)) => {
                        let coins = save.record_story_result(won, &db, story, now_seed());
                        rogue::Scorecard::flat(if won { "Win" } else { "Loss" }, coins)
                    }
                    _ => {
                        let coins = save.record_result(won);
                        rogue::Scorecard::flat(if won { "Win" } else { "Loss" }, coins)
                    }
                },
            };
            let min_after = save.deck_min();
            let run_on = save.rogue.as_ref().is_some_and(|r| !r.is_over());
            let boss_note = (run_on && min_after > min_before).then(|| format!("Boss beaten · deck minimum is now {min_after}"));
            // Absolute Random's cards (the spoils have their own screen).
            let got: Vec<String> = save
                .rogue
                .as_ref()
                .map(|r| r.last_cards.iter().filter_map(|id| self.db.as_ref()?.get(*id).map(|c| c.name.clone())).collect())
                .unwrap_or_default();
            let cards_note = (!got.is_empty()).then(|| format!("Added to your card pool: {}", got.join(", ")));
            // The profile: the run's feats credited, and a won run's
            // Challenge level beaten. The duelists that opens (Joey Wheeler,
            // for a run won as Yami Yugi; Tea Gardner, for a duel won with
            // 10,000 LP) are queued for their unlock screens.
            let mut challenge_note = None;
            // A Spirit run has no levels, and achievements of its own: a won
            // one is noted, and what was done in the Duel, which may open
            // another Spirit.
            if let Some(run) = save.rogue.as_mut() {
                let open = |p: &rogue::Profile| -> Vec<String> {
                    all.as_ref().map(|d| d.characters.iter().filter(|c| c.open(p)).map(|c| c.id.clone()).collect()).unwrap_or_default()
                };
                let before = open(&self.profile);
                let spirit = run.spirit.is_some();
                if spirit {
                    let duel = rogue::SpiritDuel { won, boss: fought_boss, deeds: &deeds, stats: &stats, coins: save.coins };
                    self.profile.note_spirit_duel(run, &duel);
                } else {
                    self.profile.observe(&mut run.feats);
                }
                if run.stage == Stage::Won
                    && let Some(who) = run.character.clone()
                {
                    if spirit {
                        self.profile.spirits_won.insert(who);
                    } else {
                        let level = run.challenge;
                        challenge_note = Some(match self.profile.award(&who, level) {
                            Some(next) => format!("Challenge Lv. {level} cleared · Lv. {next} unlocked"),
                            None => format!("Challenge Lv. {level} cleared"),
                        });
                    }
                }
                let _ = self.store.save_profile(&self.profile);
                // Each has a screen of its own (screens::unlock), after this one.
                let duelists = open(&self.profile).into_iter().filter(|n| !before.contains(n));
                self.pending_unlocks.extend(duelists);
            }
            self.reward_notice =
                [boss_note, cards_note, challenge_note].into_iter().flatten().reduce(|a, b| format!("{a} · {b}"));
            self.reward_lp = save.rogue.as_ref().filter(|_| run_on).map(|run| {
                let mut note = lp_note(run, names.as_deref());
                if let Some(data) = &all {
                    note += &systems_note(run, data, had_bounty);
                }
                note
            });
            self.reward_scroll.set_offset(point(px(0.0), px(0.0)));
            self.reward = Some(score);
            self.write_save();
            self.note_earned();
        }
        self.write_run_log();
        self.send_logs();
    }

    pub(crate) fn start_battle(&mut self, cx: &mut Context<Self>) {
        match self.new_battle() {
            // A Rogue duel opens with the VS screen.
            Ok(battle) if self.save.as_ref().is_some_and(|s| s.rogue.is_some()) => {
                self.screen = Screen::Versus(Box::new(self.versus(battle)));
                cx.notify();
            }
            Ok(battle) => self.begin_battle(battle, cx),
            Err(e) => self.show_hub(Some(e), cx),
        }
    }

    /// Both players' sigils and curses with duel effects, for the duel
    /// screen (the human's first, in their sigil zone's order): each sigil
    /// card, with its icon from the Rogue data.
    fn sigil_badges(&self, duel: &Duel) -> Vec<crate::battle::SigilBadge> {
        let data = self.rogue_data().ok();
        let cfg = &duel.record().cfg;
        [HUMAN, 1 - HUMAN]
            .into_iter()
            .flat_map(|p| duel.players[p].sigils.iter().zip(&cfg.sigils[p]).map(move |(c, s)| (p, c.id, s)))
            .filter_map(|(owner, card, s)| {
                let c = duel.card(card)?;
                // An opponent's from Challenge level 5 can give something else.
                let def = data.as_deref().and_then(|d| d.sigil(s.id.trim_end_matches('@'))).map(|d| if s.id.ends_with('@') { rogue::opponent_version(d) } else { d.clone() });
                let amplified = s.id.ends_with('+');
                let level = if amplified { rogue::AMPLIFIED_LEVEL } else { 0 };
                let hex = data.as_deref().and_then(|d| d.curse(s.id.trim_end_matches('+'))).filter(|_| def.is_none());
                let rolled = s.script.as_ref().and_then(|_| duel.sigil_label(card));
                let text = rolled.or_else(|| def.as_ref().map(|s| s.text())).or_else(|| hex.map(|x| x.at(level).text.clone())).unwrap_or_default();
                Some(crate::battle::SigilBadge {
                    card,
                    owner,
                    name: c.name.clone(),
                    icon: self.paths.sigils.join(def.as_ref().map_or("", |s| s.icon.as_str())),
                    text,
                    curse: hex.is_some(),
                    def,
                })
            })
            .collect()
    }

    /// `battle` is new: it opens with both players' sigils and curses. A
    /// run's are all shown, with an effect in Duels or not.
    fn roll_call(&mut self, battle: &mut Battle) {
        let of = |p| battle.sigils.iter().filter(|s| s.owner == p).map(|s| s.medal()).collect::<Vec<Medal>>();
        let (mut yours, mut theirs) = (of(HUMAN), of(AI_SEAT));
        let mut sealed = None;
        if let (Some(run), Ok(data)) = (self.save.as_ref().and_then(|s| s.rogue.as_ref()), self.rogue_data()) {
            yours = run
                .held(&data)
                .map(|s| Medal { icon: Some(self.paths.sigils.join(&s.icon)), name: s.name.clone(), owner: HUMAN, storm: false, own: None, curse: false, cursed: s.cursed })
                .collect();
            let curse = |name: &str| Medal { icon: None, name: name.into(), owner: AI_SEAT, storm: false, own: None, curse: true, cursed: false };
            theirs.retain(|m| !m.curse);
            theirs.extend(rogue::tally(&data, &run.duel_curses(&data)).into_iter().map(|(c, _)| curse(&c.name)));
            let taken = rogue::sealed_now(run, &data);
            sealed = data.curse("relic_seal").map(|c| (taken, curse(&c.name)));
        }
        // Seen in the first moments: loaded now.
        if let Some(r) = &mut self.renderer {
            let all: Vec<_> = yours.iter().take(SigilCue::SEAL).chain(theirs.iter().take(SigilCue::ROW)).map(|m| m.icon.clone()).collect();
            r.preload_medals(&all);
        }
        let shut = battle.duel.narrow_gate();
        battle.fx.roll_call(yours, theirs, sealed, shut);
    }

    /// The picture of the Rogue run's current opponent, if they have one
    /// and its file is there.
    fn run_portrait(&self) -> Option<PathBuf> {
        if let Some(foe) = self.story_foe() {
            return foe.portrait.map(|f| self.paths.duelists.join(f)).filter(|p| p.file_on_disk());
        }
        let run = self.save.as_ref()?.rogue.as_ref()?;
        let data = self.rogue_data().ok()?;
        let file = run.opponent(&data).portrait.as_ref()?;
        Some(self.paths.duelists.join(file)).filter(|p| p.file_on_disk())
    }

    /// The run's character: their name, and their picture if it is there.
    fn run_character(&self) -> Option<(String, Option<PathBuf>)> {
        let run = self.save.as_ref()?.rogue.as_ref()?;
        let data = self.rogue_data().ok()?;
        let c = data.character(run.character.as_deref()?)?;
        Some((c.name.clone(), self.paths.character(c)))
    }

    /// Put the run's character on `battle`'s name plate.
    fn set_character(&self, battle: &mut Battle) {
        if let Some((name, portrait)) = self.run_character() {
            battle.player_name = Some(name);
            battle.player_portrait = portrait;
        }
    }

    /// The VS screen leading into `battle` (a Rogue duel).
    pub(crate) fn versus(&self, battle: Battle) -> VsIntro {
        let save = self.save.as_ref();
        let run = save.and_then(|s| s.rogue.as_ref());
        let data = self.rogue_data().ok();
        // With the VS Screen setting on Card, the player's side shows their
        // strongest monster instead of their duelist.
        let best = save.filter(|_| self.settings.vs_card).and_then(|s| {
            let db = self.db.as_ref()?;
            s.deck
                .iter()
                .filter_map(|&id| db.get(id).map(|c| (id, c)))
                .filter(|(_, c)| c.kind == duel_core::card::CardKind::Monster)
                .max_by_key(|(_, c)| (c.atk, c.def))
                .map(|(id, _)| id)
        });
        let player_card = best.map(|id| paths::card_path(&self.paths.img, id));
        let (player, player_portrait) = self.run_character().unwrap_or_else(|| ("You".into(), None));
        let (round, rounds, opponent_lp, shadow) = match (run, data.as_deref()) {
            (Some(run), Some(data)) => {
                let r = data.round(run.round);
                (run.round + 1, data.rounds(), run.enemy_lp(data), r.shadow)
            }
            // A Story duel: its number against this duelist.
            _ => {
                let n = self.story_foe().and_then(|f| {
                    let (w, l) = save?.story.as_ref()?.record(&f.id);
                    Some(w + l + 1)
                });
                (n.unwrap_or(1), if n.is_some() { 0 } else { 1 }, 8000, false)
            }
        };
        let info = VsInfo {
            opponent: battle.opponent_name.clone(),
            portrait: battle.opponent_portrait.clone(),
            player,
            player_portrait,
            player_card,
            player_lp: run.map_or(8000, |r| r.lp),
            opponent_lp,
            round,
            rounds,
            shadow,
        };
        VsIntro::new(battle, info)
    }

    /// A, Start, B or a click on the VS screen: on to the duel.
    pub(crate) fn skip_versus(&mut self, cx: &mut Context<Self>) {
        if let Screen::Versus(v) = &self.screen
            && v.can_skip()
        {
            self.finish_versus(cx);
        }
    }

    /// Leave the VS screen for its duel.
    pub(crate) fn finish_versus(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.screen, Screen::Versus(_)) {
            return;
        }
        let Screen::Versus(v) = std::mem::replace(&mut self.screen, Screen::Title { error: None }) else { return };
        self.begin_battle(*v.battle, cx);
    }

    /// Put a scenario's duel on screen (`duel_ui scenario --headed`): the
    /// script plays both sides, so nothing acts on its own.
    #[cfg(feature = "scenario")]
    pub(crate) fn show_scenario(&mut self, mut battle: Battle, cx: &mut Context<Self>) -> Result<(), String> {
        if self.renderer.is_none() {
            self.renderer = Some(Renderer::new(&self.paths.skin, &self.paths.img)?);
        }
        if let Some(r) = &mut self.renderer {
            r.preload(crate::runner::all_cards(&battle.duel));
        }
        battle.scripted = true;
        self.begin_battle(battle, cx);
        Ok(())
    }

    /// The scenario duel on screen.
    #[cfg(feature = "scenario")]
    pub(crate) fn scenario_battle(&mut self) -> Option<&mut Battle> {
        self.battle_mut()
    }

    /// Whether the duel screen is still moving: effects playing or cards
    /// flying.
    #[cfg(any(feature = "scenario", feature = "control"))]
    pub(crate) fn scene_busy(&self) -> bool {
        self.animating || matches!(&self.screen, Screen::Battle(b) if b.fx.busy())
    }

    /// Put `battle` on screen and keep it moving.
    pub(crate) fn begin_battle(&mut self, battle: Battle, cx: &mut Context<Self>) {
        self.saved_steps = Some(battle.duel.step_count());
        self.screen = Screen::Battle(Box::new(battle));
        // A new track for every duel, looped until it ends.
        self.audio.restart(Bgm::Duel);
        self._ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(crate::settings::scaled(TICK)).await;
                let running = this
                    .update(cx, |view, cx| {
                        let running = view.battle_mut().map(|b| {
                            b.clock(crate::settings::scaled(TICK), b.pause.is_some());
                            // Paused: the duel waits (but keeps the loop).
                            if b.pause.is_some() {
                                return (true, false);
                            }
                            let before = b.version;
                            let running = b.tick();
                            (running, b.version != before)
                        });
                        view.autosave_battle();
                        if let Some((_, true)) = running {
                            cx.notify();
                        }
                        running.is_some_and(|(r, _)| r)
                    })
                    .unwrap_or(false);
                if !running {
                    break;
                }
            }
        }));
        cx.notify();
    }

    /// Quick-save the duel on screen when it has moved on since the last
    /// write (a finished duel is recorded instead).
    pub(crate) fn autosave_battle(&mut self) {
        let Screen::Battle(b) = &self.screen else { return };
        let steps = b.duel.step_count();
        if b.duel.is_over() || self.saved_steps == Some(steps) || self.no_quicksave {
            return;
        }
        let saved = b.saved();
        if let Some(save) = &mut self.save {
            save.battle = Some(saved);
            self.saved_steps = Some(steps);
            self.write_save();
        }
    }

    /// Rebuild the duel a save was left in.
    pub(crate) fn resume_battle(&mut self, saved: &SavedBattle) -> Result<Battle, String> {
        let db = (*self.card_db()?).clone();
        let ai_path = paths::ai_file();
        let ai = paths::load_ai()?;
        if self.renderer.is_none() {
            self.renderer = Some(Renderer::new(&self.paths.skin, &self.paths.img)?);
        }
        if let Some(r) = &mut self.renderer {
            let rec = &saved.record;
            r.preload(rec.decks.iter().chain(&rec.cfg.extra).flatten().copied());
        }
        self.reward = None;
        let mut battle = Battle::resume(db, saved, ai)?;
        battle.opponent_portrait = self.run_portrait();
        self.set_character(&mut battle);
        let sigils = self.sigil_badges(&battle.duel);
        battle.set_sigils(sigils);
        self.start_log(&mut battle, saved.duel_id.clone(), &ai_path);
        Ok(battle)
    }

    pub(crate) fn new_battle(&mut self) -> Result<Battle, String> {
        let db = self.card_db()?;
        let save = self.save.as_ref().ok_or("no save is open")?;
        if let Some(problem) = save.deck_problem(&db).filter(|_| !self.seeded) {
            return Err(problem);
        }
        let player_deck = save.deck.clone();
        let player_extra = save.extra.clone();
        let db = (*self.card_db()?).clone();
        let ai_path = paths::ai_file();
        let ai = paths::load_ai()?;

        if self.renderer.is_none() {
            self.renderer = Some(Renderer::new(&self.paths.skin, &self.paths.img)?);
        }

        let seed = now_seed();
        let mut decks = [Vec::new(), Vec::new()];
        decks[HUMAN] = player_deck;
        let mut extra: [Vec<CardId>; 2] = Default::default();
        extra[HUMAN] = player_extra;
        let mut starting_lp = None;
        let mut opponent_name = "Opponent".to_string();
        // The run's sigil systems before the duel (Magic Mirror's copy...).
        let data = self.rogue_data();
        if let (Some(save), Ok(data)) = (self.save.as_mut(), data) {
            save.begin_rogue_duel(&db, &data, seed);
        }
        let run = self.save.as_ref().and_then(|s| s.rogue.clone());
        match &run {
            Some(run) => {
                if run.stage != Stage::Ready {
                    return Err("this run has no duel to play now".into());
                }
                let data = self.rogue_data()?;
                let (opp, list) = run.foe(&data);
                decks[AI_SEAT] = rogue::opponent_deck(&db, list);
                extra[AI_SEAT] = rogue::opponent_extra(&db, list);
                // Copycat duels with the opponent's Deck.
                if let Some((main, more)) = run.copied_decks(&db, &data) {
                    decks[HUMAN] = main;
                    extra[HUMAN] = more;
                }
                // The run's LP carry from duel to duel.
                let [mine, theirs] = run.duel_lp(&data);
                let mut lp = [0; 2];
                lp[HUMAN] = mine;
                lp[AI_SEAT] = theirs;
                starting_lp = Some(lp);
                opponent_name = opp.name.clone();
            }
            None => match self.story_foe() {
                // The Story duelist picked on the character select.
                Some(foe) => {
                    decks[AI_SEAT] = rogue::opponent_deck(&db, &foe.deck);
                    extra[AI_SEAT] = rogue::opponent_extra(&db, &foe.deck);
                    opponent_name = foe.name.clone();
                }
                None => {
                    decks[AI_SEAT] = db.random_deck(AI_DECK_SIZE, AI_MAX_COPIES, seed.wrapping_add(1));
                    extra[AI_SEAT] = db.extra_deck_from(db.ids());
                }
            },
        }
        let mut cfg = DuelConfig {
            seed,
            first_player: (seed % 2) as usize,
            max_turns: None,
            starting_lp,
            extra,
            // The run's: `apply_curses`.
            sigils: Default::default(),
            spirits: Default::default(),
        };
        // The run's sigils, and a Shadow Duel's curses.
        if let Some(run) = &run {
            let data = self.rogue_data()?;
            rogue::apply_curses(run, &data, &db, HUMAN, &mut cfg, &mut decks);
            rogue::apply_challenge(run, &data, &db, HUMAN, &mut cfg);
            // Spirit Mode: the coins Treasury counts and pays with.
            if let Some(save) = &self.save {
                save.bring_coins(HUMAN, &mut cfg);
            }
            run.apply_sigil_rules(&data, HUMAN, &mut cfg);
        }
        if let Some(r) = &mut self.renderer {
            r.preload(decks.iter().chain(&cfg.extra).flatten().copied());
        }
        let board = self.seed_board.take();
        self.no_quicksave = board.is_some();
        let (duel, events) = match board {
            Some(build) => (build(db, decks, cfg)?, Vec::new()),
            None => Duel::new(db, decks, cfg).map_err(|e| e.to_string())?,
        };
        #[cfg(feature = "seed")]
        if self.no_quicksave
            && let Some(r) = &mut self.renderer
        {
            r.preload(crate::runner::all_cards(&duel));
        }
        self.reward = None;
        let sigils = self.sigil_badges(&duel);
        let mut battle = Battle::with_sigils(duel, events, ai, opponent_name, sigils);
        battle.seeded = self.seeded;
        self.roll_call(&mut battle);
        battle.opponent_portrait = self.run_portrait();
        self.set_character(&mut battle);
        self.start_log(&mut battle, None, &ai_path);
        // Quick-save from the start: quitting mid-duel resumes it later.
        let quick = !self.no_quicksave;
        if let Some(save) = self.save.as_mut().filter(|_| quick) {
            save.battle = Some(battle.saved());
            if let Some(e) = self.write_save() {
                return Err(e);
            }
        }
        Ok(battle)
    }
}

/// The run's LP after a won duel: carried, and what healed them.
fn lp_note(run: &rogue::RogueRun, db: Option<&CardDb>) -> String {
    let n = group(run.lp.max(0) as u32);
    let mut out = match &run.last_heal {
        Some(h) => {
            let from = group(h.before.max(0) as u32);
            let parts: Vec<String> =
                h.sources.iter().map(|(what, lp)| format!("+{} {what}", group(*lp as u32))).collect();
            let mut line = format!("LP {from} → {n} ({})", parts.join(", "));
            if h.coins > 0 {
                line += &format!(" · {} coins from healing past the limit", h.coins);
            }
            line
        }
        None => format!("LP {n} carried to the next duel"),
    };
    for s in &run.spent_sigils {
        out += &format!(" · {s} saved you and is used up");
    }
    // Collector's Burden's cards, from the beaten opponent's Deck.
    if !run.loot.is_empty() {
        let names: Vec<String> = run.loot.iter().map(|&id| db.and_then(|db| db.get(id)).map_or(id.to_string(), |c| c.name.clone())).collect();
        out += &format!(" · Collector's Burden: {} to your trunk", names.join(", "));
    }
    out
}

/// What the sigil systems did after the duel: Bounty List's objective met
/// or missed, Blank Relic become an Orb (each as " · ..." to add on).
fn systems_note(run: &rogue::RogueRun, data: &rogue::RogueData, had_bounty: bool) -> String {
    let mut out = String::new();
    if let Some((b, met)) = run.last_bounty.as_ref().filter(|_| had_bounty) {
        out += &if *met { format!(" · Bounty met: {} (+{} coins)", b.title, b.reward) } else { format!(" · Bounty missed: {}", b.title) };
    }
    if let Some(id) = &run.blank_became {
        let orb = data.sigil(id).map_or(id.as_str(), |s| s.name.as_str());
        out += &format!(" · Blank Relic became {orb}");
    }
    out
}

/// `n` with thousands separators (8,000).
fn group(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
