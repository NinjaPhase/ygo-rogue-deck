//! Game controllers, read with gilrs on a thread of their own (a `Gilrs` is
//! not `Send`). The thread turns raw input into a few UI events: hot-plug,
//! a direction to move the highlight (D-pad or left stick, with key repeat),
//! scrolling (right stick) and button presses.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, Sender};
use duel_core::plat::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, Gamepad, GamepadId, Gilrs, MappingSource};

/// How far the stick must lean to count as a direction.
const DEADZONE: f32 = 0.5;
/// How far the right stick must lean to scroll.
const SCROLL_DEADZONE: f32 = 0.2;
/// Holding a direction repeats it after this long...
const REPEAT_DELAY: Duration = Duration::from_millis(350);
/// ...then this often.
const REPEAT_EVERY: Duration = Duration::from_millis(110);
const POLL: Duration = Duration::from_millis(8);
/// Sony's USB vendor id: show PlayStation glyphs.
const SONY: u16 = 0x054c;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Buttons the UI uses, by position (A = bottom face button, B = right,
/// X = left, Y = top), plus the D-pad for the controls ribbon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PadButton {
    A,
    B,
    X,
    Y,
    Start,
    /// Select / View / Back (Xbox), Share / Create (PlayStation).
    Select,
    Dpad,
    /// The shoulder buttons (LB / RB, L1 / R1).
    Lb,
    Rb,
    /// The triggers (LT / RT, L2 / R2).
    Lt,
    Rt,
}

impl PadButton {
    /// The glyph's file name (under `assets/img/gamepad/<xbox|ps>/`).
    pub fn glyph(self) -> &'static str {
        match self {
            PadButton::A => "a.svg",
            PadButton::B => "b.svg",
            PadButton::X => "x.svg",
            PadButton::Y => "y.svg",
            PadButton::Start => "start.svg",
            PadButton::Select => "select.svg",
            PadButton::Dpad => "dpad.svg",
            PadButton::Lb => "lb.svg",
            PadButton::Rb => "rb.svg",
            PadButton::Lt => "lt.svg",
            PadButton::Rt => "rt.svg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PadEvent {
    Connected { sony: bool },
    /// A controller went away; `any_left` if another is still plugged in.
    Disconnected { any_left: bool },
    Nav(Dir),
    Press(PadButton),
    /// A button let go (for press-and-hold controls).
    Release(PadButton),
    /// The right stick is held up (positive) or down (negative), sent
    /// every poll while it leans past its deadzone.
    Scroll(f32),
}

/// Log a line about controller input to stderr, as `[gamepad +1.234s] ...`.
macro_rules! log {
    ($($t:tt)*) => {
        eprintln!("[gamepad +{:.3}s] {}", $crate::gamepad::since_start(), format_args!($($t)*))
    };
}
pub(crate) use log;

/// Seconds since the first log line (stable timestamps across threads).
pub fn since_start() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Start reading controllers. The thread ends when the receiver is dropped,
/// or at once if no controller backend is available.
pub fn spawn() -> Receiver<PadEvent> {
    let (tx, rx) = mpsc::channel();
    // In a browser there is only the page's thread: read between frames.
    #[cfg(target_family = "wasm")]
    let spawned: std::io::Result<()> = {
        wasm_bindgen_futures::spawn_local(run(tx));
        Ok(())
    };
    #[cfg(not(target_family = "wasm"))]
    let spawned = std::thread::Builder::new()
        .name("gamepad".into())
        .spawn(move || pollster::block_on(run(tx)));
    #[cfg(windows)]
    crate::wgi_probe::spawn();
    match spawned {
        Ok(_) => log!("input thread started"),
        Err(e) => log!("could not start the input thread: {e}"),
    }
    rx
}

/// One line describing a controller: what it is and how gilrs maps it.
fn describe(id: GamepadId, pad: &Gamepad<'_>) -> String {
    let hex = |v: Option<u16>| v.map_or_else(|| "????".to_string(), |v| format!("{v:04x}"));
    let uuid: String = pad.uuid().iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "#{id} \"{}\" (os name \"{}\", map name {:?}) vendor {} product {} uuid {uuid} mapping {:?} power {:?} connected {}",
        pad.name(),
        pad.os_name(),
        pad.map_name(),
        hex(pad.vendor_id()),
        hex(pad.product_id()),
        pad.mapping_source(),
        pad.power_info(),
        pad.is_connected(),
    )
}

/// Wait for the next look at the controllers.
async fn pause() {
    #[cfg(target_family = "wasm")]
    duel_core::plat::web::sleep(POLL.as_millis() as i32).await;
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(POLL);
}

