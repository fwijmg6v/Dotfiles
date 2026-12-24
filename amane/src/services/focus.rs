//! The focused app's name for the bar, followed from the compositor instead of
//! polled:
//! - Mango: `mmsg watch focusing-client` prints the focused window as JSON, first
//!   the current one, then one line per change.
//! - Hyprland: starts from `hyprctl activewindow`, then follows its event socket
//!   (socket2).
//!
//! Elsewhere both fail quietly and the label stays "Desktop".

use amane::Service;

use crate::parse;

/// socat streams Hyprland's events one per line; `sh -c` expands the variables.
const HYPRLAND_EVENTS: &str = "socat -u \
    UNIX-CONNECT:\"$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock\" - \
    2>/dev/null";

const MANGO_EVENTS: &str = "mmsg watch focusing-client 2>/dev/null";

/// Mango sets this for everything it starts (the path of its IPC socket).
pub fn on_mango() -> bool {
    std::env::var_os("MANGO_INSTANCE_SIGNATURE").is_some()
}

pub struct Focus {
    pub app: String,
}

impl Service for Focus {
    fn new() -> Self {
        let app = if on_mango() {
            // the watch below repeats the current window at once; this only fills
            // the first frame
            let client = amane::output("mmsg get focusing-client 2>/dev/null");
            parse::app_name(parse::mango_appid(&client))
        } else {
            let class = amane::output("hyprctl activewindow 2>/dev/null");
            parse::app_name(parse::hyprctl_class(&class))
        };
        Self { app }
    }

    fn listen() {
        if on_mango() {
            for line in amane::lines(MANGO_EVENTS) {
                show(parse::app_name(parse::mango_appid(&line)));
            }
        } else {
            for event in amane::lines(HYPRLAND_EVENTS) {
                if let Some(class) = parse::active_window_class(&event) {
                    show(parse::app_name(class));
                }
            }
        }
    }
}

/// Redraws only when the label changes.
fn show(app: String) {
    if Focus::read().app != app {
        Focus::write().app = app;
    }
}
