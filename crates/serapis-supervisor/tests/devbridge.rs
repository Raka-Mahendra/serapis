use std::time::Duration;

use serapis_supervisor::devbridge::{BridgeAction, DevBridge};

#[test]
fn a_dropped_connection_is_reconnected_at_most_three_times() {
    let mut bridge = DevBridge::new(6520, Duration::from_millis(0), 3);

    assert_eq!(
        bridge.on_disconnect(),
        BridgeAction::Reconnect { attempt: 1 }
    );
    assert_eq!(
        bridge.on_disconnect(),
        BridgeAction::Reconnect { attempt: 2 }
    );
    assert_eq!(
        bridge.on_disconnect(),
        BridgeAction::Reconnect { attempt: 3 }
    );
    assert_eq!(bridge.on_disconnect(), BridgeAction::GiveUp);
}

#[test]
fn a_successful_connection_resets_the_counter() {
    let mut bridge = DevBridge::new(6520, Duration::from_millis(0), 3);
    bridge.on_disconnect();
    bridge.on_disconnect();
    bridge.on_connect();

    assert_eq!(
        bridge.on_disconnect(),
        BridgeAction::Reconnect { attempt: 1 }
    );
}

#[test]
fn the_endpoint_is_the_guest_loopback_port() {
    assert_eq!(
        DevBridge::new(6520, Duration::from_millis(0), 3).endpoint(),
        "127.0.0.1:6520"
    );
}

#[test]
fn the_backoff_grows_with_the_attempts() {
    let mut bridge = DevBridge::new(6520, Duration::from_millis(100), 3);
    assert_eq!(bridge.backoff(), Duration::from_millis(100));

    bridge.on_disconnect();
    assert_eq!(bridge.backoff(), Duration::from_millis(100));

    bridge.on_disconnect();
    assert_eq!(bridge.backoff(), Duration::from_millis(200));
}
