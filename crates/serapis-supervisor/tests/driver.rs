use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use serapis_core::state::State;
use serapis_supervisor::driver::{Driver, DriverConfig, Step};
use serapis_vmm_control::{ControlError, VmmControl};

#[derive(Debug, Clone, Default)]
struct FakeControl {
    calls: Rc<RefCell<Vec<&'static str>>>,
}

impl VmmControl for FakeControl {
    fn pause(&self) -> Result<(), ControlError> {
        self.calls.borrow_mut().push("pause");
        Ok(())
    }

    fn resume(&self) -> Result<(), ControlError> {
        self.calls.borrow_mut().push("resume");
        Ok(())
    }

    fn inflate(&self, _bytes: u64) -> Result<(), ControlError> {
        Ok(())
    }
}

fn ready_driver() -> (Driver<FakeControl>, Rc<RefCell<Vec<&'static str>>>) {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let control = FakeControl {
        calls: Rc::clone(&calls),
    };
    let mut driver = Driver::new(control, DriverConfig::default());
    driver.on_provisioned();
    driver.on_spawned();
    driver.on_boot_completed();
    assert_eq!(driver.state(), State::Ready);
    (driver, calls)
}

/// A driver whose guest has spawned but has not finished booting.
fn spawned_driver() -> (Driver<FakeControl>, Rc<RefCell<Vec<&'static str>>>) {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let control = FakeControl {
        calls: Rc::clone(&calls),
    };
    let mut driver = Driver::new(control, DriverConfig::default());
    driver.on_provisioned();
    driver.on_spawned();
    assert_eq!(driver.state(), State::Booting);
    (driver, calls)
}

#[tokio::test(start_paused = true)]
async fn boot_time_does_not_count_as_silence() {
    let (mut driver, _) = spawned_driver();

    // A real boot takes minutes. The guest cannot heartbeat until the agent is up, so the
    // watchdog must restart its clock when boot completes instead of treating the boot as a hang.
    tokio::time::advance(Duration::from_secs(300)).await;
    driver.on_boot_completed();
    assert_eq!(driver.state(), State::Ready);

    assert_eq!(driver.tick(), Step::None);
}

#[tokio::test(start_paused = true)]
async fn the_watchdog_still_restarts_after_a_long_boot() {
    let (mut driver, _) = spawned_driver();

    tokio::time::advance(Duration::from_secs(300)).await;
    driver.on_boot_completed();
    tokio::time::advance(Duration::from_secs(5)).await;

    assert_eq!(driver.tick(), Step::Restart);
}

#[tokio::test(start_paused = true)]
async fn a_silent_guest_is_restarted_once() {
    let (mut driver, _) = ready_driver();

    tokio::time::advance(Duration::from_secs(5)).await;

    assert_eq!(driver.tick(), Step::Restart);
    assert_eq!(driver.state(), State::Restarting);
    assert_eq!(driver.tick(), Step::None);
}

#[tokio::test(start_paused = true)]
async fn a_heartbeat_keeps_the_guest_running() {
    let (mut driver, _) = ready_driver();

    for _ in 0..10 {
        tokio::time::advance(Duration::from_millis(900)).await;
        driver.on_heartbeat();
        assert_eq!(driver.tick(), Step::None);
    }
}

#[tokio::test(start_paused = true)]
async fn doze_pauses_the_guest_and_wake_resumes_it() {
    let (mut driver, calls) = ready_driver();

    driver.on_idle().unwrap();
    assert_eq!(driver.state(), State::Dozing);

    driver.on_wake().unwrap();
    assert_eq!(driver.state(), State::Ready);

    assert_eq!(&*calls.borrow(), &["pause", "resume"]);
}

#[tokio::test(start_paused = true)]
async fn a_paused_guest_is_not_treated_as_hung() {
    let (mut driver, _) = ready_driver();

    driver.on_idle().unwrap();
    tokio::time::advance(Duration::from_secs(10)).await;

    assert_eq!(driver.tick(), Step::None);
    assert_eq!(driver.state(), State::Dozing);
}

#[tokio::test(start_paused = true)]
async fn a_wake_after_a_long_doze_does_not_restart_the_guest() {
    let (mut driver, _) = ready_driver();

    driver.on_idle().unwrap();
    tokio::time::advance(Duration::from_secs(120)).await;
    driver.on_wake().unwrap();
    assert_eq!(driver.state(), State::Ready);

    // The watchdog clock restarted on wake, so the stale doze silence is not a hang.
    assert_eq!(driver.tick(), Step::None);
}

#[tokio::test(start_paused = true)]
async fn seven_minutes_of_doze_shuts_the_vm_down() {
    let (mut driver, _) = ready_driver();

    driver.on_idle().unwrap();
    tokio::time::advance(Duration::from_secs(7 * 60)).await;

    assert_eq!(driver.tick(), Step::Shutdown);
    assert_eq!(driver.state(), State::ShuttingDown);
}
