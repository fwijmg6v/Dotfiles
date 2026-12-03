//! Hover state for every hoverable item in the shell. Amane needs state for
//! hover effects, and animations may only be started outside views, so the
//! `on_hover` handler starts a 0 → 1 fade per item (eww:
//! `transition: background-color 120ms`) and views mix colours by `amount()`.
//! Items are named per monitor ("logo", "ws-3", "cc-mullvad", ...).

use std::collections::HashMap;
use std::time::Duration;

use amane::{Animation, Service};

/// eww's `.item` / `.row` hover transition.
const FADE: Duration = Duration::from_millis(120);

pub struct Hover {
    fades: HashMap<(String, String), Animation>,
}

impl Service for Hover {
    fn new() -> Self {
        Self {
            fades: HashMap::new(),
        }
    }

    // changes only through on_hover, never by polling
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

/// How far `item` on `monitor` is faded in: 0 (not hovered) to 1 (hovered).
/// Call it from a view: it subscribes the window, and while the fade runs it
/// keeps frames coming.
pub fn amount(monitor: &str, item: &str) -> f32 {
    Hover::read()
        .fades
        .get(&(monitor.to_owned(), item.to_owned()))
        .map_or(0.0, Animation::value)
}

/// An `on_hover` handler that fades `item` on `monitor` in on enter and out on
/// leave.
pub fn track(monitor: &str, item: impl Into<String>) -> impl Fn(bool) + 'static {
    let key = (monitor.to_owned(), item.into());
    move |inside| {
        let mut hover = Hover::write();
        let fade = hover
            .fades
            .entry(key.clone())
            .or_insert_with(|| Animation::new(0.0).duration(FADE));
        fade.to(if inside { 1.0 } else { 0.0 });
    }
}
