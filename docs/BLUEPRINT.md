# IsaiKalam --- Project Architecture & Development Blueprint

**Document version:** 1.0\
**Last updated:** 30 November 2026\
**Project type:** Offline-first Android music player with a Rust-powered
core\
**Initial target device:** Nothing Phone (3a)\
**Distribution target:** GitHub Releases (APK sideloading; no Play Store
release planned)

------------------------------------------------------------------------

## 1. Executive summary

**IsaiKalam (இசைக்காலம்)** is a personal, local-first music player
intended to fill the gap on Android devices that do not provide a
built-in music player. The first target is the Nothing Phone (3a).

The app is designed to play music files already stored on the user's
device. It should work offline, avoid mandatory accounts and cloud
services, and keep the user's music library and listening data
on-device.

The key engineering idea is to use **Rust for the reusable music-domain
core**---library indexing, metadata handling, queue logic, playlists,
playback state and future smart-shuffle logic---while using a mobile
framework and Android platform APIs for the user interface and
operating-system integration.

The project is deliberately split into two deliverables:

1.  **Rust core prototype:** a small command-line program that scans a
    local music folder, lists discovered tracks and can optionally play
    a selected file. This is the quickest portfolio milestone and can be
    developed independently of Android.
2.  **Full Android application:** a polished Flutter-based interface
    connected to the Rust core, with Android-native media integration
    for background playback, notification controls, lock-screen controls
    and audio focus.

> **Status clarification:** The earlier project discussions defined the
> concept, proposed architecture, stack and implementation plan. They
> did not establish that the CLI prototype or Android app has already
> been implemented. Treat the modules below as planned until they are
> present in the GitHub repository and verified by tests or a working
> build.

------------------------------------------------------------------------

## 2. Product vision and principles

### Vision

Build a clean, dependable music player that makes listening to locally
stored music simple and enjoyable.

### Product principles

-   **Local-first:** users can play their own files without signing in.
-   **Offline by default:** core playback and library features do not
    require an internet connection.
-   **Privacy-conscious:** no advertising SDK, behavioural tracking or
    unnecessary data collection.
-   **Lightweight:** avoid unnecessary services and background work.
-   **Reliable playback:** handle interruptions, audio focus changes,
    headset controls and app lifecycle events.
-   **Good user experience:** fast library browsing, clear playback
    controls and a polished Now Playing screen.
-   **Rust where it adds value:** use Rust for portable domain logic and
    performance-sensitive processing, not merely to claim that the
    entire app is written in Rust.

### Initial non-goals

The first release is not intended to be: - A music streaming service. -
A cloud music locker. - A social music platform. - A Spotify replacement
with licensed online catalogues. - An AI recommendation product. - A
full desktop/iOS product.

These can be reconsidered only after the Android local-player experience
is stable.

------------------------------------------------------------------------

## 3. Target users and use cases

### Primary user

An Android user who has MP3, FLAC, WAV or other supported audio files
stored locally and wants a dedicated music player.

### Main use cases

1.  Open IsaiKalam and grant access to audio files.
2.  Scan and index the device's music library.
3.  Browse songs, albums, artists and (later) folders.
4.  Search the local library.
5.  Play, pause, seek, skip and return to the previous track.
6.  Continue playback when the app is in the background or the screen is
    locked.
7.  Control playback from the notification, lock screen, Bluetooth
    headset or supported external media controls.
8.  Create playlists and mark favourite tracks.
9.  Resume the previous queue or recently played track.

------------------------------------------------------------------------

## 4. Scope and feature roadmap

### Phase 0 --- Rust command-line proof of concept

**Purpose:** prove that the core can discover local audio files,
represent tracks as Rust data structures and produce a useful output.

Minimum demo:

``` text
========================================
          IsaiKalam Music Engine
========================================

Scanning music library...
Found 17 audio files.

Library preview:
1. Vaseegara
2. New York Nagaram
3. Munbe Vaa

Ready.
```

The count and track names above are illustrative. Actual output must
come from the files present in the scanned directory.

