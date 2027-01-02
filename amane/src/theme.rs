//! Colours and sizes. Colours are `palette.toml` values (kept in sync by
//! `palette-apply`); alpha is the last hex pair (`#rrggbbaa`), so 45 % is `73`
//! (0.45 × 255 ≈ 0x73).

/// UI font (monospace, so text widths are predictable for the Go menu position).
pub const FONT: &str = "JetBrainsMono Nerd Font Mono";
/// Body text size in pixels.
pub const TEXT_SIZE: f32 = 13.0;
/// Nerd Font icon size; Mono draws icons small, hence bigger than text.
pub const ICON_SIZE: f32 = 22.0;

pub const FG: &str = "#E6F0F9"; // sky: main text
pub const DIM: &str = "#8DA0B0"; // secondary text (ansi 12)
pub const PALE_TEXT: &str = "#C3D5E5"; // between FG and DIM (secondary)
pub const ACCENT: &str = "#BDE1FF"; // ice
pub const INK: &str = "#05080B"; // text on ice

// Translucent fills; Hyprland's layer blur frosts them, so their alpha must stay
// above the blur rule's ignore_alpha (0.3, hypr/modules/windowrules.lua).
pub const BAR_BG: &str = "#05080B73"; // ink 45 %: bar, dock, menus, panel, volume pop-up
pub const HOVER: &str = "#E6F0F91F"; // sky 12 %
pub const CARD: &str = "#E6F0F914"; // sky 8 %, over CARD_UNDER
pub const CARD_UNDER: &str = "#05080B4D"; // ink 30 %: keeps the cards from looking foggy
pub const LINE: &str = "#E6F0F914"; // sky 8 %: separators

// Shape and spacing shared by the whole shell: change one value here and every
// piece that uses it follows. Modules below derive from these, never copy them.

/// Corner radius of the popup boxes (power/Go menus, control center). Everything
/// rounded inside them is a fraction of it, so they stay nested (inner < outer).
/// Pills and circles (dock, slider tracks, workspace dots, bubbles) stay fully
/// round whatever this is.
pub const RADIUS: f32 = 10.0;
/// Gap between the bar and the popups under it. Popups respect the bar's
/// reserved strip, so this is measured from the bar's bottom edge; the visible
/// gap is this plus POPUP_MARGIN.
pub const POPUP_GAP: i32 = 0;
/// Transparent margin around a popup's box.
pub const POPUP_MARGIN: f32 = 4.0;
/// Border of the popup boxes.
pub const POPUP_BORDER: f32 = 1.0;
/// The lit edge everything has (rim.wgsl): a line, bright at the top and bottom and
/// faint at the sides, and a soft glow inwards. Pieces differ in how strong it is and
/// in its colour. The numbers are the ice-mono skill's (references/light.md).
#[derive(Clone, Copy)]
pub struct Edge {
    pub color: &'static str,
    /// Alpha of the line at the top and bottom, on top of `side`.
    pub line: f32,
    /// Alpha of the line all round.
    pub side: f32,
    /// Alpha of the glow at the very edge, before SHINE.
    pub glow: f32,
    /// How far in the glow reaches, in pixels.
    pub reach: f32,
}

pub mod edge {
    use super::{ACCENT, Edge, FG};

    /// Scales every glow at once.
    pub const SHINE: f32 = 0.6;
    /// Light on small pieces, between FG and ACCENT.
    const PALE: &str = "#D3EBFF"; // ansi 14

    const fn new(color: &'static str, line: f32, side: f32, glow: f32, reach: f32) -> Edge {
        Edge {
            color,
            line,
            side,
            glow,
            reach,
        }
    }

