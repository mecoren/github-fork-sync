import 'dart:async';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

/// 验证用离屏截图：把根 RepaintBoundary 渲染成 PNG。
///
/// 桌面窗口可能被屏幕边界/其他窗口遮挡，直接抓屏不可靠；`--screenshot`
/// 模式下由 Flutter 自身渲染到图片，尺寸固定为 1180×760 逻辑像素。
class ScreenshotService {
  ScreenshotService._();

  static final GlobalKey boundaryKey = GlobalKey();

  static Future<void> capture(String path, {int settleFrames = 8}) async {
    // 等字体、SVG、入场动画与启动 Toast（5s）稳定。
    await Future<void>.delayed(const Duration(milliseconds: 6200));
    for (var i = 0; i < settleFrames; i++) {
      await WidgetsBinding.instance.endOfFrame;
    }
    final context = boundaryKey.currentContext;
    final boundary = context?.findRenderObject();
    if (boundary is! RenderRepaintBoundary) {
      throw StateError('screenshot boundary not found');
    }
    final image = await boundary.toImage(pixelRatio: 1.0);
    final data = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    if (data == null) throw StateError('screenshot encode failed');
    final file = File(path);
    await file.parent.create(recursive: true);
    await file.writeAsBytes(data.buffer.asUint8List(), flush: true);
    // ignore: avoid_print
    print('GFS_SCREENSHOT=$path');
  }
}
