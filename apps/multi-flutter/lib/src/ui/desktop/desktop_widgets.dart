import 'package:flutter/material.dart';

import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../../theme/palette.dart';
import '../../theme/tokens.dart';
import '../../theme/typography.dart';
import '../widgets/gfs_widgets.dart';
import 'desktop_tooltip.dart';

enum DesktopTone { plain, accent, danger, ghost }

/// GPUI 的 32px 按钮：1px 描边、4px 圆角、13px 文字、图标 16。
class DesktopButton extends StatefulWidget {
  const DesktopButton({
    super.key,
    required this.label,
    this.icon,
    this.tone = DesktopTone.plain,
    this.onPressed,
    this.busy = false,
    this.iconOnly = false,
    this.expand = false,
    this.leadingColor,
  });

  final String label;
  final String? icon;
  final DesktopTone tone;
  final VoidCallback? onPressed;
  final bool busy;
  final bool iconOnly;
  final bool expand;
  final Color? leadingColor;

  @override
  State<DesktopButton> createState() => _DesktopButtonState();
}

class _DesktopButtonState extends State<DesktopButton> {
  bool _hover = false;
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final enabled = widget.onPressed != null;
    final (background, foreground, border) = switch (widget.tone) {
      DesktopTone.plain => (p.control, p.ink, p.stroke),
      DesktopTone.accent => (p.accent, p.onAccent, Colors.transparent),
      DesktopTone.danger => (p.danger, p.onDanger, Colors.transparent),
      DesktopTone.ghost => (Colors.transparent, p.ink, Colors.transparent),
    };
    final hoverBackground = switch (widget.tone) {
      DesktopTone.plain => p.controlHover,
      DesktopTone.ghost => p.hover,
      DesktopTone.accent => brighter(p.accent),
      DesktopTone.danger => brighter(p.danger),
    };
    final pressedBackground = switch (widget.tone) {
      DesktopTone.plain || DesktopTone.ghost => p.press,
      DesktopTone.accent => p.accent.withValues(alpha: 0.9),
      DesktopTone.danger => p.danger.withValues(alpha: 0.9),
    };
    final pressedForeground =
        widget.tone == DesktopTone.plain || widget.tone == DesktopTone.ghost
        ? p.muted
        : foreground;
    final contentColor = _pressed ? pressedForeground : foreground;
    final body = Container(
      height: GfsLayout.buttonHeight,
      padding: EdgeInsets.symmetric(horizontal: widget.iconOnly ? 0 : 12),
      decoration: BoxDecoration(
        color: _pressed
            ? pressedBackground
            : (_hover ? hoverBackground : background),
        borderRadius: BorderRadius.circular(GfsLayout.buttonRadius),
        border: Border.all(color: border),
      ),
      child: Stack(
        clipBehavior: Clip.none,
        children: [
          if (widget.tone == DesktopTone.plain)
            Positioned(
              left: 3,
              right: 3,
              bottom: -1,
              child: SizedBox(
                height: 1,
                child: ColoredBox(color: p.controlEdge),
              ),
            ),
          Center(
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (widget.busy)
                  GfsSpinner(
                    size: 16,
                    color: widget.leadingColor ?? contentColor,
                  )
                else if (widget.icon != null)
                  GfsIcon(
                    widget.icon!,
                    size: 16,
                    color: widget.leadingColor ?? contentColor,
                  ),
                if (!widget.iconOnly && widget.label.isNotEmpty) ...[
                  if (widget.icon != null || widget.busy)
                    const SizedBox(width: 6),
                  Flexible(
                    child: Text(
                      widget.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: context.type.style(
                        13,
                        color: contentColor,
                        height: 1.2,
                      ),
                    ),
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
    return Opacity(
      opacity: enabled ? 1 : 0.5,
      child: MouseRegion(
        cursor: SystemMouseCursors.basic,
        onEnter: (_) => setState(() => _hover = true),
        onExit: (_) => setState(() => _hover = false),
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapDown: enabled ? (_) => setState(() => _pressed = true) : null,
          onTapCancel: enabled ? () => setState(() => _pressed = false) : null,
          onTapUp: enabled ? (_) => setState(() => _pressed = false) : null,
          onTap: widget.onPressed,
          child: widget.iconOnly
              ? SizedBox(
                  width: GfsLayout.buttonHeight,
                  height: GfsLayout.buttonHeight,
                  child: body,
                )
              : SizedBox(
                  height: GfsLayout.buttonHeight,
                  width: widget.expand ? double.infinity : null,
                  child: body,
                ),
        ),
      ),
    );
  }
}

class DesktopIconButton extends StatelessWidget {
  const DesktopIconButton({
    super.key,
    required this.icon,
    required this.onPressed,
    this.toggled = false,
    this.busy = false,
    this.tone = DesktopTone.plain,
    this.tooltip,
  });

  final String icon;
  final VoidCallback? onPressed;
  final bool toggled;
  final bool busy;
  final DesktopTone tone;
  final String? tooltip;

  @override
  Widget build(BuildContext context) {
    final button = SizedBox(
      width: 32,
      height: 32,
      child: DesktopButton(
        label: '',
        icon: icon,
        tone: tone,
        busy: busy,
        iconOnly: true,
        onPressed: onPressed,
        leadingColor: toggled ? context.palette.accent : null,
      ),
    );
    if (tooltip == null) return button;
    return DesktopTooltip(message: tooltip!, child: button);
  }
}

enum DesktopSegmentStyle { full, withoutCounts, icons }

class DesktopSegment {
  const DesktopSegment({
    required this.key,
    required this.label,
    this.icon,
    this.count,
  });

  final String key;
  final String label;
  final String? icon;
  final int? count;
}

/// GPUI 分段控件：轨道 p2/gap2/圆角 6、选项 26 高/px10、胶囊 250ms 滑动。
///
/// 选项使用自然内容宽度（图标/文字/计数），胶囊的位置与宽度在布局后
/// 通过 GlobalKey 测量，避免文本测量误差导致的溢出。
class DesktopSegmented extends StatefulWidget {
  const DesktopSegmented({
    super.key,
    required this.segments,
    required this.selected,
    required this.onSelected,
    required this.style,
  });

  final List<DesktopSegment> segments;
  final String selected;
  final ValueChanged<String> onSelected;
  final DesktopSegmentStyle style;

  @override
  State<DesktopSegmented> createState() => _DesktopSegmentedState();
}

class _DesktopSegmentedState extends State<DesktopSegmented> {
  late List<GlobalKey> _keys = _makeKeys();
  final GlobalKey _stackKey = GlobalKey();
  List<Rect> _rects = const [];
  bool _measuring = false;

  List<GlobalKey> _makeKeys() =>
      List.generate(widget.segments.length, (_) => GlobalKey());

  @override
  void didUpdateWidget(DesktopSegmented oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.segments.length != widget.segments.length ||
        oldWidget.style != widget.style) {
      _keys = _makeKeys();
      _rects = const [];
    }
  }

  void _scheduleMeasure() {
    if (_measuring) return;
    _measuring = true;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _measuring = false;
      if (!mounted) return;
      final stack = _stackKey.currentContext?.findRenderObject() as RenderBox?;
      if (stack == null) return;
      final origin = stack.localToGlobal(Offset.zero);
      final rects = <Rect>[];
      for (final key in _keys) {
        final box = key.currentContext?.findRenderObject() as RenderBox?;
        if (box == null) return;
        final topLeft = box.localToGlobal(Offset.zero) - origin;
        rects.add(topLeft & box.size);
      }
      if (rects.length != _rects.length ||
          rects.asMap().entries.any(
            (entry) => entry.value != _rects[entry.key],
          )) {
        setState(() => _rects = rects);
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final selectedIndex = widget.segments
        .indexWhere((segment) => segment.key == widget.selected)
        .clamp(0, widget.segments.length - 1);
    _scheduleMeasure();
    final pill = _rects.isEmpty ? null : _rects[selectedIndex];
    return Container(
      height: 32,
      padding: const EdgeInsets.all(2),
      decoration: BoxDecoration(
        color: palette.layer,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: palette.stroke),
      ),
      child: Stack(
        key: _stackKey,
        clipBehavior: Clip.none,
        children: [
          if (pill != null)
            AnimatedPositioned(
              duration: context.gfs.reduceMotion
                  ? Duration.zero
                  : const Duration(milliseconds: 250),
              curve: easeMove,
              left: pill.left - 1,
              top: -2,
              width: pill.width + 2,
              height: 30,
              child: Container(
                decoration: BoxDecoration(
                  color: palette.controlChecked,
                  borderRadius: BorderRadius.circular(5),
                  border: Border.all(color: palette.stroke),
                  boxShadow: palette.segmentShadow,
                ),
              ),
            ),
          Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              for (var i = 0; i < widget.segments.length; i++)
                _SegmentOption(
                  key: _keys[i],
                  segment: widget.segments[i],
                  selected: i == selectedIndex,
                  showPill: pill == null,
                  style: widget.style,
                  onTap: () => widget.onSelected(widget.segments[i].key),
                ),
            ],
          ),
        ],
      ),
    );
  }
}

class _SegmentOption extends StatefulWidget {
  const _SegmentOption({
    super.key,
    required this.segment,
    required this.selected,
    required this.showPill,
    required this.style,
    required this.onTap,
  });

