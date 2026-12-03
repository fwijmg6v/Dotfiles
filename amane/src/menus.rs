//! The power menu (under the logo, like the Apple menu), the Go menu (folders in
//! yazi, like Finder's Go menu) and the click-away scrim (eww `power`, `go`).
//!
//! Amane has no "focus lost" event, so instead of eww's :unfocus-close every
//! monitor gets a transparent full-screen layer while a popup is open; clicking
//! it closes the popup. Escape closes it too (the open popup takes the keyboard).

use amane::{
    Center, Column, Full, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Monitor, Padding,
    Parent, Rectangle, Service, Start, Vertical, Widget, Zone, children,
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
    dropdown(&monitor.name, "amane-power", POWER, m::X, open)
}

pub fn go(monitor: &Monitor) -> LayerWindow {
    let menus = Menus::read();
    let open = menus.is_open(Menu::Go, &monitor.name);
    let x = menus.go_x();
    drop(menus);
    dropdown(&monitor.name, "amane-go", GO, x, open)
}

/// Transparent full-screen layer under the popups, on every monitor while any
/// popup is open: a click anywhere outside the popup lands here and closes it.
/// Its alpha is 0, below the blur rule's `ignore_alpha`, so it isn't frosted.
pub fn scrim(_monitor: &Monitor) -> LayerWindow {
    let up = Menus::read().any_open();
    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Top) // under the popups (Overlay), over normal windows
        .space(Zone::Ignore) // covers the bar too: clicking the bar closes the popup
        .visible(up)
        .namespace("amane-scrim")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill("#00000000")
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
        .margin(Margin {
            top: m::Y,
            right: 0,
            bottom: 0,
            left: x,
        })
        .layer(Layer::Overlay)
        .keyboard(Keyboard::Exclusive)
        .on_key(|key| {
            if key == Key::Escape {
                state::close();
            }
        })
        .visible(open)
        .namespace(namespace)
        .child(
            // `.menu { margin: 4px }`: the window is 200 wide, the box inside 192
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(m::MARGIN)
                .child(
                    Rectangle::new()
                        .width(Parent)
                        .height(Parent)
                        .fill(theme::BAR_BG)
                        .radius(m::RADIUS)
                        .border(m::BORDER, theme::LINE)
                        .padding(m::PAD + m::BORDER)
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
    2.0 * (m::MARGIN + m::BORDER + m::PAD) + content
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
