//! Connection state for the bar's status icons and the control center:
//! Mullvad (polled every 3 s), Tailscale and ethernet (every 5 s), and the
//! toggles that switch them.
//!
//! Toggles react at once: a click marks the new state as pending, which the
//! views show (with "Connecting…" / "Disconnecting…") until the polled state
//! moves away from what it was at the click, or PENDING_TIMEOUT passes
//! (services/pending.rs).

use std::time::{Duration, Instant};

use amane::Service;

use super::pending::{Pending, settle};
use crate::parse::{self, Ethernet, Tailnet, Vpn};

/// Mullvad tunnel state.
pub struct Mullvad {
    pub state: Vpn,
    pending: Option<Pending<Vpn>>,
}

impl Service for Mullvad {
    fn new() -> Self {
        Self {
            state: mullvad(),
            pending: None,
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(3)
    }

    fn update(&mut self) -> bool {
        let state = mullvad();
        let pending = settle(self.pending, &state, Instant::now());
        let changed = state != self.state || pending != self.pending;
        self.state = state;
        self.pending = pending;
        changed
    }
}

impl Mullvad {
    /// The clicked state, while it's pending.
    pub fn pending_on(&self) -> Option<bool> {
        self.pending.map(|pending| pending.on)
    }

    /// Connected or on the way, or what was just clicked.
    pub fn shown_on(&self) -> bool {
        self.pending_on().unwrap_or(self.state != Vpn::Off)
    }
}

/// Tailscale backend state.
pub struct Tailscale {
    pub state: Tailnet,
    pending: Option<Pending<Tailnet>>,
}

impl Service for Tailscale {
    fn new() -> Self {
        Self {
            state: tailscale(),
            pending: None,
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        let state = tailscale();
        let pending = settle(self.pending, &state, Instant::now());
        let changed = state != self.state || pending != self.pending;
        self.state = state;
        self.pending = pending;
        changed
    }
}

impl Tailscale {
    /// The clicked state, while it's pending.
    pub fn pending_on(&self) -> Option<bool> {
        self.pending.map(|pending| pending.on)
    }

    /// Running, or what was just clicked.
    pub fn shown_on(&self) -> bool {
        self.pending_on().unwrap_or(self.state == Tailnet::Running)
    }
}

/// The first ethernet device and whether it's connected.
pub struct Wired {
    pub ethernet: Ethernet,
    /// Keyed on `on` only: nmcli fills in the connection name while still
    /// connecting, which mustn't end the pending state early.
    pending: Option<Pending<bool>>,
}

impl Service for Wired {
    fn new() -> Self {
        Self {
            ethernet: ethernet(),
            pending: None,
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        let ethernet = ethernet();
        let pending = settle(self.pending, &ethernet.on, Instant::now());
        let changed = ethernet != self.ethernet || pending != self.pending;
        self.ethernet = ethernet;
        self.pending = pending;
        changed
    }
}

impl Wired {
    /// The clicked state, while it's pending.
    pub fn pending_on(&self) -> Option<bool> {
        self.pending.map(|pending| pending.on)
    }

    /// Connected, or what was just clicked.
    pub fn shown_on(&self) -> bool {
        self.pending_on().unwrap_or(self.ethernet.on)
    }
}

/// Click on the Mullvad row: show the new state now, then run the command.
pub fn toggle_mullvad() {
    let mut mullvad = Mullvad::write();
    let on = !mullvad.shown_on();
    mullvad.pending = Some(Pending::new(on, mullvad.state));
    drop(mullvad);
    amane::spawn(if on {
        "mullvad connect"
    } else {
        "mullvad disconnect"
    });
}

/// Click on the Tailscale row: show the new state now, then run the command.
pub fn toggle_tailscale() {
    let mut tailscale = Tailscale::write();
    let on = !tailscale.shown_on();
    tailscale.pending = Some(Pending::new(on, tailscale.state));
    drop(tailscale);
    amane::spawn(if on { "tailscale up" } else { "tailscale down" });
}

/// Click on the Ethernet row: show the new state now, then run the command.
/// Without an adapter there's nothing to switch.
pub fn toggle_ethernet() {
    let mut wired = Wired::write();
    if wired.ethernet.device.is_empty() {
        return;
    }
    let on = !wired.shown_on();
    wired.pending = Some(Pending::new(on, wired.ethernet.on));
    let device = wired.ethernet.device.clone();
    drop(wired);
    let action = if on { "connect" } else { "disconnect" };
    amane::spawn(&format!("nmcli device {action} '{device}'"));
}

fn mullvad() -> Vpn {
    parse::mullvad_state(&amane::output("mullvad status 2>/dev/null"))
}

fn tailscale() -> Tailnet {
    parse::tailscale_state(&amane::output(
        "tailscale status --json 2>/dev/null | jq -r '.BackendState // \"Stopped\"' 2>/dev/null",
    ))
}

fn ethernet() -> Ethernet {
    parse::ethernet(&amane::output(
        "nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device 2>/dev/null",
    ))
}
