import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
// window_manager 0.7.2 的兼容 API（0.5.x 语义）：单窗口、无边框、拖动/缩放。
// 新版 nativeapi API 见 package:window_manager/window_manager.dart，这里只需要
// 这些稳定能力。
// ignore: deprecated_member_use
import 'package:window_manager/legacy.dart';

import '../state/app_controller.dart';

/// 桌面窗口生命周期：无边框、最小尺寸、bounds 恢复/防抖保存、DWM 外观。
class GfsWindow with WindowListener {
  GfsWindow._();

  static final GfsWindow instance = GfsWindow._();

  static const _channel = MethodChannel('gfs/window_effects');
  static const _minimumSize = Size(980, 640);
  static const _defaultSize = Size(1180, 760);

  AppController? _controller;
  Timer? _saveTimer;
  bool _closing = false;
  bool _initialized = false;

  /// 供标题栏在最大化/还原之间切换图标。
  final ValueNotifier<bool> isMaximized = ValueNotifier(false);

  bool get isDesktop =>
      Platform.isWindows || Platform.isLinux || Platform.isMacOS;

  Future<void> init({
    required AppController controller,
    required bool opaque,
    required bool dark,
  }) async {
    if (!isDesktop || _initialized) return;
    _initialized = true;
    _controller = controller;
    _opaque = opaque;

    await windowManager.ensureInitialized();
    final saved = controller.windowBounds();
    final size = saved == null ? _defaultSize : Size(saved.width, saved.height);

    await windowManager.waitUntilReadyToShow(
      WindowOptions(
        size: size,
        minimumSize: _minimumSize,
        center: saved == null,
        title: 'GitHub Fork 同步',
        titleBarStyle: TitleBarStyle.hidden,
        backgroundColor: Colors.transparent,
        skipTaskbar: false,
      ),
      () async {
        await windowManager.setAsFrameless();
        if (saved != null) {
          // 设置文件存的是逻辑像素（与 GPUI 一致），window_manager 的
          // setBounds 也接收逻辑像素；getBounds 在 Windows 上返回物理像素，
          // 保存时统一除以 devicePixelRatio。
          await windowManager.setBounds(
            Rect.fromLTWH(saved.x, saved.y, saved.width, saved.height),
          );
          if (saved.maximized) await windowManager.maximize();
        }
        isMaximized.value = await windowManager.isMaximized();
        await setTheme(dark: dark);
        await setOpaque(_opaque);
        await windowManager.setPreventClose(true);
        windowManager.addListener(this);
        // runner 在首帧回调里显示窗口（windows/runner/flutter_window.cpp），
        // 这里不提前 show，避免出现白屏。
      },
    );
  }

  bool _opaque = true;

  Future<void> setOpaque(bool opaque) async {
    _opaque = opaque;
    if (!Platform.isWindows) return;
    try {
      await _channel.invokeMethod<void>(
        'setBackdrop',
        opaque ? 'none' : 'mica',
      );
    } on PlatformException {
      // DWM 不可用时保持默认窗口背景。
    } on MissingPluginException {
      // 非 Windows runner（测试/其他端）没有该通道。
    }
  }

  Future<void> setTheme({required bool dark}) async {
    if (!Platform.isWindows) return;
    try {
      await _channel.invokeMethod<void>('setDark', dark);
      await _channel.invokeMethod<void>('setRoundedCorners', true);
    } on PlatformException {
      // 旧系统不支持 DWM 属性时忽略。
    } on MissingPluginException {
      // 同上。
    }
  }

  Future<void> toggleMaximize() async {
    if (await windowManager.isMaximized()) {
      await windowManager.unmaximize();
    } else {
      await windowManager.maximize();
    }
  }

  Future<void> minimize() => windowManager.minimize();

  /// 截图模式允许任意尺寸；否则窗口会被桌面最小尺寸限制。
  Future<void> prepareScreenshot() async {
    await windowManager.setMinimumSize(const Size(1, 1));
  }

  Future<void> resizeTo(Size size) => windowManager.setSize(size);

  Future<void> close() async {
    await _saveNow();
    await windowManager.destroy();
  }

  void startDragging() => unawaited(windowManager.startDragging());

  void startResizing(ResizeEdge edge) =>
      unawaited(windowManager.startResizing(edge));

  void _scheduleSave() {
    _saveTimer?.cancel();
    _saveTimer = Timer(const Duration(milliseconds: 400), _saveNow);
  }

  Future<void> _saveNow() async {
    final controller = _controller;
    if (controller == null || _closing) return;
    _saveTimer?.cancel();
    _saveTimer = null;
    final maximized = await windowManager.isMaximized();
    final bounds = await windowManager.getBounds();
    final dpr = windowManager.getDevicePixelRatio();
    final scale = dpr <= 0 ? 1.0 : dpr;
    controller.saveWindowBounds(
      x: bounds.left / scale,
      y: bounds.top / scale,
      width: bounds.width / scale,
      height: bounds.height / scale,
      maximized: maximized,
    );
  }

  @override
  void onWindowMove() => _scheduleSave();

  @override
  void onWindowResize() => _scheduleSave();

  @override
  void onWindowMaximize() {
    isMaximized.value = true;
    _scheduleSave();
  }

  @override
  void onWindowUnmaximize() {
    isMaximized.value = false;
    _scheduleSave();
  }

  @override
  void onWindowClose() {
    if (_closing) return;
    _closing = true;
    unawaited(_saveNow().whenComplete(() => windowManager.destroy()));
  }

  void dispose() {
    _saveTimer?.cancel();
    windowManager.removeListener(this);
  }
}
