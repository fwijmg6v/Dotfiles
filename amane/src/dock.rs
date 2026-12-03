//! Workspace dock: a pill on the bottom edge of each monitor (eww `dock` window).
//! The window is exactly as big as the pill and is resized when the number of
//! workspaces changes (Amane sends size changes to the compositor on redraw).

use amane::{
    Horizontal, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Vertical, Zone,
};

use crate::theme::{self, dock as d};

pub fn view(_monitor: &Monitor) -> LayerWindow {
    // M4 fills in this monitor's workspaces; until then the pill is empty.
    let dots: &[bool] = &[];
    let (width, height) = pill_size(dots);

    LayerWindow::new()
        .width(width)
        .height(height)
        .anchor_vertical(Vertical::Bottom)
        .anchor_horizontal(Horizontal::Middle)
        .margin(Margin {
            top: 0,
            right: 0,
            bottom: d::MARGIN_BOTTOM,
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
                .radius(d::RADIUS)
                .border(d::BORDER, theme::INACTIVE_BORDER)
                .padding(Padding {
                    top: d::PAD_Y,
                    right: d::PAD_X,
                    bottom: d::PAD_Y,
                    left: d::PAD_X,
                }),
        )
}

/// Outer size of the pill for these dots (`true` = the active workspace):
/// border + padding + dots (8 wide, the active one 24) with 6 px gaps.
pub fn pill_size(dots: &[bool]) -> (f32, f32) {
    let content: f32 = dots
        .iter()
        .map(|&active| if active { d::DOT_ACTIVE } else { d::DOT })
        .sum::<f32>()
        + d::GAP * dots.len().saturating_sub(1) as f32;
    let width = 2.0 * (d::BORDER + d::PAD_X) + content;
    let height = 2.0 * (d::BORDER + d::PAD_Y) + d::DOT;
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
        assert_eq!(pill_size(&[false, true, false]), (84.0, 30.0));
        assert_eq!(pill_size(&[true]), (56.0, 30.0));
    }
}
