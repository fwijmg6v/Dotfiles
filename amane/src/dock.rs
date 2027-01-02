//! Workspace dock: a pill on the bottom edge of each monitor with that
//! monitor's workspaces as dots. The active dot stretches into a short ice
//! pill; clicking a dot switches to it, the wheel goes one on or back. Around
//! the mouse the dots swell in a wave, like the macOS dock, and the dock itself
//! bends with them: its top edge rises to a crest, its bottom edge stays put.
//! A label over the crest says what is open there.
//!
//! The window is as big as the dock can get, clear around it, so the wave
//! doesn't resize it (that would jitter by a pixel). It only takes the mouse
//! where the dock is, and only reserves the resting height: anything else would
//! move every window on the monitor.

use std::f32::consts::PI;

use amane::{
    Center, Color, End, Horizontal, InputArea, Keyboard, Layer, LayerWindow, Margin, Monitor,
    Padding, Parent, Rectangle, Row, Service, Vertical, Widget, Workspaces, Zone, children,
};

use crate::services::dock_animation::{self, DockAnimation};
use crate::services::leaving::Leaving;
use crate::services::osd::Osd;
use crate::services::windows::{self, Windows};
use crate::theme::{self, dock, edge, label};
use crate::wheel::{self, Aim};
use crate::{hover, ui};

/// The dock's own name for the hover fade that the wave comes and goes with.
const HOVER_KEY: &str = "dock";

/// One dot: workspace id, whether it's shown on this monitor, current size.
struct Dot {
    id: i64,
    active: bool,
    width: f32,
    height: f32,
}

/// The wave: where its crest is across the dock (0 to 1), how far it's up (0 to
/// 1), and the dock's width at rest, which distances are measured on.
struct Wave {
    crest: f32,
    strength: f32,
    resting_width: f32,
}

impl Wave {
    /// How strong it is `across` the dock (0 to 1): a cosine bump, 0 from
    /// dock::REACH on. rim.wgsl draws the same curve.
    fn at(&self, across: f32) -> f32 {
        let distance = (across - self.crest).abs() * self.resting_width;
        if distance < dock::REACH {
            self.strength * (1.0 + (PI * distance / dock::REACH).cos()) / 2.0
        } else {
            0.0
        }
    }

    /// How far the dock's top edge is up `across` the dock, in px.
    fn rise(&self, across: f32) -> f32 {
        self.height() * self.at(across)
    }

    /// `rise` at the crest of a wave at full strength. Lower near the ends, where it
    /// would bend the round end into a hook.
    fn height(&self) -> f32 {
        let from_end = self.crest.min(1.0 - self.crest) * self.resting_width;
        let t = (from_end / dock::REACH).clamp(0.0, 1.0);
        dock::RISE * t * t * (3.0 - 2.0 * t)
    }
}

/// Everything that follows from the dots and the mouse: shared by the dock and its label.
struct Layout {
    /// As big as the wave makes them.
    dots: Vec<Dot>,
    wave: Wave,
    /// The middle of each dot across the dock (0 to 1), at rest and now.
    resting_centres: Vec<f32>,
    centres: Vec<f32>,
    width: f32,
    resting_height: f32,
    window_width: f32,
}

