//! Parsers for the plain-text output of the commands the shell runs. Kept free
//! of Amane types so they can be unit-tested with real samples (no JSON: the
//! shell can only depend on `amane` and std).

use crate::date::Date;

/// The bar's app label for a window class (Hyprland) or app id (Mango): the last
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
        .map_or("", str::trim)
}

/// App id from one line of Mango's `mmsg get|watch focusing-client` (one JSON
/// object per line, `"appid":"NAME"`), or "" when nothing has focus
/// (`"appid":null`, or `{"error":"no focused client"}`). A quote inside a title
/// is escaped (`\"`), so a title can't fake the key.
pub fn mango_appid(json: &str) -> &str {
    json.split_once("\"appid\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(id, _)| id)
}

/// Mullvad tunnel state, as far as the bar and control center care.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vpn {
    Connected,
    Connecting,
    /// Disconnected, blocked, disconnecting, or no daemon.
    Off,
}

/// Mullvad state from `mullvad status` (plain text): the first word of the
/// first line. "Connected", "Connecting to ...", "Disconnected",
/// "Blocked: ..."; empty output (no daemon, no mullvad) is Off.
pub fn mullvad_state(output: &str) -> Vpn {
    let word = output
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().next())
        .map(|word| word.trim_end_matches(':').to_lowercase());
    match word.as_deref() {
        Some("connected") => Vpn::Connected,
        Some("connecting") => Vpn::Connecting,
        _ => Vpn::Off,
    }
}

/// Tailscale backend state, as far as the bar and control center care.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tailnet {
    Running,
    NeedsLogin,
    /// Stopped, starting, or no tailscale.
    Off,
}

/// Tailscale state from `tailscale status --json | jq -r .BackendState`
/// (`Running`, `NeedsLogin`, `Stopped`, ...; empty when tailscale is missing).
pub fn tailscale_state(output: &str) -> Tailnet {
    match output.trim() {
        "Running" => Tailnet::Running,
        "NeedsLogin" => Tailnet::NeedsLogin,
        _ => Tailnet::Off,
    }
}

/// The first ethernet device in `nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ethernet {
    /// Interface name, empty when there's no ethernet adapter.
    pub device: String,
    /// Whether the device is connected.
    pub on: bool,
    /// Connection profile name ("Wired connection 1").
    pub connection: String,
}

pub fn ethernet(output: &str) -> Ethernet {
    output
        .lines()
        .map(nmcli_fields)
        .find(|fields| fields.get(1).map(String::as_str) == Some("ethernet"))
        .map_or_default(|fields| Ethernet {
            device: fields.first().cloned().unwrap_or_default(),
            on: fields.get(2).map(String::as_str) == Some("connected"),
            connection: fields.get(3).cloned().unwrap_or_default(),
        })
}

/// Splits one `nmcli -t` line on `:`, undoing its `\:` and `\\` escapes.
fn nmcli_fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let (Some(field), Some(next)) = (fields.last_mut(), chars.next()) {
                    field.push(next);
                }
            }
            ':' => fields.push(String::new()),
            _ => {
                if let Some(field) = fields.last_mut() {
                    field.push(c);
                }
            }
        }
    }
    fields
}

/// A monitor that answers DDC/CI, from `scripts/brightness get`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Display {
    /// Connector ("DP-1").
    pub name: String,
    /// I²C bus ddcutil talks to it on.
    pub bus: u32,
    pub model: String,
    /// Brightness (VCP 10) and its maximum.
    pub value: u32,
    pub max: u32,
}

/// `NAME BUS MODEL VALUE MAX` per line; malformed lines are skipped.
pub fn displays(output: &str) -> Vec<Display> {
    output
        .lines()
        .filter_map(|line| {
            let mut field = line.split_whitespace();
            Some(Display {
                name: field.next()?.to_owned(),
                bus: field.next()?.parse().ok()?,
                model: field.next()?.to_owned(),
                value: field.next()?.parse().ok()?,
                max: field.next()?.parse().ok().filter(|&max| max > 0)?,
            })
        })
        .collect()
}

/// A pending Taskwarrior task with a due date, from `scripts/tasks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Local due day.
    pub due: Date,
    /// Local due time (`HH:MM`); `None` at midnight, Taskwarrior's "all day".
    pub time: Option<String>,
    pub project: String,
    pub description: String,
}

/// `scripts/tasks` output: `DATE<TAB>TIME<TAB>PROJECT<TAB>DESCRIPTION` per line,
/// sorted by due day and time (all-day first); lines without a valid date are
/// skipped. An `error<TAB>MESSAGE` line (no Taskwarrior, export failed) makes
/// the whole result that message.
pub fn tasks(output: &str) -> Result<Vec<Task>, String> {
    if let Some(message) = output.lines().find_map(|line| line.strip_prefix("error\t")) {
        return Err(message.trim().to_owned());
    }
    let mut tasks: Vec<Task> = output
        .lines()
        .filter_map(|line| {
            let mut field = line.splitn(4, '\t');
            let due = Date::parse(field.next()?)?;
            let time = field.next()?.trim();
            Some(Task {
                due,
                time: (!time.is_empty() && time != "00:00").then(|| time.to_owned()),
                project: field.next()?.trim().to_owned(),
                description: field.next()?.trim().to_owned(),
            })
        })
        .collect();
    tasks.sort_by(|a, b| (a.due, &a.time).cmp(&(b.due, &b.time)));
    Ok(tasks)
}

