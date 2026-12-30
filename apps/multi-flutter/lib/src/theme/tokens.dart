import 'dart:ui';

/// 与 `apps/desktop-gpui/resources/theme.json` 逐值一致的设计令牌。
///
/// 这些值由 `test/tokens_parity_test.dart` 自动核对：修改任何一边都必须同步另一边。
class GfsTokens {
  const GfsTokens({
    required this.accent,
    required this.accentInk,
    required this.onAccent,
    required this.ink,
    required this.windowBg,
    required this.ink2,
    required this.ink3,
    required this.surface1,
    required this.surface2,
    required this.layer,
    required this.layerStrong,
    required this.hover,
    required this.hoverStrong,
    required this.press,
    required this.hairline,
    required this.hairlineStrong,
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
  final Color accentInk;
  final Color onAccent;
  final Color ink;
  final Color windowBg;
  final Color ink2;
  final Color ink3;
  final Color surface1;
  final Color surface2;
  final Color layer;
  final Color layerStrong;
  final Color hover;
  final Color hoverStrong;
  final Color press;
  final Color hairline;
  final Color hairlineStrong;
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
    accentInk: Color(0xFF2B62EF),
    onAccent: Color(0xFFFAFAFF),
    ink: Color(0xFF1B1B1F),
    windowBg: Color(0xFFF6F6F7),
    ink2: Color(0xFF5D5D67),
    ink3: Color(0xFF8B8B94),
    surface1: Color(0xFFFFFFFF),
    surface2: Color(0xFFEFEFF2),
    layer: Color(0xFFFFFFFF),
    layerStrong: Color(0xFFF1F1F4),
    hover: Color.fromRGBO(0, 0, 0, 0.04),
    hoverStrong: Color(0xFFEFEFF2),
    press: Color(0xFFE5E5EA),
    hairline: Color.fromRGBO(0, 0, 0, 0x12 / 255),
    hairlineStrong: Color.fromRGBO(0, 0, 0, 0x1f / 255),
    stroke: Color.fromRGBO(0, 0, 0, 0x12 / 255),
    strokeStrong: Color.fromRGBO(0, 0, 0, 0x1f / 255),
    control: Color.fromRGBO(0, 0, 0, 0.035),
    controlHover: Color.fromRGBO(0, 0, 0, 0.06),
    controlChecked: Color(0xFFFFFFFF),
    flyout: Color.fromRGBO(255, 255, 255, 0.98),
    scrim: Color.fromRGBO(15, 15, 20, 0.32),
    success: Color(0xFF2F9B6B),
    warning: Color(0xFFB5851B),
    danger: Color(0xFFD9603A),
    onDanger: Color(0xFFFFFFFF),
    scrollThumb: Color.fromRGBO(0, 0, 0, 0.12),
    scrollThumbHover: Color.fromRGBO(0, 0, 0, 0.20),
    tip: Color.fromRGBO(255, 255, 255, 0.98),
  );

  static const dark = GfsTokens(
    accent: Color(0xFF497EF7),
    accentInk: Color(0xFF497EF7),
    onAccent: Color(0xFFF5F5FA),
    ink: Color(0xFFEDEDEF),
    windowBg: Color(0xFF0E0E10),
    ink2: Color(0xFFA0A0A8),
    ink3: Color(0xFF75757D),
    surface1: Color(0xFF161618),
    surface2: Color(0xFF1D1D20),
    layer: Color(0xFF161618),
    layerStrong: Color(0xFF1D1D20),
    hover: Color.fromRGBO(255, 255, 255, 0.045),
    hoverStrong: Color(0xFF1D1D20),
    press: Color(0xFF252529),
    hairline: Color.fromRGBO(255, 255, 255, 0x12 / 255),
    hairlineStrong: Color.fromRGBO(255, 255, 255, 0x20 / 255),
    stroke: Color.fromRGBO(255, 255, 255, 0x12 / 255),
    strokeStrong: Color.fromRGBO(255, 255, 255, 0x20 / 255),
    control: Color.fromRGBO(255, 255, 255, 0.05),
    controlHover: Color.fromRGBO(255, 255, 255, 0.08),
    controlChecked: Color(0xFF242428),
    flyout: Color.fromRGBO(22, 22, 25, 0.98),
    scrim: Color.fromRGBO(0, 0, 0, 0.55),
    success: Color(0xFF4CB782),
    warning: Color(0xFFF0BF4C),
    danger: Color(0xFFF2784B),
    onDanger: Color(0xFFFFFFFF),
    scrollThumb: Color.fromRGBO(255, 255, 255, 0.10),
    scrollThumbHover: Color.fromRGBO(255, 255, 255, 0.18),
    tip: Color.fromRGBO(27, 27, 30, 0.98),
  );

  /// 亮暗双方的令牌名 → 颜色，供一致性测试使用。
  Map<String, Color> get named => {
    'accent': accent,
    'accent-ink': accentInk,
    'on-accent': onAccent,
    'ink': ink,
    'window-bg': windowBg,
    'ink-2': ink2,
    'ink-3': ink3,
    'surface-1': surface1,
    'surface-2': surface2,
    'layer': layer,
    'layer-strong': layerStrong,
    'hover': hover,
    'hover-strong': hoverStrong,
    'press': press,
    'hairline': hairline,
    'hairline-strong': hairlineStrong,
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
