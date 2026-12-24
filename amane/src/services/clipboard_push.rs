//! Sending the clipboard to the phone (`scripts/clipboard-push`, KDE Connect)
//! and how the last push went, which the control center's button shows briefly.

use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use amane::Service;

use crate::ui;

/// How long the button shows that a push worked or failed.
const RESULT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Push {
    Idle,
    Sending,
    Sent,
    Failed,
}

pub struct ClipboardPush {
    pub state: Push,
}

impl Service for ClipboardPush {
    fn new() -> Self {
        Self { state: Push::Idle }
    }

    // changes only through `push`, never by polling
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

/// Click on the button. Ignored until the last push and its result are over.
pub fn push() {
    let mut service = ClipboardPush::write();
    if service.state != Push::Idle {
        return;
    }
    service.state = Push::Sending;
    drop(service);
    thread::spawn(|| {
        let sent = Command::new(ui::scripts_dir().join("clipboard-push"))
            .stdin(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        set(if sent { Push::Sent } else { Push::Failed });
        thread::sleep(RESULT);
        set(Push::Idle);
    });
}

fn set(state: Push) {
    ClipboardPush::write().state = state;
}
