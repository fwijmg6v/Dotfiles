//! Small building blocks shared by the bar, menus and control center.

use std::path::PathBuf;

use amane::{Button, Center, Color, Image, Rectangle, Text, Weight, Widget};

use crate::{hover, theme};

/// `amane/icons/`, found from this source file's path. The generated Cargo
/// project compiles `src/` in place with absolute paths, so `file!()` is
/// absolute: `~/.config/amane/src/ui.rs` on the PC → `~/.config/amane/icons`.
/// (Amane needs absolute image paths and doesn't expand `~`.)
pub fn icons_dir() -> PathBuf {
    let src_file = PathBuf::from(file!());
    src_file
        .parent()
        .and_then(|src| src.parent())
        .map(|amane| amane.join("icons"))
        .unwrap_or_default()
}

/// A coloured SVG from `amane/icons/` (`name` = "mullvad", "control-ink", ...),
/// `size` px square.
pub fn icon(name: &str, size: f32) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .fill(Image::contain(icons_dir().join(format!("{name}.svg"))))
}

/// Width of `text` at `size` px in the UI font. JetBrains Mono is monospace with
/// a 0.6 em advance (600 of 1000 units), and Amane has no public text measuring,
/// so sizes that depend on text (pill buttons, the Go menu position) use this.
pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// Text in the UI colour.
pub fn label(text: &str, size: f32) -> Text {
    Text::new(text).size(size).color(Color::from(theme::FG))
}

/// Bold text (the bar's app name, card titles).
pub fn bold(text: &str, size: f32) -> Text {
    label(text, size).weight(Weight::Bold)
}

/// An eww `.item`: rounded pill around `content` (`content_width` wide), that
/// lights up on hover and runs `on_click`. `pad_x` is the horizontal padding,
/// `height` the pill height.
pub fn pill_button(
    monitor: &str,
    key: &'static str,
    content: impl Widget + 'static,
    content_width: f32,
    pad_x: f32,
    height: f32,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    let fill = if hover::is(monitor, key) { theme::HOVER } else { "#00000000" };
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

#[cfg(test)]
mod tests {
    use super::{icons_dir, text_width};

    #[test]
    fn icons_next_to_src() {
        let dir = icons_dir();
        assert!(dir.is_absolute(), "{dir:?}");
        assert!(dir.join("mullvad.svg").is_file(), "{dir:?}");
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
