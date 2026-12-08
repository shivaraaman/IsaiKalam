# IsaiKalam roadmap: from an empty folder to a downloadable app

Work top to bottom. Every step has tasks and a "Done when" check. Commit once
per step. Steps 2 and 4 can run in parallel once Step 3 has proved the stack.

## Step 0: Machine setup (once, Windows)

- [ ] Git for Windows and GitHub CLI: `winget install Git.Git GitHub.cli`, then `gh auth login`
- [ ] Flutter SDK (stable channel), added to PATH
- [ ] Android Studio: SDK Platform (latest), Build-Tools, Command-line Tools,
      NDK (side by side) for the Rust build; then `flutter doctor --android-licenses`
- [ ] JDK 17 (the one bundled with Android Studio is fine)
- [ ] Rust Android targets: `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`
- [ ] Phone: Developer options, USB debugging on, `flutter devices` lists it

Done when: `flutter doctor` shows no Android errors and the phone is listed.

## Step 1: Repo and documentation (planning)

- [ ] `git init`, `.gitignore` for Flutter, Android, Rust, IDE files and keystores
- [ ] LICENSE, README skeleton with honest status, CHANGELOG.md, docs/ARCHITECTURE.md
- [ ] Ask Shiva, then: `gh repo create IsaiKalam --public --source . --push`
- [ ] Repo Settings, Pages, Source: GitHub Actions

Done when: the repo is on GitHub with docs, and `ci.yml` (Step 8) runs green on an empty project.

## Step 2: Rust core

- [ ] `models`: `Track { id, uri, title, artist, album, album_id, duration_ms, mime_type, date_added }`, `Playlist`
- [ ] `library::scanner`: desktop scan with `walkdir`, behind a `MediaSource` trait so Android's MediaStore list feeds the same model
- [ ] `playback::queue`: entries with their own entry id; next, previous, jump, add, play-next, remove, move;
      repeat off/one/all; shuffle with an injected seed that keeps the original order for un-shuffle
- [ ] `search`: Tamil to Latin transliteration, phonetic key (zh/l, th/t, ee/i, w/v, doubled letters...), ranked matches
- [ ] `error.rs`: typed errors with a payload, no panics on expected failures
- [ ] `isaikalam-cli <dir>`: prints track count and a short list ("Selected track", not "Now playing", until audio exists)

Done when: `cargo test` covers empty, one-track and many-track queues, boundaries for each repeat mode,
seeded shuffle, and search cases like "mazhai" to "மழை"; clippy is clean; README shows real CLI output.

## Step 3: Walking skeleton (one evening, before any UI polish)

Prove every layer talks before building screens on top of it.
- [ ] `flutter create --org dev.shiva --project-name isaikalam --platforms android mobile`
- [ ] Kotlin MethodChannel `isaikalam/media_store`: `queryTracks()` returns maps
      (id, contentUri, title, artist, album, albumId, durationMs, mimeType, dateAdded);
      `loadArtwork(id, sizePx)` returns bytes (ContentResolver.loadThumbnail on API 29+)
- [ ] Permission request with permission_handler (audio on 33+, storage below)
- [ ] just_audio + audio_service: play one content:// track; notification and lock-screen controls appear
- [ ] flutter_rust_bridge v2 (`flutter_rust_bridge_codegen integrate`), one call into rust_core (e.g. search)

Done when: on the Nothing Phone the app lists real tracks, plays one with the screen off,
the notification controls work, and one Rust function returns a result in the app.

## Step 4: Design system and every screen

Build against docs/DESIGN.md. Start on mock data, switch to real data at the end.
- [ ] Fonts in `assets/fonts` (Anek Tamil, Figtree); `core/theme/`: tokens, typography, ThemeData
- [ ] GoRouter shell: Home, Search, Library tabs; mini player above the nav bar
- [ ] Home: greeting (English + Tamil), quick-pick grid, shelves (recently played, recently added, albums, artists, mixes)
- [ ] Search: browse tiles by mood/genre, live results (songs, albums, artists) using Rust search
- [ ] Library: chips (Playlists, Albums, Artists, Songs), sort, Liked Songs pinned
- [ ] Album, artist and playlist pages: tinted header, play + shuffle, track list
- [ ] Now Playing: artwork hero transition, tinted background, seek bar, shuffle/prev/play/next/repeat, like, queue, sleep timer
- [ ] Queue sheet (reorder, remove), track action sheet, create/rename playlist dialogs
- [ ] Onboarding and permission screens; Settings (rescan, sleep timer, accent choice, about/privacy)
- [ ] Empty, loading and error states for every list