Optional playback milestone:

``` text
Now Playing: Vaseegara
```

The program should only print "Now Playing" after a track has actually
been selected and the playback backend has accepted it. If audio
playback is not implemented yet, label the output "Selected track"
rather than implying that audio is playing.

**Deliverables** - Cargo project with a modular Rust source tree. -
Configurable music-folder path. - Recursive audio-file discovery. - A
`Song`/`Track` model. - Supported-extension filtering. - Clear error
handling for inaccessible folders and files. - Unit tests for scanner
and queue logic. - README with setup and sample output.

**Time estimate:** 3--4 focused hours for a basic scanner-only demo,
assuming Rust tooling is installed and the developer is comfortable with
basic Cargo commands. Adding and debugging real audio playback may take
additional time, depending on the operating system and audio backend.

### Phase 1 --- Rust core MVP

**Features** - Audio file discovery. - Metadata extraction (title,
artist, album, duration where available). - Track collection and
sorting. - In-memory playback queue. - Play-next, next, previous and
queue removal logic. - Shuffle and repeat modes. - Structured errors and
logging. - Unit tests.

**Deliverable:** a reusable Rust library crate that can be called by a
CLI today and a mobile bridge later.

**Estimated duration:** 1--2 weeks part-time for a learner; longer if
audio-format edge cases or unfamiliar Rust concepts require extra study.

### Phase 2 --- Android app foundation

**Features** - Flutter app shell and navigation. - Permission flow for
audio access. - Library screen and song list. - Now Playing screen. -
Search. - Rust bridge integration. - Local persistence for library and
playlists.

**Deliverable:** Android debug APK that can browse the indexed library
and initiate playback.

**Estimated duration:** 2--3 weeks.

### Phase 3 --- Reliable Android playback

**Features** - Background playback. - Foreground media playback
service. - Android MediaSession integration. - Notification and
lock-screen controls. - Audio focus and interruption handling. -
Bluetooth/headset media-button support. - Playback restoration after app
UI is closed. - Queue persistence and recovery.

**Deliverable:** usable Android music player with reliable background
playback.

**Estimated duration:** 2--4 weeks. This phase is technically important
and should not be treated as a cosmetic add-on.

### Phase 4 --- Product polish

**Features** - Albums and artist views. - Favourites and playlists. -
Album artwork caching. - Empty, loading and error states. - Theme and
accessibility refinements. - Performance testing on a real device. - APK
signing and GitHub release workflow.

**Estimated duration:** 2--3 weeks.

### Phase 5 --- Advanced features (after MVP)

Potential additions: - Better shuffle using listening history. - BPM or
audio-feature analysis. - Mood/activity-based queues. - Synchronized
lyrics, where legally and technically supported. - Gapless playback and
crossfade, if the selected playback architecture supports them. -
Backup/export of playlists. - Additional audio formats and metadata
handling.

These are future enhancements, not MVP commitments.

### Overall duration estimate

  Milestone                       Estimated focused effort
  ----------------------------- --------------------------
  CLI scanner demo                              3--4 hours
  Rust core MVP                                 1--2 weeks
  Flutter app foundation                        2--3 weeks
  Android background playback                   2--4 weeks
  Polish, testing and release                   2--3 weeks
  **Full MVP Android app**           **About 7--12 weeks**

These are planning estimates for one developer learning and implementing
the stack, not guaranteed deadlines. The timeline depends on weekly
availability, Android experience, device testing and how much polish is
expected. A feature-rich, highly polished player can take several
additional months.

------------------------------------------------------------------------

