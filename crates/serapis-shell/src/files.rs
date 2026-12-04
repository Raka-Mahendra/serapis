//! The picked-file path check, run before any RPC or shared-directory entry is built.

use std::path::{Component, Path};

/// Why a picked path is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathRejected {
    Empty,
    /// A `..` component, which would let a file leave the shared folder.
    Traversal,
}

/// Accept only a path that stays inside itself. A traversal component is rejected rather than
/// normalised, so a `..` never reaches the guest.
pub fn validate_picked_path(path: &Path) -> Result<(), PathRejected> {
    if path.as_os_str().is_empty() {
        return Err(PathRejected::Empty);
    }
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(PathRejected::Traversal);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_traversal_path_is_rejected_before_it_reaches_the_guest() {
        assert_eq!(
            validate_picked_path(Path::new("/home/u/../../etc/passwd")),
            Err(PathRejected::Traversal)
        );
        assert_eq!(
            validate_picked_path(Path::new("docs/../secret")),
            Err(PathRejected::Traversal)
        );
    }

    #[test]
    fn an_empty_path_is_rejected() {
        assert_eq!(
            validate_picked_path(Path::new("")),
            Err(PathRejected::Empty)
        );
    }

    #[test]
    fn an_ordinary_path_is_accepted() {
        assert_eq!(
            validate_picked_path(Path::new("/home/u/Downloads/app.apk")),
            Ok(())
        );
        assert_eq!(validate_picked_path(Path::new("file.txt")), Ok(()));
    }
}
