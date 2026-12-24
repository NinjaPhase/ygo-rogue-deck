//! Writes a duel log as the duel is played.

use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use crate::plat::fs::{self, File};
use crate::plat::time::{Duration, Instant};

use super::describe::{describe_action, describe_actions, describe_event, describe_prompt};
use super::{Actor, Decision, Header, Line, ResultLine, Snapshot, StepLine, StepTiming};
use crate::state::DuelResult;
use crate::{Action, Duel, Event};

enum Sink {
    File { file: BufWriter<File>, path: PathBuf },
    Memory(Vec<String>),
}

/// Records one duel. Call [`Recorder::before`] with the action about to be
/// taken, apply it, then [`Recorder::after`] with what happened; once the
/// duel is over, [`Recorder::finish`].
pub struct Recorder {
    sink: Sink,
    duel_id: String,
    n: u32,
    started: Instant,
    last: Instant,
    last_turn: u32,
    finished: bool,
    /// Sending the log as it is written.
    #[cfg(feature = "upload")]
    live: Option<super::live::Live>,
}

/// A step that has been decided but not yet applied.
pub struct Pending {
    line: StepLine,
    /// When [`Recorder::before`] started, and when it was done (the engine
    /// applies the action from then until [`Recorder::after`]).
    logging: Instant,
    logged: Instant,
    think: Option<Duration>,
    stall: Option<Duration>,
}

impl Pending {
    /// The AI took `d` to choose this action.
    pub fn thought(mut self, d: Duration) -> Self {
        self.think = Some(d);
        self
    }

    /// The game's loop was held up for at most `d` since the previous step.
    pub fn stalled(mut self, d: Duration) -> Self {
        self.stall = Some(d);
        self
    }
}

fn ms(d: Duration) -> u64 {
    d.as_millis() as u64
}

