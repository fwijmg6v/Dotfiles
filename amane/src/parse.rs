//! Parsers for the plain-text output of the commands the shell runs. Kept free
//! of Amane types so they can be unit-tested with real samples (no JSON: the
//! shell can only depend on `amane` and std).

use std::path::PathBuf;
use std::time::Duration;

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

/// Where to get the cover a player advertises over MPRIS.
#[derive(Debug, PartialEq, Eq)]
pub enum ArtSource {
    File(PathBuf),
    Web(String),
}

/// Only web URLs and local files with an absolute path. Each percent escape
/// is one byte, so decode them all before reading the path as UTF-8.
pub fn art_source(url: &str) -> Option<ArtSource> {
    if url.starts_with("https://") || url.starts_with("http://") {
        return Some(ArtSource::Web(url.to_owned()));
    }
    let path = url.strip_prefix("file://")?;
    if !path.starts_with('/') {
        return None;
    }
    let mut bytes = path.bytes();
    let mut decoded = Vec::with_capacity(path.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            decoded.push((high * 16 + low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    Some(ArtSource::File(String::from_utf8(decoded).ok()?.into()))
}

/// The cache file's extension, from the image itself (players can omit it).
pub fn image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else {
        None
    }
}

/// Fraction played, or no progress line when the player gives no length.
pub fn progress(position: Duration, length: Duration) -> Option<f32> {
    (!length.is_zero()).then(|| position.div_duration_f32(length).clamp(0.0, 1.0))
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

/// Brightness glyph for a level of 0..=1, a sun that fills up: hollow, half
/// (from a third), full (from two thirds). nf-md-brightness_5 / _6 / _7.
pub fn brightness_glyph(level: f32) -> &'static str {
    if level < 1.0 / 3.0 {
        "\u{f00de}"
    } else if level < 2.0 / 3.0 {
        "\u{f00df}"
    } else {
        "\u{f00e0}"
    }
}

/// Apps recording a microphone right now, each once, in the order
/// `pactl list source-outputs` lists them. `sources` is `pactl list short
/// sources` (tab-separated: index, name, ...), `outputs` is `pactl list
/// source-outputs`; both read with LC_ALL=C (pactl's text is localised).
///
/// A capture stream counts unless it records a sink's `.monitor` (desktop
/// audio, not the mic), is a level meter (`stream.monitor = "true"`, which
/// PipeWire sets for pavucontrol's and mixers' peak meters) or is corked
/// (paused). A stream on a source missing from `sources` (one that came and
/// went between the two calls) doesn't count; the next event reads again.
/// The name is `application.name`, else `application.process.binary`, else
/// "Unknown app".
pub fn mic_users(sources: &str, outputs: &str) -> Vec<String> {
    let mics: Vec<&str> = sources
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let index = fields.next()?.trim();
            let name = fields.next()?.trim();
            (!name.ends_with(".monitor")).then_some(index)
        })
        .collect();

    let mut streams: Vec<SourceOutput<'_>> = Vec::new();
    for line in outputs.lines() {
        if line.starts_with("Source Output #") {
            streams.push(SourceOutput::default());
            continue;
        }
        let Some(stream) = streams.last_mut() else {
            continue;
        };
        let line = line.trim();
        if let Some(index) = line.strip_prefix("Source: ") {
            stream.source = Some(index.trim());
        } else if let Some(corked) = line.strip_prefix("Corked: ") {
            stream.corked = corked.trim() == "yes";
        } else if let Some(value) = property(line, "stream.monitor") {
            stream.level_meter = value == "true";
        } else if let Some(name) = property(line, "application.name") {
            stream.name = Some(name);
        } else if let Some(binary) = property(line, "application.process.binary") {
            stream.binary = Some(binary);
        }
    }

    let mut apps: Vec<String> = Vec::new();
    for stream in &streams {
        let on_mic = stream.source.is_some_and(|index| mics.contains(&index));
        if !on_mic || stream.corked || stream.level_meter {
            continue;
        }
        let app = stream.name.or(stream.binary).unwrap_or("Unknown app");
        if !apps.iter().any(|seen| seen == app) {
            apps.push(app.to_owned());
        }
    }
    apps
}

/// Whether a `pactl subscribe` line (LC_ALL=C) can change `mic_users`: any
/// capture stream (source-output) or server event (default source), and a
/// source coming or going. A source's `change` (its volume, which call apps'
/// auto gain moves all the time) can't, so it's skipped.
pub fn mic_event(line: &str) -> bool {
    line.contains(" on source-output ")
        || line.contains(" on server")
        || (line.contains(" on source ") && !line.starts_with("Event 'change'"))
}

