import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter_svg/flutter_svg.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../../theme/tokens.dart';

/// Lucide 图标：与 GPUI 端使用同一套 SVG（`apps/desktop-egui/resources/icons`）。
class GfsIcon extends StatelessWidget {
  const GfsIcon(this.name, {super.key, this.size = 16, this.color});

  final String name;
  final double size;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    // Rust 状态机给出的图标名带 `.svg`；移动端历史调用不带扩展名，统一补齐。
    final asset = name.endsWith('.svg') ? name : '$name.svg';
    return SvgPicture.asset(
      'assets/icons/$asset',
      width: size,
      height: size,
      colorFilter: ColorFilter.mode(
        color ?? context.palette.ink,
        BlendMode.srcIn,
      ),
    );
  }
}

enum GfsTone { plain, accent, danger, ghost }

/// Argus 的 `.btn`：32px 视觉高度、1px 描边（默认按钮更强底边）、4px 圆角。
/// 外层 44px 触控热区不改变视觉尺寸，满足移动端最小点击区域。
class GfsButton extends StatefulWidget {
  const GfsButton({
    super.key,
    required this.label,
    this.icon,
    this.tone = GfsTone.plain,
    this.onPressed,
    this.busy = false,
    this.iconOnly = false,
    this.expand = false,
  });

  final String label;
  final String? icon;
  final GfsTone tone;
  final VoidCallback? onPressed;
  final bool busy;
  final bool iconOnly;
  final bool expand;

  @override
  State<GfsButton> createState() => _GfsButtonState();
}

class _GfsButtonState extends State<GfsButton> {
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final enabled = widget.onPressed != null;
    final (background, foreground, border) = switch (widget.tone) {
      GfsTone.plain => (p.control, p.ink, p.stroke),
      GfsTone.accent => (p.accent, p.onAccent, Colors.transparent),
      GfsTone.danger => (p.danger, p.onDanger, Colors.transparent),
      GfsTone.ghost => (Colors.transparent, p.ink, Colors.transparent),
    };
    final pressedBackground = switch (widget.tone) {
      GfsTone.plain => p.press,
      GfsTone.ghost => p.press,
      GfsTone.accent => p.accent.withValues(alpha: 0.9),
      GfsTone.danger => p.danger.withValues(alpha: 0.9),
    };
    final foregroundPressed =
        widget.tone == GfsTone.plain || widget.tone == GfsTone.ghost
        ? p.muted
        : foreground;

    final content = SizedBox(
      height: GfsLayout.buttonHeight,
      child: Container(
        padding: EdgeInsets.symmetric(horizontal: widget.iconOnly ? 0 : 12),
        decoration: BoxDecoration(
          color: _pressed ? pressedBackground : background,
          borderRadius: BorderRadius.circular(GfsLayout.buttonRadius),
          border: Border.all(color: border, width: 1),
        ),
        child: Stack(
          clipBehavior: Clip.none,
          children: [
            if (widget.tone == GfsTone.plain)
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
                      size: 14,
                      color: _pressed ? foregroundPressed : foreground,
                    )
                  else if (widget.icon != null)
                    GfsIcon(
                      widget.icon!,
                      size: 15,
                      color: _pressed ? foregroundPressed : foreground,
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
                          color: _pressed ? foregroundPressed : foreground,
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
      ),
    );

    return Opacity(
      opacity: enabled ? 1 : 0.5,
      child: Semantics(
        button: true,
        label: widget.label,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapDown: enabled ? (_) => setState(() => _pressed = true) : null,
          onTapUp: enabled ? (_) => setState(() => _pressed = false) : null,
          onTapCancel: enabled ? () => setState(() => _pressed = false) : null,
          onTap: widget.onPressed,
          child: SizedBox(
            height: 44,
            width: widget.iconOnly
                ? 44
                : (widget.expand ? double.infinity : null),
            child: Center(
              child: widget.iconOnly
                  ? SizedBox(width: GfsLayout.buttonHeight, child: content)
                  : content,
            ),
          ),
        ),
      ),
    );
  }
}

class GfsIconButton extends StatelessWidget {
  const GfsIconButton({
    super.key,
    required this.icon,
    required this.tooltip,
    this.onPressed,
    this.tone = GfsTone.plain,
    this.busy = false,
  });

