//! The agent handshake (design §3.1): the host sends a per-session token on `hvc3` and the
//! guest echoes it. A silent agent is waited for up to `attempts` read deadlines; a wrong echo
//! is rejected at once (control-api.md §1).
//!
//! The wire form is small and provisional: one `Kind::Event` frame whose payload is the 8-byte
//! little-endian token, echoed back unchanged.
//!
//! The token is written exactly once. Resending it on the same tty would queue a second frame
//! that the agent reads as a separate handshake, so a timeout retries only the read.

use std::time::Duration;

use serapis_agent_protocol::{Frame, Kind};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::link::{LinkError, read_frame, write_frame};

#[derive(Debug, thiserror::Error)]
pub enum HandshakeError {
    #[error(transparent)]
    Link(#[from] LinkError),
    #[error("the guest did not echo the token")]
    Rejected,
    #[error("no handshake reply after {0} attempts")]
    Attempts(u32),
}

pub async fn handshake<S>(
    link: &mut S,
    token: u64,
    per_attempt: Duration,
    attempts: u32,
) -> Result<(), HandshakeError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    if attempts == 0 {
        return Err(HandshakeError::Attempts(0));
    }

    let payload = token.to_le_bytes();
    write_frame(link, &Frame::new(Kind::Event, payload.to_vec())).await?;

    for _ in 0..attempts {
        match tokio::time::timeout(per_attempt, read_frame(link)).await {
            Ok(Ok(reply)) => {
                if reply.kind == Kind::Event && reply.payload == payload {
                    return Ok(());
                }
                return Err(HandshakeError::Rejected);
            }
            Ok(Err(error)) => return Err(error.into()),
            // The guest did not answer in time; wait again without resending.
            Err(_elapsed) => continue,
        }
    }

    Err(HandshakeError::Attempts(attempts))
}
