import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/scheduler.dart';

import '../bridge/api.dart';
import '../bridge/dto.dart';
import '../platform/effects.dart';
import '../theme/motion.dart';

/// 一次「自动调整此列宽度」请求。用对象身份而非值比较触发通知，
/// 这样连续两次适配同一列（列宽未变）也能重新执行。
class FitColumnRequest {
  const FitColumnRequest(this.key);

  final String key;
}

/// 列表渲染所需的全部状态：行数据 + 勾选 + 详情行。
class RepoListState {
  const RepoListState({
    required this.rows,
    required this.selected,
    required this.detailId,
    required this.detailsShown,
    required this.tableRevision,
  });

  final List<RowDto> rows;
  final Set<int> selected;
  final int? detailId;
  final bool detailsShown;
  final int tableRevision;
}

/// 桥接 Rust `AppState` 的控制器。
///
/// 命令全部直通 FFI；快照按代际拆分：元数据每次刷新，行数据只在
/// `tableRevision` 变化时重新拉取，避免进度事件重传 500 行。
class AppController {
  AppController({
    required this.handle,
    required MetaSnapshot meta,
    required RowsSnapshot rows,
    PlatformEffects effects = const PlatformEffects(),
  }) : _meta = meta,
       _rows = rows.rows,
       // ignore: prefer_initializing_formals
       _effects = effects,
       _tableRevision = rows.tableRevision {
    metaN = ValueNotifier(meta);
    themeN = ValueNotifier(meta.theme);
    fontScaleN = ValueNotifier(meta.fontScale);
    listN = ValueNotifier(_listState(meta));
    searchFocusN = ValueNotifier(0);
    fitColumnN = ValueNotifier(null);
  }

  final AppHandle handle;
  final PlatformEffects _effects;

  MetaSnapshot _meta;
  List<RowDto> _rows;
  int _tableRevision;

  late final ValueNotifier<MetaSnapshot> metaN;
  late final ValueNotifier<String> themeN;
  late final ValueNotifier<double> fontScaleN;
  late final ValueNotifier<RepoListState> listN;
  late final ValueNotifier<int> searchFocusN;
  late final ValueNotifier<FitColumnRequest?> fitColumnN;

  Timer? _pump;
  Timer? _toast;
  int? _toastId;

  MetaSnapshot get meta => _meta;

  RepoListState _listState(MetaSnapshot meta) => RepoListState(
    rows: _rows,
    selected: meta.selectedIds.map((id) => id.toInt()).toSet(),
    detailId: meta.detailId,
    detailsShown: meta.detailsShown,
    tableRevision: meta.tableRevision,
  );

  void refresh() {
    final next = handle.meta();
    final rowsDirty = next.tableRevision != _tableRevision;
    final previous = _meta;
    _meta = next;
    metaN.value = next;

    if (rowsDirty) {
      final snapshot = handle.rows();
      _rows = snapshot.rows;
      _tableRevision = snapshot.tableRevision;
    }
    if (rowsDirty ||
        !setEquals(previous.selectedIds.toSet(), next.selectedIds.toSet()) ||
        previous.detailId != next.detailId ||
        previous.detailsShown != next.detailsShown) {
      listN.value = _listState(next);
    }
    if (previous.theme != next.theme) themeN.value = next.theme;
    if (previous.fontScale != next.fontScale) fontScaleN.value = next.fontScale;

    _runEffects();
    _schedulePump();
    _scheduleToast();
  }

  void _runEffects() {
    final effects = handle.takeEffects();
    if (effects.isEmpty) return;
    unawaited(
      _effects.run(
        effects,
        focusSearch: () => searchFocusN.value++,
        fitColumn: (key) => fitColumnN.value = FitColumnRequest(key),
      ),
    );
  }

  void _schedulePump() {
    final busy = _meta.loading || _meta.checking || _meta.syncing;
    if (busy && _pump == null) {
      _pump = Timer.periodic(eventPumpInterval, (_) {
        if (handle.pump()) refresh();
      });
    } else if (!busy) {
      _pump?.cancel();
      _pump = null;
    }
  }

  void _scheduleToast() {
    final toast = _meta.toast;
    if (toast?.id == _toastId) return;
    _toastId = toast?.id;
    _toast?.cancel();
    _toast = null;
    if (toast == null) return;
    _toast = Timer(Duration(milliseconds: toast.remainingMs), () {
      if (handle.pump()) refresh();
    });
  }

  void _run(void Function() command) {
    command();
    refresh();
  }

  bool _disposed = false;

  void dispose() {
    if (_disposed) return;
    _disposed = true;
    _pump?.cancel();
    _toast?.cancel();
    metaN.dispose();
    themeN.dispose();
    fontScaleN.dispose();
    listN.dispose();
    searchFocusN.dispose();
    fitColumnN.dispose();
  }

  // ---- 页面与外观 ----

  void setPage(String page) => _run(() => handle.setPage(page: page));
  void toggleNav() => _run(handle.toggleNav);
  void setTheme(String theme) => _run(() => handle.setTheme(theme: theme));
  void setFontScale(double scale) =>
      _run(() => handle.setFontScale(scale: scale));
  void setConcurrency(int value) =>
      _run(() => handle.setConcurrency(amount: value));