  final DesktopSegment segment;
  final bool selected;
  final bool showPill;
  final DesktopSegmentStyle style;
  final VoidCallback onTap;

  @override
  State<_SegmentOption> createState() => _SegmentOptionState();
}

class _SegmentOptionState extends State<_SegmentOption> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final showsLabel = widget.style != DesktopSegmentStyle.icons;
    final showsCount =
        widget.style == DesktopSegmentStyle.full &&
        widget.segment.count != null;
    final color = widget.selected || _hover ? palette.ink : palette.muted;
    final content = Container(
      height: 26,
      padding: EdgeInsets.symmetric(horizontal: showsLabel ? 10 : 8),
      decoration: BoxDecoration(
        color: !widget.selected && _hover
            ? palette.hover
            : (widget.selected && widget.showPill
                  ? palette.controlChecked
                  : Colors.transparent),
        borderRadius: BorderRadius.circular(4),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (widget.segment.icon != null)
            GfsIcon(widget.segment.icon!, size: 16, color: color),
          if (showsLabel) ...[
            if (widget.segment.icon != null) const SizedBox(width: 6),
            Text(
              widget.segment.label,
              maxLines: 1,
              softWrap: false,
              style: context.type.style(13, color: color, height: 1.2),
            ),
          ],
          if (showsCount) ...[
            const SizedBox(width: 6),
            Text(
              '${widget.segment.count}',
              maxLines: 1,
              style: context.type.style(13, color: palette.faint, height: 1.2),
            ),
          ],
        ],
      ),
    );
    final tip = showsLabel
        ? widget.segment.label
        : '${widget.segment.label}${showsCount ? ' ${widget.segment.count}' : ''}';
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: widget.onTap,
        child: widget.style == DesktopSegmentStyle.full
            ? content
            : DesktopTooltip(message: tip, child: content),
      ),
    );
  }
}

