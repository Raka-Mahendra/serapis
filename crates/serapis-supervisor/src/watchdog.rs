//! The guest heartbeat watchdog.
//!
//! The supervisor polls it on a fixed cadence. When the guest goes quiet for longer than
//! `interval * misses_before_restart`, the watchdog asks for exactly one restart; a heartbeat
//! after that arms it again. The clock is `tokio::time::Instant`, not `std::time::Instant`, so
//! the tests can pause and advance it.

use std::time::Duration;

use tokio::time::Instant;

#[derive(Debug, Clone, Copy)]
pub struct Heartbeat {
    at: Instant,
}

impl Heartbeat {
    pub fn now() -> Self {
        Self { at: Instant::now() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogAction {
    None,
    Restart,
}

#[derive(Debug)]
pub struct WatchdogState {
    interval: Duration,
    misses_before_restart: u32,
    last: Instant,
    restarted: bool,
}

impl WatchdogState {
    pub fn new(interval: Duration, misses_before_restart: u32) -> Self {
        Self {
            interval,
            misses_before_restart,
            last: Instant::now(),
            restarted: false,
        }
    }

    pub fn heartbeat(&mut self, beat: Heartbeat) {
        self.last = beat.at;
        self.restarted = false;
    }

    pub fn poll(&mut self) -> WatchdogAction {
        if self.restarted {
            return WatchdogAction::None;
        }
        let silence = self.last.elapsed();
        if silence > self.interval * self.misses_before_restart {
            self.restarted = true;
            return WatchdogAction::Restart;
        }
        WatchdogAction::None
    }
}
