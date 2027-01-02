//! Control center, cards in a frosted panel at the top right. First a grid of two
//! columns: the connection toggles on the left; on the right the player, a square
//! two toggles tall, and two buttons (clipboard to the phone, and a free one). Under it
//! DDC brightness of its own monitor and the speaker level. Opens from the bar's
//! control-center button or `amane ipc call toggle-cc`; closes like the menus
//! (button again, Escape after clicking into it, `amane ipc call close-menus`).
//!
//! Rectangles need explicit heights in Amane, so every card returns its height
//! (built from measured text line heights) and the window is exactly that tall.

use amane::{
    Center, Color, Column, Horizontal, Image, Justify, Key, Keyboard, Layer, LayerWindow, Margin,
    Mask, Media, Monitor, Rectangle, Row, Service, Stack, Start, Text, Vertical, Widget, children,
};

use crate::parse::{Tailnet, Vpn};
use crate::services::clipboard_push::{self, ClipboardPush, Push};
use crate::services::cover_art::CoverArt;
use crate::services::ddc::{self, Ddc};
use crate::services::net::{self, Mullvad, Tailscale, Wired};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, cc, edge};
use crate::{hover, parse, ui, volume};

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
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Right)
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
            cc::PANEL_RADIUS,
            Column::new(column).gap(cc::CARD_GAP),
        ))
}

/// A full-width card: a bold title over `line`, with CARD_PAD around them.
fn titled_card(monitor: &str, key: &str, title: &str, line: Row, line_height: f32) -> Card {
    let title_height = ui::line_height(theme::TEXT_SIZE, true);
    let height = title_height + cc::SECTION_GAP + line_height + 2.0 * cc::CARD_PAD;
    let rect = card_box(monitor, key, cc::INNER, height)
        .padding(cc::CARD_PAD)
        .child(
            Column::new(children![ui::bold(title, theme::TEXT_SIZE), line]).gap(cc::SECTION_GAP),
        );
    (rect, height)
}

/// The box of every card: faint, rounded, with the popups' rim, which lifts it off
/// the panel (nearly black over a dark wallpaper) and glows while the mouse is on
/// the card (also on the controls inside it). `key` names it for that.
fn card_box(monitor: &str, key: &str, width: f32, height: f32) -> Rectangle {
    let rect = Rectangle::new()
        .width(width)
        .height(height)
        .fill(ui::over(theme::CARD, theme::CARD_UNDER))
        .radius(cc::CARD_RADIUS)
        .on_hover(hover::track(monitor, key));
    card_rim(rect, monitor, key)
}

/// The edge of a card, which lights up under the mouse.
fn card_rim(rect: Rectangle, monitor: &str, key: &str) -> Rectangle {
    let amount = hover::amount(monitor, key);
    ui::rim_between(rect, cc::CARD_RADIUS, &edge::CARD, &edge::LIT, amount)
}

fn dim(text: &str) -> amane::Text {
    ui::label(text, cc::SMALL).color(Color::from(cc::SUBTITLE))
}

// ---------------- grid ----------------

/// The tiles at the top, and their height.
fn grid(monitor: &str) -> (Row, f32) {
    let buttons =
        Row::new(children![push_button(monitor), spare_button(monitor)]).gap(cc::CARD_GAP);
    let right = Column::new(children![player(monitor), buttons]).gap(cc::CARD_GAP);
    let left = Column::new(connections(monitor)).gap(cc::CARD_GAP);
    let row = Row::new(children![left, right]).gap(cc::CARD_GAP);
    (row, cc::PLAYER + cc::CARD_GAP + cc::TILE_HEIGHT)
}

/// A card that runs `action` on click.
fn tile_button(monitor: &str, key: &str, width: f32, action: fn()) -> Rectangle {
    card_box(monitor, key, width, cc::TILE_HEIGHT).on_click(move |_| action())
}

