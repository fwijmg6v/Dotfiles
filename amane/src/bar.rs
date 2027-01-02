//! Top bar, one per monitor: logo, focused app and the Go
//! button on the left; status, control-center button and clock on the right.

use amane::{
    Audio, Center, Color, End, Full, Layer, LayerWindow, Monitor, Padding, Parent, Rectangle, Row,
    Service, Start, Vertical, Widget, Zone, children,
};

use crate::parse;
use crate::services::clock::Clock;
use crate::services::focus::Focus;
use crate::services::mic::MicUse;
use crate::services::net::{Mullvad, Tailscale, Wired};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, bar, volume};
use crate::ui;

pub fn view(monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(theme::BAR_HEIGHT)
        .align_vertical(Vertical::Top)
        .layer(Layer::Top) // above windows, below fullscreen
        .space(Zone::Reserve)
        .namespace("amane-bar")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR_BG)
                .padding(Padding {
                    top: 0.0,
                    right: bar::PAD_X,
                    bottom: 0.0,
                    left: bar::PAD_X,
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
        ui::label(bar::LOGO, theme::ICON_SIZE),
        ui::text_width(bar::LOGO, theme::ICON_SIZE),
        bar::LOGO_PAD_X,
        bar::LOGO_HEIGHT,
        toggle(Menu::Power, monitor),
    );
    let logo = lit_while_open(logo, Menu::Power, monitor);
    let go = ui::pill_button(
        monitor,
        "go",
        ui::label("Go", theme::TEXT_SIZE),
        ui::text_width("Go", theme::TEXT_SIZE),
        bar::ITEM_PAD_X,
        bar::ITEM_HEIGHT,
        toggle(Menu::Go, monitor),
    );
    let go = lit_while_open(go, Menu::Go, monitor);
    Row::new(children![logo, ui::bold(&app, theme::TEXT_SIZE), go])
        .gap(bar::GAP)
        .align(Center)
}

/// Keeps `button` lit, as on hover, while its `menu` is open on `monitor`.
fn lit_while_open(button: Rectangle, menu: Menu, monitor: &str) -> Rectangle {
    if Menus::read().is_open(menu, monitor) {
        button.fill(theme::HOVER)
    } else {
        button
    }
}

/// A click handler that toggles `menu` on `monitor`.
fn toggle(menu: Menu, monitor: &str) -> impl Fn(amane::Button) + 'static {
    let monitor = monitor.to_owned();
    move |_| state::toggle(menu, &monitor)
}

/// Left edge of the Go menu window: under the Go button, which sits after the
/// logo and the app name (all widths are known: monospace font). 2 px
/// left of the button so the menu box lines up as the power menu does under the
/// logo (window x 8 + 4 margin = 12, logo at 10).
pub fn go_menu_x(app: &str) -> i32 {
    let logo = ui::text_width(bar::LOGO, theme::ICON_SIZE) + 2.0 * bar::LOGO_PAD_X;
    let go_left = bar::PAD_X + logo + bar::GAP + ui::text_width(app, theme::TEXT_SIZE) + bar::GAP;
    (go_left - 2.0).round() as i32
}

/// Right margin of the volume popup's window: centred under the speaker icon,
/// which has the control-center button and the clock on its right.
pub fn volume_menu_right(clock: &str) -> i32 {
    let clock = ui::text_width(clock, theme::TEXT_SIZE) + 2.0 * bar::ITEM_PAD_X;
    let cc = bar::STATUS_ICON + 2.0 * bar::ITEM_PAD_X;
    // every volume glyph is one character wide
    let speaker = ui::text_width(parse::volume_glyph(0, false), theme::ICON_SIZE);
    let centre = bar::PAD_X + clock + cc + bar::SPEAKER_PAD_X + speaker / 2.0;
    (centre - volume::WIDTH / 2.0).round() as i32
}

