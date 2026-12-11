//! Control center (eww `cc` window): connection toggles, per-monitor DDC
//! brightness, sound and now playing, as cards in a frosted panel at the top
//! right. Opens from the bar's control-center button or `amane ipc call
//! toggle-cc`; closes like the menus (button again, Escape after clicking into
//! it, `amane ipc call close-menus`).
//!
//! Rectangles need explicit heights in Amane, so every card returns its height
//! (built from measured text line heights) and the window is exactly that tall.

use amane::{
    Audio, Center, Color, Column, Horizontal, Key, Keyboard, Layer, LayerWindow, Margin, Media,
    Monitor, Padding, Parent, Rectangle, Row, Service, Start, Vertical, Widget, children,
};

use crate::parse::{Tailnet, Vpn};
use crate::services::ddc::{self, Ddc};
use crate::services::net::{Mullvad, Tailscale, Wired};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, cc as c};
use crate::{hover, parse, ui};

/// A card and its height.
type Card = (Rectangle, f32);

pub fn view(monitor: &Monitor) -> LayerWindow {
    let mon = monitor.name.as_str();
    // top right, 6 px below the bar; the closed popup keeps the same spot
    let margin = Margin {
        top: theme::POPUP_GAP,
        right: theme::EDGE,
        bottom: 0,
        left: 0,
    };
    if !Menus::read().is_open(Menu::Cc, mon) {
        return ui::closed_popup("amane-cc", Vertical::Top, Horizontal::Right, margin);
    }

    let mut cards = vec![connections(mon)];
    cards.extend(display());
    cards.push(sound(mon));
    cards.extend(now_playing(mon));

    let content: f32 = cards.iter().map(|(_, h)| h).sum::<f32>()
        + c::CARD_GAP * cards.len().saturating_sub(1) as f32;
    let height = content + 2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + c::PAD);
    let column: Vec<Box<dyn Widget>> = cards
        .into_iter()
        .map(|(card, _)| Box::new(card) as Box<dyn Widget>)
        .collect();

    LayerWindow::new()
        .width(c::WIDTH)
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
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(theme::POPUP_MARGIN)
                .child(
                    Rectangle::new()
                        .width(Parent)
                        .height(Parent)
                        .fill(theme::BAR_BG)
                        .radius(theme::RADIUS)
                        .border(theme::POPUP_BORDER, theme::LINE)
                        .padding(c::PAD + theme::POPUP_BORDER)
                        .child(Column::new(column).gap(c::CARD_GAP)),
                ),
        )
}

/// `.card`: a faint rounded box with 10 px padding around `content`.
fn card(content: impl Widget + 'static, content_height: f32) -> Card {
    let height = content_height + 2.0 * c::CARD_PAD;
    let rect = Rectangle::new()
        .width(c::INNER)
        .height(height)
        .fill(theme::CARD)
        .radius(c::CARD_RADIUS)
        .padding(c::CARD_PAD)
        .child(content);
    (rect, height)
}

fn dim(text: &str) -> amane::Text {
    ui::label(text, c::SMALL).color(Color::from(theme::DIM))
}

// ---------------- connections ----------------

fn connections(mon: &str) -> Card {
    let eth = Wired::read().eth.clone();
    let vpn = Mullvad::read().state;
    let ts = Tailscale::read().state;

    let eth_sub = if eth.on {
        eth.conn.clone()
    } else if eth.dev.is_empty() {
        String::from("No adapter")
    } else {
        String::from("Not connected")
    };
    // no adapter: nothing to toggle (eww ran `nmcli device connect ''`)
    let eth_cmd = if eth.dev.is_empty() {
        String::from("true")
    } else {
        format!(
            "nmcli device {} '{}'",
            if eth.on { "disconnect" } else { "connect" },
            eth.dev
        )
    };
    let vpn_on = vpn == Vpn::Connected;
    let vpn_sub = match vpn {
        Vpn::Connected => "Connected",
        Vpn::Connecting => "Connecting…",
        Vpn::Off => "Off",
    };
    let vpn_cmd = if vpn_on {
        "mullvad disconnect"
    } else {
        "mullvad connect"
    };
    let ts_on = ts == Tailnet::Running;
    let ts_sub = match ts {
        Tailnet::Running => "Connected",
        Tailnet::NeedsLogin => "Needs login",
        Tailnet::Off => "Off",
    };
    let ts_cmd = if ts_on {
        "tailscale down"
    } else {
        "tailscale up"
    };

    let rows = [
        conn_row(mon, "ethernet", "Ethernet", &eth_sub, eth.on, eth_cmd),
        conn_row(mon, "mullvad", "Mullvad", vpn_sub, vpn_on, vpn_cmd.into()),
        conn_row(mon, "tailscale", "Tailscale", ts_sub, ts_on, ts_cmd.into()),
    ];
    let height = rows.iter().map(|(_, h)| h).sum::<f32>() + c::ROW_GAP * 2.0;
    let column: Vec<Box<dyn Widget>> = rows
        .into_iter()
        .map(|(row, _)| Box::new(row) as Box<dyn Widget>)
        .collect();
    card(Column::new(column).gap(c::ROW_GAP), height)
}

