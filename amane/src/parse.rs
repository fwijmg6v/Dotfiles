//! Parsers for the plain-text output of the commands the shell runs. Kept free
//! of Amane types so they can be unit-tested with real samples (no JSON: the
//! shell can only depend on `amane` and std).

/// The bar's app label for a Hyprland window class, as eww did it: the last
/// dot-separated part, first letter upper-cased; no window → "Desktop".
/// `org.gnome.Nautilus` → "Nautilus", `com.mitchellh.ghostty` → "Ghostty".
pub fn app_name(class: &str) -> String {
    let last = class.rsplit('.').next().unwrap_or("").trim();
    let mut letters = last.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::from("Desktop"),
    }
}

/// Window class from one Hyprland socket2 line, if it's an `activewindow` event:
/// `activewindow>>CLASS,TITLE` (the title may itself contain commas).
/// `activewindow>>,` means no window has focus (empty class).
pub fn active_window_class(event: &str) -> Option<&str> {
    let rest = event.strip_prefix("activewindow>>")?;
    Some(rest.split(',').next().unwrap_or(""))
}

/// Window class from `hyprctl activewindow` (plain text: a `\tclass: NAME` line),
/// or "" when nothing has focus ("Invalid" / no class line).
pub fn hyprctl_class(output: &str) -> &str {
    output
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("class: "))
        .map(str::trim)
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_names_like_eww() {
        assert_eq!(app_name("com.mitchellh.ghostty"), "Ghostty");
        assert_eq!(app_name("org.gnome.Nautilus"), "Nautilus");
        assert_eq!(app_name("firefox-esr"), "Firefox-esr");
        assert_eq!(app_name("steam"), "Steam");
        assert_eq!(app_name(""), "Desktop");
    }

    #[test]
    fn socket2_active_window() {
        assert_eq!(
            active_window_class("activewindow>>com.mitchellh.ghostty,~/Dotfiles: nvim, x"),
            Some("com.mitchellh.ghostty")
        );
        assert_eq!(active_window_class("activewindow>>,"), Some(""));
        assert_eq!(active_window_class("activewindowv2>>55d1e0"), None);
        assert_eq!(active_window_class("workspace>>3"), None);
    }

    #[test]
    fn hyprctl_activewindow_output() {
        let out = "Window 55d1e0b8 -> nvim:\n\tmapped: 1\n\tclass: com.mitchellh.ghostty\n\ttitle: nvim\n";
        assert_eq!(hyprctl_class(out), "com.mitchellh.ghostty");
        assert_eq!(hyprctl_class("Invalid\n"), "");
        assert_eq!(hyprctl_class(""), "");
    }
}
