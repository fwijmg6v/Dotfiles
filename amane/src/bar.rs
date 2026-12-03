//! Top bar, one per monitor (eww `bar` window).

use amane::{Full, Layer, LayerWindow, Monitor, Parent, Rectangle, Vertical, Zone};

use crate::theme;

pub fn view(_monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(theme::BAR_HEIGHT)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top) // eww :stacking "fg": above windows, below fullscreen
        .space(Zone::Reserve)
        .namespace("amane-bar")
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(theme::BAR_BG),
        )
}
