//! Top bar, one per monitor (eww `bar` window): logo, focused app and the Go
//! button on the left; status, control-center button and clock on the right.

use amane::{
    Audio, Center, End, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row,
    Service, Start, Vertical, Widget, Zone, children,
};

use crate::parse;
use crate::services::clock::Clock;
use crate::services::focus::Focus;
use crate::services::net::{Mullvad, Tailscale, Wired};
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
        |_| {}, // M5: toggles the power menu
    );
    let go = ui::pill_button(
        monitor,
        "go",
        ui::label("Go", theme::TEXT_SIZE),
        ui::text_width("Go", theme::TEXT_SIZE),
        b::ITEM_PAD_X,
        b::ITEM_HEIGHT,
        |_| {}, // M5: toggles the Go menu
    );
    Row::new(children![logo, ui::bold(&app, theme::TEXT_SIZE), go])
        .gap(b::GAP)
        .align(Center)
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
        |_| {}, // M5: toggles the control center
    );
    // `.status { margin: 0 6px }`: the 6px between the status row and the button
    let margin = Rectangle::new().width(b::STATUS_MARGIN).height(1.0);
    Row::new(children![status(), margin, cc, clock()]).align(Center)
}

/// Status indicators, not clickable: VPNs only while connected, ethernet dim
/// while disconnected, then the volume glyph.
fn status() -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    if Mullvad::read().state == "connected" {
        items.push(Box::new(ui::icon("mullvad", b::STATUS_ICON)));
    }
    if Tailscale::read().state == "Running" {
        items.push(Box::new(ui::icon("tailscale", b::STATUS_ICON)));
    }
    let eth_on = Wired::read().eth.on;
    let eth = ui::icon("ethernet", b::STATUS_ICON);
    items.push(Box::new(if eth_on { eth } else { eth.opacity(b::OFF_OPACITY) }));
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
