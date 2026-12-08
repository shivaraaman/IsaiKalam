//! Desktop folder scanning (feature `fs-scan`).
//!
//! [`scan_directory`] walks a folder (without following symlinks), keeps files
//! with a supported audio extension and reads their tags with lofty. A file
//! whose tags cannot be read is still listed, titled after its file name, and
//! the problem is reported as a warning.

use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lofty::config::{ParseOptions, ParsingMode};
use lofty::file::{AudioFile, TaggedFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::ItemKey;
use walkdir::WalkDir;

use super::{sort_tracks, MediaSource, ScanResult};
use crate::error::{CoreError, Result};
use crate::models::Track;

/// Lower-case file extensions the scanner treats as audio.
pub const SUPPORTED_EXTENSIONS: &[&str] =
    &["mp3", "flac", "wav", "ogg", "oga", "opus", "m4a", "aac"];

/// A [`MediaSource`] that scans a folder on disk with [`scan_directory`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsSource {
    root: PathBuf,
}

impl FsSource {
    /// A source for the folder at `root`; nothing is read until [`MediaSource::load`].
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The folder this source scans.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl MediaSource for FsSource {
    fn load(&self) -> Result<ScanResult> {
        scan_directory(&self.root)
    }
}

/// True when `path` ends in one of [`SUPPORTED_EXTENSIONS`] (case-insensitive).
pub fn is_supported_audio_file(path: &Path) -> bool {
    lower_extension(path).is_some_and(|ext| SUPPORTED_EXTENSIONS.contains(&ext.as_str()))
}

/// Recursively scans `root` for audio files and reads their tags.
///
/// Returns [`CoreError::InvalidDirectory`] when `root` is missing or not a
/// directory. Unreadable entries and unreadable tags become warnings. The
/// tracks are sorted with [`sort_tracks`].
pub fn scan_directory(root: &Path) -> Result<ScanResult> {
    if !root.is_dir() {
        return Err(CoreError::InvalidDirectory {
            path: root.to_path_buf(),
        });
    }

    let mut result = ScanResult::default();
    for entry in WalkDir::new(root).follow_links(false) {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_file() && is_supported_audio_file(entry.path()) {
                    let modified = entry.metadata().ok().as_ref().and_then(modified_unix_secs);
                    let track = read_track(entry.path(), modified, &mut result.warnings);
                    result.tracks.push(track);
                }
            }
            Err(err) => result.warnings.push(err.to_string()),
        }
    }
    sort_tracks(&mut result.tracks);
    Ok(result)
}

/// Builds the track for one audio file; tag problems are added to `warnings`.
fn read_track(path: &Path, date_added: Option<i64>, warnings: &mut Vec<String>) -> Track {
    let path_text = path.to_string_lossy().into_owned();
    let mut track = Track::new(path_text.clone(), path_text, file_stem_title(path));
    track.mime_type = mime_type_for(path).map(str::to_string);
    track.date_added = date_added;

    match read_tags(path) {
        Ok(tags) => {
            if let Some(title) = tags.title {
                track.title = title;
            }
            track.album_id = tags.album.as_deref().map(album_id);
            track.artist = tags.artist;
            track.album = tags.album;
            track.duration_ms = tags.duration_ms;
        }
        Err(err) => warnings.push(format!(
            "Could not read tags from {}: {err}",
            path.display()
        )),
    }
    track
}

/// What lofty found in one file.
struct FileTags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    duration_ms: Option<u64>,
}

fn read_tags(path: &Path) -> lofty::error::Result<FileTags> {
    // Relaxed parsing keeps the readable fields of files with slightly broken
    // tags (for example ID3 dates with stray characters) instead of failing.
    let tagged = Probe::open(path)?
        .options(
            ParseOptions::new()
                .read_cover_art(false)
                .parsing_mode(ParsingMode::Relaxed),
        )
        .guess_file_type()?
        .read()?;
    let duration_ms = u64::try_from(tagged.properties().duration().as_millis())
        .ok()
        .filter(|&ms| ms > 0);
    Ok(FileTags {
        title: tag_text(&tagged, &ItemKey::TrackTitle),
        artist: tag_text(&tagged, &ItemKey::TrackArtist),
        album: tag_text(&tagged, &ItemKey::AlbumTitle),
        duration_ms,
    })
}

/// The first non-empty value for `key`, looking at the primary tag first.
fn tag_text(tagged: &TaggedFile, key: &ItemKey) -> Option<String> {
    tagged
        .primary_tag()
        .into_iter()
        .chain(tagged.tags())
        .find_map(|tag| {
            let text = tag
                .get_string(key)?
                .trim_matches(|c: char| c.is_whitespace() || c == '\0');
            (!text.is_empty()).then(|| text.to_string())
        })
}

/// The file stem, or the file name, or "Unknown track".
fn file_stem_title(path: &Path) -> String {
    [path.file_stem(), path.file_name()]
        .into_iter()
        .flatten()
        .map(|name| name.to_string_lossy().trim().to_string())
        .find(|name| !name.is_empty())
        .unwrap_or_else(|| super::UNKNOWN_TRACK.to_string())
}

fn lower_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
}

/// MIME type for a supported extension.
fn mime_type_for(path: &Path) -> Option<&'static str> {
    let mime = match lower_extension(path)?.as_str() {
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/opus",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        _ => return None,
    };
    Some(mime)
}

/// Modified time in seconds since the Unix epoch (negative before 1970).
fn modified_unix_secs(metadata: &Metadata) -> Option<i64> {
    let modified = metadata.modified().ok()?;
    match modified.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).ok(),
        Err(before) => i64::try_from(before.duration().as_secs())
            .ok()
            .map(|secs| -secs),
    }
}

/// Stable album id: FNV-1a 64-bit (hex) of the trimmed, lower-cased album name.
fn album_id(album: &str) -> String {
    format!("{:016x}", fnv1a_64(album.trim().to_lowercase().as_bytes()))
}

/// 64-bit FNV-1a hash. Fixed by its spec, so ids stay the same across runs and versions.
fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    bytes.iter().fold(OFFSET_BASIS, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(PRIME)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_64_matches_the_reference_vectors() {
        assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn album_id_is_stable_and_ignores_case_and_outer_spaces() {
        assert_eq!(album_id("foobar"), "85944171f73967e8");
        assert_eq!(album_id("  FooBar "), "85944171f73967e8");
        assert_eq!(album_id("Demo Tones"), album_id("demo tones"));
        assert_ne!(album_id("Demo Tones"), album_id("Demo Tone"));
        assert_eq!(album_id("Demo Tones").len(), 16);
    }

    #[test]
    fn mime_type_follows_the_extension() {
        let cases = [
            ("a.mp3", Some("audio/mpeg")),
            ("a.FLAC", Some("audio/flac")),
            ("a.wav", Some("audio/wav")),
            ("a.ogg", Some("audio/ogg")),
            ("a.oga", Some("audio/ogg")),
            ("a.opus", Some("audio/opus")),
            ("a.m4a", Some("audio/mp4")),
            ("a.aac", Some("audio/aac")),
            ("a.txt", None),
            ("noext", None),
        ];
        for (name, mime) in cases {
            assert_eq!(mime_type_for(Path::new(name)), mime, "{name}");
        }
    }

    #[test]
    fn file_stem_title_falls_back_to_the_name() {
        assert_eq!(file_stem_title(Path::new("music/மல்லி.wav")), "மல்லி");
        assert_eq!(file_stem_title(Path::new("music/Nila.MP3")), "Nila");
    }
}
