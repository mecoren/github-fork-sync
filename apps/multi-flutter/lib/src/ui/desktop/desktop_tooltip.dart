import 'dart:async';

import 'package:flutter/material.dart';

import '../../theme/gfs_theme.dart';
import '../../theme/palette.dart';

/// GPUI Tooltip：悬停 500ms 出现、离开 300ms 消失，位于触发物上方 12px，
/// 放不下时翻到下方；不透明 flyout 面 + 1px stroke。
class DesktopTooltip extends StatefulWidget {
  const DesktopTooltip({
    super.key,
    required this.message,
    required this.child,
    this.enabled = true,
  });

  final String message;
  final Widget child;
  final bool enabled;

  @override
  State<DesktopTooltip> createState() => _DesktopTooltipState();
}

class _DesktopTooltipState extends State<DesktopTooltip> {
  Timer? _showTimer;
  Timer? _hideTimer;
  OverlayEntry? _entry;

  @override
  void dispose() {
    _showTimer?.cancel();
    _hideTimer?.cancel();
    _entry?.remove();
    _entry = null;
    super.dispose();
  }

  void _scheduleShow() {
    if (!widget.enabled) return;
    _hideTimer?.cancel();
    _hideTimer = null;
    _showTimer?.cancel();
    _showTimer = Timer(const Duration(milliseconds: 500), _show);
  }

  void _scheduleHide() {
    _showTimer?.cancel();
    _showTimer = null;
    if (_entry == null) return;
    _hideTimer?.cancel();
    _hideTimer = Timer(const Duration(milliseconds: 300), _hide);
  }

  void _hide() {
    _hiddenByPress = false;
    _entry?.remove();
    _entry = null;
  }

  bool _hiddenByPress = false;

  void _hideNow() {
    if (_entry == null) return;
    _hiddenByPress = true;
    _showTimer?.cancel();
    _hideTimer?.cancel();
    _entry?.remove();
    _entry = null;
  }

  void _show() {
    if (!mounted || _entry != null || _hiddenByPress) return;
    final box = context.findRenderObject();
    if (box is! RenderBox || !box.hasSize) return;
    final rect = box.localToGlobal(Offset.zero) & box.size;
    final overlay = Overlay.of(context);
    final palette = context.palette;
    final type = context.type;
    final text = Text(
      widget.message,
      style: type.style(14, color: palette.ink, height: 1.4),
    );
    // 先用固定估算高度定位，再把 Overlay 的测量结果贴到触发物上方/下方。
    _entry = OverlayEntry(
      builder: (context) {
        final screen = MediaQuery.sizeOf(context);
        final estimatedHeight = 28.0;
        final estimatedWidth = (widget.message.runes.length * 8.0 + 20).clamp(
          40.0,
          420.0,
        );
        final left = (rect.center.dx - estimatedWidth / 2)
            .clamp(4.0, screen.width - estimatedWidth - 4)
            .toDouble();
        final above = rect.top - 12 - estimatedHeight;
        final top = above >= 4 ? above : rect.bottom + 12;
        return Positioned(
          left: left,
          top: top,
          child: IgnorePointer(
            child: Container(
              constraints: const BoxConstraints(maxWidth: 420),
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
              decoration: BoxDecoration(
                color: palette.flyout,
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: palette.stroke),
                boxShadow: const [
                  BoxShadow(
                    color: Color.fromRGBO(0, 0, 0, 0.25),
                    offset: Offset(0, 4),
                    blurRadius: 12,
                    spreadRadius: -2,
                  ),
                ],
              ),
              child: text,
            ),
          ),
        );
      },
    );
    overlay.insert(_entry!);
  }

  @override
  Widget build(BuildContext context) {
    return MouseRegion(
      onEnter: (_) => _scheduleShow(),
      onExit: (_) => _scheduleHide(),
      child: Listener(
        behavior: HitTestBehavior.translucent,
        onPointerDown: (_) => _hideNow(),
        onPointerUp: (_) {
          if (_hiddenByPress) {
            _hiddenByPress = false;
            _scheduleShow();
          }
        },
        child: widget.child,
      ),
    );
  }
}