async fn run(tx: Sender<PadEvent>) {
    log!("opening controller backend (gilrs 0.11, {})", if cfg!(windows) { "Windows.Gaming.Input" } else { "native" });
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(gilrs::Error::NotImplemented(_)) => {
            log!("controllers are not supported on this platform; gamepad input is off");
            return;
        }
        Err(e) => {
            log!("controllers unavailable: {e}; gamepad input is off");
            return;
        }
    };
    let pads: Vec<String> = gilrs.gamepads().map(|(id, g)| describe(id, &g)).collect();
    if pads.is_empty() {
        log!("backend ready; no controllers found yet (waiting for one to connect)");
    } else {
        log!("backend ready; {} controller(s) found:", pads.len());
        for p in &pads {
            log!("  {p}");
        }
    }
    // Controllers plugged in before the game started.
    if let Some((_, pad)) = gilrs.gamepads().find(|(_, g)| g.is_connected()) {
        let sony = pad.vendor_id() == Some(SONY);
        if !send(&tx, PadEvent::Connected { sony }) {
            return;
        }
    }
    let mut held = Held::default();
    let mut repeat = Repeat::default();
    // Which side of the deadzone each axis was last on, to log crossings only.
    let mut axis_side: HashMap<(GamepadId, Axis, u32), i8> = HashMap::new();
    let mut events_seen: u64 = 0;
    let mut nudged = false;
    loop {
        while let Some(ev) = gilrs.next_event() {
            if !matches!(ev.event, EventType::Connected | EventType::Disconnected) {
                events_seen += 1;
            }
            let out = match ev.event {
                EventType::Connected => {
                    let pad = gilrs.gamepad(ev.id);
                    log!("connected: {}", describe(ev.id, &pad));
                    if pad.mapping_source() == MappingSource::None {
                        log!("  warning: no mapping for this controller; its buttons will arrive as Unknown");
                    }
                    let sony = pad.vendor_id() == Some(SONY);
                    Some(PadEvent::Connected { sony })
                }
                EventType::Disconnected => {
                    held = Held::default();
                    let any_left = gilrs.gamepads().any(|(id, g)| id != ev.id && g.is_connected());
                    log!("disconnected: #{} (another still connected: {any_left})", ev.id);
                    Some(PadEvent::Disconnected { any_left })
                }
                EventType::ButtonPressed(b, code) => {
                    held.button(b, true);
                    let mapped = button(b);
                    let dpad = matches!(b, Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight);
                    log!(
                        "#{} pressed {b:?} (code {code}) -> {}",
                        ev.id,
                        match (mapped, dpad) {
                            (Some(m), _) => format!("{m:?}"),
                            (None, true) => "move".to_string(),
                            (None, false) => "unused".to_string(),
                        }
                    );
                    mapped.map(PadEvent::Press)
                }
                EventType::ButtonReleased(b, code) => {
                    held.button(b, false);
                    log!("#{} released {b:?} (code {code})", ev.id);
                    button(b).map(PadEvent::Release)
                }
                EventType::AxisChanged(a, v, code) => {
                    held.axis(a, v);
                    let side = if v > DEADZONE { 1 } else if v < -DEADZONE { -1 } else { 0 };
                    let key = (ev.id, a, code.into_u32());
                    if axis_side.insert(key, side).unwrap_or(0) != side {
                        log!("#{} axis {a:?} (code {code}) = {v:.2}", ev.id);
                    }
                    None
                }
                EventType::ButtonRepeated(..) | EventType::ButtonChanged(..) | EventType::Dropped => None,
                other => {
                    log!("#{} {other:?}", ev.id);
                    None
                }
            };
            if let Some(out) = out
                && !send(&tx, out)
            {
                return;
            }
        }
        if !nudged && events_seen == 0 && since_start() > 5.0 {
            nudged = true;
            let n = gilrs.gamepads().count();
            log!(
                "no button or stick input received in 5s ({n} controller(s) known). The game window must have focus; \
                 Bluetooth controllers must be paired and connected in Windows settings."
            );
            if gilrs.gamepads().any(|(_, g)| g.vendor_id() == Some(SONY)) {
                log!(
                    "  PlayStation controller: if Steam is running with PlayStation Configuration Support, it switches \
                     the controller (over Bluetooth) to a report mode Windows can't read. Quit Steam or turn that \
                     setting off, then turn the controller off and on again."
                );
            }
        }
        if held.right_y.abs() > SCROLL_DEADZONE && !send(&tx, PadEvent::Scroll(held.right_y)) {
            return;
        }
        if let Some(dir) = repeat.tick(held.dir(), Instant::now()) {
            log!("move {dir:?}");
            if !send(&tx, PadEvent::Nav(dir)) {
                return;
            }
        }
        pause().await;
    }
}

/// Send to the UI; false (and the thread should end) once the UI is gone.
fn send(tx: &Sender<PadEvent>, ev: PadEvent) -> bool {
    let ok = tx.send(ev).is_ok();
    if !ok {
        log!("UI closed; input thread stopping");
    }
    ok
}

fn button(b: Button) -> Option<PadButton> {
    Some(match b {
        Button::South => PadButton::A,
        Button::East => PadButton::B,
        Button::West => PadButton::X,
        Button::North => PadButton::Y,
        Button::Start => PadButton::Start,
        Button::Select => PadButton::Select,
        // gilrs calls the bumpers triggers (the triggers are `*Trigger2`).
        Button::LeftTrigger => PadButton::Lb,
        Button::RightTrigger => PadButton::Rb,
        Button::LeftTrigger2 => PadButton::Lt,
        Button::RightTrigger2 => PadButton::Rt,
        _ => return None,
    })
}

