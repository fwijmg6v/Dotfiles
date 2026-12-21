//! Control center: connection toggles, Do Not Disturb (only while mako
//! runs), per-monitor DDC brightness, sound (speaker and mic levels, and which
//! apps record the mic) and now playing, as cards in a frosted panel at the top
//! right. Opens from the bar's control-center button or `amane ipc call
//! toggle-cc`; closes like the menus (button again, Escape after clicking into
//! it, `amane ipc call close-menus`).
//!
//! Rectangles need explicit heights in Amane, so every card returns its height
//! (built from measured text line heights) and the window is exactly that tall.

use amane::{
    Audio, Center, Color, Column, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Media,
    Monitor, Padding, Rectangle, Row, Service, Start, Vertical, Widget, children,
};

use crate::parse::{Tailnet, Vpn};
use crate::services::ddc::{self, Ddc};
use crate::services::dnd::{self, Dnd};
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
    cards.extend(do_not_disturb(monitor_name));
    cards.extend(display());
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
        toggle_row(
            monitor,
            "ethernet",
            Badge::Icon("ethernet"),
            "Ethernet",
            &ethernet_subtitle,
            ethernet_on,
            net::toggle_ethernet,
        ),
        toggle_row(
            monitor,
            "mullvad",
            Badge::Icon("mullvad"),
            "Mullvad",
            vpn_subtitle,
            vpn_on,
            net::toggle_mullvad,
        ),
        toggle_row(
            monitor,
            "tailscale",
            Badge::Icon("tailscale"),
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

// ---------------- do not disturb ----------------

/// Mako's Do Not Disturb as a one-row card; no card without mako.
fn do_not_disturb(monitor: &str) -> Option<Card> {
    let dnd = Dnd::read();
    if !dnd.available() {
        return None;
    }
    let on = dnd.shown_on();
    let subtitle = match dnd.pending_on() {
        Some(true) => "Turning on…",
        Some(false) => "Turning off…",
        None if on => "Critical only",
        None => "Off",
    };
    drop(dnd);
    let (row, height) = toggle_row(
        monitor,
        "dnd",
        Badge::Glyph(theme::DND),
        "Do Not Disturb",
        subtitle,
        on,
        || {
            dnd::toggle();
        },
    );
    Some(card(row, height))
}

// ---------------- toggle rows (connections, do not disturb) ----------------

/// What a toggle row's round bubble shows.
#[derive(Debug, Clone, Copy)]
enum Badge<'a> {
    /// An SVG from `amane/icons/`; its `-ink` variant while on.
    Icon(&'a str),
    /// A Nerd Font glyph, drawn in INK while on.
    Glyph(&'a str),
}

/// One toggle row: round badge (ice with a dark icon when on), name and
/// status; a click runs `toggle`. `key` names the row for its hover fade.
fn toggle_row(
    monitor: &str,
    key: &str,
    badge: Badge<'_>,
    title: &str,
    subtitle: &str,
    on: bool,
    toggle: fn(),
) -> Card {
    let key = format!("cc-{key}");
    let height = 2.0 * cc::ROW_PAD_Y
        + cc::BUBBLE
            .max(ui::line_height(theme::TEXT_SIZE, true) + ui::line_height(cc::SMALL, false));
    let bubble = Rectangle::new()
        .width(cc::BUBBLE)
        .height(cc::BUBBLE)
        .radius(cc::BUBBLE / 2.0)
        .fill(if on { theme::ACCENT } else { cc::BUBBLE_BG })
        .align_child(Center, Center);
    let bubble = match badge {
        Badge::Icon(name) => {
            let name = if on {
                format!("{name}-ink")
            } else {
                name.to_owned()
            };
            bubble.child(ui::icon(&name, theme::bar::STATUS_ICON))
        }
        Badge::Glyph(glyph) => {
            let color = if on { theme::INK } else { theme::FG };
            bubble.child(ui::label(glyph, theme::ICON_SIZE).color(Color::from(color)))
        }
    };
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

/// One brightness slider per monitor that answers DDC/CI; no card if none do.
fn display() -> Option<Card> {
    let displays = Ddc::read().displays.clone();
    if displays.is_empty() {
        return None;
    }
    let title_h = ui::line_height(theme::TEXT_SIZE, true);
    let icon_w = ui::text_width(cc::BRIGHTNESS, theme::ICON_SIZE);
    let slider_w = cc::CARD_INNER - icon_w - cc::INNER_GAP;
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let display_h = ui::line_height(cc::SMALL, false) + 2.0 + line_h;

    let mut items: Vec<Box<dyn Widget>> = vec![Box::new(ui::bold("Display", theme::TEXT_SIZE))];
    for d in &displays {
        let label = if d.model.is_empty() {
            d.name.clone()
        } else {
            format!("{} ({})", d.model, d.name)
        };
        let bus = d.bus;
        let slider = ui::slider(slider_w, d.value as f32 / d.max as f32, move |f| {
            ddc::set(bus, f)
        });
        let line = Row::new(children![
            ui::label(cc::BRIGHTNESS, theme::ICON_SIZE),
            slider
        ])
        .gap(cc::INNER_GAP)
        .align(Center);
        items.push(Box::new(Column::new(children![dim(&label), line]).gap(2.0)));
    }
    let height = title_h + displays.len() as f32 * (cc::DISPLAY_GAP + display_h);
    Some(card(Column::new(items).gap(cc::DISPLAY_GAP), height))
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

/// Song and prev / play-pause / next, only while a player has something.
fn now_playing(monitor: &str) -> Option<Card> {
    let media = Media::read();
    let (title, artist, playing) = (
        media.title().to_owned(),
        media.artist().to_owned(),
        media.playing(),
    );
    drop(media);
    if title.is_empty() {
        return None;
    }
    let song = if artist.is_empty() {
        title
    } else {
        format!("{artist} - {title}")
    };

    let small_h = ui::line_height(cc::SMALL, false);
    let button_height = ui::line_height(theme::ICON_SIZE, false) + 2.0 * cc::MEDIA_PAD_Y;
    let song_line = Rectangle::new()
        .width(cc::CARD_INNER)
        .height(small_h)
        .child(dim(&song).elide());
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

    let height =
        ui::line_height(theme::TEXT_SIZE, true) + small_h + button_height + 2.0 * cc::SECTION_GAP;
    Some(card(
        Column::new(children![
            ui::bold("Now Playing", theme::TEXT_SIZE),
            song_line,
            controls
        ])
        .gap(cc::SECTION_GAP),
        height,
    ))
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
