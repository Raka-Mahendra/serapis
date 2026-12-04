//! The `adb` developer bridge.
//!
//! ADR-0003 says `adb` reaches the guest over the guest network loopback. This module only
//! decides *when* to reconnect; the command itself is behind [`AdbRunner`], so the state
//! machine is tested without `adb` installed.

use std::time::Duration;

/// What the supervisor should do after a connection drops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeAction {
    Reconnect { attempt: u8 },
    GiveUp,
}

/// Runs `adb`. The supervisor supplies a process runner; tests supply a fake.
pub trait AdbRunner {
    fn connect(&self, endpoint: &str) -> Result<(), String>;
}

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("adb connect {endpoint} failed: {detail}")]
    Adb { endpoint: String, detail: String },
}

/// Connection management for one `adb` endpoint.
#[derive(Debug)]
pub struct DevBridge {
    port: u16,
    backoff: Duration,
    max_attempts: u8,
    attempts: u8,
}

impl DevBridge {
    pub fn new(port: u16, backoff: Duration, max_attempts: u8) -> Self {
        Self {
            port,
            backoff,
            max_attempts,
            attempts: 0,
        }
    }

    pub fn endpoint(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn backoff(&self) -> Duration {
        self.backoff * u32::from(self.attempts.max(1))
    }

    pub fn on_connect(&mut self) {
        self.attempts = 0;
    }

    pub fn on_disconnect(&mut self) -> BridgeAction {
        if self.attempts >= self.max_attempts {
            return BridgeAction::GiveUp;
        }
        self.attempts += 1;
        BridgeAction::Reconnect {
            attempt: self.attempts,
        }
    }

    /// Run one `adb connect`. The caller decides when from [`BridgeAction`].
    pub fn connect<R: AdbRunner>(&self, runner: &R) -> Result<(), BridgeError> {
        runner
            .connect(&self.endpoint())
            .map_err(|detail| BridgeError::Adb {
                endpoint: self.endpoint(),
                detail,
            })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    struct FakeAdb {
        calls: Rc<RefCell<Vec<String>>>,
    }

    impl AdbRunner for FakeAdb {
        fn connect(&self, endpoint: &str) -> Result<(), String> {
            self.calls.borrow_mut().push(endpoint.to_owned());
            Ok(())
        }
    }

    #[test]
    fn connect_runs_adb_with_the_endpoint() {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let bridge = DevBridge::new(6520, Duration::from_millis(0), 3);

        bridge
            .connect(&FakeAdb {
                calls: Rc::clone(&calls),
            })
            .unwrap();

        assert_eq!(&*calls.borrow(), &["127.0.0.1:6520".to_owned()]);
    }

    #[test]
    fn a_failed_connect_is_reported_with_the_endpoint() {
        struct Fail;
        impl AdbRunner for Fail {
            fn connect(&self, _endpoint: &str) -> Result<(), String> {
                Err("adb not found".to_owned())
            }
        }

        let bridge = DevBridge::new(6520, Duration::from_millis(0), 3);
        let error = bridge.connect(&Fail).unwrap_err();
        assert!(error.to_string().contains("127.0.0.1:6520"), "{error}");
    }
}
