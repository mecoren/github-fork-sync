import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../shell/overlays.dart';
import '../widgets/gfs_widgets.dart';

/// 长按操作面板：直接渲染 Rust 生成的 13 类菜单动作，
/// 不复制菜单文案与可用性判断。
class GfsActionSheet extends StatelessWidget {
  const GfsActionSheet({
    super.key,
    required this.menu,
    required this.onItem,
    required this.onBack,
    required this.onClose,
  });

  final MenuDto menu;
  final void Function(int index, bool sub) onItem;
  final VoidCallback onBack;
  final VoidCallback onClose;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final sub = menu.openSub != null;
    final items = sub ? menu.subItems : menu.items;
    return GfsSheetScaffold(
      onDismiss: onClose,
      child: GfsSheetSurface(
        heading: sub ? '复制' : menu.heading,
        onClose: onClose,
        maxHeightFactor: 0.8,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (sub)
              InkWell(
                onTap: onBack,
                child: Container(
                  height: 40,
                  padding: const EdgeInsets.symmetric(horizontal: 10),
                  child: Row(
                    children: [
                      Transform.rotate(
                        angle: 3.14159,
                        child: GfsIcon(
                          'chevron-right',
                          size: 14,
                          color: p.muted,
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text('返回', style: context.type.style(12, color: p.muted)),
                    ],
                  ),
                ),
              ),
            Flexible(
              child: ListView.builder(
                shrinkWrap: true,
                itemCount: items.length,
                itemBuilder: (context, index) {
                  final item = items[index];
                  return GfsMenuItemTile(
                    item: item,
                    onTap: () => onItem(index, sub),
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}