/// What is held down now, as far as directions go.
#[derive(Debug, Default)]
struct Held {
    /// D-pad up, down, left, right.
    dpad: [bool; 4],
    /// D-pad reported as axes by some backends.
    dpad_axis: (f32, f32),
    stick: (f32, f32),
    /// The right stick's y (up is positive), for scrolling.
    right_y: f32,
}

impl Held {
    fn button(&mut self, b: Button, down: bool) {
        let i = match b {
            Button::DPadUp => 0,
            Button::DPadDown => 1,
            Button::DPadLeft => 2,
            Button::DPadRight => 3,
            _ => return,
        };
        self.dpad[i] = down;
    }

    fn axis(&mut self, a: Axis, v: f32) {
        match a {
            Axis::LeftStickX => self.stick.0 = v,
            Axis::LeftStickY => self.stick.1 = v,
            Axis::DPadX => self.dpad_axis.0 = v,
            Axis::DPadY => self.dpad_axis.1 = v,
            Axis::RightStickY => self.right_y = v,
            _ => {}
        }
    }

    /// The direction held: the D-pad first, then the stick (y is up).
    fn dir(&self) -> Option<Dir> {
        let [up, down, left, right] = self.dpad;
        if up != down {
            return Some(if up { Dir::Up } else { Dir::Down });
        }
        if left != right {
            return Some(if left { Dir::Left } else { Dir::Right });
        }
        axis_dir(self.dpad_axis).or_else(|| axis_dir(self.stick))
    }
}

fn axis_dir((x, y): (f32, f32)) -> Option<Dir> {
    if x.abs().max(y.abs()) < DEADZONE {
        return None;
    }
    Some(if x.abs() > y.abs() {
        if x > 0.0 { Dir::Right } else { Dir::Left }
    } else if y > 0.0 {
        Dir::Up
    } else {
        Dir::Down
    })
}

/// Key repeat for a held direction.
#[derive(Debug, Default)]
struct Repeat {
    held: Option<Dir>,
    next: Option<Instant>,
}

impl Repeat {
    /// The direction to send now, if any, given what is held at `now`.
    fn tick(&mut self, dir: Option<Dir>, now: Instant) -> Option<Dir> {
        if dir != self.held {
            self.held = dir;
            self.next = dir.map(|_| now + REPEAT_DELAY);
            return dir;
        }
        match (dir, self.next) {
            (Some(d), Some(at)) if now >= at => {
                self.next = Some(at + REPEAT_EVERY);
                Some(d)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumpers_are_mapped() {
        assert_eq!(button(Button::LeftTrigger), Some(PadButton::Lb));
        assert_eq!(button(Button::RightTrigger), Some(PadButton::Rb));
        assert_eq!(button(Button::LeftTrigger2), Some(PadButton::Lt));
        assert_eq!(button(Button::RightTrigger2), Some(PadButton::Rt));
    }

    #[test]
    fn stick_needs_deadzone_and_picks_major_axis() {
        assert_eq!(axis_dir((0.3, -0.2)), None);
        assert_eq!(axis_dir((0.8, 0.3)), Some(Dir::Right));
        assert_eq!(axis_dir((-0.2, 0.9)), Some(Dir::Up));
        assert_eq!(axis_dir((0.1, -0.7)), Some(Dir::Down));
    }

    #[test]
    fn dpad_beats_stick() {
        let mut h = Held::default();
        h.axis(Axis::LeftStickX, 1.0);
        assert_eq!(h.dir(), Some(Dir::Right));
        h.button(Button::DPadUp, true);
        assert_eq!(h.dir(), Some(Dir::Up));
        h.button(Button::DPadUp, false);
        assert_eq!(h.dir(), Some(Dir::Right));
    }

    #[test]
    fn repeat_fires_on_press_then_after_delay() {
        let t0 = Instant::now();
        let mut r = Repeat::default();
        assert_eq!(r.tick(Some(Dir::Left), t0), Some(Dir::Left));
        assert_eq!(r.tick(Some(Dir::Left), t0 + Duration::from_millis(100)), None);
        assert_eq!(r.tick(Some(Dir::Left), t0 + REPEAT_DELAY), Some(Dir::Left));
        assert_eq!(r.tick(Some(Dir::Left), t0 + REPEAT_DELAY + Duration::from_millis(50)), None);
        assert_eq!(r.tick(Some(Dir::Left), t0 + REPEAT_DELAY + REPEAT_EVERY), Some(Dir::Left));
        assert_eq!(r.tick(None, t0 + Duration::from_secs(2)), None);
        assert_eq!(r.tick(Some(Dir::Up), t0 + Duration::from_secs(3)), Some(Dir::Up));
    }
}
