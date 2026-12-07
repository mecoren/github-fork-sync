import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 移动端顶栏：保留 GPUI 标题栏的 logo、标题、当前 Token 与主题切换；
/// 去掉窗口最小化/最大化/关闭按钮；搜索框下放到仓库页。
class GfsTopBar extends StatelessWidget {
  const GfsTopBar({
    super.key,
    required this.meta,
    required this.onTokenTap,
    required this.onThemeTap,
  });

  final MetaSnapshot meta;
  final VoidCallback onTokenTap;
  final VoidCallback onThemeTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Container(
      height: GfsLayout.titlebarHeight,
      padding: const EdgeInsets.only(left: 12, right: 4),
      child: Row(
        children: [
          const GfsIcon('git-fork', size: 24, color: null),
          const SizedBox(width: 10),
          Text('GitHub Fork 同步', style: context.type.style(14)),
          const SizedBox(width: 8),
          Flexible(
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: onTokenTap,
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Flexible(
                    child: Text(
                      meta.activeTokenName ?? '未选择 Token',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: context.type.style(12, color: p.muted),
                    ),
                  ),
                  const SizedBox(width: 2),
                  GfsIcon('chevron-down', size: 12, color: p.faint),
                ],
              ),
            ),
          ),
          const Spacer(),
          GfsIconButton(
            icon: meta.theme == 'dark' ? 'sun' : 'moon',
            tooltip: meta.theme == 'dark' ? '切换到亮色主题' : '切换到暗色主题',
            onPressed: onThemeTap,
            tone: GfsTone.ghost,
          ),
        ],
      ),
    );
  }
}
