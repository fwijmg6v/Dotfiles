//! The calendar popup's state: today, the month on screen, the selected day,
//! and the pending Taskwarrior tasks that have a due date (`scripts/tasks`).
//!
//! Nothing polls: opening the popup reads today's date and reloads the tasks
//! on a short-lived thread (Taskwarrior takes tens of milliseconds, too slow
//! for the drawing thread). Read-only: the popup never changes tasks.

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

pub struct Calendar {
    pub today: Date,
    /// First day of the month on screen.
    pub shown: Date,
    pub selected: Date,
    /// Sorted by due day and time (`parse::tasks`).
    pub tasks: Vec<Task>,
    /// False until the first load finishes.
    pub loaded: bool,
    /// Scroll not yet turned into a month step (touchpads send fractions).
    scroll: f32,
}

impl Service for Calendar {
    fn new() -> Self {
        let today = today();
        Self {
            today,
            shown: today.first_of_month(),
            selected: today,
            tasks: Vec::new(),
            loaded: false,
            scroll: 0.0,
        }
    }

    // changes only when the popup opens and through its input
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl Calendar {
    /// A loaded calendar for view tests, without running `date` or Taskwarrior.
    #[cfg(test)]
    pub fn for_test(today: Date, selected: Date, tasks: Vec<Task>) -> Self {
        Self {
            today,
            shown: selected.first_of_month(),
            selected,
            tasks,
            loaded: true,
            scroll: 0.0,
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
}

/// The popup opened: back to today's month with today selected, and reload the
/// tasks in the background (the previous list stays up until then).
pub fn open() {
    let today = today();
    {
        let mut calendar = Calendar::write();
        calendar.today = today;
        calendar.shown = today.first_of_month();
        calendar.selected = today;
        calendar.scroll = 0.0;
    }
    thread::spawn(|| {
        let tasks = parse::tasks(&amane::output(&format!(
            "'{}'",
            ui::scripts_dir().join("tasks").display()
        )));
        let mut calendar = Calendar::write();
        calendar.tasks = tasks;
        calendar.loaded = true;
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
    let mut calendar = Calendar::write();
    calendar.selected = calendar.today;
    calendar.shown = calendar.today.first_of_month();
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
    }
}
