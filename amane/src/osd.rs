//! Volume and mic OSD: a short pill above the dock, on the focused monitor,
//! for a moment after the volume, mute or mic mute changes (from any source:
//! keys, pavucontrol, the control center). Speaker glyph and level meter; or
//! the mic glyph and whether it's muted. Not shown on a monitor whose control
//! center or volume popup is open (they already show the level).
//!
//! Feedback only: click-through, never takes the keyboard, and hidden it is the
//! same inert 1×1 window as a closed popup.

use amane::{
    Center, Horizontal, Keyboard, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle,
    Row, Service, Vertical, Widget, Zone, children,
};

use crate::services::leaving::Leaving;
use crate::services::osd::{Kind, Osd, Sample};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, edge, osd};
use crate::{parse, ui};

const NAMESPACE: &str = "amane-osd";

pub fn view(monitor: &Monitor) -> LayerWindow {
    let Some((kind, sample)) = Osd::read().shown() else {
        return closed(NAMESPACE);
    };
    let focused = state::focused_monitor();
    let elsewhere = !focused.is_empty() && focused != monitor.name;
    let menus = Menus::read();
    let level_shown = [Menu::Cc, Menu::Volume]
        .iter()
        .any(|&menu| menus.is_open(menu, &monitor.name));
    drop(menus);
    let leaving = Leaving::read();
    let place_taken = leaving
        .wait
        .as_ref()
        .is_some_and(|wait| wait.monitor == monitor.name);
    drop(leaving);
    if elsewhere || level_shown || place_taken {
        return closed(NAMESPACE);
    }

    let (content, content_width) = match kind {
        Kind::Volume => volume(sample),
        Kind::Mic => mic(sample.mic_muted),
    };
    window(NAMESPACE, content, content_width)
        .keyboard(Keyboard::None)
        .click_through()
}

/// EDGE above the dock's reserved strip (Zone::Respect), like the dock above the screen
/// edge.
const MARGIN: Margin = Margin {
    top: 0,
    right: 0,
    bottom: theme::EDGE,
    left: 0,
};

/// Nothing to show: the pill's window while it's hidden.
pub fn closed(namespace: &'static str) -> LayerWindow {
    ui::closed_popup(namespace, Vertical::Bottom, Horizontal::Middle, MARGIN)
}

/// A pill over the dock around `content`, which is `content_width` wide.
pub fn window(
    namespace: &'static str,
    content: impl Widget + 'static,
    content_width: f32,
) -> LayerWindow {
    let content_height = ui::line_height(theme::ICON_SIZE, false);
    let frame = 2.0 * (osd::BORDER + osd::PAD_Y);
    let height = content_height + frame;
    let width = content_width + 2.0 * (osd::BORDER + osd::PAD_X);

    LayerWindow::new()
        .width(width)
        .height(height)
        .align_vertical(Vertical::Bottom)
        .align_horizontal(Horizontal::Middle)
        .margin(MARGIN)
        .layer(Layer::Overlay) // above fullscreen video too
        .space(Zone::Respect)
        .visible(true)
        .namespace(namespace)
        .child(ui::rim(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR_BG)
                .radius(height / 2.0) // a pill, like the dock
                .padding(Padding {
                    top: osd::PAD_Y,
                    right: osd::PAD_X,
                    bottom: osd::PAD_Y,
                    left: osd::PAD_X,
                })
                .align_child(Center, Center)
                .child(content),
            height / 2.0,
            &edge::PANEL,
        ))
}

/// Speaker glyph and meter, and their width. Muted, the meter fades (the glyph
/// is the crossed-out speaker).
fn volume(sample: Sample) -> (Row, f32) {
    let glyph = parse::volume_glyph(sample.volume, sample.muted);
    let glyph_width = ui::text_width(glyph, theme::ICON_SIZE);
    let mut meter = ui::meter(osd::METER, f32::from(sample.volume) / 100.0);
    if sample.muted {
        meter = meter.opacity(theme::FADED);
    }
    let row = Row::new(children![ui::label(glyph, theme::ICON_SIZE), meter])
        .gap(osd::GAP)
        .align(Center);
    (row, glyph_width + osd::GAP + osd::METER)
}

/// Mic glyph and its state, and their width (the pill fits the text, so
/// "Mic on" isn't padded out to "Mic muted").
fn mic(muted: bool) -> (Row, f32) {
    let (glyph, text) = if muted {
        (theme::MIC_OFF, "Mic muted")
    } else {
        (theme::MIC, "Mic on")
    };
    let width =
        ui::text_width(glyph, theme::ICON_SIZE) + osd::GAP + ui::text_width(text, theme::TEXT_SIZE);
    let row = Row::new(children![
        ui::label(glyph, theme::ICON_SIZE),
        ui::bold(text, theme::TEXT_SIZE)
    ])
    .gap(osd::GAP)
    .align(Center);
    (row, width)
}
