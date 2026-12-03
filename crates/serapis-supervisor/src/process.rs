use std::path::Path;
use std::process::{Command, ExitStatus};

use serapis_hypervisor::LaunchSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitReason {
    /// The guest asked to stop, or the supervisor did.
    Clean,
    /// crosvm exited without being asked. The exit code is kept for the diagnostic bundle.
    Crashed(Option<i32>),
    /// Killed by a signal (Unix).
    Signalled,
}

#[derive(Debug, thiserror::Error)]
pub enum SpawnError {
    #[error("failed to run crosvm: {0}")]
    Io(#[from] std::io::Error),
}

/// Runs the process to completion. The real supervisor uses the async version; this
/// function is the core that the tests and diagnostic tools use.
pub fn spawn_and_wait(mut command: Command) -> Result<ExitReason, SpawnError> {
    let status = command.status()?;
    Ok(classify(status))
}

pub fn classify(status: ExitStatus) -> ExitReason {
    if status.success() {
        return ExitReason::Clean;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if status.signal().is_some() {
            return ExitReason::Signalled;
        }
    }
    ExitReason::Crashed(status.code())
}

/// The crosvm command for a launch spec, built but not run.
pub fn command(spec: &LaunchSpec, crosvm: &Path) -> Command {
    let mut command = Command::new(crosvm);
    command.args(spec.argv());
    command
}
