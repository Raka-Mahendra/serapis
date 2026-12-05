//! Clipboard sync between the host and the guest.
//!
//! Sync is **off by default**; the user turns it on in settings, the same choice `scrcpy`
//! offers with `--no-clipboard-autosync`. Each change sends exactly one `set_clipboard_sync`
//! request, and setting the value it already has sends nothing.

use serapis_agent_protocol::rpc::{Method, Request};

const TOGGLE_TIMEOUT_MS: u64 = 5_000;

/// Whether the guest clipboard is synced with the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClipboardSync {
    enabled: bool,
}

impl ClipboardSync {
    pub fn enabled(self) -> bool {
        self.enabled
    }

    /// Request the new state. Returns the one RPC to send, or `None` when nothing changes.
    pub fn set(&mut self, enabled: bool) -> Option<Request> {
        if enabled == self.enabled {
            return None;
        }
        self.enabled = enabled;
        Some(Request {
            // Non-zero: `0` is the agent's parse-failure sentinel, so a real request must not use
            // it (ADR-0004 requires a correlation id).
            id: 4,
            method: Method::SetClipboardSync,
            params: format!("{{\"enabled\":{enabled}}}"),
            deadline_ms: TOGGLE_TIMEOUT_MS,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_is_off_by_default() {
        assert!(!ClipboardSync::default().enabled());
    }

    #[test]
    fn a_toggle_sends_one_request_and_a_repeat_sends_none() {
        let mut sync = ClipboardSync::default();

        let request = sync.set(true).expect("the first toggle sends a request");
        assert_eq!(request.method, Method::SetClipboardSync);
        assert!(request.params.contains("true"));
        assert!(sync.enabled());

        assert!(sync.set(true).is_none(), "no request without a change");
        assert!(sync.set(false).is_some(), "turning it off sends a request");
        assert!(!sync.enabled());
    }
}
