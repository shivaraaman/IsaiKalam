import 'dart:ui' show FontFeature;

import 'package:flutter/painting.dart';

import 'tokens.dart';

/// Font families bundled as assets (SIL OFL). Never fetched at runtime:
/// release builds have no INTERNET permission.
abstract final class IkFonts {
  /// Display, headlines and all Tamil script.
  static const display = 'AnekTamil';

  /// UI and body.
  static const ui = 'Figtree';

  /// Tamil glyphs inside Figtree text fall back to Anek Tamil.
  static const tamilFallback = <String>['AnekTamil'];
}

/// Type scale from docs/DESIGN.md. Tracking in em is converted to logical px.
abstract final class IkText {
  static const display = TextStyle(
    fontFamily: IkFonts.display,
    fontSize: 32,
    height: 36 / 32,
    fontWeight: FontWeight.w800,
    letterSpacing: -0.02 * 32,
    color: IkColors.textPrimary,
  );

  static const headline = TextStyle(
    fontFamily: IkFonts.display,
    fontSize: 24,
    height: 28 / 24,
    fontWeight: FontWeight.w700,
    letterSpacing: -0.01 * 24,
    color: IkColors.textPrimary,
  );

  static const titleL = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 20,
    height: 24 / 20,
    fontWeight: FontWeight.w700,
    color: IkColors.textPrimary,
  );

  static const titleM = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 16,
    height: 22 / 16,
    fontWeight: FontWeight.w700,
    color: IkColors.textPrimary,
  );

  static const body = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 15,
    height: 21 / 15,
    fontWeight: FontWeight.w500,
    color: IkColors.textPrimary,
  );

  static const bodyS = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 13,
    height: 18 / 13,
    fontWeight: FontWeight.w500,
    color: IkColors.textSecondary,
  );

  static const label = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 12,
    height: 16 / 12,
    fontWeight: FontWeight.w600,
    letterSpacing: 0.01 * 12,
    color: IkColors.textPrimary,
  );

  static const caption = TextStyle(
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    fontSize: 11,
    height: 14 / 11,
    fontWeight: FontWeight.w500,
    letterSpacing: 0.02 * 11,
    color: IkColors.textTertiary,
  );

  /// Time codes and counts: tabular figures so digits do not jitter.
  static TextStyle tabular(TextStyle style) =>
      style.copyWith(fontFeatures: const [FontFeature.tabularFigures()]);

  /// Tamil script gets two extra points of line height.
  static TextStyle tamil(TextStyle style) {
    final size = style.fontSize ?? 14;
    final line = (style.height ?? 1.2) * size + 2;
    return style.copyWith(fontFamily: IkFonts.display, height: line / size);
  }

  /// Material text theme built from the scale above.
  static const TextTheme textTheme = TextTheme(
    displaySmall: display,
    headlineLarge: display,
    headlineMedium: headline,
    headlineSmall: headline,
    titleLarge: titleL,
    titleMedium: titleM,
    titleSmall: titleM,
    bodyLarge: body,
    bodyMedium: body,
    bodySmall: bodyS,
    labelLarge: label,
    labelMedium: label,
    labelSmall: caption,
  );
}