Done when: every screen is reachable on the phone, `flutter analyze` is clean, widget tests cover
mini player, track row and Now Playing controls.

## Step 5: Reliable playback

- [ ] Audio focus, pause on headphones unplugged (becoming noisy), Bluetooth and headset buttons
- [ ] Playback survives leaving the app; behaviour on swipe-away decided and tested
- [ ] Deleted or unreadable files skip with a clear message instead of crashing
- [ ] Gapless where ExoPlayer supports it

Done when: the blueprint's Android MVP checklist passes on the Nothing Phone.

## Step 6: Persistence

- [ ] Drift tables: tracks, playlists, playlist_tracks, favourites, play_history, settings
- [ ] Playlists create, rename, delete, reorder; favourites; recently played
- [ ] Resume last queue and position on launch; rescan keeps playlists when files move

Done when: data survives restarts and a migration test passes.

## Step 7: Polish

- [ ] Dominant-colour gradients, artwork cache, haptics on key actions
- [ ] Accessibility: TalkBack labels, 48dp targets, text scaling to 200%, contrast as in DESIGN.md
- [ ] Performance: smooth scrolling on a 2,000-track library, no jank opening Now Playing
- [ ] Adaptive launcher icon and splash from the brand mark

Done when: a profile build shows no dropped frames on the main flows.

## Step 8: CI and signed release pipeline

1. Ask Shiva, then create the keystore outside the repo:
   `keytool -genkey -v -keystore %USERPROFILE%\keys\isaikalam-release.jks -keyalg RSA -keysize 2048 -validity 10000 -alias isaikalam`
2. `mobile/android/key.properties` (gitignored) and a release `signingConfig` in
   `app/build.gradle.kts` that reads it locally and from environment variables in CI.
3. GitHub secrets with `gh secret set`: ANDROID_KEYSTORE_BASE64, ANDROID_KEYSTORE_PASSWORD,
   ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD.
4. `.github/workflows/ci.yml` on push and PR: Rust fmt, clippy, test; Flutter analyze and test.
5. `.github/workflows/android-release.yml` on tags `v*`: Java 17, Flutter (pinned version),
   Rust with Android targets, decode keystore, `flutter build apk --release --split-per-abi`,
   rename to stable names (`IsaiKalam-arm64-v8a.apk`, `IsaiKalam-armeabi-v7a.apk`, `IsaiKalam-x86_64.apk`),
   write `SHA256SUMS.txt`, create the GitHub Release with generated notes.
6. Versioning: pubspec `version: 0.1.0+1`, tag `v0.1.0`, CHANGELOG entry.

Done when: pushing tag `v0.1.0` produces a release with signed APKs and checksums, and a newer
APK installs over an older one without uninstalling.

## Step 9: Download website (GitHub Pages)

- [ ] `website/`: plain HTML, CSS and JS in the same design system, no build step
- [ ] Sections: hero with real phone screenshots, features, privacy ("no account, no tracking, works offline"),
      install guide (allow "Install unknown apps", Play Protect notice, verify SHA-256), FAQ, footer with GitHub link
- [ ] Download button: `https://github.com/<owner>/IsaiKalam/releases/latest/download/IsaiKalam-arm64-v8a.apk`
      (works because asset names never change)
- [ ] Version, size and date from `https://api.github.com/repos/<owner>/IsaiKalam/releases/latest`,
      with a plain fallback when the API is rate-limited
- [ ] Obtainium link so users get updates straight from GitHub Releases
- [ ] `.github/workflows/pages.yml`: deploy `website/` on pushes to main that touch it
      (actions/upload-pages-artifact + actions/deploy-pages)
- [ ] Local preview: `cd website && npx serve .`

Done when: `https://<owner>.github.io/IsaiKalam/` loads on the phone, the button downloads the latest APK,
and Lighthouse scores 90+ for performance and accessibility.

## Step 10: Ship v0.1.0

- [ ] Full test pass on the Nothing Phone (3a): install, permission, browse, play, lock, control, resume
- [ ] Tag `v0.1.0`, check the release assets, download from the website on the phone and install
- [ ] Update README status and resume wording to exactly what works
