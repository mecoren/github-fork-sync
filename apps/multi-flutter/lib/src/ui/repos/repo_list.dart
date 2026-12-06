import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/gfs_theme.dart';
import '../widgets/gfs_widgets.dart';
import 'repo_row.dart';

/// 仓库列表：固定行高 + RepaintBoundary 的虚拟列表，500 行滚动不触发整表布局。
class GfsRepoList extends StatelessWidget {
  const GfsRepoList({
    super.key,
    required this.meta,
    required this.list,
    required this.onSelectAll,
    required this.onCheck,
    required this.onOpen,
    required this.onLongPress,
    required this.onReload,
    required this.onGoTokens,
    required this.onOpenColumns,
    required this.scrollController,
  });

  final MetaSnapshot meta;
  final RepoListState list;
  final ValueChanged<bool> onSelectAll;
  final void Function(RowDto row, bool checked) onCheck;
  final void Function(int index, RowDto row) onOpen;
  final void Function(int index, RowDto row) onLongPress;
  final VoidCallback onReload;
  final VoidCallback onGoTokens;
  final VoidCallback onOpenColumns;
  final ScrollController scrollController;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    if (meta.loading) {
      return const GfsLoadingState(label: '正在加载仓库…');
    }
    if (meta.activeTokenName == null && !meta.fixture) {
      return GfsEmptyState(
        icon: 'key-round',
        title: '请先添加 Token',
        body: '添加并选择一个 GitHub Token 后即可加载仓库。',
        action: GfsButton(
          label: '前往令牌页',
          icon: 'key-round',
          tone: GfsTone.accent,
          onPressed: onGoTokens,
        ),
      );
    }
    if (list.rows.isEmpty) {
      return GfsEmptyState(
        icon: 'inbox',
        title: '没有匹配的仓库',
        body: '调整搜索关键词或筛选条件，或重新加载仓库。',
        action: GfsButton(
          label: '重新加载仓库',
          icon: 'refresh-cw',
          onPressed: onReload,
        ),
      );
    }
    final descriptionVisible = meta.columns.any(
      (column) => column.key == 'description' && !column.hidden,
    );
    final hasDescription = list.rows.any(
      (row) => row.description != null && row.description!.isNotEmpty,
    );
    final extent = GfsRepoRow.extentFor(
      withDescription: descriptionVisible && hasDescription,
    );
    return Column(
      children: [
        _Header(
          meta: meta,
          onSelectAll: onSelectAll,
          onOpenColumns: onOpenColumns,
        ),
        Container(height: 1, color: p.stroke),
        Expanded(
          child: RefreshIndicator(
            color: p.accent,
            backgroundColor: p.surface,
            onRefresh: () async {
              onReload();
              await Future<void>.delayed(const Duration(milliseconds: 600));
            },
            child: ListView.builder(
              controller: scrollController,
              physics: const AlwaysScrollableScrollPhysics(),
              itemExtent: extent,
              itemCount: list.rows.length,
              itemBuilder: (context, index) {
                final row = list.rows[index];
                return RepaintBoundary(
                  child: GfsRepoRow(
                    row: row,
                    columns: meta.columns,
                    selected: list.selected.contains(row.id),
                    detailSelected:
                        list.detailsShown && list.detailId == row.id,
                    onTap: () => onOpen(index, row),
                    onLongPress: () => onLongPress(index, row),
                    onCheck: (checked) => onCheck(row, checked),
                  ),
                );
              },
            ),
          ),
        ),
      ],
    );
  }
}

class _Header extends StatelessWidget {
  const _Header({
    required this.meta,
    required this.onSelectAll,
    required this.onOpenColumns,
  });

  final MetaSnapshot meta;
  final ValueChanged<bool> onSelectAll;
  final VoidCallback onOpenColumns;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final sortLabel = switch (meta.sortKey) {
      'name' => '名称',
      'status' => '状态',
      'updated' => '最新提交',
      'description' => '描述',
      _ => '主页',
    };
    final some = meta.allVisibleSelected ? false : meta.visibleSelected > 0;
    return SizedBox(
      height: 44,
      child: Row(
        children: [
          const SizedBox(width: 12),
          GfsCheckbox(
            checked: meta.allVisibleSelected,
            indeterminate: some,
            onChanged: onSelectAll,
          ),
          const SizedBox(width: 4),
          Text(
            '${meta.viewLen} 个仓库',
            style: context.type.display(15, height: 1.25),
          ),
          const Spacer(),
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: onOpenColumns,
            child: Row(
              children: [
                Text(
                  '按$sortLabel${meta.sortDescending ? '降序' : '升序'}',
                  style: context.type.style(11, color: p.muted),
                ),
                const SizedBox(width: 2),
                GfsIcon(
                  meta.sortDescending ? 'arrow-down' : 'arrow-up',
                  size: 13,
                  color: p.muted,
                ),
              ],
            ),
          ),
          GfsIconButton(
            icon: 'columns-3',
            tooltip: '字段与排序',
            tone: GfsTone.ghost,
            onPressed: onOpenColumns,
          ),
        ],
      ),
    );
  }
}
