//! Which apps are recording a microphone, for the bar's mic indicator and the
//! control center's Sound card.
//!
//! Amane's `Audio` service follows the default devices' levels and mute, but
//! not the capture streams (source-outputs), so this follows `pactl
//! subscribe`: each capture stream, source or server event reads the list
//! again (two short pactl runs); nothing is polled. When the sound server goes
//! away, the list empties and the service tries again every RETRY. pactl's
//! text is localised, so it always runs with LC_ALL=C.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use amane::Service;

use crate::parse;

/// Pause before following the sound server again after it went away (or
/// without pactl), like Amane's own pulse connection.
const RETRY: Duration = Duration::from_secs(5);

pub struct MicUse {
    /// Apps recording a mic, each once; empty when none or no sound server.
    pub apps: Vec<String>,
}

impl Service for MicUse {
    fn new() -> Self {
        Self { apps: mic_apps() }
    }

    fn listen() {
        loop {
            follow_events();
            // the server is gone (or pactl is missing): nothing records
            refresh();
            thread::sleep(RETRY);
        }
    }
}

/// `pactl subscribe`, tied to the shell's life. pactl ignores a closed
/// stdout (libpulse turns SIGPIPE off), so a killed shell would leave it
/// running for good. The `sh` around it holds the other end of a stdin pipe
/// from the shell: when the shell exits, `read` returns and `sh` kills pactl.
/// `sh` closes its own stdout, so EOF on the events still means pactl ended.
const SUBSCRIBE: &str =
    "LC_ALL=C pactl subscribe </dev/null 2>/dev/null & exec >&-; read -r _; kill $! 2>/dev/null";

/// Reads the list again on every event that can change it, until `pactl
/// subscribe` ends (the server stopped or restarted, or there's no pactl).
fn follow_events() {
    let child = Command::new("sh")
        .arg("-c")
        .arg(SUBSCRIBE)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return;
    };
    if let Some(stdout) = child.stdout.take() {
        // whatever changed while nothing was listening
        refresh();
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else {
                break;
            };
            if parse::mic_event(&line) {
                refresh();
            }
        }
    }
    // pactl is gone; this ends the `sh` still waiting in `read`
    let _ = child.kill();
    let _ = child.wait();
}

/// Stores the current list; windows redraw only when it changed.
fn refresh() {
    let apps = mic_apps();
    // compared under the read lock: a write always wakes the windows
    if MicUse::read().apps != apps {
        MicUse::write().apps = apps;
    }
}

fn mic_apps() -> Vec<String> {
    let outputs = amane::output("LC_ALL=C pactl list source-outputs 2>/dev/null");
    let sources = amane::output("LC_ALL=C pactl list short sources 2>/dev/null");
    parse::mic_users(&sources, &outputs)
}