/// One connection row: round icon (ice with a dark icon when on), name and
/// status; a click runs `command` (toggle). eww `conn-row`.
fn conn_row(mon: &str, icon: &str, title: &str, sub: &str, on: bool, command: String) -> Card {
    let key = format!("cc-{icon}");
    let height = 2.0 * c::ROW_PAD_Y
        + c::BUBBLE.max(ui::line_height(theme::TEXT_SIZE, true) + ui::line_height(c::SMALL, false));
    let icon_name = if on {
        format!("{icon}-ink")
    } else {
        icon.to_owned()
    };
    let bubble = Rectangle::new()
        .width(c::BUBBLE)
        .height(c::BUBBLE)
        .radius(c::BUBBLE / 2.0)
        .fill(if on { theme::ACCENT } else { c::BUBBLE_BG })
        .align_child(Center, Center)
        .child(ui::icon(&icon_name, theme::bar::STATUS_ICON));
    let text = Column::new(children![ui::bold(title, theme::TEXT_SIZE), dim(sub)]);
    let fill = ui::mix(ui::CLEAR, theme::HOVER, hover::amount(mon, &key));
    let row = Rectangle::new()
        .width(c::CARD_INNER)
        .height(height)
        .fill(fill)
        .radius(c::ROW_RADIUS)
        .padding(Padding {
            top: c::ROW_PAD_Y,
            right: c::ROW_PAD_X,
            bottom: c::ROW_PAD_Y,
            left: c::ROW_PAD_X,
        })
        .align_child(Start, Center)
        .on_hover(hover::track(mon, key))
        .on_click(move |_| amane::spawn(&command))
        .child(
            Row::new(children![bubble, text])
                .gap(c::INNER_GAP)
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
    let icon_w = ui::text_width(c::BRIGHTNESS, theme::ICON_SIZE);
    let slider_w = c::CARD_INNER - icon_w - c::INNER_GAP;
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let display_h = ui::line_height(c::SMALL, false) + 2.0 + line_h;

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
            ui::label(c::BRIGHTNESS, theme::ICON_SIZE),
            slider
        ])
        .gap(c::INNER_GAP)
        .align(Center);
        items.push(Box::new(Column::new(children![dim(&label), line]).gap(2.0)));
    }
    let height = title_h + displays.len() as f32 * (c::DISPLAY_GAP + display_h);
    Some(card(Column::new(items).gap(c::DISPLAY_GAP), height))
}

// ---------------- sound ----------------

fn sound(mon: &str) -> Card {
    let audio = Audio::read();
    let (volume, muted) = (audio.volume(), audio.muted());
    drop(audio);

    let glyph = parse::volume_glyph(volume, muted);
    let glyph_w = ui::text_width(glyph, theme::ICON_SIZE);
    let line_h = ui::line_height(theme::ICON_SIZE, false).max(theme::slider::HEIGHT);
    let mute = ui::pill_button(
        mon,
        "cc-mute",
        ui::label(glyph, theme::ICON_SIZE),
        glyph_w,
        0.0,
        line_h,
        |_| Audio::toggle_mute(),
    );
    let slider = ui::slider(
        c::CARD_INNER - glyph_w - c::INNER_GAP,
        f32::from(volume) / 100.0,
        |f| Audio::set_volume((f * 100.0).round() as u8),
    );
    let line = Row::new(children![mute, slider])
        .gap(c::INNER_GAP)
        .align(Center);
    let height = ui::line_height(theme::TEXT_SIZE, true) + c::SECTION_GAP + line_h;
    card(
        Column::new(children![ui::bold("Sound", theme::TEXT_SIZE), line]).gap(c::SECTION_GAP),
        height,
    )
}

// ---------------- now playing ----------------

/// Song and prev / play-pause / next, only while a player has something.
fn now_playing(mon: &str) -> Option<Card> {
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

    let small_h = ui::line_height(c::SMALL, false);
    let button_h = ui::line_height(theme::ICON_SIZE, false) + 2.0 * c::MEDIA_PAD_Y;
    let song_line = Rectangle::new()
        .width(c::CARD_INNER)
        .height(small_h)
        .child(dim(&song).elide());
    let buttons = Row::new(children![
        media_button(mon, "cc-prev", c::PREV, button_h, Media::previous),
        media_button(
            mon,
            "cc-play",
            if playing { c::PAUSE } else { c::PLAY },
            button_h,
            Media::play_pause
        ),
        media_button(mon, "cc-next", c::NEXT, button_h, Media::next),
    ])
    .gap(c::MEDIA_GAP)
    .align(Center);
    let controls = Rectangle::new()
        .width(c::CARD_INNER)
        .height(button_h)
        .align_child(Center, Center)
        .child(buttons);

    let height =
        ui::line_height(theme::TEXT_SIZE, true) + small_h + button_h + 2.0 * c::SECTION_GAP;
    Some(card(
        Column::new(children![
            ui::bold("Now Playing", theme::TEXT_SIZE),
            song_line,
            controls
        ])
        .gap(c::SECTION_GAP),
        height,
    ))
}

fn media_button(mon: &str, key: &str, glyph: &str, height: f32, action: fn()) -> Rectangle {
    ui::pill_button(
        mon,
        key,
        ui::label(glyph, theme::ICON_SIZE),
        ui::text_width(glyph, theme::ICON_SIZE),
        c::MEDIA_PAD_X,
        height,
        move |_| action(),
    )
    .radius(c::MEDIA_RADIUS) // `.media { border-radius: 8px }`
}
