import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../shell/overlays.dart';
import '../widgets/gfs_widgets.dart';

/// 字段与排序面板：承载 GPUI 的排序、隐藏列、列顺序、自动宽度、全宽与恢复默认。
/// 列宽拖拽是桌面布局概念，移动端保留状态并提供「自动宽度 / 全宽」开关。
class GfsColumnsSheet extends StatelessWidget {
  const GfsColumnsSheet({
    super.key,
    required this.meta,
    required this.onSort,
    required this.onToggleColumn,
    required this.onMove,
    required this.onAutoWidth,
    required this.onFullWidth,
    required this.onReset,
    required this.onClose,
  });

  final MetaSnapshot meta;
  final void Function(String key, bool descending) onSort;
  final ValueChanged<String> onToggleColumn;
  final void Function(int from, int to) onMove;
  final ValueChanged<bool> onAutoWidth;
  final VoidCallback onFullWidth;
  final VoidCallback onReset;
  final VoidCallback onClose;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final order = meta.layout.order.isEmpty
        ? meta.columns.map((column) => column.key).toList()
        : meta.layout.order;
    final byKey = {for (final column in meta.columns) column.key: column};
    return GfsSheetScaffold(
      onDismiss: onClose,
      child: GfsSheetSurface(
        heading: '字段与排序',
        onClose: onClose,
        maxHeightFactor: 0.86,
        child: ListView(
          shrinkWrap: true,
          padding: const EdgeInsets.symmetric(horizontal: 12),
          children: [
            _SectionLabel(text: '按字段排序'),
            for (var index = 0; index < order.length; index++)
              _FieldRow(
                column: byKey[order[index]],
                fieldKey: order[index],
                sortKey: meta.sortKey,
                descending: meta.sortDescending,
                hidden: meta.layout.hidden.contains(order[index]),
                canHide: order[index] != 'name',
                canMoveUp: index > 1,
                canMoveDown: index < order.length - 1,
                onSort: onSort,
                onToggleColumn: onToggleColumn,
                onMove: onMove,
                fullIndex: index + 2,
              ),
            const SizedBox(height: 8),
            _SectionLabel(text: '布局'),
            _SwitchRow(
              label: '自动宽度',
              value: meta.layout.autoWidth,
              onChanged: onAutoWidth,
            ),
            _SwitchRow(
              label: '全宽',
              value: meta.layout.fullWidth,
              disabled: !meta.layout.autoWidth,
              onChanged: (_) => onFullWidth(),
            ),
            const SizedBox(height: 4),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 4),
              child: Text(
                '移动端以整行信息块展示字段；列宽动作映射为自动宽度与全宽。',
                style: context.type.style(11, color: p.faint, height: 1.4),
              ),
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                GfsButton(
                  label: '恢复默认列',
                  icon: 'rotate-ccw',
                  onPressed: onReset,
                ),
              ],
            ),
            const SizedBox(height: 16),
          ],
        ),
      ),
    );
  }
}

class _SectionLabel extends StatelessWidget {
  const _SectionLabel({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, 12, 4, 6),
      child: Text(
        text,
        style: context.type.style(11, color: context.palette.muted),
      ),
    );
  }
}

class _FieldRow extends StatelessWidget {
  const _FieldRow({
    required this.column,
    required this.fieldKey,
    required this.sortKey,
    required this.descending,
    required this.hidden,
    required this.canHide,
    required this.canMoveUp,
    required this.canMoveDown,
    required this.onSort,
    required this.onToggleColumn,
    required this.onMove,
    required this.fullIndex,
  });

  final ColumnDto? column;
  final String fieldKey;
  final String sortKey;
  final bool descending;
  final bool hidden;
  final bool canHide;
  final bool canMoveUp;
  final bool canMoveDown;
  final void Function(String key, bool descending) onSort;
  final ValueChanged<String> onToggleColumn;
  final void Function(int from, int to) onMove;
  final int fullIndex;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final label = column?.label ?? fieldKey;
    final active = sortKey == fieldKey;
    return Container(
      height: 48,
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: p.stroke, width: 0.5)),
      ),
      child: Row(
        children: [
          GfsCheckbox(
            checked: !hidden,
            onChanged: canHide ? (_) => onToggleColumn(fieldKey) : null,
          ),
          const SizedBox(width: 2),
          Expanded(
            child: Text(
              label,
              style: context.type.style(12.5, color: hidden ? p.faint : p.ink),
            ),
          ),
          _MiniIconButton(
            icon: 'arrow-up',
            tooltip: '升序',
            active: active && !descending,
            onTap: () => onSort(fieldKey, false),
          ),
          _MiniIconButton(
            icon: 'arrow-down',
            tooltip: '降序',
            active: active && descending,
            onTap: () => onSort(fieldKey, true),
          ),
          _MiniIconButton(
            icon: 'chevron-up',
            tooltip: '上移',
            enabled: canMoveUp,
            onTap: () => onMove(fullIndex, fullIndex - 1),
          ),
          _MiniIconButton(
            icon: 'chevron-down',
            tooltip: '下移',
            enabled: canMoveDown,
            onTap: () => onMove(fullIndex, fullIndex + 1),
          ),
        ],
      ),
    );
  }
}

class _MiniIconButton extends StatelessWidget {
  const _MiniIconButton({
    required this.icon,
    required this.tooltip,
    required this.onTap,
    this.active = false,
    this.enabled = true,
  });

  final String icon;
  final String tooltip;
  final VoidCallback onTap;
  final bool active;
  final bool enabled;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Tooltip(
      message: tooltip,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: enabled ? onTap : null,
        child: Opacity(
          opacity: enabled ? 1 : 0.3,
          child: Container(
            width: 34,
            height: 40,
            alignment: Alignment.center,
            decoration: active
                ? BoxDecoration(
                    color: p.selectionTint,
                    borderRadius: BorderRadius.circular(4),
                  )
                : null,
            child: GfsIcon(
              icon,
              size: 14,
              color: active ? p.accent : p.muted,
            ),
          ),
        ),
      ),
    );
  }
}

class _SwitchRow extends StatelessWidget {
  const _SwitchRow({
    required this.label,
    required this.value,
    required this.onChanged,
    this.disabled = false,
  });

  final String label;
  final bool value;
  final ValueChanged<bool> onChanged;
  final bool disabled;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return SizedBox(
      height: 48,
      child: Row(
        children: [
          GfsCheckbox(
            checked: value,
            onChanged: disabled ? null : (next) => onChanged(next),
          ),
          const SizedBox(width: 10),
          Text(
            label,
            style: context.type.style(
              12.5,
              color: disabled ? p.faint : p.ink,
            ),
          ),
        ],
      ),
    );
  }
}
