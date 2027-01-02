//! Desktop shell for Hyprland: a top bar and a workspace dock on every
//! monitor, power and Go menus, a control center, a volume popup, a calendar
//! with Taskwarrior's due tasks, a volume / mic OSD above the dock, a countdown
//! there before a restart, shutdown or logout, and a mic
//! indicator in the bar while an app records it. Built and run by the `amane`
//! CLI.
//!
//! IPC (for keybinds): `amane ipc call
//! toggle-power|toggle-go|toggle-cc|toggle-calendar|toggle-volume [MONITOR]` and
//! `amane ipc call close-menus`.

mod bar;
mod calendar;
mod cc;
mod date;
mod dock;
mod hover;
mod leaving;
mod menus;
mod osd;
mod parse;
mod services;
mod state;
mod theme;
mod ui;
mod volume;
mod wheel;

use amane::App;

fn main() {
    App::new()
        .font(theme::FONT)
        .ipc("toggle-power", state::ipc_power)
        .ipc("toggle-go", state::ipc_go)
        .ipc("toggle-cc", state::ipc_cc)
        .ipc("toggle-calendar", state::ipc_calendar)
        .ipc("toggle-volume", state::ipc_volume)
        .ipc("close-menus", state::ipc_close)
        .window_per_monitor(bar::view)
        .window_per_monitor(dock::view)
        .window_per_monitor(dock::label)
        // click-away layer (Layer::Top) under the popups (Layer::Overlay)
        .window_per_monitor(menus::scrim)
        .window_per_monitor(menus::power)
        .window_per_monitor(menus::go)
        .window_per_monitor(cc::view)
        .window_per_monitor(calendar::view)
        .window_per_monitor(volume::view)
        .window_per_monitor(osd::view)
        .window_per_monitor(leaving::view)
        .run();
}
