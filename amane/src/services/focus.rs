//! The focused app's name for the bar (eww `scripts/hypr-state` → `app`).
//! Starts from `hyprctl activewindow`, then follows Hyprland's event socket
//! (socket2) instead of polling. Outside Hyprland both fail quietly and the
//! label stays "Desktop".

use amane::Service;

use crate::parse;

/// socat streams Hyprland's events one per line; `sh -c` expands the variables.
const EVENTS: &str = "socat -u \
    UNIX-CONNECT:\"$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock\" - \
    2>/dev/null";

pub struct Focus {
    pub app: String,
}

impl Service for Focus {
    fn new() -> Self {
        let class = amane::output("hyprctl activewindow 2>/dev/null");
        Self {
            app: parse::app_name(parse::hyprctl_class(&class)),
        }
    }

    fn listen() {
        for event in amane::lines(EVENTS) {
            if let Some(class) = parse::active_window_class(&event) {
                let app = parse::app_name(class);
                if Self::read().app != app {
                    Self::write().app = app;
                }
            }
        }
    }
}
