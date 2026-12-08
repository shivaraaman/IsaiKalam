#![cfg(feature = "fs-scan")]
//! Folder scanning (`FsSource`, `scan_directory`) and MediaStore row cleaning (`ListSource`).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use rust_core::library::{
    is_supported_audio_file, scan_directory, sort_tracks, FsSource, ListSource, MediaSource,
    SUPPORTED_EXTENSIONS,
};
use rust_core::{ErrorKind, Track};

/// A uniquely named folder under the system temp dir, removed on drop.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("isaikalam-scan-{}-{n}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const RATE: u32 = 22_050;

/// Writes a silent 16-bit mono WAV of `millis` ms, with RIFF INFO items when given.
fn write_wav(path: &Path, millis: u32, tags: &[(&[u8; 4], &str)]) {
    let samples = RATE * millis / 1000;
    let mut fmt = Vec::new();
    for field in [1u16, 1] {
        fmt.extend_from_slice(&field.to_le_bytes()); // PCM, mono
    }
    fmt.extend_from_slice(&RATE.to_le_bytes());
    fmt.extend_from_slice(&(RATE * 2).to_le_bytes());
    for field in [2u16, 16] {
        fmt.extend_from_slice(&field.to_le_bytes()); // block align, bits
    }

    let mut body = b"WAVE".to_vec();
    push_chunk(&mut body, b"fmt ", &fmt);
    if !tags.is_empty() {
        let mut info = b"INFO".to_vec();
        for (id, text) in tags {
            let mut value = text.as_bytes().to_vec();
            value.push(0);
            push_chunk(&mut info, id, &value);
        }
        push_chunk(&mut body, b"LIST", &info);
    }
    push_chunk(&mut body, b"data", &vec![0u8; samples as usize * 2]);

    let mut bytes = b"RIFF".to_vec();
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);
    fs::write(path, bytes).expect("write wav");
}

