//! What the volume / mic OSD (`osd.rs`) shows, and for how long.
//!
//! Amane's `Audio` service is event-driven (the sound server announces every
//! change) but has no change hook for the shell, so this service compares its
//! state every osd::TICK_MS (a lock read, no command) and wakes the OSD windows
//! only when what they show changes. Any source counts: volume keys,
//! pavucontrol, the control center, a new default device.

use std::time::{Duration, Instant};

use amane::{Audio, Service};

use crate::theme::osd;

/// How long the OSD stays after the last change.
const SHOW: Duration = Duration::from_millis(osd::SHOW_MS);

/// The audio state the OSD follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// Default output, 0 to 100.
    pub volume: u8,
    pub muted: bool,
    pub mic_muted: bool,
}

/// Which OSD is up: the output's level, or the microphone's mute state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Volume,
    Mic,
}

pub struct Osd {
    /// The state at the last tick; `None` before the first one.
    last: Option<Sample>,
    /// What is shown and since when (the last change).
    shown: Option<(Kind, Instant)>,
}

impl Service for Osd {
    fn new() -> Self {
        Self {
            last: None,
            shown: None,
        }
    }

    fn interval() -> Duration {
        Duration::from_millis(osd::TICK_MS)
    }

    fn update(&mut self) -> bool {
        let audio = Audio::read();
        let sample = Sample {
            volume: audio.volume(),
            muted: audio.muted(),
            mic_muted: audio.microphone_muted(),
        };
        drop(audio);
        let now = Instant::now();
        let changed = self.observe(sample, now);
        self.expire(now) || changed
    }
}

impl Osd {
    /// What to show right now, with the current audio state; `None` = hidden.
    pub fn shown(&self) -> Option<(Kind, Sample)> {
        let (kind, _) = self.shown?;
        Some((kind, self.last?))
    }

    /// Takes the audio state at `now`; true when what the OSD shows changed.
    /// The first sample is only remembered (no OSD at startup). A volume or
    /// mute change shows the volume, a mic mute change the mic (the mic's
    /// volume isn't shown), and every change restarts the timer.
    fn observe(&mut self, sample: Sample, now: Instant) -> bool {
        let Some(last) = self.last.replace(sample) else {
            return false;
        };
        let kind = if (sample.volume, sample.muted) != (last.volume, last.muted) {
            Kind::Volume
        } else if sample.mic_muted != last.mic_muted {
            Kind::Mic
        } else {
            return false;
        };
        self.shown = Some((kind, now));
        true
    }

    /// Hides the OSD once SHOW has passed since the last change; true when it
    /// did.
    fn expire(&mut self, now: Instant) -> bool {
        match self.shown {
            Some((_, since)) if now.saturating_duration_since(since) >= SHOW => {
                self.shown = None;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Osd, SHOW, Sample, Service};
    use std::time::{Duration, Instant};

    const QUIET: Sample = Sample {
        volume: 40,
        muted: false,
        mic_muted: false,
    };

    fn at(volume: u8) -> Sample {
        Sample { volume, ..QUIET }
    }

    fn started(now: Instant) -> Osd {
        let mut osd = Osd::new();
        assert!(!osd.observe(QUIET, now));
        osd
    }

    #[test]
    fn startup_is_silent() {
        let now = Instant::now();
        let mut osd = started(now);
        assert_eq!(osd.shown(), None);
        assert!(!osd.observe(QUIET, now + Duration::from_millis(50)));
        assert!(!osd.expire(now + SHOW * 2));
        assert_eq!(osd.shown(), None);
    }

    #[test]
    fn volume_change_shows_then_expires() {
        let now = Instant::now();
        let mut osd = started(now);
        let louder = at(45);
        assert!(osd.observe(louder, now));
        assert_eq!(osd.shown(), Some((Kind::Volume, louder)));
        // the same state again keeps it, without a redraw
        let later = now + SHOW / 2;
        assert!(!osd.observe(louder, later));
        assert!(!osd.expire(later));
        assert_eq!(osd.shown(), Some((Kind::Volume, louder)));
        assert!(osd.expire(now + SHOW));
        assert_eq!(osd.shown(), None);
        assert!(!osd.expire(now + SHOW * 2));
    }

    #[test]
    fn mute_counts_as_volume() {
        let now = Instant::now();
        let mut osd = started(now);
        let muted = Sample {
            muted: true,
            ..QUIET
        };
        assert!(osd.observe(muted, now));
        assert_eq!(osd.shown(), Some((Kind::Volume, muted)));
    }

    #[test]
    fn change_restarts_timer() {
        let now = Instant::now();
        let mut osd = started(now);
        assert!(osd.observe(at(45), now));
        let second = now + SHOW / 2;
        assert!(osd.observe(at(50), second));
        assert!(!osd.expire(now + SHOW));
        assert!(osd.expire(second + SHOW));
    }

    #[test]
    fn mic_mute_shows_mic_and_volume_wins() {
        let now = Instant::now();
        let mut osd = started(now);
        let mic_off = Sample {
            mic_muted: true,
            ..QUIET
        };
        assert!(osd.observe(mic_off, now));
        assert_eq!(osd.shown(), Some((Kind::Mic, mic_off)));
        // a volume change in the same tick shows the volume
        let both = Sample {
            volume: 10,
            mic_muted: false,
            ..QUIET
        };
        assert!(osd.observe(both, now));
        assert_eq!(osd.shown(), Some((Kind::Volume, both)));
    }
}