  /// 只更新 Rust 侧的视口宽度（用于列宽与详情宽度推算）。
  ///
  /// 调用点在 `LayoutBuilder` 的 build 阶段，不能同步 refresh（会触发
  /// setState during build）；延迟到本帧结束后再拉取新快照。
  void syncViewport(double width) {
    if ((_meta.viewportWidth - width).abs() <= 1) return;
    handle.setViewportWidth(width: width);
    SchedulerBinding.instance.addPostFrameCallback((_) {
      if (!_disposed) refresh();
    });
  }

  void openExternal(String url) => unawaited(_effects.openUrl(url));

  // ---- 仓库页 ----

  void queryChanged(String query) =>
      _run(() => handle.queryChanged(query: query));
  void clearSearch() => _run(handle.clearSearch);
  void setOnlyForks(bool value) =>
      _run(() => handle.setOnlyForks(onlyForks: value));
  void setFilter(String filter) => _run(() => handle.setFilter(filter: filter));
  void setSort(String key, {required bool descending}) =>
      _run(() => handle.setSort(key: key, descending: descending));
  void loadRepos() => _run(handle.loadRepos);
  void checkStatus() => _run(handle.checkStatus);
  void checkSingle(int id) => _run(() => handle.checkSingle(id: id));
  void requestSync() => _run(handle.requestSync);
  void syncSingle(int id) => _run(() => handle.syncSingle(id: id));
  void setSyncSelected(int id, bool checked) =>
      _run(() => handle.setSyncSelected(id: id, checked: checked));
  void selectAllVisible(bool checked) =>
      _run(() => handle.selectAllVisible(checked: checked));
  void selectDetail(int id) => _run(() => handle.selectDetail(id: id));
  void showDetail(int id) => _run(() => handle.showDetail(id: id));
  void toggleDetails() => _run(handle.toggleDetails);
  void copyDetail({required bool details}) =>
      _run(() => handle.copyDetail(details: details));
  void moveDetail(int delta) => _run(() => handle.moveDetail(delta: delta));
  void selectDetailEdge(bool last) =>
      _run(() => handle.selectDetailEdge(last: last));

  // ---- 列与排序 ----

  void toggleRepoColumn(String key) =>
      _run(() => handle.toggleRepoColumn(key: key));
  void setRepoAutoWidth(bool value) =>
      _run(() => handle.setRepoAutoWidth(value: value));
  void toggleRepoFullWidth() => _run(handle.toggleRepoFullWidth);
  void resetRepoColumns() => _run(handle.resetRepoColumns);
  void moveColumn(int from, int to) =>
      _run(() => handle.moveColumn(from: from, to: to));
  void setColumnWidth(String key, double width) =>
      _run(() => handle.setColumnWidth(key: key, width: width));

  // ---- 菜单 ----

  void openHeaderMenu(String key, double x, double y) =>
      _run(() => handle.openRepoHeaderMenu(key: key, x: x, y: y));
  void openRowMenu(int rowIndex, String? column, double x, double y) => _run(
    () =>
        handle.openRepoRowMenu(rowIndex: rowIndex, column: column, x: x, y: y),
  );
  void tableMenuHover(int index, {bool sub = false}) =>
      _run(() => handle.tableMenuHover(index: index, sub: sub));
  void menuClick(int index, {bool sub = false}) =>
      _run(() => handle.menuClick(index: index, sub: sub));
  void menuBack() => _run(handle.menuBack);
  void closeTableMenu() => _run(handle.closeTableMenu);

  // ---- 详情栏宽度（桌面端） ----

  void beginDetailsDrag(double x) => handle.beginDetailsDrag(x: x);
  void dragDetails(double x) => handle.dragDetails(x: x);
  void endDetailsDrag() => _run(handle.endDetailsDrag);
  void resetDetailsWidth() => _run(handle.resetDetailsWidth);

  // ---- 窗口 bounds（桌面端） ----

  WindowBoundsDto? windowBounds() => handle.windowBounds();
  void saveWindowBounds({
    required double x,
    required double y,
    required double width,
    required double height,
    required bool maximized,
  }) => handle.saveWindowBounds(
    x: x,
    y: y,
    width: width,
    height: height,
    maximized: maximized,
  );

  // ---- 键盘与滚动定位 ----

  /// 交给 Rust 状态机处理；返回是否消费。消费后需要刷新快照。
  bool handleKey(
    String key, {
    bool control = false,
    bool shift = false,
    bool alt = false,
    bool typing = false,
  }) {
    final handled = handle.handleKey(
      key: key,
      control: control,
      shift: shift,
      alt: alt,
      typing: typing,
    );
    if (handled) refresh();
    return handled;
  }

  int? takeScrollTarget() => handle.takeScrollTarget()?.toInt();

  // ---- Token ----

  bool saveToken(String name, String value) {
    final saved = handle.saveToken(name: name, value: value);
    refresh();
    return saved;
  }

  TokenEditDto? editToken(String id) {
    final edit = handle.editToken(id: id);
    refresh();
    return edit;
  }

  void cancelEditToken() => _run(handle.cancelEditToken);
  void toggleRevealToken(String id) =>
      _run(() => handle.toggleRevealToken(id: id));
  void activateToken(String id) => _run(() => handle.activateToken(id: id));
  void toggleTokenMenu() => _run(handle.toggleTokenMenu);
  void closeTokenMenu() => _run(handle.closeTokenMenu);
  void openDeleteToken(String id) => _run(() => handle.openDeleteToken(id: id));
  void deleteToken(String id) => _run(() => handle.deleteToken(id: id));

  // ---- 对话框 ----

  void confirmDialog() => _run(handle.confirmDialog);
  void closeDialog() => _run(handle.closeDialog);
}
