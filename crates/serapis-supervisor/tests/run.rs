use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use serapis_agent_protocol::{Frame, Kind};
use serapis_supervisor::link::{read_frame, write_frame};
use serapis_supervisor::run::{Outcome, RunConfig, RunError, run};
use serapis_vmm_control::{ControlError, VmmControl};
use tokio::io::AsyncWriteExt;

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

/// Keeps the fake agent connected after the handshake and the boot event.
async fn park() {
    std::future::pending::<()>().await;
}

#[tokio::test(start_paused = true)]
async fn a_silent_guest_after_boot_asks_for_a_restart() {
    let (mut rpc_host, mut rpc_agent) = tokio::io::duplex(1024);
    let (events_host, mut events_agent) = tokio::io::duplex(1024);

    tokio::spawn(async move {
        let frame = read_frame(&mut rpc_agent).await.unwrap();
        write_frame(&mut rpc_agent, &Frame::new(Kind::Event, frame.payload))
            .await
            .unwrap();
        write_frame(
            &mut events_agent,
            &Frame::new(Kind::Event, b"sys.boot_completed=1".to_vec()),
        )
        .await
        .unwrap();
        park().await;
    });

    let outcome = run(
        &mut rpc_host,
        events_host,
        FakeControl::default(),
        RunConfig::new(7),
    )
    .await
    .unwrap();

    assert_eq!(outcome, Outcome::Restart);
}

#[tokio::test(start_paused = true)]
async fn a_boot_that_never_finishes_is_a_timeout() {
    let (mut rpc_host, _rpc_agent) = tokio::io::duplex(1024);
    let (events_host, _events_agent) = tokio::io::duplex(1024);

    let mut config = RunConfig::new(7);
    config.boot_timeout = Duration::from_millis(100);

    let error = run(&mut rpc_host, events_host, FakeControl::default(), config)
        .await
        .unwrap_err();

    assert!(matches!(error, RunError::BootTimeout), "{error}");
}

#[tokio::test]
async fn an_invalid_frame_after_boot_is_an_error() {
    let (mut rpc_host, mut rpc_agent) = tokio::io::duplex(1024);
    let (events_host, mut events_agent) = tokio::io::duplex(1024);

    tokio::spawn(async move {
        let frame = read_frame(&mut rpc_agent).await.unwrap();
        write_frame(&mut rpc_agent, &Frame::new(Kind::Event, frame.payload))
            .await
            .unwrap();
        write_frame(
            &mut events_agent,
            &Frame::new(Kind::Event, b"sys.boot_completed=1".to_vec()),
        )
        .await
        .unwrap();
        // An oversized declared length is rejected from the header alone.
        events_agent
            .write_all(&[0xFF, 0xFF, 0xFF, 0xFF])
            .await
            .unwrap();
        park().await;
    });

    let error = run(
        &mut rpc_host,
        events_host,
        FakeControl::default(),
        RunConfig::new(7),
    )
    .await
    .unwrap_err();

    assert!(matches!(error, RunError::Link(_)), "{error}");
}
