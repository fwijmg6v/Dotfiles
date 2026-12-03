//! Desktop shell for Hyprland, replacing the eww setup in `eww/` one-to-one:
//! a top bar and a workspace dock on every monitor, power and Go menus, and a
//! control center. Built and run by the `amane` CLI (see PLAN.md).

mod bar;
mod dock;
mod hover;
mod parse;
mod services;
mod theme;
mod ui;

use amane::App;

fn main() {
    App::new()
        .font(theme::FONT)
        .window_per_monitor(bar::view)
        .window_per_monitor(dock::view)
        .run();
}
