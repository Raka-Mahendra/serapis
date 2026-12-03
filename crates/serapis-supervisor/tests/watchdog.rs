use std::time::Duration;

use serapis_supervisor::watchdog::{Heartbeat, WatchdogAction, WatchdogState};

#[tokio::test(start_paused = true)]
async fn three_missed_heartbeats_restart_the_guest_exactly_once() {
    let mut watchdog = WatchdogState::new(Duration::from_secs(1), 3);

    tokio::time::advance(Duration::from_secs(3)).await;
    assert_eq!(watchdog.poll(), WatchdogAction::None);

    tokio::time::advance(Duration::from_secs(2)).await;
    assert_eq!(watchdog.poll(), WatchdogAction::Restart);
    assert_eq!(watchdog.poll(), WatchdogAction::None);
}

#[tokio::test(start_paused = true)]
async fn a_heartbeat_resets_the_deadline() {
    let mut watchdog = WatchdogState::new(Duration::from_secs(1), 3);

    for _ in 0..10 {
        tokio::time::advance(Duration::from_millis(900)).await;
        watchdog.heartbeat(Heartbeat::now());
    }

    assert_eq!(watchdog.poll(), WatchdogAction::None);
}
