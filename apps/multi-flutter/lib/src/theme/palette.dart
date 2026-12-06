import 'package:flutter/painting.dart';

import 'tokens.dart';

/// GPUI `Palette` 的 Dart 等价物：令牌 + 派生色 + 状态色映射。
class GfsPalette {
  GfsPalette(this.tokens);

  final GfsTokens tokens;

  bool get dark => tokens.ink.computeLuminance() > 0.5;

  Color get ink => tokens.ink;
  Color get muted => tokens.ink2;
  Color get faint => tokens.ink3;
  Color get background => tokens.windowBg;
  Color get layer => tokens.layer;
  Color get layerStrong => tokens.layerStrong;
  Color get stroke => tokens.stroke;
  Color get strokeStrong => tokens.strokeStrong;
  Color get hover => tokens.hover;
  Color get hoverStrong => tokens.hoverStrong;
  Color get press => tokens.press;
  Color get control => tokens.control;
  Color get controlHover => tokens.controlHover;
  Color get controlChecked => tokens.controlChecked;
  Color get accent => tokens.accent;
  Color get onAccent => tokens.onAccent;
  Color get success => tokens.success;
  Color get warning => tokens.warning;
  Color get danger => tokens.danger;
  Color get onDanger => tokens.onDanger;
  Color get tip => tokens.tip;
  Color get flyout => tokens.flyout;
  Color get scrim => tokens.scrim;
  Color get scrollThumb => tokens.scrollThumb;
  Color get scrollThumbHover => tokens.scrollThumbHover;

  /// `remainder(stroke, stroke-strong)`：同色不同透明度时叠出独立颜色，
  /// 用于默认按钮更强的底边。
  Color get controlEdge {
    final uncovered = 1 - tokens.stroke.a;
    if (uncovered <= 0.000001) return tokens.strokeStrong;
    final alpha = 1 - (1 - tokens.strokeStrong.a) / uncovered;
    return tokens.strokeStrong.withValues(alpha: alpha.clamp(0.0, 1.0));
  }

  /// 不透明卡片面：window-bg 叠 layer，对应 GPUI 的 `surface`。
  Color get surface => Color.alphaBlend(tokens.layer, tokens.windowBg);

  /// 选中行底色：accent 15%。
  Color get selectionTint => tokens.accent.withValues(alpha: 0.15);

  /// 错误详情框底色：danger 8%。
  Color get dangerTint => tokens.danger.withValues(alpha: 0.08);

  Color status(String kind) {
    switch (kind) {
      case 'behind':
        return warning;
      case 'ahead':
        return accent;
      case 'latest':
      case 'synced':
        return success;
      case 'problem':
        return danger;
      case 'checking':
        return accent;
      default:
        return faint;
    }
  }

  /// 分段控件的胶囊阴影：亮暗两套主题的 control-checked 都不透明，
  /// 都绘制同一层 0 1px 2px 8% 黑。
  List<BoxShadow> get segmentShadow => const [
    BoxShadow(
      color: Color.fromRGBO(0, 0, 0, 0.08),
      offset: Offset(0, 1),
      blurRadius: 2,
    ),
  ];

  /// Toast 的 `shadow_lg`。
  List<BoxShadow> get shadowLg => [
    BoxShadow(
      color: Color.fromRGBO(0, 0, 0, dark ? 0.45 : 0.16),
      offset: const Offset(0, 12),
      blurRadius: 32,
      spreadRadius: -4,
    ),
  ];
}

/// Argus 的 `filter: brightness(1.08)`：HSL 亮度提高 8%。
Color brighter(Color color) {
  final hsl = HSLColor.fromColor(color);
  return hsl.withLightness((hsl.lightness * 1.08).clamp(0.0, 1.0)).toColor();
}

/// 与 GPUI 的 `theme::fontScale` 一致的缩放范围。
double clampFontScale(double value) => value.clamp(0.8, 1.5);

const gfsBaseFontSize = GfsLayout.baseFont;
const gfsLineHeight = 1.4;
