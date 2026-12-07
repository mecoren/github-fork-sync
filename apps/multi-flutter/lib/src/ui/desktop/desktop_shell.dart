import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
// ignore: deprecated_member_use
import 'package:window_manager/legacy.dart';

import '../../bridge/dto.dart';
import '../../platform/window.dart';
import '../../state/app_controller.dart';
import '../../theme/desktop_metrics.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/motion.dart';
import '../../theme/palette.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';
import 'desktop_settings_page.dart';
import 'desktop_tooltip.dart';
import 'desktop_tokens_page.dart';
import 'repos/desktop_repos_page.dart';

/// Windows 桌面端外壳：标题栏 / 侧边导航 / 页面 / 状态栏 / 全局浮层。
class DesktopShell extends StatefulWidget {
  const DesktopShell({super.key, required this.controller});

  final AppController controller;

  @override
  State<DesktopShell> createState() => _DesktopShellState();
}

class _DesktopShellState extends State<DesktopShell> {
  @override
  Widget build(BuildContext context) {
    final controller = widget.controller;
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: controller.metaN,
      builder: (context, meta, _) {
        final palette = context.palette;
        final page = _pageFor(meta.page);
        return Focus(
          autofocus: true,
          onKeyEvent: (node, event) => _handleKey(event),
          child: ColoredBox(
            color: palette.background,
            child: Stack(
              children: [
                Column(
                  children: [
                    _TitleBar(controller: controller, meta: meta),
                    Expanded(
                      child: Row(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          _Nav(controller: controller, meta: meta),
                          // 状态栏只在内容列内，左侧导航贯穿到底（GPUI 基准）。
                          Expanded(
                            child: Column(
                              children: [
                                Expanded(
                                  child: AnimatedSwitcher(
                                    duration: Duration(
                                      milliseconds: context.gfs.reduceMotion
                                          ? 0
                                          : GfsDesktop.pageTransitionDurationMs,
                                    ),
                                    transitionBuilder: (child, animation) {
                                      final value = CurvedAnimation(
                                        parent: animation,
                                        curve: easeOut,
                                      );
                                      return FadeTransition(
                                        opacity: value,
                                        child: AnimatedBuilder(
                                          animation: value,
                                          builder: (context, inner) =>
                                              Transform.translate(
                                                offset: Offset(
                                                  0,
                                                  6 * (1 - value.value),
                                                ),
                                                child: inner,
                                              ),
                                          child: child,
                                        ),
                                      );
                                    },
                                    child: KeyedSubtree(
                                      key: ValueKey(meta.page),
                                      child: page,
                                    ),
                                  ),
                                ),
                                _StatusBar(controller: controller, meta: meta),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
                if (meta.tokenMenuOpen)
                  _TokenMenuLayer(controller: controller, meta: meta),
                if (meta.toast != null)
                  _ToastLayer(
                    key: ValueKey(meta.toast!.id),
                    toast: meta.toast!,
                  ),
                if (meta.dialog != null)
                  _DialogLayer(controller: controller, meta: meta),
                if (meta.menu != null)
                  _TableMenuLayer(controller: controller, meta: meta),
              ],
            ),
          ),
        );
      },
    );
  }

  /// 把桌面快捷键交给 Rust 状态机；输入框内只放行编辑类按键。
  KeyEventResult _handleKey(KeyEvent event) {
    if (event is! KeyDownEvent && event is! KeyRepeatEvent) {
      return KeyEventResult.ignored;
    }
    final key = _mapKey(event.logicalKey);
    if (key == null) return KeyEventResult.ignored;
    final keyboard = HardwareKeyboard.instance;
    final handled = widget.controller.handleKey(
      key,
      control: keyboard.isControlPressed,
      shift: keyboard.isShiftPressed,
      alt: keyboard.isAltPressed,
      typing: _typing,
    );
    return handled ? KeyEventResult.handled : KeyEventResult.ignored;
  }

  bool get _typing {
    final context = FocusManager.instance.primaryFocus?.context;
    if (context == null) return false;
    return context.findAncestorWidgetOfExactType<EditableText>() != null;
  }

  String? _mapKey(LogicalKeyboardKey key) {
    if (key == LogicalKeyboardKey.escape) return 'escape';
    if (key == LogicalKeyboardKey.keyF) return 'f';
    if (key == LogicalKeyboardKey.keyB) return 'b';
    if (key == LogicalKeyboardKey.keyA) return 'a';
    if (key == LogicalKeyboardKey.keyC) return 'c';
    if (key == LogicalKeyboardKey.digit1) return '1';
    if (key == LogicalKeyboardKey.digit2) return '2';
    if (key == LogicalKeyboardKey.digit3) return '3';
    if (key == LogicalKeyboardKey.slash) return '/';
    if (key == LogicalKeyboardKey.space) return 'space';
    if (key == LogicalKeyboardKey.arrowUp) return 'up';
    if (key == LogicalKeyboardKey.arrowDown) return 'down';
    if (key == LogicalKeyboardKey.home) return 'home';
    if (key == LogicalKeyboardKey.end) return 'end';
    if (key == LogicalKeyboardKey.pageUp) return 'pageup';
    if (key == LogicalKeyboardKey.pageDown) return 'pagedown';
    return null;
  }

  Widget _pageFor(String page) {
    switch (page) {
      case 'tokens':
        return DesktopTokensPage(controller: widget.controller);
      case 'settings':
        return DesktopSettingsPage(controller: widget.controller);
      default:
        return DesktopReposPage(controller: widget.controller);
    }
  }
}

class _TitleBar extends StatelessWidget {
  const _TitleBar({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final searchWidth = (MediaQuery.sizeOf(context).width * 0.3)
        .clamp(GfsDesktop.searchMinWidth, GfsDesktop.searchMaxWidth)
        .toDouble();
    final dragSpacer = Expanded(
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onDoubleTap: () => GfsWindow.instance.toggleMaximize(),
        child: DragToMoveArea(child: const SizedBox.expand()),
      ),
    );
    return SizedBox(
      height: GfsDesktop.titlebarHeight,
      child: Row(
        children: [
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            onDoubleTap: () => GfsWindow.instance.toggleMaximize(),
            child: DragToMoveArea(
              child: Padding(
                padding: const EdgeInsets.only(left: 12, right: 4),
                child: Row(
                  children: [
                    GfsIcon('git-fork', size: 24, color: palette.accent),
                    const SizedBox(width: 10),
                    Text(
                      'GitHub Fork 同步',
                      maxLines: 1,
                      style: context.type.style(14, color: palette.ink),
                    ),
                    const SizedBox(width: 10),
                    Text(
                      meta.activeTokenName ?? '未选择 Token',
                      maxLines: 1,
                      style: context.type.style(12, color: palette.muted),
                    ),
                  ],
                ),
              ),
            ),
          ),
          if (meta.page == 'repos') ...[
            dragSpacer,
            SizedBox(
              width: searchWidth,
              child: _SearchField(controller: controller, meta: meta),
            ),
            dragSpacer,
          ] else
            dragSpacer,
          DesktopTooltip(
            message: '切换主题',
            child: _ThemeCaptionButton(controller: controller, meta: meta),
          ),
          _CaptionButton(
            icon: 'window-minimize',
            onTap: () => GfsWindow.instance.minimize(),
          ),
          _MaximizeCaptionButton(),
          _CaptionButton(
            icon: 'window-close',
            dangerHover: true,
            onTap: () => GfsWindow.instance.close(),
          ),
        ],
      ),
    );
  }
}

class _CaptionButton extends StatefulWidget {
  const _CaptionButton({
    required this.icon,
    this.onTap,
    this.dangerHover = false,
  });

  final String icon;
  final VoidCallback? onTap;
  final bool dangerHover;

  @override
  State<_CaptionButton> createState() => _CaptionButtonState();
}

class _CaptionButtonState extends State<_CaptionButton> {
  bool _hover = false;
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final background = _pressed
        ? (widget.dangerHover ? palette.danger : palette.press)
        : _hover
        ? (widget.dangerHover ? palette.danger : palette.controlHover)
        : Colors.transparent;
    final color = widget.dangerHover && (_hover || _pressed)
        ? palette.onDanger
        : palette.ink;
    return MouseRegion(
      cursor: SystemMouseCursors.basic,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (_) => setState(() => _pressed = true),
        onTapCancel: () => setState(() => _pressed = false),
        onTapUp: (_) => setState(() => _pressed = false),
        onTap: widget.onTap,
        child: Container(
          width: GfsDesktop.captionWidth,
          height: GfsDesktop.captionHeight,
          color: background,
          alignment: Alignment.center,
          child: GfsIcon(widget.icon, size: 14, color: color),
        ),
      ),
    );
  }
}

class _MaximizeCaptionButton extends StatefulWidget {
  @override
  State<_MaximizeCaptionButton> createState() => _MaximizeCaptionButtonState();
}

class _MaximizeCaptionButtonState extends State<_MaximizeCaptionButton> {
  bool _maximized = false;

  @override
  void initState() {
    super.initState();
    GfsWindow.instance.isMaximized.addListener(_sync);
  }

  void _sync() {
    setState(() => _maximized = GfsWindow.instance.isMaximized.value);
  }

  @override
  void dispose() {
    GfsWindow.instance.isMaximized.removeListener(_sync);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return _CaptionButton(
      icon: _maximized ? 'window-restore' : 'window-maximize',
      onTap: () => GfsWindow.instance.toggleMaximize(),
    );
  }
}

class _ThemeCaptionButton extends StatelessWidget {
  const _ThemeCaptionButton({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final next = meta.theme == 'dark' ? 'light' : 'dark';
    return _CaptionButton(
      icon: 'contrast',
      onTap: () => controller.setTheme(next),
    );
  }
}

class _SearchField extends StatefulWidget {
  const _SearchField({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  State<_SearchField> createState() => _SearchFieldState();
}

class _SearchFieldState extends State<_SearchField> {
  final _focus = FocusNode();
  late final TextEditingController _text = TextEditingController(
    text: widget.meta.query,
  );
  String _lastSent = '';

  @override
  void initState() {
    super.initState();
    _lastSent = widget.meta.query;
    _focus.addListener(_onFocusChanged);
    widget.controller.searchFocusN.addListener(_focusSearch);
  }

  @override
  void didUpdateWidget(_SearchField oldWidget) {
    super.didUpdateWidget(oldWidget);
    final query = widget.meta.query;
    if (query != _lastSent && query != _text.text) {
      _lastSent = query;
      _text.text = query;
      _text.selection = TextSelection.collapsed(offset: query.length);
    }
  }

  void _focusSearch() {
    _focus.requestFocus();
    _text.selection = TextSelection(
      baseOffset: 0,
      extentOffset: _text.text.length,
    );
  }

  void _onFocusChanged() => setState(() {});

  @override
  void dispose() {
    widget.controller.searchFocusN.removeListener(_focusSearch);
    _focus.removeListener(_onFocusChanged);
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final filled = widget.meta.query.trim().isNotEmpty;
    final focused = _focus.hasFocus;
    final empty = _text.text.isEmpty;
    final width = MediaQuery.sizeOf(context).width * 0.3;
    final border = filled
        ? palette.accent.withValues(alpha: 0.55)
        : palette.stroke;
    final background = filled
        ? Color.alphaBlend(
            palette.accent.withValues(alpha: 0.09),
            palette.control,
          )
        : palette.layerStrong;
    return SizedBox(
      height: GfsDesktop.searchHeight,
      child: Stack(
        children: [
          Container(
            decoration: BoxDecoration(
              color: background,
              borderRadius: BorderRadius.circular(4),
              border: Border.all(color: border),
            ),
            child: Row(
              children: [
                const SizedBox(width: 9),
                GfsIcon(
                  'search',
                  size: 16,
                  color: filled ? palette.accent : palette.muted,
                ),
                const SizedBox(width: 9),
                Expanded(
                  child: TextField(
                    controller: _text,
                    focusNode: _focus,
                    cursorColor: palette.accent,
                    cursorWidth: 1,
                    style: context.type.style(
                      13,
                      color: palette.ink,
                      height: 1.25,
                    ),
                    decoration: InputDecoration.collapsed(
                      hintText: '搜索仓库…',
                      hintStyle: context.type.style(
                        13,
                        color: palette.faint,
                        height: 1.25,
                      ),
                    ),
                    onChanged: (value) {
                      _lastSent = value;
                      widget.controller.queryChanged(value);
                    },
                  ),
                ),
                if (!empty)
                  MouseRegion(
                    cursor: SystemMouseCursors.click,
                    child: GestureDetector(
                      onTap: () {
                        _text.clear();
                        _lastSent = '';
                        widget.controller.clearSearch();
                        _focus.requestFocus();
                      },
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 8),
                        child: GfsIcon(
                          'circle-x',
                          size: 14,
                          color: palette.muted,
                        ),
                      ),
                    ),
                  )
                else
                  const SizedBox(width: 10),
              ],
            ),
          ),
          if (empty && !focused && width >= 300)
            Positioned(
              right: 7,
              top: 0,
              bottom: 0,
              child: Center(
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 5,
                    vertical: 1,
                  ),
                  decoration: BoxDecoration(
                    border: Border.all(color: palette.strokeStrong),
                    borderRadius: BorderRadius.circular(3),
                  ),
                  child: Text(
                    'Ctrl+F',
                    style: context.type.style(
                      11,
                      color: palette.faint,
                      height: 1.25,
                    ),
                  ),
                ),
              ),
            ),
          if (focused)
            Positioned(
              left: 3,
              right: 3,
              bottom: 0,
              child: Container(
                height: 2,
                decoration: BoxDecoration(
                  color: palette.accent,
                  borderRadius: const BorderRadius.vertical(
                    bottom: Radius.circular(4),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _Nav extends StatelessWidget {
  const _Nav({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final expanded = meta.navExpanded;
    final width = expanded ? GfsLayout.navWidth : GfsLayout.navRail;
    final pages = const [
      ('repos', '仓库', 'git-fork'),
      ('tokens', '令牌', 'key-round'),
      ('settings', '设置', 'settings'),
    ];
    final selectedIndex = pages.indexWhere((page) => page.$1 == meta.page);
    return AnimatedContainer(
      duration: const Duration(milliseconds: 0),
      width: width,
      padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _NavItem(
            icon: 'menu',
            label: '',
            expanded: expanded,
            selected: false,
            onTap: controller.toggleNav,
            tooltip: expanded ? '收起导航' : '展开导航',
          ),
          const SizedBox(height: 4),
          Expanded(
            child: Stack(
              children: [
                AnimatedPositioned(
                  duration: context.gfs.reduceMotion
                      ? Duration.zero
                      : const Duration(
                          milliseconds: GfsDesktop.navIndicatorDurationMs,
                        ),
                  curve: easeMove,
                  left: 0,
                  top: selectedIndex < 0 ? 0 : selectedIndex * 40 + 10,
                  width: GfsLayout.navIndicatorWidth,
                  height: GfsLayout.navIndicatorHeight,
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      color: palette.accent,
                      borderRadius: BorderRadius.circular(
                        GfsLayout.navIndicatorRadius,
                      ),
                    ),
                  ),
                ),
                Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    for (final page in pages) ...[
                      _NavItem(
                        icon: page.$3,
                        label: page.$2,
                        expanded: expanded,
                        selected: meta.page == page.$1,
                        onTap: () => controller.setPage(page.$1),
                      ),
                      const SizedBox(height: 4),
                    ],
                  ],
                ),
              ],
            ),
          ),
          _TokenFooter(controller: controller, meta: meta, expanded: expanded),
        ],
      ),
    );
  }
}

class _NavItem extends StatefulWidget {
  const _NavItem({
    required this.icon,
    required this.label,
    required this.expanded,
    required this.selected,
    required this.onTap,
    this.tooltip,
  });

  final String icon;
  final String label;
  final bool expanded;
  final bool selected;
  final VoidCallback onTap;
  final String? tooltip;

  @override
  State<_NavItem> createState() => _NavItemState();
}

class _NavItemState extends State<_NavItem> {
  bool _hover = false;
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final background = _pressed
        ? palette.press
        : _hover
        ? (widget.selected ? palette.hoverStrong : palette.hover)
        : (widget.selected ? palette.hoverStrong : Colors.transparent);
    final color = widget.selected || _hover ? palette.ink : palette.muted;
    final content = Container(
      height: GfsLayout.navItemHeight,
      padding: EdgeInsets.symmetric(horizontal: widget.expanded ? 12 : 0),
      decoration: BoxDecoration(
        color: background,
        borderRadius: BorderRadius.circular(4),
      ),
      child: Row(
        mainAxisAlignment: widget.expanded
            ? MainAxisAlignment.start
            : MainAxisAlignment.center,
        children: [
          GfsIcon(widget.icon, size: 16, color: color),
          if (widget.expanded && widget.label.isNotEmpty) ...[
            const SizedBox(width: 12),
            Expanded(
              child: Text(
                widget.label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: context.type.style(13, color: color),
              ),
            ),
          ],
        ],
      ),
    );
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (_) => setState(() => _pressed = true),
        onTapCancel: () => setState(() => _pressed = false),
        onTapUp: (_) => setState(() => _pressed = false),
        onTap: widget.onTap,
        child: widget.tooltip != null
            ? DesktopTooltip(message: widget.tooltip!, child: content)
            : content,
      ),
    );
  }
}

class _TokenFooter extends StatelessWidget {
  const _TokenFooter({
    required this.controller,
    required this.meta,
    required this.expanded,
  });

  final AppController controller;
  final MetaSnapshot meta;
  final bool expanded;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final hasToken = meta.activeTokenName != null;
    return _HoverSurface(
      onTap: () {
        if (meta.tokens.isEmpty) {
          controller.setPage('tokens');
        } else {
          controller.toggleTokenMenu();
        }
      },
      builder: (hover) => Container(
        height: 36,
        padding: EdgeInsets.symmetric(horizontal: expanded ? 12 : 0),
        decoration: BoxDecoration(
          color: hover ? palette.hover : Colors.transparent,
          borderRadius: BorderRadius.circular(4),
        ),
        child: Row(
          mainAxisAlignment: expanded
              ? MainAxisAlignment.start
              : MainAxisAlignment.center,
          children: [
            GfsStatusDot(
              color: hasToken ? palette.success : palette.faint,
              size: 7,
            ),
            if (expanded) ...[
              const SizedBox(width: 12),
              Expanded(
                child: Text(
                  meta.activeTokenName ?? '未选择 Token',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: context.type.style(12.5, color: palette.muted),
                ),
              ),
              if (meta.tokens.isNotEmpty)
                GfsIcon('chevron-down', size: 12, color: palette.faint),
            ],
          ],
        ),
      ),
    );
  }
}

class _StatusBar extends StatelessWidget {
  const _StatusBar({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final progress = meta.progress;
    final progressText = progress == null
        ? ''
        : '${progress.phase == 'check' ? '检查' : '同步'} ${progress.done}/${progress.total} '
              '${progress.phase == 'check' ? '检查中' : '同步中'}';
    final share = progress == null || progress.total == 0
        ? 0.0
        : progress.done / progress.total;
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        GfsDesktop.statusPaddingX,
        GfsDesktop.statusPaddingTop,
        GfsDesktop.statusPaddingX,
        GfsDesktop.statusPaddingBottom,
      ),
      child: Row(
        children: [
          GfsStatusDot(
            color: meta.activeTokenName != null
                ? palette.success
                : palette.faint,
            size: 6,
          ),
          const SizedBox(width: 12),
          Text(
            meta.activeTokenName ?? '未选择 Token',
            style: context.type.style(12, color: palette.faint),
          ),
          const SizedBox(width: 12),
          Text('·', style: context.type.style(12, color: palette.faint)),
          const SizedBox(width: 12),
          Text(
            '${meta.repoCount} 个仓库 / ${meta.forkCount} 个 Fork',
            style: context.type.style(12, color: palette.faint),
          ),
          const Spacer(),
          if (progress != null) ...[
            GfsSpinner(size: 12, color: palette.accent),
            const SizedBox(width: 8),
            Text(
              progressText,
              style: context.type.style(12, color: palette.faint),
            ),
            const SizedBox(width: 8),
            Container(
              width: GfsDesktop.progressWidth,
              height: GfsDesktop.progressHeight,
              decoration: BoxDecoration(
                color: palette.stroke,
                borderRadius: BorderRadius.circular(1.5),
              ),
              alignment: Alignment.centerLeft,
              child: FractionallySizedBox(
                widthFactor: share.clamp(0.0, 1.0),
                child: Container(
                  decoration: BoxDecoration(
                    color: palette.accent,
                    borderRadius: BorderRadius.circular(1.5),
                  ),
                ),
              ),
            ),
            const SizedBox(width: 12),
          ],
          Text(
            '已选 ${meta.selectedIds.length} · ${meta.concurrency} 并发',
            style: context.type.style(12, color: palette.faint),
          ),
        ],
      ),
    );
  }
}

class _HoverSurface extends StatefulWidget {
  const _HoverSurface({required this.builder, required this.onTap});

