import 'package:flutter/material.dart';

import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 标题栏搜索框的移动端形态：32px 视觉高度、4px 圆角、更强底边、
/// 聚焦时白面 + 2px accent 底边、有内容时 accent 55% 描边 + 淡 accent 面。
class GfsSearchField extends StatefulWidget {
  const GfsSearchField({
    super.key,
    required this.query,
    required this.onChanged,
    required this.onClear,
    required this.focusNode,
  });

  final String query;
  final ValueChanged<String> onChanged;
  final VoidCallback onClear;
  final FocusNode focusNode;

  @override
  State<GfsSearchField> createState() => _GfsSearchFieldState();
}

class _GfsSearchFieldState extends State<GfsSearchField> {
  late final TextEditingController _controller = TextEditingController(
    text: widget.query,
  );
  bool _focused = false;

  @override
  void initState() {
    super.initState();
    widget.focusNode.addListener(_onFocus);
  }

  void _onFocus() {
    setState(() => _focused = widget.focusNode.hasFocus);
  }

  @override
  void didUpdateWidget(GfsSearchField oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.query != _controller.text && !widget.focusNode.hasFocus) {
      _controller.text = widget.query;
      _controller.selection = TextSelection.collapsed(
        offset: widget.query.length,
      );
    }
  }

  @override
  void dispose() {
    widget.focusNode.removeListener(_onFocus);
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final filled = widget.query.trim().isNotEmpty;
    final borderColor = filled ? p.accent.withValues(alpha: 0.55) : p.stroke;
    final background = filled
        ? Color.alphaBlend(p.accent.withValues(alpha: 0.09), p.control)
        : p.layerStrong;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: GfsLayout.pagePadding),
      child: Container(
        height: 36,
        padding: const EdgeInsets.only(left: 10, right: 4),
        decoration: BoxDecoration(
          color: background,
          borderRadius: BorderRadius.circular(4),
          border: Border.all(color: borderColor),
        ),
        child: Stack(
          clipBehavior: Clip.none,
          children: [
            if (_focused || filled)
              Positioned(
                left: 3,
                right: 3,
                bottom: 0,
                height: _focused ? 2 : 1,
                child: ColoredBox(color: p.accent),
              ),
            Row(
              children: [
                GfsIcon('search', size: 14, color: p.faint),
                const SizedBox(width: 8),
                Expanded(
                  child: TextField(
                    controller: _controller,
                    focusNode: widget.focusNode,
                    onChanged: widget.onChanged,
                    style: context.type.style(13, height: 1.25),
                    cursorColor: p.accent,
                    decoration: InputDecoration(
                      isDense: true,
                      border: InputBorder.none,
                      contentPadding: const EdgeInsets.symmetric(vertical: 8),
                      hintText: '搜索仓库名称或描述',
                      hintStyle: context.type.style(
                        13,
                        color: p.faint,
                        height: 1.25,
                      ),
                    ),
                  ),
                ),
                if (filled)
                  GestureDetector(
                    behavior: HitTestBehavior.opaque,
                    onTap: widget.onClear,
                    child: const SizedBox(
                      width: 32,
                      height: 32,
                      child: Center(child: GfsIcon('window-close', size: 13)),
                    ),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
