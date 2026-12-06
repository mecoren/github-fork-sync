import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/services.dart';

/// 字体族配置。
///
/// 桌面端使用 Windows 系统字体：正文 Segoe UI Variable Text、展示
/// Segoe UI Variable Display、等宽 Cascadia Mono。移动端没有这些字体，
/// 沿用随包携带的 Inter / JetBrains Mono。
class GfsFonts {
  const GfsFonts({
    required this.sans,
    required this.display,
    required this.mono,
    required this.fallback,
  });

  final String sans;
  final String display;
  final String mono;
  final List<String> fallback;

  static const mobile = GfsFonts(
    sans: 'Inter',
    display: 'Inter',
    mono: 'GfsMono',
    fallback: ['Microsoft YaHei UI', 'Segoe UI Symbol'],
  );

  static const windowsSystem = GfsFonts(
    sans: 'Segoe UI Variable Text',
    display: 'Segoe UI Variable Display',
    mono: 'Cascadia Mono',
    fallback: [
      'Segoe UI',
      'Microsoft YaHei UI',
      'Yu Gothic UI',
      'Meiryo',
      'Segoe UI Symbol',
    ],
  );

  /// `SegUIVar.ttf` 经运行时加载后的私有族名：用可变轴显式选择
  /// Text(opsz≈10.5) 与 Display(opsz=36)，避免 Skia 只暴露默认实例。
  static const windowsVariable = GfsFonts(
    sans: 'GfsSegoeVariable',
    display: 'GfsSegoeVariable',
    mono: 'Cascadia Mono',
    fallback: [
      'Segoe UI',
      'Microsoft YaHei UI',
      'Yu Gothic UI',
      'Meiryo',
      'Segoe UI Symbol',
    ],
  );

  /// 读取系统可变字体并注册为私有族；失败时退回系统族名。
  ///
  /// 只在本机读取 `%WINDIR%\Fonts\SegUIVar.ttf`，不随应用分发字体文件。
  static Future<GfsFonts> loadForWindows() async {
    if (!Platform.isWindows) {
      return mobile;
    }
    // 诊断开关：跳过运行时字体注册，直接使用系统族名。
    if (Platform.environment['GFS_NO_FONT_LOAD'] == '1') {
      return windowsSystem;
    }
    try {
      final windir = Platform.environment['WINDIR'] ?? r'C:\Windows';
      final file = File('$windir\\Fonts\\SegUIVar.ttf');
      if (!await file.exists()) {
        return windowsSystem;
      }
      final bytes = await file.readAsBytes();
      final data = ByteData.sublistView(Uint8List.fromList(bytes));
      final loader = FontLoader('GfsSegoeVariable')
        ..addFont(Future<ByteData>.value(data));
      await loader.load();
      return windowsVariable;
    } catch (_) {
      return windowsSystem;
    }
  }
}
