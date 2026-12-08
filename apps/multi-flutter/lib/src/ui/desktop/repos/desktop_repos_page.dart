import 'dart:math' as math;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../../bridge/dto.dart';
import '../../../state/app_controller.dart';
import '../../../theme/desktop_metrics.dart';
import '../../../theme/gfs_theme.dart';
import '../../../theme/tokens.dart';
import '../../widgets/gfs_widgets.dart';
import '../desktop_widgets.dart';

class DesktopReposPage extends StatefulWidget {
  const DesktopReposPage({super.key, required this.controller});

  final AppController controller;

  @override
  State<DesktopReposPage> createState() => _DesktopReposPageState();
}

class _DesktopReposPageState extends State<DesktopReposPage> {
  double _detailsWidth = GfsLayout.detailsWidth;
  bool _draggingDetails = false;
  double _dragOriginX = 0;
  double _dragStartWidth = GfsLayout.detailsWidth;

  @override
  Widget build(BuildContext context) {
    final controller = widget.controller;
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: controller.metaN,
      builder: (context, meta, _) {
        return ValueListenableBuilder<RepoListState>(
          valueListenable: controller.listN,
          builder: (context, list, _) {
            final showDetails = meta.detailsShown;
            final width = showDetails
                ? (meta.detailsWidth.clamp(300.0, 560.0))
                : 0.0;
            if (!_draggingDetails) _detailsWidth = width;
            return LayoutBuilder(
              builder: (context, constraints) {
                // Rust 的 viewport 是整窗逻辑宽度（含导航栏），GPUI 也是按
                // window.viewport_size 写入；这里必须用 MediaQuery 而不是
                // 内容区 constraints，否则名称列会被重复扣掉导航宽度。
                controller.syncViewport(MediaQuery.sizeOf(context).width);
                return Padding(
                  padding: const EdgeInsets.all(GfsLayout.pagePadding),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      DesktopPageHeader(
                        title: '仓库',
                        subtitle: '批量同步 Fork 到上游默认分支',
                        actions: [
                          DesktopButton(
                            label: '重新加载仓库',
                            icon: 'refresh-cw',
                            busy: meta.loading,
                            onPressed: meta.loading
                                ? null
                                : controller.loadRepos,
                          ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      _MetricsBand(meta: meta),
                      const SizedBox(height: 12),
                      Expanded(
                        // 表格与详情共处一张卡片：单一圆角/描边，接缝只画一条分隔线。
                        child: Container(
                          decoration: BoxDecoration(
                            color: paletteLayer(context),
                            borderRadius: BorderRadius.circular(
                              GfsLayout.cardRadius,
                            ),
                            border: Border.all(color: context.palette.stroke),
                          ),
                          clipBehavior: Clip.antiAlias,
                          child: Row(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [
                              Expanded(
                                child: _RepoTableArea(
                                  controller: controller,
                                  meta: meta,
                                  list: list,
                                  onDetailsResizeStart: (x) {
                                    setState(() => _draggingDetails = true);
                                    controller.beginDetailsDrag(x);
                                  },
                                  onDetailsResize: controller.dragDetails,
                                  onDetailsResizeEnd: () {
                                    controller.endDetailsDrag();
                                    setState(() => _draggingDetails = false);
                                  },
                                ),
                              ),
                              if (showDetails)
                                AnimatedContainer(
                                  duration:
                                      _draggingDetails ||
                                          context.gfs.reduceMotion
                                      ? Duration.zero
                                      : const Duration(
                                          milliseconds:
                                              GfsDesktop.detailsTransitionMs,
                                        ),
                                  width: _draggingDetails
                                      ? _detailsWidth
                                      : width,
                                  child: Stack(
                                    clipBehavior: Clip.none,
                                    children: [
                                      Positioned.fill(
                                        child: _DetailsPane(
                                          controller: controller,
                                          meta: meta,
                                        ),
                                      ),
                                      Positioned(
                                        left: -4,
                                        top: 0,
                                        bottom: 0,
                                        width: 8,
                                        child: _DetailsSplitter(
                                          dragging: _draggingDetails,
                                          onStart: (globalX) {
                                            setState(() {
                                              _draggingDetails = true;
                                              _dragOriginX = globalX;
                                              _dragStartWidth =
                                                  meta.detailsWidth;
                                            });
                                            controller.beginDetailsDrag(
                                              globalX,
                                            );
                                          },
                                          onUpdate: (globalX) {
                                            final next =
                                                (_dragStartWidth -
                                                        (globalX -
                                                            _dragOriginX))
                                                    .clamp(300.0, 560.0);
                                            setState(
                                              () => _detailsWidth = next,
                                            );
                                            controller.dragDetails(globalX);
                                          },
                                          onEnd: () {
                                            controller.endDetailsDrag();
                                            setState(
                                              () => _draggingDetails = false,
                                            );
                                          },
                                          onReset: controller.resetDetailsWidth,
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                            ],
                          ),
                        ),
                      ),
                    ],
                  ),
                );
              },
            );
          },
        );
      },
    );
  }

  Color paletteLayer(BuildContext context) => context.palette.layer;
}

class _MetricsBand extends StatelessWidget {
  const _MetricsBand({required this.meta});

  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final selected = meta.selectedIds.length;
    return Container(
      height: GfsLayout.metricsHeight,
      decoration: BoxDecoration(
        color: palette.surface,
        borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
        border: Border.all(color: palette.stroke),
      ),
      clipBehavior: Clip.antiAlias,
      child: Row(
        children: [
          _MetricCell(
            label: '仓库总数',
            value: '${meta.repoCount}',
            hint: '已加载到本地的仓库',
            color: palette.ink,
            divided: false,
          ),
          _MetricCell(
            label: 'Fork 数',
            value: '${meta.forkCount}',
            hint: '可检查与同步的 Fork',
            color: palette.accent,
            divided: true,
          ),
          _MetricCell(
            label: '落后上游',
            value: '${meta.counts.behind}',
            hint: '默认分支落后于上游',
            color: palette.warning,
            divided: true,
          ),
          _MetricCell(
            label: '已选 Fork',
            value: '$selected',
            hint: '将参与批量同步',
            color: palette.accent,
            divided: true,
          ),
        ],
      ),
    );
  }
}

class _MetricCell extends StatelessWidget {
  const _MetricCell({
    required this.label,
    required this.value,
    required this.hint,
    required this.color,
    required this.divided,
  });

  final String label;
  final String value;
  final String hint;
  final Color color;
  final bool divided;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Expanded(
      child: Container(
        height: double.infinity,
        padding: const EdgeInsets.symmetric(horizontal: 12),
        decoration: BoxDecoration(
          border: divided
              ? Border(left: BorderSide(color: palette.stroke))
              : null,
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            SizedBox(
              height: context.type.size(12) * 1.4,
              child: Row(
                children: [
                  GfsStatusDot(color: color, size: 6),
                  const SizedBox(width: 6),
                  Text(
                    label,
                    style: context.type.style(12, color: palette.muted),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 3),
            Text(
              value,
              maxLines: 1,
              style: context.type.display(22, color: palette.ink),
            ),
            const SizedBox(height: 3),
            Text(
              hint,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(12, color: palette.muted),
            ),
          ],
        ),
      ),
    );
  }
}

class _RepoTableArea extends StatefulWidget {
  const _RepoTableArea({
    required this.controller,
    required this.meta,
    required this.list,
    required this.onDetailsResizeStart,
    required this.onDetailsResize,
    required this.onDetailsResizeEnd,
  });

  final AppController controller;
  final MetaSnapshot meta;
  final RepoListState list;
  final ValueChanged<double> onDetailsResizeStart;
  final ValueChanged<double> onDetailsResize;
  final VoidCallback onDetailsResizeEnd;

  @override
  State<_RepoTableArea> createState() => _RepoTableAreaState();
}

class _RepoTableAreaState extends State<_RepoTableArea> {
  final _vertical = ScrollController();
  double _scrollX = 0;
  final Map<String, double> _widths = {};

  /// Rust 侧最近一次下发的列宽；Rust 值变化（自动宽度/恢复默认/全宽）
  /// 时丢弃本地覆盖，避免一次拖拽后永久屏蔽状态机的列宽更新。
  final Map<String, double> _baseWidths = {};
  String? _resizeKey;
  double _resizeOriginX = 0;
  double _resizeOriginWidth = 0;
  int? _reorderFrom;
  int? _reorderTarget;
  double _reorderX = 0;

  @override
  void initState() {
    super.initState();
    _rememberWidths(widget.meta);
    widget.controller.fitColumnN.addListener(_onFitColumn);
  }

  @override
  void didUpdateWidget(covariant _RepoTableArea oldWidget) {
    super.didUpdateWidget(oldWidget);
    _rememberWidths(widget.meta);
  }

  void _rememberWidths(MetaSnapshot meta) {
    for (final column in meta.columns) {
      final previous = _baseWidths[column.key];
      if (previous == null || (previous - column.width).abs() > 0.01) {
        _baseWidths[column.key] = column.width;
        _widths.remove(column.key);
      }
    }
  }

  void _onFitColumn() {
    final request = widget.controller.fitColumnN.value;
    if (request == null) return;
    // 菜单点击会同步触发 refresh，适配必须在当前帧布局完成后测量。
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      _fitColumn(request.key, widget.meta, widget.list);
    });
  }

  double _widthOf(ColumnDto column) => _widths[column.key] ?? column.width;

  static const _minWidths = {
    'name': GfsLayout.nameMinWidth,
    'status': 90.0,
    'updated': 86.0,
    'description': 120.0,
    'homepage': 70.0,
  };

  static const _maxWidths = {
    'name': GfsLayout.nameMaxWidth,
    'status': 320.0,
    'updated': 240.0,
    'description': 800.0,
    'homepage': 360.0,
  };

  void _beginResize(String key, double globalX) {
    _resizeKey = key;
    _resizeOriginX = globalX;
    var origin = _widths[key] ?? 0;
    for (final column in widget.meta.columns) {
      if (column.key == key) {
        origin = _widthOf(column);
        break;
      }
    }
    _resizeOriginWidth = origin;
  }

  void _updateResize(String key, double globalX) {
    final min = _minWidths[key] ?? 60;
    final max = _maxWidths[key] ?? 900;
    final width = (_resizeOriginWidth + (globalX - _resizeOriginX)).clamp(
      min,
      max,
    );
    setState(() => _widths[key] = width.toDouble());
  }

  /// 鼠标滚轮滑行：小增量（触摸板）直接跟手，大增量按 6–12 帧动画推进。
  void _glideVertical(double delta) {
    if (!_vertical.hasClients) return;
    final position = _vertical.position;
    final target = (position.pixels + delta).clamp(
      0.0,
      position.maxScrollExtent,
    );
    if (delta.abs() < 40) {
      _vertical.jumpTo(target);
      return;
    }
    final distance = (target - position.pixels).abs();
    final frames = (12 + (distance - 120) * (6 - 12) / (480 - 120)).clamp(
      6.0,
      12.0,
    );
    _vertical.animateTo(
      target,
      duration: Duration(microseconds: (frames / 60 * 1000000).round()),
      curve: Curves.easeOutCubic,
    );
  }

  void _endResize() {
    final key = _resizeKey;
    _resizeKey = null;
    final width = key == null ? null : _widths[key];
    if (key != null && width != null) {
      widget.controller.setColumnWidth(key, width);
    }
  }

  Future<void> _fitColumn(
    String key,
    MetaSnapshot meta,
    RepoListState list,
  ) async {
    final width = _measureFit(context, key, meta, list);
    setState(() => _widths[key] = width);
    widget.controller.setColumnWidth(key, width);
  }

  void _beginReorder(int index) {
    setState(() {
      _reorderFrom = index;
      _reorderTarget = index;
      _reorderX = 0;
    });
  }

  void _updateReorder(int index, double deltaX, List<ColumnDto> rest) {
    var target = index;
    var remaining = deltaX;
    if (deltaX > 0) {
      while (target < rest.length - 1) {
        final width = _widthOf(rest[target]);
        if (remaining <= width / 2) break;
        remaining -= width;
        target++;
      }
    } else {
      while (target > 0) {
        final width = _widthOf(rest[target - 1]);
        if (-remaining <= width / 2) break;
        remaining += width;
        target--;
      }
    }
    var x = 0.0;
    for (var i = 0; i < target; i++) {
      x += _widthOf(rest[i]);
    }
    setState(() {
      _reorderTarget = target;
      _reorderX = x;
    });
  }

  void _endReorder() {
    final from = _reorderFrom;
    final to = _reorderTarget;
    setState(() {
      _reorderFrom = null;
      _reorderTarget = null;
      _reorderX = 0;
    });
    if (from == null || to == null || to == from || to == from + 1) return;
    widget.controller.moveColumn(2 + from, 2 + to);
  }

  double _measureFit(
    BuildContext context,
    String key,
    MetaSnapshot meta,
    RepoListState list,
  ) {
    final type = context.type;
    double measure(TextStyle style, String text) {
      if (text.isEmpty) return 0;
      final painter = TextPainter(
        text: TextSpan(text: text, style: style),
        textDirection: TextDirection.ltr,
        maxLines: 1,
        textScaler: TextScaler.noScaling,
      )..layout();
      return painter.width;
    }

    final column = meta.columns.firstWhere((column) {
      return column.key == key;
    }, orElse: () => meta.columns.first);
    var width = measure(type.style(12), column.label);
    if (const [
      'name',
      'status',
      'updated',
      'description',
      'homepage',
    ].contains(key)) {
      width += 14; // 排序箭头 + 间距
    }
    final summary = key == 'name'
        ? '${meta.viewLen} 个仓库'
        : key == 'status'
        ? '${meta.counts.behind} 落后'
        : key == 'updated'
        ? (list.rows.isEmpty ? '—' : list.rows.first.updated)
        : null;
    if (summary != null) {
      width = math.max(width, measure(type.display(15), summary));
    }
    for (final row in list.rows) {
      final value = switch (key) {
        'name' =>
          16 +
              8 +
              measure(type.style(13), row.name) +
              6 +
              measure(type.style(12), row.owner),
        'status' => 7 + 7 + measure(type.style(12), row.statusText),
        'updated' => measure(type.style(12), row.updated),
        'description' => measure(type.style(12), row.description ?? '—'),
        'homepage' => measure(
          type.style(12),
          row.homepageLabel ?? row.homepageUrl ?? '—',
        ),
        _ => 0.0,
      };
      width = math.max(width, value.toDouble());
    }
    width += 20;
    final min = _minWidths[key] ?? 60;
    final max = _maxWidths[key] ?? 900;
    return width.clamp(min, max).toDouble();
  }

  @override
  void dispose() {
    widget.controller.fitColumnN.removeListener(_onFitColumn);
    _vertical.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final meta = widget.meta;
    final list = widget.list;
    // 键盘移动详情行后，把该行滚到视口顶部（只消费一次）。
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final target = widget.controller.takeScrollTarget();
      if (target != null && _vertical.hasClients) {
        final max = _vertical.position.maxScrollExtent;
        _vertical.jumpTo(
          (target * GfsLayout.rowHeight).clamp(0.0, max).toDouble(),
        );
      }
    });
    return LayoutBuilder(
      builder: (context, constraints) => Column(
        children: [
          _Toolbar(
            controller: widget.controller,
            meta: meta,
            tableWidth: constraints.maxWidth,
          ),
          Expanded(child: _tableBody(context, meta, list)),
        ],
      ),
    );
  }

  Widget _tableBody(
    BuildContext context,
    MetaSnapshot meta,
    RepoListState list,
  ) {
    if (meta.activeTokenName == null && meta.tokens.isEmpty && !meta.fixture) {
      return _NoTokenState(controller: widget.controller);
    }
    if (meta.loading) {
      return const _LoadingState();
    }
    if (list.rows.isEmpty) {
      return const _EmptyState();
    }
    final columns = _orderedColumns(meta);
    final nameColumn = columns.firstWhere(
      (column) => column.key == 'name',
      orElse: () => columns.first,
    );
    final rest = columns.where((column) => column.key != 'name').toList();
    final selectWidth = GfsLayout.selectWidth;
    final nameWidth = _widthOf(nameColumn);
    final fixedWidth = selectWidth + nameWidth;
    return LayoutBuilder(
      builder: (context, constraints) {
        final restWidth = math.max(0.0, constraints.maxWidth - fixedWidth);
        final contentWidth = rest.fold<double>(
          0,
          (sum, c) => sum + _widthOf(c),
        );
        final maxScroll = math.max(0.0, contentWidth - restWidth);
        return Column(
          children: [
            Container(
              height: GfsLayout.headerHeight,
              decoration: BoxDecoration(
                border: Border(
                  bottom: BorderSide(color: context.palette.stroke),
                ),
              ),
              child: Row(
                children: [
                  SizedBox(
                    width: selectWidth,
                    child: Center(
                      child: DesktopCheckbox(
                        checked: meta.allVisibleSelected,
                        indeterminate:
                            !meta.allVisibleSelected &&
                            meta.visibleSelected > 0,
                        onChanged: widget.controller.selectAllVisible,
                      ),
                    ),
                  ),
                  _HeaderCell(
                    column: nameColumn,
                    summary: '${meta.viewLen} 个仓库',
                    width: nameWidth,
                    sortKey: 'name',
                    sort: meta.sortKey,
                    descending: meta.sortDescending,
                    onTap: () => _sort(meta, 'name'),
                    onMenu: (position) => widget.controller.openHeaderMenu(
                      'name',
                      position.dx,
                      position.dy,
                    ),
                    onResizeStart: (x) => _beginResize('name', x),
                    onResize: (x) => _updateResize('name', x),
                    onResizeEnd: _endResize,
                    onFit: () => _fitColumn('name', meta, list),
                  ),
                  Expanded(
                    child: ClipRect(
                      child: OverflowBox(
                        alignment: Alignment.centerLeft,
                        maxWidth: double.infinity,
                        child: Transform.translate(
                          offset: Offset(-_scrollX, 0),
                          child: Stack(
                            clipBehavior: Clip.none,
                            children: [
                              Row(
                                children: [
                                  for (var i = 0; i < rest.length; i++)
                                    _HeaderCell(
                                      column: rest[i],
                                      summary: _summary(
                                        rest[i].key,
                                        meta,
                                        list,
                                      ),
                                      width: _widthOf(rest[i]),
                                      sortKey: rest[i].key,
                                      sort: meta.sortKey,
                                      descending: meta.sortDescending,
                                      onTap: () => _sort(meta, rest[i].key),
                                      onMenu: (position) =>
                                          widget.controller.openHeaderMenu(
                                            rest[i].key,
                                            position.dx,
                                            position.dy,
                                          ),
                                      onResizeStart: (x) =>
                                          _beginResize(rest[i].key, x),
                                      onResize: (x) =>
                                          _updateResize(rest[i].key, x),
                                      onResizeEnd: _endResize,
                                      onFit: () =>
                                          _fitColumn(rest[i].key, meta, list),
                                      onReorderStart: () => _beginReorder(i),
                                      onReorder: (dx) =>
                                          _updateReorder(i, dx, rest),
                                      onReorderEnd: _endReorder,
                                    ),
                                ],
                              ),
                              if (_reorderFrom != null)
                                Positioned(
                                  left: _reorderX - 1,
                                  top: 4,
                                  bottom: 4,
                                  width: 2,
                                  child: const ColoredBox(
                                    color: Color(0xFF3B82F6),
                                  ),
                                ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
            Expanded(
              child: Stack(
                children: [
                  Listener(
                    onPointerSignal: (event) {
                      if (event is! PointerScrollEvent) return;
                      final dy = event.scrollDelta.dy;
                      if (HardwareKeyboard.instance.isShiftPressed) {
                        setState(() {
                          _scrollX = (_scrollX + dy).clamp(0.0, maxScroll);
                        });
                        return;
                      }
                      _glideVertical(dy);
                    },
                    child: ListView.builder(
                      controller: _vertical,
                      physics: const NeverScrollableScrollPhysics(),
                      itemExtent: GfsLayout.rowHeight,
                      itemCount: list.rows.length,
                      itemBuilder: (context, index) {
                        final row = list.rows[index];
                        return _RepoRow(
                          row: row,
                          index: index,
                          selected: list.selected.contains(row.id),
                          detail: list.detailId == row.id,
                          scrollX: _scrollX,
                          fixedWidth: fixedWidth,
                          selectWidth: selectWidth,
                          nameWidth: nameWidth,
                          columns: rest,
                          widths: {
                            for (final column in rest)
                              column.key: _widthOf(column),
                          },
                          controller: widget.controller,
                        );
                      },
                    ),
                  ),
                  Positioned(
                    right: 0,
                    top: 0,
                    bottom: maxScroll > 0 ? 10 : 0,
                    width: 10,
                    child: _VerticalBar(controller: _vertical),
                  ),
                  if (maxScroll > 0)
                    Positioned(
                      left: 0,
                      right: 0,
                      bottom: 0,
                      child: _HorizontalBar(
                        scroll: _scrollX,
                        maxScroll: maxScroll,
                        viewport: restWidth,
                        onChanged: (value) => setState(() => _scrollX = value),
                      ),
                    ),
                ],
              ),
            ),
          ],
        );
      },
    );
  }

  List<ColumnDto> _orderedColumns(MetaSnapshot meta) {
    final byKey = {for (final column in meta.columns) column.key: column};
    final ordered = <ColumnDto>[];
    for (final key in meta.layout.order) {
      final column = byKey.remove(key);
      if (column != null && !column.hidden) ordered.add(column);
    }
    ordered.addAll(byKey.values.where((column) => !column.hidden));
    if (ordered.isEmpty) {
      return [
        ColumnDto(
          key: 'name',
          label: '名称',
          description: '',
          width: 280,
          hidden: false,
        ),
      ];
    }
    return ordered;
  }

  String? _summary(String key, MetaSnapshot meta, RepoListState list) {
    switch (key) {
      case 'name':
        return '${meta.viewLen} 个仓库';
      case 'status':
        return '${meta.counts.behind} 落后';
      case 'updated':
        return list.rows.isEmpty ? '—' : list.rows.first.updated;
      default:
        return null;
    }
  }

  void _sort(MetaSnapshot meta, String key) {
    final descending = meta.sortKey == key ? !meta.sortDescending : false;
    widget.controller.setSort(key, descending: descending);
  }
}

class _Toolbar extends StatelessWidget {
  const _Toolbar({
    required this.controller,
    required this.meta,
    required this.tableWidth,
  });

  final AppController controller;
  final MetaSnapshot meta;
  final double tableWidth;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final scale = context.type.size(13) / 13;
    final style = tableWidth >= GfsDesktop.segmentFullThreshold * scale
        ? DesktopSegmentStyle.full
        : tableWidth >= GfsDesktop.segmentNoCountsThreshold * scale
        ? DesktopSegmentStyle.withoutCounts
        : DesktopSegmentStyle.icons;
    final compactActions =
        tableWidth < GfsDesktop.compactActionsThreshold * scale;
    final busy = meta.loading || meta.checking || meta.syncing;
    return Container(
      height: GfsDesktop.toolbarHeight,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        children: [
          DesktopSegmented(
            segments: const [
              DesktopSegment(key: 'fork', label: 'Fork', icon: 'git-fork'),
              DesktopSegment(key: 'all', label: '全部', icon: 'list'),
            ],
            selected: meta.onlyForks ? 'fork' : 'all',
            style: style,
            onSelected: (value) => controller.setOnlyForks(value == 'fork'),
          ),
          const SizedBox(width: 12),
          Container(width: 1, height: 20, color: palette.stroke),
          const SizedBox(width: 12),
          DesktopSegmented(
            segments: [
              DesktopSegment(
                key: 'all',
                label: '全部',
                icon: 'list',
                count: meta.counts.all,
              ),
              DesktopSegment(
                key: 'behind',
                label: '落后',
                icon: 'arrow-down',
                count: meta.counts.behind,
              ),
              DesktopSegment(
                key: 'ahead',
                label: '领先',
                icon: 'arrow-up',
                count: meta.counts.ahead,
              ),
              DesktopSegment(
                key: 'latest',
                label: '最新',
                icon: 'check',
                count: meta.counts.latest,
              ),
              DesktopSegment(
                key: 'problem',
                label: '异常',
                icon: 'circle-alert',
                count: meta.counts.problem,
              ),
            ],
            selected: meta.filter,
            style: style,
            onSelected: controller.setFilter,
          ),
          const Spacer(),
          if (compactActions) ...[
            DesktopIconButton(
              icon: 'refresh-cw',
              busy: meta.checking,
              tooltip: '检查状态',
              onPressed: busy ? null : controller.checkStatus,
            ),
            const SizedBox(width: 8),
            DesktopIconButton(
              icon: 'git-fork',
              tone: DesktopTone.accent,
              tooltip: '同步选中 (${meta.selectedIds.length})',
              onPressed: busy ? null : controller.requestSync,
            ),
          ] else ...[
            DesktopButton(
              label: '检查状态',
              icon: 'refresh-cw',
              busy: meta.checking,
              onPressed: busy ? null : controller.checkStatus,
            ),
            const SizedBox(width: 8),
            DesktopButton(
              label: '同步选中 (${meta.selectedIds.length})',
              icon: 'git-fork',
              tone: DesktopTone.accent,
              onPressed: busy ? null : controller.requestSync,
            ),
          ],
          const SizedBox(width: 8),
          DesktopIconButton(
            icon: 'panel-right',
            toggled: meta.detailsShown,
            tooltip: '显示或隐藏详情栏',
            onPressed: controller.toggleDetails,
          ),
        ],
      ),
    );
  }
}

class _HeaderCell extends StatefulWidget {
  const _HeaderCell({
    required this.column,
    required this.summary,
    required this.width,
    required this.sortKey,
    required this.sort,
    required this.descending,
    required this.onTap,
    required this.onMenu,
    required this.onResizeStart,
    required this.onResize,
    required this.onResizeEnd,
    required this.onFit,
    this.onReorderStart,
    this.onReorder,
    this.onReorderEnd,
  });

  final ColumnDto column;
  final String? summary;
  final double width;
  final String sortKey;
  final String sort;
  final bool descending;
  final VoidCallback onTap;
  final ValueChanged<Offset> onMenu;
  final ValueChanged<double> onResizeStart;
  final ValueChanged<double> onResize;
  final VoidCallback onResizeEnd;
  final VoidCallback onFit;
  final VoidCallback? onReorderStart;
  final ValueChanged<double>? onReorder;
  final VoidCallback? onReorderEnd;

  @override
  State<_HeaderCell> createState() => _HeaderCellState();
}

class _HeaderCellState extends State<_HeaderCell> {
  bool _hover = false;
  bool _edgeHover = false;
  bool _dragging = false;
  double _reorderStartX = 0;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final active = widget.sort == widget.sortKey;
    final right =
        widget.column.key == 'status' || widget.column.key == 'updated';
    return SizedBox(
      width: widget.width,
      height: GfsLayout.headerHeight,
      child: Stack(
        clipBehavior: Clip.none,
        children: [
          Positioned.fill(
            child: MouseRegion(
              cursor: SystemMouseCursors.click,
              onEnter: (_) => setState(() => _hover = true),
              onExit: (_) => setState(() => _hover = false),
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTap: widget.onTap,
                onSecondaryTapDown: (details) =>
                    widget.onMenu(details.globalPosition),
                onHorizontalDragStart: widget.onReorderStart == null
                    ? null
                    : (details) {
                        _reorderStartX = details.globalPosition.dx;
                        widget.onReorderStart!();
                      },
                onHorizontalDragUpdate: widget.onReorder == null
                    ? null
                    : (details) => widget.onReorder!(
                        details.globalPosition.dx - _reorderStartX,
                      ),
                onHorizontalDragEnd: widget.onReorderEnd == null
                    ? null
                    : (_) => widget.onReorderEnd!(),
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 10,
                    vertical: 4,
                  ),
                  decoration: BoxDecoration(
                    color: _hover ? palette.hover : Colors.transparent,
                    borderRadius: BorderRadius.circular(4),
                  ),
                  child: ClipRect(
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.end,
                      crossAxisAlignment: right
                          ? CrossAxisAlignment.end
                          : CrossAxisAlignment.start,
                      children: [
                        if (widget.summary != null)
                          Text(
                            widget.summary!,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.type.display(
                              15,
                              color: palette.ink,
                              height: 1.25,
                            ),
                          ),
                        const SizedBox(height: 2),
                        Row(
                          mainAxisAlignment: right
                              ? MainAxisAlignment.end
                              : MainAxisAlignment.start,
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Text(
                              widget.column.label,
                              maxLines: 1,
                              style: context.type.style(
                                12,
                                color: active ? palette.ink : palette.muted,
                              ),
                            ),
                            if (active) ...[
                              const SizedBox(width: 2),
                              GfsIcon(
                                widget.descending
                                    ? 'chevron-down'
                                    : 'chevron-up',
                                size: 12,
                                color: palette.ink,
                              ),
                            ],
                          ],
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
          // 列右缘 4px 命中区：悬停/拖动画 2px 指示线，双击自适应宽度。
          Positioned(
            right: 0,
            top: 0,
            bottom: 0,
            width: 8,
            child: MouseRegion(
              cursor: SystemMouseCursors.resizeColumn,
              onEnter: (_) => setState(() => _edgeHover = true),
              onExit: (_) => setState(() => _edgeHover = false),
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onDoubleTap: widget.onFit,
                onHorizontalDragStart: (details) {
                  setState(() => _dragging = true);
                  widget.onResizeStart(details.globalPosition.dx);
                },
                onHorizontalDragUpdate: (details) =>
                    widget.onResize(details.globalPosition.dx),
                onHorizontalDragEnd: (_) {
                  setState(() => _dragging = false);
                  widget.onResizeEnd();
                },
                onHorizontalDragCancel: () {
                  setState(() => _dragging = false);
                  widget.onResizeEnd();
                },
                child: _edgeHover || _dragging
                    ? Align(
                        alignment: Alignment.centerRight,
                        child: Container(
                          width: 2,
                          height: GfsLayout.headerHeight - 12,
                          color: _dragging
                              ? palette.accent
                              : palette.accent.withValues(alpha: 0.8),
                        ),
                      )
                    : const SizedBox.expand(),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _RepoRow extends StatefulWidget {
  const _RepoRow({
    required this.row,
    required this.index,
    required this.selected,
    required this.detail,
    required this.scrollX,
    required this.fixedWidth,
    required this.selectWidth,
    required this.nameWidth,
    required this.columns,
    required this.widths,
    required this.controller,
  });

  final RowDto row;
  final int index;
  final bool selected;
  final bool detail;
  final double scrollX;
  final double fixedWidth;
  final double selectWidth;
  final double nameWidth;
  final List<ColumnDto> columns;

  /// 表头当前实际使用的列宽；拖动过程中必须与表头同源，否则单元格错位。
  final Map<String, double> widths;
  final AppController controller;

  @override
  State<_RepoRow> createState() => _RepoRowState();
}

class _RepoRowState extends State<_RepoRow> {
  bool _hover = false;

  /// 右键命中的列：先扣掉固定选择列与名称列，再按水平滚动偏移换算。
  String? _columnAt(double localX) {
    final nameStart = widget.selectWidth;
    if (localX >= nameStart && localX < nameStart + widget.nameWidth) {
      return 'name';
    }
    var x = localX - (widget.selectWidth + widget.nameWidth) + widget.scrollX;
    for (final column in widget.columns) {
      final width = widget.widths[column.key] ?? column.width;
      if (x < width) return column.key;
      x -= width;
    }
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final row = widget.row;
    final background = widget.detail
        ? palette.accent.withValues(alpha: 0.15)
        : widget.selected
        ? palette.hover
        : (_hover ? palette.hover : Colors.transparent);
    return MouseRegion(
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () {
          if (widget.detail) {
            widget.controller.selectDetail(row.id);
          } else {
            widget.controller.showDetail(row.id);
          }
        },
        onSecondaryTapDown: (details) {
          widget.controller.openRowMenu(
            widget.index,
            _columnAt(details.localPosition.dx),
            details.globalPosition.dx,
            details.globalPosition.dy,
          );
        },
        child: Stack(
          children: [
            Container(
              height: GfsLayout.rowHeight,
              color: background,
              child: Row(
                children: [
                  SizedBox(
                    width: widget.selectWidth,
                    child: Center(
                      child: row.fork
                          ? DesktopCheckbox(
                              checked: widget.selected,
                              onChanged: (checked) => widget.controller
                                  .setSyncSelected(row.id, checked),
                            )
                          : const SizedBox.shrink(),
                    ),
                  ),
                  _NameCell(row: row, width: widget.nameWidth),
                  Expanded(
                    child: ClipRect(
                      child: OverflowBox(
                        alignment: Alignment.centerLeft,
                        maxWidth: double.infinity,
                        child: Transform.translate(
                          offset: Offset(-widget.scrollX, 0),
                          child: Row(
                            children: [
                              for (final column in widget.columns)
                                _Cell(
                                  row: row,
                                  column: column,
                                  width:
                                      widget.widths[column.key] ?? column.width,
                                  controller: widget.controller,
                                ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
            if (widget.detail)
              Positioned(
                left: 0,
                top: 8,
                bottom: 8,
                child: Container(
                  width: 3,
                  decoration: BoxDecoration(
                    color: palette.accent,
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

class _NameCell extends StatelessWidget {
  const _NameCell({required this.row, required this.width});

  final RowDto row;
  final double width;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return SizedBox(
      width: width,
      height: GfsLayout.rowHeight,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 10),
        child: Row(
          children: [
            GfsIcon(
              row.fork ? 'git-fork' : 'book',
              size: 16,
              color: row.fork ? palette.accent : palette.faint,
            ),
            const SizedBox(width: 8),
            Flexible(
              child: Text(
                row.name,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: context.type.style(13, color: palette.ink),
              ),
            ),
            const SizedBox(width: 6),
            ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 180),
              child: Text(
                row.owner,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: context.type.style(12, color: palette.muted),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _Cell extends StatefulWidget {
  const _Cell({
    required this.row,
    required this.column,
    required this.width,
    required this.controller,
  });

  final RowDto row;
  final ColumnDto column;
  final double width;
  final AppController controller;

  @override
  State<_Cell> createState() => _CellState();
}

class _CellState extends State<_Cell> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final row = widget.row;
    final key = widget.column.key;
    final right = key == 'status' || key == 'updated';
    Widget content;
    switch (key) {
      case 'status':
        content = Row(
          mainAxisAlignment: MainAxisAlignment.end,
          children: [
            GfsStatusDot(color: palette.status(row.statusKind), size: 7),
            const SizedBox(width: 7),
            Flexible(
              child: Text(
                row.statusText,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: context.type.style(12, color: palette.ink),
              ),
            ),
          ],
        );
        break;
      case 'updated':
        content = Align(
          alignment: Alignment.centerRight,
          child: Text(
            row.updated,
            maxLines: 1,
            style: context.type.style(12, color: palette.muted),
          ),
        );
        break;
      case 'description':
        final empty = (row.description ?? '').isEmpty;
        content = Text(
          empty ? '—' : row.description!,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: context.type.style(
            12,
            color: empty ? palette.faint : palette.muted,
          ),
        );
        break;
      case 'homepage':
        final empty = row.homepageUrl == null;
        content = MouseRegion(
          cursor: empty ? SystemMouseCursors.basic : SystemMouseCursors.click,
          onEnter: (_) => setState(() => _hover = true),
          onExit: (_) => setState(() => _hover = false),
          child: GestureDetector(
            onTap: empty
                ? null
                : () => widget.controller.openExternal(row.homepageUrl!),
            child: Text(
              empty ? '—' : (row.homepageLabel ?? row.homepageUrl!),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(
                12,
                color: empty
                    ? palette.faint
                    : (_hover ? palette.ink : palette.accent),
              ),
            ),
          ),
        );
        break;
      default:
        content = const SizedBox.shrink();
    }
    return SizedBox(
      width: widget.width,
      height: GfsLayout.rowHeight,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 10),
        child: Align(
          alignment: right ? Alignment.centerRight : Alignment.centerLeft,
          child: content,
        ),
      ),
    );
  }
}

class _VerticalBar extends StatefulWidget {
  const _VerticalBar({required this.controller});

  final ScrollController controller;

  @override
  State<_VerticalBar> createState() => _VerticalBarState();
}

class _VerticalBarState extends State<_VerticalBar> {
  bool _hover = false;

  @override
  void initState() {
    super.initState();
    widget.controller.addListener(_redraw);
  }

  @override
  void dispose() {
    widget.controller.removeListener(_redraw);
    super.dispose();
  }

  void _redraw() {
    if (mounted) setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    if (!widget.controller.hasClients) return const SizedBox.shrink();
    return LayoutBuilder(
      builder: (context, constraints) {
        final position = widget.controller.position;
        final max = position.maxScrollExtent;
        final viewport = position.viewportDimension;
        final total = viewport + max;
        final height = constraints.maxHeight;
        final thumbHeight = total <= 0
            ? height
            : math.max(17.0, viewport / total * height);
        final travel = math.max(0.0, height - thumbHeight);
        final offset = max <= 0 ? 0.0 : position.pixels / max * travel;
        final wide = _hover;
        return MouseRegion(
          onEnter: (_) => setState(() => _hover = true),
          onExit: (_) => setState(() => _hover = false),
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onVerticalDragUpdate: (details) {
              if (travel <= 0 || max <= 0) return;
              final next = (position.pixels + details.delta.dy / travel * max)
                  .clamp(0.0, max);
              widget.controller.jumpTo(next);
            },
            child: Stack(
              children: [
                Positioned(
                  right: wide ? 2 : 3,
                  top: offset,
                  width: wide ? 6 : 4,
                  height: thumbHeight,
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      color: wide
                          ? palette.scrollThumbHover
                          : palette.scrollThumb,
                      borderRadius: BorderRadius.circular(wide ? 3 : 2),
                    ),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}

class _HorizontalBar extends StatelessWidget {
  const _HorizontalBar({
    required this.scroll,
    required this.maxScroll,
    required this.viewport,
    required this.onChanged,
  });

  final double scroll;
  final double maxScroll;
  final double viewport;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final total = viewport + maxScroll;
    final thumb = math.max(17.0, viewport / total * viewport);
    final travel = math.max(0.0, viewport - thumb);
    final offset = maxScroll == 0 ? 0.0 : scroll / maxScroll * travel;
    return SizedBox(
      height: 10,
      child: Stack(
        children: [
          Positioned(
            left: offset,
            width: thumb,
            top: 3,
            bottom: 3,
            child: GestureDetector(
              onHorizontalDragUpdate: (details) {
                final next = (scroll + details.delta.dx / travel * maxScroll)
                    .clamp(0.0, maxScroll);
                onChanged(next);
              },
              child: DecoratedBox(
                decoration: BoxDecoration(
                  color: palette.scrollThumb,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _DetailsPane extends StatelessWidget {
  const _DetailsPane({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      decoration: BoxDecoration(
        color: palette.layer,
        border: Border(left: BorderSide(color: palette.stroke)),
      ),
      child: meta.detail == null
          ? _empty(context)
          : _detail(context, meta.detail!),
    );
  }

  Widget _empty(BuildContext context) {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          GfsIcon('inbox', size: 40, color: context.palette.faint),
          const SizedBox(height: 10),
          Text(
            '选择仓库',
            style: context.type.style(13.5, color: context.palette.ink),
          ),
          const SizedBox(height: 4),
          SizedBox(
            width: 320,
            child: Text(
              '单击列表中的仓库查看详细信息、上游状态与操作。',
              textAlign: TextAlign.center,
              style: context.type.style(12.5, color: context.palette.muted),
            ),
          ),
        ],
      ),
    );
  }

  Widget _detail(BuildContext context, DetailDto detail) {
    final palette = context.palette;
    final busy = meta.checking || meta.syncing;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
          decoration: BoxDecoration(
            border: Border(bottom: BorderSide(color: palette.stroke)),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  GfsIcon(
                    detail.fork ? 'git-fork' : 'book',
                    size: 20,
                    color: palette.accent,
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      detail.fullName,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: context.type.style(14, color: palette.ink),
                    ),
                  ),
                  Container(
                    height: 18,
                    padding: const EdgeInsets.symmetric(horizontal: 7),
                    decoration: BoxDecoration(
                      color: palette.hoverStrong,
                      borderRadius: BorderRadius.circular(9),
                    ),
                    alignment: Alignment.center,
                    child: Text(
                      detail.private ? 'Private' : 'Public',
                      style: context.type.style(10.5, color: palette.muted),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Text(
                detail.description.isEmpty ? '暂无描述' : detail.description,
                style: context.type.style(12, color: palette.muted),
              ),
              const SizedBox(height: 8),
              _AddressRow(label: '上游仓库', value: detail.upstreamUrl ?? '—'),
              const SizedBox(height: 4),
              _AddressRow(label: '本项目', value: detail.htmlUrl),
            ],
          ),
        ),
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    GfsStatusDot(
                      color: palette.status(detail.statusKind),
                      size: 7,
                    ),
                    const SizedBox(width: 7),
                    Text(
                      detail.statusText,
                      style: context.type.style(12.5, color: palette.ink),
                    ),
                  ],
                ),
                if (detail.statusDetail != null) ...[
                  const SizedBox(height: 12),
                  Container(
                    width: double.infinity,
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: palette.dangerTint,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(
                        color: palette.danger.withValues(alpha: 0.35),
                      ),
                    ),
                    child: Text(
                      detail.statusDetail!,
                      style: context.type.style(11.5, color: palette.ink),
                    ),
                  ),
                ],
                const SizedBox(height: 12),
                DesktopInfoRow(label: '默认分支', value: detail.defaultBranch),
                DesktopInfoRow(
                  label: '上游仓库',
                  value: detail.upstreamName ?? '—',
                ),
                DesktopInfoRow(label: '语言', value: detail.language ?? '—'),
                DesktopInfoRow(label: 'Stars', value: '${detail.stars}'),
                DesktopInfoRow(
                  label: '最新提交',
                  value: detail.latestCommit ?? '—',
                ),
                if (detail.homepage != null) ...[
                  const SizedBox(height: 12),
                  GestureDetector(
                    onTap: () => controller.openExternal(detail.homepage!),
                    child: Text(
                      detail.homepageLabel ?? detail.homepage!,
                      style: context.type.style(12, color: palette.accent),
                    ),
                  ),
                ],
              ],
            ),
          ),
        ),
        Container(
          padding: const EdgeInsets.all(12),
          decoration: BoxDecoration(
            border: Border(top: BorderSide(color: palette.stroke)),
          ),
          child: Row(
            children: [
              Expanded(
                child: DesktopButton(
                  label: '打开',
                  icon: 'square-arrow-out-up-right',
                  expand: true,
                  onPressed: () => controller.openExternal(detail.htmlUrl),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: DesktopButton(
                  label: '检查',
                  icon: 'refresh-cw',
                  busy: detail.busyCheck,
                  expand: true,
                  onPressed: busy
                      ? null
                      : () => controller.checkSingle(detail.id),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: DesktopButton(
                  label: '同步',
                  icon: 'git-fork',
                  tone: DesktopTone.accent,
                  busy: detail.busySync,
                  expand: true,
                  onPressed: busy
                      ? null
                      : () => controller.syncSingle(detail.id),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _AddressRow extends StatelessWidget {
  const _AddressRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      children: [
        SizedBox(
          width: 56,
          child: Text(
            label,
            style: context.type.style(11.5, color: palette.muted),
          ),
        ),
        Expanded(
          child: Text(
            value,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.style(11.5, color: palette.accent),
          ),
        ),
      ],
    );
  }
}

class _NoTokenState extends StatelessWidget {
  const _NoTokenState({required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          GfsIcon('key-round', size: 40, color: palette.faint),
          const SizedBox(height: 10),
          Text(
            '还没有可用的 Token',
            style: context.type.style(13.5, color: palette.ink),
          ),
          const SizedBox(height: 4),
          Text(
            '先添加一个 GitHub Personal Access Token，再加载仓库。',
            style: context.type.style(12.5, color: palette.muted),
          ),
          const SizedBox(height: 10),
          DesktopButton(
            label: '添加 Token',
            tone: DesktopTone.accent,
            onPressed: () => controller.setPage('tokens'),
          ),
        ],
      ),
    );
  }
}

class _LoadingState extends StatelessWidget {
  const _LoadingState();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          GfsSpinner(size: 40, color: palette.faint),
          const SizedBox(height: 10),
          Text('正在加载仓库…', style: context.type.style(13.5, color: palette.ink)),
          const SizedBox(height: 4),
          Text(
            '正在从 api.github.com 读取仓库列表与默认分支最新提交。',
            style: context.type.style(12.5, color: palette.muted),
          ),
        ],
      ),
    );
  }
}

class _EmptyState extends StatelessWidget {
  const _EmptyState();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          GfsIcon('inbox', size: 40, color: palette.faint),
          const SizedBox(height: 10),
          Text('暂无仓库', style: context.type.style(13.5, color: palette.ink)),
          const SizedBox(height: 4),
          Text(
            '选择一个 Token 后加载仓库，或调整搜索与筛选条件。',
            style: context.type.style(12.5, color: palette.muted),
          ),
        ],
      ),
    );
  }
}

/// 详情栏左缘 8px 拖拽带：悬停显示 2×32 握把，拖动改宽度，双击恢复默认。
class _DetailsSplitter extends StatefulWidget {
  const _DetailsSplitter({
    required this.dragging,
    required this.onStart,
    required this.onUpdate,
    required this.onEnd,
    required this.onReset,
  });

  final bool dragging;
  final ValueChanged<double> onStart;
  final ValueChanged<double> onUpdate;
  final VoidCallback onEnd;
  final VoidCallback onReset;

  @override
  State<_DetailsSplitter> createState() => _DetailsSplitterState();
}

class _DetailsSplitterState extends State<_DetailsSplitter> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return MouseRegion(
      cursor: SystemMouseCursors.resizeColumn,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onHorizontalDragStart: (details) =>
            widget.onStart(details.globalPosition.dx),
        onHorizontalDragUpdate: (details) =>
            widget.onUpdate(details.globalPosition.dx),
        onHorizontalDragEnd: (_) => widget.onEnd(),
        onHorizontalDragCancel: widget.onEnd,
        onDoubleTap: widget.onReset,
        child: Center(
          child: Opacity(
            opacity: _hover || widget.dragging ? 1 : 0,
            child: Container(
              width: 2,
              height: 32,
              decoration: BoxDecoration(
                color: widget.dragging ? palette.accent : palette.strokeStrong,
                borderRadius: BorderRadius.circular(1),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
