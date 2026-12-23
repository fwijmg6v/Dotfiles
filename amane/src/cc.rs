//! Control center, cards in a frosted panel at the top right. First a grid of two
//! columns: the connection toggles on the left; on the right the player, two
//! toggles tall, and two buttons (clipboard to the phone, and a free one). Under it
//! DDC brightness of its own monitor and sound (speaker level, and which apps
//! record the mic). Opens from the bar's control-center button or `amane ipc call
//! toggle-cc`; closes like the menus (button again, Escape after clicking into
//! it, `amane ipc call close-menus`).
//!
//! Rectangles need explicit heights in Amane, so every card returns its height
//! (built from measured text line heights) and the window is exactly that tall.

use amane::{
    Audio, Center, Color, Column, Horizontal, Image, Key, Keyboard, Layer, LayerWindow, Margin,
    Media, Monitor, Parent, Rectangle, Row, Service, Start, Text, Vertical, Widget, children,
};

use crate::parse::{Tailnet, Vpn};
use crate::services::clipboard_push::{self, ClipboardPush, Push};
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

    let (grid, mut content) = grid(monitor_name);
    let mut column = children![grid];
    for (card, height) in display(monitor_name)
        .into_iter()
        .chain([sound(monitor_name)])
    {
        column.push(Box::new(card));
        content += cc::CARD_GAP + height;
    }
    let height = content + 2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + cc::PAD);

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

// ---------------- grid ----------------

/// The tiles at the top, and their height.
fn grid(monitor: &str) -> (Row, f32) {
    let tile_h = tile_height();
    let player_h = 2.0 * tile_h + cc::CARD_GAP;
    let buttons = Row::new(children![
        push_button(monitor, tile_h),
        spare_button(tile_h)
    ])
    .gap(cc::CARD_GAP);
    let right = Column::new(children![player(monitor, player_h), buttons]).gap(cc::CARD_GAP);
    let left = Column::new(connections(monitor, tile_h)).gap(cc::CARD_GAP);
    let row = Row::new(children![left, right]).gap(cc::CARD_GAP);
    (row, player_h + cc::CARD_GAP + tile_h)
}

/// Height of a connection tile: its bubble or two lines of text, and padding.
fn tile_height() -> f32 {
    let text = ui::line_height(theme::TEXT_SIZE, true) + ui::line_height(cc::SMALL, false);
    2.0 * cc::CARD_PAD + cc::BUBBLE.max(text)
}

/// A card in the grid, `width` × `height`.
fn tile(width: f32, height: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .fill(theme::CARD)
        .radius(cc::CARD_RADIUS)
}

/// A tile that lights up on hover (`key` names it) and runs `action`.
fn tile_button(monitor: &str, key: String, width: f32, height: f32, action: fn()) -> Rectangle {
    let hovered = hover::amount(monitor, &key);
    tile(width, height)
        .fill(ui::mix(theme::CARD, cc::TILE_HOVER, hovered))
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| action())
}

/// The three connection toggles, top to bottom.
fn connections(monitor: &str, height: f32) -> Vec<Box<dyn Widget>> {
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

    children![
        connection_tile(
            monitor,
            "ethernet",
            "Ethernet",
            &ethernet_subtitle,
            ethernet_on,
            height,
            net::toggle_ethernet,
        ),
        connection_tile(
            monitor,
            "tailscale",
            "Tailscale",
            tailscale_subtitle,
            tailscale_on,
            height,
            net::toggle_tailscale,
        ),
        connection_tile(
            monitor,
            "mullvad",
            "Mullvad",
            vpn_subtitle,
            vpn_on,
            height,
            net::toggle_mullvad,
        ),
    ]
}

/// Subtitle while a clicked toggle is on its way.
fn transition(on: bool) -> &'static str {
    if on {
        "Connecting…"
    } else {
        "Disconnecting…"
    }
}

/// One connection: round icon (ice with a dark icon when on), name and status; a
/// click runs `toggle`.
fn connection_tile(
    monitor: &str,
    icon: &str,
    title: &str,
    subtitle: &str,
    on: bool,
    height: f32,
    toggle: fn(),
) -> Rectangle {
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
    let text_w = cc::TILE_INNER - cc::BUBBLE - cc::INNER_GAP;
    let text = Column::new(children![
        line(ui::bold(title, theme::TEXT_SIZE), text_w, theme::TEXT_SIZE),
        line(dim(subtitle), text_w, cc::SMALL),
    ]);
    tile_button(monitor, format!("cc-{icon}"), cc::TILE, height, toggle)
        .padding(cc::CARD_PAD)
        .align_child(Start, Center)
        .child(
            Row::new(children![bubble, text])
                .gap(cc::INNER_GAP)
                .align(Center),
        )
}

/// One line of `size` px text, cut to `width`.
fn line(text: Text, width: f32, size: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(ui::line_height(size, false))
        .child(text.elide())
}

/// Sends the clipboard to the phone; the icon tells how it went.
fn push_button(monitor: &str, height: f32) -> Rectangle {
    let state = ClipboardPush::read().state;
    let icon = match state {
        Push::Idle => ui::label(cc::PUSH, theme::ICON_SIZE),
        Push::Sending => ui::dim(cc::PUSH, theme::ICON_SIZE),
        Push::Sent => ui::label(cc::PUSH_SENT, theme::ICON_SIZE).color(Color::from(theme::ACCENT)),
        Push::Failed => ui::label(cc::PUSH_FAILED, theme::ICON_SIZE),
    };
    let key = String::from("cc-push");
    tile_button(monitor, key, cc::SMALL_TILE, height, clipboard_push::push)
        .align_child(Center, Center)
        .child(icon)
}

