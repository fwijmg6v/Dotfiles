//! Workspace dock: a pill on the bottom edge of each monitor with that
//! monitor's workspaces as dots. The active dot stretches
//! into a short ice pill; clicking a dot switches to it. Under the mouse a dot
//! grows, and its neighbours a little. The window is exactly
//! as big as the pill and follows its width while the dots animate (Amane
//! sends size changes to the compositor on redraw). Its height never changes:
//! it's reserved, so every window on the monitor would move.

use amane::{
    Center, Horizontal, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Service, Vertical, Widget, Workspaces, Zone,
};

use crate::services::dock_animation::DockAnimation;
use crate::theme::{self, dock};
use crate::{hover, ui};

/// One dot: workspace id, whether it's shown on this monitor, current size, and
/// how far it's faded in as hovered (0 to 1).
struct Dot {
    id: i64,
    active: bool,
    width: f32,
    height: f32,
    hovered: f32,
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let dots = dots(&monitor.name);
    let widths: Vec<f32> = dots.iter().map(|dot| dot.width).collect();
    let (width, height) = pill_size(&widths);
    let buttons: Vec<Box<dyn Widget>> = dots
        .iter()
        .map(|dot| Box::new(button(&monitor.name, dot)) as Box<dyn Widget>)
        .collect();

    LayerWindow::new()
        .width(width)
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
                .child(Row::new(buttons).align(Center)),
        )
}

/// This monitor's regular workspaces (positive ids), in order.
fn dots(monitor: &str) -> Vec<Dot> {
    let animation = DockAnimation::read();
    let mut dots: Vec<Dot> = Workspaces::read()
        .list()
        .iter()
        .filter(|w| w.id() > 0 && w.output() == Some(monitor))
        .map(|w| Dot {
            id: w.id(),
            active: w.active(),
            width: animation.width(w.id(), w.active()),
            height: dock::DOT,
            hovered: 0.0,
        })
        .collect();
    drop(animation);

    for dot in &mut dots {
        dot.hovered = hover::amount(monitor, &key(dot.id));
    }
    let hovered: Vec<f32> = dots.iter().map(|dot| dot.hovered).collect();
    for (dot, growth) in dots.iter_mut().zip(growths(&hovered)) {
        dot.width += growth;
        dot.height += growth;
    }
    dots
}

/// A dot's name for its hover fade.
fn key(id: i64) -> String {
    format!("ws-{id}")
}

/// How much each dot grows, from how far each is faded in as hovered.
fn growths(hovered: &[f32]) -> Vec<f32> {
    let at = |index: Option<usize>| index.and_then(|i| hovered.get(i)).copied().unwrap_or(0.0);
    hovered
        .iter()
        .enumerate()
        .map(|(i, own)| {
            let beside = at(i.checked_sub(1)) + at(Some(i + 1));
            dock::GROW * (own + dock::GROW_BESIDE * beside).min(1.0)
        })
        .collect()
}

/// A workspace dot: 8 px round dot, ice pill when active, lighter on
/// hover, click focuses the workspace. The area to hit is as tall as the dock and
/// reaches halfway to the next dots.
fn button(monitor: &str, dot: &Dot) -> Rectangle {
    let fill = if dot.active {
        amane::Color::from(theme::ACCENT)
    } else {
        ui::mix(dock::DOT_FILL, dock::DOT_HOVER, dot.hovered)
    };
    let id = dot.id;
    Rectangle::new()
        .width(dot.width + dock::GAP)
        .height(Parent)
        .align_child(Center, Center)
        .on_hover(hover::track(monitor, key(id)))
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
    use super::{growths, pill_size};
    use crate::theme::dock;

    #[test]
    fn hovered_dot_grows_most() {
        let beside = dock::GROW * dock::GROW_BESIDE;
        assert_eq!(
            growths(&[0.0, 1.0, 0.0, 0.0]),
            [beside, dock::GROW, beside, 0.0]
        );
        assert_eq!(growths(&[1.0]), [dock::GROW]);
        // moving from one to the next, neither gets bigger than fully hovered
        assert!(growths(&[1.0, 1.0]).iter().all(|&g| g <= dock::GROW));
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
