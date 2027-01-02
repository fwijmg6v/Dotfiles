//! Hover state for every hoverable item in the shell. Amane needs state for
//! hover effects, and animations may only be started outside views, so the
//! `on_hover` handler starts a 0 → 1 fade per item (120 ms) and views mix colours by `amount()`.
//! Items are named per monitor ("logo", "ws-3", "cc-mullvad", ...).

use std::collections::HashMap;
use std::time::Duration;

use amane::{Animation, Service};

/// Hover fade-in of bar items, menu items and control-center rows.
const FADE: Duration = Duration::from_millis(120);

pub struct Hover {
    items: HashMap<(String, String), Item>,
}

struct Item {
    fade: Animation,
    inside: bool,
}

impl Service for Hover {
    fn new() -> Self {
        Self {
            items: HashMap::new(),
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
        .items
        .get(&(monitor.to_owned(), item.to_owned()))
        .map_or(0.0, |item| item.fade.value())
}

/// Whether the mouse is on `item` on `monitor`, for what shows up and goes at once.
pub fn inside(monitor: &str, item: &str) -> bool {
    Hover::read()
        .items
        .get(&(monitor.to_owned(), item.to_owned()))
        .is_some_and(|item| item.inside)
}

/// An `on_hover` handler that fades `item` on `monitor` in on enter and out on
/// leave.
pub fn track(monitor: &str, item: impl Into<String>) -> impl Fn(bool) + 'static {
    let key = (monitor.to_owned(), item.into());
    move |inside| {
        let mut hover = Hover::write();
        let item = hover.items.entry(key.clone()).or_insert_with(|| Item {
            fade: Animation::new(0.0).duration(FADE),
            inside,
        });
        item.inside = inside;
        item.fade.to(if inside { 1.0 } else { 0.0 });
    }
}
