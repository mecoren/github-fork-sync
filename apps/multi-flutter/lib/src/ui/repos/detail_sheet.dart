import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../widgets/gfs_widgets.dart';

/// 详情底部抽屉：完整承载 GPUI 详情栏的字段与三个操作。
class GfsDetailPanel extends StatefulWidget {
  const GfsDetailPanel({
    super.key,
    required this.detail,
    required this.onClose,
    required this.onOpen,
    required this.onCheck,
    required this.onSync,
    required this.onOpenUrl,
    this.side = false,
  });

  final DetailDto detail;
  final VoidCallback onClose;
  final VoidCallback onOpen;
  final VoidCallback onCheck;
  final VoidCallback onSync;
  final ValueChanged<String> onOpenUrl;

  /// 平板/宽屏使用右侧面板形态：四角圆角、不响应下拉关闭。
  final bool side;

  @override
  State<GfsDetailPanel> createState() => _GfsDetailPanelState();
}

class _GfsDetailPanelState extends State<GfsDetailPanel> {
  /// 头部下拉关闭的位移：只在拖动时跟随，松手后回弹或关闭。
  double _drag = 0;

  @override
  void didUpdateWidget(covariant GfsDetailPanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.detail.id != widget.detail.id) _drag = 0;
  }

  @override
  Widget build(BuildContext context) {
    final detail = widget.detail;
    final onClose = widget.onClose;
    final onOpen = widget.onOpen;
    final onCheck = widget.onCheck;
    final onSync = widget.onSync;
    final onOpenUrl = widget.onOpenUrl;
    final p = context.palette;
    final disabled = detail.busyCheck || detail.busySync;
    return Transform.translate(
      offset: Offset(0, _drag),
      child: Container(
        decoration: BoxDecoration(
          color: p.surface,
          borderRadius: widget.side
              ? BorderRadius.circular(12)
              : const BorderRadius.vertical(top: Radius.circular(12)),
          border: Border.all(color: p.stroke),
          boxShadow: p.shadowLg,
        ),
        clipBehavior: Clip.antiAlias,
        child: Column(
          children: [
            GestureDetector(
              behavior: HitTestBehavior.opaque,
              onVerticalDragUpdate: widget.side
                  ? null
                  : (event) => setState(() {
                      _drag = math.max(0, _drag + event.delta.dy);
                    }),
              onVerticalDragEnd: widget.side
                  ? null
                  : (event) {
                      if (_drag > 80 ||
                          event.velocity.pixelsPerSecond.dy > 700) {
                        onClose();
                      }
                      setState(() => _drag = 0);
                    },
              child: Padding(
                padding: const EdgeInsets.fromLTRB(16, 12, 8, 10),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        GfsIcon(
                          detail.fork ? 'git-fork' : 'book',
                          size: 20,
                          color: p.accent,
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            detail.fullName,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.type.style(14),
                          ),
                        ),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 7),
                          height: 18,
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            color: p.hoverStrong,
                            borderRadius: BorderRadius.circular(9),
                          ),
                          child: Text(
                            detail.private ? 'Private' : 'Public',
                            style: context.type.style(
                              10.5,
                              color: p.muted,
                              height: 1.1,
                            ),
                          ),
                        ),
                        GfsIconButton(
                          icon: 'window-close',
                          tooltip: '关闭详情',
                          tone: GfsTone.ghost,
                          onPressed: onClose,
                        ),
                      ],
                    ),
                    const SizedBox(height: 2),
                    Text(
                      detail.description.isEmpty ? '暂无描述' : detail.description,
                      style: context.type.style(12, color: p.muted),
                    ),
                    const SizedBox(height: 8),
                    _AddressRow(
                      label: '上游仓库',
                      text: detail.upstreamName ?? '—',
                      url: detail.upstreamUrl,
                      onOpenUrl: onOpenUrl,
                    ),
                    const SizedBox(height: 4),
                    _AddressRow(
                      label: '本项目',
                      text: detail.htmlUrl,
                      url: detail.htmlUrl,
                      onOpenUrl: onOpenUrl,
                    ),
                  ],
                ),
              ),
            ),
            Container(height: 1, color: p.stroke),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.all(16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.symmetric(
                        horizontal: 10,
                        vertical: 8,
                      ),
                      decoration: BoxDecoration(
                        color: p.layer,
                        borderRadius: BorderRadius.circular(6),
                      ),
                      child: Row(
                        children: [
                          GfsStatusDot(
                            color: p.status(detail.statusKind),
                            size: 7,
                          ),
                          const SizedBox(width: 7),
                          Expanded(
                            child: Text(
                              detail.statusText,
                              style: context.type.style(12.5),
                            ),
                          ),
                        ],
                      ),
                    ),
                    if (detail.statusDetail != null) ...[
                      const SizedBox(height: 10),
                      Container(
                        width: double.infinity,
                        padding: const EdgeInsets.all(10),
                        decoration: BoxDecoration(
                          color: p.dangerTint,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(
                            color: p.danger.withValues(alpha: 0.35),
                          ),
                        ),
                        child: Text(
                          detail.statusDetail!,
                          style: context.type.style(11.5, height: 1.4),
                        ),
                      ),
                    ],
                    const SizedBox(height: 10),
                    GfsInfoRow(label: '默认分支', value: detail.defaultBranch),
                    GfsInfoRow(
                      label: '上游仓库',
                      value: detail.upstreamName ?? '—',
                    ),
                    GfsInfoRow(label: '语言', value: detail.language ?? '—'),
                    GfsInfoRow(label: 'Stars', value: '${detail.stars}'),
                    GfsInfoRow(
                      label: '最新提交',
                      value: detail.latestCommit ?? '—',
                    ),
                    if (detail.homepage != null) ...[
                      const SizedBox(height: 12),
                      GestureDetector(
                        behavior: HitTestBehavior.opaque,
                        onTap: () => onOpenUrl(detail.homepage!),
                        child: Text(
                          detail.homepageLabel ?? detail.homepage!,
                          style: context.type.style(12, color: p.accent),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
            Container(height: 1, color: p.stroke),
            Padding(
              padding: const EdgeInsets.all(12),
              child: Row(
                children: [
                  Expanded(
                    child: GfsButton(
                      label: '打开',
                      icon: 'square-arrow-out-up-right',
                      expand: true,
                      onPressed: onOpen,
                    ),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: GfsButton(
                      label: '检查',
                      icon: 'refresh-cw',
                      expand: true,
                      busy: detail.busyCheck,
                      onPressed: disabled ? null : onCheck,
                    ),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: GfsButton(
                      label: '同步',
                      icon: 'git-fork',
                      tone: GfsTone.accent,
                      expand: true,
                      busy: detail.busySync,
                      onPressed: disabled ? null : onSync,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _AddressRow extends StatelessWidget {
  const _AddressRow({
    required this.label,
    required this.text,
    required this.url,
    required this.onOpenUrl,
  });

  final String label;
  final String text;
  final String? url;
  final ValueChanged<String> onOpenUrl;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Row(
      children: [
        SizedBox(
          width: 56,
          child: Text(label, style: context.type.style(11.5, color: p.muted)),
        ),
        Expanded(
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: url == null ? null : () => onOpenUrl(url!),
            child: Text(
              text,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(
                11.5,
                color: url == null ? p.muted : p.accent,
              ),
            ),
          ),
        ),
      ],
    );
  }
}
