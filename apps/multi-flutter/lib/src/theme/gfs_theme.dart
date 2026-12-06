import 'package:flutter/widgets.dart';

import 'fonts.dart';
import 'palette.dart';
import 'tokens.dart';
import 'typography.dart';

class GfsThemeData {
  const GfsThemeData({
    required this.palette,
    required this.type,
    required this.reduceMotion,
  });

  final GfsPalette palette;
  final GfsType type;
  final bool reduceMotion;

  static GfsThemeData forBrightness(
    Brightness brightness, {
    required double fontScale,
    required GfsFonts fonts,
    required bool reduceMotion,
  }) {
    final tokens = brightness == Brightness.dark
        ? GfsTokens.dark
        : GfsTokens.light;
    return GfsThemeData(
      palette: GfsPalette(tokens),
      type: GfsType(
        scale: clampFontScale(fontScale),
        fonts: fonts,
        tabularFigures: true,
      ),
      reduceMotion: reduceMotion,
    );
  }
}

class GfsTheme extends InheritedWidget {
  const GfsTheme({super.key, required this.data, required super.child});

  final GfsThemeData data;

  static GfsThemeData of(BuildContext context) {
    final scope = context.dependOnInheritedWidgetOfExactType<GfsTheme>();
    assert(scope != null, 'GfsTheme 必须在 MaterialApp.builder 内提供');
    return scope!.data;
  }

  @override
  bool updateShouldNotify(GfsTheme oldWidget) =>
      oldWidget.data.palette.tokens != data.palette.tokens ||
      oldWidget.data.type.scale != data.type.scale ||
      oldWidget.data.reduceMotion != data.reduceMotion;
}

extension GfsThemeContext on BuildContext {
  GfsThemeData get gfs => GfsTheme.of(this);
  GfsPalette get palette => GfsTheme.of(this).palette;
  GfsType get type => GfsTheme.of(this).type;
}
