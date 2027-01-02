//! Small building blocks shared by the bar, menus and control center.

use std::path::PathBuf;

use amane::{
    Button, Center, Color, Horizontal, Image, Keyboard, Layer, LayerWindow, Margin, Parent,
    Rectangle, Start, Text, Vertical, Weight, Widget,
};

use crate::hover;
use crate::theme::{self, Edge, edge};

/// The shell's folder (`amane/`), found from this source file's path. The
/// generated Cargo project compiles `src/` in place with absolute paths, so
/// `file!()` is absolute: `~/.config/amane/src/ui.rs` on the PC →
/// `~/.config/amane`. (Amane needs absolute paths and doesn't expand `~`.)
fn amane_dir() -> PathBuf {
    let src_file = PathBuf::from(file!());
    src_file
        .parent()
        .and_then(|src| src.parent())
        .map_or_default(PathBuf::from)
}

/// `amane/icons/`: the recoloured SVGs.
pub fn icons_dir() -> PathBuf {
    amane_dir().join("icons")
}

/// `amane/scripts/`: helper scripts.
pub fn scripts_dir() -> PathBuf {
    amane_dir().join("scripts")
}

/// Height of one line of text at `size` px in the UI font (bold or not).
/// Rectangles need explicit heights, so card heights are built from this.
pub fn line_height(size: f32, bold: bool) -> f32 {
    let text = Text::new("Ag").size(size).font(theme::FONT);
    let text = if bold {
        text.weight(Weight::Bold)
    } else {
        text
    };
    text.height_in(10_000.0)
}

/// The slider's track and the OSD's volume meter.
pub fn meter(width: f32, value: f32) -> Rectangle {
    line_meter(width, value, theme::slider::TRACK)
}

/// A rounded track with a pale fill for `value` (0..=1, clamped), which never gets
/// shorter than it is thick. The track has a lit edge.
pub fn line_meter(width: f32, value: f32, thickness: f32) -> Rectangle {
    use theme::slider::{FILL_FROM, FILL_TO};
    let radius = thickness / 2.0;
    let filled = (width * value.clamp(0.0, 1.0)).max(thickness);
    let fill = Rectangle::new()
        .width(filled)
        .height(thickness)
        .radius(radius)
        .shader(amane_dir().join("src/fill.wgsl"))
        .shader_values(vec![
            shader_color(Color::from(FILL_FROM)),
            shader_color(Color::from(FILL_TO)),
        ]);
    let track = Rectangle::new()
        .width(width)
        .height(thickness)
        .fill(theme::slider::TRACK_BG)
        .radius(radius)
        .align_child(Start, Center)
        .child(fill);
    rim(track, radius, &edge::TRACK)
}

/// A slider: a `meter` with no knob, in a taller hit area. Clicking or
/// dragging anywhere on it sets the value: `on_change` gets the fraction 0..=1
/// under the pointer (a press already counts as a drag in Amane, and the drag
/// keeps reporting after the pointer leaves the slider).
pub fn slider(width: f32, value: f32, on_change: impl Fn(f32) + 'static) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(theme::slider::HEIGHT)
        .align_child(Start, Center)
        .on_drag(move |point| on_change(fraction(point.x, width)))
        .child(meter(width, value))
}

/// Where `x` falls along a slider `width` wide, clamped to 0..=1.
fn fraction(x: f32, width: f32) -> f32 {
    if width <= 0.0 {
        0.0
    } else {
        (x / width).clamp(0.0, 1.0)
    }
}

/// A coloured SVG from `amane/icons/` (`name` = "mullvad", "mullvad-ink", ...),
/// `size` px square.
pub fn icon(name: &str, size: f32) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .fill(Image::contain(icons_dir().join(format!("{name}.svg"))))
}

/// Width of `text` at `size` px in the UI font. `JetBrains` Mono is monospace with
/// a 0.6 em advance (600 of 1000 units), and Amane has no public text measuring,
/// so sizes that depend on text (pill buttons, the Go menu position) use this.
pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// `#rrggbb` / `#rrggbbaa` → (r, g, b, a); `None` for anything else.
fn rgba(hex: &str) -> Option<[u8; 4]> {
    let digits = hex.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    let alpha = if digits.len() == 8 { channel(6)? } else { 255 };
    Some([channel(0)?, channel(2)?, channel(4)?, alpha])
}

/// `from` and `to` (hex) mixed by `t` (0 = from, 1 = to), per channel, alpha
/// included: how hover fades blend e.g. transparent into the hover tint.
pub fn mix(from: &str, to: &str, t: f32) -> Color {
    let (Some(a), Some(b)) = (rgba(from), rgba(to)) else {
        return Color::from(to);
    };
    let t = t.clamp(0.0, 1.0);
    let lerp = |i: usize| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8;
    Color::rgba(lerp(0), lerp(1), lerp(2), lerp(3))
}

