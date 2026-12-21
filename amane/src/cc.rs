//! Control center: connection toggles, DDC brightness of its own monitor, sound
//! (speaker and mic levels, and which apps record the mic) and now playing, as
//! cards in a frosted panel at the top right. Opens from the bar's control-center button or `amane ipc call
//! toggle-cc`; closes like the menus (button again, Escape after clicking into
//! it, `amane ipc call close-menus`).
//!
//! Rectangles need explicit heights in Amane, so every card returns its height
//! (built from measured text line heights) and the window is exactly that tall.

use std::time::Duration;

use amane::{
    Audio, Center, Column, End, Horizontal, Image, Key, Keyboard, Layer, LayerWindow, Margin,
    Media, MediaPlayer, Monitor, Padding, Parent, Rectangle, Row, Service, Start, Text, Vertical,
    Widget, children,
};

use crate::parse::{Tailnet, Vpn};
use crate::services::cover_art::CoverArt;
use crate::services::ddc::{self, Ddc};
use crate::services::mic::MicUse;
use crate::services::net::{self, Mullvad, Tailscale, Wired};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, cc};
use crate::{hover, parse, ui};

/// A card and its height.
type Card = (Rectangle, f32);

pub fn view(monitor: &Monitor) -> LayerWindow {
    let monitor_name = monitor.name.as_str();
    // top right, under the bar; the closed popup keeps the same spot
    let margin = Margin {
        top: theme::POPUP_GAP,
        right: theme::EDGE,
        bottom: 0,
        left: 0,
    };
    if !Menus::read().is_open(Menu::Cc, monitor_name) {
        return ui::closed_popup("amane-cc", Vertical::Top, Horizontal::Right, margin);
    }

    let mut cards = vec![connections(monitor_name)];
    cards.extend(display(monitor_name));
    cards.push(sound(monitor_name));
    cards.extend(now_playing(monitor_name));

    let content: f32 = cards.iter().map(|(_, h)| h).sum::<f32>()
        + cc::CARD_GAP * cards.len().saturating_sub(1) as f32;
    let height = content + 2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + cc::PAD);
    let column: Vec<Box<dyn Widget>> = cards
        .into_iter()
        .map(|(card, _)| Box::new(card) as Box<dyn Widget>)
        .collect();

    LayerWindow::new()
        .width(cc::WIDTH)
        .height(height)
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Right)
        .margin(margin)
        .layer(Layer::Overlay)
        // keys only after a click into the panel, never a grab (see menus.rs)
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                state::close();
            }
        })
        .visible(true) // closed returned early (ui::closed_popup)
        .namespace("amane-cc")
        .child(ui::popup_box(
            cc::PAD,
            Column::new(column).gap(cc::CARD_GAP),
        ))
}

/// A card: a faint rounded box with CARD_PAD around `content`.
fn card(content: impl Widget + 'static, content_height: f32) -> Card {
    let height = content_height + 2.0 * cc::CARD_PAD;
    let rect = Rectangle::new()
        .width(cc::INNER)
        .height(height)
        .fill(theme::CARD)
        .radius(cc::CARD_RADIUS)
        .padding(cc::CARD_PAD)
        .child(content);
    (rect, height)
}

fn dim(text: &str) -> amane::Text {
    ui::dim(text, cc::SMALL)
}

// ---------------- connections ----------------

fn connections(monitor: &str) -> Card {
    let wired = Wired::read();
    let ethernet_on = wired.shown_on();
    let ethernet_subtitle = match wired.pending_on() {
        Some(on) => String::from(transition(on)),
        None if wired.ethernet.on => wired.ethernet.connection.clone(),
        None if wired.ethernet.device.is_empty() => String::from("No adapter"),
        None => String::from("Not connected"),
    };
    drop(wired);

    let mullvad = Mullvad::read();
    let vpn_on = mullvad.shown_on();
    let vpn_subtitle = match (mullvad.pending_on(), mullvad.state) {
        (Some(on), _) => transition(on),
        (None, Vpn::Connected) => "Connected",
        (None, Vpn::Connecting) => "Connecting…",
        (None, Vpn::Off) => "Off",
    };
    drop(mullvad);

    let tailscale = Tailscale::read();
    let tailscale_on = tailscale.shown_on();
    let tailscale_subtitle = match (tailscale.pending_on(), tailscale.state) {
        (Some(on), _) => transition(on),
        (None, Tailnet::Running) => "Connected",
        (None, Tailnet::NeedsLogin) => "Needs login",
        (None, Tailnet::Off) => "Off",
    };
    drop(tailscale);

    let rows = [
        connection_row(
            monitor,
            "ethernet",
            "Ethernet",
            &ethernet_subtitle,
            ethernet_on,
            net::toggle_ethernet,
        ),
        connection_row(
            monitor,
            "mullvad",
            "Mullvad",
            vpn_subtitle,
            vpn_on,
            net::toggle_mullvad,
        ),
        connection_row(
            monitor,
            "tailscale",
            "Tailscale",
            tailscale_subtitle,
            tailscale_on,
            net::toggle_tailscale,
        ),
    ];
    let height = rows.iter().map(|(_, h)| h).sum::<f32>() + cc::ROW_GAP * 2.0;
    let column: Vec<Box<dyn Widget>> = rows
        .into_iter()
        .map(|(row, _)| Box::new(row) as Box<dyn Widget>)
        .collect();
    card(Column::new(column).gap(cc::ROW_GAP), height)
}

