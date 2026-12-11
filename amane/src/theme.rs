//! Colours and sizes, taken from `palette.toml` and the eww config this shell
//! replaced (`eww/eww.scss`, removed; see git history before "remove eww"). Alpha is the last hex pair
//! (`#rrggbbaa`): eww's `rgba(5, 8, 11, 0.45)` is `#05080B73` (0.45 × 255 ≈ 0x73).

/// UI font (monospace, so text widths are predictable for the Go menu position).
pub const FONT: &str = "JetBrainsMono Nerd Font Mono";
/// Body text size in pixels.
pub const TEXT_SIZE: f32 = 13.0;
/// Nerd Font icon size; Mono draws icons small, hence bigger than text.
pub const ICON_SIZE: f32 = 22.0;

// palette.toml
pub const FG: &str = "#E6F0F9"; // sky: main text
pub const DIM: &str = "#8DA0B0"; // secondary text (ansi 12)
pub const ACCENT: &str = "#BDE1FF"; // ice
pub const INK: &str = "#05080B"; // text on ice

// translucent fills from eww.scss; Hyprland's layer blur frosts them, and their
// alpha must stay above the blur rule's ignore_alpha (0.3)
pub const BAR_BG: &str = "#05080B73"; // rgba(5,8,11,.45): bar, dock, menus, panel
pub const HOVER: &str = "#E6F0F91F"; // rgba(230,240,249,.12)
pub const CARD: &str = "#E6F0F912"; // rgba(230,240,249,.07)
pub const LINE: &str = "#E6F0F91A"; // rgba(230,240,249,.10): borders, separators
pub const INACTIVE_BORDER: &str = "#0F151A"; // Hyprland inactive_border (charcoal)

// Shape and spacing shared by the whole shell: change one value here and every
// piece that uses it follows. Modules below derive from these, never copy them.

/// Corner radius of the popup boxes (power/Go menus, control center). Everything
/// rounded inside them is a fraction of it, so they stay nested (inner < outer).
/// Pills and circles (dock, slider tracks, workspace dots, bubbles) stay fully
/// round whatever this is.
pub const RADIUS: f32 = 10.0;
/// Gap between the bar and the popups under it (eww `:y "6px"`). Popups respect
/// the bar's reserved strip, so this is measured from the bar's bottom edge; the
/// visible gap is this plus POPUP_MARGIN.
pub const POPUP_GAP: i32 = 0;
/// Transparent margin around a popup's box (eww `.menu`/`.panel` `margin: 4px`).
pub const POPUP_MARGIN: f32 = 4.0;
/// Border of the popup boxes.
pub const POPUP_BORDER: f32 = 1.0;
/// How far floating pieces sit from the screen edge: the popups from the left /
/// right, the dock from the bottom (eww `:x "8px"`, `.dock-pill` margin 8px).
pub const EDGE: i32 = 8;

/// Bar height in pixels.
pub const BAR_HEIGHT: f32 = 36.0;
/// Hover pill in the bar (eww `.item`, 6px).
pub const ITEM_RADIUS: f32 = RADIUS * 0.6;

/// Bar contents (eww `.menubar`, `.item`, `.logo`, `.app`, `.go-button`, `.clock`).
pub mod bar {
    /// `.menubar { padding: 0 10px }`
    pub const PAD_X: f32 = 10.0;
    /// `.item { padding: 4px 10px; margin: 4px 0 }`: 36 - 2×4 margin
    pub const ITEM_HEIGHT: f32 = 28.0;
    pub const ITEM_PAD_X: f32 = 10.0;
    /// `.logo { padding: 0 12px; margin: 2px 0 }`: 36 - 2×2
    pub const LOGO_HEIGHT: f32 = 32.0;
    pub const LOGO_PAD_X: f32 = 12.0;
    /// Arch logo (nf-linux-archlinux), as in eww.yuck
    pub const LOGO: &str = "\u{f303}";
    /// `.app` and `.go-button` both have `margin-left: 6px`
    pub const GAP: f32 = 6.0;
    /// `.clock { padding: 0 10px 0 6px }`
    pub const CLOCK_PAD_LEFT: f32 = 6.0;
    pub const CLOCK_PAD_RIGHT: f32 = 10.0;
    /// status icons: GTK "menu" icon size
    pub const STATUS_ICON: f32 = 16.0;
    /// `.status { margin: 0 6px }`, `:spacing 14`
    pub const STATUS_MARGIN: f32 = 6.0;
    pub const STATUS_GAP: f32 = 14.0;
    /// `.off { opacity: 0.35 }`: disconnected ethernet
    pub const OFF_OPACITY: f32 = 0.35;
}

