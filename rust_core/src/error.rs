//! Typed errors for `rust_core`.
//!
//! Every error has a stable [`ErrorKind`] (for the Dart side to switch on) and a
//! human-readable message (its `Display`). Expected failures are returned as
//! errors; the crate does not panic on them.

use std::fmt;
use std::path::PathBuf;

use crate::models::EntryId;

/// Result alias used across the crate.
pub type Result<T, E = CoreError> = std::result::Result<T, E>;

/// Stable, payload-free category of a [`CoreError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// A path that should be a readable directory is missing or not a directory.
    InvalidDirectory,
    /// An I/O operation failed.
    Io,
    /// The operation needs a non-empty queue.
    EmptyQueue,
    /// An index was outside `0..len`.
    IndexOutOfRange,
    /// No queue entry has the given entry id.
    EntryNotFound,
    /// An argument was rejected, for example an empty playlist name.
    InvalidArgument,
}

impl ErrorKind {
    /// Snake-case name that stays stable across versions; safe to persist or send over FFI.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::InvalidDirectory => "invalid_directory",
            ErrorKind::Io => "io",
            ErrorKind::EmptyQueue => "empty_queue",
            ErrorKind::IndexOutOfRange => "index_out_of_range",
            ErrorKind::EntryNotFound => "entry_not_found",
            ErrorKind::InvalidArgument => "invalid_argument",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error type for every fallible operation in `rust_core`.
#[derive(Debug)]
pub enum CoreError {
    /// The path does not exist or is not a directory.
    InvalidDirectory { path: PathBuf },
    /// An I/O error at `path`.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The queue has no entries.
    EmptyQueue,
    /// `index` is not in `0..len`.
    IndexOutOfRange { index: usize, len: usize },
    /// No queue entry has this id.
    EntryNotFound { entry_id: EntryId },
    /// An argument was rejected; the message says why.
    InvalidArgument { message: String },
}

impl CoreError {
    /// The stable category of this error.
    pub fn kind(&self) -> ErrorKind {
        match self {
            CoreError::InvalidDirectory { .. } => ErrorKind::InvalidDirectory,
            CoreError::Io { .. } => ErrorKind::Io,
            CoreError::EmptyQueue => ErrorKind::EmptyQueue,
            CoreError::IndexOutOfRange { .. } => ErrorKind::IndexOutOfRange,
            CoreError::EntryNotFound { .. } => ErrorKind::EntryNotFound,
            CoreError::InvalidArgument { .. } => ErrorKind::InvalidArgument,
        }
    }

    /// Human-readable message (same text as `Display`).
    pub fn message(&self) -> String {
        self.to_string()
    }

    /// Shorthand for [`CoreError::InvalidArgument`].
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        CoreError::InvalidArgument {
            message: message.into(),
        }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidDirectory { path } => {
                write!(f, "Not a readable directory: {}", path.display())
            }
            CoreError::Io { path, source } => {
                write!(f, "I/O error at {}: {}", path.display(), source)
            }
            CoreError::EmptyQueue => f.write_str("The queue is empty"),
            CoreError::IndexOutOfRange { index, len } => {
                write!(f, "Index {index} is out of range for length {len}")
            }
            CoreError::EntryNotFound { entry_id } => {
                write!(f, "No queue entry with id {entry_id}")
            }
            CoreError::InvalidArgument { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CoreError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn every_error_has_a_kind_and_a_message() {
        let cases = [
            (
                CoreError::InvalidDirectory {
                    path: PathBuf::from("nowhere"),
                },
                ErrorKind::InvalidDirectory,
                "Not a readable directory: nowhere",
            ),
            (
                CoreError::EmptyQueue,
                ErrorKind::EmptyQueue,
                "The queue is empty",
            ),
            (
                CoreError::IndexOutOfRange { index: 5, len: 2 },
                ErrorKind::IndexOutOfRange,
                "Index 5 is out of range for length 2",
            ),
            (
                CoreError::EntryNotFound { entry_id: 9 },
                ErrorKind::EntryNotFound,
                "No queue entry with id 9",
            ),
            (
                CoreError::invalid_argument("Playlist name is empty"),
                ErrorKind::InvalidArgument,
                "Playlist name is empty",
            ),
        ];
        for (err, kind, message) in cases {
            assert_eq!(err.kind(), kind);
            assert_eq!(err.message(), message);
        }
    }

    #[test]
    fn io_error_keeps_its_source() {
        let err = CoreError::Io {
            path: PathBuf::from("a.mp3"),
            source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
        };
        assert_eq!(err.kind(), ErrorKind::Io);
        assert_eq!(err.kind().as_str(), "io");
        assert!(err.source().is_some());
        assert!(err.message().contains("a.mp3"));
    }
}
