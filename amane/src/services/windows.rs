//! Which apps are open on which workspace, for the dock's label. Asked for when the mouse
//! comes to the dock, so nothing runs the rest of the time.

use std::thread;
use std::time::Duration;

use amane::Service;

use crate::parse;

pub struct Windows {
    /// Workspace id and app name, one per window.
    apps: Vec<(i64, String)>,
}

impl Service for Windows {
    fn new() -> Self {
        Self { apps: Vec::new() }
    }

    // changes only through `refresh`
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl Windows {
    /// The apps on `workspace`, each once.
    pub fn on(&self, workspace: i64) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for (id, name) in &self.apps {
            if *id == workspace && !names.contains(&name.as_str()) {
                names.push(name);
            }
        }
        names
    }
}

/// Asks Hyprland again, off the drawing thread (a few milliseconds).
pub fn refresh() {
    thread::spawn(|| {
        let apps = parse::windows(&amane::output("hyprctl clients 2>/dev/null"));
        if Windows::read().apps != apps {
            Windows::write().apps = apps;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::Windows;

    #[test]
    fn apps_once_per_workspace() {
        let apps = [
            (1, "Ghostty"),
            (2, "Firefox"),
            (1, "Zathura"),
            (1, "Ghostty"),
        ];
        let windows = Windows {
            apps: apps.map(|(id, name)| (id, name.to_owned())).to_vec(),
        };
        assert_eq!(windows.on(1), ["Ghostty", "Zathura"]);
        assert_eq!(windows.on(3), [""; 0]);
    }
}
