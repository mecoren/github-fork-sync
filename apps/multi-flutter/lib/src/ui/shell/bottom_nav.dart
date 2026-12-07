import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 底部导航：仓库 / 令牌 / 设置。
/// 视觉沿用 GPUI 导航项（36 高、4 间距、3×16 指示条、220ms 滑动）。
class GfsBottomNav extends StatelessWidget {
  const GfsBottomNav({
    super.key,
    required this.pages,
    required this.current,
    required this.onSelected,
  });

  final List<PageDto> pages;
  final String current;
  final ValueChanged<String> onSelected;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final index = pages
        .indexWhere((page) => page.key == current)
        .clamp(0, pages.length - 1);
    return Container(
      decoration: BoxDecoration(
        color: p.surface,
        border: Border(top: BorderSide(color: p.stroke)),
      ),
      child: SafeArea(
        top: false,
        child: LayoutBuilder(
          builder: (context, constraints) {
            final itemWidth = constraints.maxWidth / pages.length;
            return SizedBox(
              height: 60,
              child: Stack(
                children: [
                  AnimatedPositioned(
                    duration: MediaQuery.disableAnimationsOf(context)
                        ? Duration.zero
                        : navIndicatorDuration,
                    curve: easeMove,
                    left: index * itemWidth + itemWidth / 2 - 8,
                    top: 0,
                    width: GfsLayout.navIndicatorHeight,
                    height: GfsLayout.navIndicatorWidth,
                    child: Container(
                      decoration: BoxDecoration(
                        color: p.accent,
                        borderRadius: BorderRadius.circular(
                          GfsLayout.navIndicatorRadius,
                        ),
                      ),
                    ),
                  ),
                  Row(
                    children: [
                      for (final page in pages)
                        Expanded(
                          child: GestureDetector(
                            behavior: HitTestBehavior.opaque,
                            onTap: () => onSelected(page.key),
                            child: Column(
                              mainAxisAlignment: MainAxisAlignment.center,
                              children: [
                                const SizedBox(height: 8),
                                GfsIcon(
                                  page.icon,
                                  size: 20,
                                  color: page.key == current
                                      ? p.accent
                                      : p.faint,
                                ),
                                const SizedBox(height: 4),
                                Text(
                                  page.label,
                                  style: context.type.style(
                                    11,
                                    color: page.key == current
                                        ? p.ink
                                        : p.muted,
                                    height: 1.2,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                    ],
                  ),
                ],
              ),
            );
          },
        ),
      ),
    );
  }
}
