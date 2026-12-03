//! Hover state for every hoverable item in the shell. Amane needs state for
//! hover effects; there's one pointer, so one slot is enough: which item on
//! which monitor the pointer is over. Items are named ("logo", "ws-3", ...).

use std::time::Duration;

use amane::Service;

pub struct Hover {
    over: Option<(String, String)>,
}

impl Service for Hover {
    fn new() -> Self {
        Self { over: None }
    }

    // changes only through on_hover, never by polling
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

/// Whether the pointer is over `item` on `monitor`. Call it from a view (it
/// subscribes the window, so the window redraws when the hover changes).
pub fn is(monitor: &str, item: &str) -> bool {
    matches!(&Hover::read().over, Some((m, i)) if m == monitor && i == item)
}

/// An `on_hover` handler that records `item` on `monitor` as hovered, and clears
/// it on leave (only if it's still the hovered one, so a fast move into a
/// neighbour isn't undone by the late leave event).
pub fn track(monitor: &str, item: impl Into<String>) -> impl Fn(bool) + 'static {
    let monitor = monitor.to_owned();
    let item = item.into();
    move |inside| {
        let mut hover = Hover::write();
        if inside {
            hover.over = Some((monitor.clone(), item.clone()));
        } else if matches!(&hover.over, Some((m, i)) if *m == monitor && *i == item) {
            hover.over = None;
        }
    }
}
