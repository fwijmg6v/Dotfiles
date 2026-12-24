//! Volume and mic OSD: a short pill above the dock, on the focused monitor,
//! for a moment after the volume, mute or mic mute changes (from any source:
//! keys, pavucontrol, the control center). Speaker glyph, level meter and
//! percent; or the mic glyph and whether it's muted. Not shown on a monitor
//! whose control center is open (its Sound card already shows the level).
//!
//! Feedback only: click-through, never takes the keyboard, and hidden it is the
//! same inert 1×1 window as a closed popup.

use amane::{
    Center, End, Horizontal, Keyboard, Layer, LayerWindow, Margin, Monitor, Padding, Parent,
    Rectangle, Row, Service, Vertical, Zone, children,
};

use crate::services::osd::{Kind, Osd, Sample};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, osd};
use crate::{parse, ui};

const NAMESPACE: &str = "amane-osd";

pub fn view(monitor: &Monitor) -> LayerWindow {
    // EDGE above the dock's reserved strip (Zone::Respect), like the dock above
    // the screen edge
    let margin = Margin {
        top: 0,
        right: 0,
        bottom: theme::EDGE,
        left: 0,
    };
    let Some((kind, sample)) = Osd::read().shown() else {
        return ui::closed_popup(NAMESPACE, Vertical::Bottom, Horizontal::Middle, margin);
    };
    let focused = state::focused_monitor();
    let elsewhere = !focused.is_empty() && focused != monitor.name;
    if elsewhere || Menus::read().is_open(Menu::Cc, &monitor.name) {
        return ui::closed_popup(NAMESPACE, Vertical::Bottom, Horizontal::Middle, margin);
    }

    let (content, content_width) = match kind {
        Kind::Volume => volume(sample),
        Kind::Mic => mic(sample.mic_muted),
    };
    let content_height = ui::line_height(theme::ICON_SIZE, false);
    let frame = 2.0 * (osd::BORDER + osd::PAD_Y);
    let height = content_height + frame;
    let width = content_width + 2.0 * (osd::BORDER + osd::PAD_X);

    LayerWindow::new()
        .width(width)
        .height(height)
        .anchor_vertical(Vertical::Bottom)
        .anchor_horizontal(Horizontal::Middle)
        .margin(margin)
        .layer(Layer::Overlay) // above fullscreen video too
        .space(Zone::Respect)
        .keyboard(Keyboard::None)
        .click_through()
        .visible(true) // hidden returned early (ui::closed_popup)
        .namespace(NAMESPACE)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR_BG)
                .radius(height / 2.0) // a pill, like the dock
                .border(osd::BORDER, theme::INACTIVE_BORDER)
                .padding(Padding {
                    top: osd::PAD_Y,
                    right: osd::PAD_X,
                    bottom: osd::PAD_Y,
                    left: osd::PAD_X,
                })
                .align_child(Center, Center)
                .child(content),
        )
}

/// Speaker glyph, meter and percent, and their width. The percent sits in a
/// box as wide as "100", so the pill keeps its width; muted, the meter fades
/// and the percent dims (the glyph is the crossed-out speaker).
fn volume(sample: Sample) -> (Row, f32) {
    let glyph = parse::volume_glyph(sample.volume, sample.muted);
    let glyph_width = ui::text_width(glyph, theme::ICON_SIZE);
    let number_width = ui::text_width("100", theme::TEXT_SIZE);
    let meter = ui::meter(osd::METER, f32::from(sample.volume) / 100.0);
    let percent = sample.volume.to_string();
    let (meter, number) = if sample.muted {
        (
            meter.opacity(theme::FADED),
            ui::dim(&percent, theme::TEXT_SIZE),
        )
    } else {
        (meter, ui::label(&percent, theme::TEXT_SIZE))
    };
    let number = Rectangle::new()
        .width(number_width)
        .height(ui::line_height(theme::TEXT_SIZE, false))
        .align_child(End, Center)
        .child(number);
    let row = Row::new(children![ui::label(glyph, theme::ICON_SIZE), meter, number])
        .gap(osd::GAP)
        .align(Center);
    (
        row,
        glyph_width + osd::METER + number_width + 2.0 * osd::GAP,
    )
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