/// Status icons, the volume and control-center buttons and the clock.
fn right(monitor: &str) -> Row {
    let cc = ui::pill_button(
        monitor,
        "cc",
        ui::icon("control", bar::STATUS_ICON),
        bar::STATUS_ICON,
        bar::ITEM_PAD_X,
        bar::ITEM_HEIGHT,
        toggle(Menu::Cc, monitor),
    );
    let cc = lit_while_open(cc, Menu::Cc, monitor);
    // the speaker's pill takes SPEAKER_PAD_X of the space before its icon
    let gap = Rectangle::new()
        .width(bar::STATUS_GAP - bar::SPEAKER_PAD_X)
        .height(1.0);
    Row::new(children![
        status(),
        gap,
        speaker(monitor),
        cc,
        clock(monitor)
    ])
    .align(Center)
}

/// Status indicators, not clickable: the mic while an app records it (orange
/// while live, dim mic-off while muted), VPNs only while on (or just switched
/// on), then ethernet, dim while off.
fn status() -> Row {
    let mut items: Vec<Box<dyn Widget>> = Vec::new();
    if MicUse::read().recording {
        let (glyph, color) = if Audio::read().microphone_muted() {
            (theme::MIC_OFF, theme::DIM)
        } else {
            (theme::MIC, theme::MIC_LIVE)
        };
        items.push(Box::new(
            ui::label(glyph, theme::ICON_SIZE).color(Color::from(color)),
        ));
    }
    if Mullvad::read().shown_on() {
        items.push(Box::new(ui::icon("mullvad", bar::STATUS_ICON)));
    }
    if Tailscale::read().shown_on() {
        items.push(Box::new(ui::icon("tailscale", bar::STATUS_ICON)));
    }
    let ethernet_on = Wired::read().shown_on();
    let ethernet = ui::icon("ethernet", bar::STATUS_ICON);
    items.push(Box::new(if ethernet_on {
        ethernet
    } else {
        ethernet.opacity(bar::OFF_OPACITY)
    }));
    Row::new(items).gap(bar::STATUS_GAP).align(Center)
}

/// The volume glyph; a click opens the volume popup, the wheel changes the volume.
fn speaker(monitor: &str) -> Rectangle {
    let audio = Audio::read();
    let glyph = parse::volume_glyph(audio.volume(), audio.muted());
    drop(audio);
    let button = ui::pill_button(
        monitor,
        "speaker",
        ui::label(glyph, theme::ICON_SIZE),
        ui::text_width(glyph, theme::ICON_SIZE),
        bar::SPEAKER_PAD_X,
        bar::ITEM_HEIGHT,
        toggle(Menu::Volume, monitor),
    )
    .on_scroll(|scroll| crate::volume::scrolled(scroll.y));
    lit_while_open(button, Menu::Volume, monitor)
}

/// The clock; a click opens the calendar. Its text ends where it always did
/// (ITEM_PAD_X inside the bar's PAD_X), the hover pill around it.
fn clock(monitor: &str) -> Rectangle {
    let clock = Clock::read().text.clone();
    let button = ui::pill_button(
        monitor,
        "clock",
        ui::label(&clock, theme::TEXT_SIZE),
        ui::text_width(&clock, theme::TEXT_SIZE),
        bar::ITEM_PAD_X,
        bar::ITEM_HEIGHT,
        toggle(Menu::Calendar, monitor),
    );
    lit_while_open(button, Menu::Calendar, monitor)
}

#[cfg(test)]
mod tests {
    use super::{go_menu_x, volume_menu_right};

    #[test]
    fn go_menu_under_go_button() {
        // 10 + (13.2 + 24) + 6 + 7 × 7.8 + 6 - 2 = 111.8
        assert_eq!(go_menu_x("Desktop"), 112);
        assert_eq!(go_menu_x("Ghostty"), 112);
        assert_eq!(go_menu_x(""), 57);
    }

    #[test]
    fn volume_menu_under_speaker() {
        // centre 10 + (17 × 7.8 + 20) + 36 + 6 + 6.6 = 211.2; half the window 139
        assert_eq!(volume_menu_right("Thu 24 Dec  00:19"), 72);
    }
}
