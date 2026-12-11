//! The power menu (under the logo, like the Apple menu) and the Go menu
//! (folders in yazi, like Finder's Go menu); eww `power`, `go`.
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
    Center, Column, Full, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Monitor,
    Padding, Parent, Rectangle, Service, Start, Vertical, Widget, children,
};

use crate::state::{self, Menu, Menus};
use crate::theme::{self, menu as m};
use crate::{hover, ui};

/// One line of a menu.
enum Entry {
    /// Label and the shell command it runs (in the background, after closing).
    Item(&'static str, &'static str),
    Separator,
}

const POWER: &[Entry] = &[
    Entry::Item("Sleep", "systemctl suspend"),
    Entry::Separator,
    Entry::Item("Restart", "systemctl reboot"),
    Entry::Item("Shut Down", "systemctl poweroff"),
    Entry::Separator,
    Entry::Item(
        "Log Out",
        "command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'",
    ),
];

const GO: &[Entry] = &[
    Entry::Item("Projects", "ghostty -e yazi ~/Projects"),
    Entry::Item("Downloads", "ghostty -e yazi ~/Downloads"),
    Entry::Item("Documents", "ghostty -e yazi ~/Documents"),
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

/// A dropdown window `x` px from the left, 6 px below the bar.
fn dropdown(
    monitor: &str,
    namespace: &'static str,
    entries: &'static [Entry],
    x: i32,
    open: bool,
) -> LayerWindow {
    // 6 px below the bar, x from the left; the closed popup keeps the same spot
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
            Entry::Item(label, command) => {
                Box::new(item(monitor, namespace, label, command)) as Box<dyn Widget>
            }
            Entry::Separator => Box::new(separator()),
        })
        .collect();

    LayerWindow::new()
        .width(m::WIDTH)
        .height(height(entries))
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Left)
        .margin(margin)
        .layer(Layer::Overlay)
        // keys only after a click into the popup (eww :focusable "ondemand"); never
        // a grab, so Hyprland's own binds always work even if a popup gets stuck
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                state::close();
            }
        })
        .visible(true) // closed returned early (ui::closed_popup)
        .namespace(namespace)
        .child(
            // `.menu { margin: 4px }`: the window is 200 wide, the box inside 192
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(theme::POPUP_MARGIN)
                .child(
                    Rectangle::new()
                        .width(Parent)
                        .height(Parent)
                        .fill(theme::BAR_BG)
                        .radius(theme::RADIUS)
                        .border(theme::POPUP_BORDER, theme::LINE)
                        .padding(m::PAD + theme::POPUP_BORDER)
                        .child(Column::new(items)),
                ),
        )
}

/// eww `menu-item`: closes its menu first, then runs the command in the background.
fn item(monitor: &str, menu: &str, label: &'static str, command: &'static str) -> Rectangle {
    let key = format!("{menu}-{label}");
    let amount = hover::amount(monitor, &key);
    // the ice fades in; the text flips to dark halfway, once it reads on ice
    let text = if amount > 0.5 {
        ui::label(label, theme::TEXT_SIZE).color(amane::Color::from(theme::INK))
    } else {
        ui::label(label, theme::TEXT_SIZE)
    };
    Rectangle::new()
        .width(Parent)
        .height(m::ITEM_HEIGHT)
        .fill(ui::mix(ui::CLEAR, theme::ACCENT, amount))
        .radius(m::ITEM_RADIUS)
        .padding(Padding {
            top: 0.0,
            right: m::ITEM_PAD_X,
            bottom: 0.0,
            left: m::ITEM_PAD_X,
        })
        .align_child(Start, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| {
            state::close();
            amane::spawn(command);
        })
        .child(text)
}

/// `.separator`: a 1 px line with 5 px above and below, 10 px in from the sides.
fn separator() -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(1.0 + 2.0 * m::SEP_MARGIN_Y)
        .padding(Padding {
            top: m::SEP_MARGIN_Y,
            right: m::SEP_MARGIN_X,
            bottom: m::SEP_MARGIN_Y,
            left: m::SEP_MARGIN_X,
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
            Entry::Item(..) => m::ITEM_HEIGHT,
            Entry::Separator => 1.0 + 2.0 * m::SEP_MARGIN_Y,
        })
        .sum();
    2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + m::PAD) + content
}

#[cfg(test)]
mod tests {
    use super::{GO, POWER, height};

    #[test]
    fn menu_heights() {
        // frame 2 × (4 + 1 + 5) = 20; power: 4 items × 26 + 2 separators × 11
        assert_eq!(height(POWER), 20.0 + 104.0 + 22.0);
        assert_eq!(height(GO), 20.0 + 78.0);
    }
}
