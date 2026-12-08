import 'package:flutter/material.dart';

import 'tokens.dart';
import 'typography.dart';

/// Builds the dark "Kungumam on Mai" theme from the tokens.
ThemeData buildDarkTheme() {
  const scheme = ColorScheme(
    brightness: Brightness.dark,
    primary: IkColors.accent,
    onPrimary: IkColors.onAccent,
    secondary: IkColors.support,
    onSecondary: IkColors.bg,
    tertiary: IkColors.highlight,
    onTertiary: IkColors.bg,
    error: IkColors.error,
    onError: IkColors.bg,
    surface: IkColors.bg,
    onSurface: IkColors.textPrimary,
    onSurfaceVariant: IkColors.textSecondary,
    surfaceContainerLowest: IkColors.bg,
    surfaceContainerLow: IkColors.surface1,
    surfaceContainer: IkColors.surface2,
    surfaceContainerHigh: IkColors.surface3,
    surfaceContainerHighest: IkColors.surface4,
    outline: IkColors.outline,
    outlineVariant: IkColors.outline,
  );

  return ThemeData(
    useMaterial3: true,
    brightness: Brightness.dark,
    colorScheme: scheme,
    scaffoldBackgroundColor: IkColors.bg,
    canvasColor: IkColors.bg,
    fontFamily: IkFonts.ui,
    fontFamilyFallback: IkFonts.tamilFallback,
    textTheme: IkText.textTheme,
    iconTheme: const IconThemeData(color: IkColors.textPrimary, size: IkSize.icon),
    dividerTheme: const DividerThemeData(color: IkColors.outline, thickness: 1, space: 1),
    appBarTheme: const AppBarTheme(
      backgroundColor: IkColors.bg,
      foregroundColor: IkColors.textPrimary,
      elevation: 0,
      scrolledUnderElevation: 0,
      titleTextStyle: IkText.titleL,
    ),
    navigationBarTheme: NavigationBarThemeData(
      height: IkSize.navBar,
      backgroundColor: IkColors.surface1,
      surfaceTintColor: Colors.transparent,
      indicatorColor: Colors.transparent,
      elevation: 0,
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(
          size: IkSize.icon,
          color: states.contains(WidgetState.selected)
              ? IkColors.textPrimary
              : IkColors.textTertiary,
        ),
      ),
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => IkText.caption.copyWith(
          color: states.contains(WidgetState.selected)
              ? IkColors.textPrimary
              : IkColors.textTertiary,
        ),
      ),
    ),
    bottomSheetTheme: const BottomSheetThemeData(
      backgroundColor: IkColors.surface1,
      surfaceTintColor: Colors.transparent,
      showDragHandle: true,
      dragHandleColor: IkColors.outline,
      dragHandleSize: IkSize.grabHandle,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(IkRadius.sheetTop)),
      ),
    ),
    cardTheme: const CardThemeData(
      color: IkColors.surface2,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(IkRadius.card)),
      ),
    ),
    dialogTheme: const DialogThemeData(
      backgroundColor: IkColors.surface2,
      surfaceTintColor: Colors.transparent,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(IkRadius.dialog)),
      ),
      titleTextStyle: IkText.titleL,
      contentTextStyle: IkText.body,
    ),
    chipTheme: const ChipThemeData(
      backgroundColor: IkColors.surface3,
      selectedColor: IkColors.accent,
      disabledColor: IkColors.surface2,
      labelStyle: IkText.label,
      secondaryLabelStyle: TextStyle(color: IkColors.onAccent),
      side: BorderSide.none,
      shape: StadiumBorder(),
      showCheckmark: false,
      padding: EdgeInsets.symmetric(horizontal: IkSpace.s12),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        backgroundColor: IkColors.accent,
        foregroundColor: IkColors.onAccent,
        minimumSize: const Size(IkSize.touchTarget, IkSize.touchTarget),
        shape: const StadiumBorder(),
        textStyle: IkText.titleM,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        foregroundColor: IkColors.textPrimary,
        minimumSize: const Size(IkSize.touchTarget, IkSize.touchTarget),
        shape: const StadiumBorder(),
        textStyle: IkText.label,
      ),
    ),
    iconButtonTheme: IconButtonThemeData(
      style: IconButton.styleFrom(
        foregroundColor: IkColors.textPrimary,
        minimumSize: const Size(IkSize.touchTarget, IkSize.touchTarget),
      ),
    ),
    sliderTheme: const SliderThemeData(
      trackHeight: IkSize.seekTrack,
      activeTrackColor: IkColors.textPrimary,
      inactiveTrackColor: IkColors.outline,
      thumbColor: IkColors.textPrimary,
      overlayColor: Colors.transparent,
      thumbShape: RoundSliderThumbShape(enabledThumbRadius: IkSize.seekThumb / 2),
    ),
    progressIndicatorTheme: const ProgressIndicatorThemeData(
      color: IkColors.accent,
      linearTrackColor: IkColors.outline,
    ),
    snackBarTheme: const SnackBarThemeData(
      backgroundColor: IkColors.surface3,
      contentTextStyle: IkText.body,
      behavior: SnackBarBehavior.floating,
    ),
    listTileTheme: const ListTileThemeData(
      iconColor: IkColors.textSecondary,
      textColor: IkColors.textPrimary,
      minVerticalPadding: IkSpace.s8,
    ),
  );
}

/// Artwork tint for Now Playing and album, artist and playlist headers.
abstract final class IkTint {
  /// Clamps the artwork's dominant colour to 30–35% lightness.
  static Color fromArtwork(Color dominant) {
    final hsl = HSLColor.fromColor(dominant);
    return hsl.withLightness(hsl.lightness.clamp(0.30, 0.35)).toColor();
  }

  /// A stable colour for items without artwork, derived from the album name.
  static Color fromName(String name) {
    var hash = 0x811C9DC5;
    for (final unit in name.toLowerCase().codeUnits) {
      hash = ((hash ^ unit) * 0x01000193) & 0xFFFFFFFF;
    }
    final hue = (hash % 360).toDouble();
    return HSLColor.fromAHSL(1, hue, 0.45, 0.32).toColor();
  }

  /// Vertical gradient from the tint into the background at about 65% height.
  static LinearGradient gradient(Color tint) => LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: [tint, IkColors.bg],
        stops: const [0.0, 0.65],
      );
}
