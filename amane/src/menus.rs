//! The power menu (under the logo, like the Apple menu) and the Go menu
//! (folders in yazi, like Finder's Go menu).
//!
//! A popup closes when you choose an item, click its bar button again, click
//! anywhere outside it (the click-away layer), press Escape (after clicking
//! into it), or run `amane ipc call close-menus`.
//!
//! Soft-lock lessons (2026-12-03, NVIDIA showed "hidden" layers): never an
//! exclusive keyboard grab; and the click-away layer only exists while a popup
//! is open. When closed it is an inert 1×1 click-through window like the closed
//! popups, so a stray map can't block clicks, and while open every click on it
//! closes the popups, so it can't get stuck.

use amane::{
    Center, Column, Full, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Monitor, Padding,
    Parent, Rectangle, Row, Service, Start, Vertical, Widget, children,
};

use crate::services::leaving;
use crate::state::{self, Menu, Menus};
use crate::theme::{self, menu};
use crate::{hover, ui};

use Action::{Run, Wait};

/// One line of a menu.
enum Entry {
    /// Symbol (from `icons/`), label and what it does, after closing.
    Item(&'static str, &'static str, Action),
    Separator,
}

#[derive(Clone, Copy)]
enum Action {
    /// Runs a shell command, in the background.
    Run(&'static str),
    /// The same after a countdown, for what can't be taken back. First what the countdown
    /// calls it, then the command.
    Wait(&'static str, &'static str),
}

const POWER: &[Entry] = &[
    Entry::Item("sleep", "Sleep", Run("systemctl suspend")),
    Entry::Separator,
    Entry::Item("restart", "Restart", Wait("Restarting", "systemctl reboot")),
    Entry::Item(
        "shut-down",
        "Shut down",
        Wait("Shutting down", "systemctl poweroff"),
    ),
    Entry::Separator,
    Entry::Item(
        "log-out",
        "Log out",
        Wait("Logging out", "~/.config/hypr/scripts/log-out"),
    ),
];

const GO: &[Entry] = &[
    Entry::Item("projects", "Projects", Run("ghostty -e yazi ~/Projects")),
    Entry::Item("downloads", "Downloads", Run("ghostty -e yazi ~/Downloads")),
    Entry::Item("documents", "Documents", Run("ghostty -e yazi ~/Documents")),
];

pub fn power(monitor: &Monitor) -> LayerWindow {
    let open = Menus::read().is_open(Menu::Power, &monitor.name);
    dropdown(&monitor.name, "amane-power", POWER, theme::EDGE, open)
}

pub fn go(monitor: &Monitor) -> LayerWindow {
    let menus = Menus::read();
    let open = menus.is_open(Menu::Go, &monitor.name);
    let x = menus.go_x();
    drop(menus);
    dropdown(&monitor.name, "amane-go", GO, x, open)
}

/// Click-away layer: while any popup is open, a transparent layer fills each
/// monitor's free area (below Amane's popups, above normal windows) and a click
/// on it closes the popups. It respects reserved space (Zone::Respect, the
/// default), so the bar and dock stay clickable as usual: the bar's buttons
/// still switch between popups. Not frosted (excluded from the blur rule).
pub fn scrim(_monitor: &Monitor) -> LayerWindow {
    if !Menus::read().any_open() {
        let edge = Margin {
            top: 0,
            right: 0,
            bottom: 0,
            left: 0,
        };
        return ui::closed_popup("amane-scrim", Vertical::Top, Horizontal::Left, edge);
    }
    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Top)
        .keyboard(Keyboard::None)
        .visible(true)
        .namespace("amane-scrim")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(ui::CLEAR)
                .on_click(|_| state::close()),
        )
}

