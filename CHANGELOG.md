# Changelog

All notable changes to IsaiKalam are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Repository layout (`rust_core/`, `docs/`), `.gitignore` for Rust, Flutter,
  Android, IDE files and signing keys, MIT license, README with honest status.
- Docs: roadmap, design system, architecture, original blueprint.
- `rust_core` Phase 0 prototype: recursive folder scan and a CLI track list.
- `rust_core` Step 2: `Track` and `Playlist` models; `CoreError` with stable
  error kinds; `MediaSource` with `ListSource` (MediaStore rows) and `FsSource`
  (folder scan with tag reading via lofty); play `Queue` with entry ids,
  repeat modes and seeded shuffle/un-shuffle; Tamil and transliterated search
  (`transliterate`, `phonetic_key`, ranked `SearchIndex`); `isaikalam-cli`
  with `--search`, `--limit` and `--select`; `make_demo_tones` example.
