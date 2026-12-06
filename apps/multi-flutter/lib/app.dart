import 'dart:io';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';

import 'src/platform/screenshot.dart';
import 'src/state/app_controller.dart';
import 'src/theme/fonts.dart';
import 'src/theme/gfs_theme.dart';
import 'src/theme/palette.dart';
import 'src/theme/tokens.dart';
import 'src/ui/app_adaptive_shell.dart';

class GfsApp extends StatelessWidget {
  const GfsApp({
    super.key,
    required this.controller,
    required this.fonts,
    this.screenshot = false,
    this.screenshotSize,
  });

  final AppController controller;
  final GfsFonts fonts;
  final bool screenshot;
  final Size? screenshotSize;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<double>(
      valueListenable: controller.fontScaleN,
      builder: (context, fontScale, _) {
        return ValueListenableBuilder<String>(
          valueListenable: controller.themeN,
          builder: (context, theme, _) {
            return MaterialApp(
              title: 'GitHub Fork 同步',
              debugShowCheckedModeBanner: false,
              scrollBehavior: Platform.isWindows
                  ? const _GfsDesktopScrollBehavior()
                  : null,
              themeMode: switch (theme) {
                'light' => ThemeMode.light,
                'dark' => ThemeMode.dark,
                _ => ThemeMode.system,
              },
              theme: _materialTheme(Brightness.light, fonts),
              darkTheme: _materialTheme(Brightness.dark, fonts),
              builder: (context, child) {
                final brightness = Theme.of(context).brightness;
                // GPUI 不跟随系统文字缩放，只使用应用内的 100/110/125% 设置。
                final media = MediaQuery.of(context)
                    .copyWith(textScaler: TextScaler.noScaling);
                final themed = Material(
                  type: MaterialType.transparency,
                  child: GfsTheme(
                    data: GfsThemeData.forBrightness(
                      brightness,
                      fontScale: fontScale,
                      fonts: fonts,
                      reduceMotion: media.disableAnimations,
                    ),
                    child: child ?? const SizedBox.shrink(),
                  ),
                );
                if (!screenshot) {
                  return MediaQuery(data: media, child: themed);
                }
                // 验证模式：固定 1180×760 逻辑画布，避免受屏幕尺寸/DPI 影响。
                final size = screenshotSize ?? const Size(1180, 760);
                return MediaQuery(
                  data: media.copyWith(size: size, devicePixelRatio: 1),
                  child: Center(
                    child: SizedBox(
                      width: size.width,
                      height: size.height,
                      child: RepaintBoundary(
                        key: ScreenshotService.boundaryKey,
                        child: themed,
                      ),
                    ),
                  ),
                );
              },
              home: AppAdaptiveShell(controller: controller),
            );
          },
        );
      },
    );
  }

  ThemeData _materialTheme(Brightness brightness, GfsFonts fonts) {
    final tokens = brightness == Brightness.dark
        ? GfsTokens.dark
        : GfsTokens.light;
    final palette = GfsPalette(tokens);
    return ThemeData(
      brightness: brightness,
      useMaterial3: true,
      fontFamily: fonts.sans,
      fontFamilyFallback: fonts.fallback,
      scaffoldBackgroundColor: palette.background,
      splashFactory: NoSplash.splashFactory,
      highlightColor: Colors.transparent,
      hoverColor: Colors.transparent,
      colorScheme: ColorScheme.fromSeed(
        seedColor: palette.accent,
        brightness: brightness,
        surface: palette.surface,
      ),
      textSelectionTheme: TextSelectionThemeData(
        cursorColor: palette.accent,
        selectionColor: palette.selectionTint,
        selectionHandleColor: palette.accent,
      ),
      visualDensity: VisualDensity.standard,
    );
  }
}

/// 桌面端禁用 Material 的滚动态光效，并使用钳制物理；触摸端保持默认手感。
class _GfsDesktopScrollBehavior extends MaterialScrollBehavior {
  const _GfsDesktopScrollBehavior();

  @override
  Widget buildOverscrollIndicator(
    BuildContext context,
    Widget child,
    ScrollableDetails details,
  ) => child;

  @override
  ScrollPhysics getScrollPhysics(BuildContext context) =>
      const ClampingScrollPhysics();

  @override
  Set<PointerDeviceKind> get dragDevices => {
    PointerDeviceKind.touch,
    PointerDeviceKind.mouse,
    PointerDeviceKind.trackpad,
    PointerDeviceKind.stylus,
  };
}