fn layout(monitor: &str) -> Layout {
    let mut dots = dots(monitor);
    let resting: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (resting_width, resting_height) = pill_size(&resting);
    let mouse = resting_width / 2.0 + DockAnimation::read().mouse(monitor);
    let wave = Wave {
        crest: (cling(mouse, &resting) / resting_width).clamp(0.0, 1.0),
        strength: hover::amount(monitor, HOVER_KEY),
        resting_width,
    };
    let resting_centres = centres(&resting);
    for (dot, &across) in dots.iter_mut().zip(&resting_centres) {
        let growth = dock::GROW * wave.at(across);
        dot.width += growth;
        dot.height += growth;
    }
    let widths: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    Layout {
        dots,
        wave,
        resting_centres,
        centres: centres(&widths),
        width: pill_size(&widths).0,
        resting_height,
        window_width: (resting_width + widest_wave()).ceil(),
    }
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let Layout {
        dots,
        wave,
        centres,
        width,
        resting_height,
        window_width,
        ..
    } = layout(&monitor.name);
    let height = resting_height + dock::RISE;

    let buttons: Vec<Box<dyn Widget>> = dots
        .iter()
        .zip(centres)
        .map(|(dot, across)| {
            // halfway up the dock, which is higher under the crest
            let middle = (resting_height + wave.rise(across)) / 2.0;
            Box::new(button(&monitor.name, dot, middle)) as Box<dyn Widget>
        })
        .collect();
    let (name, scrolled) = (monitor.name.clone(), monitor.name.clone());
    let up = wave.strength > 0.0;
    let fade = hover::track(&monitor.name, HOVER_KEY);
    let body = Rectangle::new()
        .width(width)
        .height(height)
        .on_hover(move |inside| {
            if inside {
                windows::refresh(); // for the label
            }
            fade(inside);
        })
        // from the middle, so the dock getting wider doesn't move the wave
        .on_move(move |point| {
            dock_animation::mouse_moved(&name, point.x - width / 2.0, up);
        })
        .on_scroll(move |scroll| step(&scrolled, wheel::steps("dock", scroll.y)))
        .shader(ui::rim_shader())
        .shader_values(shape(resting_height, &wave))
        // the buttons bring half a gap each
        .align_child(Center, Center)
        .child(Row::new(buttons).align(Center));

    LayerWindow::new()
        .width(window_width)
        .height(height)
        .align_vertical(Vertical::Bottom)
        .align_horizontal(Horizontal::Middle)
        .margin(Margin {
            // counts towards the reserved height, nothing else
            top: -(dock::RISE as i32),
            right: 0,
            bottom: theme::EDGE,
            left: 0,
        })
        .layer(Layer::Top)
        .space(Zone::Reserve)
        .namespace("amane-dock")
        .input_region(input_areas(
            (window_width - width) / 2.0,
            width,
            resting_height,
            &wave,
        ))
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(ui::CLEAR)
                .align_child(Center, Center)
                .child(body),
        )
}

/// `3 Firefox`: the workspace under the wave's crest and what is open on it, over its dot
/// while the mouse is on the dock.
pub fn label(monitor: &Monitor) -> LayerWindow {
    const NAMESPACE: &str = "amane-label";
    // over the crest, as far from it as the dock is from the screen's edge
    let margin = Margin {
        top: 0,
        right: 0,
        bottom: dock::RISE as i32 + theme::EDGE,
        left: 0,
    };
    let closed = || ui::closed_popup(NAMESPACE, Vertical::Bottom, Horizontal::Middle, margin);
    // the OSD and the countdown are in the same place, and matter more
    let place_taken = Osd::read().shown().is_some() || Leaving::read().wait.is_some();
    if !hover::inside(&monitor.name, HOVER_KEY) || place_taken {
        return closed();
    }
    let layout = layout(&monitor.name);
    let distance = |i: usize| (layout.resting_centres[i] - layout.wave.crest).abs();
    let nearest = (0..layout.dots.len()).min_by(|&a, &b| distance(a).total_cmp(&distance(b)));
    let Some(nearest) = nearest else {
        return closed();
    };

    let id = layout.dots[nearest].id;
    let number = id.to_string();
    let apps = app_list(&Windows::read().on(id));
    let size = theme::cc::SMALL;
    let number_width = ui::text_width(&number, size).ceil();
    let room = label::MAX_WIDTH - 2.0 * label::PAD_X - number_width - label::GAP;
    let apps_width = ui::text_width(&apps, size).ceil().min(room);
    let width = number_width + label::GAP + apps_width + 2.0 * label::PAD_X;
    let text_height = ui::line_height(size, false);
    let height = text_height + 2.0 * label::PAD_Y;
    let text = Row::new(children![
        ui::bold(&number, size).color(Color::from(theme::ACCENT)),
        Rectangle::new()
            .width(apps_width)
            .height(text_height)
            .child(ui::label(&apps, size).elide())
    ])
    .gap(label::GAP)
    .align(Center);
    let tag = Rectangle::new()
        .width(width)
        .height(height)
        .fill(theme::BAR_BG)
        .radius(label::RADIUS)
        .align_child(Center, Center)
        .child(text);

    // as wide as it can get in any place, so it doesn't resize as the mouse moves
    let window_width = layout.window_width + label::MAX_WIDTH;
    let middle = window_width / 2.0 + (layout.centres[nearest] - 0.5) * layout.width;
    LayerWindow::new()
        .width(window_width)
        .height(height)
        .align_vertical(Vertical::Bottom)
        .align_horizontal(Horizontal::Middle)
        .margin(margin)
        .layer(Layer::Overlay)
        .keyboard(Keyboard::None)
        .click_through()
        .visible(true) // hidden returned early
        .namespace(NAMESPACE)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(ui::CLEAR)
                .padding(Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: middle - width / 2.0,
                })
                .child(ui::rim(tag, label::RADIUS, &edge::LABEL)),
        )
}