## 5. Recommended technology stack

  -----------------------------------------------------------------------
  Layer                   Recommended technology  Responsibility
  ----------------------- ----------------------- -----------------------
  Mobile UI               Flutter + Dart          Screens, navigation,
                                                  animations and user
                                                  interaction

  State management        Riverpod                UI state and dependency
                                                  management

  Navigation              GoRouter                Screen routing

  Rust core               Rust                    Portable music-domain
                                                  logic

  Flutter--Rust bridge    `flutter_rust_bridge`   Typed communication
                                                  between Dart and Rust

  Metadata / media        `symphonia` (where      Audio probing,
  inspection              supported by required   decoding/metadata
                          formats)                workflows

  CLI file traversal      `walkdir`               Recursive directory
                                                  scanning in the desktop
                                                  prototype

  Android file discovery  Android `MediaStore`    Discover device media
                          through a platform      using Android's
                          integration             supported media APIs

  Android playback        AndroidX Media3 /       Robust Android playback
                          ExoPlayer and           and system media
                          MediaSession            integration

  Local persistence       SQLite; Drift on        Library index,
                          Flutter side if desired playlists, favourites
                                                  and history

  Logging                 Rust `tracing` plus     Diagnostics
                          Flutter logging         

  Tests                   Rust unit/integration   Correctness and
                          tests; Flutter tests    regression protection

  Build/release           Cargo, Flutter, Android Build APK and publish
                          Gradle, GitHub Actions  GitHub Releases
  -----------------------------------------------------------------------

### Important audio architecture decision

The earlier brainstorming mentioned `rodio`, `cpal` and `symphonia`
together. They are not interchangeable:

-   `symphonia` is a media-format probing/decoding library.
-   `rodio` is a convenient Rust audio playback library for supported
    desktop environments.
-   `cpal` provides cross-platform audio I/O.

For the **desktop CLI prototype**, `rodio` can be evaluated for
straightforward playback, subject to platform and version compatibility.

For the **Android product**, prefer Android's established media
stack---Media3/ExoPlayer with a `MediaSessionService`---for background
playback, audio focus, notification controls and lock-screen
integration. Keep Rust responsible for portable music logic and connect
the app to Android playback through a deliberate interface. Do not
assume that a desktop `rodio` prototype automatically becomes a reliable
Android background player.

This avoids spending the project timeline rebuilding Android media
lifecycle behaviour unnecessarily.

------------------------------------------------------------------------

## 6. High-level architecture

### Full Android architecture

``` text
┌──────────────────────────────────────────────────────┐
│                    Flutter UI                        │
│ Home • Library • Search • Playlists • Now Playing    │
└──────────────────────────┬───────────────────────────┘
                           │ Dart application services
                           ▼
┌──────────────────────────────────────────────────────┐
│              Flutter state / repositories            │
│ Riverpod • navigation • UI state • local DB access   │
└──────────────────────────┬───────────────────────────┘
                           │ typed FFI bridge
                           ▼
┌──────────────────────────────────────────────────────┐
│                    Rust Core                         │
│                                                      │
│  Library domain       Metadata / track models        │
│  Queue manager        Playlist domain                │
│  Search helpers       Shuffle / repeat logic         │
│  Playback state       Validation / error types       │
└──────────────────────────┬───────────────────────────┘
                           │ platform-facing commands /
                           │ track identifiers and state
                           ▼
┌──────────────────────────────────────────────────────┐
│              Android platform integration            │
│ MediaStore • Media3 • MediaSessionService            │
│ Audio focus • Notifications • Headset controls        │
└──────────────────────────┬───────────────────────────┘
                           ▼
┌──────────────────────────────────────────────────────┐
│             Device audio and media storage            │
│ Local audio files • Android audio output • artwork    │
└──────────────────────────────────────────────────────┘
```

### Responsibility boundaries

**Flutter** - Renders the user interface. - Handles navigation and user
input. - Displays library and playback state. - Requests permission
through the Android integration. - Does not duplicate Rust queue rules.

**Rust** - Defines track and playlist domain models. - Implements queue
transitions and repeat/shuffle rules. - Normalizes metadata into a
consistent model. - Provides search/filter helpers where useful. -
Exposes stable APIs to the Flutter layer. - Does not need to own Android
notification or service lifecycle code.

**Android native integration** - Queries `MediaStore` for on-device
audio. - Owns the Android media playback service and `MediaSession`. -
Handles audio focus, noisy-audio events and system media controls. -
Provides the platform-specific bridge to Flutter/Rust as required.

