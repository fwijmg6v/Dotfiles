//! Workspace dock: a pill on the bottom edge of each monitor with that
//! monitor's workspaces as dots. The active dot stretches
//! into a short ice pill; clicking a dot switches to it. The dots swell in a
//! wave around the mouse, like the macOS dock, and the pill widens with them.
//!
//! The window is as wide as the pill can get, clear at the sides, so the wave
//! doesn't resize it (that would jitter by a pixel). Its height never changes:
//! it's reserved, so every window on the monitor would move.

use std::f32::consts::PI;

use amane::{
    Center, Horizontal, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Service, Vertical, Widget, Workspaces, Zone,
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

pub fn view(monitor: &Monitor) -> LayerWindow {
    let mut dots = dots(&monitor.name);
    let resting: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (resting_width, height) = pill_size(&resting);

    let strength = hover::amount(&monitor.name, HOVER_KEY);
    let mouse = DockAnimation::read().mouse(&monitor.name) * resting_width;
    for (dot, growth) in dots.iter_mut().zip(wave(&resting, mouse)) {
        dot.width += growth * strength;
        dot.height += growth * strength;
    }
    let widths: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (width, _) = pill_size(&widths);

    let buttons: Vec<Box<dyn Widget>> = dots
        .iter()
        .map(|dot| Box::new(button(&monitor.name, dot)) as Box<dyn Widget>)
        .collect();
    let name = monitor.name.clone();
    let pill = Rectangle::new()
        .width(width)
        .height(height)
        .fill(theme::BAR_BG)
        .radius(height / 2.0) // a pill whatever its size
        .border(dock::BORDER, theme::INACTIVE_BORDER)
        // the buttons bring half a gap each, and fill the height
        .padding(Padding {
            top: 0.0,
            right: dock::PAD_X - dock::GAP / 2.0,
            bottom: 0.0,
            left: dock::PAD_X - dock::GAP / 2.0,
        })
        .align_child(Center, Center)
        .on_hover(hover::track(&monitor.name, HOVER_KEY))
        // as a fraction, so the pill getting wider doesn't move the wave
        .on_move(move |point| {
            dock_animation::mouse_moved(&name, (point.x / width).clamp(0.0, 1.0));
        })
        .child(Row::new(buttons).align(Center));

    LayerWindow::new()
        .width((resting_width + widest_wave()).ceil())
        .height(height)
        .anchor_vertical(Vertical::Bottom)
        .anchor_horizontal(Horizontal::Middle)
        .margin(Margin {
            top: 0,
            right: 0,
            bottom: theme::EDGE,
            left: 0,
        })
        .layer(Layer::Top)
        .space(Zone::Reserve)
        .namespace("amane-dock")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(ui::CLEAR)
                .align_child(Center, Center)
                .child(pill),
        )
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

/// How much each dot grows with the mouse at `mouse`, measured on the resting
/// pill: a cosine bump, GROW high and REACH to each side.
fn wave(resting: &[f32], mouse: f32) -> Vec<f32> {
    let mut left = dock::BORDER + dock::PAD_X;
    resting
        .iter()
        .map(|width| {
            let distance = (left + width / 2.0 - mouse).abs();
            left += width + dock::GAP;
            if distance < dock::REACH {
                dock::GROW * (1.0 + (PI * distance / dock::REACH).cos()) / 2.0
            } else {
                0.0
            }
        })
        .collect()
}

/// More than all dots together can grow: one GROW per dot on one side's reach,
/// plus one.
fn widest_wave() -> f32 {
    dock::GROW * (dock::REACH / (dock::DOT + dock::GAP) + 1.0)
}

/// A workspace dot: 8 px round dot, ice pill when active, lighter on
/// hover, click focuses the workspace. The area to hit is as tall as the dock and
/// reaches halfway to the next dots.
fn button(monitor: &str, dot: &Dot) -> Rectangle {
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
        .align_child(Center, Center)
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
    use super::{pill_size, wave, widest_wave};
    use crate::theme::dock;

    #[test]
    fn wave_peaks_under_the_mouse() {
        // five dots; the third's centre is 16 + 2 × 14 + 4 = 48
        let grown = wave(&[8.0; 5], 48.0);
        assert!((grown[2] - dock::GROW).abs() < 1e-4);
        assert!(grown[2] > grown[1] && grown[1] > grown[0] && grown[0] > 0.0);
        assert!((grown[1] - grown[3]).abs() < 1e-4);
        // out of reach
        assert_eq!(wave(&[8.0], 200.0), [0.0]);
    }

    #[test]
    fn window_has_room_for_the_widest_wave() {
        for mouse in 0..200 {
            let total: f32 = wave(&[8.0; 12], mouse as f32).iter().sum();
            assert!(total <= widest_wave(), "{total} at {mouse}");
        }
        assert!(dock::DOT + dock::GROW <= pill_size(&[]).1 - 2.0 * dock::BORDER);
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