/// Subtitle while a clicked toggle is on its way.
fn transition(on: bool) -> &'static str {
    if on {
        "Connecting…"
    } else {
        "Disconnecting…"
    }
}

/// One connection row: round icon (ice with a dark icon when on), name and
/// status; a click runs `toggle`.
fn connection_row(
    monitor: &str,
    icon: &str,
    title: &str,
    subtitle: &str,
    on: bool,
    toggle: fn(),
) -> Card {
    let key = format!("cc-{icon}");
    let height = 2.0 * cc::ROW_PAD_Y
        + cc::BUBBLE
            .max(ui::line_height(theme::TEXT_SIZE, true) + ui::line_height(cc::SMALL, false));
    let icon_name = if on {
        format!("{icon}-ink")
    } else {
        icon.to_owned()
    };
    let bubble = Rectangle::new()
        .width(cc::BUBBLE)
        .height(cc::BUBBLE)
        .radius(cc::BUBBLE / 2.0)
        .fill(if on { theme::ACCENT } else { cc::BUBBLE_BG })
        .align_child(Center, Center)
        .child(ui::icon(&icon_name, theme::bar::STATUS_ICON));
    let text = Column::new(children![ui::bold(title, theme::TEXT_SIZE), dim(subtitle)]);
    let fill = ui::mix(ui::CLEAR, theme::HOVER, hover::amount(monitor, &key));
    let row = Rectangle::new()
        .width(cc::CARD_INNER)
        .height(height)
        .fill(fill)
        .radius(cc::ROW_RADIUS)
        .padding(Padding {
            top: cc::ROW_PAD_Y,
            right: cc::ROW_PAD_X,
            bottom: cc::ROW_PAD_Y,
            left: cc::ROW_PAD_X,
        })
        .align_child(Start, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| toggle())
        .child(
            Row::new(children![bubble, text])
                .gap(cc::INNER_GAP)
                .align(Center),
        );
    (row, height)
}

// ---------------- display (DDC brightness) ----------------

/// Brightness of the monitor this panel is on; no card if it doesn't answer
/// DDC/CI.
fn display(monitor: &str) -> Option<Card> {
    let display = Ddc::read()
        .displays
        .iter()
        .find(|display| display.name == monitor)?
        .clone();
    let icon_w = ui::text_width(cc::BRIGHTNESS, theme::ICON_SIZE);
    let slider_w = cc::CARD_INNER - icon_w - cc::INNER_GAP;
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);

    let label = if display.model.is_empty() {
        &display.name
    } else {
        &display.model
    };
    let bus = display.bus;
    let level = display.value as f32 / display.max as f32;
    let slider = ui::slider(slider_w, level, move |f| ddc::set(bus, f));
    let line = Row::new(children![
        ui::label(cc::BRIGHTNESS, theme::ICON_SIZE),
        slider
    ])
    .gap(cc::INNER_GAP)
    .align(Center);

    let height = ui::line_height(theme::TEXT_SIZE, true)
        + cc::DISPLAY_GAP
        + ui::line_height(cc::SMALL, false)
        + cc::LABEL_GAP
        + line_h;
    let column = Column::new(children![
        ui::bold("Display", theme::TEXT_SIZE),
        Column::new(children![dim(label), line]).gap(cc::LABEL_GAP)
    ])
    .gap(cc::DISPLAY_GAP);
    Some(card(column, height))
}

// ---------------- sound ----------------