fn push_chunk(out: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(id);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn titles(tracks: &[Track]) -> Vec<&str> {
    tracks.iter().map(|t| t.title.as_str()).collect()
}

// ---- extension filter ----

#[test]
fn supported_extension_filtering_is_case_insensitive() {
    for name in [
        "song.mp3",
        "SONG.FLAC",
        "track.Wav",
        "clip.ogg",
        "clip.OGA",
        "voice.m4a",
        "audio.aac",
        "stream.opus",
    ] {
        assert!(is_supported_audio_file(Path::new(name)), "{name}");
    }
    for name in ["cover.jpg", "notes.txt", "README", "mp3", "song.mp3.part"] {
        assert!(!is_supported_audio_file(Path::new(name)), "{name}");
    }
    assert_eq!(SUPPORTED_EXTENSIONS.len(), 8);
}

// ---- scanning ----

#[test]
fn scan_empty_directory_returns_no_tracks() {
    let temp = TempDir::new("empty");
    let result = scan_directory(temp.path()).expect("empty folder scans");
    assert!(result.tracks.is_empty());
    assert!(result.warnings.is_empty());
}

#[test]
fn scan_missing_directory_is_invalid_directory() {
    let temp = TempDir::new("missing");
    let missing = temp.path().join("does-not-exist");
    let err = scan_directory(&missing).expect_err("missing folder is an error");
    assert_eq!(err.kind(), ErrorKind::InvalidDirectory);
    let err = FsSource::new(&missing)
        .load()
        .expect_err("same through FsSource");
    assert_eq!(err.kind(), ErrorKind::InvalidDirectory);
}

#[test]
fn scan_file_instead_of_directory_is_invalid_directory() {
    let temp = TempDir::new("file-as-dir");
    let file = temp.path().join("not_a_dir.mp3");
    File::create(&file).expect("create file");
    let err = scan_directory(&file).expect_err("a file is not a folder");
    assert_eq!(err.kind(), ErrorKind::InvalidDirectory);
    assert!(err.message().contains("not_a_dir.mp3"));
}

#[test]
fn wav_duration_and_mime_type_are_read() {
    let temp = TempDir::new("wav");
    let path = temp.path().join("one-second.wav");
    write_wav(&path, 1000, &[]);

    let result = scan_directory(temp.path()).expect("scan");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let [track] = result.tracks.as_slice() else {
        panic!("expected one track, got {:?}", result.tracks);
    };
    let duration = track.duration_ms.expect("duration is known");
    assert!((990..=1010).contains(&duration), "duration {duration}");
    assert_eq!(track.mime_type.as_deref(), Some("audio/wav"));
    assert_eq!(track.title, "one-second");
    assert_eq!(track.artist, None);
    assert_eq!(track.album, None);
    assert_eq!(track.album_id, None);
    assert_eq!(track.id, path.to_string_lossy());
    assert_eq!(track.uri, track.id);
    assert!(track.date_added.is_some_and(|secs| secs > 0));
}

#[test]
fn riff_info_tags_become_title_artist_and_album() {
    let temp = TempDir::new("tags");
    let tags_a: [(&[u8; 4], &str); 3] = [
        (b"INAM", "Mazhai (demo tone)"),
        (b"IART", "IsaiKalam Demo"),
        (b"IPRD", "Demo Tones"),
    ];
    // Odd-length values exercise the chunk padding.
    let tags_b: [(&[u8; 4], &str); 3] = [
        (b"INAM", "Nila"),
        (b"IART", "IsaiKalam Demo"),
        (b"IPRD", "  demo tones "),
    ];
    write_wav(&temp.path().join("a.wav"), 250, &tags_a);
    write_wav(&temp.path().join("b.wav"), 250, &tags_b);

    let result = scan_directory(temp.path()).expect("scan");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(titles(&result.tracks), ["Mazhai (demo tone)", "Nila"]);

    let mazhai = &result.tracks[0];
    assert_eq!(mazhai.artist.as_deref(), Some("IsaiKalam Demo"));
    assert_eq!(mazhai.album.as_deref(), Some("Demo Tones"));
    let album_id = mazhai.album_id.as_deref().expect("album id");
    assert_eq!(album_id.len(), 16);
    assert!(album_id.chars().all(|c| c.is_ascii_hexdigit()));

    let nila = &result.tracks[1];
    assert_eq!(nila.album.as_deref(), Some("demo tones"));
    assert_eq!(nila.album_id, mazhai.album_id, "same album, same id");
}

#[test]
fn unreadable_file_is_listed_with_a_warning() {
    let temp = TempDir::new("broken");
    let broken = temp.path().join("broken.mp3");
    File::create(&broken).expect("create empty file");

    let result = scan_directory(temp.path()).expect("scan still succeeds");
    assert_eq!(titles(&result.tracks), ["broken"]);
    let track = &result.tracks[0];
    assert_eq!(track.mime_type.as_deref(), Some("audio/mpeg"));
    assert_eq!(track.duration_ms, None);
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
    let expected = format!("Could not read tags from {}: ", broken.display());
    assert!(
        result.warnings[0].starts_with(&expected),
        "{}",
        result.warnings[0]
    );
}

#[test]
fn nested_folders_are_scanned_and_other_files_ignored() {
    let temp = TempDir::new("nested");
    let sub = temp.path().join("Tamil").join("Classics");
    fs::create_dir_all(&sub).expect("create nested dirs");

    write_wav(&temp.path().join("Vaseegara.wav"), 100, &[]);
    write_wav(&sub.join("munbe vaa.WAV"), 100, &[]);
    write_wav(&sub.join("New York Nagaram.wav"), 100, &[]);
    File::create(temp.path().join("cover.png")).expect("png");
    File::create(sub.join("lyrics.txt")).expect("txt");
    fs::create_dir_all(temp.path().join("folder.mp3")).expect("dir named like audio");

    let result = scan_directory(temp.path()).expect("scan");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        titles(&result.tracks),
        ["munbe vaa", "New York Nagaram", "Vaseegara"]
    );
}

