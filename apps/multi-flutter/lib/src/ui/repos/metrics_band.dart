import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 指标带：GPUI 为 4 列一行（78 高），移动端排成 2×2，单卡内部保留分隔线。
class GfsMetricsBand extends StatelessWidget {
  const GfsMetricsBand({super.key, required this.meta});

  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.symmetric(
        horizontal: GfsLayout.pagePadding,
        vertical: 12,
      ),
      decoration: BoxDecoration(
        color: context.palette.surface,
        borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
        border: Border.all(color: context.palette.stroke),
      ),
      clipBehavior: Clip.antiAlias,
      child: Column(
        children: [
          Row(
            children: [
              Expanded(
                child: _Metric(
                  label: '仓库总数',
                  value: '${meta.repoCount}',
                  hint: '已加载到本地的仓库',
                  dotColor: context.palette.ink,
                ),
              ),
              Expanded(
                child: _Metric(
                  label: 'Fork 数',
                  value: '${meta.forkCount}',
                  hint: '可检查与同步的 Fork',
                  dotColor: context.palette.accent,
                  divided: true,
                ),
              ),
            ],
          ),
          Container(height: 1, color: context.palette.stroke),
          Row(
            children: [
              Expanded(
                child: _Metric(
                  label: '落后上游',
                  value: '${meta.counts.behind}',
                  hint: '默认分支落后于上游',
                  dotColor: context.palette.warning,
                ),
              ),
              Expanded(
                child: _Metric(
                  label: '已选 Fork',
                  value: '${meta.selectedCount}',
                  hint: '将参与批量同步',
                  dotColor: context.palette.accent,
                  divided: true,
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _Metric extends StatelessWidget {
  const _Metric({
    required this.label,
    required this.value,
    required this.hint,
    required this.dotColor,
    this.divided = false,
  });

  final String label;
  final String value;
  final String hint;
  final Color dotColor;
  final bool divided;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Container(
      height: 72,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      decoration: divided
          ? BoxDecoration(
              border: Border(left: BorderSide(color: p.stroke)),
            )
          : null,
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              GfsStatusDot(color: dotColor, size: 6),
              const SizedBox(width: 6),
              Text(label, style: context.type.style(12, color: p.muted)),
            ],
          ),
          const SizedBox(height: 2),
          Text(
            value,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.display(22),
          ),
          const SizedBox(height: 1),
          Text(
            hint,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.style(11, color: p.muted, height: 1.2),
          ),
        ],
      ),
    );
  }
}
