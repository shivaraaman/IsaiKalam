use std::path::Path;
use walkdir::WalkDir;

use crate::error::IsaiKalamError;
use crate::models::Track;

/// Audio file extensions recognized by the Phase 0 scanner.
pub const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "aac", "m4a", "opus"];

/// Result of scanning a local directory for audio files.
#[derive(Debug, Default)]
pub struct ScanResult {
    /// Discovered audio tracks, sorted by title.
    pub tracks: Vec<Track>,
    /// Non-fatal warnings encountered during traversal (e.g., unreadable entries).
    pub warnings: Vec<String>,
}

/// Returns `true` if `path` has a supported audio extension (case-insensitive).
pub fn is_supported_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            SUPPORTED_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

/// Recursively scans `root` for supported audio files.
///
/// Inaccessible subdirectories or entries are recorded in `ScanResult::warnings`
/// rather than aborting the entire scan.
pub fn scan_directory(root: &Path) -> Result<ScanResult, IsaiKalamError> {
    if !root.exists() || !root.is_dir() {
        return Err(IsaiKalamError::InvalidDirectory(root.to_path_buf()));
    }

    let mut tracks = Vec::new();
    let mut warnings = Vec::new();

    for entry_result in WalkDir::new(root).follow_links(false) {
        match entry_result {
            Ok(entry) => {
                if entry.file_type().is_file() && is_supported_audio_file(entry.path()) {
                    tracks.push(Track::from_path(entry.path()));
                }
            }
            Err(err) => {
                warnings.push(err.to_string());
            }
        }
    }

    tracks.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
            .then_with(|| a.uri.cmp(&b.uri))
    });

    Ok(ScanResult { tracks, warnings })
}