/// `Ghostty, Firefox`, at most label::MAX_APPS of them, then how many more.
fn app_list(apps: &[&str]) -> String {
    if apps.is_empty() {
        return String::from("Empty");
    }
    let shown = apps.len().min(label::MAX_APPS);
    let mut text = apps[..shown].join(", ");
    if shown < apps.len() {
        text.push_str(&format!(" +{}", apps.len() - shown));
    }
    text
}

/// Where the window takes the mouse: the dock at its resting height, and the
/// middle of the crest, so a dot that rose can be hit too.
fn input_areas(left: f32, width: f32, resting_height: f32, wave: &Wave) -> Vec<InputArea> {
    let area = |x: f32, y: f32, width: f32, height: f32| InputArea {
        x: x.floor() as i32,
        y: y as i32,
        width: width.ceil() as i32,
        height: height as i32,
    };
    let mut areas = vec![area(left, dock::RISE, width, resting_height)];
    if wave.strength > 0.5 {
        let crest = left + wave.crest * width - dock::REACH / 2.0;
        areas.push(area(crest, 0.0, dock::REACH, dock::RISE));
    }
    areas
}

/// What rim.wgsl needs to draw the dock: a frosted pill with the glassy rim, its
/// points stretched up from the bottom edge by the wave.
fn shape(resting_height: f32, wave: &Wave) -> Vec<[f32; 4]> {
    let mut values = ui::rim_values(resting_height / 2.0, &edge::PANEL, &edge::PANEL, 0.0);
    values.push(ui::shader_color(Color::from(theme::BAR_BG)));
    values.push([
        dock::RISE,
        wave.height() * wave.strength,
        wave.crest,
        dock::REACH / wave.resting_width,
    ]);
    values
}

/// This monitor's regular workspaces (positive ids), in order, at rest.
fn dots(monitor: &str) -> Vec<Dot> {
    let animation = DockAnimation::read();
    Workspaces::read()
        .list()
        .iter()
        .filter(|w| w.id() > 0 && w.output() == Some(monitor))
        .map(|w| Dot {
            id: w.id(),
            active: w.active(),
            width: animation.width(w.id(), w.active()),
            height: dock::DOT,
        })
        .collect()
}

/// Goes `steps` workspaces on (or back, below 0) on `monitor`, and stops at the ends.
fn step(monitor: &str, steps: i32) {
    static AIM: Aim = Aim::new();
    let dots = dots(monitor);
    let place = |id: i64| dots.iter().position(|dot| dot.id == id);
    let Some(active) = dots.iter().position(|dot| dot.active) else {
        return;
    };
    // the aim may be on another monitor, or gone
    let from = place(AIM.start(dots[active].id)).unwrap_or(active);
    let to = from
        .saturating_add_signed(steps as isize)
        .min(dots.len() - 1);
    if steps != 0 && to != from {
        AIM.set(dots[to].id);
        Workspaces::focus(dots[to].id);
    }
}

/// The middle of each dot across a dock with dots of these widths, 0 to 1.
fn centres(widths: &[f32]) -> Vec<f32> {
    let (total, _) = pill_size(widths);
    let mut left = dock::BORDER + dock::PAD_X;
    widths
        .iter()
        .map(|width| {
            let centre = left + width / 2.0;
            left += width + dock::GAP;
            centre / total
        })
        .collect()
}

/// Where the crest goes for the mouse at `x`, both in px across a resting dock with
/// dots of these widths. Near the middle of a dot it hardly moves, so the dots,
/// which move against the mouse as the wave passes, hold still to be clicked.
fn cling(x: f32, widths: &[f32]) -> f32 {
    let (total, _) = pill_size(widths);
    for (width, across) in widths.iter().zip(centres(widths)) {
        let centre = across * total;
        let half = (width + dock::GAP) / 2.0;
        let t = (x - centre) / half; // -1 to 1 from halfway one gap to halfway the next
        if t.abs() < 1.0 {
            return centre + half * t.signum() * t.abs().powf(dock::CLING);
        }
    }
    x // in the padding at the ends
}

/// More than all dots together can grow: one GROW per dot on one side's reach,
/// plus one.
fn widest_wave() -> f32 {
    dock::GROW * (dock::REACH / (dock::DOT + dock::GAP) + 1.0)
}

