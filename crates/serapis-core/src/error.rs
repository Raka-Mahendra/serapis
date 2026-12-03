//! The error taxonomy shared by the supervisor, the shell, and the CLI.
//!
//! Each variant maps to one CLI exit code in `docs/reference/cli.md` §5. A variant is added
//! when a caller needs to tell it apart, not before.

/// A failure that the user can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AppError {
    /// Bad usage: invalid arguments or an impossible combination.
    #[error("bad usage")]
    Usage,
    /// A prerequisite is not met: virtualization is off, or the image is missing.
    #[error("prerequisite not met")]
    Prerequisite,
    /// The guest failed to boot.
    #[error("the guest failed to boot")]
    GuestBoot,
    /// The operation is refused because the mode is incompatible.
    #[error("the mode is incompatible")]
    Incompatible,
    /// Anything that does not fit the codes above.
    #[error("general error")]
    General,
}
