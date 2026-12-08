# IsaiKalam (இசைக்காலம்)

*Your music. Your device. Your space.*

IsaiKalam is an offline-first Android music player for the music already stored
on your phone. No account, no tracking, works offline. The music-domain logic
lives in a Rust core, the interface is Flutter, and playback runs on Android
Media3. It is built first for the Nothing Phone (3a) and will ship as a signed
APK on GitHub Releases (no Play Store).

## Status

Honest status, updated as each roadmap step passes its checks.

| Part | State |
|---|---|
| `rust_core` | Step 2 done: track and playlist model, typed errors, library sources (MediaStore rows or a folder scan with tag reading), play queue rules (repeat, seeded shuffle and un-shuffle), Tamil and transliterated search, `isaikalam-cli`. 95 tests pass, clippy is clean. Not yet connected to the app. |
| Android app (`mobile/`) | Not started (Step 3: walking skeleton). No audio playback exists yet. |
| Download website (`website/`) | Not started (Step 9) |
| Releases | None yet |

## Repository layout

```
IsaiKalam/
├── CLAUDE.md            working guide and decisions
├── README.md
├── LICENSE              MIT
├── CHANGELOG.md
├── docs/                ROADMAP.md  DESIGN.md  ARCHITECTURE.md  BLUEPRINT.md
├── rust_core/           Rust library crate + isaikalam-cli
├── mobile/              Flutter app, Android only for now (planned)
├── website/             static download site for GitHub Pages (planned)
└── .github/workflows/   CI, signed release, Pages (planned)
```

## Build the Rust core

Needs the [Rust toolchain](https://rustup.rs/).

```powershell
cd rust_core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --bin isaikalam-cli -- "C:\Users\you\Music" --limit 5
cargo run --bin isaikalam-cli -- "C:\Users\you\Music" --search mazhai --select 1
```

Try it without your own music: `cargo run --example make_demo_tones -- demo-music`
writes a few generated sine-tone WAV files (no copyrighted audio).

### Real CLI output (generated demo tones)

```text
> isaikalam-cli demo-music
IsaiKalam · இசைக்காலம்
Scanning demo-music
Found 4 tracks.

  1. Mazhai (demo tone) · IsaiKalam Demo · 0:03
  2. Nila (demo tone) · IsaiKalam Demo · 0:04
  3. Thendral (demo tone) · IsaiKalam Demo · 0:02
  4. மல்லி · Unknown artist · 0:02

> isaikalam-cli demo-music --search malai
...
Search "malai": 1 match.

  1. Mazhai (demo tone) · IsaiKalam Demo · 0:03

> isaikalam-cli demo-music -q மழை
...
Search "மழை": 1 match.

  1. Mazhai (demo tone) · IsaiKalam Demo · 0:03

> isaikalam-cli demo-music -q malli --select 1
...
Search "malli": 1 match.

  1. மல்லி · Unknown artist · 0:02

Selected track: மல்லி · Unknown artist
```

Search folds spelling variants together: "mazhai", "mazai" and "malai" all find
மழை, and "thendral", "tendral" and "thenral" all find தென்றல். The
trade-off is that different words can share a key (கடல் and காதல் both fold
to `katal`); an exact spelling still ranks first.

### What is in `rust_core`

| Module | What it does |
|---|---|
| `models` | `Track` (MediaStore fields, durations in ms) and `Playlist` |
| `error` | `CoreError` with a stable `ErrorKind` and a message |
| `library` | `MediaSource` trait, `ListSource` for MediaStore rows, `FsSource` folder scanner (lofty tags) |
| `playback` | `Queue`: entry ids, next/previous/jump, add, play-next, remove, move, repeat off/one/all, seeded shuffle and un-shuffle; `shuffled_indices` |
| `search` | `transliterate`, `phonetic_key`, `SearchIndex` with ranked results |

## Documents

- [docs/ROADMAP.md](docs/ROADMAP.md): steps from an empty folder to a downloadable app
- [docs/DESIGN.md](docs/DESIGN.md): the "Kungumam on Mai" design system
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): layers, data flow and module map
- [docs/BLUEPRINT.md](docs/BLUEPRINT.md): the original project blueprint (v1.0)

## Privacy

The app reads audio files on the device and nothing else. Release builds have no
INTERNET permission, so nothing leaves the phone.

## License

[MIT](LICENSE). No music, lyrics or album art is included in this repository;
tests and screenshots use generated tones.
