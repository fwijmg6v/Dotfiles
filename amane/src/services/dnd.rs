//! Do Not Disturb: mako's `do-not-disturb` mode (mako/config hides everything
//! but critical notifications while it's set). Polled every 2 s, so a
//! `makoctl mode` from a terminal or keybind shows up too; the control-center
//! row toggles it like the connection rows (shown at once, pending until the
//! poll agrees). Mako doesn't keep modes, so a restart always ends it.

use std::time::{Duration, Instant};

use amane::Service;

use super::pending::{Pending, settle};
use crate::parse;

/// The mako mode; must match the `[mode=...]` sections in mako/config.
pub const MODE: &str = "do-not-disturb";

pub struct Dnd {
    /// Whether the mode is set; `None` when makoctl is missing or mako isn't
    /// running (then there's nothing to toggle, and the views hide it).
    pub state: Option<bool>,
    pending: Option<Pending<Option<bool>>>,
}

impl Service for Dnd {
    fn new() -> Self {
        Self {
            state: modes(),
            pending: None,
        }
    }

    // makoctl is one D-Bus call
    fn interval() -> Duration {
        Duration::from_secs(2)
    }

    fn update(&mut self) -> bool {
        let state = modes();
        let pending = settle(self.pending, &state, Instant::now());
        let changed = state != self.state || pending != self.pending;
        self.state = state;
        self.pending = pending;
        changed
    }
}

impl Dnd {
    /// Whether mako answers, i.e. there is something to toggle.
    pub fn available(&self) -> bool {
        self.state.is_some()
    }

    /// The clicked state, while it's pending.
    pub fn pending_on(&self) -> Option<bool> {
        self.pending.map(|pending| pending.on)
    }

    /// On, or what was just clicked.
    pub fn shown_on(&self) -> bool {
        self.pending_on().unwrap_or(self.state == Some(true))
    }
}

/// Click on the row (or `amane ipc call toggle-dnd`): show the new state now,
/// then tell mako. Returns the new state, or `None` without mako (nothing done).
pub fn toggle() -> Option<bool> {
    let mut dnd = Dnd::write();
    if !dnd.available() {
        return None;
    }
    let on = !dnd.shown_on();
    // a second click before the poll caught up goes back to the polled state:
    // nothing to wait for then
    dnd.pending = (dnd.state != Some(on)).then(|| Pending::new(on, dnd.state));
    drop(dnd);
    // explicit add / remove rather than -t: the result doesn't depend on a
    // state that may have changed since the last poll
    let flag = if on { "-a" } else { "-r" };
    amane::spawn(&format!("makoctl mode {flag} {MODE} >/dev/null"));
    Some(on)
}

/// Asks only a running mako: makoctl would otherwise start one through D-Bus
/// activation (mako ships a service file), so a mako the user stopped would
/// come back with the next poll.
fn modes() -> Option<bool> {
    parse::dnd(&amane::output(
        "pgrep -x mako >/dev/null && makoctl mode 2>/dev/null",
    ))
}
