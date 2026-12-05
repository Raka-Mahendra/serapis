//! The supervisor loop: the watchdog timer and the doze transition.
//!
//! The caller owns the crosvm process and the console transport. This module decides what to do
//! on each tick: keep running, ask for a restart, or shut down. Doze pauses the guest so it
//! stops burning CPU; a wake resumes it. While the guest is paused for doze, its silence is not
//! a hang, so the watchdog is not polled.

use std::time::Duration;

use serapis_core::state::{Event, State, Supervisor};
use serapis_vmm_control::{ControlError, VmmControl};
use tokio::time::Instant;

use crate::watchdog::{Heartbeat, WatchdogAction, WatchdogState};

/// The timing the supervisor runs with. The defaults follow design §3.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverConfig {
    /// How often the guest is expected to send a heartbeat.
    pub heartbeat_interval: Duration,
    /// Consecutive misses that trigger a restart.
    pub misses_before_restart: u32,
    /// How long a dozing guest may stay idle before it is shut down.
    pub doze_timeout: Duration,
}

impl Default for DriverConfig {
    fn default() -> Self {
        Self {
            heartbeat_interval: Duration::from_secs(1),
            misses_before_restart: 3,
            doze_timeout: Duration::from_secs(7 * 60),
        }
    }
}

/// What the caller should do after a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Keep running.
    None,
    /// Restart crosvm, then feed `on_spawned` back in.
    Restart,
    /// Stop the VM; the supervisor leaves doze.
    Shutdown,
}

#[derive(Debug)]
pub struct Driver<C: VmmControl> {
    control: C,
    state: Supervisor,
    watchdog: WatchdogState,
    doze_timeout: Duration,
    idle_since: Option<Instant>,
}

impl<C: VmmControl> Driver<C> {
    pub fn new(control: C, config: DriverConfig) -> Self {
        Self {
            control,
            state: Supervisor::new(),
            watchdog: WatchdogState::new(config.heartbeat_interval, config.misses_before_restart),
            doze_timeout: config.doze_timeout,
            idle_since: None,
        }
    }

    pub fn state(&self) -> State {
        self.state.state()
    }

    /// Provisioning is one step in the state machine, so this also advances `Unprovisioned`.
    pub fn on_provisioned(&mut self) {
        self.state.apply(Event::ProvisionStart);
        self.state.apply(Event::Provisioned);
    }

    /// crosvm is running. This also arms the watchdog, so time spent before the spawn does not
    /// count as silence.
    pub fn on_spawned(&mut self) {
        self.state.apply(Event::Spawned);
        self.watchdog.heartbeat(Heartbeat::now());
    }

    /// The handshake finished and the boot event arrived.
    pub fn on_boot_completed(&mut self) {
        self.state.apply(Event::BootCompleted);
        // Boot time is not silence: the guest cannot heartbeat until the agent is up, so the
        // watchdog clock restarts when the boot event arrives. Without this, a boot longer than
        // `heartbeat_interval * misses_before_restart` restarts the guest on the first tick.
        self.watchdog.heartbeat(Heartbeat::now());
    }

    pub fn on_heartbeat(&mut self) {
        self.watchdog.heartbeat(Heartbeat::now());
    }

    /// The user stopped interacting. The guest is paused so it stops burning CPU.
    pub fn on_idle(&mut self) -> Result<(), ControlError> {
        if self.state.state() != State::Ready {
            return Ok(());
        }
        self.state.apply(Event::Idle);
        self.idle_since = Some(Instant::now());
        self.control.pause()
    }

    /// The user came back. Resume the guest and clear the doze timer.
    pub fn on_wake(&mut self) -> Result<(), ControlError> {
        if self.state.state() != State::Dozing {
            return Ok(());
        }
        self.state.apply(Event::Wake);
        self.idle_since = None;
        // The watchdog is not polled while dozing, so restart its clock here. Without this, the
        // first tick after a doze longer than the threshold sees stale silence and restarts a
        // healthy guest.
        self.watchdog.heartbeat(Heartbeat::now());
        self.control.resume()
    }

    /// One timer tick. Call this every 500 ms.
    pub fn tick(&mut self) -> Step {
        if self.state.state() == State::Dozing {
            if self
                .idle_since
                .is_some_and(|since| since.elapsed() >= self.doze_timeout)
            {
                self.state.apply(Event::ShutdownRequested);
                self.idle_since = None;
                return Step::Shutdown;
            }
            // A dozing guest is paused on purpose, so its silence is not a hang.
            return Step::None;
        }

        let active = matches!(self.state.state(), State::Booting | State::Ready);
        if active && self.watchdog.poll() == WatchdogAction::Restart {
            self.state.apply(Event::Restart);
            return Step::Restart;
        }

        Step::None
    }
}
