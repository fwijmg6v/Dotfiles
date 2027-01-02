//! Restart, shut down and log out wait a few seconds after the click, so a wrong one can
//! be taken back (`leaving.rs` shows the count and the way out).

use std::thread;
use std::time::Duration;

use amane::Service;

use crate::theme::leaving;

pub struct Leaving {
    /// What is about to happen; `None` most of the time.
    pub wait: Option<Wait>,
    /// Counts the clicks; a countdown stops once it isn't the newest.
    newest: u64,
}

pub struct Wait {
    /// `Shutting down`
    pub doing: &'static str,
    pub seconds: u32,
    /// Where it was clicked, and is shown.
    pub monitor: String,
}

impl Service for Leaving {
    fn new() -> Self {
        Self {
            wait: None,
            newest: 0,
        }
    }

    // changes only through the functions below
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

/// Runs `command` in leaving::SECONDS, unless `cancel` comes first or something else is
/// chosen.
pub fn start(monitor: &str, doing: &'static str, command: &'static str) {
    let id = {
        let mut leaving = Leaving::write();
        leaving.newest += 1;
        leaving.wait = Some(Wait {
            doing,
            seconds: leaving::SECONDS,
            monitor: monitor.to_owned(),
        });
        leaving.newest
    };
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));
            // one lock from the check to the end, so a cancel is either in time or not
            let mut leaving = Leaving::write();
            if leaving.newest != id {
                return;
            }
            let Some(wait) = &mut leaving.wait else {
                return;
            };
            wait.seconds -= 1;
            if wait.seconds == 0 {
                leaving.wait = None;
                amane::spawn(command);
                return;
            }
        }
    });
}

/// Nothing happens after all.
pub fn cancel() {
    if Leaving::read().wait.is_some() {
        Leaving::write().wait = None;
    }
}
