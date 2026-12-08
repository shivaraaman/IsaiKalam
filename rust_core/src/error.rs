use std::fmt;
use std::path::PathBuf;

/// Errors that can occur during library scanning and music-engine operations.
#[derive(Debug)]
pub enum IsaiKalamError {
    /// The provided root directory does not exist or is not a directory.
    InvalidDirectory(PathBuf),
    /// An I/O error occurred while accessing a path.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for IsaiKalamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IsaiKalamError::InvalidDirectory(path) => {
                write!(
                    f,
                    "Invalid or non-existent music directory: {}",
                    path.display()
                )
            }
            IsaiKalamError::Io { path, source } => {
                write!(f, "I/O error at {}: {}", path.display(), source)
            }
        }
    }
}

impl std::error::Error for IsaiKalamError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            IsaiKalamError::InvalidDirectory(_) => None,
            IsaiKalamError::Io { source, .. } => Some(source),
        }
    }
}
