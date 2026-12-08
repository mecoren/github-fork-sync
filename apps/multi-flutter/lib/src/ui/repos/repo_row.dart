import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/palette.dart';
import '../widgets/gfs_widgets.dart';

/// 仓库行：移动端把 GPUI 的多列表格压成三行信息块，
/// 字段的显示/隐藏仍完全由 `TableLayout`（Rust 侧设置）决定。
class GfsRepoRow extends StatefulWidget {
  const GfsRepoRow({
    super.key,
    required this.row,
    required this.columns,
    required this.selected,
    required this.detailSelected,
    required this.onTap,
    required this.onLongPress,
    required this.onCheck,
  });

  final RowDto row;
  final List<ColumnDto> columns;
  final bool selected;
  final bool detailSelected;
  final VoidCallback onTap;
  final VoidCallback onLongPress;
  final ValueChanged<bool> onCheck;

  /// 固定行高：有描述时三行（84），无描述时两行（62），供 `ListView.itemExtent` 使用。
  static double extentFor({required bool withDescription}) =>
      withDescription ? 84 : 62;

  @override
  State<GfsRepoRow> createState() => _GfsRepoRowState();
}

class _GfsRepoRowState extends State<GfsRepoRow> {
  bool _pressed = false;

  bool _visible(String key) =>
      widget.columns.any((column) => column.key == key && !column.hidden);

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final row = widget.row;
    final hasDescription =
        _visible('description') &&
        row.description != null &&
        row.description!.isNotEmpty;
    final metaItems = <Widget>[];

    if (_visible('status')) {
      metaItems.add(
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            GfsStatusDot(color: p.status(row.statusKind), size: 7),
            const SizedBox(width: 5),
            Text(
              row.statusText,
              style: context.type.style(11.5, color: p.status(row.statusKind)),
            ),
          ],
        ),
      );
    }
    if (_visible('updated')) {
      if (metaItems.isNotEmpty) metaItems.add(_dot(p));
      metaItems.add(
        Text(
          '更新 ${row.updated}',
          style: context.type.style(11, color: p.muted),
        ),
      );
    }
    if (_visible('homepage') && row.homepageLabel != null) {
      if (metaItems.isNotEmpty) metaItems.add(_dot(p));
      metaItems.add(
        Flexible(
          child: Text(
            row.homepageLabel!,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.style(11, color: p.accent),
          ),
        ),
      );
    }

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: widget.onTap,
      onLongPress: () {
        HapticFeedback.mediumImpact();
        widget.onLongPress();
      },
      onTapDown: (_) => setState(() => _pressed = true),
      onTapUp: (_) => setState(() => _pressed = false),
      onTapCancel: () => setState(() => _pressed = false),
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 90),
        color: widget.detailSelected
            ? p.selectionTint
            : (_pressed ? p.hover : Colors.transparent),
        child: Container(
          decoration: widget.detailSelected
              ? BoxDecoration(
                  border: Border(left: BorderSide(color: p.accent, width: 2)),
                )
              : null,
          padding: const EdgeInsets.fromLTRB(12, 8, 12, 8),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Padding(
                padding: const EdgeInsets.only(top: 1),
                child: GfsCheckbox(
                  checked: widget.selected,
                  onChanged: row.fork
                      ? (checked) {
                          HapticFeedback.selectionClick();
                          widget.onCheck(checked);
                        }
                      : null,
                ),
              ),
              const SizedBox(width: 4),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        GfsIcon(
                          row.fork ? 'git-fork' : 'book',
                          size: 15,
                          color: row.fork ? p.accent : p.faint,
                        ),
                        const SizedBox(width: 6),
                        Flexible(
                          child: Text(
                            row.name,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.type.style(13),
                          ),
                        ),
                        const SizedBox(width: 6),
                        Text(
                          row.owner,
                          style: context.type.style(11, color: p.faint),
                        ),
                      ],
                    ),
                    if (hasDescription) ...[
                      const SizedBox(height: 2),
                      Text(
                        row.description!,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.style(11.5, color: p.muted),
                      ),
                    ],
                    if (metaItems.isNotEmpty) ...[
                      const SizedBox(height: 4),
                      Row(children: metaItems),
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _dot(GfsPalette p) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: 6),
    child: Text('·', style: context.type.style(11, color: p.faint)),
  );
}
