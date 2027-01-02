//! `Shutting down in 5  [Cancel]`: a pill where the volume OSD sits, while a restart,
//! shutdown or logout is waiting. Cancel, Escape (after a click into the pill) or
//! `amane ipc call close-menus` stop it.

use amane::{Center, Key, Keyboard, LayerWindow, Monitor, Row, Service, children};

use crate::services::leaving::{self, Leaving};
use crate::theme::{self, button, osd};
use crate::{osd as pill, ui};

const NAMESPACE: &str = "amane-leaving";

pub fn view(monitor: &Monitor) -> LayerWindow {
    let leaving = Leaving::read();
    let wait = leaving.wait.as_ref();
    let Some(wait) = wait.filter(|wait| wait.monitor == monitor.name) else {
        return pill::closed(NAMESPACE);
    };
    let text = format!("{} in ", wait.doing);
    let seconds = wait.seconds.to_string();
    drop(leaving);

    let cancel = ui::button(
        &monitor.name,
        "leaving-cancel",
        "Cancel",
        button::HEIGHT,
        button::HEIGHT / 2.0, // round, like the pill
        |_| leaving::cancel(),
    );
    let text_width = ui::text_width(&text, theme::TEXT_SIZE);
    let width = text_width
        + ui::text_width(&seconds, theme::TEXT_SIZE)
        + osd::GAP
        + ui::button_width("Cancel");
    let text = Row::new(children![
        ui::label(&text, theme::TEXT_SIZE),
        ui::bold(&seconds, theme::TEXT_SIZE)
    ]);
    let content = Row::new(children![text, cancel])
        .gap(osd::GAP)
        .align(Center);

    pill::window(NAMESPACE, content, width)
        // never a grab (see menus.rs)
        .keyboard(Keyboard::OnDemand)
        .on_key(|key| {
            if key == Key::Escape {
                leaving::cancel();
            }
        })
}
