use std::time::Duration;

use serapis_agent_protocol::{Frame, Kind};
use serapis_supervisor::link::{LinkError, read_frame, write_frame};
use serapis_supervisor::session::{SessionError, boot};

/// Keeps the fake agent open until the runtime is dropped, so the session can always read the
/// reply and the boot event.
async fn park() {
    std::future::pending::<()>().await;
}

#[tokio::test]
async fn the_handshake_then_the_boot_event_finish_the_session() {
    let (mut rpc_host, mut rpc_agent) = tokio::io::duplex(1024);
    let (mut events_host, mut events_agent) = tokio::io::duplex(1024);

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

    boot(
        &mut rpc_host,
        &mut events_host,
        7,
        Duration::from_secs(2),
        3,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn an_event_stream_that_ends_before_boot_fails() {
    let (mut rpc_host, mut rpc_agent) = tokio::io::duplex(1024);
    let (mut events_host, events_agent) = tokio::io::duplex(1024);
    drop(events_agent);

    tokio::spawn(async move {
        let frame = read_frame(&mut rpc_agent).await.unwrap();
        write_frame(&mut rpc_agent, &Frame::new(Kind::Event, frame.payload))
            .await
            .unwrap();
        park().await;
    });

    let error = boot(
        &mut rpc_host,
        &mut events_host,
        7,
        Duration::from_secs(2),
        3,
    )
    .await
    .unwrap_err();

    assert!(
        matches!(error, SessionError::Link(LinkError::Io(_))),
        "{error}"
    );
}
