//! Connection state for the bar's status icons and the control center:
//! Mullvad (polled every 3 s), Tailscale and ethernet (every 5 s), and the
//! toggles that switch them.
//!
//! Toggles react at once: a click marks the new state as pending, which the
//! views show (with "Connecting…" / "Disconnecting…") until the polled state
//! moves away from what it was at the click, or PENDING_TIMEOUT passes.

use std::time::{Duration, Instant};

use amane::Service;

use crate::parse::{self, Ethernet, Tailnet, Vpn};

/// How long a clicked toggle shows its new state while the real one hasn't moved.
const PENDING_TIMEOUT: Duration = Duration::from_secs(15);

/// A toggle that was just clicked: shown as `on` until the polled state is no
/// longer `before` (done, or settled elsewhere, like Tailscale "Needs login")
/// or PENDING_TIMEOUT passes (the command failed).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pending<T> {
    on: bool,
    before: T,
    since: Instant,
}

impl<T> Pending<T> {
    fn new(on: bool, before: T) -> Self {
        Self {
            on,
            before,
            since: Instant::now(),
        }
    }
}

/// Keeps `pending` while the poll still shows the state from before the click.
fn settle<T: PartialEq>(
    pending: Option<Pending<T>>,
    polled: &T,
    now: Instant,
) -> Option<Pending<T>> {
    pending.filter(|pending| {
        pending.before == *polled && now.duration_since(pending.since) < PENDING_TIMEOUT
    })
}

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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{PENDING_TIMEOUT, Pending, settle};
    use crate::parse::{Tailnet, Vpn};

    fn clicked<T>(on: bool, before: T, at: Instant) -> Option<Pending<T>> {
        Some(Pending {
            on,
            before,
            since: at,
        })
    }

    #[test]
    fn holds_while_the_poll_still_shows_the_old_state() {
        let click = Instant::now();
        let pending = clicked(true, Vpn::Off, click);
        let later = click + Duration::from_secs(4);
        assert_eq!(settle(pending, &Vpn::Off, later), pending);
    }

    #[test]
    fn clears_once_the_state_moves() {
        let click = Instant::now();
        let later = click + Duration::from_secs(1);
        // Mullvad connect: Off -> Connecting (shown as on anyway) -> Connected
        assert_eq!(
            settle(clicked(true, Vpn::Off, click), &Vpn::Connecting, later),
            None
        );
        assert_eq!(
            settle(clicked(false, Vpn::Connected, click), &Vpn::Off, later),
            None
        );
        // Tailscale up that lands on a login prompt instead
        let up = clicked(true, Tailnet::Off, click);
        assert_eq!(settle(up, &Tailnet::NeedsLogin, later), None);
        assert_eq!(settle(up, &Tailnet::Running, later), None);
    }

    #[test]
    fn gives_up_after_the_timeout() {
        let click = Instant::now();
        let pending = clicked(true, false, click);
        assert_eq!(settle(pending, &false, click + PENDING_TIMEOUT), None);
        assert_eq!(settle(None::<Pending<bool>>, &false, click), None);
    }
}