    /// What floats: popups, dock, OSD.
    pub const PANEL: Edge = new(FG, 0.17, 0.07, 0.024, 10.0);
    /// The dock's label.
    pub const LABEL: Edge = new(FG, 0.12, 0.07, 0.024, 6.0);
    pub const CARD: Edge = new(FG, 0.18, 0.06, 0.024, 10.0);
    /// A card or button under the mouse.
    pub const LIT: Edge = new(ACCENT, 0.30, 0.07, 0.12, 14.0);
    /// A button inside something that has an edge already.
    pub const BUTTON: Edge = new(PALE, 0.10, 0.03, 0.036, 10.0);
    /// Round icon of a connection that is off.
    pub const SEAT: Edge = new(PALE, 0.08, 0.01, 0.03, 10.0);
    /// Pieces filled with ice: a connection that is on, the chosen day.
    pub const ICE: Edge = new("#FFFFFF", 0.70, 0.15, 0.23, 8.0);
    pub const ICE_LIT: Edge = new("#FFFFFF", 0.90, 0.15, 0.27, 8.0);
    /// The empty part of a bar.
    pub const TRACK: Edge = new(PALE, 0.20, 0.06, 0.05, 3.0);
    /// No edge until the mouse is there: days, and the buttons over them.
    pub const NONE: Edge = new(PALE, 0.0, 0.0, 0.0, 10.0);
    pub const DAY_LIT: Edge = new(PALE, 0.11, 0.02, 0.042, 10.0);
}
/// How far floating pieces sit from the screen edge: the popups from the left /
/// right, the dock from the bottom.
pub const EDGE: i32 = 8;

/// Bar height in pixels; the bar's items are sized from it.
pub const BAR_HEIGHT: f32 = 36.0;
/// Hover pill in the bar.
pub const ITEM_RADIUS: f32 = RADIUS * 0.6;
/// Opacity of things shown but not active, like disconnected ethernet.
pub const FADED: f32 = 0.5;
/// Microphone (nf-md-microphone / nf-md-microphone_off): the bar's in-use
/// indicator and the mic OSD.
pub const MIC: &str = "\u{f036c}";
pub const MIC_OFF: &str = "\u{f036d}";
/// The bar's mic glyph while an app records it and it isn't muted, like
/// macOS's orange dot. The only status colour in the bar.
pub const MIC_LIVE: &str = "#EF9F67"; // orange (palette status)

/// Bar contents: logo, app name, Go button, status icons, clock.
pub mod bar {
    use super::BAR_HEIGHT;

    /// Space at the bar's left and right ends.
    pub const PAD_X: f32 = 10.0;
    /// Hover pills leave 4 px above and below.
    pub const ITEM_HEIGHT: f32 = BAR_HEIGHT - 2.0 * 4.0;
    pub const ITEM_PAD_X: f32 = 10.0;
    /// The logo's pill is taller: 2 px above and below.
    pub const LOGO_HEIGHT: f32 = BAR_HEIGHT - 2.0 * 2.0;
    pub const LOGO_PAD_X: f32 = 12.0;
    /// Arch logo (nf-linux-archlinux)
    pub const LOGO: &str = "\u{f303}";
    /// Space before the app name and before the Go button.
    pub const GAP: f32 = 6.0;
    /// Status icons, GTK's "menu" icon size.
    pub const STATUS_ICON: f32 = 16.0;
    /// Space between the status icons.
    pub const STATUS_GAP: f32 = 14.0;
    /// The speaker's hover pill is narrower, to keep clear of the icon before it.
    pub const SPEAKER_PAD_X: f32 = 6.0;
    /// Disconnected ethernet is drawn faded.
    pub const OFF_OPACITY: f32 = super::FADED;
}

/// Power and Go dropdowns. Position, margin, border and corner radius are the
/// shared EDGE, POPUP_* and RADIUS.
pub mod menu {
    pub const WIDTH: f32 = 200.0;
    /// Space between the box's border and its items.
    pub const PAD: f32 = 3.0;
    pub const ITEM_HEIGHT: f32 = 30.0;
    /// The symbol before the label.
    pub const ICON: f32 = super::bar::STATUS_ICON;
    pub const ITEM_PAD_X: f32 = 10.0;
    /// Follows the box's corner: its radius minus the border and PAD.
    pub const ITEM_RADIUS: f32 = super::RADIUS - super::POPUP_BORDER - PAD;
    /// Separator: a 1 px line with this much space around it.
    pub const SEP_MARGIN_Y: f32 = 5.0;
    pub const SEP_MARGIN_X: f32 = 10.0;
}