**SQLite** - Persists indexed track metadata and app-owned data. -
Stores playlists, favourites, play history and user settings. - Stores
stable media identifiers/URIs rather than assuming every file has a
permanent raw filesystem path.

------------------------------------------------------------------------

## 7. Rust core module design

Suggested initial library layout:

``` text
isaikalam/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── docs/
│   ├── ARCHITECTURE.md
│   └── ROADMAP.md
├── src/
│   ├── main.rs              # CLI entry point for prototype
│   ├── lib.rs               # Public Rust library API
│   ├── models/
│   │   ├── mod.rs
│   │   ├── track.rs
│   │   └── playlist.rs
│   ├── library/
│   │   ├── mod.rs
│   │   ├── scanner.rs
│   │   └── index.rs
│   ├── metadata/
│   │   ├── mod.rs
│   │   └── extractor.rs
│   ├── playback/
│   │   ├── mod.rs
│   │   ├── queue.rs
│   │   ├── state.rs
│   │   └── controls.rs
│   ├── shuffle/
│   │   ├── mod.rs
│   │   └── strategy.rs
│   └── error.rs
└── tests/
    ├── scanner_tests.rs
    └── queue_tests.rs
```

For a very short first session, begin with only `main.rs`, `models.rs`
and `scanner.rs`. Introduce the remaining modules when there is real
functionality to place in them.

### Core data model (illustrative)

``` rust
#[derive(Debug, Clone)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_seconds: Option<u64>,
    pub uri: String,
}
```

Use an Android content URI or a stable application-level identifier for
Android media. A desktop CLI can use a filesystem path. Avoid designing
the entire app around a single absolute path format.

### Scanner responsibilities

1.  Receive a root folder or a list of Android media records.
2.  Discover supported audio files.
3.  Ignore directories and unsupported files.
4.  Handle unreadable files without crashing the entire scan.
5.  Extract metadata when available.
6.  Return a collection of track records and scan diagnostics.

The desktop CLI can use `walkdir`. On Android, use `MediaStore` rather
than assuming that unrestricted filesystem traversal is available.
Android scoped-storage rules and permission behaviour vary by OS
version.

### Queue manager responsibilities

-   Hold an ordered collection of track IDs.
-   Track the current item.
-   Move next and previous safely.
-   Support repeat-off, repeat-one and repeat-all.
-   Support shuffle without losing the original queue order if that is a
    product requirement.
-   Handle empty queues and removed tracks.
-   Emit or return state changes for the UI.

A queue manager is a strong Rust learning module because it exercises
ownership, borrowing, enums, error handling and deterministic testing.

### Playback state

A useful initial state model:

``` rust
pub enum PlaybackStatus {
    Idle,
    Loading,
    Playing,
    Paused,
    Completed,
    Error,
}
```

Keep the playback state machine separate from the platform audio output.
Rust can define the domain state; Android Media3 reports actual platform
playback events.

------------------------------------------------------------------------

## 8. Android media and permission design

### Media discovery

On Android, use `MediaStore.Audio` queries through the native/platform
layer to discover indexed audio. This is more aligned with Android's
media model than recursively walking `/storage/emulated/0` from Rust.

The app should: - Request only the permissions needed for its supported
Android versions. - Explain why audio access is needed. - Handle
permission denial gracefully. - Handle files being moved or deleted
after indexing. - Refresh or rescan the library when appropriate.

### Playback and background operation

Use a media playback service based on AndroidX Media3. It should: - Own
the player while playback continues in the background. - Publish a
`MediaSession`. - Expose playback controls to system UI. - Manage audio
focus and interruptions. - Respond to headset/Bluetooth controls. - Stop
or pause appropriately when required by the system.

The Flutter screen is a controller and display; it should not be the
sole owner of the audio playback lifecycle.

### Permissions to review during implementation

