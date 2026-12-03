//! Top bar, one per monitor (eww `bar` window): logo, focused app and the Go
//! button on the left; status, control-center button and clock on the right.

use amane::{
    Audio, Center, End, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row,
    Service, Start, Vertical, Widget, Zone, children,
};

use crate::parse::{self, Tailnet, Vpn};
use crate::services::clock::Clock;
use crate::services::focus::Focus;
use crate::services::net::{Mullvad, Tailscale, Wired};
use crate::state::{self, Menu};
use crate::theme::{self, bar as b};
use crate::ui;

pub fn view(monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(theme::BAR_HEIGHT)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top) // eww :stacking "fg": above windows, below fullscreen
        .space(Zone::Reserve)
        .namespace("amane-bar")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR_BG)
                .padding(Padding {
                    top: 0.0,
                    right: b::PAD_X,
                    bottom: 0.0,
                    left: b::PAD_X,
                })
                .child(Row::new(children![
                    section(left(&monitor.name), Start),
                    section(Row::new(children![]), Center),
                    section(right(&monitor.name), End),
                ])),
        )
}

/// One third of the bar, its content lined up at `align`.
fn section(content: impl Widget + 'static, align: impl Into<amane::Align>) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .align_child(align, Center)
        .child(content)
}

fn left(monitor: &str) -> Row {
    let app = Focus::read().app.clone();
    let logo = ui::pill_button(
        monitor,
        "logo",
        ui::label(b::LOGO, theme::ICON_SIZE),
        ui::text_width(b::LOGO, theme::ICON_SIZE),
        b::LOGO_PAD_X,
        b::LOGO_HEIGHT,
        toggle(Menu::Power, monitor),
    );
    let go = ui::pill_button(
        monitor,
        "go",
        ui::label("Go", theme::TEXT_SIZE),
        ui::text_width("Go", theme::TEXT_SIZE),
        b::ITEM_PAD_X,
        b::ITEM_HEIGHT,
        toggle(Menu::Go, monitor),
    );
    Row::new(children![logo, ui::bold(&app, theme::TEXT_SIZE), go])
        .gap(b::GAP)
        .align(Center)
}

/// A click handler that toggles `menu` on `monitor`.
fn toggle(menu: Menu, monitor: &str) -> impl Fn(amane::Button) + 'static {
    let monitor = monitor.to_owned();
    move |_| state::toggle(menu, &monitor)
}

/// Left edge of the Go menu window: under the Go button, which sits after the
/// logo and the app name (all widths are known: monospace font). Like eww, 2 px
/// left of the button so the menu box lines up as the power menu does under the
/// logo (window x 8 + 4 margin = 12, logo at 10).
pub fn go_menu_x(app: &str) -> i32 {
    let logo = ui::text_width(b::LOGO, theme::ICON_SIZE) + 2.0 * b::LOGO_PAD_X;
    let go_left = b::PAD_X + logo + b::GAP + ui::text_width(app, theme::TEXT_SIZE) + b::GAP;
    (go_left - 2.0).round() as i32
}

/// Status icons, the control-center button and the clock.
fn right(monitor: &str) -> Row {
    let cc = ui::pill_button(
        monitor,
        "cc",
        ui::icon("control", b::STATUS_ICON),
        b::STATUS_ICON,
        b::ITEM_PAD_X,
        b::ITEM_HEIGHT,
        toggle(Menu::Cc, monitor),
    );
    // `.status { margin: 0 6px }`: the 6px between the status row and the button
    let margin = Rectangle::new().width(b::STATUS_MARGIN).height(1.0);
    Row::new(children![status(), margin, cc, clock()]).align(Center)
}

/// Status indicators, not clickable: VPNs only while connected, ethernet dim
/// while disconnected, then the volume glyph.
fn status() -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    if Mullvad::read().state == Vpn::Connected {
        items.push(Box::new(ui::icon("mullvad", b::STATUS_ICON)));
    }
    if Tailscale::read().state == Tailnet::Running {
        items.push(Box::new(ui::icon("tailscale", b::STATUS_ICON)));
    }
    let eth_on = Wired::read().eth.on;
    let eth = ui::icon("ethernet", b::STATUS_ICON);
    items.push(Box::new(if eth_on {
        eth
    } else {
        eth.opacity(b::OFF_OPACITY)
    }));
    let audio = Audio::read();
    let glyph = parse::volume_glyph(audio.volume(), audio.muted());
    items.push(Box::new(ui::label(glyph, theme::ICON_SIZE)));
    Row::new(items).gap(b::STATUS_GAP).align(Center)
}

fn clock() -> Rectangle {
    let clock = Clock::read().text.clone();
    let width = ui::text_width(&clock, theme::TEXT_SIZE);
    // `.clock { padding: 0 10px 0 6px }`
    Rectangle::new()
        .width(width + b::CLOCK_PAD_LEFT + b::CLOCK_PAD_RIGHT)
        .height(Parent)
        .padding(Padding {
            top: 0.0,
            right: b::CLOCK_PAD_RIGHT,
            bottom: 0.0,
            left: b::CLOCK_PAD_LEFT,
        })
        .align_child(Start, Center)
        .child(ui::label(&clock, theme::TEXT_SIZE))
}

#[cfg(test)]
mod tests {
    use super::go_menu_x;

    #[test]
    fn go_menu_under_go_button() {
        // 10 + (13.2 + 24) + 6 + 7 × 7.8 + 6 - 2 = 111.8
        assert_eq!(go_menu_x("Desktop"), 112);
        // eww's formula was 57 + 8 × len: close, with 7.8 px letters instead of 8
        assert_eq!(go_menu_x("Ghostty"), 112);
        assert_eq!(go_menu_x(""), 57);
    }
}