/// Small buttons with a word on them (Today, Cancel).
pub mod button {
    pub const FILL: &str = "#C8E0F617"; // 9 %
    pub const PAD_X: f32 = 10.0;
    pub const HEIGHT: f32 = 28.0;
}

/// Sliders: rounded track with a lit edge, pale fill, no knob.
pub mod slider {
    pub const TRACK: f32 = 6.0;
    /// Hit area around the track, so it's easy to grab.
    pub const HEIGHT: f32 = 22.0;
    pub const TRACK_BG: &str = super::button::FILL;
    /// The fill, from its start to its end.
    pub const FILL_FROM: &str = super::PALE_TEXT;
    pub const FILL_TO: &str = "#EEF6FD";
}

/// Control center. Position, margin and border are the shared EDGE and POPUP_*;
/// the radii follow RADIUS, the panel as round as the calendar.
pub mod cc {
    use super::{POPUP_BORDER, POPUP_MARGIN, RADIUS};

    pub const WIDTH: f32 = 360.0;
    /// Space between the panel's border and its cards.
    pub const PAD: f32 = 12.0;
    pub const CARD_GAP: f32 = 10.0;
    pub const CARD_PAD: f32 = 10.0;
    pub const CARD_RADIUS: f32 = RADIUS * 1.6;
    pub const PANEL_RADIUS: f32 = RADIUS * 2.0;
    /// Round icon at the start of a connection tile.
    pub const BUBBLE: f32 = 34.0;
    /// Icon inside it.
    pub const BUBBLE_ICON: f32 = 18.0;
    pub const BUBBLE_BG: &str = "#E6F0F921"; // sky 13 %
    /// Subtitles, artist.
    pub const SMALL: f32 = 12.0;
    /// Subtitles, lighter than DIM because the cards are lighter than the bar.
    pub const SUBTITLE: &str = "#A4B9CB"; // slate
    /// Spacing inside a tile or a slider line.
    pub const INNER_GAP: f32 = 10.0;
    /// Spacing in the player, Display and Sound cards.
    pub const SECTION_GAP: f32 = 8.0;
    /// The artist, over the cover.
    pub const ARTIST: &str = super::PALE_TEXT;
    /// Decoded cover size, enough for PLAYER at 1.6× scale.
    pub const COVER_THUMB: u32 = 256;
    /// Above, the cover is clear; from COVER_CLEAR px on it turns into a blurred, shaded
    /// copy of itself, which is all there is COVER_FADE px further down, where the text starts.
    pub const COVER_CLEAR: f32 = 16.0;
    pub const COVER_FADE: f32 = 36.0;
    /// In steps of this many px: each one is a pass for the graphics card.
    pub const COVER_STEP: f32 = 2.0;
    /// In pixels of the thumbnail.
    pub const COVER_BLUR: u32 = 20;
    /// Over the blurred part, so the text on it stays readable.
    pub const COVER_SHADE: &str = "#05080BA6"; // ink 65 %
    /// Cover placeholder (nf-md-music_note).
    pub const MUSIC: &str = "\u{f0387}";
    /// Thickness of the track's progress line, thinner than a slider.
    pub const PROGRESS: f32 = 4.0;
    /// Media buttons.
    pub const MEDIA_PAD_X: f32 = 8.0;
    pub const MEDIA_RADIUS: f32 = RADIUS * 0.5;
    /// Media glyphs.
    pub const PREV: &str = "\u{f048}";
    pub const PLAY: &str = "\u{f04b}";
    pub const PAUSE: &str = "\u{f04c}";
    pub const NEXT: &str = "\u{f051}";
    /// Icon of the clipboard button.
    pub const PUSH_ICON: f32 = 26.0;
    /// The free button (nf-md-plus).
    pub const SPARE: &str = "\u{f0415}";

