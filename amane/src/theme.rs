//! Colours and sizes, taken from `palette.toml` and `eww/eww.scss` so the Amane
//! shell looks like the eww one it replaces. Alpha is the last hex pair
//! (`#rrggbbaa`): eww's `rgba(9, 10, 15, 0.45)` is `#090A0F73` (0.45 × 255 ≈ 0x73).

// The full palette is defined up front; later milestones (bar items, menus,
// control center) use the rest. M9 removes this allow.
#![allow(dead_code)]

/// UI font (monospace, so text widths are predictable for the Go menu position).
pub const FONT: &str = "JetBrainsMono Nerd Font Mono";
/// Body text size in pixels.
pub const TEXT_SIZE: f32 = 13.0;
/// Nerd Font icon size; Mono draws icons small, hence bigger than text.
pub const ICON_SIZE: f32 = 22.0;

// palette.toml
pub const FG: &str = "#E6F0FA"; // sky: main text
pub const DIM: &str = "#8DA0B0"; // secondary text (ansi 12)
pub const ACCENT: &str = "#BCE3FF"; // ice
pub const INK: &str = "#090A0F"; // text on ice

// translucent fills from eww.scss; Hyprland's layer blur frosts them, and their
// alpha must stay above the blur rule's ignore_alpha (0.3)
pub const BAR_BG: &str = "#090A0F73"; // rgba(9,10,15,.45): bar, dock, menus, panel
pub const HOVER: &str = "#E6F0FA1F"; // rgba(230,240,250,.12)
pub const CARD: &str = "#E6F0FA12"; // rgba(230,240,250,.07)
pub const LINE: &str = "#E6F0FA1A"; // rgba(230,240,250,.10): borders, separators
pub const INACTIVE_BORDER: &str = "#161B22"; // Hyprland inactive_border (charcoal)

/// Bar height in pixels.
pub const BAR_HEIGHT: f32 = 36.0;

/// Dock: a pill on the bottom edge (eww `.dock-pill`).
pub mod dock {
    pub const MARGIN_BOTTOM: i32 = 8;
    pub const PAD_X: f32 = 14.0;
    pub const PAD_Y: f32 = 9.0;
    pub const BORDER: f32 = 2.0;
    pub const RADIUS: f32 = 14.0;
    /// Workspace dot: 8×8, the active one stretches to 24 wide.
    pub const DOT: f32 = 8.0;
    pub const DOT_ACTIVE: f32 = 24.0;
    pub const GAP: f32 = 6.0;
}
