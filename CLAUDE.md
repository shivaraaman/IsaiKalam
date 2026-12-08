# IsaiKalam (இசைக்காலம்) — guide for Claude Code

Offline-first Android music player for music already stored on the phone.
Rust core for music-domain logic, Flutter UI, Android Media3 for playback.
Target device: Nothing Phone (3a). Distribution: signed APK on GitHub Releases,
downloaded from our own website on GitHub Pages. No Play Store.
Motto: "Your music. Your device. Your space."

Owner: Shiva. Final-year M.Tech (AI) student, strong in Rust, Solidity and
React/TypeScript, newer to Flutter, Kotlin and Gradle. When you do a
Flutter/Android/Gradle step for the first time, explain it in one or two lines.

## Status (9 Dec 2026)

- Planning is done: blueprint v1.0 is in docs/BLUEPRINT.md; the structured
  review is in the claude.ai Project "IsaiKalam".
- Step 1 (repo and docs) is done. Step 2 (rust_core: models, errors, library
  sources, queue, Tamil search, isaikalam-cli) is built and tested; see the
  README status table. No GitHub remote yet.
- Step 0 is not finished on this PC: GitHub CLI, Flutter, Android Studio
  (SDK, adb, NDK), JDK and the Rust Android targets were missing on 9 Dec 2026.
- Everything else below is planned until it builds and its tests pass.
- New direction: Spotify-level premium UI/UX with its own Tamil identity
  (docs/DESIGN.md), a download website, and a fully automated GitHub release
  pipeline (docs/ROADMAP.md).

## How to work here

- Follow docs/ROADMAP.md step by step. A step is finished when its
  "Done when" checks pass; then make one commit for it.
- Plan before multi-file work. Use subagents in parallel where parts are
  independent (rust_core, mobile UI, website, CI).
- Ask Shiva before you: create or push to the GitHub repo, set GitHub
  secrets, generate the release keystore, tag a release, or change a row in
  the decisions table.
- Never commit secrets: *.jks, *.keystore, key.properties, .env, tokens.
- Never claim a feature works until it is verified by tests,
  `flutter analyze`, a build or a run on the phone. Keep README status honest.
- No copyrighted music, lyrics or album art in the repo. Use generated tones
  or CC0 audio for tests and screenshots.
- Conventional Commits: feat:, fix:, docs:, test:, ci:, chore:, refactor:.

## Decisions

| Area | Decision | Status |
|---|---|---|
| UI | Flutter stable + Riverpod + GoRouter (StatefulShellRoute for tabs) | Chosen |
| Rust | `rust_core` crate; Dart bindings via flutter_rust_bridge v2 | Chosen |
| Runtime queue | just_audio + audio_service own the live queue (ExoPlayer/Media3 + MediaSession underneath). Rust builds ordered lists (sort, shuffle order, later smart shuffle) and does search. Fixes the "three owners" problem from the review | Recommended; confirm with Shiva before Step 3 |
| Media discovery | Own Kotlin MethodChannel over MediaStore (no abandoned plugins) | Chosen |
| Database | SQLite owned by Dart (Drift). Rust stays stateless: data in, results out | Chosen |
| IDs and units | Track id = MediaStore `_ID` as string; every queue entry has its own entry id (duplicates allowed); all durations in ms; errors carry kind + message | Chosen |
| Permissions | READ_MEDIA_AUDIO (API 33+), READ_EXTERNAL_STORAGE maxSdk 32, POST_NOTIFICATIONS, FOREGROUND_SERVICE, FOREGROUND_SERVICE_MEDIA_PLAYBACK, WAKE_LOCK. No INTERNET permission in release builds | Chosen |
| Package id | `dev.shiva.isaikalam` | Confirm with Shiva |
| License | MIT | Confirm with Shiva |
| Signature feature | Tamil and transliterated search: "mazhai" finds "மழை", "malli" finds "மல்லி" | Chosen |

## Repo layout (target)

```
IsaiKalam/
├── CLAUDE.md
├── README.md            what it is, screenshots, install, build, honest status
├── LICENSE
├── CHANGELOG.md
├── docs/                ROADMAP.md  DESIGN.md  ARCHITECTURE.md  RELEASING.md  BLUEPRINT.md
├── rust_core/           lib crate + `isaikalam-cli` binary
├── mobile/              Flutter app (Android only for now)
├── website/             static download site, deployed to GitHub Pages
└── .github/workflows/   ci.yml  android-release.yml  pages.yml
```

## Commands

```
# Rust
cd rust_core && cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
cargo run --bin isaikalam-cli -- "C:\Users\shiva\Music"

# Flutter
cd mobile && flutter pub get && flutter analyze && flutter test
flutter run                                   # phone connected over USB
flutter build apk --release --split-per-abi

# Website (local preview)
cd website && npx serve .                     # or: python -m http.server 8080
```

## Environment

- Dev machine: Windows laptop (HP Victus). Rust is installed.
  Still needed: Flutter SDK, Android Studio (SDK, cmdline-tools, NDK), JDK 17,
  Git for Windows, GitHub CLI. Run `flutter doctor` first.
- Test device: Nothing Phone (3a) with USB debugging on.
- Release keystore lives outside the repo, e.g.
  `%USERPROFILE%\keys\isaikalam-release.jks`, and must be backed up:
  losing it means existing installs can never be updated.

## Design system (summary; full spec in docs/DESIGN.md)

"Kungumam on Mai": dark-first, premium, album art is the hero.
- Colours: bg #0B0908 (Mai, warm kohl black), surfaces #141110 / #1C1816 /
  #26201E / #312A27, text #F7F1E6 (Malli, jasmine ivory) / #BDB2A6 / #8C8178,
  one accent #FF4B2B (Kungumam, vermilion) with #0B0908 icons on it,
  support #1FB5AC (Mayil, peacock), highlight #E2B04A (Zari, temple gold).
- Type: Anek Tamil (display + all Tamil script), Figtree (UI and body).
  Bundle both as assets (SIL OFL). Tabular figures for time codes.
- Layout: bottom nav (Home, Search, Library) + mini player above it;
  full-screen Now Playing tinted by the artwork's dominant colour.
- Put every token in `mobile/lib/core/theme/` and never hard-code colours or
  sizes in widgets.
