import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 仓库页筛选条：范围分段 + 状态计数胶囊 + 检查/同步/列动作。
class GfsFilterBar extends StatelessWidget {
  const GfsFilterBar({
    super.key,
    required this.meta,
    required this.onRange,
    required this.onFilter,
    required this.onCheck,
    required this.onSync,
    required this.onColumns,
  });

  final MetaSnapshot meta;
  final ValueChanged<bool> onRange;
  final ValueChanged<String> onFilter;
  final VoidCallback onCheck;
  final VoidCallback onSync;
  final VoidCallback onColumns;

  static const _filters = [
    ('all', '全部', 'all'),
    ('behind', '落后', 'behind'),
    ('ahead', '领先', 'ahead'),
    ('latest', '最新', 'latest'),
    ('problem', '异常', 'problem'),
  ];

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final busy = meta.checking || meta.syncing;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(
            horizontal: GfsLayout.pagePadding,
          ),
          child: Row(
            children: [
              SizedBox(
                width: 148,
                child: GfsSegmented(
                  segments: const [
                    GfsSegment(key: 'forks', label: 'Fork'),
                    GfsSegment(key: 'all', label: '全部'),
                  ],
                  selected: meta.onlyForks ? 'forks' : 'all',
                  onSelected: (key) => onRange(key == 'forks'),
                ),
              ),
              const Spacer(),
              GfsIconButton(
                icon: 'refresh-cw',
                tooltip: '检查状态',
                busy: meta.checking,
                onPressed: busy ? null : onCheck,
              ),
              GfsIconButton(
                icon: 'git-fork',
                tooltip: meta.selectedCount > 0
                    ? '同步选中 ${meta.selectedCount}'
                    : '同步选中',
                tone: meta.selectedCount > 0 ? GfsTone.accent : GfsTone.plain,
                onPressed: busy ? null : onSync,
              ),
              GfsIconButton(
                icon: 'columns-3',
                tooltip: '字段与排序',
                onPressed: onColumns,
              ),
            ],
          ),
        ),
        SizedBox(
          height: 40,
          child: ListView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(
              horizontal: GfsLayout.pagePadding,
            ),
            children: [
              for (final (key, label, countKey) in _filters)
                GfsFilterChip(
                  label: label,
                  count: _count(countKey),
                  selected: meta.filter == key,
                  onTap: () => onFilter(key),
                ),
              const SizedBox(width: 4),
              Center(
                child: Text(
                  '${meta.viewLen} 条结果',
                  style: context.type.style(11, color: p.faint),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  int _count(String key) => switch (key) {
    'behind' => meta.counts.behind,
    'ahead' => meta.counts.ahead,
    'latest' => meta.counts.latest,
    'problem' => meta.counts.problem,
    _ => meta.counts.all,
  };
}
