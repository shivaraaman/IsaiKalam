//! Library sources: where the track list comes from.
//!
//! On Android, Dart reads MediaStore and passes the rows in through [`ListSource`].
//! On the desktop, `FsSource` (feature `fs-scan`) walks a folder and reads tags.
//! Every source returns its tracks sorted with [`sort_tracks`].

use std::collections::HashSet;

use crate::error::Result;
use crate::models::Track;

#[cfg(feature = "fs-scan")]
pub mod scanner;

#[cfg(feature = "fs-scan")]
pub use scanner::{is_supported_audio_file, scan_directory, FsSource, SUPPORTED_EXTENSIONS};

/// Title used when neither the row nor its uri gives a usable name.
const UNKNOWN_TRACK: &str = "Unknown track";

/// Something that can produce the track list.
pub trait MediaSource {
    /// Loads every track, sorted with [`sort_tracks`], plus any non-fatal warnings.
    fn load(&self) -> Result<ScanResult>;
}

/// The tracks a [`MediaSource`] found, plus problems that did not stop it.
#[derive(Debug, Default, Clone)]
pub struct ScanResult {
    /// The tracks, sorted with [`sort_tracks`].
    pub tracks: Vec<Track>,
    /// Non-fatal problems, such as an unreadable file or a repeated id.
    pub warnings: Vec<String>,
}

/// A [`MediaSource`] over track rows that Dart read from Android's MediaStore.
///
/// [`MediaSource::load`] cleans the rows: strings are trimmed, MediaStore's
/// `"<unknown>"` (or empty) artist and album become `None`, a zero duration
/// becomes `None`, an empty title falls back to the last segment of the uri
/// (without its extension) or "Unknown track", and rows that repeat an earlier
/// id are dropped with a warning.
#[derive(Debug, Clone, Default)]
pub struct ListSource {
    tracks: Vec<Track>,
}

impl ListSource {
    /// Wraps the given rows; nothing is cleaned until [`MediaSource::load`].
    pub fn new(tracks: Vec<Track>) -> Self {
        Self { tracks }
    }
}

impl MediaSource for ListSource {
    fn load(&self) -> Result<ScanResult> {
        let mut result = ScanResult::default();
        let mut seen = HashSet::with_capacity(self.tracks.len());
        for row in &self.tracks {
            let track = clean_row(row);
            if !seen.insert(track.id.clone()) {
                result.warnings.push(format!(
                    "Skipped a repeated track id {} ({})",
                    track.id, track.uri
                ));
                continue;
            }
            result.tracks.push(track);
        }
        sort_tracks(&mut result.tracks);
        Ok(result)
    }
}

/// Sorts tracks by title (case-insensitive), then by uri, so the order is stable.
pub fn sort_tracks(tracks: &mut [Track]) {
    tracks.sort_by_cached_key(|track| (track.title.to_lowercase(), track.uri.clone()));
}

/// Cleans one MediaStore row as described on [`ListSource`].
fn clean_row(row: &Track) -> Track {
    let id = row.id.trim().to_string();
    let uri = row.uri.trim().to_string();
    let title = match clean_text(Some(&row.title)) {
        Some(title) => title,
        None => title_from_uri(&uri).unwrap_or_else(|| UNKNOWN_TRACK.to_string()),
    };
    Track {
        id,
        title,
        artist: clean_known(row.artist.as_deref()),
        album: clean_known(row.album.as_deref()),
        album_id: clean_text(row.album_id.as_deref()),
        duration_ms: row.duration_ms.filter(|&ms| ms > 0),
        mime_type: clean_text(row.mime_type.as_deref()),
        date_added: row.date_added,
        uri,
    }
}

/// Trims `value`; empty becomes `None`.
fn clean_text(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Like [`clean_text`], and MediaStore's `"<unknown>"` placeholder also becomes `None`.
fn clean_known(value: Option<&str>) -> Option<String> {
    clean_text(value).filter(|text| !text.eq_ignore_ascii_case("<unknown>"))
}

/// The last path segment of `uri` without its extension, if it is not empty.
fn title_from_uri(uri: &str) -> Option<String> {
    let segment = uri
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()?;
    let stem = match segment.rfind('.') {
        Some(dot) if dot > 0 => &segment[..dot],
        _ => segment,
    };
    clean_text(Some(stem))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_from_uri_uses_the_last_segment_without_extension() {
        assert_eq!(
            title_from_uri("/storage/emulated/0/Music/Mazhai.mp3").as_deref(),
            Some("Mazhai")
        );
        assert_eq!(
            title_from_uri(r"C:\Music\Nila.flac").as_deref(),
            Some("Nila")
        );
        assert_eq!(
            title_from_uri("content://media/external/audio/media/42").as_deref(),
            Some("42")
        );
        assert_eq!(title_from_uri("/music/.hidden").as_deref(), Some(".hidden"));
        assert_eq!(title_from_uri(""), None);
        assert_eq!(title_from_uri("///"), None);
    }

    #[test]
    fn clean_known_drops_placeholders() {
        assert_eq!(clean_known(Some(" <unknown> ")), None);
        assert_eq!(clean_known(Some("<UNKNOWN>")), None);
        assert_eq!(clean_known(Some("   ")), None);
        assert_eq!(clean_known(None), None);
        assert_eq!(
            clean_known(Some(" Demo Artist ")).as_deref(),
            Some("Demo Artist")
        );
    }
}
