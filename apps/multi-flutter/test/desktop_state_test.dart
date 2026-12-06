import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:github_fork_sync/src/bridge/api.dart';
import 'package:github_fork_sync/src/bridge/dto.dart';
import 'package:github_fork_sync/src/bridge/frb_generated.dart';

/// 桌面端状态机契约测试：直接调用 FFI，验证菜单锚点、详情栏拖拽、
/// 窗口 bounds、列宽与键盘快捷键。
void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  late Directory temp;
  late AppHandle handle;

  setUpAll(() async {
    final dll = File('../../target/debug/gfs_ffi.dll').absolute;
    await RustLib.init(externalLibrary: ExternalLibrary.open(dll.path));
  });

  setUp(() {
    temp = Directory.systemTemp.createTempSync('gfs-state-test');
    handle = createApp(
      config: AppConfig(
        settingsPath: '${temp.path}/settings.json',
        vaultPath: '${temp.path}/tokens.dat',
        logDir: '${temp.path}/logs',
        vaultKey: Uint8List.fromList(List.filled(32, 3)),
        page: 'repos',
        theme: 'dark',
        fixture: true,
        viewportWidth: 1180,
      ),
    );
  });

  tearDown(() {
    try {
      temp.deleteSync(recursive: true);
    } catch (_) {}
  });

  test('菜单锚点与子菜单 hover', () {
    handle.openRepoHeaderMenu(key: 'status', x: 123.5, y: 456.5);
    final menu = handle.meta().menu!;
    expect(menu.x, 123.5);
    expect(menu.y, 456.5);
    expect(menu.items.any((item) => item.label == '选择列...'), isTrue);
    final subIndex = menu.items.indexWhere((item) => item.hasChildren);
    expect(subIndex, greaterThanOrEqualTo(0));
    handle.tableMenuHover(index: subIndex, sub: false);
    expect(handle.meta().menu!.openSub, subIndex);
    handle.closeTableMenu();
    expect(handle.meta().menu, isNull);
  });

  test('详情栏拖拽与恢复默认', () {
    handle.beginDetailsDrag(x: 1000);
    handle.dragDetails(x: 900);
    handle.endDetailsDrag();
    final dragged = handle.meta().detailsWidth;
    expect(dragged, closeTo(448, 0.6));
    handle.resetDetailsWidth();
    expect(handle.meta().detailsWidth, 348);
  });

  test('窗口 bounds 往返', () {
    expect(handle.windowBounds(), isNull);
    handle.saveWindowBounds(
      x: 40,
      y: 50,
      width: 1280,
      height: 800,
      maximized: true,
    );
    final bounds = handle.windowBounds()!;
    expect(bounds.x, 40);
    expect(bounds.y, 50);
    expect(bounds.width, 1280);
    expect(bounds.height, 800);
    expect(bounds.maximized, isTrue);
  });

  test('列宽与列顺序持久化到快照', () {
    handle.setColumnWidth(key: 'status', width: 210);
    handle.moveColumn(from: 2, to: 3);
    final meta = handle.meta();
    expect(meta.columns.firstWhere((c) => c.key == 'status').width, 210);
    expect(meta.layout.order.indexOf('status'), greaterThan(1));
  });

  test('键盘快捷键与 Escape 优先级', () {
    expect(
      handle.handleKey(
        key: 'b',
        control: true,
        shift: false,
        alt: false,
        typing: false,
      ),
      isTrue,
    );
    expect(handle.meta().navExpanded, isFalse);

    handle.openRepoRowMenu(rowIndex: 0, column: null, x: 300, y: 300);
    expect(handle.meta().menu, isNotNull);
    expect(
      handle.handleKey(
        key: 'escape',
        control: false,
        shift: false,
        alt: false,
        typing: false,
      ),
      isTrue,
    );
    expect(handle.meta().menu, isNull);
  });

  test('Token 新增/编辑/切换/删除', () {
    final initial = handle.meta().tokens.length;
    expect(handle.saveToken(name: '测试', value: 'ghp_test_123456'), isTrue);
    final tokens = handle.meta().tokens;
    expect(tokens.length, initial + 1);
    final added = tokens.firstWhere((token) => token.name == '测试');
    expect(handle.editToken(id: added.id)!.value, 'ghp_test_123456');
    handle.cancelEditToken();
    handle.activateToken(id: added.id);
    expect(handle.meta().tokens.any((token) => token.active), isTrue);
    handle.openDeleteToken(id: added.id);
    expect(handle.meta().dialog!.kind, 'delete_token');
    handle.confirmDialog();
    expect(handle.meta().tokens.length, initial);
  });
}
