//! The boot loop (design §3.1): the handshake on `hvc3`, then `boot_completed` on `hvc4`.
//!
//! The two channels are separate virtio-console ports, so they are two streams. The loop stops
//! as soon as the boot event arrives; a stream that ends first is an error, not a quiet stop.

use std::time::Duration;

use serapis_agent_protocol::Kind;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::handshake::{HandshakeError, handshake};
use crate::link::{LinkError, read_frame};

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error(transparent)]
    Handshake(#[from] HandshakeError),
    #[error(transparent)]
    Link(#[from] LinkError),
}

/// The event the guest writes on `hvc4` when the Android framework has finished booting.
pub const BOOT_COMPLETED: &[u8] = b"boot_completed";

pub async fn boot<R, E>(
    rpc: &mut R,
    events: &mut E,
    token: u64,
    per_attempt: Duration,
    attempts: u32,
) -> Result<(), SessionError>
where
    R: AsyncRead + AsyncWrite + Unpin,
    E: AsyncRead + Unpin,
{
    handshake(rpc, token, per_attempt, attempts).await?;
    wait_for_boot(events).await
}

async fn wait_for_boot<E>(events: &mut E) -> Result<(), SessionError>
where
    E: AsyncRead + Unpin,
{
    loop {
        let frame = read_frame(events).await?;
        if frame.kind == Kind::Event && contains(&frame.payload, BOOT_COMPLETED) {
            return Ok(());
        }
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