Permission declarations depend on the Android target SDK and the exact
implementation. Likely areas include: - `READ_MEDIA_AUDIO` for
applicable Android versions. - `FOREGROUND_SERVICE` and the
media-playback foreground-service permission where required. -
`POST_NOTIFICATIONS` on Android versions where runtime notification
permission applies. - `WAKE_LOCK` only if the implementation has a
justified need for it.

Do not blindly copy a permission list into the manifest. Verify current
Android documentation and test on the target device and OS version.

------------------------------------------------------------------------

## 9. UI and user experience plan

### Main screens

**1. Home** - Recently played tracks. - Recently added tracks. - Quick
access to favourites and playlists. - A compact Now Playing bar.

**2. Library** - Songs. - Albums. - Artists. - Folders (optional,
depending on data source and permissions).

**3. Search** - Search by title, artist and album. - Fast local
results. - Clear empty and no-results states.

**4. Now Playing** - Album artwork. - Track title and artist. -
Play/pause, next and previous. - Seek bar and elapsed/remaining time. -
Queue access. - Favourite action.

**5. Playlists** - Create, rename and delete playlists. -
Add/remove/reorder tracks.

**6. Settings** - Theme. - Library rescan. - Supported formats/about. -
Privacy and app information.

### Visual direction

The initial design direction is minimalist and inspired by the
restrained monochrome character of Nothing OS, without copying its
proprietary assets or branding.

Possible design choices: - Dark and light themes. - Strong typography
and clear spacing. - Monochrome surfaces with a restrained accent
colour. - Subtle motion rather than excessive animation. - Large,
accessible playback controls. - Clear contrast and touch targets.

The design should remain usable before decorative animation is added.

------------------------------------------------------------------------

## 10. Local data model

A first SQLite schema can evolve from these entities:

### `tracks`

-   `id`
-   `media_uri` or stable media identifier
-   `title`
-   `artist`
-   `album`
-   `duration_ms`
-   `mime_type`
-   `date_added`
-   `last_scanned_at`

### `playlists`

-   `id`
-   `name`
-   `created_at`
-   `updated_at`

### `playlist_tracks`

-   `playlist_id`
-   `track_id`
-   `position`

### `favourites`

-   `track_id`
-   `created_at`

### `play_history`

-   `id`
-   `track_id`
-   `played_at`
-   `completion_position_ms` (optional)

### Data principles

-   Treat the device media library as the source of truth for audio
    files.
-   Treat app-created playlists and favourites as app-owned data.
-   Handle stale media references.
-   Do not store audio files in the database.
-   Avoid collecting personal listening data outside the device.

------------------------------------------------------------------------

## 11. Rust concepts demonstrated by the project

  -----------------------------------------------------------------------
  Rust concept                        IsaiKalam application
  ----------------------------------- -----------------------------------
  Ownership and borrowing             Managing track collections and
                                      queue operations

  Structs and enums                   Track, playlist, repeat mode and
                                      playback state

  Pattern matching                    Queue transitions and error/state
                                      handling

  `Result` and `Option`               File access, missing metadata and
                                      invalid media

  Traits                              Pluggable scanner or metadata
                                      interfaces, where justified

  Iterators                           Filtering, sorting and transforming
                                      track collections

  Modules and crates                  Separation of library, metadata and
                                      queue logic

  Concurrency                         Background indexing or independent
                                      processing when needed

  Channels                            Passing commands/events between
                                      worker tasks if the design requires
                                      it

  Testing                             Verifying queue rules, scanner
                                      behaviour and error cases

  FFI                                 Exposing a safe, stable Rust API to
                                      Flutter
  -----------------------------------------------------------------------

Do not add `Arc<Mutex<_>>`, threads or async merely to demonstrate them.
Add concurrency when there is a clear workload and ownership design. A
correct, well-tested synchronous queue manager is better than
unnecessary concurrency.

------------------------------------------------------------------------

## 12. Development workflow

### Prerequisites

-   Rust toolchain and Cargo.
-   Git and GitHub account.
-   Flutter SDK and Dart (for Android phase).
-   Android Studio or Android SDK command-line tools.
-   A physical Android device or emulator.
-   A small collection of legally obtained local audio test files.