  final Widget Function(bool hover) builder;
  final VoidCallback onTap;

  @override
  State<_HoverSurface> createState() => _HoverSurfaceState();
}

class _HoverSurfaceState extends State<_HoverSurface> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: widget.onTap,
        child: widget.builder(_hover),
      ),
    );
  }
}

class _TokenMenuLayer extends StatelessWidget {
  const _TokenMenuLayer({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final navWidth = meta.navExpanded ? GfsLayout.navWidth : GfsLayout.navRail;
    final height = meta.tokens.length * 32 + 8 + 2;
    final viewport = MediaQuery.sizeOf(context);
    final top = math.max(4.0, viewport.height - 8 - 36 - 4 - height);
    return Stack(
      children: [
        Positioned.fill(
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: controller.closeTokenMenu,
          ),
        ),
        Positioned(
          left: 4,
          top: top,
          width: math.max(navWidth - 8, 160),
          child: Container(
            padding: const EdgeInsets.all(4),
            decoration: BoxDecoration(
              color: palette.flyout,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: palette.strokeStrong),
            ),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                for (final token in meta.tokens)
                  _TokenMenuRow(
                    token: token,
                    onTap: () => controller.activateToken(token.id),
                  ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

class _TokenMenuRow extends StatefulWidget {
  const _TokenMenuRow({required this.token, required this.onTap});

  final TokenDto token;
  final VoidCallback onTap;

  @override
  State<_TokenMenuRow> createState() => _TokenMenuRowState();
}

class _TokenMenuRowState extends State<_TokenMenuRow> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final active = widget.token.active;
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: widget.onTap,
        child: Container(
          height: 32,
          padding: const EdgeInsets.symmetric(horizontal: 12),
          decoration: BoxDecoration(
            color: _hover ? palette.hover : Colors.transparent,
            borderRadius: BorderRadius.circular(4),
          ),
          child: Row(
            children: [
              if (active)
                Container(
                  width: 3,
                  height: 16,
                  margin: const EdgeInsets.only(right: 9),
                  decoration: BoxDecoration(
                    color: palette.accent,
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
              Expanded(
                child: Text(
                  widget.token.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: context.type.style(
                    13,
                    color: active ? palette.accent : palette.ink,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _ToastLayer extends StatelessWidget {
  const _ToastLayer({super.key, required this.toast});

  final ToastDto toast;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final (icon, color) = switch (toast.kind) {
      'success' => ('circle-check', palette.success),
      'error' => ('circle-x', palette.danger),
      _ => ('info', palette.accent),
    };
    return Positioned(
      right: 20,
      bottom: 42,
      child: Container(
        width: GfsLayout.toastWidth,
        padding: const EdgeInsets.all(GfsLayout.toastPadding),
        decoration: BoxDecoration(
          color: palette.tip,
          borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
          border: Border.all(color: palette.stroke),
          boxShadow: palette.shadowLg,
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            GfsIcon(icon, size: 16, color: color),
            const SizedBox(width: 8),
            Expanded(
              child: Text(
                toast.text,
                style: context.type.style(12, color: palette.ink, height: 1.45),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _DialogLayer extends StatelessWidget {
  const _DialogLayer({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final dialog = meta.dialog!;
    final isSync = dialog.kind == 'sync';
    return Positioned.fill(
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () {},
        child: ColoredBox(
          color: Colors.black.withValues(alpha: 0.28),
          child: Center(
            child: Container(
              width: GfsLayout.dialogWidth,
              padding: const EdgeInsets.all(GfsLayout.dialogPadding),
              decoration: BoxDecoration(
                color: palette.flyout,
                borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
                border: Border.all(color: palette.stroke),
              ),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      GfsIcon(
                        isSync ? 'git-fork' : 'triangle-alert',
                        size: 20,
                        color: isSync ? palette.accent : palette.danger,
                      ),
                      const SizedBox(width: 8),
                      Text(
                        isSync ? '同步选中的 Fork' : '删除 Token',
                        style: context.type.style(15, color: palette.ink),
                      ),
                    ],
                  ),
                  const SizedBox(height: 16),
                  Text(
                    isSync
                        ? '确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。'
                        : '确定删除「${dialog.tokenName ?? ''}」？此操作无法撤销。',
                    style: context.type.style(
                      12.5,
                      color: palette.muted,
                      height: 1.6,
                    ),
                  ),
                  const SizedBox(height: 16),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      _DialogButton(label: '取消', onTap: controller.closeDialog),
                      const SizedBox(width: 8),
                      _DialogButton(
                        label: isSync ? '开始同步' : '删除',
                        accent: isSync,
                        danger: !isSync,
                        onTap: controller.confirmDialog,
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _DialogButton extends StatefulWidget {
  const _DialogButton({
    required this.label,
    required this.onTap,
    this.accent = false,
    this.danger = false,
  });

  final String label;
  final VoidCallback onTap;
  final bool accent;
  final bool danger;

  @override
  State<_DialogButton> createState() => _DialogButtonState();
}

class _DialogButtonState extends State<_DialogButton> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final background = widget.accent
        ? (_hover ? brighter(palette.accent) : palette.accent)
        : widget.danger
        ? palette.danger
        : (_hover ? palette.controlHover : palette.control);
    final foreground = widget.accent || widget.danger
        ? (widget.danger ? palette.onDanger : palette.onAccent)
        : palette.ink;
    return MouseRegion(
      cursor: SystemMouseCursors.click,
      onEnter: (_) => setState(() => _hover = true),
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        onTap: widget.onTap,
        child: Container(
          height: 32,
          padding: const EdgeInsets.symmetric(horizontal: 12),
          decoration: BoxDecoration(
            color: background,
            borderRadius: BorderRadius.circular(4),
            border: Border.all(
              color: widget.accent || widget.danger
                  ? Colors.transparent
                  : palette.stroke,
            ),
          ),
          alignment: Alignment.center,
          child: Text(
            widget.label,
            style: context.type.style(13, color: foreground),
          ),
        ),
      ),
    );
  }
}

/// 表格表头/行菜单：250 宽、30 行高、子菜单 +254，锚点取 FFI 传入的窗口坐标。
class _TableMenuLayer extends StatelessWidget {
  const _TableMenuLayer({required this.controller, required this.meta});

  final AppController controller;
  final MetaSnapshot meta;

  @override
  Widget build(BuildContext context) {
    final menu = meta.menu!;
    final viewport = MediaQuery.sizeOf(context);
    const panelWidth = GfsLayout.menuWidth;
    final panelHeight = _panelHeight(menu.items);
    final left = menu.x
        .clamp(4.0, math.max(4.0, viewport.width - panelWidth - 4))
        .toDouble();
    final top = menu.y
        .clamp(4.0, math.max(4.0, viewport.height - panelHeight - 4))
        .toDouble();
    final subIndex = menu.openSub;
    final subHeight = _panelHeight(menu.subItems);
    final subRight = left + panelWidth + 4;
    final subLeft = subRight + panelWidth <= viewport.width - 4
        ? subRight
        : math.max(4.0, left - panelWidth - 4);
    final subTop = (top + 4 + (subIndex ?? 0) * 30)
        .clamp(4.0, math.max(4.0, viewport.height - subHeight - 4))
        .toDouble();
    return Stack(
      children: [
        Positioned.fill(
          child: Listener(
            behavior: HitTestBehavior.opaque,
            onPointerDown: (_) => controller.closeTableMenu(),
            child: const SizedBox.expand(),
          ),
        ),
        Positioned(
          left: left,
          top: top,
          width: panelWidth,
          child: _MenuPanel(
            items: menu.items,
            controller: controller,
            onHover: (index) => controller.tableMenuHover(index),
          ),
        ),
        if (subIndex != null)
          Positioned(
            left: subLeft,
            top: subTop,
            width: panelWidth,
            child: _MenuPanel(
              items: menu.subItems,
              controller: controller,
              sub: true,
            ),
          ),
      ],
    );
  }

  double _panelHeight(List<MenuItemDto> items) {
    var height = GfsLayout.menuPadding * 2 + 2;
    for (final item in items) {
      height += item.separator ? 9 : 30;
    }
    return height;
  }
}

class _MenuPanel extends StatelessWidget {
  const _MenuPanel({
    required this.items,
    required this.controller,
    this.onHover,
    this.sub = false,
  });

  final List<MenuItemDto> items;
  final AppController controller;
  final ValueChanged<int>? onHover;
  final bool sub;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.all(GfsLayout.menuPadding),
      decoration: BoxDecoration(
        color: palette.flyout,
        borderRadius: BorderRadius.circular(GfsLayout.menuRadius),
        border: Border.all(color: palette.strokeStrong),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (var i = 0; i < items.length; i++)
            if (items[i].separator)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 4),
                child: Container(height: 1, color: palette.stroke),
              )
            else
              _MenuRow(
                item: items[i],
                onHover: onHover == null ? null : () => onHover!(i),
                onTap: () => controller.menuClick(i, sub: sub),
              ),
        ],
      ),
    );
  }
}

class _MenuRow extends StatefulWidget {
  const _MenuRow({required this.item, required this.onTap, this.onHover});

  final MenuItemDto item;
  final VoidCallback onTap;
  final VoidCallback? onHover;

  @override
  State<_MenuRow> createState() => _MenuRowState();
}

class _MenuRowState extends State<_MenuRow> {
  bool _hover = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final disabled = widget.item.disabled;
    final color = disabled ? palette.faint : palette.ink;
    return MouseRegion(
      cursor: disabled ? SystemMouseCursors.basic : SystemMouseCursors.click,
      onEnter: (_) {
        setState(() => _hover = true);
        widget.onHover?.call();
      },
      onExit: (_) => setState(() => _hover = false),
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: disabled ? null : widget.onTap,
        child: Container(
          height: 30,
          padding: const EdgeInsets.symmetric(horizontal: 10),
          decoration: BoxDecoration(
            color: _hover && !disabled ? palette.hover : Colors.transparent,
            borderRadius: BorderRadius.circular(4),
          ),
          child: Row(
            children: [
              SizedBox(
                width: 16,
                height: 16,
                child: widget.item.checked
                    ? GfsIcon('check', size: 16, color: color)
                    : (widget.item.icon != null
                          ? GfsIcon(widget.item.icon!, size: 16, color: color)
                          : null),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Text(
                  widget.item.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: context.type.style(13, color: color, height: 1.4),
                ),
              ),
              if (widget.item.hint != null)
                Text(
                  widget.item.hint!,
                  style: context.type.style(12, color: palette.faint),
                ),
              if (widget.item.hasChildren) ...[
                const SizedBox(width: 6),
                GfsIcon('chevron-right', size: 12, color: palette.faint),
              ],
            ],
          ),
        ),
      ),
    );
  }
}
