import 'dart:convert';
import 'dart:io';
import 'dart:ui';

import 'package:flutter_test/flutter_test.dart';
import 'package:github_fork_sync/src/theme/desktop_metrics.dart';
import 'package:github_fork_sync/src/theme/motion.dart';
import 'package:github_fork_sync/src/theme/palette.dart';
import 'package:github_fork_sync/src/theme/tokens.dart';
import 'package:github_fork_sync/src/theme/typography.dart';

/// 样式 1:1 的自动化守卫：直接读取 GPUI 端的 theme.json 与 theme.rs，
/// 逐值核对 Dart 令牌。任何一边改动而未同步另一边，测试都会失败。
void main() {
  final designFile = File('../../apps/desktop-gpui/resources/theme.json');
  final layoutRs = File('../../crates/gfs-state/src/layout.rs');

  test('主题色令牌与 GPUI theme.json 完全一致', () {
    final json =
        jsonDecode(designFile.readAsStringSync()) as Map<String, dynamic>;
    _expectTokenSet(
      json['light'] as Map<String, dynamic>,
      GfsTokens.light,
      'light',
    );
    _expectTokenSet(
      json['dark'] as Map<String, dynamic>,
      GfsTokens.dark,
      'dark',
    );
  });

  test('布局常量与 gfs-state/layout.rs 一致', () {
    final source = layoutRs.readAsStringSync();
    expect(_const(source, 'TITLEBAR_HEIGHT'), GfsLayout.titlebarHeight);
    expect(_const(source, 'NAV_WIDTH'), GfsLayout.navWidth);
    expect(_const(source, 'NAV_RAIL'), GfsLayout.navRail);
    expect(_const(source, 'DETAILS_WIDTH'), GfsLayout.detailsWidth);
    expect(_const(source, 'STATUS_HEIGHT'), GfsLayout.statusHeight);
    expect(_const(source, 'PAGE_PADDING'), GfsLayout.pagePadding);
    expect(_const(source, 'CARD_RADIUS'), GfsLayout.cardRadius);
    expect(_const(source, 'ROW_HEIGHT'), GfsLayout.rowHeight);
    expect(_const(source, 'HEADER_HEIGHT'), GfsLayout.headerHeight);
    expect(_const(source, 'METRICS_HEIGHT'), GfsLayout.metricsHeight);
    expect(_const(source, 'BASE_FONT'), GfsLayout.baseFont);
  });

  test('分段阈值与 gfs-state/layout.rs 一致', () {
    final source = layoutRs.readAsStringSync();
    expect(
      _const(source, 'SEGMENT_FULL_WIDTH'),
      GfsDesktop.segmentFullThreshold,
    );
    expect(
      _const(source, 'SEGMENT_WITHOUT_COUNTS_WIDTH'),
      GfsDesktop.segmentNoCountsThreshold,
    );
  });

  test('表格列宽常量与 gfs-state/layout.rs 一致', () {
    final source = layoutRs.readAsStringSync();
    expect(_const(source, 'SELECT_WIDTH'), GfsLayout.selectWidth);
    expect(_const(source, 'CELL_PADDING'), GfsLayout.cellPadding);
    expect(_const(source, 'DEFAULT_NAME_WIDTH'), GfsLayout.defaultNameWidth);
    expect(_const(source, 'NAME_MIN_WIDTH'), GfsLayout.nameMinWidth);
    expect(_const(source, 'NAME_MAX_WIDTH'), GfsLayout.nameMaxWidth);
    expect(_const(source, 'DETAILS_WIDTH'), GfsLayout.detailsWidth);
  });

  test('派生色与 GPUI Palette 规则一致', () {
    final light = GfsPalette(GfsTokens.light);
    // 默认皮肤次按钮 / 输入框底边使用 hairline-strong。
    expect(light.controlEdge, GfsTokens.light.hairlineStrong);
    final dark = GfsPalette(GfsTokens.dark);
    expect(dark.controlEdge, GfsTokens.dark.hairlineStrong);
    // 默认皮肤非玻璃，不透明卡片面直接取 surface-1。
    expect(light.surface, GfsTokens.light.surface1);
    expect(light.surface.a, 1);
    expect(dark.surface, GfsTokens.dark.surface1);
  });

  test('动效时长与 GPUI 一致', () {
    expect(pageEnterDuration, const Duration(milliseconds: 160));
    expect(pageEnterOffset, 6);
    expect(navIndicatorDuration, const Duration(milliseconds: 220));
    expect(detailsDuration, const Duration(milliseconds: 200));
    expect(segmentDuration, const Duration(milliseconds: 250));
    expect(spinnerDuration, const Duration(milliseconds: 1200));
    expect(toastLifetime, const Duration(seconds: 5));
    expect(eventPumpInterval, const Duration(milliseconds: 16));
    expect(iconMotionDurationMs('spinLarge'), 620);
    expect(iconMotionDurationMs('spinSmall'), 420);
    expect(iconMotionDurationMs('swing'), 460);
    expect(iconMotionDurationMs('pop'), 320);
    expect(iconMotionDurationMs('blink'), 240);
  });

  test('字体缩放与字号阶梯', () {
    expect(clampFontScale(0.5), 0.8);
    expect(clampFontScale(2.0), 1.5);
    expect(gfsBaseFontSize, 13);
    expect(gfsLineHeightHeight, 1.4);
  });
}