/// Speaker glyph: muted or 0 → off, below 50 → low, else high.
pub fn volume_glyph(volume: u8, muted: bool) -> &'static str {
    if muted || volume == 0 {
        "\u{f026}"
    } else if volume < 50 {
        "\u{f027}"
    } else {
        "\u{f028}"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mullvad_states() {
        let connected = "Connected\n    Relay:                  ch-zrh-wg-501\n";
        assert_eq!(mullvad_state(connected), Vpn::Connected);
        assert_eq!(
            mullvad_state("Connecting to ch-zrh-wg-501\n"),
            Vpn::Connecting
        );
        assert_eq!(mullvad_state("Disconnected\n"), Vpn::Off);
        assert_eq!(mullvad_state("Blocked: This device is offline\n"), Vpn::Off);
        assert_eq!(mullvad_state(""), Vpn::Off);
    }

    #[test]
    fn tailscale_states() {
        assert_eq!(tailscale_state("Running\n"), Tailnet::Running);
        assert_eq!(tailscale_state("NeedsLogin\n"), Tailnet::NeedsLogin);
        assert_eq!(tailscale_state("Stopped\n"), Tailnet::Off);
        assert_eq!(tailscale_state(""), Tailnet::Off);
        assert_eq!(tailscale_state("null\n"), Tailnet::Off);
    }

    #[test]
    fn nmcli_ethernet() {
        let out = "enp42s0:ethernet:connected:Wired connection 1\n\
                   tailscale0:tun:connected (externally):tailscale0\n\
                   lo:loopback:connected (externally):lo\n";
        assert_eq!(
            ethernet(out),
            Ethernet {
                device: "enp42s0".into(),
                on: true,
                connection: "Wired connection 1".into()
            }
        );
        let off = "wlan0:wifi:unavailable:\nenp9s0:ethernet:unavailable:\n";
        assert_eq!(
            ethernet(off),
            Ethernet {
                device: "enp9s0".into(),
                on: false,
                connection: String::new()
            }
        );
        assert_eq!(ethernet(""), Ethernet::default());
    }

    #[test]
    fn nmcli_escapes() {
        assert_eq!(
            nmcli_fields(r"eth0:ethernet:connected:Home\: LAN \\ 2"),
            vec!["eth0", "ethernet", "connected", r"Home: LAN \ 2"]
        );
    }

    #[test]
    fn ddc_displays() {
        let out = "HDMI-A-1 5 MB16QHG 70 100\nDP-1 6 PG27QRT1B 40 100\nbroken line\nDP-2 8 PA278CV 30 0\n";
        let displays = displays(out);
        assert_eq!(displays.len(), 2, "{displays:?}");
        assert_eq!(
            displays[0],
            Display {
                name: "HDMI-A-1".into(),
                bus: 5,
                model: "MB16QHG".into(),
                value: 70,
                max: 100
            }
        );
        assert_eq!(displays[1].bus, 6);
        assert!(super::displays("").is_empty());
    }

    #[test]
    fn task_lines() {
        // real `scripts/tasks` output (Taskwarrior 2.6.2 export, TZ=Europe/Berlin)
        let out = "2026-12-22\t15:30\thealth\tDentist\n\
                   2026-12-31\t00:00\t\tPay rent, \"quoted\"  backslash\n\
                   2026-12-10\t01:00\t\tOld thing\n\
                   2026-12-22\t00:00\t\tDay task\n\
                   not a task\n\
                   2026-02-30\t10:00\t\tbad date\n";
        let tasks = tasks(out).unwrap();
        let order: Vec<&str> = tasks.iter().map(|t| t.description.as_str()).collect();
        assert_eq!(
            order,
            [
                "Old thing",
                "Day task",
                "Dentist",
                "Pay rent, \"quoted\"  backslash"
            ]
        );
        assert_eq!(
            tasks[2],
            Task {
                due: Date::parse("2026-12-22").unwrap(),
                time: Some("15:30".into()),
                project: "health".into(),
                description: "Dentist".into(),
            }
        );
        assert_eq!(tasks[1].time, None);
        assert_eq!(tasks[3].project, "");
        assert_eq!(super::tasks(""), Ok(Vec::new()));
        assert_eq!(
            super::tasks("2026-12-22\t15:30\t\tDentist\nerror\tCould not read tasks\n"),
            Err("Could not read tasks".into())
        );
    }

    #[test]
    fn volume_glyphs() {
        assert_eq!(volume_glyph(0, false), "\u{f026}");
        assert_eq!(volume_glyph(80, true), "\u{f026}");
        assert_eq!(volume_glyph(49, false), "\u{f027}");
        assert_eq!(volume_glyph(50, false), "\u{f028}");
    }

    #[test]
    fn app_names() {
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

    #[test]
    fn mmsg_focusing_client() {
        // shapes from mango's ipc.c (build_client_json, and the no-focus replies)
        let line = r#"{"id":3,"pid":1234,"title":"say \"appid\":\"x\"","appid":"com.mitchellh.ghostty","monitor":"DP-1","tags":[1]}"#;
        assert_eq!(mango_appid(line), "com.mitchellh.ghostty");
        assert_eq!(mango_appid(r#"{"id":null,"title":null,"appid":null}"#), "");
        assert_eq!(mango_appid(r#"{"error":"no focused client"}"#), "");
        assert_eq!(mango_appid(""), "");
    }
}
