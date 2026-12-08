import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/motion.dart';
import '../shell/overlays.dart';
import 'action_sheet.dart';
import 'columns_sheet.dart';
import 'detail_sheet.dart';
import 'filter_bar.dart';
import 'metrics_band.dart';
import 'repo_list.dart';
import 'search_field.dart';

class GfsReposPage extends StatefulWidget {
  const GfsReposPage({super.key, required this.controller});

  final AppController controller;

  @override
  State<GfsReposPage> createState() => _GfsReposPageState();
}

class _GfsReposPageState extends State<GfsReposPage> {
  final FocusNode _searchFocus = FocusNode();
  final ScrollController _scroll = ScrollController();
  bool _columnsOpen = false;
  double _viewport = 0;
  int _lastFocusRequest = 0;

  AppController get _controller => widget.controller;

  @override
  void initState() {
    super.initState();
    _controller.searchFocusN.addListener(_onFocusRequest);
  }

  @override
  void dispose() {
    _controller.searchFocusN.removeListener(_onFocusRequest);
    _searchFocus.dispose();
    _scroll.dispose();
    super.dispose();
  }

  void _onFocusRequest() {
    if (_controller.searchFocusN.value == _lastFocusRequest) return;
    _lastFocusRequest = _controller.searchFocusN.value;
    _searchFocus.requestFocus();
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        if ((_viewport - constraints.maxWidth).abs() > 1) {
          _viewport = constraints.maxWidth;
          _controller.syncViewport(_viewport);
        }
        final sheetHeight = math.min(540.0, constraints.maxHeight * 0.66);
        // 平板（≥600）把详情改成右侧面板；手机仍用底部抽屉。
        final side = constraints.maxWidth >= 600;
        final sideWidth = (constraints.maxWidth * 0.42)
            .clamp(300.0, 560.0)
            .toDouble();
        return ValueListenableBuilder<MetaSnapshot>(
          valueListenable: _controller.metaN,
          builder: (context, meta, _) {
            final detail = meta.detail;
            // 与 RN 端一致：抽屉可见性只跟随 Rust 的 detailsShown，
            // 菜单「查看详情」等路径才能正确打开抽屉。
            final detailOpen = meta.detailsShown && detail != null;
            final overlayOpen = detailOpen || _columnsOpen || meta.menu != null;
            return PopScope(
              canPop: !overlayOpen,
              onPopInvokedWithResult: (didPop, _) {
                if (didPop) return;
                if (_columnsOpen) {
                  setState(() => _columnsOpen = false);
                } else if (detailOpen) {
                  _controller.toggleDetails();
                } else if (meta.menu != null) {
                  _controller.closeTableMenu();
                }
              },
              child: Stack(
                children: [
                  Column(
                    children: [
                      const SizedBox(height: 4),
                      GfsSearchField(
                        query: meta.query,
                        focusNode: _searchFocus,
                        onChanged: _controller.queryChanged,
                        onClear: _controller.clearSearch,
                      ),
                      const SizedBox(height: 4),
                      GfsMetricsBand(meta: meta),
                      GfsFilterBar(
                        meta: meta,
                        onRange: _controller.setOnlyForks,
                        onFilter: _controller.setFilter,
                        onCheck: _controller.checkStatus,
                        onSync: _controller.requestSync,
                        onColumns: () => setState(() => _columnsOpen = true),
                      ),
                      const SizedBox(height: 6),
                      Expanded(
                        child: ValueListenableBuilder<RepoListState>(
                          valueListenable: _controller.listN,
                          builder: (context, list, _) {
                            return GfsRepoList(
                              meta: meta,
                              list: list,
                              scrollController: _scroll,
                              onSelectAll: _controller.selectAllVisible,
                              onCheck: (row, checked) =>
                                  _controller.setSyncSelected(row.id, checked),
                              onOpen: (_, row) {
                                _controller.selectDetail(row.id);
                              },
                              onLongPress: (index, _) =>
                                  _controller.openRowMenu(index, null, 0, 0),
                              onReload: _controller.loadRepos,
                              onGoTokens: () => _controller.setPage('tokens'),
                              onOpenColumns: () =>
                                  setState(() => _columnsOpen = true),
                            );
                          },
                        ),
                      ),
                    ],
                  ),
                  if (detail != null)
                    AnimatedPositioned(
                      duration: MediaQuery.disableAnimationsOf(context)
                          ? Duration.zero
                          : detailsDuration,
                      curve: easeMove,
                      left: side ? null : 8,
                      right: side ? (detailOpen ? 8 : -sideWidth - 8) : 8,
                      top: side ? 8 : null,
                      bottom: side ? 8 : (detailOpen ? 8 : -sheetHeight),
                      width: side ? sideWidth : null,
                      height: side ? null : sheetHeight,
                      child: IgnorePointer(
                        ignoring: !detailOpen,
                        child: GfsDetailPanel(
                          side: side,
                          detail: detail,
                          onClose: _controller.toggleDetails,
                          onOpen: () =>
                              _controller.openExternal(detail.htmlUrl),
                          onCheck: () => _controller.checkSingle(detail.id),
                          onSync: () => _controller.syncSingle(detail.id),
                          onOpenUrl: (url) => _controller.openExternal(url),
                        ),
                      ),
                    ),
                  ValueListenableBuilder<MetaSnapshot>(
                    valueListenable: _controller.metaN,
                    builder: (context, meta, _) {
                      final menu = meta.menu;
                      return AnimatedSwitcher(
                        duration: const Duration(milliseconds: 220),
                        switchInCurve: easeMove,
                        switchOutCurve: easeMove,
                        transitionBuilder: (child, animation) =>
                            GfsSheetTransition(
                              animation: animation,
                              child: child,
                            ),
                        child: menu == null
                            ? const SizedBox.shrink()
                            : GfsActionSheet(
                                key: ValueKey(
                                  'menu-${menu.heading}-${menu.openSub}',
                                ),
                                menu: menu,
                                onItem: (index, sub) =>
                                    _controller.menuClick(index, sub: sub),
                                onBack: _controller.menuBack,
                                onClose: _controller.closeTableMenu,
                              ),
                      );
                    },
                  ),
                  if (_columnsOpen)
                    GfsColumnsSheet(
                      meta: meta,
                      onSort: (key, descending) =>
                          _controller.setSort(key, descending: descending),
                      onToggleColumn: _controller.toggleRepoColumn,
                      onMove: _controller.moveColumn,
                      onAutoWidth: _controller.setRepoAutoWidth,
                      onFullWidth: _controller.toggleRepoFullWidth,
                      onReset: _controller.resetRepoColumns,
                      onClose: () => setState(() => _columnsOpen = false),
                    ),
                ],
              ),
            );
          },
        );
      },
    );
  }
}