#[test]
fn fs_source_loads_the_same_as_scan_directory() {
    let temp = TempDir::new("fs-source");
    write_wav(&temp.path().join("b.wav"), 100, &[]);
    write_wav(&temp.path().join("A.wav"), 100, &[]);

    let source = FsSource::new(temp.path());
    assert_eq!(source.root(), temp.path());
    let loaded = source.load().expect("load");
    let scanned = scan_directory(temp.path()).expect("scan");
    assert_eq!(loaded.tracks, scanned.tracks);
    assert_eq!(titles(&loaded.tracks), ["A", "b"]);
}

// ---- MediaStore rows ----

fn row(id: &str, uri: &str, title: &str) -> Track {
    Track::new(id, uri, title)
}

#[test]
fn list_source_cleans_mediastore_rows() {
    let mut unknown = row(
        " 1 ",
        " content://media/external/audio/media/1 ",
        "  Mazhai  ",
    );
    unknown.artist = Some("<unknown>".into());
    unknown.album = Some("  ".into());
    unknown.album_id = Some(" 7 ".into());
    unknown.duration_ms = Some(0);
    unknown.mime_type = Some(" audio/mpeg ".into());
    unknown.date_added = Some(1_700_000_000);

    let mut known = row("2", "/storage/emulated/0/Music/nila.flac", "Nila");
    known.artist = Some(" IsaiKalam Demo ".into());
    known.album = Some("Demo Tones".into());
    known.duration_ms = Some(215_000);

    let untitled = row("3", "/storage/emulated/0/Music/Thendral.mp3", "   ");
    let nameless = row("4", "", "");

    let result = ListSource::new(vec![unknown, known, untitled, nameless])
        .load()
        .expect("load");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        titles(&result.tracks),
        ["Mazhai", "Nila", "Thendral", "Unknown track"]
    );

    let mazhai = &result.tracks[0];
    assert_eq!(mazhai.id, "1");
    assert_eq!(mazhai.uri, "content://media/external/audio/media/1");
    assert_eq!(mazhai.artist, None);
    assert_eq!(mazhai.album, None);
    assert_eq!(mazhai.album_id.as_deref(), Some("7"));
    assert_eq!(mazhai.duration_ms, None);
    assert_eq!(mazhai.mime_type.as_deref(), Some("audio/mpeg"));
    assert_eq!(mazhai.date_added, Some(1_700_000_000));

    let nila = &result.tracks[1];
    assert_eq!(nila.artist.as_deref(), Some("IsaiKalam Demo"));
    assert_eq!(nila.album.as_deref(), Some("Demo Tones"));
    assert_eq!(nila.duration_ms, Some(215_000));
}

#[test]
fn list_source_drops_repeated_ids_with_a_warning() {
    let rows = vec![
        row("1", "content://media/1", "First"),
        row("2", "content://media/2", "Second"),
        row(" 1 ", "content://media/1-again", "Again"),
    ];
    let result = ListSource::new(rows).load().expect("load");
    assert_eq!(titles(&result.tracks), ["First", "Second"]);
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].contains("content://media/1-again"));
}

#[test]
fn list_source_sorts_by_title_then_uri() {
    let rows = vec![
        row("1", "content://media/b", "nila"),
        row("2", "content://media/c", "Mazhai"),
        row("3", "content://media/a", "Nila"),
        row("4", "content://media/d", "ஆகாயம்"),
        row("5", "content://media/e", "aadi"),
    ];
    let result = ListSource::new(rows).load().expect("load");
    let order: Vec<&str> = result.tracks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(order, ["5", "2", "3", "1", "4"]);
}

#[test]
fn sort_tracks_ignores_case_and_breaks_ties_by_uri() {
    let mut tracks = vec![
        row("x", "/m/2.mp3", "Thendral"),
        row("y", "/m/1.mp3", "thendral"),
        row("z", "/m/0.mp3", "Amma"),
    ];
    sort_tracks(&mut tracks);
    let order: Vec<&str> = tracks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(order, ["z", "y", "x"]);
}
