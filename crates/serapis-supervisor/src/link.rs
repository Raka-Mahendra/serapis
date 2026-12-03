//! Reading and writing one frame at a time over an async byte stream.
//!
//! The byte form is the `serapis-agent-protocol` frame; this module only adds the async I/O
//! and turns a short read into an error instead of a partial frame.

use serapis_agent_protocol::{DecodeError, Frame, MAX_FRAME_BYTES, decode, encode};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("the stream failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid frame: {0}")]
    Decode(#[from] DecodeError),
    #[error("the stream closed")]
    Closed,
    #[error("payload too large, or it failed to encode")]
    Encode,
}

pub async fn read_frame<S>(link: &mut S) -> Result<Frame, LinkError>
where
    S: AsyncRead + Unpin,
{
    let mut header = [0u8; 4];
    link.read_exact(&mut header).await?;
    let declared = u32::from_le_bytes(header) as usize;
    if declared == 0 {
        return Err(LinkError::Decode(DecodeError::Empty));
    }
    if declared > MAX_FRAME_BYTES {
        return Err(LinkError::Decode(DecodeError::Oversized {
            declared: declared as u32,
        }));
    }

    let mut buffer = vec![0u8; 4 + declared];
    buffer[..4].copy_from_slice(&header);
    link.read_exact(&mut buffer[4..]).await?;
    let (frame, _) = decode(&buffer)?;
    Ok(frame)
}

pub async fn write_frame<S>(link: &mut S, frame: &Frame) -> Result<(), LinkError>
where
    S: AsyncWrite + Unpin,
{
    let bytes = encode(frame).map_err(|_| LinkError::Encode)?;
    link.write_all(&bytes).await?;
    link.flush().await?;
    Ok(())
}