### CLI prototype workflow

``` bash
cargo new isaikalam
cd isaikalam
cargo run
```

As modules are added:

``` bash
cargo fmt
cargo check
cargo test
cargo clippy --all-targets --all-features
cargo run
```

### Flutter/Android workflow

Typical development commands:

``` bash
flutter doctor
flutter pub get
flutter run
flutter test
flutter build apk --debug
```

Exact commands may change with the chosen bridge setup and build
configuration. Follow the versions pinned by the project.

### Git workflow

Use small, meaningful commits, for example: -
`chore: initialize Rust project` - `feat: add local audio scanner` -
`feat: add track model` - `feat: implement playback queue` -
`test: cover queue navigation` -
`docs: add architecture and setup guide`

------------------------------------------------------------------------

## 13. Repository and release plan

Suggested monorepo once the mobile app begins:

``` text
IsaiKalam/
├── rust_core/
│   ├── Cargo.toml
│   └── src/
├── mobile/
│   ├── lib/
│   ├── android/
│   ├── test/
│   └── pubspec.yaml
├── docs/
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   └── TESTING.md
├── .github/
│   └── workflows/
│       └── android-release.yml
├── .gitignore
└── README.md
```

The initial CLI-only repository can be simpler. Do not create empty
folders for every future feature.

### GitHub release process

1.  Run formatting, linting and tests.
2.  Build a release APK.
3.  Test installation and playback on the Nothing Phone (3a).
4.  Verify permissions, background playback and notification controls.
5.  Sign the release APK with a securely managed release key.
6.  Create a version tag such as `v0.1.0`.
7.  Attach the APK and release notes to GitHub Releases.
8.  Publish checksums if useful.

Never commit keystores, passwords, signing credentials or private keys
to GitHub. Keep the signing key backed up securely. A sideloaded APK may
show Android's installation warning; users must explicitly allow
installation from the source they use.

------------------------------------------------------------------------

## 14. Testing and acceptance criteria

### CLI prototype acceptance criteria

-   Runs with `cargo run`.
-   Accepts a configured music directory.
-   Finds supported audio files recursively.
-   Does not crash when a folder or individual file is inaccessible.
-   Reports the number of discovered files accurately.
-   Prints a small list of discovered tracks.
-   Has tests for extension filtering and empty/unreadable directories.

### Rust core acceptance criteria

-   Queue operations work for empty, one-track and multi-track queues.
-   Next/previous behaviour is correct at queue boundaries.
-   Repeat modes behave as specified.
-   Shuffle can be tested deterministically using an injected seed or
    strategy.
-   Missing metadata is represented safely.
-   Public APIs return useful errors rather than panicking on expected
    failures.

### Android MVP acceptance criteria

-   Installs on the target Nothing Phone (3a).
-   Requests and handles media permission correctly.
-   Lists locally indexed audio.
-   Plays supported files.
-   Continues playing with the UI in the background.
-   Shows working notification and lock-screen controls.
-   Handles pause/resume, next/previous and audio interruptions.
-   Recovers gracefully from deleted or inaccessible files.
-   Does not require network access for core local playback.

------------------------------------------------------------------------

## 15. Main risks and mitigations

  -----------------------------------------------------------------------
  Risk                    Why it matters          Mitigation
  ----------------------- ----------------------- -----------------------
  Android scoped storage  Direct filesystem       Use MediaStore and
                          scanning may fail or be supported Android APIs
                          restricted              

  Background playback     Playback must outlive   Use Media3 service and
  lifecycle               the Flutter screen      MediaSession

  Audio format support    Not every decoder       Define a tested format
                          supports every          matrix and probe files
                          format/container        

  Rust/Flutter bridge     FFI types and async     Keep the Rust API small
  complexity              boundaries can slow     and use generated
                          integration             bridge bindings

  Duplicate or stale      Files can move, change  Use stable media
  library entries         or disappear            IDs/URIs and rescan
                                                  logic

  Scope creep             Advanced features can   Ship the scanner and
                          delay a working player  playback MVP first

  Device-specific         Audio focus and         Test on the actual
  behaviour               notifications vary by   target phone and at
                          Android version         least one other Android
                                                  environment
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 16. Immediate action plan

