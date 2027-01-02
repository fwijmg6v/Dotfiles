//! Volume popup: a pill under the bar's speaker icon, like the volume OSD but
//! with a slider to drag; a click on the speaker mutes, moving the slider unmutes. Opens from that icon or
//! `amane ipc call toggle-volume`; closes like the menus.

use amane::{
    Audio, Center, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Monitor, Parent,
    Rectangle, Row, Service, Vertical, children,
};

use crate::services::clock::Clock;
use crate::state::{self, Menu, Menus};
use crate::theme::{self, volume};
use crate::wheel::{self, Aim};
use crate::{bar, parse, ui};

const NAMESPACE: &str = "amane-volume";

pub fn view(monitor: &Monitor) -> LayerWindow {
    // centred under the speaker icon; the closed popup keeps the same spot
    let margin = Margin {
        top: theme::POPUP_GAP,
        right: bar::volume_menu_right(&Clock::read().text),
        bottom: 0,
        left: 0,
    };
    if !Menus::read().is_open(Menu::Volume, &monitor.name) {
        return ui::closed_popup(NAMESPACE, Vertical::Top, Horizontal::Right, margin);
    }

    let (line, line_height) = line(&monitor.name, "volume-mute", volume::INNER);
    let box_height = line_height + 2.0 * (theme::POPUP_BORDER + volume::PAD_Y);

    LayerWindow::new()
        .width(volume::WIDTH)
        .height(box_height + 2.0 * theme::POPUP_MARGIN)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Right)
        .margin(margin)
        .layer(Layer::Overlay)
        // keys only after a click into the popup, never a grab (see menus.rs)
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                state::close();
            }
        })
        .visible(true) // closed returned early (ui::closed_popup)
        .namespace(NAMESPACE)
        .child(ui::popup_box(
            volume::PAD_Y,
            box_height / 2.0, // a pill, like the OSD
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .align_child(Center, Center)
                .child(line),
        ))
}

/// Sets the volume, and turns the sound on if it was muted: who moves the level wants to
/// hear it. Not with `Audio::toggle_mute`: the slider's next event can come before the
/// shell knows about the first, and would mute again.
fn set(level: u8) {
    Audio::set_volume(level);
    if Audio::read().muted() {
        amane::spawn("pactl set-sink-mute @DEFAULT_SINK@ 0");
    }
}

/// The wheel over the bar's speaker: up is louder, STEP at a time. The OSD shows it.
pub fn scrolled(lines: f32) {
    static AIM: Aim = Aim::new();
    let steps = wheel::steps("speaker", lines);
    if steps != 0 {
        let from = AIM.start(i64::from(Audio::read().volume()));
        let level = (from - i64::from(steps * volume::STEP)).clamp(0, 100);
        AIM.set(level);
        set(level as u8);
    }
}

/// The speaker (a click mutes) and the volume slider, together `width` wide, and
/// their height. `key` names the speaker for its hover. Also the control
/// center's Sound card.
pub fn line(monitor: &str, key: &str, width: f32) -> (Row, f32) {
    let audio = Audio::read();
    let (level, muted) = (audio.volume(), audio.muted());
    drop(audio);

    let speaker = parse::volume_glyph(level, muted);
    let glyph_width = ui::text_width(speaker, theme::ICON_SIZE);
    let height = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let button = ui::pill_button(
        monitor,
        key,
        ui::label(speaker, theme::ICON_SIZE),
        glyph_width,
        0.0,
        height,
        |_| Audio::toggle_mute(),
    );
    let slider = ui::slider(
        width - glyph_width - volume::GAP,
        f32::from(level) / 100.0,
        |f| set((f * 100.0).round() as u8),
    );
    let row = Row::new(children![button, slider])
        .gap(volume::GAP)
        .align(Center);
    (row, height)
}
