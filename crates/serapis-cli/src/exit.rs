use serapis_core::error::AppError;

/// Stable exit codes; scripts depend on them (docs/reference/cli.md §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    Ok = 0,
    General = 1,
    Usage = 2,
    Prerequisite = 3,
    GuestBoot = 4,
    Incompatible = 5,
}

impl Exit {
    pub fn code(self) -> u8 {
        self as u8
    }
}

impl From<AppError> for Exit {
    fn from(error: AppError) -> Self {
        match error {
            AppError::Usage => Exit::Usage,
            AppError::Prerequisite => Exit::Prerequisite,
            AppError::GuestBoot => Exit::GuestBoot,
            AppError::Incompatible => Exit::Incompatible,
            AppError::General => Exit::General,
        }
    }
}