The best starting point is the smallest verifiable deliverable, not the
full mobile architecture.

### First 3--4 hours

1.  Create the Cargo project.
2.  Define a `Track` struct.
3.  Implement a scanner for a test music directory.
4.  Filter supported audio extensions.
5.  Print the discovered count and track list.
6.  Add basic error handling.
7.  Run `cargo fmt`, `cargo check` and `cargo test`.
8.  Commit the working prototype.

### Next Rust milestones

1.  Extract metadata.
2.  Implement and test the queue manager.
3.  Add repeat and shuffle modes.
4.  Add a playback adapter for the CLI prototype if useful.
5.  Refactor the core into a library crate with a stable public API.
6.  Document the API and architecture.

### Then build the Android app

1.  Create the Flutter app shell.
2.  Implement Android media discovery.
3.  Define the Flutter--Rust bridge API.
4.  Display tracks from the Rust core.
5.  Integrate Android Media3 playback.
6.  Add background playback and system controls.
7.  Persist playlists and favourites.
8.  Polish, test and publish the APK.

------------------------------------------------------------------------

## 17. Resume and interview positioning

Until features are implemented and tested, describe them as planned
work---not completed achievements.

### Accurate wording for the initial prototype

**IsaiKalam --- Rust-based Local Music Engine (Prototype)**

-   Building a modular Rust prototype for indexing and managing locally
    stored audio files.
-   Designing reusable track models and queue-management logic with
    explicit error handling.
-   Planning Android integration through Flutter and a typed Rust
    bridge, with native Android media services for background playback.

After the corresponding features are implemented, update the bullets to
state exactly what works. Do not claim background playback, audio
decoding, concurrency, metadata extraction or a completed Android app
until those features have been verified.

### Good interview discussion topics

-   Why Rust is used for domain logic rather than the whole UI.
-   How the `Track` model represents missing metadata.
-   How queue navigation handles empty queues and boundaries.
-   Why Android `MediaStore` is preferable to unrestricted path
    scanning.
-   Why Media3/MediaSession is used for background playback.
-   How the Rust API is exposed safely to Dart.
-   Which tests prove queue and scanner correctness.

------------------------------------------------------------------------

## 18. Decisions to keep explicit

  -----------------------------------------------------------------------
  Decision                Current direction       Status
  ----------------------- ----------------------- -----------------------
  Product name            IsaiKalam               Chosen

  Initial platform        Android                 Chosen

  Initial target device   Nothing Phone (3a)      Chosen

  Distribution            GitHub Releases / APK   Chosen
                          sideload                

  Product model           Offline-first local     Chosen
                          music player            

  UI framework            Flutter                 Recommended

  Rust integration        `flutter_rust_bridge`   Recommended; validate
                                                  versions during setup

  Android playback        Media3 +                Recommended
                          MediaSessionService     

  Android media discovery MediaStore              Recommended

  Database                SQLite / Drift          Recommended

  Smart shuffle           Future enhancement      Not MVP

  Cloud account /         Out of initial scope    Deferred
  streaming                                       

  Full app implementation Not confirmed in        To be built and
                          project history         verified
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 19. Definition of success

The first meaningful success is a tested Rust core that can scan a music
directory, model tracks and manage a playback queue.

The Android MVP is successful when a user can install the APK on the
Nothing Phone (3a), grant media access, browse local music, play a
track, lock the phone and continue controlling playback from Android's
system media controls.

The long-term success of IsaiKalam is not the number of features. It is
a reliable, lightweight and privacy-conscious local music player with a
clean Rust core and a maintainable Android architecture.

------------------------------------------------------------------------

**Project motto:** *Your music. Your device. Your space.*