class DesktopCheckbox extends StatelessWidget {
  const DesktopCheckbox({
    super.key,
    required this.checked,
    this.indeterminate = false,
    this.onChanged,
  });

  final bool checked;
  final bool indeterminate;
  final ValueChanged<bool>? onChanged;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final active = checked || indeterminate;
    final face = Container(
      width: GfsLayout.checkboxSize,
      height: GfsLayout.checkboxSize,
      decoration: BoxDecoration(
        color: active ? palette.accent : palette.background,
        borderRadius: BorderRadius.circular(GfsLayout.checkboxRadius),
        border: Border.all(
          color: active ? palette.accent : palette.strokeStrong,
        ),
      ),
      child: checked
          ? Center(child: GfsIcon('check', size: 11, color: palette.onAccent))
          : indeterminate
          ? Center(
              child: Container(width: 8, height: 1.5, color: palette.onAccent),
            )
          : null,
    );
    if (onChanged == null) return face;
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () => onChanged!(!checked),
        child: SizedBox(width: 16, height: 16, child: face),
      ),
    );
  }
}

/// GPUI 输入框面：layer_strong/stroke + 更强底边；聚焦 2px accent 底边；
/// 有内容 accent 55% 描边 + 淡 accent 面 + 1px accent 底边。
class DesktopInputFace extends StatefulWidget {
  const DesktopInputFace({
    super.key,
    required this.focused,
    required this.filled,
    required this.child,
    this.height = GfsLayout.inputHeight,
    this.radius = 4,
    this.placeholder,
    this.placeholderLeft = 10,
    this.placeholderRight = 10,
  });