  final String icon;
  final String tooltip;
  final VoidCallback? onPressed;
  final GfsTone tone;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: tooltip,
      child: GfsButton(
        label: tooltip,
        icon: icon,
        tone: tone,
        onPressed: onPressed,
        busy: busy,
        iconOnly: true,
      ),
    );
  }
}

class GfsCheckbox extends StatelessWidget {
  const GfsCheckbox({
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
    final p = context.palette;
    final active = checked || indeterminate;
    final face = Container(
      width: GfsLayout.checkboxSize,
      height: GfsLayout.checkboxSize,
      decoration: BoxDecoration(
        color: active ? p.accent : p.background,
        borderRadius: BorderRadius.circular(GfsLayout.checkboxRadius),
        border: Border.all(color: active ? p.accent : p.strokeStrong),
      ),
      child: checked
          ? Center(child: GfsIcon('check', size: 11, color: p.onAccent))
          : indeterminate
          ? Center(child: Container(width: 8, height: 1.5, color: p.onAccent))
          : null,
    );
    if (onChanged == null) return face;
    return Semantics(
      checked: checked,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () => onChanged!(!checked),
        child: SizedBox(width: 40, height: 40, child: Center(child: face)),
      ),
    );
  }
}

/// GPUI 的分段控件：轨道 p2/gap2/圆角 6，选项 26 高/圆角 4/px10，
/// 胶囊 250ms 滑动。移动端采用等宽选项，保证指示条可用宽度计算。
class GfsSegment {
  const GfsSegment({required this.key, required this.label, this.count});

  final String key;
  final String label;
  final int? count;
}

class GfsSegmented extends StatelessWidget {
  const GfsSegmented({
    super.key,
    required this.segments,
    required this.selected,
    required this.onSelected,
    this.iconsOnly = false,
  });

  final List<GfsSegment> segments;
  final String selected;
  final ValueChanged<String> onSelected;
  final bool iconsOnly;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final index = math.max(0, segments.indexWhere((s) => s.key == selected));
    return Container(
      height: 44,
      child: Center(
        child: Container(
          height:
              GfsLayout.segmentItemHeight + GfsLayout.segmentTrackPadding * 2,
          padding: const EdgeInsets.all(GfsLayout.segmentTrackPadding),
          decoration: BoxDecoration(
            color: p.layer,
            borderRadius: BorderRadius.circular(GfsLayout.segmentRadius),
            border: Border.all(color: p.stroke),
          ),
          child: LayoutBuilder(
            builder: (context, constraints) {
              final itemWidth = constraints.maxWidth / segments.length;
              return Stack(
                children: [
                  AnimatedPositioned(
                    duration: context.gfs.reduceMotion
                        ? Duration.zero
                        : segmentDuration,
                    curve: easeMove,
                    left: index * itemWidth,
                    top: 0,
                    width: itemWidth,
                    height: GfsLayout.segmentItemHeight,
                    child: Container(
                      decoration: BoxDecoration(
                        color: p.controlChecked,
                        borderRadius: BorderRadius.circular(
                          GfsLayout.segmentItemRadius,
                        ),
                        boxShadow: p.segmentShadow,
                      ),
                    ),
                  ),
                  Row(
                    children: [
                      for (final segment in segments)
                        Expanded(
                          child: GestureDetector(
                            behavior: HitTestBehavior.opaque,
                            onTap: () => onSelected(segment.key),
                            child: SizedBox(
                              height: GfsLayout.segmentItemHeight,
                              child: Center(
                                child: Text(
                                  iconsOnly ? segment.label : segment.label,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: context.type.style(
                                    12,
                                    color: segment.key == selected
                                        ? p.ink
                                        : p.muted,
                                    height: 1.2,
                                  ),
                                ),
                              ),
                            ),
                          ),
                        ),
                    ],
                  ),
                ],
              );
            },
          ),
        ),
      ),
    );
  }
}

/// 状态筛选胶囊：带计数，横向滚动，视觉沿用 control/layer 令牌。
class GfsFilterChip extends StatelessWidget {
  const GfsFilterChip({
    super.key,
    required this.label,
    required this.count,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final int count;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: onTap,
      child: Container(
        height: 30,
        padding: const EdgeInsets.symmetric(horizontal: 10),
        margin: const EdgeInsets.only(right: 6),
        decoration: BoxDecoration(
          color: selected ? p.controlChecked : p.control,
          borderRadius: BorderRadius.circular(4),
          border: Border.all(color: selected ? p.strokeStrong : p.stroke),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              label,
              style: context.type.style(
                12,
                color: selected ? p.ink : p.muted,
                height: 1.2,
              ),
            ),
            const SizedBox(width: 5),
            Text(
              '$count',
              style: context.type.mono(11, color: selected ? p.ink : p.faint),
            ),
          ],
        ),
      ),
    );
  }
}

