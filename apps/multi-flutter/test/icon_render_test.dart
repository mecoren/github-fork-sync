import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:github_fork_sync/src/ui/widgets/gfs_widgets.dart';

void main() {
  testWidgets('SVG 图标在 Row / Column 中都能绘制', (tester) async {
    const rowKey = ValueKey('row-boundary');
    const columnKey = ValueKey('column-boundary');
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: Row(
            children: [
              RepaintBoundary(
                key: rowKey,
                child: SizedBox(
                  width: 40,
                  height: 40,
                  child: Row(
                    children: [
                      GfsIcon('git-fork', size: 24, color: Color(0xFF000000)),
                    ],
                  ),
                ),
              ),
              RepaintBoundary(
                key: columnKey,
                child: SizedBox(
                  width: 40,
                  height: 40,
                  child: Column(
                    children: [
                      GfsIcon('git-fork', size: 24, color: Color(0xFF000000)),
                    ],
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
    // flutter_svg 的资源解码是真实异步，测试里需要 runAsync 让它完成；
    // toImage 同样必须在 runAsync 内执行，否则会挂起。
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 300));
    });
    for (var i = 0; i < 5; i++) {
      await tester.pump(const Duration(milliseconds: 50));
    }
    final rowPixels =
        await tester.runAsync(() => _paintedPixels(tester, rowKey)) ?? 0;
    final columnPixels =
        await tester.runAsync(() => _paintedPixels(tester, columnKey)) ?? 0;
    // ignore: avoid_print
    print('row=$rowPixels column=$columnPixels');
    expect(rowPixels, greaterThan(0), reason: 'Row 内图标应绘制');
    expect(columnPixels, greaterThan(0), reason: 'Column 内图标应绘制');
  });
}

Future<int> _paintedPixels(WidgetTester tester, Key key) async {
  final boundary = tester.renderObject<RenderRepaintBoundary>(find.byKey(key));
  final image = await boundary.toImage();
  final bytes = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
  image.dispose();
  return bytes!.buffer.asUint8List().where((value) => value != 0).length;
}
