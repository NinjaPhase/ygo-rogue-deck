//! Diagnostics: reads controllers straight from Windows.Gaming.Input for a
//! short while at startup and logs what Windows reports, to tell a device
//! that sends nothing apart from input gilrs drops (gilrs skips readings
//! whose timestamp did not change).

use std::time::{Duration, Instant};

use windows::Gaming::Input::{GameControllerSwitchPosition, Gamepad, RawGameController};

use crate::gamepad::log;

const RUN_FOR: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(16);
const SUMMARY_EVERY: Duration = Duration::from_secs(2);

/// Start the probe on its own thread.
pub fn spawn() {
    let _ = std::thread::Builder::new().name("wgi-probe".into()).spawn(|| {
        if let Err(e) = run() {
            log!("probe: Windows.Gaming.Input error: {e}");
        }
    });
}

struct Pad {
    ctrl: RawGameController,
    name: String,
    buttons: Vec<bool>,
    switches: Vec<GameControllerSwitchPosition>,
    axes: Vec<f64>,
    /// Axis values at the start, to log movement away from rest.
    rest: Vec<f64>,
    time: u64,
    /// Readings with a new timestamp / with changed values, since the last summary.
    new_time: u32,
    changed: u32,
}

fn run() -> windows::core::Result<()> {
    log!("probe: reading Windows.Gaming.Input directly for {}s (press buttons now)", RUN_FOR.as_secs());
    let start = Instant::now();
    let mut pads: Vec<Pad> = Vec::new();
    let mut last_summary = Instant::now();
    while start.elapsed() < RUN_FOR {
        // Pick up controllers as Windows lists them.
        let list = RawGameController::RawGameControllers()?;
        for i in 0..list.Size()? {
            let ctrl = list.GetAt(i)?;
            let id = ctrl.NonRoamableId()?.to_string();
            if pads.iter().any(|p| p.ctrl.NonRoamableId().map(|x| x.to_string()) == Ok(id.clone())) {
                continue;
            }
            let (nb, ns, na) = (ctrl.ButtonCount()? as usize, ctrl.SwitchCount()? as usize, ctrl.AxisCount()? as usize);
            let name = ctrl.DisplayName().map(|s| s.to_string()).unwrap_or_default();
            let as_gamepad = Gamepad::FromGameController(&ctrl).is_ok();
            log!(
                "probe: controller \"{name}\" vendor {:04x} product {:04x} wireless {:?} buttons {nb} switches {ns} axes {na} \
                 also a WGI Gamepad: {as_gamepad}",
                ctrl.HardwareVendorId()?,
                ctrl.HardwareProductId()?,
                ctrl.IsWireless().ok(),
            );
            let mut pad = Pad {
                ctrl,
                name,
                buttons: vec![false; nb],
                switches: vec![GameControllerSwitchPosition::default(); ns],
                axes: vec![0.0; na],
                rest: vec![],
                time: 0,
                new_time: 0,
                changed: 0,
            };
            pad.time = pad.ctrl.GetCurrentReading(&mut pad.buttons, &mut pad.switches, &mut pad.axes)?;
            pad.rest = pad.axes.clone();
            log!("probe:   first reading: timestamp {} axes {:?}", pad.time, round(&pad.axes));
            pads.push(pad);
        }
        if list.Size()? == 0 && pads.is_empty() && start.elapsed() < POLL * 2 {
            log!("probe: Windows lists no raw game controllers");
        }

        for pad in &mut pads {
            let (old_b, old_s, old_a) = (pad.buttons.clone(), pad.switches.clone(), pad.axes.clone());
            let t = match pad.ctrl.GetCurrentReading(&mut pad.buttons, &mut pad.switches, &mut pad.axes) {
                Ok(t) => t,
                Err(e) => {
                    log!("probe: \"{}\" reading failed: {e}", pad.name);
                    continue;
                }
            };
            if t != pad.time {
                pad.new_time += 1;
            }
            let values_changed = old_b != pad.buttons || old_s != pad.switches || axes_moved(&old_a, &pad.axes);
            if values_changed {
                pad.changed += 1;
                let pressed: Vec<usize> = pad.buttons.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect();
                let switches: Vec<i32> = pad.switches.iter().map(|s| s.0).collect();
                let moved: Vec<String> = pad
                    .axes
                    .iter()
                    .zip(&pad.rest)
                    .enumerate()
                    .filter(|(_, (a, r))| (*a - *r).abs() > 0.25)
                    .map(|(i, (a, _))| format!("{i}={a:.2}"))
                    .collect();
                log!(
                    "probe: \"{}\" input: buttons held {pressed:?} switches {switches:?} axes moved [{}] (timestamp {}changed)",
                    pad.name,
                    moved.join(", "),
                    if t == pad.time { "NOT " } else { "" }
                );
            }
            pad.time = t;
        }

        if last_summary.elapsed() >= SUMMARY_EVERY {
            last_summary = Instant::now();
            for pad in &mut pads {
                log!(
                    "probe: \"{}\" last {}s: {} new timestamps, {} readings with changed values",
                    pad.name,
                    SUMMARY_EVERY.as_secs(),
                    pad.new_time,
                    pad.changed
                );
                pad.new_time = 0;
                pad.changed = 0;
            }
        }
        std::thread::sleep(POLL);
    }
    log!("probe: done");
    Ok(())
}

fn axes_moved(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).any(|(x, y)| (x - y).abs() > 0.05)
}

fn round(v: &[f64]) -> Vec<f64> {
    v.iter().map(|x| (x * 100.0).round() / 100.0).collect()
}
