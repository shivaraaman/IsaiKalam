//! Plain data types shared by every module. They mirror what Android's
//! MediaStore returns, so the same model works on the desktop and on the phone.

use crate::error::{CoreError, Result};

/// Track identifier: MediaStore `_ID` as a string on Android, the file path on desktop.
pub type TrackId = String;

/// Identifier of one queue entry. Unique within a queue, so one track can be queued twice.
pub type EntryId = u64;

/// One audio file. All durations are in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Track {
    /// MediaStore `_ID` on Android; the file path on desktop.
    pub id: TrackId,
    /// `content://` URI on Android; the file path on desktop.
    pub uri: String,
    /// Display title. Never empty: sources fall back to the file name.
    pub title: String,
    /// Artist, when known.
    pub artist: Option<String>,
    /// Album, when known.
    pub album: Option<String>,
    /// Groups the tracks of one album (MediaStore `ALBUM_ID` on Android).
    pub album_id: Option<String>,
    /// Duration in milliseconds, when known.
    pub duration_ms: Option<u64>,
    /// MIME type such as `audio/mpeg`, when known.
    pub mime_type: Option<String>,
    /// When the file was added, in seconds since the Unix epoch.
    pub date_added: Option<i64>,
}

impl Track {
    /// A track with only the required fields set.
    pub fn new(id: impl Into<TrackId>, uri: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            uri: uri.into(),
            title: title.into(),
            artist: None,
            album: None,
            album_id: None,
            duration_ms: None,
            mime_type: None,
            date_added: None,
        }
    }

    /// Sets the artist.
    #[must_use]
    pub fn with_artist(mut self, artist: impl Into<String>) -> Self {
        self.artist = Some(artist.into());
        self
    }

    /// Sets the album.
    #[must_use]
    pub fn with_album(mut self, album: impl Into<String>) -> Self {
        self.album = Some(album.into());
        self
    }

    /// Sets the duration in milliseconds.
    #[must_use]
    pub fn with_duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// The artist, or "Unknown artist".
    pub fn artist_or_unknown(&self) -> &str {
        self.artist.as_deref().unwrap_or("Unknown artist")
    }

    /// The album, or "Unknown album".
    pub fn album_or_unknown(&self) -> &str {
        self.album.as_deref().unwrap_or("Unknown album")
    }
}

/// A user playlist: an ordered list of track ids. Duplicates are allowed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Playlist {
    /// Stable playlist id (assigned by the Dart database).
    pub id: String,
    /// Display name, trimmed and never empty.
    pub name: String,
    /// Track ids in play order.
    pub track_ids: Vec<TrackId>,
}

impl Playlist {
    /// An empty playlist. The name is trimmed and must not be empty.
    pub fn new(id: impl Into<String>, name: &str) -> Result<Self> {
        Ok(Self {
            id: id.into(),
            name: validate_name(name)?,
            track_ids: Vec::new(),
        })
    }

    /// Renames the playlist. The name is trimmed and must not be empty.
    pub fn rename(&mut self, name: &str) -> Result<()> {
        self.name = validate_name(name)?;
        Ok(())
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.track_ids.len()
    }

    /// True when the playlist has no entries.
    pub fn is_empty(&self) -> bool {
        self.track_ids.is_empty()
    }

    /// Appends a track id.
    pub fn push(&mut self, track_id: impl Into<TrackId>) {
        self.track_ids.push(track_id.into());
    }

    /// Removes and returns the entry at `index`.
    pub fn remove_at(&mut self, index: usize) -> Result<TrackId> {
        check_index(index, self.track_ids.len())?;
        Ok(self.track_ids.remove(index))
    }

    /// Moves the entry at `from` so that it ends up at `to`.
    pub fn move_item(&mut self, from: usize, to: usize) -> Result<()> {
        let len = self.track_ids.len();
        check_index(from, len)?;
        check_index(to, len)?;
        let item = self.track_ids.remove(from);
        self.track_ids.insert(to, item);
        Ok(())
    }
}

fn validate_name(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_argument("Playlist name cannot be empty"));
    }
    Ok(trimmed.to_string())
}

fn check_index(index: usize, len: usize) -> Result<()> {
    if index < len {
        Ok(())
    } else {
        Err(CoreError::IndexOutOfRange { index, len })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;

    #[test]
    fn track_builders_fill_optional_fields() {
        let track = Track::new("1", "content://media/1", "மழை")
            .with_artist("Test Artist")
            .with_album("Test Album")
            .with_duration_ms(215_000);
        assert_eq!(track.artist_or_unknown(), "Test Artist");
        assert_eq!(track.album_or_unknown(), "Test Album");
        assert_eq!(track.duration_ms, Some(215_000));

        let bare = Track::new("2", "/music/b.mp3", "B");
        assert_eq!(bare.artist_or_unknown(), "Unknown artist");
        assert_eq!(bare.album_or_unknown(), "Unknown album");
    }

    #[test]
    fn playlist_name_is_trimmed_and_required() {
        let playlist = Playlist::new("p1", "  Night drive ").unwrap();
        assert_eq!(playlist.name, "Night drive");
        let err = Playlist::new("p2", "   ").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
    }

    #[test]
    fn playlist_allows_duplicates_and_reorders() {
        let mut playlist = Playlist::new("p1", "Mix").unwrap();
        for id in ["a", "b", "a", "c"] {
            playlist.push(id);
        }
        assert_eq!(playlist.len(), 4);
        playlist.move_item(3, 0).unwrap();
        assert_eq!(playlist.track_ids, ["c", "a", "b", "a"]);
        assert_eq!(playlist.remove_at(1).unwrap(), "a");
        assert_eq!(playlist.track_ids, ["c", "b", "a"]);
        playlist.rename("Renamed").unwrap();
        assert_eq!(playlist.name, "Renamed");
    }

    #[test]
    fn playlist_rejects_bad_indexes() {
        let mut playlist = Playlist::new("p1", "Mix").unwrap();
        assert_eq!(
            playlist.remove_at(0).unwrap_err().kind(),
            ErrorKind::IndexOutOfRange
        );
        playlist.push("a");
        assert_eq!(
            playlist.move_item(0, 1).unwrap_err().kind(),
            ErrorKind::IndexOutOfRange
        );
        assert!(playlist.rename("").is_err());
        assert_eq!(playlist.name, "Mix");
    }
}
