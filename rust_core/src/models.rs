use std::path::Path;

/// Represents a discovered local audio track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// Stable identifier (for the CLI prototype, derived from the canonical or relative path).
    pub id: String,
    /// Display title of the track (falls back to filename stem when metadata is absent).
    pub title: String,
    /// Optional artist name.
    pub artist: Option<String>,
    /// Optional album name.
    pub album: Option<String>,
    /// Optional duration in seconds.
    pub duration_seconds: Option<u64>,
    /// Location URI or filesystem path string.
    pub uri: String,
}

impl Track {
    /// Creates a minimal `Track` from a filesystem path, using the file stem as the title.
    pub fn from_path(path: &Path) -> Self {
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Unknown Track")
            .to_string();

        let uri = path.to_string_lossy().into_owned();

        Self {
            id: uri.clone(),
            title,
            artist: None,
            album: None,
            duration_seconds: None,
            uri,
        }
    }
}