/// `top` (hex) painted over `under` (hex), as one colour.
pub fn over(top: &str, under: &str) -> Color {
    let (Some(top_rgba), Some(under_rgba)) = (rgba(top), rgba(under)) else {
        return Color::from(top);
    };
    let [top_alpha, under_alpha] = [top_rgba[3], under_rgba[3]].map(|a| f32::from(a) / 255.0);
    let under_share = under_alpha * (1.0 - top_alpha);
    let alpha = top_alpha + under_share;
    if alpha == 0.0 {
        return Color::from(CLEAR);
    }
    let channel = |i: usize| {
        let sum = f32::from(top_rgba[i]) * top_alpha + f32::from(under_rgba[i]) * under_share;
        (sum / alpha).round() as u8
    };
    Color::rgba(
        channel(0),
        channel(1),
        channel(2),
        (alpha * 255.0).round() as u8,
    )
}

/// Fully transparent (the "no hover" end of fades).
pub const CLEAR: &str = "#00000000";

/// What a closed popup (menu, control center) returns instead of its content.
/// `visible(false)` alone should unmap it, but on the user's NVIDIA PC hidden
/// popups were shown anyway (2026-12-03); so a closed popup is also 1×1 px,
/// transparent, click-through and without keyboard: even if a driver maps it,
/// there is nothing to see, click or type into. It keeps the open popup's corner
/// and margins (`vertical`, `horizontal`, `margin`): with no anchor it sat in
/// the screen centre, and Hyprland animated each opening as a slide across the
/// screen to the popup's real place.
pub fn closed_popup(
    namespace: &'static str,
    vertical: Vertical,
    horizontal: Horizontal,
    margin: Margin,
) -> LayerWindow {
    LayerWindow::new()
        .width(1.0)
        .height(1.0)
        .align_vertical(vertical)
        .align_horizontal(horizontal)
        .margin(margin)
        .layer(Layer::Overlay)
        .keyboard(Keyboard::None)
        .click_through()
        .visible(false)
        .namespace(namespace)
        .child(Rectangle::new().width(Parent).height(Parent).fill(CLEAR))
}

/// Draws a lit edge on `rect`, over its fill and under its child. `radius` is the
/// rectangle's own corner radius.
pub fn rim(rect: Rectangle, radius: f32, edge: &Edge) -> Rectangle {
    rim_between(rect, radius, edge, edge, 0.0)
}

/// `rim` on its way from one edge to another, as `t` goes from 0 to 1 (hover).
/// Without a shader where nothing shows: one for each day made the calendar slow.
pub fn rim_between(rect: Rectangle, radius: f32, from: &Edge, to: &Edge, t: f32) -> Rectangle {
    let dark = |edge: &Edge| edge.line + edge.side + edge.glow == 0.0;
    if dark(from) && (t == 0.0 || dark(to)) {
        return rect;
    }
    rect.shader(rim_shader())
        .shader_values(rim_values(radius, from, to, t))
}

/// The shader that draws the rim. It's next to this file, so it is always linked
/// along with it: Amane exits when a shader is missing.
pub fn rim_shader() -> PathBuf {
    amane_dir().join("src/rim.wgsl")
}

/// The rows of numbers it takes for a plain rim (rim.wgsl lists them), `t` of the way
/// from one edge to another.
pub fn rim_values(radius: f32, from: &Edge, to: &Edge, t: f32) -> Vec<[f32; 4]> {
    let lerp = |from: f32, to: f32| from + (to - from) * t;
    let [r, g, b, _] = shader_color(mix(from.color, to.color, t));
    let line = lerp(from.line, to.line);
    let side = lerp(from.side, to.side);
    let glow = lerp(from.glow, to.glow) * edge::SHINE;
    vec![
        // the line lies on top of the one all round
        [r, g, b, line + side * (1.0 - line)],
        [radius, theme::POPUP_BORDER, side, 0.0],
        [glow, lerp(from.reach, to.reach), 0.0, 0.0],
    ]
}

/// A colour the way shaders take it: red, green, blue, alpha, 0 to 1.
pub fn shader_color(color: Color) -> [f32; 4] {
    [color.red(), color.green(), color.blue(), color.alpha()].map(|c| f32::from(c) / 255.0)
}

/// Text in the UI colour.
pub fn label(text: &str, size: f32) -> Text {
    Text::new(text).size(size).color(Color::from(theme::FG))
}

/// Secondary text (subtitles, weekday headers, times).
pub fn dim(text: &str, size: f32) -> Text {
    label(text, size).color(Color::from(theme::DIM))
}

/// A popup's box: POPUP_MARGIN of clear space around a frosted, rounded,
/// rimmed panel (`radius`, usually RADIUS) with `pad` between its border and
/// `content`. Fills its window
/// (menus, control center, calendar).
pub fn popup_box(pad: f32, radius: f32, content: impl Widget + 'static) -> Rectangle {
    let panel = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(theme::BAR_BG)
        .radius(radius)
        .padding(pad + theme::POPUP_BORDER)
        .child(content);
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .padding(theme::POPUP_MARGIN)
        .child(rim(panel, radius, &edge::PANEL))
}

