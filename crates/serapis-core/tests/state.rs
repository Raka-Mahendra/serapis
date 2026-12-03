use proptest::prelude::*;
use serapis_core::state::{Event, State, Supervisor};

fn booting() -> Supervisor {
    let mut supervisor = Supervisor::new();
    supervisor.apply(Event::ProvisionStart);
    supervisor.apply(Event::Provisioned);
    supervisor.apply(Event::Spawned);
    assert_eq!(supervisor.state(), State::Booting);
    supervisor
}

#[test]
fn ready_is_unreachable_without_boot_completed() {
    let mut supervisor = booting();
    supervisor.apply(Event::Idle);
    supervisor.apply(Event::Wake);

    assert_eq!(supervisor.state(), State::Booting);
}

#[test]
fn a_boot_timeout_restarts_exactly_once() {
    let mut supervisor = booting();

    supervisor.apply(Event::BootTimeout);
    assert_eq!(supervisor.state(), State::Restarting);
    assert_eq!(supervisor.restarts(), 1);

    supervisor.apply(Event::Spawned);
    supervisor.apply(Event::BootTimeout);
    assert_eq!(supervisor.state(), State::Failed);
    assert_eq!(supervisor.restarts(), 1);
}

#[test]
fn doze_returns_to_ready_without_restarting_the_vm() {
    let mut supervisor = booting();
    supervisor.apply(Event::BootCompleted);
    assert_eq!(supervisor.state(), State::Ready);

    supervisor.apply(Event::Idle);
    assert_eq!(supervisor.state(), State::Dozing);

    supervisor.apply(Event::Wake);
    assert_eq!(supervisor.state(), State::Ready);
    assert_eq!(supervisor.restarts(), 0);
}

#[test]
fn a_watchdog_restart_moves_ready_to_restarting_and_spawns_again() {
    let mut supervisor = booting();
    supervisor.apply(Event::BootCompleted);
    assert_eq!(supervisor.state(), State::Ready);

    supervisor.apply(Event::Restart);
    assert_eq!(supervisor.state(), State::Restarting);

    supervisor.apply(Event::Spawned);
    assert_eq!(supervisor.state(), State::Booting);
    assert_eq!(supervisor.restarts(), 0);
}

proptest! {
    #[test]
    fn ready_is_only_entered_from_booting_or_dozing(events in prop::collection::vec(0u8..10, 0..40)) {
        let mut supervisor = Supervisor::new();
        for code in events {
            let event = match code {
                0 => Event::ProvisionStart,
                1 => Event::Provisioned,
                2 => Event::Spawned,
                3 => Event::BootCompleted,
                4 => Event::Idle,
                5 => Event::Wake,
                6 => Event::ShutdownRequested,
                7 => Event::BootTimeout,
                8 => Event::AgentDied,
                _ => Event::Restart,
            };
            let previous = supervisor.state();
            supervisor.apply(event);

            if supervisor.state() == State::Ready && previous != State::Ready {
                prop_assert!(
                    (event == Event::BootCompleted && previous == State::Booting)
                        || (event == Event::Wake && previous == State::Dozing)
                );
            }
            if event == Event::BootCompleted && previous == State::Booting {
                prop_assert_eq!(supervisor.state(), State::Ready);
            }
            prop_assert!(supervisor.restarts() <= 1);
        }
    }
}