/// Speaker and mic, each a mute button and a level slider; under them the apps
/// recording the mic, while any do.
fn sound(monitor: &str) -> Card {
    let audio = Audio::read();
    let (volume, muted) = (audio.volume(), audio.muted());
    let (mic_volume, mic_muted) = (audio.microphone_volume(), audio.microphone_muted());
    drop(audio);
    let mic_apps = MicUse::read().apps.join(", ");

    let speaker = parse::volume_glyph(volume, muted);
    let mic = if mic_muted {
        theme::MIC_OFF
    } else {
        theme::MIC
    };
    // one width for both glyphs, so the sliders start at the same x
    let glyph_w =
        ui::text_width(speaker, theme::ICON_SIZE).max(ui::text_width(mic, theme::ICON_SIZE));
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let slider_w = cc::CARD_INNER - glyph_w - cc::INNER_GAP;
    let level_line = |key: &str, glyph: &str, toggle: fn(), level: u8, set: fn(u8)| {
        let button = ui::pill_button(
            monitor,
            key,
            ui::label(glyph, theme::ICON_SIZE),
            glyph_w,
            0.0,
            line_h,
            move |_| toggle(),
        );
        let slider = ui::slider(slider_w, f32::from(level) / 100.0, move |f| {
            set((f * 100.0).round() as u8)
        });
        Row::new(children![button, slider])
            .gap(cc::INNER_GAP)
            .align(Center)
    };

    let mut items: Vec<Box<dyn Widget>> = vec![
        Box::new(ui::bold("Sound", theme::TEXT_SIZE)),
        Box::new(level_line(
            "cc-mute",
            speaker,
            Audio::toggle_mute,
            volume,
            Audio::set_volume,
        )),
        Box::new(level_line(
            "cc-mic",
            mic,
            Audio::toggle_microphone_mute,
            mic_volume,
            Audio::set_microphone_volume,
        )),
    ];
    let mut height = ui::line_height(theme::TEXT_SIZE, true) + 2.0 * (cc::SECTION_GAP + line_h);
    if !mic_apps.is_empty() {
        let small_h = ui::line_height(cc::SMALL, false);
        items.push(Box::new(
            Rectangle::new()
                .width(cc::CARD_INNER)
                .height(small_h)
                .child(dim(&format!("In use: {mic_apps}")).elide()),
        ));
        height += cc::SECTION_GAP + small_h;
    }
    card(Column::new(items).gap(cc::SECTION_GAP), height)
}

// ---------------- now playing ----------------

/// The active player, track and controls, only while there's a title.
fn now_playing(monitor: &str) -> Option<Card> {
    let media = Media::read();
    if media.title().is_empty() {
        return None;
    }
    let player = media.active().map_or("", MediaPlayer::identity).to_owned();
    let title = media.title().to_owned();
    let artist = media.artist().to_owned();
    let art_url = media.art_url().to_owned();
    let (position, length) = (media.position(), media.length());
    let playing = media.playing();
    drop(media);

    let title_h = ui::line_height(theme::TEXT_SIZE, true);
    let small_h = ui::line_height(cc::SMALL, false);
    let mut header = children![ui::bold("Now Playing", theme::TEXT_SIZE)];
    if !player.is_empty() {
        header.push(Box::new(dim(&player).elide()));
    }
    let header = Row::new(header).gap(cc::INNER_GAP).align(Center);

    let cover = cover_square(&CoverArt::read(), &art_url);
    let text = track_text(&title, &artist, title_h, small_h);
    let track = Row::new(children![cover, text])
        .gap(cc::INNER_GAP)
        .align(Center);
    let mut rows = children![header, track];
    let progress = parse::progress(position, length);
    if let Some(fraction) = progress {
        rows.push(Box::new(progress_row(position, length, fraction, small_h)));
    }

    let button_height = ui::line_height(theme::ICON_SIZE, false) + 2.0 * cc::MEDIA_PAD_Y;
    let buttons = Row::new(children![
        media_button(monitor, "cc-prev", cc::PREV, button_height, Media::previous),
        media_button(
            monitor,
            "cc-play",
            if playing { cc::PAUSE } else { cc::PLAY },
            button_height,
            Media::play_pause
        ),
        media_button(monitor, "cc-next", cc::NEXT, button_height, Media::next),
    ])
    .gap(cc::MEDIA_GAP)
    .align(Center);
    let controls = Rectangle::new()
        .width(cc::CARD_INNER)
        .height(button_height)
        .align_child(Center, Center)
        .child(buttons);

    rows.push(Box::new(controls));
    let height = now_playing_height(
        title_h,
        small_h,
        button_height,
        !artist.is_empty(),
        progress.is_some(),
    );
    Some(card(Column::new(rows).gap(cc::SECTION_GAP), height))
}