/// The three connection toggles, top to bottom.
fn connections(monitor: &str) -> Vec<Box<dyn Widget>> {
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
            net::toggle_ethernet,
        ),
        connection_tile(
            monitor,
            "tailscale",
            "Tailscale",
            tailscale_subtitle,
            tailscale_on,
            net::toggle_tailscale,
        ),
        connection_tile(
            monitor,
            "mullvad",
            "Mullvad",
            vpn_subtitle,
            vpn_on,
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
        .child(ui::icon(&icon_name, cc::BUBBLE_ICON));
    let bubble_edge = if on { &edge::ICE } else { &edge::SEAT };
    let bubble = ui::rim(bubble, cc::BUBBLE / 2.0, bubble_edge);
    let text_w = cc::TILE_WIDTH - 2.0 * cc::CARD_PAD - cc::BUBBLE - cc::INNER_GAP;
    let text = Column::new(children![
        line(ui::bold(title, theme::TEXT_SIZE), text_w, theme::TEXT_SIZE),
        line(dim(subtitle), text_w, cc::SMALL),
    ]);
    tile_button(monitor, &format!("cc-{icon}"), cc::TILE_WIDTH, toggle)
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
fn push_button(monitor: &str) -> Rectangle {
    let state = ClipboardPush::read().state;
    let icon = match state {
        Push::Idle => ui::icon("clipboard", cc::PUSH_ICON),
        Push::Sending => ui::icon("clipboard", cc::PUSH_ICON).opacity(theme::FADED),
        Push::Sent => ui::icon("clipboard-sent", cc::PUSH_ICON),
        Push::Failed => ui::icon("clipboard-failed", cc::PUSH_ICON),
    };
    tile_button(monitor, "cc-push", cc::TILE_HEIGHT, clipboard_push::push)
        .align_child(Center, Center)
        .child(icon)
}

/// Holds the place of a button that doesn't exist yet.
fn spare_button(monitor: &str) -> Rectangle {
    card_box(monitor, "cc-spare", cc::TILE_HEIGHT, cc::TILE_HEIGHT)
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

    let sun = parse::brightness_glyph(level);
    let icon_w = ui::text_width(sun, theme::ICON_SIZE);
    let slider_w = cc::CARD_INNER - icon_w - cc::INNER_GAP;
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let line = Row::new(children![
        ui::label(sun, theme::ICON_SIZE),
        ui::slider(slider_w, level, move |f| ddc::set(bus, f))
    ])
    .gap(cc::INNER_GAP)
    .align(Center);

    Some(titled_card(monitor, "cc-display", "Display", line, line_h))
}

// ---------------- sound ----------------

/// Speaker mute button and volume slider.
fn sound(monitor: &str) -> Card {
    let (line, line_h) = volume::line(monitor, "cc-mute", cc::CARD_INNER);
    titled_card(monitor, "cc-sound", "Sound", line, line_h)
}

// ---------------- player ----------------

/// The active player, a square: title, artist, progress and controls over the
/// cover. Without a title it only says so, to keep the grid whole.
fn player(monitor: &str) -> Rectangle {
    let key = "cc-player";
    let tile = card_box(monitor, key, cc::PLAYER, cc::PLAYER);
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

    let button_h = ui::line_height(theme::ICON_SIZE, false);
    let play = if playing { cc::PAUSE } else { cc::PLAY };
    let controls = Row::new(children![
        media_button(monitor, "cc-prev", cc::PREV, button_h, Media::previous),
        media_button(monitor, "cc-play", play, button_h, Media::play_pause),
        media_button(monitor, "cc-next", cc::NEXT, button_h, Media::next),
    ])
    .width(cc::PLAYER_INNER)
    .justify(Justify::SpaceBetween);
    let progress = match progress {
        Some(fraction) => ui::line_meter(cc::PLAYER_INNER, fraction, cc::PROGRESS),
        // a stream has no length: its line stays empty, the rest where it is
        None => Rectangle::new()
            .width(cc::PLAYER_INNER)
            .height(cc::PROGRESS),
    };
    let artist_h = ui::line_height(cc::SMALL, false);
    let text = Column::new(children![
        line(
            ui::bold(&title, theme::TEXT_SIZE),
            cc::PLAYER_INNER,
            theme::TEXT_SIZE
        ),
        line(
            ui::label(&artist, cc::SMALL).color(Color::from(cc::ARTIST)),
            cc::PLAYER_INNER,
            cc::SMALL
        ),
    ]);
    let text_h = ui::line_height(theme::TEXT_SIZE, false) + artist_h;

    // the text and controls sit at the bottom, the cover shows above them
    let rows_h = text_h + cc::PROGRESS + button_h + 3.0 * cc::SECTION_GAP;
    let top = Rectangle::new()
        .width(cc::PLAYER_INNER)
        .height((cc::PLAYER_INNER - rows_h).max(0.0));
    let cover = cover(&CoverArt::read(), &art_url);
    let top = if cover.is_some() {
        top
    } else {
        top.align_child(Center, Center)
            .child(ui::dim(cc::MUSIC, theme::ICON_SIZE))
    };
    let content = Rectangle::new()
        .width(cc::PLAYER)
        .height(cc::PLAYER)
        .radius(cc::CARD_RADIUS)
        .padding(cc::CARD_PAD)
        .child(Column::new(children![top, text, progress, controls]).gap(cc::SECTION_GAP));

    match cover {
        // the soft layer covers the tile's edge, so the content gets one of its own
        Some((clear, blurred)) => tile.fill(clear).child(Stack::new(children![
            soft_layer(blurred),
            card_rim(content, monitor, key)
        ])),
        None => tile.child(content),
    }
}

/// The cover at `url`, clear and blurred; `None` while it is missing or still belongs
/// to the last track.
fn cover(art: &CoverArt, url: &str) -> Option<(Image, Image)> {
    let path = art.path.as_ref().filter(|_| art.url == url)?;
    let image = || Image::cover(path).thumbnail(cc::COVER_THUMB, cc::COVER_THUMB);
    Some((image(), image().blurred(cc::COVER_BLUR)))
}

/// The blurred, shaded copy of the cover that lies over the clear one. Its upper part is
/// taken away in steps, because Amane has no mask that fades. Every step starts at the top,
/// over the ones before it: side by side they would leave lines on a scaled monitor.
fn soft_layer(blurred: Image) -> Rectangle {
    let steps = (cc::COVER_FADE / cc::COVER_STEP).round() as u8;
    // how much is left above the end of a step, slow at both ends so neither shows
    let left = |step: u8| {
        let t = f32::from(step) / f32::from(steps + 1);
        t * t * (3.0 - 2.0 * t)
    };
    let cuts = (0..=steps).map(|step| {
        let cut = Rectangle::new()
            .width(cc::PLAYER)
            .height(cc::COVER_CLEAR + f32::from(step) * cc::COVER_STEP)
            .fill(Mask)
            .opacity(1.0 - left(step) / left(step + 1));
        Box::new(cut) as Box<dyn Widget>
    });
    let square = || {
        Rectangle::new()
            .width(cc::PLAYER)
            .height(cc::PLAYER)
            .radius(cc::CARD_RADIUS)
    };
    let mut layers = children![square().fill(cc::COVER_SHADE)];
    layers.extend(cuts);
    square().fill(blurred).child(Stack::new(layers))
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
    .radius(cc::MEDIA_RADIUS)
}