/// The parts of one `pactl list source-outputs` block that `mic_users` needs.
#[derive(Debug, Default)]
struct SourceOutput<'a> {
    /// Index of the source it records.
    source: Option<&'a str>,
    corked: bool,
    /// `stream.monitor = "true"`: a peak / level meter, not a recording.
    level_meter: bool,
    name: Option<&'a str>,
    binary: Option<&'a str>,
}

/// The value of a property line `key = "value"` (quotes removed), if `line`
/// is that property.
fn property<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?
        .strip_prefix(" = \"")?
        .strip_suffix('"')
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
    fn cover_files() {
        assert_eq!(
            art_source("file:///tmp/cover.png"),
            Some(ArtSource::File("/tmp/cover.png".into()))
        );
        assert_eq!(
            art_source("file:///tmp/Canci%C3%B3n%20cover.jpg"),
            Some(ArtSource::File("/tmp/Canción cover.jpg".into()))
        );
        for url in [
            "file:///tmp/%xy",
            "file:///tmp/%2",
            "file:///tmp/%FF",
            "file://relative",
            "cover.png",
            "ftp://example.org/cover.png",
            "data:image/png;base64,",
            "",
        ] {
            assert_eq!(art_source(url), None, "{url}");
        }
    }

    #[test]
    fn web_covers() {
        for url in ["http://example.org/a%20b.jpg", "https://example.org/art"] {
            assert_eq!(art_source(url), Some(ArtSource::Web(url.into())));
        }
    }

    #[test]
    fn image_signatures() {
        assert_eq!(image_ext(b"\x89PNG\r\n\x1a\n..."), Some("png"));
        assert_eq!(image_ext(b"\xff\xd8\xff\xe0"), Some("jpg"));
        assert_eq!(image_ext(b"\x89PNG"), None);
        assert_eq!(image_ext(b"\xff\xd8"), None);
        assert_eq!(image_ext(b"GIF89a"), None);
        assert_eq!(image_ext(b""), None);
    }

    #[test]
    fn track_progress() {
        let second = Duration::from_secs(1);
        assert_eq!(progress(second, Duration::ZERO), None);
        assert_eq!(progress(Duration::ZERO, second), Some(0.0));
        assert_eq!(progress(Duration::from_millis(500), second), Some(0.5));
        assert_eq!(progress(second * 2, second), Some(1.0));
    }

    #[test]
    fn volume_glyphs() {
        assert_eq!(volume_glyph(0, false), "\u{f026}");
        assert_eq!(volume_glyph(80, true), "\u{f026}");
        assert_eq!(volume_glyph(49, false), "\u{f027}");
        assert_eq!(volume_glyph(50, false), "\u{f028}");
    }

    #[test]
    fn brightness_glyphs() {
        assert_eq!(brightness_glyph(0.0), "\u{f00de}");
        assert_eq!(brightness_glyph(0.33), "\u{f00de}");
        assert_eq!(brightness_glyph(0.34), "\u{f00df}");
        assert_eq!(brightness_glyph(0.66), "\u{f00df}");
        assert_eq!(brightness_glyph(0.67), "\u{f00e0}");
        assert_eq!(brightness_glyph(1.0), "\u{f00e0}");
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

    /// `pactl list short sources` from pulseaudio 17 on the box: a null sink's
    /// monitor and a null source named "mic".
    const SOURCES: &str = "0\tnull.monitor\tmodule-null-sink.c\ts16le 2ch 44100Hz\tRUNNING\n\
                           1\tmic\tmodule-null-source.c\ts16le 2ch 44100Hz\tRUNNING\n";

    #[test]
    fn mic_users_pulseaudio_sample() {
        // pulseaudio 17: `parecord -d mic --client-name=TestCall` and a plain
        // `parecord -d null.monitor` (desktop audio: not the mic)
        let outputs = "Source Output #0\n\
            \tDriver: protocol-native.c\n\
            \tOwner Module: 0\n\
            \tClient: 2\n\
            \tSource: 1\n\
            \tSample Specification: s16le 2ch 44100Hz\n\
            \tChannel Map: front-left,front-right\n\
            \tFormat: pcm, format.sample_format = \"\\\"s16le\\\"\"  format.rate = \"44100\"  format.channels = \"2\"  format.channel_map = \"\\\"front-left,front-right\\\"\"\n\
            \tCorked: no\n\
            \tMute: no\n\
            \tVolume: front-left: 65536 / 100% / 0.00 dB,   front-right: 65536 / 100% / 0.00 dB\n\
            \t        balance 0.00\n\
            \tBuffer Latency: 0 usec\n\
            \tSource Latency: 1226033 usec\n\
            \tResample method: n/a\n\
            \tProperties:\n\
            \t\tapplication.name = \"TestCall\"\n\
            \t\tmedia.format = \"WAV (Microsoft)\"\n\
            \t\tmedia.name = \"/dev/null\"\n\
            \t\tnative-protocol.peer = \"UNIX socket client\"\n\
            \t\tnative-protocol.version = \"35\"\n\
            \t\tapplication.process.id = \"74129\"\n\
            \t\tapplication.process.user = \"root\"\n\
            \t\tapplication.process.binary = \"pacat\"\n\
            \t\tapplication.language = \"C\"\n\
            \n\
            Source Output #1\n\
            \tDriver: protocol-native.c\n\
            \tOwner Module: 0\n\
            \tClient: 3\n\
            \tSource: 0\n\
            \tCorked: no\n\
            \tMute: no\n\
            \tSource Latency: 0 usec\n\
            \tProperties:\n\
            \t\tmedia.format = \"WAV (Microsoft)\"\n\
            \t\tapplication.name = \"parecord\"\n\
            \t\tapplication.process.binary = \"pacat\"\n";
        assert_eq!(mic_users(SOURCES, outputs), ["TestCall"]);
    }

    /// One source-output block on `source`, with extra lines.
    fn stream(id: u32, source: u32, corked: &str, properties: &str) -> String {
        format!(
            "Source Output #{id}\n\tSource: {source}\n\tCorked: {corked}\n\tProperties:\n{properties}\n"
        )
    }

    #[test]
    fn mic_users_skip_level_meters() {
        // pipewire-pulse marks pavucontrol's peak meters as stream.monitor
        let meter = stream(
            7,
            1,
            "no",
            "\t\tapplication.name = \"pavucontrol\"\n\t\tstream.monitor = \"true\"",
        );
        assert!(mic_users(SOURCES, &meter).is_empty());
    }

    #[test]
    fn mic_users_skip_corked() {
        let paused = stream(3, 1, "yes", "\t\tapplication.name = \"Firefox\"");
        assert!(mic_users(SOURCES, &paused).is_empty());
    }

    #[test]
    fn mic_users_name_fallbacks() {
        let outputs = [
            stream(1, 1, "no", "\t\tapplication.process.binary = \"arecord\""),
            stream(2, 1, "no", "\t\tmedia.name = \"capture\""),
        ]
        .concat();
        assert_eq!(mic_users(SOURCES, &outputs), ["arecord", "Unknown app"]);
    }

    #[test]
    fn mic_users_once_per_app_in_order() {
        let outputs = [
            stream(4, 1, "no", "\t\tapplication.name = \"Firefox\""),
            stream(5, 1, "no", "\t\tapplication.name = \"Discord\""),
            stream(6, 1, "no", "\t\tapplication.name = \"Firefox\""),
        ]
        .concat();
        assert_eq!(mic_users(SOURCES, &outputs), ["Firefox", "Discord"]);
    }

    #[test]
    fn mic_users_unknown_source_and_empty() {
        let gone = stream(8, 9, "no", "\t\tapplication.name = \"Firefox\"");
        assert!(mic_users(SOURCES, &gone).is_empty());
        assert!(mic_users(SOURCES, "").is_empty());
        assert!(mic_users("", "").is_empty());
    }

    #[test]
    fn mic_events() {
        // pactl 17 `subscribe` lines
        assert!(mic_event("Event 'new' on source-output #2"));
        assert!(mic_event("Event 'change' on source-output #2"));
        assert!(mic_event("Event 'remove' on source-output #2"));
        assert!(mic_event("Event 'new' on source #3"));
        assert!(mic_event("Event 'remove' on source #3"));
        assert!(mic_event("Event 'change' on server #4294967295"));
        assert!(!mic_event("Event 'change' on source #1"));
        assert!(!mic_event("Event 'new' on client #7"));
        assert!(!mic_event("Event 'change' on sink-input #4"));
        assert!(!mic_event("Event 'change' on sink #0"));
    }
}
