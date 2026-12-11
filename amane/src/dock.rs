//! Workspace dock: a pill on the bottom edge of each monitor with that
//! monitor's workspaces as dots. The active dot stretches
//! into a short ice pill; clicking a dot switches to it. The window is exactly
//! as big as the pill and follows its width while the dots animate (Amane
//! sends size changes to the compositor on redraw).

use amane::{
    Center, Horizontal, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Service, Vertical, Widget, Workspaces, Zone,
};

use crate::services::dock_animation::DockAnimation;
use crate::theme::{self, dock};
use crate::{hover, ui};

/// One dot: workspace id, whether it's shown on this monitor, current width.
struct Dot {
    id: i64,
    active: bool,
    width: f32,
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
                .padding(Padding {
                    top: dock::PAD_Y,
                    right: dock::PAD_X,
                    bottom: dock::PAD_Y,
                    left: dock::PAD_X,
                })
                .align_child(Center, Center)
                .child(Row::new(buttons).gap(dock::GAP).align(Center)),
        )
}

/// This monitor's regular workspaces (positive ids), in order.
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
        })
        .collect()
}

/// A workspace dot: 8 px round dot, ice pill when active, lighter on
/// hover, click focuses the workspace.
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
        .width(dot.width)
        .height(dock::DOT)
        .fill(fill)
        .radius(dock::DOT / 2.0)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| Workspaces::focus(id))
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
    use super::pill_size;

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
