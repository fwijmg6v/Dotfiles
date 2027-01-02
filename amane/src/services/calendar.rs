//! The calendar popup's state: today, the month on screen, the selected day,
//! and the pending Taskwarrior tasks that have a due date (`scripts/tasks`).
//!
//! Nothing polls: each time the popup opens, a short-lived thread reads today's
//! date and reloads the tasks (Taskwarrior takes tens of milliseconds, too slow
//! for the drawing thread). The popup waits for them, at most HOLD, so it shows
//! up at its final height instead of growing. Only the very first `new()` asks `date` on the
//! drawing thread (about a millisecond, once), so the first frame already shows
//! the right month. Read-only: the popup never changes tasks.
//!
//! Known limit: `today` is only refreshed on opening, so a popup left open past
//! midnight highlights yesterday until it's reopened.

use std::thread;
use std::time::Duration;

use amane::Service;

use crate::date::Date;
use crate::parse::{self, Task};
use crate::ui;

/// Shown if `date` gives nothing usable (an obviously wrong day, not a crash).
const FALLBACK_TODAY: Date = Date {
    year: 1970,
    month: 1,
    day: 1,
};

/// Longest the popup waits for its tasks; after that it opens without them.
const HOLD: Duration = Duration::from_millis(250);

pub struct Calendar {
    pub today: Date,
    /// First day of the month on screen.
    pub shown: Date,
    pub selected: Date,
    /// Sorted by due day and time (`parse::tasks`).
    pub tasks: Vec<Task>,
    /// Why there are no tasks to show (no Taskwarrior, export failed).
    pub problem: Option<String>,
    /// False until the first load finishes.
    pub loaded: bool,
    /// The opened popup can show: its tasks are in, or HOLD is over.
    pub ready: bool,
    /// Counts openings; a load only lands if no newer one started meanwhile.
    load: u64,
    /// Scroll not yet turned into a month step (touchpads send fractions).
    scroll: f32,
}

impl Service for Calendar {
    fn new() -> Self {
        Self::starting_at(today())
    }

    // changes only when the popup opens and through its input
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl Calendar {
    fn starting_at(today: Date) -> Self {
        Self {
            today,
            shown: today.first_of_month(),
            selected: today,
            tasks: Vec::new(),
            problem: None,
            loaded: false,
            ready: false,
            load: 0,
            scroll: 0.0,
        }
    }

    /// A loaded calendar for view tests, without running `date` or Taskwarrior.
    #[cfg(test)]
    pub fn for_test(today: Date, selected: Date, tasks: Vec<Task>) -> Self {
        Self {
            shown: selected.first_of_month(),
            selected,
            tasks,
            loaded: true,
            ..Self::starting_at(today)
        }
    }

    /// Tasks due on `day`, earliest first.
    pub fn due_on(&self, day: Date) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(move |task| task.due == day)
    }

    /// Tasks due before today, oldest first.
    pub fn overdue(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|task| task.due < self.today)
    }

    /// Today is selected and its month on screen.
    pub fn at_today(&self) -> bool {
        self.selected == self.today && self.shown.same_month(self.today)
    }

    /// Back to today's month, today selected.
    fn reset_to_today(&mut self) {
        self.selected = self.today;
        self.shown = self.today.first_of_month();
    }
}

/// The popup is about to open: back to today, and on a thread read the date (it
/// may be a new day) and reload the tasks. Until then, or for HOLD, it isn't
/// `ready`; past HOLD it shows the previous list.
pub fn open() {
    let load = {
        let mut calendar = Calendar::write();
        calendar.reset_to_today();
        calendar.scroll = 0.0;
        calendar.load += 1;
        calendar.ready = false;
        calendar.load
    };
    thread::spawn(move || {
        thread::sleep(HOLD);
        let waiting = {
            let calendar = Calendar::read();
            calendar.load == load && !calendar.ready
        };
        if waiting {
            let mut calendar = Calendar::write();
            calendar.ready |= calendar.load == load; // unless reopened just now
        }
    });
    thread::spawn(move || {
        let today = today();
        let tasks = parse::tasks(&amane::output(&format!(
            "'{}'",
            ui::scripts_dir().join("tasks").display()
        )));
        let mut calendar = Calendar::write();
        if calendar.load != load {
            return; // reopened meanwhile; that load wins
        }
        if calendar.today != today {
            calendar.today = today;
            calendar.reset_to_today();
        }
        match tasks {
            Ok(tasks) => {
                calendar.tasks = tasks;
                calendar.problem = None;
            }
            Err(problem) => {
                calendar.tasks.clear();
                calendar.problem = Some(problem);
            }
        }
        calendar.loaded = true;
        calendar.ready = true;
    });
}

/// Shows the month `count` months before or after the current one.
pub fn step_month(count: i32) {
    let mut calendar = Calendar::write();
    calendar.shown = calendar.shown.add_months(count);
}

/// Selects `day` (and shows its month, for days from the neighbouring months).
pub fn select(day: Date) {
    let mut calendar = Calendar::write();
    calendar.selected = day;
    calendar.shown = day.first_of_month();
}

/// Back to today's month, today selected.
pub fn show_today() {
    Calendar::write().reset_to_today();
}

/// Mouse wheel / touchpad over the grid: down = next month, one per line.
/// (Every call redraws the popup, even one that only adds to the leftover
/// fraction: Amane keeps quiet writes to itself. One small window, so cheap.)
pub fn scrolled(lines: f32) {
    let mut calendar = Calendar::write();
    let (steps, rest) = month_steps(calendar.scroll + lines);
    calendar.scroll = rest;
    if steps != 0 {
        calendar.shown = calendar.shown.add_months(steps);
    }
}

/// Whole months in `lines` of scroll, and what's left over.
fn month_steps(lines: f32) -> (i32, f32) {
    let whole = lines.trunc();
    (whole as i32, lines - whole)
}

fn today() -> Date {
    Date::parse(&amane::output("date +%F")).unwrap_or(FALLBACK_TODAY)
}

#[cfg(test)]
mod tests {
    use super::month_steps;

    #[test]
    fn scroll_turns_into_whole_months() {
        assert_eq!(month_steps(0.4), (0, 0.4));
        assert_eq!(month_steps(1.0), (1, 0.0));
        let (steps, rest) = month_steps(-2.5);
        assert_eq!(steps, -2);
        assert!((rest + 0.5).abs() < 1e-6);
        // small touchpad steps add up across calls
        let (steps, rest) = month_steps(0.6);
        assert_eq!((steps, month_steps(rest + 0.6).0), (0, 1));
    }
}