/// A dropdown window `x` px from the left, under the bar.
fn dropdown(
    monitor: &str,
    namespace: &'static str,
    entries: &'static [Entry],
    x: i32,
    open: bool,
) -> LayerWindow {
    // under the bar, x from the left; the closed popup keeps the same spot
    let margin = Margin {
        top: theme::POPUP_GAP,
        right: 0,
        bottom: 0,
        left: x,
    };
    if !open {
        return ui::closed_popup(namespace, Vertical::Top, Horizontal::Left, margin);
    }

    let items: Vec<Box<dyn Widget>> = entries
        .iter()
        .map(|entry| match entry {
            Entry::Item(icon, label, action) => {
                Box::new(item(monitor, namespace, icon, label, *action)) as Box<dyn Widget>
            }
            Entry::Separator => Box::new(separator()),
        })
        .collect();

    LayerWindow::new()
        .width(menu::WIDTH)
        .height(height(entries))
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Left)
        .margin(margin)
        .layer(Layer::Overlay)
        // keys only after a click into the popup; never
        // a grab, so Hyprland's own binds always work even if a popup gets stuck
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                state::close();
            }
        })
        .visible(true) // closed returned early (ui::closed_popup)
        .namespace(namespace)
        .child(ui::popup_box(menu::PAD, theme::RADIUS, Column::new(items)))
}

/// A menu item: closes its menu first, then does its action.
fn item(monitor: &str, menu: &str, icon: &str, label: &'static str, action: Action) -> Rectangle {
    let key = format!("{menu}-{label}");
    let amount = hover::amount(monitor, &key);
    let clicked_on = monitor.to_owned();
    Rectangle::new()
        .width(Parent)
        .height(menu::ITEM_HEIGHT)
        .fill(ui::mix(ui::CLEAR, theme::HOVER, amount))
        .radius(menu::ITEM_RADIUS)
        .padding(Padding {
            top: 0.0,
            right: menu::ITEM_PAD_X,
            bottom: 0.0,
            left: menu::ITEM_PAD_X,
        })
        .align_child(Start, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| {
            state::close();
            match action {
                Run(command) => amane::spawn(command),
                Wait(doing, command) => leaving::start(&clicked_on, doing, command),
            }
        })
        .child(
            Row::new(children![
                ui::icon(icon, menu::ICON),
                ui::label(label, theme::TEXT_SIZE)
            ])
            .gap(menu::ITEM_PAD_X)
            .align(Center),
        )
}

/// A separator: a 1 px line with SEP_MARGIN_Y above and below, SEP_MARGIN_X in from the sides.
fn separator() -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(1.0 + 2.0 * menu::SEP_MARGIN_Y)
        .padding(Padding {
            top: menu::SEP_MARGIN_Y,
            right: menu::SEP_MARGIN_X,
            bottom: menu::SEP_MARGIN_Y,
            left: menu::SEP_MARGIN_X,
        })
        .child(Column::new(children![
            Rectangle::new().width(Parent).height(1.0).fill(theme::LINE)
        ]))
}

/// Window height: margin + border + padding around the entries.
fn height(entries: &[Entry]) -> f32 {
    let content: f32 = entries
        .iter()
        .map(|entry| match entry {
            Entry::Item(..) => menu::ITEM_HEIGHT,
            Entry::Separator => 1.0 + 2.0 * menu::SEP_MARGIN_Y,
        })
        .sum();
    2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + menu::PAD) + content
}

#[cfg(test)]
mod tests {
    use super::{Entry, GO, POWER, height};
    use crate::ui;

    #[test]
    fn menu_heights() {
        // frame 2 × (4 + 1 + 3) = 16; power: 4 items × 30 + 2 separators × 11
        assert_eq!(height(POWER), 16.0 + 120.0 + 22.0);
        assert_eq!(height(GO), 16.0 + 90.0);
    }

    #[test]
    fn every_item_has_its_symbol() {
        for entry in POWER.iter().chain(GO) {
            if let Entry::Item(icon, ..) = entry {
                let file = ui::icons_dir().join(format!("{icon}.svg"));
                assert!(file.is_file(), "{icon}");
            }
        }
    }
}