    /// Width inside the panel (window − margin, border, padding).
    pub const INNER: f32 = WIDTH - 2.0 * (POPUP_MARGIN + POPUP_BORDER + PAD);
    /// Width inside a card.
    pub const CARD_INNER: f32 = INNER - 2.0 * CARD_PAD;
    /// Side of the square player, which sets the grid: a connection tile is as
    /// tall as half of it, the buttons under it are squares of that size, and the
    /// connections get the width that is left.
    pub const PLAYER: f32 = 142.0;
    pub const PLAYER_INNER: f32 = PLAYER - 2.0 * CARD_PAD;
    pub const TILE_HEIGHT: f32 = (PLAYER - CARD_GAP) / 2.0;
    pub const TILE_WIDTH: f32 = INNER - CARD_GAP - PLAYER;

    // Things centred in a tile must start on a whole pixel: from a half one, icons
    // that fill their box lose their last row on the monitors at scale 1.
    const _: () = assert!(
        (TILE_HEIGHT - BUBBLE) % 2.0 == 0.0
            && (BUBBLE - BUBBLE_ICON) % 2.0 == 0.0
            && (TILE_HEIGHT - PUSH_ICON) % 2.0 == 0.0,
        "sizes centred in a tile must differ by an even number"
    );
}

/// Calendar popup (click the clock). Position, margin and border are the shared
/// EDGE and POPUP_*; its padding and small text are the control center's.
pub mod cal {
    use super::{POPUP_BORDER, POPUP_MARGIN, RADIUS};

    /// One day of the grid (square); the grid is 7 × 6 of them.
    pub const CELL: f32 = 36.0;
    /// Space around a day's rounded box inside its cell.
    pub const CELL_INSET: f32 = 2.0;
    /// The panel, its days and arrow buttons, rounder like the control center.
    pub const PANEL_RADIUS: f32 = RADIUS * 2.0;
    pub const DAY_RADIUS: f32 = RADIUS;
    pub const DAY_HOVER: &str = "#C8E0F612"; // 7 %
    /// Days of the neighbouring months.
    pub const OUTSIDE: &str = "#6C7D8B"; // steel
    pub const WEEKEND: &str = super::cc::SUBTITLE;
    /// Marker under a day that has tasks due.
    pub const DOT: f32 = 4.0;
    pub const DOT_GAP: f32 = 2.0;
    /// Header row: the month title, and two square arrow buttons at its end.
    pub const HEADER: f32 = super::button::HEIGHT;
    pub const HEADER_RADIUS: f32 = RADIUS;
    /// nf-fa-chevron_left / _right
    pub const PREV: &str = "\u{f053}";
    pub const NEXT: &str = "\u{f054}";
    pub const PAD: f32 = super::cc::PAD;
    pub const SMALL: f32 = super::cc::SMALL;
    /// Between header, weekday row, grid, separator and the task list.
    pub const SECTION_GAP: f32 = super::cc::SECTION_GAP;
    /// Between task lines, and between a line's columns.
    pub const ROW_GAP: f32 = 4.0;
    pub const COLUMN_GAP: f32 = super::cc::INNER_GAP;
    /// What is late: the task, and the dot under its day.
    pub const LATE: &str = "#D7AE52"; // yellow
    /// Most task lines for a day; the rest are counted ("+3 more").
    pub const MAX_TASKS: usize = 8;

    /// Grid width = the width inside the panel.
    pub const INNER: f32 = 7.0 * CELL;
    /// How far text sits inside the grid's edges.
    pub const TEXT_INSET: f32 = 6.0;
    pub const TEXT_WIDTH: f32 = INNER - 2.0 * TEXT_INSET;
    pub const WIDTH: f32 = INNER + 2.0 * (POPUP_MARGIN + POPUP_BORDER + PAD);
}

