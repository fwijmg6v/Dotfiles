//! Which popup is open, and on which monitor. Changed by bar clicks, IPC calls
//! (`amane ipc call toggle-cc` / `close-menus`), menu items and Escape; read by
//! the menu, control-center, calendar and volume views.

use std::time::Duration;

use amane::{Service, Workspaces};

use crate::bar;
use crate::services::calendar;
use crate::services::focus::Focus;
use crate::services::leaving;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Power,
    Go,
    Cc,
    Calendar,
    Volume,
}

pub struct Menus {
    open: Option<(Menu, String)>,
    /// Left edge of the Go menu window, set when it opens (it sits under the
    /// Go button, which moves with the app name).
    go_x: i32,
}

impl Service for Menus {
    fn new() -> Self {
        Self {
            open: None,
            go_x: 0,
        }
    }

    // changes only through clicks and IPC
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl Menus {
    /// Whether `menu` is open on `monitor`.
    pub fn is_open(&self, menu: Menu, monitor: &str) -> bool {
        matches!(&self.open, Some((open_menu, open_monitor)) if *open_menu == menu && open_monitor == monitor)
    }

    /// Whether any popup is open, on any monitor (the click-away layer is up).
    pub fn any_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn go_x(&self) -> i32 {
        self.go_x
    }
}

/// Opens `menu` on `monitor`, or closes it if it's already open there. Opening
/// one popup closes any other, so only one is ever open.
pub fn toggle(menu: Menu, monitor: &str) {
    let go_x = if menu == Menu::Go {
        bar::go_menu_x(&Focus::read().app)
    } else {
        0
    };
    // before it counts as open, so its view never sees the last opening's state
    if menu == Menu::Calendar && !Menus::read().is_open(menu, monitor) {
        calendar::open();
    }
    let mut menus = Menus::write();
    if menus.is_open(menu, monitor) {
        menus.open = None;
        return;
    }
    menus.open = Some((menu, monitor.to_owned()));
    if menu == Menu::Go {
        menus.go_x = go_x;
    }
}

pub fn close() {
    let mut menus = Menus::write();
    if menus.open.is_some() {
        menus.open = None;
    }
}

/// IPC: `amane ipc call toggle-power [MONITOR]` (and toggle-go, toggle-cc,
/// toggle-calendar, toggle-volume).
/// Without a monitor, the one with the focused workspace.
pub fn ipc_power(args: &[String]) -> String {
    ipc_toggle(Menu::Power, args)
}

pub fn ipc_go(args: &[String]) -> String {
    ipc_toggle(Menu::Go, args)
}

pub fn ipc_cc(args: &[String]) -> String {
    ipc_toggle(Menu::Cc, args)
}

pub fn ipc_calendar(args: &[String]) -> String {
    ipc_toggle(Menu::Calendar, args)
}

pub fn ipc_volume(args: &[String]) -> String {
    ipc_toggle(Menu::Volume, args)
}

/// Closes any popup, and stops a countdown to a restart, shutdown or logout.
pub fn ipc_close(_: &[String]) -> String {
    close();
    leaving::cancel();
    String::from("closed")
}

fn ipc_toggle(menu: Menu, args: &[String]) -> String {
    let monitor = args.first().cloned().unwrap_or_else(focused_monitor);
    toggle(menu, &monitor);
    if Menus::read().is_open(menu, &monitor) {
        format!("opened on {monitor}")
    } else {
        String::from("closed")
    }
}

/// The monitor of the focused workspace ("" if unknown).
pub(crate) fn focused_monitor() -> String {
    Workspaces::read()
        .list()
        .iter()
        .find(|w| w.focused())
        .and_then(|w| w.output())
        .unwrap_or("")
        .to_owned()
}
