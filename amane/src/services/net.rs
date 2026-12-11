//! Connection state for the bar's status icons and the control center:
//! Mullvad (polled every 3 s), Tailscale and ethernet (every 5 s).

use std::time::Duration;

use amane::Service;

use crate::parse::{self, Ethernet, Tailnet, Vpn};

/// Mullvad tunnel state.
pub struct Mullvad {
    pub state: Vpn,
}

impl Service for Mullvad {
    fn new() -> Self {
        Self { state: mullvad() }
    }

    fn interval() -> Duration {
        Duration::from_secs(3)
    }

    fn update(&mut self) -> bool {
        replace(&mut self.state, mullvad())
    }
}

/// Tailscale backend state.
pub struct Tailscale {
    pub state: Tailnet,
}

impl Service for Tailscale {
    fn new() -> Self {
        Self { state: tailscale() }
    }

    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        replace(&mut self.state, tailscale())
    }
}

/// The first ethernet device and whether it's connected.
pub struct Wired {
    pub ethernet: Ethernet,
}

impl Service for Wired {
    fn new() -> Self {
        Self {
            ethernet: ethernet(),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        replace(&mut self.ethernet, ethernet())
    }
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

/// Stores `new` and says whether it differs (`update`'s "redraw?" answer).
fn replace<T: PartialEq>(slot: &mut T, new: T) -> bool {
    let changed = *slot != new;
    *slot = new;
    changed
}