class GfsCard extends StatelessWidget {
  const GfsCard({super.key, required this.child, this.padding});

  final Widget child;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: p.surface,
        borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
        border: Border.all(color: p.stroke),
      ),
      child: child,
    );
  }
}

class GfsStatusDot extends StatelessWidget {
  const GfsStatusDot({super.key, required this.color, this.size = 7});

  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(color: color, shape: BoxShape.circle),
    );
  }
}

class GfsInfoRow extends StatelessWidget {
  const GfsInfoRow({
    super.key,
    required this.label,
    required this.value,
    this.valueColor,
    this.onTap,
  });

  final String label;
  final String value;
  final Color? valueColor;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return InkWell(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 7),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: p.stroke, width: 0.5)),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            SizedBox(
              width: 80,
              child: Text(label, style: context.type.style(12, color: p.muted)),
            ),
            Expanded(
              child: Text(
                value,
                style: context.type.style(
                  12,
                  color: valueColor ?? p.ink,
                  height: 1.4,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// GPUI `loading_spinner`：1200ms 线性循环，轨道环 28% 透明 + 42% 半径处的实心点。
class GfsSpinner extends StatefulWidget {
  const GfsSpinner({super.key, this.size = 16, this.color});

  final double size;
  final Color? color;

  @override
  State<GfsSpinner> createState() => _GfsSpinnerState();
}

class _GfsSpinnerState extends State<GfsSpinner>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller = AnimationController(
    vsync: this,
    duration: spinnerDuration,
  )..repeat();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final color = widget.color ?? context.palette.accent;
    final reduce = MediaQuery.disableAnimationsOf(context);
    if (reduce) {
      return SizedBox(
        width: widget.size,
        height: widget.size,
        child: CustomPaint(painter: _SpinnerPainter(0.35, color)),
      );
    }
    return SizedBox(
      width: widget.size,
      height: widget.size,
      child: AnimatedBuilder(
        animation: _controller,
        builder: (context, _) =>
            CustomPaint(painter: _SpinnerPainter(_controller.value, color)),
      ),
    );
  }
}

class _SpinnerPainter extends CustomPainter {
  _SpinnerPainter(this.t, this.color);

  final double t;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final center = size.center(Offset.zero);
    final radius = size.shortestSide / 2;
    final stroke = math.max(1.0, (size.shortestSide * 0.08).roundToDouble());
    final track = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = stroke
      ..color = color.withValues(alpha: 0.28);
    canvas.drawCircle(center, radius - stroke / 2, track);

    final orbit = (radius - stroke / 2) * 0.42;
    final angle = t * math.pi * 2;
    final dot = Offset(
      center.dx + orbit * math.cos(angle),
      center.dy + orbit * math.sin(angle),
    );
    canvas.drawCircle(
      dot,
      (radius * 0.34).clamp(1.0, radius),
      Paint()..color = color,
    );
  }

  @override
  bool shouldRepaint(_SpinnerPainter oldDelegate) =>
      oldDelegate.t != t || oldDelegate.color != color;
}

class GfsEmptyState extends StatelessWidget {
  const GfsEmptyState({
    super.key,
    required this.icon,
    required this.title,
    required this.body,
    this.action,
  });

  final String icon;
  final String title;
  final String body;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            GfsIcon(icon, size: 32, color: p.faint),
            const SizedBox(height: 12),
            Text(title, style: context.type.style(14, color: p.ink)),
            const SizedBox(height: 4),
            Text(
              body,
              textAlign: TextAlign.center,
              style: context.type.style(12, color: p.muted),
            ),
            if (action != null) ...[const SizedBox(height: 16), action!],
          ],
        ),
      ),
    );
  }
}

class GfsLoadingState extends StatelessWidget {
  const GfsLoadingState({super.key, required this.label});

  final String label;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const GfsSpinner(size: 28),
          const SizedBox(height: 10),
          Text(
            label,
            style: context.type.style(12, color: context.palette.muted),
          ),
        ],
      ),
    );
  }
}

