//! IsaiKalam core: the music-domain logic shared by the CLI and the Flutter app.
//!
//! The crate is stateless: data in, results out. Dart owns the database and the
//! live player; Rust builds ordered lists, models the queue rules and does search.

pub mod error;
pub mod library;
pub mod models;
pub mod playback;
pub mod search;

pub use error::{CoreError, ErrorKind, Result};
pub use library::{ListSource, MediaSource, ScanResult};
pub use models::{EntryId, Playlist, Track, TrackId};
pub use playback::{Queue, QueueEntry, RepeatMode};
pub use search::{MatchField, SearchHit, SearchIndex};
