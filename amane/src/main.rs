//! Desktop shell for Hyprland, replacing the eww setup in `eww/` one-to-one:
//! a top bar and a workspace dock on every monitor, power and Go menus, and a
//! control center. Built and run by the `amane` CLI (see PLAN.md).
//!
//! IPC (for keybinds): `amane ipc call toggle-power|toggle-go|toggle-cc [MONITOR]`
//! and `amane ipc call close-menus`.

mod bar;
mod cc;
mod dock;
mod hover;
mod menus;
mod parse;
mod services;
mod state;
mod theme;
mod ui;

use amane::App;

fn main() {
    App::new()
        .font(theme::FONT)
        .ipc("toggle-power", state::ipc_power)
        .ipc("toggle-go", state::ipc_go)
        .ipc("toggle-cc", state::ipc_cc)
        .ipc("close-menus", state::ipc_close)
        .window_per_monitor(bar::view)
        .window_per_monitor(dock::view)
        // click-away layer (Layer::Top) under the popups (Layer::Overlay)
        .window_per_monitor(menus::scrim)
        .window_per_monitor(menus::power)
        .window_per_monitor(menus::go)
        .window_per_monitor(cc::view)
        .run();
}