/// GPUI `input_face` 的移动端形态：layer-strong 面、1px stroke、更强底边，
/// 聚焦时 2px accent 底边。视觉高度 32，外包 4px 留白提供 40px 触控热区。
class GfsTextField extends StatefulWidget {
  const GfsTextField({
    super.key,
    required this.controller,
    required this.hint,
    this.obscure = false,
    this.suffix,
    this.focusNode,
    this.onChanged,
    this.onSubmitted,
  });

  final TextEditingController controller;
  final String hint;
  final bool obscure;
  final Widget? suffix;
  final FocusNode? focusNode;
  final ValueChanged<String>? onChanged;
  final ValueChanged<String>? onSubmitted;

  @override
  State<GfsTextField> createState() => _GfsTextFieldState();
}

class _GfsTextFieldState extends State<GfsTextField> {
  bool _focused = false;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return SizedBox(
      height: 40,
      child: Center(
        child: Container(
          height: GfsLayout.inputHeight,
          padding: EdgeInsets.only(
            left: 10,
            right: widget.suffix == null ? 10 : 2,
          ),
          decoration: BoxDecoration(
            color: p.layerStrong,
            borderRadius: BorderRadius.circular(4),
            border: Border.all(color: _focused ? p.strokeStrong : p.stroke),
          ),
          child: Stack(
            clipBehavior: Clip.none,
            children: [
              Positioned(
                left: 3,
                right: 3,
                bottom: -1,
                height: _focused ? 2 : 1,
                child: ColoredBox(color: _focused ? p.accent : p.controlEdge),
              ),
              Row(
                children: [
                  Expanded(
                    child: Focus(
                      onFocusChange: (value) =>
                          setState(() => _focused = value),
                      child: TextField(
                        controller: widget.controller,
                        focusNode: widget.focusNode,
                        obscureText: widget.obscure,
                        onChanged: widget.onChanged,
                        onSubmitted: widget.onSubmitted,
                        style: context.type.style(13, height: 1.25),
                        cursorColor: p.accent,
                        decoration: InputDecoration(
                          isDense: true,
                          border: InputBorder.none,
                          contentPadding: const EdgeInsets.symmetric(
                            vertical: 7,
                          ),
                          hintText: widget.hint,
                          hintStyle: context.type.style(
                            13,
                            color: p.faint,
                            height: 1.25,
                          ),
                        ),
                      ),
                    ),
                  ),
                  if (widget.suffix != null) widget.suffix!,
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// 状态栏：Token · 仓库/Fork · 进度 · 已选/并发。
class GfsStatusBar extends StatelessWidget {
  const GfsStatusBar({super.key, required this.meta});

  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final progress = meta.progress;
    final progressText = progress == null
        ? ''
        : '${progress.phase == 'check' ? '检查' : '同步'} ${progress.done}/${progress.total} ${progress.phase == 'check' ? '检查中' : '同步中'}';
    final share = progress == null || progress.total == 0
        ? 0.0
        : progress.done / progress.total;
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 6, 16, 8),
      child: Row(
        children: [
          GfsStatusDot(
            color: meta.activeTokenName == null ? p.faint : p.success,
            size: 6,
          ),
          const SizedBox(width: 6),
          Flexible(
            child: Text(
              meta.activeTokenName ?? '未选择 Token',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(12, color: p.faint),
            ),
          ),
          const SizedBox(width: 6),
          Text('·', style: context.type.style(12, color: p.faint)),
          const SizedBox(width: 6),
          Text(
            '${meta.repoCount} 个仓库 / ${meta.forkCount} 个 Fork',
            style: context.type.style(12, color: p.faint),
          ),
          const Spacer(),
          if (progress != null) ...[
            GfsSpinner(size: 12),
            const SizedBox(width: 6),
            Text(progressText, style: context.type.style(12, color: p.faint)),
            const SizedBox(width: 8),
            Container(
              width: 120,
              height: 3,
              decoration: BoxDecoration(
                color: p.stroke,
                borderRadius: BorderRadius.circular(1.5),
              ),
              alignment: Alignment.centerLeft,
              child: FractionallySizedBox(
                widthFactor: share.clamp(0.0, 1.0),
                child: Container(
                  decoration: BoxDecoration(
                    color: p.accent,
                    borderRadius: BorderRadius.circular(1.5),
                  ),
                ),
              ),
            ),
            const SizedBox(width: 12),
          ],
          Text(
            '已选 ${meta.selectedCount} · ${meta.concurrency} 并发',
            style: context.type.style(12, color: p.faint),
          ),
        ],
      ),
    );
  }
}
