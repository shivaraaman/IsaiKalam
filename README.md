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
| `rust_core` | Phase 0 prototype: recursive folder scan and a CLI track list. Queue, search and the full library model are Step 2. |
| Android app (`mobile/`) | Not started (Step 3: walking skeleton) |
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
cargo run -- --path "C:\Users\you\Music" --limit 5
```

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
