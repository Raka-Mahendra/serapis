//! Proxies one RPC call from a local client to the Guest Agent over `hvc3`.
//!
//! The supervisor is a transparent hop: it reads one `Kind::RpcRequest` frame from the client,
//! forwards it unchanged on the guest channel, reads one `Kind::RpcResponse` frame back, and
//! writes it to the client. It does not parse `params` or `result`, so a new method does not
//! change this module.
//!
//! The local client is the CLI or the Shell; the guest channel is the two-way `hvc3` stream the
//! supervisor already owns after the handshake.

use serapis_agent_protocol::Kind;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::link::{LinkError, read_frame, write_frame};

#[derive(Debug, thiserror::Error)]
pub enum ControlError {
    #[error(transparent)]
    Link(#[from] LinkError),
    #[error("the client sent a {0:?} frame, expected an RPC request")]
    NotRequest(Kind),
    #[error("the guest sent a {0:?} frame, expected an RPC response")]
    NotResponse(Kind),
}

/// Read one request from `client`, forward it on `guest`, and write the response back.
pub async fn forward<G, C>(guest: &mut G, client: &mut C) -> Result<(), ControlError>
where
    G: AsyncRead + AsyncWrite + Unpin,
    C: AsyncRead + AsyncWrite + Unpin,
{
    let request = read_frame(client).await?;
    if request.kind != Kind::RpcRequest {
        return Err(ControlError::NotRequest(request.kind));
    }
    write_frame(guest, &request).await?;

    let response = read_frame(guest).await?;
    if response.kind != Kind::RpcResponse {
        return Err(ControlError::NotResponse(response.kind));
    }
    write_frame(client, &response).await?;

    Ok(())
}