/// Height inside the card's padding. The header and track title use the
/// same line height, and only a known length adds a row and its gap.
fn now_playing_height(
    title_h: f32,
    small_h: f32,
    button_height: f32,
    has_artist: bool,
    has_progress: bool,
) -> f32 {
    let text_h = title_h + if has_artist { small_h } else { 0.0 };
    let mut height = title_h + cc::ART.max(text_h) + button_height + 2.0 * cc::SECTION_GAP;
    if has_progress {
        height += cc::SECTION_GAP + small_h.max(cc::PROGRESS);
    }
    height
}

/// A note while the cover is missing or still belongs to the last track.
fn cover_square(art: &CoverArt, url: &str) -> Rectangle {
    let square = Rectangle::new()
        .width(cc::ART)
        .height(cc::ART)
        .radius(cc::ART_RADIUS)
        .fill(cc::BUBBLE_BG);
    match &art.path {
        Some(path) if art.url == url => square.child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .radius(cc::ART_RADIUS)
                .fill(Image::cover(path).thumbnail(cc::ART_THUMB, cc::ART_THUMB)),
        ),
        _ => square
            .align_child(Center, Center)
            .child(ui::dim(cc::MUSIC, theme::ICON_SIZE)),
    }
}

/// Title and optional artist, each cut to fit beside the cover.
fn track_text(title: &str, artist: &str, title_h: f32, small_h: f32) -> Column {
    let line = |text: Text, height: f32| {
        Rectangle::new()
            .width(cc::CARD_INNER - cc::ART - cc::INNER_GAP)
            .height(height)
            .child(text.elide())
    };
    let mut lines = children![line(ui::bold(title, theme::TEXT_SIZE), title_h)];
    if !artist.is_empty() {
        lines.push(Box::new(line(dim(artist), small_h)));
    }
    Column::new(lines)
}

/// Both times get the total's width, so the line stays put as the song plays.
fn progress_row(position: Duration, length: Duration, fraction: f32, small_h: f32) -> Row {
    let total = parse::media_time(length);
    let time_w = ui::text_width(&total, cc::SMALL);
    let line_w = cc::CARD_INNER - 2.0 * time_w - 2.0 * cc::INNER_GAP;
    let elapsed = Rectangle::new()
        .width(time_w)
        .height(small_h)
        .align_child(End, Center)
        .child(dim(&parse::media_time(position)));
    let total = Rectangle::new()
        .width(time_w)
        .height(small_h)
        .align_child(Start, Center)
        .child(dim(&total));
    Row::new(children![
        elapsed,
        ui::line_meter(line_w, fraction, cc::PROGRESS),
        total
    ])
    .gap(cc::INNER_GAP)
    .align(Center)
}

fn media_button(monitor: &str, key: &str, glyph: &str, height: f32, action: fn()) -> Rectangle {
    ui::pill_button(
        monitor,
        key,
        ui::label(glyph, theme::ICON_SIZE),
        ui::text_width(glyph, theme::ICON_SIZE),
        cc::MEDIA_PAD_X,
        height,
        move |_| action(),
    )
    .radius(cc::MEDIA_RADIUS) // `.media { border-radius: 8px }`
}

#[cfg(test)]
mod tests {
    use super::{cc, now_playing_height};

    #[test]
    fn now_playing_rows_and_gaps() {
        let (title, small, buttons) = (16.0, 14.0, 32.0);
        let base = title + cc::ART + buttons + 2.0 * cc::SECTION_GAP;
        assert_eq!(
            now_playing_height(title, small, buttons, false, false),
            base
        );
        assert_eq!(now_playing_height(title, small, buttons, true, false), base);
        assert_eq!(
            now_playing_height(title, small, buttons, true, true),
            base + cc::SECTION_GAP + small
        );
        assert_eq!(
            now_playing_height(title, cc::PROGRESS / 2.0, buttons, false, true),
            base + cc::SECTION_GAP + cc::PROGRESS
        );
        // A tall font can put the text column past the cover.
        assert_eq!(
            now_playing_height(cc::ART, small, buttons, true, false),
            2.0 * cc::ART + small + buttons + 2.0 * cc::SECTION_GAP
        );
    }
}