/// Dock: a pill on the bottom edge, EDGE px up. Always fully round (radius =
/// half its height), so it doesn't follow RADIUS.
pub mod dock {
    pub const PAD_X: f32 = 14.0;
    pub const PAD_Y: f32 = 9.0;
    /// Room for the edge around the padding (the rim itself is POPUP_BORDER thick).
    pub const BORDER: f32 = 2.0;
    /// Workspace dot: 8×8, the active one stretches to 24 wide.
    pub const DOT: f32 = 8.0;
    pub const DOT_ACTIVE: f32 = 24.0;
    pub const GAP: f32 = 6.0;
    /// The wave under the mouse: a dot right under it gets GROW wider and taller,
    /// and the dock's top edge rises by RISE; less with distance, nothing from
    /// REACH on (dots are DOT + GAP apart). RISE fills the gap to the windows
    /// (gaps_out, hypr/modules/look.lua) without covering them.
    pub const GROW: f32 = 12.0;
    pub const RISE: f32 = 12.0;
    pub const REACH: f32 = 36.0;
    /// How much the crest clings to the dot under the mouse: 1 follows the mouse
    /// evenly, higher holds still on a dot and hurries across the gaps.
    pub const CLING: f32 = 3.0;
    /// The fastest the wave follows the mouse, in px per second: after a quick
    /// swipe it rolls out instead of dropping.
    pub const FOLLOW: f32 = 500.0;
    /// How long the dots take to stretch and shrink.
    pub const ANIMATION_MS: u64 = 150;
    /// Dot fills: sky 35 %, hover 60 %; the active dot is ice.
    pub const DOT_FILL: &str = "#E6F0F959";
    pub const DOT_HOVER: &str = "#E6F0F999";
}

/// The label over the dock: a workspace's number and the apps on it.
pub mod label {
    /// Longer lists are cut off.
    pub const MAX_WIDTH: f32 = 260.0;
    /// Apps it names; the rest are counted.
    pub const MAX_APPS: usize = 3;
    pub const PAD_X: f32 = 10.0;
    pub const PAD_Y: f32 = 5.0;
    /// Between the number and the apps.
    pub const GAP: f32 = 8.0;
    pub const RADIUS: f32 = super::RADIUS * 0.8;
}

/// Volume and mic OSD: a short pill above the dock while the volume, mute or
/// mic mute changes. Fully round like the dock, with the dock's padding and
/// border.
pub mod osd {
    /// How long it stays after the last change.
    pub const SHOW_MS: u64 = 1200;
    /// How often the OSD service compares the audio state.
    pub const TICK_MS: u64 = 50;
    /// Width of the volume meter.
    pub const METER: f32 = 140.0;
    pub const PAD_X: f32 = super::dock::PAD_X;
    pub const PAD_Y: f32 = super::dock::PAD_Y;
    pub const BORDER: f32 = super::dock::BORDER;
    /// Between the glyph and the meter or text.
    pub const GAP: f32 = super::cc::INNER_GAP;
}

/// The countdown before a restart, shutdown or logout, a pill like the OSD.
pub mod leaving {
    pub const SECONDS: u32 = 5;
}

/// Volume popup (click the speaker in the bar): a pill with the OSD's padding.
/// Position, margin and border are the shared POPUP_*.
pub mod volume {
    use super::{POPUP_BORDER, POPUP_MARGIN, osd};

    pub const PAD_X: f32 = osd::PAD_X;
    pub const PAD_Y: f32 = osd::PAD_Y;
    pub const GAP: f32 = osd::GAP;
    /// What one notch of the wheel over the speaker changes, in percent.
    pub const STEP: i32 = 5;
    /// Speaker, gap and slider together.
    pub const INNER: f32 = 240.0;
    pub const WIDTH: f32 = INNER + 2.0 * (POPUP_MARGIN + POPUP_BORDER + PAD_X);
}
