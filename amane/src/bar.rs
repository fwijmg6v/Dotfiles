//! Top bar, one per monitor (eww `bar` window): logo, focused app and the Go
//! button on the left; status, control-center button and clock on the right.

use amane::{
    Center, End, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row, Service,
    Start, Vertical, Widget, Zone, children,
};

use crate::services::clock::Clock;
use crate::services::focus::Focus;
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
                    section(right(), End),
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

fn right() -> Rectangle {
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
