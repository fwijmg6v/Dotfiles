//! Mouse wheel and touchpad steps. Touchpads send fractions of a line, so what isn't a
//! whole step yet is kept, per place that scrolls, for the next event.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Where the last steps went. The next ones start from there while they come quickly:
/// what the shell reads can lag behind, and two quick steps would count as one.
pub struct Aim(Mutex<Option<(Instant, i64)>>);

impl Aim {
    /// How long a step is ahead of what the shell reads.
    const LAG: Duration = Duration::from_millis(300);

    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// The last aim if it's recent, else `current`.
    pub fn start(&self, current: i64) -> i64 {
        match *self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            Some((since, aim)) if since.elapsed() < Self::LAG => aim,
            _ => current,
        }
    }

    pub fn set(&self, aim: i64) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((Instant::now(), aim));
    }
}

/// Scroll not yet turned into a step, by the name of the place.
static LEFT_OVER: LazyLock<Mutex<HashMap<&'static str, f32>>> = LazyLock::new(Mutex::default);

/// Whole steps after scrolling `lines` more over `place`: positive is down.
pub fn steps(place: &'static str, lines: f32) -> i32 {
    let mut left_over = LEFT_OVER.lock().unwrap_or_else(PoisonError::into_inner);
    let rest = left_over.entry(place).or_default();
    let (steps, new_rest) = split(*rest + lines);
    *rest = new_rest;
    steps
}

/// Whole steps in `lines`, and what's left.
fn split(lines: f32) -> (i32, f32) {
    let whole = lines.trunc();
    (whole as i32, lines - whole)
}

#[cfg(test)]
mod tests {
    use super::{Aim, split, steps};

    #[test]
    fn whole_steps_and_the_rest() {
        assert_eq!(split(0.4), (0, 0.4));
        assert_eq!(split(1.0), (1, 0.0));
        let (whole, rest) = split(-2.5);
        assert_eq!(whole, -2);
        assert!((rest + 0.5).abs() < 1e-6);
    }

    #[test]
    fn quick_steps_go_on_from_the_last() {
        let aim = Aim::new();
        assert_eq!(aim.start(40), 40);
        aim.set(45);
        assert_eq!(aim.start(40), 45);
    }

    #[test]
    fn small_steps_add_up_per_place() {
        assert_eq!(steps("test-a", 0.6), 0);
        assert_eq!(steps("test-b", 0.6), 0);
        assert_eq!(steps("test-a", 0.6), 1);
    }
}
