//! The bar clock (eww `defpoll clock`): `Tue 3 Dec  07:52`, refreshed every 5 s.

use std::time::Duration;

use amane::Service;

const FORMAT: &str = "date '+%a %-d %b  %H:%M'";

pub struct Clock {
    pub text: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            text: now(),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        let text = now();
        let changed = text != self.text;
        self.text = text;
        changed
    }
}

fn now() -> String {
    amane::output(FORMAT).trim().to_owned()
}
