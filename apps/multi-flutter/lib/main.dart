import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:path_provider/path_provider.dart';

import 'app.dart';
import 'src/bridge/api.dart';
import 'src/bridge/dto.dart';
import 'src/bridge/frb_generated.dart';
import 'src/platform/screenshot.dart';
import 'src/platform/secure_store.dart';
import 'src/platform/stats.dart';
import 'src/platform/window.dart';
import 'src/state/app_controller.dart';
import 'src/theme/fonts.dart';

/// 启动参数。桌面端从命令行读取，移动端沿用 dart-define。
class LaunchOptions {
  const LaunchOptions({
    required this.page,
    required this.theme,
    required this.fixture,
    required this.opaqueWindow,
    required this.stats,
    required this.screenshotPath,
    required this.screenshotSize,
    required this.viewportWidth,
  });

  final String page;
  final String? theme;
  final bool fixture;
  final bool opaqueWindow;
  final bool stats;
  final String? screenshotPath;
  final Size? screenshotSize;
  final double viewportWidth;

  static Size? _parseSize(String? value) {
    if (value == null) return null;
    final parts = value.split('x');
    if (parts.length != 2) return null;
    final width = double.tryParse(parts[0]);
    final height = double.tryParse(parts[1]);
    if (width == null || height == null) return null;
    return Size(width, height);
  }

  static LaunchOptions parse(List<String> args, double viewportWidth) {
    String? valueOf(String flag) {
      final index = args.indexOf(flag);
      if (index < 0 || index + 1 >= args.length) return null;
      return args[index + 1];
    }

    const fixture = bool.fromEnvironment('GFS_FIXTURE');
    // 默认留空：桌面端沿用设置里的 start_page（与 GPUI 一致），
    // 移动端设置默认是仓库页；显式 --page/GFS_PAGE 仍优先。
    const page = String.fromEnvironment('GFS_PAGE');
    const theme = String.fromEnvironment('GFS_THEME');

    return LaunchOptions(
      page: valueOf('--page') ?? page,
      theme: valueOf('--theme') ?? (theme.isEmpty ? null : theme),
      fixture: args.contains('--fixture') || fixture,
      opaqueWindow: args.contains('--opaque-window'),
      stats: args.contains('--stats'),
      screenshotPath: valueOf('--screenshot'),
      screenshotSize: _parseSize(valueOf('--size')),
      viewportWidth: viewportWidth,
    );
  }
}

Future<void> main(List<String> args) async {
  WidgetsFlutterBinding.ensureInitialized();
  final view = WidgetsBinding.instance.platformDispatcher.views.first;
  final width = view.physicalSize.width / view.devicePixelRatio;
  final options = LaunchOptions.parse(args, width <= 0 ? 1180 : width);
  // 字体注册与 Rust 初始化互不依赖，并行执行缩短启动链路。
  final fontsFuture = GfsFonts.loadForWindows();

  try {
    await RustLib.init(externalLibrary: _openLibrary());
    final config = await _buildConfig(options);
    final fonts = await fontsFuture;
    final handle = createApp(config: config);
    final controller = AppController(
      handle: handle,
      meta: handle.meta(),
      rows: handle.rows(),
    );
    // 启动即刷新一次：执行 pending effects，并为启动 Toast/事件泵排程。
    controller.refresh();

    if (GfsWindow.instance.isDesktop) {
      await GfsWindow.instance.init(
        controller: controller,
        opaque: options.opaqueWindow,
        dark: controller.meta.theme == 'dark',
      );
      if (options.screenshotPath != null) {
        await GfsWindow.instance.prepareScreenshot();
        await GfsWindow.instance.resizeTo(
          options.screenshotSize ?? const Size(1180, 760),
        );
      }
    }
    if (options.stats ||
        (Platform.environment['GFS_STATS_PATH']?.isNotEmpty ?? false)) {
      FrameStats.start();
    }
    runApp(
      GfsApp(
        controller: controller,
        fonts: fonts,
        screenshot: options.screenshotPath != null,
        screenshotSize: options.screenshotSize,
      ),
    );
    if (options.screenshotPath != null) {
      unawaited(ScreenshotService.capture(options.screenshotPath!));
    }
  } catch (error, stack) {
    debugPrint('startup failed: $error\n$stack');
    runApp(_StartupError(error: error));
  }
}

Future<AppConfig> _buildConfig(LaunchOptions options) async {
  final viewportWidth = options.screenshotSize?.width ?? options.viewportWidth;
  // Windows 桌面端不传自定义路径与密钥：与 GPUI 共用
  // %APPDATA%\github-fork-sync 的 settings.json / tokens.dat，Token 走 DPAPI。
  if (Platform.isWindows) {
    return AppConfig(
      vaultKey: Uint8List(0),
      page: options.page,
      theme: options.theme,
      fixture: options.fixture,
      viewportWidth: viewportWidth,
    );
  }

  final key = await const SecureKeyStore().loadOrCreate();
  final support = await getApplicationSupportDirectory();
  final dataDir = Directory(
    '${support.path}${Platform.pathSeparator}github-fork-sync',
  );
  final logDir = Directory('${dataDir.path}${Platform.pathSeparator}logs');
  await dataDir.create(recursive: true);
  await logDir.create(recursive: true);

  return AppConfig(
    settingsPath: '${dataDir.path}${Platform.pathSeparator}settings.json',
    vaultPath: '${dataDir.path}${Platform.pathSeparator}tokens.dat',
    logDir: logDir.path,
    vaultKey: key,
    page: options.page,
    theme: options.theme,
    fixture: options.fixture,
    viewportWidth: viewportWidth,
  );
}

ExternalLibrary _openLibrary() {
  if (Platform.isAndroid) return ExternalLibrary.open('libgfs_ffi.so');
  if (Platform.isIOS) {
    // iOS 上 Rust 静态链接进应用，符号直接在主进程内。
    return ExternalLibrary.process(iKnowHowToUseIt: true);
  }
  if (Platform.isWindows) return ExternalLibrary.open('gfs_ffi.dll');
  if (Platform.isMacOS) return ExternalLibrary.open('libgfs_ffi.dylib');
  return ExternalLibrary.open('libgfs_ffi.so');
}

class _StartupError extends StatelessWidget {
  const _StartupError({required this.error});

  final Object error;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      home: Scaffold(
        backgroundColor: const Color(0xFF0B0D12),
        body: Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Icon(
                  Icons.error_outline,
                  color: Color(0xFFFF6467),
                  size: 40,
                ),
                const SizedBox(height: 12),
                const Text(
                  'GitHub Fork 同步无法启动',
                  style: TextStyle(color: Color(0xFFEEF2F9), fontSize: 16),
                ),
                const SizedBox(height: 8),
                Text(
                  '$error',
                  textAlign: TextAlign.center,
                  style: const TextStyle(
                    color: Color(0xFF9298A5),
                    fontSize: 12,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