  final bool focused;
  final bool filled;
  final Widget child;
  final double height;
  final double radius;
  final Widget? placeholder;
  final double placeholderLeft;
  final double placeholderRight;

  @override
  State<DesktopInputFace> createState() => _DesktopInputFaceState();
}

class _DesktopInputFaceState extends State<DesktopInputFace> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final (border, background) = widget.filled
        ? (p.accent.withValues(alpha: 0.55), mix(p.control, p.accent, 0.09))
        : (p.stroke, p.layerStrong);
    final edge = widget.focused ? 2.0 : (widget.filled ? 1.0 : null);
    return MouseRegion(
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: SizedBox(
        height: widget.height,
        child: Stack(
          children: [
            Container(
              decoration: BoxDecoration(
                color: !widget.filled && !widget.focused && _hover
                    ? mix(p.layerStrong, p.accent, 0.05)
                    : background,
                borderRadius: BorderRadius.circular(widget.radius),
                border: Border.all(color: border),
              ),
              child: Stack(
                children: [
                  if (widget.placeholder != null)
                    Positioned(
                      left: widget.placeholderLeft,
                      right: widget.placeholderRight,
                      top: 0,
                      bottom: 0,
                      child: IgnorePointer(
                        child: Align(
                          alignment: Alignment.centerLeft,
                          child: widget.placeholder!,
                        ),
                      ),
                    ),
                  widget.child,
                  if (edge == null)
                    Positioned(
                      left: 3,
                      right: 3,
                      bottom: -1,
                      child: SizedBox(
                        height: 1,
                        child: ColoredBox(color: p.controlEdge),
                      ),
                    ),
                ],
              ),
            ),
            if (edge != null)
              Positioned(
                left: 3,
                right: 3,
                bottom: 0,
                child: Container(
                  height: edge,
                  decoration: BoxDecoration(
                    color: p.accent,
                    borderRadius: const BorderRadius.vertical(
                      bottom: Radius.circular(4),
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

Color mix(Color from, Color to, double t) =>
    Color.alphaBlend(to.withValues(alpha: (to.a * t).clamp(0.0, 1.0)), from);

class DesktopPageHeader extends StatelessWidget {
  const DesktopPageHeader({
    super.key,
    required this.title,
    required this.subtitle,
    this.actions,
  });

  final String title;
  final String subtitle;
  final List<Widget>? actions;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return SizedBox(
      height: 32,
      child: Row(
        children: [
          Text(
            title,
            style: context.type.display(20, color: palette.ink, height: 1.4),
          ),
          const SizedBox(width: 16),
          Expanded(
            child: Text(
              subtitle,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(12, color: palette.muted),
            ),
          ),
          if (actions != null) ...actions!,
        ],
      ),
    );
  }
}

class DesktopInfoRow extends StatelessWidget {
  const DesktopInfoRow({
    super.key,
    required this.label,
    required this.value,
    this.valueColor,
  });

  final String label;
  final String value;
  final Color? valueColor;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 5),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 76,
            child: Text(
              label,
              style: context.type.style(12, color: palette.muted),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              value,
              style: context.type.style(12.5, color: valueColor ?? palette.ink),
            ),
          ),
        ],
      ),
    );
  }
}