/// Power and Go dropdowns (eww `.menu`, `.menu-item`, `.separator`). Position,
/// margin, border and corner radius are the shared EDGE, POPUP_* and RADIUS.
pub mod menu {
    /// window: `:geometry (geometry :x "8px" :y "6px" :width "200px")`
    pub const WIDTH: f32 = 200.0;
    /// `.menu { margin: 4px; padding: 5px; border-radius: 10px; border: 1px }`
    pub const PAD: f32 = 5.0;
    /// `.menu-item { padding: 4px 10px; border-radius: 5px }` around a 13px label
    pub const ITEM_HEIGHT: f32 = 26.0;
    pub const ITEM_PAD_X: f32 = 10.0;
    pub const ITEM_RADIUS: f32 = super::RADIUS * 0.5;
    /// `.separator { min-height: 1px; margin: 5px 10px }`
    pub const SEP_MARGIN_Y: f32 = 5.0;
    pub const SEP_MARGIN_X: f32 = 10.0;
}

/// Sliders (eww `.level`): thick rounded track, sky fill, no knob.
pub mod slider {
    pub const TRACK: f32 = 10.0;
    /// hit area around the track, so it's easy to grab
    pub const HEIGHT: f32 = 22.0;
    /// rgba(230,240,249,.15)
    pub const TRACK_BG: &str = "#E6F0F926";
}

/// Control center (eww `cc` window, `.panel`, `.card`, `.row`, `.bubble`).
/// Position, margin, border and the panel's corner radius are the shared EDGE,
/// POPUP_* and RADIUS; the radii inside are fractions of RADIUS, panel > card > row.
pub mod cc {
    use super::{POPUP_BORDER, POPUP_MARGIN, RADIUS};

    /// `:geometry (geometry :x "8px" :y "6px" :width "320px" :anchor "top right")`
    pub const WIDTH: f32 = 320.0;
    /// `.panel { margin: 4px; padding: 12px; border-radius: 16px; border: 1px }`
    pub const PAD: f32 = 12.0;
    /// `:spacing 10` between cards
    pub const CARD_GAP: f32 = 10.0;
    /// `.card { padding: 10px; border-radius: 12px }`
    pub const CARD_PAD: f32 = 10.0;
    pub const CARD_RADIUS: f32 = RADIUS * 0.7;
    /// `.row { padding: 4px 6px; border-radius: 10px }`, rows `:spacing 4`
    pub const ROW_PAD_Y: f32 = 4.0;
    pub const ROW_PAD_X: f32 = 6.0;
    pub const ROW_RADIUS: f32 = RADIUS * 0.6;
    pub const ROW_GAP: f32 = 4.0;
    /// `.bubble { min-width: 30px; min-height: 30px; border-radius: 15px }`, rgba(.14)
    pub const BUBBLE: f32 = 30.0;
    pub const BUBBLE_BG: &str = "#E6F0F924";
    /// `.row-sub, .song { font-size: 12px }`
    pub const SMALL: f32 = 12.0;
    /// spacing inside a row / slider line / media row
    pub const INNER_GAP: f32 = 10.0;
    /// `:spacing 6` in the Display card, `:spacing 8` in Sound / Now Playing
    pub const DISPLAY_GAP: f32 = 6.0;
    pub const SECTION_GAP: f32 = 8.0;
    pub const MEDIA_GAP: f32 = 28.0;
    /// `.media { padding: 4px 8px; border-radius: 8px }`
    pub const MEDIA_PAD_Y: f32 = 4.0;
    pub const MEDIA_PAD_X: f32 = 8.0;
    pub const MEDIA_RADIUS: f32 = RADIUS * 0.5;
    /// brightness glyph (nf-md-brightness_6), media glyphs
    pub const BRIGHTNESS: &str = "\u{f00e0}";
    pub const PREV: &str = "\u{f048}";
    pub const PLAY: &str = "\u{f04b}";
    pub const PAUSE: &str = "\u{f04c}";
    pub const NEXT: &str = "\u{f051}";

    /// Width inside the panel (window − margin, border, padding).
    pub const INNER: f32 = WIDTH - 2.0 * (POPUP_MARGIN + POPUP_BORDER + PAD);
    /// Width inside a card.
    pub const CARD_INNER: f32 = INNER - 2.0 * CARD_PAD;
}

/// Dock: a pill on the bottom edge (eww `.dock-pill`), EDGE px up. Always fully
/// round (radius = half its height), so it doesn't follow RADIUS.
pub mod dock {
    pub const PAD_X: f32 = 14.0;
    pub const PAD_Y: f32 = 9.0;
    pub const BORDER: f32 = 2.0;
    /// Workspace dot: 8×8, the active one stretches to 24 wide.
    pub const DOT: f32 = 8.0;
    pub const DOT_ACTIVE: f32 = 24.0;
    pub const GAP: f32 = 6.0;
    /// `.ws { transition: all 150ms }`
    pub const ANIM_MS: u64 = 150;
    /// dot fills: rgba(230,240,249,.35), hover .6, active = ice accent
    pub const DOT_FILL: &str = "#E6F0F959";
    pub const DOT_HOVER: &str = "#E6F0F999";
}
