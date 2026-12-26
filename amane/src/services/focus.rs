//! The focused app's name for the bar, followed from Mango instead of polled:
//! `mmsg watch focusing-client` prints the focused window as JSON, first the
//! current one, then one line per change. Elsewhere it fails quietly and the
//! label stays "Desktop".

use amane::Service;

use crate::parse;

pub struct Focus {
    pub app: String,
}

impl Service for Focus {
    fn new() -> Self {
        // the watch below repeats the current window at once; this only fills the
        // first frame
        let client = amane::output("mmsg get focusing-client 2>/dev/null");
        Self {
            app: parse::app_name(parse::mango_appid(&client)),
        }
    }

    fn listen() {
        for line in amane::lines("mmsg watch focusing-client 2>/dev/null") {
            let app = parse::app_name(parse::mango_appid(&line));
            if Self::read().app != app {
                Self::write().app = app;
            }
        }
    }
}
