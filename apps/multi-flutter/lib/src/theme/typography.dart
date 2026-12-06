import 'package:flutter/painting.dart';

import 'fonts.dart';

/// 字号与字重工厂：`font(size) = size * font_scale`，行高 1.4，
/// 与 GPUI `theme::font()` / `theme::line_height()` 同源。
class GfsType {
  GfsType({
    required this.scale,
    required this.fonts,
    required this.tabularFigures,
  });

  final double scale;
  final GfsFonts fonts;
  final bool tabularFigures;

  /// 10.5 / 11 / 11.5 / 12 / 12.5 / 13 / 13.5 / 14 / 15 / 20 / 22 是 GPUI 端实际用到的字号。
  double size(double base) => base * scale;

  TextStyle style(
    double size, {
    Color? color,
    double weight = 400,
    double height = gfsLineHeightHeight,
    bool mono = false,
    bool display = false,
  }) {
    return TextStyle(
      fontFamily: mono ? fonts.mono : (display ? fonts.display : fonts.sans),
      fontFamilyFallback: fonts.fallback,
      fontSize: this.size(size),
      height: height,
      color: color,
      fontWeight: _fontWeight(weight),
      // Segoe UI Variable / Inter 都是可变字体：显式下发 wght 轴，
      // 避免 Skia 按最近的静态实例取整（330 → 350/400）。
      fontVariations: [FontVariation('wght', weight)],
      fontFeatures: tabularFigures
          ? const [FontFeature.tabularFigures()]
          : const [],
    );
  }

  /// 展示字体（指标数字）：GPUI 用 Display 字族与 330 字重。
  /// 可变字体通过 `opsz=36` 选择 Display 光学尺寸。
  TextStyle display(double size, {Color? color, double height = 1.05}) {
    final base = style(
      size,
      color: color,
      weight: 330,
      height: height,
      display: true,
    );
    if (fonts.display != 'GfsSegoeVariable') {
      return base;
    }
    return base.copyWith(
      fontVariations: const [
        FontVariation('wght', 330),
        FontVariation('opsz', 36),
      ],
    );
  }

  TextStyle mono(double size, {Color? color, double weight = 400}) =>
      style(size, color: color, weight: weight, mono: true);

  static FontWeight _fontWeight(double weight) {
    if (weight <= 350) return FontWeight.w300;
    if (weight <= 450) return FontWeight.w400;
    if (weight <= 550) return FontWeight.w500;
    if (weight <= 650) return FontWeight.w600;
    return FontWeight.w700;
  }
}

const double gfsLineHeightHeight = 1.4;

/// GPUI 的 `LABEL_WEIGHT = NORMAL`：标题与正文一律常规字重，层次交给字号与颜色。
const double gfsLabelWeight = 400;
