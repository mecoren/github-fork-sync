import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:github_fork_sync/app.dart';
import 'package:github_fork_sync/src/bridge/api.dart';
import 'package:github_fork_sync/src/bridge/dto.dart';
import 'package:github_fork_sync/src/bridge/frb_generated.dart';
import 'package:github_fork_sync/src/state/app_controller.dart';
import 'package:github_fork_sync/src/theme/fonts.dart';

/// 桌面端真实 FFI + 组件冒烟测试。
///
/// 运行前需要先构建 `gfs-ffi`：
///   cargo build -p gfs-ffi
/// DLL 路径相对应用目录为 `../../target/debug/gfs_ffi.dll`。
void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory temp;
  late AppHandle handle;
  late AppController controller;

  setUpAll(() async {
    final dll = File('../../target/debug/gfs_ffi.dll').absolute;
    expect(dll.existsSync(), isTrue, reason: '请先运行 cargo build -p gfs-ffi');
    await RustLib.init(externalLibrary: ExternalLibrary.open(dll.path));
  });

  setUp(() {
    temp = Directory.systemTemp.createTempSync('gfs-flutter-test');
    handle = createApp(
      config: AppConfig(
        settingsPath: '${temp.path}/settings.json',
        vaultPath: '${temp.path}/tokens.dat',
        logDir: '${temp.path}/logs',
        vaultKey: Uint8List.fromList(List.filled(32, 7)),
        page: 'repos',
        theme: 'dark',
        fixture: true,
        viewportWidth: 1180,
      ),
    );
    controller = AppController(
      handle: handle,
      meta: handle.meta(),
      rows: handle.rows(),
    );
    controller.refresh();
  });

  tearDown(() {
    controller.dispose();
    try {
      temp.deleteSync(recursive: true);
    } catch (_) {}
  });

  Future<void> pumpDesktop(WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1180, 760));
    await tester.pumpWidget(
      GfsApp(controller: controller, fonts: GfsFonts.windowsSystem),
    );
    await tester.pump(const Duration(milliseconds: 300));
  }

  testWidgets('fixture 数据在外壳中渲染', (tester) async {
    await pumpDesktop(tester);
    expect(find.text('GitHub Fork 同步'), findsOneWidget);
    expect(find.text('500'), findsOneWidget);
    expect(find.text('416'), findsWidgets);
    expect(find.text('sample-repo-001'), findsOneWidget);
    expect(find.text('rust-lang/sample-repo-001'), findsOneWidget);
    expect(find.text('演示 Token'), findsWidgets);
    expect(find.text('已选 3 · 4 并发'), findsOneWidget);
  });

  testWidgets('点击行更新详情，复选框更新已选数', (tester) async {
    await pumpDesktop(tester);
    await tester.tap(find.text('sample-repo-241').first);
    await tester.pump(const Duration(milliseconds: 200));
    expect(controller.meta.detailId, isNotNull);
    expect(find.text('rust-lang/sample-repo-241'), findsOneWidget);
    expect(find.text('默认分支'), findsOneWidget);

    // 选择列中心：页左 196 + 选择列中心 18；首行中心约 309。
    await tester.tapAt(const Offset(214, 309));
    await tester.pump(const Duration(milliseconds: 200));
    expect(controller.meta.selectedIds.length, 2);
  });

  testWidgets('表头菜单打开并显示列操作', (tester) async {
    await pumpDesktop(tester);
    controller.openHeaderMenu('status', 400, 300);
    await tester.pump(const Duration(milliseconds: 200));
    expect(find.text('升序排列'), findsOneWidget);
    expect(find.text('降序排列'), findsOneWidget);
    expect(find.text('选择列...'), findsOneWidget);
    expect(find.text('自动宽度'), findsOneWidget);
    controller.closeTableMenu();
    await tester.pump(const Duration(milliseconds: 200));
    expect(find.text('升序排列'), findsNothing);
  });

  testWidgets('筛选与排序通过 Rust 状态机更新列表', (tester) async {
    await pumpDesktop(tester);
    controller.setFilter('behind');
    await tester.pump(const Duration(milliseconds: 200));
    expect(controller.meta.filter, 'behind');
    expect(controller.meta.viewLen, controller.meta.counts.behind);
    expect(find.text('sample-repo-241'), findsNothing);
    expect(find.text('sample-repo-001'), findsOneWidget);
    controller.setFilter('all');
    await tester.pump(const Duration(milliseconds: 200));
    expect(find.text('sample-repo-241'), findsOneWidget);
  });

  testWidgets('Ctrl+B 折叠导航', (tester) async {
    await pumpDesktop(tester);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyB);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
    await tester.pump(const Duration(milliseconds: 200));
    expect(controller.meta.navExpanded, isFalse);
  });

  testWidgets('同步确认对话框走 fixture 流程', (tester) async {
    await pumpDesktop(tester);
    controller.requestSync();
    await tester.pump(const Duration(milliseconds: 200));
    expect(find.text('同步选中的 Fork'), findsOneWidget);
    controller.confirmDialog();
    await tester.pump(const Duration(milliseconds: 200));
    expect(controller.meta.toast, isNotNull);
    expect(controller.meta.toast!.text, contains('同步完成'));
    final summary = controller.meta.syncSummary;
    expect(
      summary.updated + summary.latest + summary.conflict + summary.failed,
      greaterThan(0),
    );
    controller.dispose();
  });
}
