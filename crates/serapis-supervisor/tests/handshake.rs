use std::time::Duration;

use serapis_agent_protocol::{Frame, Kind};
use serapis_supervisor::handshake::{HandshakeError, handshake};
use serapis_supervisor::link::{read_frame, write_frame};

/// Keeps the guest end open until the runtime is dropped.
///
/// A fake that returns right after writing closes its end of the duplex, which can discard the
/// reply before the client reads it. The real agent stays connected, so the fake does too.
async fn park() {
    std::future::pending::<()>().await;
}

#[tokio::test]
async fn a_correct_echo_passes() {
    let (mut host, mut agent) = tokio::io::duplex(1024);
    tokio::spawn(async move {
        let frame = read_frame(&mut agent).await.unwrap();
        write_frame(&mut agent, &Frame::new(Kind::Event, frame.payload))
            .await
            .unwrap();
        park().await;
    });

    handshake(&mut host, 0x1234_5678, Duration::from_secs(2), 3)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_wrong_echo_is_rejected_at_once() {
    let (mut host, mut agent) = tokio::io::duplex(1024);
    tokio::spawn(async move {
        let _ = read_frame(&mut agent).await.unwrap();
        write_frame(
            &mut agent,
            &Frame::new(Kind::Event, 0u64.to_le_bytes().to_vec()),
        )
        .await
        .unwrap();
        park().await;
    });

    let error = handshake(&mut host, 42, Duration::from_secs(2), 3)
        .await
        .unwrap_err();

    assert!(matches!(error, HandshakeError::Rejected), "{error}");
}

#[tokio::test(start_paused = true)]
async fn a_silent_agent_is_retried_and_then_gives_up() {
    let (mut host, _agent) = tokio::io::duplex(1024);

    let error = handshake(&mut host, 42, Duration::from_secs(2), 3)
        .await
        .unwrap_err();

    assert!(matches!(error, HandshakeError::Attempts(3)), "{error}");
}
