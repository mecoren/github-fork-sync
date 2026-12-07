import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// Toast：360 宽、p12、圆角 8、1px stroke、tip 底色、shadow_lg；
/// 移动端贴在底部导航上方，最大宽度不超过屏宽 - 24。
class GfsToastView extends StatelessWidget {
  const GfsToastView({super.key, required this.toast});

  final ToastDto toast;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final (icon, color) = switch (toast.kind) {
      'success' => ('circle-check', p.success),
      'error' => ('circle-x', p.danger),
      _ => ('info', p.accent),
    };
    return Align(
      alignment: Alignment.bottomCenter,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(12, 0, 12, 12),
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: GfsLayout.toastWidth),
          child: Container(
            padding: const EdgeInsets.all(GfsLayout.toastPadding),
            decoration: BoxDecoration(
              color: p.tip,
              borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
              border: Border.all(color: p.stroke),
              boxShadow: p.shadowLg,
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                GfsIcon(icon, size: 16, color: color),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    toast.text,
                    style: context.type.style(12, height: 1.45),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// 底部面板容器：圆角 8、flyout 面、1px stroke，顶部标题与关闭按钮。
class GfsSheetSurface extends StatelessWidget {
  const GfsSheetSurface({
    super.key,
    required this.heading,
    required this.onClose,
    required this.child,
    this.maxHeightFactor = 0.78,
    this.padding = const EdgeInsets.fromLTRB(16, 12, 16, 8),
  });

  final String heading;
  final VoidCallback onClose;
  final Widget child;
  final double maxHeightFactor;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final height = MediaQuery.sizeOf(context).height * maxHeightFactor;
    return Align(
      alignment: Alignment.bottomCenter,
      child: Padding(
        padding: const EdgeInsets.all(8),
        child: Container(
          constraints: BoxConstraints(maxHeight: height),
          width: double.infinity,
          decoration: BoxDecoration(
            color: p.flyout,
            borderRadius: BorderRadius.circular(GfsLayout.menuRadius),
            border: Border.all(color: p.stroke),
            boxShadow: p.shadowLg,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Padding(
                padding: padding,
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        heading,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.style(14),
                      ),
                    ),
                    GfsIconButton(
                      icon: 'window-close',
                      tooltip: '关闭',
                      tone: GfsTone.ghost,
                      onPressed: onClose,
                    ),
                  ],
                ),
              ),
              Flexible(child: child),
              const SizedBox(height: 8),
            ],
          ),
        ),
      ),
    );
  }
}

/// 全屏遮罩 + 居中对话框：440 宽上限、p20、圆角 8、遮罩 28% 黑。
class GfsDialogView extends StatelessWidget {
  const GfsDialogView({
    super.key,
    required this.dialog,
    required this.onCancel,
    required this.onConfirm,
  });

  final DialogDto dialog;
  final VoidCallback onCancel;
  final VoidCallback onConfirm;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final danger = dialog.kind == 'delete_token';
    final title = danger ? '删除 Token' : '同步选中的 Fork';
    final body = danger
        ? '确定删除「${dialog.tokenName ?? ''}」？此操作无法撤销。'
        : '确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。';
    final confirmLabel = danger ? '删除' : '开始同步';
    return Stack(
      children: [
        Positioned.fill(
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: onCancel,
            child: const ColoredBox(color: Color(0x47000000)),
          ),
        ),
        Center(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: ConstrainedBox(
              constraints: const BoxConstraints(
                maxWidth: GfsLayout.dialogWidth,
              ),
              child: Container(
                padding: const EdgeInsets.all(GfsLayout.dialogPadding),
                decoration: BoxDecoration(
                  color: p.flyout,
                  borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
                  border: Border.all(color: p.stroke),
                  boxShadow: p.shadowLg,
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        GfsIcon(
                          danger ? 'triangle-alert' : 'git-fork',
                          size: 20,
                          color: danger ? p.danger : p.accent,
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(title, style: context.type.style(15)),
                        ),
                      ],
                    ),
                    const SizedBox(height: 14),
                    Text(
                      body,
                      style: context.type.style(
                        12.5,
                        color: p.muted,
                        height: 1.6,
                      ),
                    ),
                    const SizedBox(height: 18),
                    Row(
                      mainAxisAlignment: MainAxisAlignment.end,
                      children: [
                        GfsButton(
                          label: '取消',
                          tone: GfsTone.plain,
                          onPressed: onCancel,
                        ),
                        const SizedBox(width: 8),
                        GfsButton(
                          label: confirmLabel,
                          tone: danger ? GfsTone.danger : GfsTone.accent,
                          onPressed: onConfirm,
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }
}

/// 遮罩 + 底部滑入动画（220ms，ease_move）。
class GfsSheetScaffold extends StatelessWidget {
  const GfsSheetScaffold({
    super.key,
    required this.child,
    required this.onDismiss,
  });

  final Widget child;
  final VoidCallback onDismiss;

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        Positioned.fill(
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: onDismiss,
            child: const ColoredBox(color: Color(0x47000000)),
          ),
        ),
        child,
      ],
    );
  }
}

/// 单个动作行：30px 行高、4px 面板内边距、图标 15、勾选标记。
class GfsMenuItemTile extends StatelessWidget {
  const GfsMenuItemTile({super.key, required this.item, required this.onTap});

  final MenuItemDto item;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    if (item.separator) {
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: 4, horizontal: 4),
        child: Container(height: 1, color: p.stroke),
      );
    }
    final color = item.disabled ? p.faint : p.ink;
    return Opacity(
      opacity: item.disabled ? 0.55 : 1,
      child: InkWell(
        onTap: item.disabled ? null : onTap,
        child: Container(
          height: 44,
          padding: const EdgeInsets.symmetric(horizontal: 10),
          child: Row(
            children: [
              SizedBox(
                width: 22,
                child: item.icon == null
                    ? null
                    : GfsIcon(item.icon!, size: 15, color: color),
              ),
              Expanded(
                child: Text(
                  item.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: context.type.style(13, color: color),
                ),
              ),
              if (item.checked) GfsIcon('check', size: 14, color: p.accent),
              if (item.hasChildren)
                GfsIcon('chevron-right', size: 14, color: p.faint),
            ],
          ),
        ),
      ),
    );
  }
}

/// 面板滑入动画包装：位移 24px + 淡入。
class GfsSheetTransition extends StatelessWidget {
  const GfsSheetTransition({super.key, required this.child, this.animation});

  final Widget child;
  final Animation<double>? animation;

  @override
  Widget build(BuildContext context) {
    final anim = animation ?? const AlwaysStoppedAnimation(1.0);
    return FadeTransition(
      opacity: anim,
      child: SlideTransition(
        position: Tween<Offset>(
          begin: const Offset(0, 0.04),
          end: Offset.zero,
        ).animate(CurvedAnimation(parent: anim, curve: easeMove)),
        child: child,
      ),
    );
  }
}