void _expectTokenSet(
  Map<String, dynamic> source,
  GfsTokens tokens,
  String mode,
) {
  final named = tokens.named;
  for (final entry in source.entries) {
    final key = entry.key;
    expect(
      named.containsKey(key),
      isTrue,
      reason: '$mode / $key 未在 Dart 令牌中声明',
    );
    final expected = _parseCssColor(entry.value as String);
    final actual = named[key]!;
    expect(
      _rgba(actual),
      _rgba(expected),
      reason:
          '$mode / $key：Dart ${_rgba(actual)} != theme.json ${_rgba(expected)}',
    );
  }
}

List<int> _rgba(Color color) => [
  (color.r * 255).round(),
  (color.g * 255).round(),
  (color.b * 255).round(),
  (color.a * 255).round(),
];

Color _parseCssColor(String value) {
  final text = value.trim();
  if (text.startsWith('#')) {
    final hex = text.substring(1);
    // theme.json 使用 #RRGGBBAA（末字节为透明度）。
    if (hex.length == 8) {
      return Color.fromRGBO(
        int.parse(hex.substring(0, 2), radix: 16),
        int.parse(hex.substring(2, 4), radix: 16),
        int.parse(hex.substring(4, 6), radix: 16),
        int.parse(hex.substring(6, 8), radix: 16) / 255,
      );
    }
    return Color(0xFF000000 | int.parse(hex, radix: 16));
  }
  final inner = text
      .replaceFirst(RegExp(r'^rgba?\('), '')
      .replaceFirst(RegExp(r'\)$'), '');
  final parts = inner.split('/');
  final channels = parts[0]
      .split(RegExp(r'[\s,]+'))
      .where((part) => part.isNotEmpty)
      .map((part) => double.parse(part) / 255)
      .toList();
  final alpha = parts.length > 1 ? double.parse(parts[1].trim()) : 1.0;
  return Color.fromRGBO(
    (channels[0] * 255).round(),
    (channels[1] * 255).round(),
    (channels[2] * 255).round(),
    alpha,
  );
}

/// 读取 `pub const NAME: f32 = 12.;` 的数值。
double _const(String source, String name) {
  final match = RegExp('pub const $name: f32 = ([0-9.]+);').firstMatch(source);
  expect(match, isNotNull, reason: '未找到 $name');
  return double.parse(match!.group(1)!);
}