impl Recorder {
    /// Append to `dir/<duel_id>.jsonl` (created if needed), starting with
    /// `header`. A resumed duel continues its file: `n` carries on from
    /// the steps already there.
    pub fn to_dir(mut header: Header, dir: &Path) -> std::io::Result<Self> {
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("{}.jsonl", header.duel_id));
        let (segment, n) = match fs::read_to_string(&path) {
            Ok(text) => {
                let lines = super::parse(&text);
                let headers = lines.iter().filter(|l| matches!(l, Line::Header(_))).count() as u32;
                let steps = lines.iter().filter(|l| matches!(l, Line::Step(_))).count() as u32;
                (headers, steps)
            }
            Err(_) => (0, 0),
        };
        header.segment = segment;
        let file = crate::plat::append(&path)?;
        let mut r = Self::new(Sink::File { file: BufWriter::new(file), path }, &header);
        r.n = n;
        r.write(&Line::Header(header));
        r.flush();
        Ok(r)
    }

    /// Keep the lines in memory ([`Recorder::lines`]), for tests.
    pub fn in_memory(header: Header) -> Self {
        let mut r = Self::new(Sink::Memory(Vec::new()), &header);
        r.write(&Line::Header(header));
        r
    }

    fn new(sink: Sink, header: &Header) -> Self {
        let now = Instant::now();
        Self {
            sink,
            duel_id: header.duel_id.clone(),
            n: 0,
            started: now,
            last: now,
            last_turn: 0,
            finished: false,
            #[cfg(feature = "upload")]
            live: None,
        }
    }

    pub fn duel_id(&self) -> &str {
        &self.duel_id
    }

    /// Where the log is written (`None` in memory).
    pub fn path(&self) -> Option<&Path> {
        match &self.sink {
            Sink::File { path, .. } => Some(path),
            Sink::Memory(_) => None,
        }
    }

    /// Send the log as it is written from here on, with what there is of it
    /// already, as the settings file `telemetry_file` says (see
    /// [`super::live`]).
    #[cfg(feature = "upload")]
    pub fn go_live(&mut self, telemetry_file: PathBuf) {
        self.flush();
        let lines = match &self.sink {
            Sink::Memory(v) => v.clone(),
            Sink::File { path, .. } => {
                fs::read_to_string(path).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect()
            }
        };
        self.live = Some(super::live::Live::start(telemetry_file, &lines));
    }

    /// Stop sending it at once, whatever hasn't gone yet.
    #[cfg(feature = "upload")]
    pub fn cut_live(&mut self) {
        if let Some(live) = self.live.take() {
            live.cut();
        }
    }

    /// The lines written so far, in memory mode.
    pub fn lines(&self) -> &[String] {
        match &self.sink {
            Sink::Memory(v) => v,
            Sink::File { .. } => &[],
        }
    }

    /// `actor` is about to do `action` in `duel` (decided with `decision`).
    pub fn before(&self, duel: &Duel, action: &Action, actor: Actor, decision: Option<Decision>) -> Pending {
        let logging = Instant::now();
        let legal = duel.legal_actions();
        let prompt = duel.prompt();
        Pending {
            line: StepLine {
                n: self.n,
                turn: duel.turn,
                phase: duel.phase.label().to_string(),
                player: prompt.player,
                actor,
                prompt: describe_prompt(duel),
                chosen: legal.iter().position(|a| a == action),
                legal: describe_actions(duel, &legal),
                action: describe_action(duel, action),
                raw: action.clone(),
                decision,
                before: Snapshot::of(duel),
                after: Snapshot::default(),
                events: Vec::new(),
                ms: self.last.elapsed().as_millis() as u64,
                at: Some(super::utc_now_ms()),
                timing: None,
            },
            logging,
            logged: Instant::now(),
            think: None,
            stall: None,
        }
    }

    /// The pending step was applied: `duel` is the result, `events` what
    /// happened.
    pub fn after(&mut self, p: Pending, duel: &Duel, events: &[Event]) {
        let applied = Instant::now();
        let mut line = p.line;
        line.after = Snapshot::of(duel);
        line.events = events.iter().map(|e| describe_event(duel, e)).collect();
        line.timing = Some(StepTiming {
            think_ms: p.think.map(ms),
            apply_ms: ms(applied - p.logged),
            log_ms: ms(p.logged - p.logging) + ms(applied.elapsed()),
            stall_ms: p.stall.map(ms),
        });
        self.n += 1;
        self.last = Instant::now();
        let new_turn = duel.turn != self.last_turn;
        self.last_turn = duel.turn;
        self.write(&Line::Step(Box::new(line)));
        if new_turn {
            self.flush();
        }
    }

    /// The duel is over: write the result. Does nothing if it is not over
    /// or the result was already written.
    pub fn finish(&mut self, duel: &Duel) {
        let Some(result) = duel.result else { return };
        if self.finished {
            return;
        }
        self.finished = true;
        let (winner, reason) = match result {
            DuelResult::Win { winner, reason } => (Some(winner), format!("{reason:?}")),
            DuelResult::Draw => (None, "Draw".to_string()),
        };
        let line = ResultLine {
            winner,
            reason,
            turns: duel.turn,
            steps: self.n,
            lp: [duel.players[0].lp, duel.players[1].lp],
            duration_ms: self.started.elapsed().as_millis() as u64,
        };
        self.write(&Line::Result(line));
        self.flush();
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    fn write(&mut self, line: &Line) {
        let Ok(text) = serde_json::to_string(line) else { return };
        #[cfg(feature = "upload")]
        if let Some(live) = &self.live {
            live.line(&text);
        }
        match &mut self.sink {
            // A log is never worth stopping the game for.
            Sink::File { file, .. } => {
                let _ = writeln!(file, "{text}");
            }
            Sink::Memory(v) => v.push(text),
        }
    }

    pub fn flush(&mut self) {
        if let Sink::File { file, .. } = &mut self.sink {
            let _ = file.flush();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.flush();
    }
}