/// Holds the place of a button that doesn't exist yet.
fn spare_button(height: f32) -> Rectangle {
    tile(cc::SMALL_TILE, height)
        .opacity(theme::FADED)
        .align_child(Center, Center)
        .child(ui::label(cc::SPARE, theme::ICON_SIZE))
}

// ---------------- display (DDC brightness) ----------------

/// Brightness of the monitor this panel is on; no card if it doesn't answer
/// DDC/CI.
fn display(monitor: &str) -> Option<Card> {
    let ddc = Ddc::read();
    let display = ddc.displays.iter().find(|d| d.name == monitor)?;
    let (bus, level) = (display.bus, display.value as f32 / display.max as f32);
    drop(ddc);

    let icon_w = ui::text_width(cc::BRIGHTNESS, theme::ICON_SIZE);
    let slider_w = cc::CARD_INNER - icon_w - cc::INNER_GAP;
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let line = Row::new(children![
        ui::label(cc::BRIGHTNESS, theme::ICON_SIZE),
        ui::slider(slider_w, level, move |f| ddc::set(bus, f))
    ])
    .gap(cc::INNER_GAP)
    .align(Center);

    let height = ui::line_height(theme::TEXT_SIZE, true) + cc::SECTION_GAP + line_h;
    let column =
        Column::new(children![ui::bold("Display", theme::TEXT_SIZE), line]).gap(cc::SECTION_GAP);
    Some(card(column, height))
}

// ---------------- sound ----------------

/// Speaker mute button and volume slider; under them the apps recording the
/// mic, while any do.
fn sound(monitor: &str) -> Card {
    let audio = Audio::read();
    let (volume, muted) = (audio.volume(), audio.muted());
    drop(audio);
    let mic_apps = MicUse::read().apps.join(", ");

    let speaker = parse::volume_glyph(volume, muted);
    let glyph_w = ui::text_width(speaker, theme::ICON_SIZE);
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let button = ui::pill_button(
        monitor,
        "cc-mute",
        ui::label(speaker, theme::ICON_SIZE),
        glyph_w,
        0.0,
        line_h,
        |_| Audio::toggle_mute(),
    );
    let slider_w = cc::CARD_INNER - glyph_w - cc::INNER_GAP;
    let slider = ui::slider(slider_w, f32::from(volume) / 100.0, |f| {
        Audio::set_volume((f * 100.0).round() as u8);
    });
    let line = Row::new(children![button, slider])
        .gap(cc::INNER_GAP)
        .align(Center);

    let mut items = children![ui::bold("Sound", theme::TEXT_SIZE), line];
    let mut height = ui::line_height(theme::TEXT_SIZE, true) + cc::SECTION_GAP + line_h;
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

// ---------------- player ----------------

/// The active player: cover, title and artist, progress and controls. Without a
/// title it only says so, to keep the grid whole.
fn player(monitor: &str, height: f32) -> Rectangle {
    let tile = tile(cc::TILE, height).padding(cc::CARD_PAD);
    let media = Media::read();
    if media.title().is_empty() {
        return tile
            .align_child(Center, Center)
            .child(dim("Nothing playing"));
    }
    let title = media.title().to_owned();
    let artist = media.artist().to_owned();
    let art_url = media.art_url().to_owned();
    let progress = parse::progress(media.position(), media.length());
    let playing = media.playing();
    drop(media);

    // the cover takes the height that the rows under it leave
    let button_h = ui::line_height(theme::ICON_SIZE, false);
    let art = height - 2.0 * cc::CARD_PAD - button_h - cc::PROGRESS - 2.0 * cc::SECTION_GAP;
    let text_w = cc::TILE_INNER - art - cc::INNER_GAP;
    let mut text = children![line(
        ui::bold(&title, theme::TEXT_SIZE),
        text_w,
        theme::TEXT_SIZE
    )];
    if !artist.is_empty() {
        text.push(Box::new(line(dim(&artist), text_w, cc::SMALL)));
    }
    let track = Row::new(children![
        cover_square(&CoverArt::read(), &art_url, art),
        Column::new(text)
    ])
    .gap(cc::INNER_GAP)
    .align(Center);

    // a stream has no length: its line stays empty, the rest where it is
    let progress = match progress {
        Some(fraction) => ui::line_meter(cc::TILE_INNER, fraction, cc::PROGRESS),
        None => Rectangle::new().width(cc::TILE_INNER).height(cc::PROGRESS),
    };

    let play = if playing { cc::PAUSE } else { cc::PLAY };
    let buttons = Row::new(children![
        media_button(monitor, "cc-prev", cc::PREV, button_h, Media::previous),
        media_button(monitor, "cc-play", play, button_h, Media::play_pause),
        media_button(monitor, "cc-next", cc::NEXT, button_h, Media::next),
    ])
    .gap(cc::MEDIA_GAP);
    let controls = Rectangle::new()
        .width(cc::TILE_INNER)
        .height(button_h)
        .align_child(Center, Center)
        .child(buttons);

    tile.child(Column::new(children![track, progress, controls]).gap(cc::SECTION_GAP))
}

/// The cover, `size` px square. A note while it is missing or still belongs to
/// the last track.
fn cover_square(art: &CoverArt, url: &str, size: f32) -> Rectangle {
    let square = Rectangle::new()
        .width(size)
        .height(size)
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
