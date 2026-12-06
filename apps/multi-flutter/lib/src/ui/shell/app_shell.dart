import 'package:flutter/material.dart';

import '../../bridge/api.dart';
import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../repos/repos_page.dart';
import '../settings/settings_page.dart';
import '../tokens/tokens_page.dart';
import '../widgets/gfs_widgets.dart';
import 'bottom_nav.dart';
import 'overlays.dart';
import 'top_bar.dart';

class GfsShell extends StatefulWidget {
  const GfsShell({super.key, required this.controller, this.rail = false});

  final AppController controller;

  /// 平板（600–979）：用左侧导航栏替代底部导航。
  final bool rail;

  @override
  State<GfsShell> createState() => _GfsShellState();
}

class _GfsShellState extends State<GfsShell>
    with SingleTickerProviderStateMixin {
  late final List<PageDto> _pages = navPages();
  late final AnimationController _enter = AnimationController(
    vsync: this,
    duration: pageEnterDuration,
    value: 1,
  );
  late String _page = widget.controller.meta.page;

  AppController get _controller => widget.controller;

  @override
  void initState() {
    super.initState();
    _controller.metaN.addListener(_onMeta);
  }

  @override
  void dispose() {
    _controller.metaN.removeListener(_onMeta);
    _enter.dispose();
    super.dispose();
  }

  void _onMeta() {
    final page = _controller.meta.page;
    if (page != _page) {
      _page = page;
      _enter.forward(from: 0);
    }
  }

  void _handleBack() {
    final meta = _controller.meta;
    if (meta.dialog != null) {
      _controller.closeDialog();
      return;
    }
    if (meta.menu != null) {
      _controller.closeTableMenu();
      return;
    }
    if (meta.tokenMenuOpen) {
      _controller.closeTokenMenu();
    }
    // 详情抽屉由仓库页自己的返回处理；details_shown 默认 true，
    // 不能作为“浮层打开”依据，否则首次返回无法退出应用。
  }

  bool get _overlayOpen {
    final meta = _controller.meta;
    return meta.dialog != null || meta.menu != null || meta.tokenMenuOpen;
  }

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    final index = _pages.indexWhere((page) => page.key == _page);
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: _controller.metaN,
      builder: (context, meta, _) {
        return PopScope(
          canPop: !_overlayOpen,
          onPopInvokedWithResult: (didPop, _) {
            if (!didPop) _handleBack();
          },
          child: Scaffold(
            backgroundColor: p.background,
            body: SafeArea(
              bottom: false,
              child: Stack(
                children: [
                  Row(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      if (widget.rail)
                        _TabletRail(
                          pages: _pages,
                          meta: meta,
                          onSelected: _controller.setPage,
                          onTokenTap: _controller.toggleTokenMenu,
                        ),
                      Expanded(
                        child: Column(
                          children: [
                            GfsTopBar(
                              meta: meta,
                              onTokenTap: _controller.toggleTokenMenu,
                              onThemeTap: () => _controller.setTheme(
                                meta.theme == 'dark' ? 'light' : 'dark',
                              ),
                            ),
                            Expanded(
                              child: AnimatedBuilder(
                                animation: _enter,
                                builder: (context, child) {
                                  final t = _enter.value;
                                  return Opacity(
                                    opacity: 0.4 + 0.6 * t,
                                    child: Transform.translate(
                                      offset: Offset(
                                        0,
                                        (1 - t) * pageEnterOffset,
                                      ),
                                      child: child,
                                    ),
                                  );
                                },
                                child: IndexedStack(
                                  index: index < 0 ? 0 : index,
                                  children: [
                                    GfsReposPage(controller: _controller),
                                    GfsTokensPage(controller: _controller),
                                    GfsSettingsPage(controller: _controller),
                                  ],
                                ),
                              ),
                            ),
                            GfsStatusBar(meta: meta),
                          ],
                        ),
                      ),
                    ],
                  ),
                  if (meta.toast != null)
                    Positioned(
                      left: 0,
                      right: 0,
                      // 落在状态栏之上：Toast 与 GPUI 一样不遮挡底部信息。
                      bottom: 40,
                      child: GfsToastView(toast: meta.toast!),
                    ),
                  if (meta.tokenMenuOpen)
                    GfsSheetScaffold(
                      onDismiss: _controller.closeTokenMenu,
                      child: _TokenMenu(controller: _controller, meta: meta),
                    ),
                  if (meta.dialog != null)
                    Positioned.fill(
                      child: GfsDialogView(
                        dialog: meta.dialog!,
                        onCancel: _controller.closeDialog,
                        onConfirm: _controller.confirmDialog,
                      ),
                    ),
                ],
              ),
            ),
            bottomNavigationBar: widget.rail
                ? null
                : ValueListenableBuilder<MetaSnapshot>(
                    valueListenable: _controller.metaN,
                    builder: (context, meta, _) => GfsBottomNav(
                      pages: _pages,
                      current: meta.page,
                      onSelected: _controller.setPage,
                    ),
                  ),
          ),
        );
      },
    );
  }
}

