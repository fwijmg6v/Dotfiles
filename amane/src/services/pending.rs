//! Optimistic toggles, shared by the connection rows and Do Not Disturb: a
//! click marks the new state as pending, which the views show until the polled
//! state moves away from what it was at the click, or PENDING_TIMEOUT passes.

use std::time::{Duration, Instant};

/// How long a clicked toggle shows its new state while the real one hasn't moved.
pub(crate) const PENDING_TIMEOUT: Duration = Duration::from_secs(15);

/// A toggle that was just clicked: shown as `on` until the polled state is no
/// longer `before` (done, or settled elsewhere, like Tailscale "Needs login")
/// or PENDING_TIMEOUT passes (the command failed).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pending<T> {
    pub(crate) on: bool,
    before: T,
    since: Instant,
}

impl<T> Pending<T> {
    pub(crate) fn new(on: bool, before: T) -> Self {
        Self {
            on,
            before,
            since: Instant::now(),
        }
    }
}

/// Keeps `pending` while the poll still shows the state from before the click.
pub(crate) fn settle<T: PartialEq>(
    pending: Option<Pending<T>>,
    polled: &T,
    now: Instant,
) -> Option<Pending<T>> {
    pending.filter(|pending| {
        pending.before == *polled && now.duration_since(pending.since) < PENDING_TIMEOUT
    })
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
