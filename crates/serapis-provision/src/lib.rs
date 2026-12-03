//! Image provisioning: channel selection and verified downloads.
//!
//! The contract is in `docs/reference/images.md`. A file that fails verification is deleted,
//! never kept under a `.bad` name, because a failed file is used sooner or later.

pub mod channel;

use std::io::{self, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

#[derive(Debug, thiserror::Error)]
pub enum ProvisionError {
    #[error("size mismatch: expected {expected}, got {actual}")]
    Size { expected: u64, actual: u64 },
    #[error("SHA-256 mismatch for {path}")]
    Digest { path: String },
    #[error("failed to read {path}: {source}")]
    Io { path: String, source: io::Error },
}

/// Copies `reader` into `target` while hashing SHA-256 and counting bytes.
///
/// A file that fails verification is deleted; nothing is kept under another name.
pub fn verify_to(
    mut reader: impl Read,
    target: &Path,
    expected_size: u64,
    expected_sha256: &str,
) -> Result<(), ProvisionError> {
    let mut hasher = Sha256::new();
    let mut written = 0u64;
    let mut file = std::fs::File::create(target).map_err(|source| ProvisionError::Io {
        path: target.display().to_string(),
        source,
    })?;

    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|source| ProvisionError::Io {
                path: target.display().to_string(),
                source,
            })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        file.write_all(&buffer[..read])
            .map_err(|source| ProvisionError::Io {
                path: target.display().to_string(),
                source,
            })?;
        written += read as u64;
    }
    drop(file);

    if written != expected_size {
        let _ = std::fs::remove_file(target);
        return Err(ProvisionError::Size {
            expected: expected_size,
            actual: written,
        });
    }
    let digest = format!("{:x}", hasher.finalize());
    if !digest.eq_ignore_ascii_case(expected_sha256) {
        let _ = std::fs::remove_file(target);
        return Err(ProvisionError::Digest {
            path: target.display().to_string(),
        });
    }
    Ok(())
}
