import 'package:flutter/animation.dart';
import 'package:flutter/painting.dart';

/// Colour tokens from docs/DESIGN.md: "Kungumam on Mai", dark by default.
/// Widgets read these (or the ThemeData built from them); never hard-code colours.
abstract final class IkColors {
  /// App background (Mai, warm kohl black).
  static const bg = Color(0xFF0B0908);

  /// Bottom nav, sheets, mini player.
  static const surface1 = Color(0xFF141110);

  /// Cards, tiles, quick picks.
  static const surface2 = Color(0xFF1C1816);

  /// Pressed and hover, chips.
  static const surface3 = Color(0xFF26201E);

  /// Selected rows, strong dividers.
  static const surface4 = Color(0xFF312A27);

  /// Borders, unplayed seek track.
  static const outline = Color(0xFF3A322F);

  /// Titles and body (Malli, jasmine ivory).
  static const textPrimary = Color(0xFFF7F1E6);

  /// Artists, metadata.
  static const textSecondary = Color(0xFFBDB2A6);

  /// Captions, time codes.
  static const textTertiary = Color(0xFF8C8178);

  /// Disabled text and icons.
  static const textDisabled = Color(0xFF5E5550);

  /// Kungumam: play button, progress, active tab, liked heart.
  static const accent = Color(0xFFFF4B2B);

  /// Accent hover and focus ring.
  static const accentHover = Color(0xFFFF6A4D);

  /// Accent pressed.
  static const accentPressed = Color(0xFFE23A1C);

  /// Icons and text on the accent.
  static const onAccent = Color(0xFF0B0908);

  /// Mayil (peacock): now-playing bars, offline badge, success.
  static const support = Color(0xFF1FB5AC);

  /// Zari (temple gold): lossless or Hi-Res badge, premium details.
  static const highlight = Color(0xFFE2B04A);

  /// Errors.
  static const error = Color(0xFFF2545B);
}

/// 4-point spacing rhythm.
abstract final class IkSpace {
  static const double s4 = 4;
  static const double s8 = 8;
  static const double s12 = 12;
  static const double s16 = 16;
  static const double s24 = 24;
  static const double s32 = 32;
  static const double s48 = 48;

  /// Horizontal screen gutter.
  static const double gutter = 16;

  /// Gap between cards on a shelf.
  static const double shelfGap = 12;
}

/// Corner radii.
abstract final class IkRadius {
  static const double artSmall = 4;
  static const double card = 8;
  static const double dialog = 12;
  static const double sheetTop = 24;

  /// Buttons and chips (stadium).
  static const double full = 999;
}

/// Component sizes in logical pixels (dp).
abstract final class IkSize {
  static const double touchTarget = 48;
  static const double navBar = 64;
  static const double miniPlayer = 56;
  static const double miniPlayerArt = 40;
  static const double miniPlayerProgress = 2;
  static const double trackRow = 64;
  static const double trackRowArt = 48;
  static const double quickPick = 56;
  static const double shelfArt = 148;
  static const double chip = 32;
  static const double playButton = 56;
  static const double playButtonLarge = 64;
  static const double seekTrack = 4;
  static const double seekThumb = 12;
  static const double icon = 24;
  static const double emptyStateIcon = 48;
  static const Size grabHandle = Size(36, 4);
}

/// Motion tokens. Honour reduce-motion by swapping transitions for fades.
abstract final class IkMotion {
  static const Duration standard = Duration(milliseconds: 200);
  static const Duration sheet = Duration(milliseconds: 320);
  static const Curve curve = Cubic(0.2, 0, 0, 1);
}

/// The single shadow in the system: Now Playing artwork.
abstract final class IkShadow {
  static const List<BoxShadow> nowPlayingArt = [
    BoxShadow(color: Color(0x80000000), offset: Offset(0, 24), blurRadius: 48),
  ];
}
