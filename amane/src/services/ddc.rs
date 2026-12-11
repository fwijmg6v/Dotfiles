//! Backlight of the external monitors over DDC/CI, for the control center's
//! Display card (every 60 s).
//!
//! ddcutil takes seconds, so `new()` (which runs on the drawing thread) only
//! asks `scripts/brightness list` for the configured monitors (instant, at a
//! placeholder 50%), and `listen()` queries the real values on this service's
//! own thread right away and then every minute. Moving a slider updates the
//! value here at once (smooth slider) and hands the write to
//! `scripts/brightness set`, which coalesces fast drags. The script holds the
//! only list of monitors and buses.

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use amane::Service;

use crate::parse::{self, Display};
use crate::ui;

pub struct Ddc {
    pub displays: Vec<Display>,
}

impl Service for Ddc {
    fn new() -> Self {
        Self {
            displays: brightness("list"),
        }
    }

    fn listen() {
        loop {
            let displays = brightness("get");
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
    amane::spawn(&format!("'{}' set {bus} {value}", script().display()));
}

fn script() -> PathBuf {
    ui::scripts_dir().join("brightness")
}

/// Runs `scripts/brightness list|get` and parses its lines.
fn brightness(command: &str) -> Vec<Display> {
    parse::displays(&amane::output(&format!(
        "'{}' {command}",
        script().display()
    )))
}

#[cfg(test)]
mod tests {
    use super::brightness;

    #[test]
    fn list_gives_the_configured_monitors_at_half() {
        let displays = brightness("list");
        let buses: Vec<u32> = displays.iter().map(|display| display.bus).collect();
        assert_eq!(
            buses,
            [5, 6, 8],
            "the monitors in scripts/brightness displays()"
        );
        assert!(
            displays
                .iter()
                .all(|display| display.value == 50 && display.max == 100)
        );
    }
}