/// A workspace dot: 8 px round dot, ice pill when active, lighter on
/// hover, click focuses the workspace. Its middle is `middle` over the bottom
/// edge. The area to hit is as tall as the dock and reaches halfway to the next
/// dots.
fn button(monitor: &str, dot: &Dot, middle: f32) -> Rectangle {
    let key = format!("ws-{}", dot.id);
    let fill = if dot.active {
        Color::from(theme::ACCENT)
    } else {
        ui::mix(
            dock::DOT_FILL,
            dock::DOT_HOVER,
            hover::amount(monitor, &key),
        )
    };
    let id = dot.id;
    Rectangle::new()
        .width(dot.width + dock::GAP)
        .height(Parent)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: middle - dot.height / 2.0,
            left: 0.0,
        })
        .align_child(Center, End)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| Workspaces::focus(id))
        .child(
            Rectangle::new()
                .width(dot.width)
                .height(dot.height)
                .fill(fill)
                .radius(dot.height / 2.0),
        )
}

/// Outer size of the pill for dots of these widths: border + padding + dots
/// with dock::GAP between them.
pub fn pill_size(widths: &[f32]) -> (f32, f32) {
    let content: f32 =
        widths.iter().sum::<f32>() + dock::GAP * widths.len().saturating_sub(1) as f32;
    let width = 2.0 * (dock::BORDER + dock::PAD_X) + content;
    let height = 2.0 * (dock::BORDER + dock::PAD_Y) + dock::DOT;
    (width, height)
}

#[cfg(test)]
mod tests {
    use super::{Wave, app_list, centres, cling, pill_size, widest_wave};
    use crate::theme::dock;

    fn wave(crest: f32, strength: f32, resting_width: f32) -> Wave {
        Wave {
            crest,
            strength,
            resting_width,
        }
    }

    #[test]
    fn wave_peaks_under_the_mouse() {
        let wave = wave(0.5, 1.0, 100.0);
        assert!((wave.at(0.5) - 1.0).abs() < 1e-6);
        assert!(wave.at(0.5) > wave.at(0.6) && wave.at(0.6) > wave.at(0.7));
        assert!((wave.at(0.4) - wave.at(0.6)).abs() < 1e-4);
        assert!(wave.at(0.9).abs() < f32::EPSILON); // 40 px away
    }

    #[test]
    fn crest_clings_to_dots_without_jumps() {
        let widths = [8.0, 24.0, 8.0, 8.0];
        let (total, _) = pill_size(&widths);
        for across in centres(&widths) {
            let centre = across * total;
            assert!((cling(centre, &widths) - centre).abs() < 1e-3);
            assert!((cling(centre + 3.0, &widths) - centre).abs() < 1.0); // holds still
        }
        let mut last = cling(0.0, &widths);
        for tenth in 1..=(total * 10.0) as usize {
            let crest = cling(tenth as f32 / 10.0, &widths);
            assert!(crest >= last - 1e-3 && crest - last < 0.5, "{tenth}");
            last = crest;
        }
    }

    #[test]
    fn window_has_room_for_the_widest_wave() {
        let widths = [8.0; 12];
        let (total, height) = pill_size(&widths);
        for crest in 0..=100 {
            let wave = wave(crest as f32 / 100.0, 1.0, total);
            let grown: f32 = centres(&widths)
                .iter()
                .map(|&across| dock::GROW * wave.at(across))
                .sum();
            assert!(grown <= widest_wave(), "{grown} at {crest}");
        }
        assert!(dock::DOT + dock::GROW <= height + dock::RISE - 2.0 * dock::BORDER);
    }

    #[test]
    fn wave_fits_the_window_and_makes_no_hook() {
        let middle = wave(0.5, 1.0, 120.0);
        assert!((middle.rise(0.5) - dock::RISE).abs() < 1e-3);
        for across in 0..=100 {
            let across = across as f32 / 100.0;
            assert!((0.0..=dock::RISE).contains(&middle.rise(across)));
            assert!(wave(0.0, 1.0, 120.0).rise(across) < 1e-3); // at the round end
            assert!(wave(0.5, 0.0, 120.0).rise(across) < 1e-3); // at rest
        }
    }

    #[test]
    fn label_lists_a_few_apps() {
        assert_eq!(app_list(&[]), "Empty");
        assert_eq!(app_list(&["Ghostty", "Firefox"]), "Ghostty, Firefox");
        assert_eq!(app_list(&["A", "B", "C", "D", "E"]), "A, B, C +2");
    }

    #[test]
    fn empty_pill_is_just_frame() {
        assert_eq!(pill_size(&[]), (32.0, 30.0));
    }

    #[test]
    fn dots_gaps_and_active_pill() {
        // 8 + 6 + 24 + 6 + 8 = 52 content, + 32 frame
        assert_eq!(pill_size(&[8.0, 24.0, 8.0]), (84.0, 30.0));
        assert_eq!(pill_size(&[24.0]), (56.0, 30.0));
    }
}
