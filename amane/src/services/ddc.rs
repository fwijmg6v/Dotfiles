//! Backlight of the external monitors over DDC/CI, for the control center's
//! Display card (eww `defpoll displays`, every 60 s).
//!
//! ddcutil takes seconds, so `new()` (which runs on the drawing thread) only
//! returns the hardcoded monitors at 50%, like eww's :initial, and `listen()`
//! queries the real values on this service's own thread right away and then
//! every minute. Moving a slider updates the value here at once (smooth slider)
//! and hands the write to `scripts/brightness set`, which coalesces fast drags.

use std::thread;
use std::time::Duration;

use amane::Service;

use crate::parse::{self, Display};
use crate::ui;

/// Monitors that speak DDC/CI; keep in sync with `displays()` in scripts/brightness.
const INITIAL: &[(&str, u32, &str)] = &[
    ("HDMI-A-1", 5, "MB16QHG"),
    ("DP-1", 6, "PG27QRT1B"),
    ("DP-2", 8, "PA278CV"),
];

pub struct Ddc {
    pub displays: Vec<Display>,
}

impl Service for Ddc {
    fn new() -> Self {
        let displays = INITIAL
            .iter()
            .map(|&(name, bus, model)| Display {
                name: name.to_owned(),
                bus,
                model: model.to_owned(),
                value: 50,
                max: 100,
            })
            .collect();
        Self { displays }
    }

    fn listen() {
        let script = ui::scripts_dir().join("brightness");
        let command = format!("'{}' get", script.display());
        loop {
            let displays = parse::displays(&amane::output(&command));
            if Self::read().displays != displays {
                Self::write().displays = displays;
            }
            thread::sleep(Duration::from_secs(60));
        }
    }
}

/// Sets `bus` to `fraction` (0..=1) of its maximum: shown at once, written by
/// the script in the background.
pub fn set(bus: u32, fraction: f32) {
    let mut ddc = Ddc::write();
    let Some(display) = ddc.displays.iter_mut().find(|d| d.bus == bus) else {
        return;
    };
    let value = (fraction.clamp(0.0, 1.0) * display.max as f32).round() as u32;
    if display.value == value {
        return;
    }
    display.value = value;
    drop(ddc);
    let script = ui::scripts_dir().join("brightness");
    amane::spawn(&format!("'{}' set {bus} {value}", script.display()));
}
