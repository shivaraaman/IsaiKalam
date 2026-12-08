use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use isaikalam::{is_supported_audio_file, scan_directory, IsaiKalamError, Track};

struct TempTestDir {
    path: PathBuf,
}

impl TempTestDir {
    fn new(prefix: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("isaikalam_{prefix}_{nanos}_{}", std::process::id()));
        fs::create_dir_all(&path).expect("failed to create temp test dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn supported_extension_filtering_is_case_insensitive() {
    assert!(is_supported_audio_file(Path::new("song.mp3")));
    assert!(is_supported_audio_file(Path::new("SONG.FLAC")));
    assert!(is_supported_audio_file(Path::new("track.Wav")));
    assert!(is_supported_audio_file(Path::new("clip.ogg")));
    assert!(is_supported_audio_file(Path::new("voice.m4a")));
    assert!(is_supported_audio_file(Path::new("audio.aac")));
    assert!(is_supported_audio_file(Path::new("stream.opus")));

    assert!(!is_supported_audio_file(Path::new("cover.jpg")));
    assert!(!is_supported_audio_file(Path::new("notes.txt")));
    assert!(!is_supported_audio_file(Path::new("README")));
}

#[test]
fn track_from_path_uses_file_stem_as_title() {
    let track = Track::from_path(Path::new("music/Vaseegara.mp3"));
    assert_eq!(track.title, "Vaseegara");
    assert_eq!(track.artist, None);
    assert_eq!(track.album, None);
    assert_eq!(track.duration_seconds, None);
}

#[test]
fn scan_empty_directory_returns_no_tracks() {
    let temp = TempTestDir::new("empty");
    let result = scan_directory(temp.path()).expect("empty directory should scan cleanly");
    assert!(result.tracks.is_empty());
    assert!(result.warnings.is_empty());
}

#[test]
fn scan_nonexistent_directory_returns_invalid_directory_error() {
    let missing = std::env::temp_dir().join("isaikalam_does_not_exist_999999");
    let err = scan_directory(&missing).expect_err("missing directory should return an error");
    assert!(matches!(err, IsaiKalamError::InvalidDirectory(_)));
}

#[test]
fn scan_file_instead_of_directory_returns_invalid_directory_error() {
    let temp = TempTestDir::new("file_as_dir");
    let file_path = temp.path().join("not_a_dir.mp3");
    File::create(&file_path).expect("failed to create file");

    let err =
        scan_directory(&file_path).expect_err("file path should not be treated as a directory");
    assert!(matches!(err, IsaiKalamError::InvalidDirectory(_)));
}

#[test]
fn scan_directory_discovers_nested_audio_files_and_filters_unsupported() {
    let temp = TempTestDir::new("nested");
    let sub = temp.path().join("Tamil").join("Classics");
    fs::create_dir_all(&sub).expect("failed to create nested dirs");

    File::create(temp.path().join("Vaseegara.mp3")).unwrap();
    File::create(sub.join("Munbe Vaa.flac")).unwrap();
    File::create(sub.join("New York Nagaram.WAV")).unwrap();
    File::create(temp.path().join("cover.png")).unwrap();
    File::create(sub.join("lyrics.txt")).unwrap();

    let result = scan_directory(temp.path()).expect("nested scan should succeed");
    assert_eq!(result.tracks.len(), 3);

    let titles: Vec<&str> = result.tracks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, vec!["Munbe Vaa", "New York Nagaram", "Vaseegara"]);
}
