import 'dart:ui';

/// 与 `apps/desktop-gpui/resources/theme.json` 逐值一致的设计令牌。
///
/// 这些值由 `test/tokens_parity_test.dart` 自动核对：修改任何一边都必须同步另一边。
class GfsTokens {
  const GfsTokens({
    required this.accent,
    required this.onAccent,
    required this.ink,
    required this.windowBg,
    required this.ink2,
    required this.ink3,
    required this.layer,
    required this.layerStrong,
    required this.hover,
    required this.hoverStrong,
    required this.press,
    required this.stroke,
    required this.strokeStrong,
    required this.control,
    required this.controlHover,
    required this.controlChecked,
    required this.flyout,
    required this.scrim,
    required this.success,
    required this.warning,
    required this.danger,
    required this.onDanger,
    required this.scrollThumb,
    required this.scrollThumbHover,
    required this.tip,
  });

  final Color accent;
  final Color onAccent;
  final Color ink;
  final Color windowBg;
  final Color ink2;
  final Color ink3;
  final Color layer;
  final Color layerStrong;
  final Color hover;
  final Color hoverStrong;
  final Color press;
  final Color stroke;
  final Color strokeStrong;
  final Color control;
  final Color controlHover;
  final Color controlChecked;
  final Color flyout;
  final Color scrim;
  final Color success;
  final Color warning;
  final Color danger;
  final Color onDanger;
  final Color scrollThumb;
  final Color scrollThumbHover;
  final Color tip;

  static const light = GfsTokens(
    accent: Color(0xFF2B62EF),
    onAccent: Color(0xFFFCFCFC),
    ink: Color(0xFF0F1216),
    windowBg: Color(0xFFFAFCFF),
    ink2: Color(0xFF66696F),
    ink3: Color(0xFF92959C),
    layer: Color.fromRGBO(255, 255, 255, 0.5),
    layerStrong: Color.fromRGBO(255, 255, 255, 0.78),
    hover: Color(0xFFEEF2F9),
    hoverStrong: Color(0xFFEBEFF5),
    press: Color(0xFFE4E8EF),
    stroke: Color(0xFFE3E4E8),
    strokeStrong: Color(0xFFD5D7DB),
    control: Color.fromRGBO(255, 255, 255, 0.72),
    controlHover: Color.fromRGBO(250, 250, 250, 0.55),
    controlChecked: Color(0xFFFFFFFF),
    flyout: Color.fromRGBO(255, 255, 255, 0.96),
    scrim: Color.fromRGBO(0, 0, 0, 0.28),
    success: Color(0xFF009966),
    warning: Color(0xFFE17100),
    danger: Color(0xFFE7000B),
    onDanger: Color(0xFFFFFFFF),
    scrollThumb: Color.fromRGBO(0, 0, 0, 0.12),
    scrollThumbHover: Color.fromRGBO(0, 0, 0, 0.20),
    tip: Color.fromRGBO(255, 255, 255, 0.96),
  );

  static const dark = GfsTokens(
    accent: Color(0xFF497EF7),
    onAccent: Color(0xFFFCFCFC),
    ink: Color(0xFFEEF2F9),
    windowBg: Color(0xFF0B0D12),
    ink2: Color(0xFF9298A5),
    ink3: Color(0xFF6D727B),
    layer: Color.fromRGBO(255, 255, 255, 0.05),
    layerStrong: Color.fromRGBO(255, 255, 255, 0.08),
    hover: Color(0xFF212630),
    hoverStrong: Color(0xFF1A1F29),
    press: Color(0xFF1D1F24),
    stroke: Color.fromRGBO(255, 255, 255, 0.10),
    strokeStrong: Color.fromRGBO(255, 255, 255, 0.15),
    control: Color.fromRGBO(255, 255, 255, 0.06),
    controlHover: Color.fromRGBO(255, 255, 255, 0.085),
    controlChecked: Color(0xFF33353B),
    flyout: Color.fromRGBO(22, 24, 29, 0.96),
    scrim: Color.fromRGBO(0, 0, 0, 0.45),
    success: Color(0xFF00BC7D),
    warning: Color(0xFFFE9A00),
    danger: Color(0xFFFF6467),
    onDanger: Color(0xFFFCFCFC),
    scrollThumb: Color.fromRGBO(255, 255, 255, 0.12),
    scrollThumbHover: Color.fromRGBO(255, 255, 255, 0.20),
    tip: Color.fromRGBO(22, 24, 29, 0.96),
  );

  /// 亮暗双方的令牌名 → 颜色，供一致性测试使用。
  Map<String, Color> get named => {
    'accent': accent,
    'on-accent': onAccent,
    'ink': ink,
    'window-bg': windowBg,
    'ink-2': ink2,
    'ink-3': ink3,
    'layer': layer,
    'layer-strong': layerStrong,
    'hover': hover,
    'hover-strong': hoverStrong,
    'press': press,
    'stroke': stroke,
    'stroke-strong': strokeStrong,
    'control': control,
    'control-hover': controlHover,
    'control-checked': controlChecked,
    'flyout': flyout,
    'scrim': scrim,
    'success': success,
    'warning': warning,
    'danger': danger,
    'on-danger': onDanger,
    'scroll-thumb': scrollThumb,
    'scroll-thumb-hover': scrollThumbHover,
    'tip': tip,
  };
}

/// 与 `apps/desktop-gpui/src/theme.rs` 的实际常量一致（theme.json 的 layout 段未被读取）。
class GfsLayout {
  static const titlebarHeight = 48.0;
  static const navWidth = 184.0;
  static const navRail = 48.0;
  static const detailsWidth = 348.0;
  static const statusHeight = 30.0;
  static const pagePadding = 12.0;
  static const cardRadius = 8.0;
  static const rowHeight = 30.0;
  static const headerHeight = 52.0;
  static const metricsHeight = 78.0;
  static const baseFont = 13.0;
  static const selectWidth = 36.0;
  static const cellPadding = 10.0;
  static const defaultNameWidth = 280.0;
  static const nameMinWidth = 180.0;
  static const nameMaxWidth = 900.0;
  static const detailsMinWidth = 300.0;
  static const detailsMaxWidth = 560.0;
  static const buttonHeight = 32.0;
  static const buttonRadius = 4.0;
  static const inputHeight = 32.0;
  static const segmentTrackPadding = 2.0;
  static const segmentGap = 2.0;
  static const segmentRadius = 6.0;
  static const segmentItemHeight = 26.0;
  static const segmentItemRadius = 4.0;
  static const segmentItemPadding = 10.0;
  static const checkboxSize = 16.0;
  static const checkboxRadius = 4.0;
  static const menuWidth = 250.0;
  static const menuRowHeight = 30.0;
  static const menuPadding = 4.0;
  static const menuRadius = 8.0;
  static const dialogWidth = 440.0;
  static const dialogPadding = 20.0;
  static const toastWidth = 360.0;
  static const toastPadding = 12.0;
  static const navItemHeight = 36.0;
  static const navItemGap = 4.0;
  static const navIndicatorWidth = 3.0;
  static const navIndicatorHeight = 16.0;
  static const navIndicatorRadius = 2.0;
}
