//! Animated widths for the dock's workspace dots: the active one stretches to
//! dock::DOT_ACTIVE, the others shrink to dock::DOT, over dock::ANIMATION_MS.
//!
//! Animations may only be started outside views (from a handler or a service),
//! and the built-in `Workspaces` service has no change hook, so this service
//! checks it every 50 ms (a memory read, no command) and retargets the dots
//! whose active state changed. Frames only run while a dot is moving.
//!
//! It also keeps where the mouse is on each monitor's dock, for the wave.

use std::collections::HashMap;
use std::time::Duration;

use amane::{Animation, Service, Workspaces};

use crate::theme::dock;

pub struct DockAnimation {
    widths: HashMap<i64, Animation>,
    targets: HashMap<i64, f32>,
    /// Per monitor: how far across the dock the mouse is (or last was), 0 to 1.
    mouse: HashMap<String, f32>,
}

impl Service for DockAnimation {
    fn new() -> Self {
        let mut animation = Self {
            widths: HashMap::new(),
            targets: HashMap::new(),
            mouse: HashMap::new(),
        };
        animation.retarget(&current());
        animation
    }

    fn interval() -> Duration {
        Duration::from_millis(50)
    }

    fn update(&mut self) -> bool {
        self.retarget(&current())
    }
}

impl DockAnimation {
    /// The dot's current (animated) width; a dot not seen yet uses its target.
    pub fn width(&self, id: i64, active: bool) -> f32 {
        self.widths
            .get(&id)
            .map_or_else(|| target(active), Animation::value)
    }

    /// How far across `monitor`'s dock the mouse is or last was, 0 to 1.
    pub fn mouse(&self, monitor: &str) -> f32 {
        self.mouse.get(monitor).copied().unwrap_or(0.5)
    }

    /// Points each dot at its target width; true when any target changed.
    fn retarget(&mut self, dots: &[(i64, bool)]) -> bool {
        let mut changed = false;
        for &(id, active) in dots {
            let want = target(active);
            if self.targets.get(&id) != Some(&want) {
                changed = true;
                self.targets.insert(id, want);
                self.widths
                    .entry(id)
                    .or_insert_with(|| {
                        Animation::new(want).duration(Duration::from_millis(dock::ANIMATION_MS))
                    })
                    .to(want);
            }
        }
        // forget workspaces that are gone
        let before = self.targets.len();
        self.targets
            .retain(|id, _| dots.iter().any(|&(dot, _)| dot == *id));
        self.widths
            .retain(|id, _| dots.iter().any(|&(dot, _)| dot == *id));
        changed || self.targets.len() != before
    }
}

/// The mouse moved to `across` (0 to 1) on `monitor`'s dock.
pub fn mouse_moved(monitor: &str, across: f32) {
    let mut animation = DockAnimation::write();
    animation.mouse.insert(monitor.to_owned(), across);
}

fn target(active: bool) -> f32 {
    if active { dock::DOT_ACTIVE } else { dock::DOT }
}

/// (id, active) of every regular workspace (positive id; special and named ones are left out).
fn current() -> Vec<(i64, bool)> {
    Workspaces::read()
        .list()
        .iter()
        .filter(|w| w.id() > 0)
        .map(|w| (w.id(), w.active()))
        .collect()
}