/// Bold text (the bar's app name, card titles).
pub fn bold(text: &str, size: f32) -> Text {
    label(text, size).weight(Weight::Bold)
}

/// A bar item: rounded pill around `content` (`content_width` wide), that
/// lights up on hover and runs `on_click`. `pad_x` is the horizontal padding,
/// `height` the pill height.
pub fn pill_button(
    monitor: &str,
    key: &str,
    content: impl Widget + 'static,
    content_width: f32,
    pad_x: f32,
    height: f32,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    let fill = mix(CLEAR, theme::HOVER, hover::amount(monitor, key));
    Rectangle::new()
        .width(content_width + 2.0 * pad_x)
        .height(height)
        .fill(fill)
        .radius(theme::ITEM_RADIUS)
        .align_child(Center, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(on_click)
        .child(content)
}

/// A small button with a word on it, `height` tall, inside a popup. Its edge lights up
/// under the mouse.
pub fn button(
    monitor: &str,
    key: &str,
    text: &str,
    height: f32,
    radius: f32,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    let button = Rectangle::new()
        .width(button_width(text))
        .height(height)
        .fill(theme::button::FILL)
        .radius(radius)
        .align_child(Center, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(on_click)
        .child(bold(text, theme::cc::SMALL));
    let hovered = hover::amount(monitor, key);
    rim_between(button, radius, &edge::BUTTON, &edge::LIT, hovered)
}

pub fn button_width(text: &str) -> f32 {
    text_width(text, theme::cc::SMALL) + 2.0 * theme::button::PAD_X
}

#[cfg(test)]
mod tests {
    use super::{fraction, icons_dir, rgba, scripts_dir, text_width};

    #[test]
    fn hex_colours() {
        // not palette colours: palette-apply would rewrite those but not the byte arrays
        assert_eq!(rgba("#1234561F"), Some([0x12, 0x34, 0x56, 0x1F]));
        assert_eq!(rgba("#abcdef"), Some([0xAB, 0xCD, 0xEF, 0xFF]));
        assert_eq!(rgba("123456"), None);
        assert_eq!(rgba("#12345"), None);
        assert_eq!(rgba("#zz0000"), None);
    }

    #[test]
    fn mixing_ends_and_middle() {
        use super::mix;
        let c = mix("#00000000", "#E6F0F91F", 0.0);
        assert_eq!(c.alpha(), 0);
        let c = mix("#00000000", "#E6F0F91F", 1.0);
        assert_eq!(c.alpha(), 0x1F);
        let c = mix("#00000000", "#E6F0F920", 0.5);
        assert_eq!(c.alpha(), 0x10);
    }

    #[test]
    fn painting_over() {
        use super::over;
        let channels = |c: amane::Color| [c.red(), c.green(), c.blue(), c.alpha()];
        assert_eq!(
            channels(over("#123456", "#ABCDEF")),
            [0x12, 0x34, 0x56, 0xFF]
        );
        assert_eq!(
            channels(over("#00000000", "#12345680")),
            [0x12, 0x34, 0x56, 0x80]
        );
        assert_eq!(
            channels(over("#FFFFFF80", "#000000")),
            [128, 128, 128, 0xFF]
        );
        assert_eq!(channels(over("#00000000", "#00000000")), [0; 4]);
    }

    #[test]
    fn icons_and_scripts_next_to_src() {
        let dir = icons_dir();
        assert!(dir.is_absolute(), "{dir:?}");
        for name in ["mullvad", "clipboard", "clipboard-sent", "clipboard-failed"] {
            assert!(dir.join(format!("{name}.svg")).is_file(), "{name}");
        }
        for name in ["rim", "fill"] {
            let shader = super::amane_dir().join(format!("src/{name}.wgsl"));
            assert!(shader.is_file(), "{name}"); // Amane exits without it
        }
        assert!(scripts_dir().join("brightness").is_file());
        assert!(scripts_dir().join("tasks").is_file());
        assert!(scripts_dir().join("clipboard-push").is_file());
    }

    #[test]
    fn slider_fraction_clamps() {
        assert!(close(fraction(121.4, 242.8), 0.5));
        assert!(close(fraction(-20.0, 242.8), 0.0));
        assert!(close(fraction(400.0, 242.8), 1.0));
        assert!(close(fraction(5.0, 0.0), 0.0));
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn monospace_widths() {
        assert!(close(text_width("Go", 13.0), 15.6));
        assert!(close(text_width("", 13.0), 0.0));
        // one Nerd Font Mono icon = one cell
        assert!(close(text_width("\u{f303}", 22.0), 13.2));
    }
}
