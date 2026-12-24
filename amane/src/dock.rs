//! Workspace dock: a pill on the bottom edge of each monitor with that
//! monitor's workspaces as dots. The active dot stretches
//! into a short ice pill; clicking a dot switches to it. Around the mouse the
//! dots swell in a wave, like the macOS dock, and the dock itself bends with
//! them: its top edge rises to a crest, its bottom edge stays put.
//!
//! The window is as big as the dock can get, clear around it, so the wave
//! doesn't resize it (that would jitter by a pixel). It only takes the mouse
//! where the dock is, and only reserves the resting height: anything else would
//! move every window on the monitor.

use std::f32::consts::PI;

use amane::{
    Canvas, Center, End, Horizontal, InputArea, Layer, LayerWindow, Margin, Monitor, Padding,
    Parent, Path, Rectangle, Row, Service, Shape, Stack, Vertical, Widget, Workspaces, Zone,
    children,
};

use crate::services::dock_animation::{self, DockAnimation};
use crate::theme::{self, dock};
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
    /// dock::REACH on.
    fn at(&self, across: f32) -> f32 {
        let distance = (across - self.crest).abs() * self.resting_width;
        if distance < dock::REACH {
            self.strength * (1.0 + (PI * distance / dock::REACH).cos()) / 2.0
        } else {
            0.0
        }
    }

    /// How far the dock's top edge is up `across` the dock, in px. Near the ends
    /// the crest is lower: at full height it would bend the round end into a hook.
    fn rise(&self, across: f32) -> f32 {
        let from_end = self.crest.min(1.0 - self.crest) * self.resting_width;
        let t = (from_end / dock::REACH).clamp(0.0, 1.0);
        dock::RISE * self.at(across) * t * t * (3.0 - 2.0 * t)
    }
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let mut dots = dots(&monitor.name);
    let resting: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (resting_width, resting_height) = pill_size(&resting);
    let mouse = resting_width / 2.0 + DockAnimation::read().mouse(&monitor.name);
    let wave = Wave {
        crest: (cling(mouse, &resting) / resting_width).clamp(0.0, 1.0),
        strength: hover::amount(&monitor.name, HOVER_KEY),
        resting_width,
    };
    for (dot, across) in dots.iter_mut().zip(centres(&resting)) {
        let growth = dock::GROW * wave.at(across);
        dot.width += growth;
        dot.height += growth;
    }
    let widths: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (width, _) = pill_size(&widths);
    let height = resting_height + dock::RISE;

    let buttons: Vec<Box<dyn Widget>> = dots
        .iter()
        .zip(centres(&widths))
        .map(|(dot, across)| {
            // halfway up the dock, which is higher under the crest
            let middle = (resting_height + wave.rise(across)) / 2.0;
            Box::new(button(&monitor.name, dot, middle)) as Box<dyn Widget>
        })
        .collect();
    let outline = outline(width, resting_height, &wave)
        .into_iter()
        .enumerate()
        .fold(Path::new(), |path, (i, (x, y))| {
            if i == 0 {
                path.move_to(x, y)
            } else {
                path.line_to(x, y)
            }
        })
        .close()
        .fill(theme::BAR_BG)
        .stroke(dock::BORDER, theme::INACTIVE_BORDER);
    let name = monitor.name.clone();
    let up = wave.strength > 0.0;
    let body = Rectangle::new()
        .width(width)
        .height(height)
        .on_hover(hover::track(&monitor.name, HOVER_KEY))
        // from the middle, so the dock getting wider doesn't move the wave
        .on_move(move |point| {
            dock_animation::mouse_moved(&name, point.x - width / 2.0, up);
        })
        .child(Stack::new(children![
            Canvas::new()
                .width(width)
                .height(height)
                .shapes(vec![Box::new(outline)]),
            // the buttons bring half a gap each
            Rectangle::new()
                .width(width)
                .height(height)
                .align_child(Center, Center)
                .child(Row::new(buttons).align(Center)),
        ]));

    let window_width = (resting_width + widest_wave()).ceil();
    LayerWindow::new()
        .width(window_width)
        .height(height)
        .anchor_vertical(Vertical::Bottom)
        .anchor_horizontal(Horizontal::Middle)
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

/// The dock's outline, clockwise from the top left, in the middle of its border.
/// It's a pill whose points are pulled up from the bottom edge by the wave.
fn outline(width: f32, resting_height: f32, wave: &Wave) -> Vec<(f32, f32)> {
    const STEP: f32 = 1.5; // px between points along the top
    const TURN: usize = 24; // points in each round end
    let inset = dock::BORDER / 2.0;
    let bottom = resting_height + dock::RISE - inset;
    let tall = resting_height - dock::BORDER;
    let radius = tall / 2.0;
    let (left, right) = (inset + radius, width - inset - radius);

    let mut pill: Vec<(f32, f32)> = Vec::new(); // x, and height over the bottom edge
    let steps = ((right - left) / STEP).ceil().max(1.0) as usize;
    pill.extend((0..steps).map(|i| (left + (right - left) * i as f32 / steps as f32, tall)));
    let turn = |centre: f32, side: f32| {
        (0..=TURN).map(move |i| {
            let angle = PI * i as f32 / TURN as f32;
            (
                centre + side * radius * angle.sin(),
                radius + side * radius * angle.cos(),
            )
        })
    };
    pill.extend(turn(right, 1.0));
    pill.extend(turn(left, -1.0));

    pill.into_iter()
        .map(|(x, up)| {
            let stretch = 1.0 + wave.rise(x / width) / tall;
            (x, bottom - up * stretch)
        })
        .collect()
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
        amane::Color::from(theme::ACCENT)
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
    use super::{Wave, centres, cling, outline, pill_size, widest_wave};
    use crate::theme::dock;

    const REST: f32 = 30.0;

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
    fn outline_is_a_pill_that_only_rises() {
        let inset = dock::BORDER / 2.0;
        let bottom = REST + dock::RISE - inset;
        let flat = outline(120.0, REST, &wave(0.5, 0.0, 120.0));
        let bent = outline(120.0, REST, &wave(0.5, 1.0, 120.0));
        let top = |points: &[(f32, f32)]| points.iter().fold(f32::MAX, |y, p| y.min(p.1));
        assert!((top(&flat) - (dock::RISE + inset)).abs() < 1e-3);
        assert!((top(&bent) - inset).abs() < 0.1); // the crest just fits the window
        let at_the_end = outline(120.0, REST, &wave(0.0, 1.0, 120.0));
        assert!((top(&at_the_end) - top(&flat)).abs() < 1e-3); // no hook
        for (flat, bent) in flat.iter().zip(&bent) {
            assert!(bent.1 <= flat.1 + 1e-3 && bent.1 <= bottom + 1e-3);
            assert!(flat.0 >= inset - 1e-3 && flat.0 <= 120.0 - inset + 1e-3);
        }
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