/// 顶栏 Token 下拉：列出令牌并切换当前项；移动端用底部面板呈现。
class _TokenMenu extends StatelessWidget {
  const _TokenMenu({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return GfsSheetSurface(
      heading: '选择 Token',
      onClose: controller.closeTokenMenu,
      maxHeightFactor: 0.6,
      child: ListView(
        shrinkWrap: true,
        padding: const EdgeInsets.symmetric(horizontal: 8),
        children: [
          if (meta.tokens.isEmpty)
            Padding(
              padding: const EdgeInsets.all(12),
              child: Text(
                '还没有保存任何 Token',
                style: context.type.style(12, color: p.muted),
              ),
            ),
          for (final token in meta.tokens)
            InkWell(
              onTap: () => controller.activateToken(token.id),
              child: Container(
                height: 48,
                padding: const EdgeInsets.symmetric(horizontal: 10),
                child: Row(
                  children: [
                    GfsStatusDot(
                      color: token.active ? p.success : p.faint,
                      size: 8,
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        token.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.style(13),
                      ),
                    ),
                    if (token.active)
                      GfsIcon('check', size: 14, color: p.accent),
                  ],
                ),
              ),
            ),
          const SizedBox(height: 4),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 4),
            child: GfsButton(
              label: '管理令牌',
              icon: 'key-round',
              onPressed: () {
                controller.closeTokenMenu();
                controller.setPage('tokens');
              },
            ),
          ),
        ],
      ),
    );
  }
}

/// 平板左侧导航栏：图标 + 文字、选中指示条、底部 Token 入口。
class _TabletRail extends StatelessWidget {
  const _TabletRail({
    required this.pages,
    required this.meta,
    required this.onSelected,
    required this.onTokenTap,
  });

  final List<PageDto> pages;
  final MetaSnapshot meta;
  final ValueChanged<String> onSelected;
  final VoidCallback onTokenTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Container(
      width: 76,
      decoration: BoxDecoration(
        border: Border(right: BorderSide(color: p.stroke)),
      ),
      child: Column(
        children: [
          const SizedBox(height: 8),
          for (final page in pages) ...[
            _RailItem(
              page: page,
              selected: meta.page == page.key,
              onTap: () => onSelected(page.key),
            ),
            const SizedBox(height: 4),
          ],
          const Spacer(),
          InkWell(
            onTap: onTokenTap,
            child: SizedBox(
              height: 56,
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  GfsStatusDot(
                    color: meta.activeTokenName != null ? p.success : p.faint,
                    size: 7,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    meta.activeTokenName ?? 'Token',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: context.type.style(10.5, color: p.muted),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 8),
        ],
      ),
    );
  }
}

class _RailItem extends StatelessWidget {
  const _RailItem({
    required this.page,
    required this.selected,
    required this.onTap,
  });

  final PageDto page;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return InkWell(
      onTap: onTap,
      child: SizedBox(
        height: 60,
        child: Stack(
          children: [
            if (selected)
              Positioned(
                left: 0,
                top: 22,
                child: Container(
                  width: 3,
                  height: 16,
                  decoration: BoxDecoration(
                    color: p.accent,
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
              ),
            Center(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  GfsIcon(
                    page.icon,
                    size: 20,
                    color: selected ? p.ink : p.muted,
                  ),
                  const SizedBox(height: 3),
                  Text(
                    page.label,
                    style: context.type.style(
                      11,
                      color: selected ? p.ink : p.muted,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
