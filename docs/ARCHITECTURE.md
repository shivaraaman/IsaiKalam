# IsaiKalam architecture

How the pieces fit. Decisions and their status live in the table in
[CLAUDE.md](../CLAUDE.md); the build order lives in [ROADMAP.md](ROADMAP.md).

## Layers

```
┌──────────────────────────────────────────────────────────────┐
│ Flutter UI (mobile/lib)                                       │
│ Riverpod state · GoRouter shell (Home, Search, Library)       │
│ Theme tokens in core/theme (docs/DESIGN.md)                   │
├──────────────────────────────────────────────────────────────┤
│ Dart services                                                 │
│ MediaStore channel · Drift database · just_audio + audio_service│
├───────────────────────────────┬──────────────────────────────┤
│ Kotlin (android/)             │ rust_core (flutter_rust_bridge v2)│
│ MethodChannel                 │ stateless: data in, results out│
│ isaikalam/media_store         │ search, ordering, queue rules │
│ ContentResolver.loadThumbnail │                               │
├───────────────────────────────┴──────────────────────────────┤
│ Android: MediaStore · Media3 ExoPlayer · MediaSession         │
└──────────────────────────────────────────────────────────────┘
```

## Who owns what

| Concern | Owner | Why |
|---|---|---|
| Finding audio files | Kotlin MethodChannel over MediaStore | The OS already indexes media; no abandoned plugins |
| Persistent data (tracks, playlists, favourites, history, settings) | Dart, Drift (SQLite) | One owner for storage; migrations tested in Dart |
| Live play queue and playback | just_audio + audio_service (ExoPlayer/Media3 + MediaSession) | Background playback, notification and lock-screen controls come for free |
| Ordered lists (sort, shuffle order, later smart shuffle) | `rust_core` | Pure, deterministic, unit-tested logic |
| Search (Tamil and transliterated) | `rust_core` | The signature feature; fast and testable without a phone |

Rust never holds app state. Dart passes the track list in and gets ids,
orders or search hits back. This removes the "three owners of the queue"
problem raised in the blueprint review: the player owns the live queue, Rust
only computes the order it should have.

## Data flow

1. **Scan.** Kotlin queries MediaStore and returns rows
   (`id, contentUri, title, artist, album, albumId, durationMs, mimeType, dateAdded`).
   Dart upserts them into Drift.
2. **Browse.** Screens read from Drift through Riverpod providers.
3. **Search.** Dart hands the track list to `rust_core` once to build a search
   index, then sends each query; Rust returns ranked track ids.
4. **Play.** Dart asks Rust for an order (as listed, sorted or shuffled with a
   seed), then gives just_audio a playlist of `content://` URIs in that order.
5. **Artwork.** `loadArtwork(id, sizePx)` returns thumbnail bytes from
   `ContentResolver.loadThumbnail` (API 29+), cached in memory and on disk.

On the desktop, `isaikalam-cli` replaces steps 1 and 2 with a folder scan, so
the same Rust logic can be exercised without a phone.

## rust_core module map

| Module | Role |
|---|---|
| `models` | `Track`, `Playlist`, id aliases. Mirrors MediaStore fields; durations in ms |
| `error` | `CoreError` with a stable `ErrorKind` and a message; no panics on expected failures |
| `library` | `MediaSource` trait; `ListSource` for rows from Dart; `FsSource` desktop scanner (feature `fs-scan`) |
| `playback` | Queue rules: entry ids, next/previous/jump, add, play-next, remove, move, repeat, seeded shuffle and un-shuffle |
| `search` | Tamil to Latin transliteration, phonetic keys, ranked matching |
| `bin/isaikalam-cli` | Desktop CLI over a music folder (feature `cli`) |

## Conventions

- Track id = MediaStore `_ID` as a string (the file path on desktop). Every queue
  entry has its own entry id, so a track can be queued twice.
- All durations are milliseconds. Dates are Unix seconds.
- Errors cross the FFI boundary as kind + message.
- No INTERNET permission in release builds; fonts and assets are bundled.

## Release pipeline (planned)

Tag `v*` → GitHub Actions builds signed split-per-ABI APKs with stable names
(`IsaiKalam-arm64-v8a.apk`, ...), writes `SHA256SUMS.txt` and publishes a GitHub
Release. The website's download button points at
`releases/latest/download/IsaiKalam-arm64-v8a.apk`, so it never needs editing.
Details in [ROADMAP.md](ROADMAP.md), Steps 8 and 9.
