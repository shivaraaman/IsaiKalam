# IsaiKalam design system: "Kungumam on Mai"

A premium, Spotify-level dark interface with its own identity drawn from Tamil
craft: mai (kohl) black grounds, malli (jasmine) ivory text, kungumam
(vermilion) as the single signature accent, with mayil (peacock) and zari
(temple gold) as small supporting colours. Album art supplies everything else.

## Principles

1. Album art is the hero. Chrome stays quiet so covers glow.
2. One accent. Kungumam marks play, active state and progress, never decoration.
3. Bilingual by default. Tamil script looks as good as English everywhere.
4. Big confident type, a strict 4-point spacing rhythm, 48dp touch targets.
5. Motion explains where things come from (sheet rises from the mini player,
   artwork flies into Now Playing). Honour reduce-motion.

## Colour tokens (dark, default)

| Token | Hex | Use |
|---|---|---|
| bg | #0B0908 | App background (Mai) |
| surface1 | #141110 | Bottom nav, sheets, mini player |
| surface2 | #1C1816 | Cards, tiles, quick picks |
| surface3 | #26201E | Pressed and hover, chips |
| surface4 | #312A27 | Selected rows, strong dividers |
| outline | #3A322F | Borders, unplayed seek track |
| textPrimary | #F7F1E6 | Titles and body (Malli) |
| textSecondary | #BDB2A6 | Artists, metadata |
| textTertiary | #8C8178 | Captions, time codes |
| textDisabled | #5E5550 | Disabled |
| accent | #FF4B2B | Kungumam: play button, progress, active tab, liked heart |
| accentHover | #FF6A4D | Hover and focus ring |
| accentPressed | #E23A1C | Pressed |
| onAccent | #0B0908 | Icons and text on accent |
| support | #1FB5AC | Mayil: now-playing bars, "offline" badge, success |
| highlight | #E2B04A | Zari: lossless or Hi-Res badge, premium details |
| error | #F2545B | Errors |

Measured contrast on bg: textPrimary 17.7:1, textSecondary 9.5:1,
textTertiary 5.2:1, accent 6:1 (onAccent on accent also 6:1).

Light theme "Malli day" (later): bg #FBF7F0, surfaces #FFFFFF and #F3ECE2,
text #1A1412 and #5C524B, accent #E23A1C.

Artwork tint: take the cover's dominant colour, clamp it to 30 to 35% lightness,
and run a vertical gradient from it into bg at about 65% of the screen height.
Use it on Now Playing and album, artist and playlist headers. When there is no
artwork, derive a stable hue from the album name.

## Typography

| Role | Font | Size / line (sp) | Weight | Tracking |
|---|---|---|---|---|
| Display | Anek Tamil | 32 / 36 | 800 | -0.02em |
| Headline | Anek Tamil | 24 / 28 | 700 | -0.01em |
| Title L | Figtree | 20 / 24 | 700 | 0 |
| Title M | Figtree | 16 / 22 | 700 | 0 |
| Body | Figtree | 15 / 21 | 500 | 0 |
| Body S | Figtree | 13 / 18 | 500 | 0 |
| Label | Figtree | 12 / 16 | 600 | 0.01em |
| Caption | Figtree | 11 / 14 | 500 | 0.02em |

- Tamil script anywhere: `fontFamilyFallback: ['AnekTamil']` and two extra
  points of line height.
- Time codes and counts use tabular figures.
- Both families are SIL Open Font License; bundle the TTFs (the app has no
  internet permission, so never fetch fonts at runtime).

## Space, shape, elevation

- Spacing: 4, 8, 12, 16, 24, 32, 48. Screen gutter 16. Shelf gap 12.
- Radius: 4 for small artwork, 8 for cards and tiles, 12 for dialogs,
  24 for bottom-sheet tops, full for buttons and chips.
- Elevation by surface steps, not shadows. The one shadow: Now Playing artwork,
  0 24 48 at 50% black.

## Motion

- Standard: 200ms, cubic-bezier(0.2, 0, 0, 1). Sheets and Now Playing: 320ms.
- Mini player to Now Playing: shared-element artwork hero plus a sheet rise.
- Play and pause morph (AnimatedIcon). Now-playing rows show three animated
  bars in Mayil.
- No looping decoration. Reduce-motion swaps transitions for fades.

## Components

- Bottom nav: 64dp, surface1, three tabs (Home, Search, Library), rounded
  Material Symbols, filled plus textPrimary when active, outline plus
  textTertiary when not.
- Mini player: 56dp, surface2 tinted 12% with artwork colour, radius 8, 8dp
  margins; 40dp art, title (Body, 600) and artist (Body S); heart and
  play/pause; 2dp progress line in accent along the bottom edge.
- Play button: 56dp circle accent, onAccent icon; 64dp on Now Playing.
- Shuffle play: pill, surface3, shuffle icon in support when on.
- Track row: 64dp; 48dp art radius 4; title one line, artist and duration in
  textSecondary; trailing more button. The playing row's title turns accent.
- Quick-pick tile: two-column grid, 56dp tall, art flush left, Label 700.
- Shelf card: 148dp art, radius 8, title two lines max, subtitle one line.
- Artist card: circular 148dp art, centred name.
- Chips: 32dp, full radius, surface3; selected = accent with onAccent text.
- Seek bar: 4dp track in outline, played part textPrimary (accent while
  dragging), thumb 12dp shown on touch; elapsed and remaining in Caption.
- Sheets: surface1, 24 radius top, grab handle 36x4 in outline.
- Empty state: 48dp icon in textTertiary, Title M, one helpful line, one action.

## Iconography and brand

- Icons: Material Symbols Rounded (Flutter `Icons.*_rounded`), 24dp, 2dp stroke look.
- Mark: a kungumam circle (the pottu) holding "இ", the first letter of இசை
  (music), in Anek Tamil 800, coloured onAccent.
- App icon: the mark on a Mai rounded square; adaptive icon with the circle as
  foreground and Mai as background.
- Wordmark: "IsaiKalam" in Figtree 700 with "இசைக்காலம்" in Anek Tamil 700 beneath.

## Voice and copy

Short, warm, bilingual touches; no jargon.
- Greeting: "Good evening" with "மாலை வணக்கம்" in textSecondary.
- Empty library: "Your music lives here. Allow access to your audio files to begin."
- Privacy line: "No account. No tracking. Works offline."
- Errors say what happened and what to do: "This song was moved or deleted. Rescan to refresh your library."

## Screen inventory

Onboarding (welcome, permission, scanning) · Home · Search (browse + results) ·
Library (playlists, albums, artists, songs) · Album · Artist · Playlist ·
Liked Songs · Now Playing · Queue sheet · Track actions sheet ·
Create/rename playlist dialog · Sleep timer sheet · Settings · About and privacy.

## Website

The download site uses the same tokens and fonts: Mai background, Malli text,
one Kungumam download button, real phone screenshots as the hero picture.
