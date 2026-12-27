//! A light profiler: named spans timed into per-frame totals, for the UI's
//! overlay (F3) and its saved report (F4). Off, a span costs one atomic
//! load; on, a lock and a map update as it ends.
//!
//! ```ignore
//! let _s = duel_core::prof::span("duel.apply");
//! ...
//! duel_core::prof::end_frame(); // once a frame, by the UI
//! ```
//!
//! Spans nest: an outer span's time includes its inner ones' (inclusive
//! times). Frames are what the caller of [`end_frame`] says they are (the
//! UI: one window frame). The last [`FRAMES`] frames are kept, and the
//! slowest [`HITCHES`] frames since profiling started, with what took
//! their time.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::plat::time::{Duration, Instant};

/// Frames kept for the averages.
pub const FRAMES: usize = 240;
/// Slowest frames kept, with their spans.
pub const HITCHES: usize = 12;

static ON: AtomicBool = AtomicBool::new(false);
static STATE: Mutex<Option<State>> = Mutex::new(None);

/// One span name's time within a frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stat {
    pub calls: u32,
    pub total: Duration,
    /// Its slowest single call.
    pub max: Duration,
}

/// A frame: when it ended, how long since the frame before, and its spans.
#[derive(Debug, Clone, Default)]
pub struct Frame {
    pub interval: Duration,
    pub spans: Vec<(&'static str, Stat)>,
}

impl Frame {
    /// The time of span `name` in it.
    pub fn time(&self, name: &str) -> Duration {
        self.spans.iter().find(|(n, _)| *n == name).map_or(Duration::ZERO, |(_, s)| s.total)
    }
}

#[derive(Default)]
struct State {
    current: HashMap<&'static str, Stat>,
    frames: VecDeque<Frame>,
    /// The slowest frames by `frame_span`'s time: (its time, the frame).
    hitches: Vec<(Duration, Frame)>,
    last_end: Option<Instant>,
    since: Option<Instant>,
}

/// The span whose time is a frame's own work (for hitches): the UI's
/// whole render.
pub const FRAME_SPAN: &str = "frame";

/// Whether spans are being timed.
pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Start or stop timing. Starting clears what was gathered before.
pub fn set_enabled(on: bool) {
    if on && !enabled() {
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(State { since: Some(Instant::now()), ..Default::default() });
    }
    ON.store(on, Ordering::Relaxed);
}

/// A timed span, ended when dropped.
#[must_use = "a span times until it is dropped: bind it (`let _s = span(...)`)"]
pub struct Span(Option<(&'static str, Instant)>);

/// Time from now until the returned span is dropped, under `name`.
pub fn span(name: &'static str) -> Span {
    Span(enabled().then(|| (name, Instant::now())))
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some((name, start)) = self.0.take() {
            record(name, start.elapsed());
        }
    }
}

/// Add `took` to `name` in the current frame.
pub fn record(name: &'static str, took: Duration) {
    if !enabled() {
        return;
    }
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_mut() else { return };
    let s = st.current.entry(name).or_default();
    s.calls += 1;
    s.total += took;
    s.max = s.max.max(took);
}

/// The frame is over: its spans are kept, and the next frame starts.
pub fn end_frame() {
    if !enabled() {
        return;
    }
    let now = Instant::now();
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_mut() else { return };
    let mut spans: Vec<(&'static str, Stat)> = st.current.drain().collect();
    spans.sort_by(|a, b| b.1.total.cmp(&a.1.total));
    let frame = Frame { interval: st.last_end.map_or(Duration::ZERO, |t| now - t), spans };
    st.last_end = Some(now);
    let work = frame.time(FRAME_SPAN);
    if st.hitches.len() < HITCHES || st.hitches.last().is_some_and(|(t, _)| work > *t) {
        st.hitches.push((work, frame.clone()));
        st.hitches.sort_by(|a, b| b.0.cmp(&a.0));
        st.hitches.truncate(HITCHES);
    }
    st.frames.push_back(frame);
    while st.frames.len() > FRAMES {
        st.frames.pop_front();
    }
}

/// One span name over the frames kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: &'static str,
    /// Calls per frame, on average.
    pub calls: f64,
    /// Time per frame, on average.
    pub avg: Duration,
    /// Its most in one frame.
    pub worst_frame: Duration,
    /// Its slowest single call.
    pub max: Duration,
}

/// What the frames kept add up to.
#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub frames: usize,
    /// The frame span's time: average, 95th percentile, most.
    pub work: [Duration; 3],
    /// Time between frames, average (only frames drawn back to back count:
    /// an idle window draws none).
    pub interval: Duration,
    /// Every span, most time per frame first.
    pub rows: Vec<Row>,
    /// The slowest frames, slowest first: (their work, their top spans).
    pub hitches: Vec<(Duration, Vec<(&'static str, Stat)>)>,
    /// How long it has been profiling.
    pub running: Duration,
}

/// The frames kept, summed up.
pub fn summary() -> Summary {
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_ref() else { return Summary::default() };
    let n = st.frames.len();
    if n == 0 {
        return Summary { running: st.since.map_or(Duration::ZERO, |t| t.elapsed()), ..Default::default() };
    }
    let mut work: Vec<Duration> = st.frames.iter().map(|f| f.time(FRAME_SPAN)).collect();
    work.sort();
    let avg_work = work.iter().sum::<Duration>() / n as u32;
    // Back to back: frames within a quarter second of the one before.
    let busy: Vec<Duration> = st.frames.iter().map(|f| f.interval).filter(|d| !d.is_zero() && *d < Duration::from_millis(250)).collect();
    let interval = if busy.is_empty() { Duration::ZERO } else { busy.iter().sum::<Duration>() / busy.len() as u32 };
    let mut by: HashMap<&'static str, (u64, Duration, Duration, Duration)> = HashMap::new();
    for f in &st.frames {
        for (name, s) in &f.spans {
            let e = by.entry(name).or_default();
            e.0 += s.calls as u64;
            e.1 += s.total;
            e.2 = e.2.max(s.total);
            e.3 = e.3.max(s.max);
        }
    }
    let mut rows: Vec<Row> = by
        .into_iter()
        .map(|(name, (calls, total, worst, max))| Row { name, calls: calls as f64 / n as f64, avg: total / n as u32, worst_frame: worst, max })
        .collect();
    rows.sort_by(|a, b| b.avg.cmp(&a.avg).then(a.name.cmp(b.name)));
    Summary {
        frames: n,
        work: [avg_work, work[(n * 95 / 100).min(n - 1)], work[n - 1]],
        interval,
        rows,
        hitches: st.hitches.iter().map(|(t, f)| (*t, f.spans.iter().take(8).copied().collect())).collect(),
        running: st.since.map_or(Duration::ZERO, |t| t.elapsed()),
    }
}

fn ms(d: Duration) -> String {
    format!("{:.2}", d.as_secs_f64() * 1000.0)
}

impl Summary {
    /// The report as text (the overlay's lines, and the saved file).
    pub fn text(&self, rows: usize) -> String {
        let mut out = String::new();
        let fps = if self.interval.is_zero() { 0.0 } else { 1.0 / self.interval.as_secs_f64() };
        out.push_str(&format!(
            "{} frames  frame work avg {} / p95 {} / max {} ms  {:.0} fps (while animating)\n",
            self.frames,
            ms(self.work[0]),
            ms(self.work[1]),
            ms(self.work[2]),
            fps
        ));
        out.push_str(&format!("{:<28} {:>7} {:>9} {:>11} {:>9}\n", "span", "calls/f", "ms/frame", "worst frame", "max call"));
        for r in self.rows.iter().take(rows) {
            out.push_str(&format!("{:<28} {:>7.1} {:>9} {:>11} {:>9}\n", r.name, r.calls, ms(r.avg), ms(r.worst_frame), ms(r.max)));
        }
        out
    }

    /// The full report: every span, then the slowest frames.
    pub fn report(&self) -> String {
        let mut out = format!("Profile over the last {} frames ({:.0} s profiling)\n\n", self.frames, self.running.as_secs_f64());
        out.push_str(&self.text(usize::MAX));
        out.push_str("\nSlowest frames (frame work, then its spans: total ms, calls):\n");
        for (t, spans) in &self.hitches {
            out.push_str(&format!("  {} ms:", ms(*t)));
            for (name, s) in spans {
                out.push_str(&format!("  {name} {} ({}x)", ms(s.total), s.calls));
            }
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_add_up_per_frame() {
        set_enabled(true);
        record("a", Duration::from_millis(2));
        record("a", Duration::from_millis(3));
        record(FRAME_SPAN, Duration::from_millis(10));
        end_frame();
        let s = summary();
        let a = s.rows.iter().find(|r| r.name == "a").unwrap();
        assert_eq!((a.calls, a.avg, a.max), (2.0, Duration::from_millis(5), Duration::from_millis(3)));
        assert_eq!(s.work[2], Duration::from_millis(10));
        set_enabled(false);
    }
}
