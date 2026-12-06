import 'package:flutter/widgets.dart';

/// 与 AGENTS/PRD 约定的三档：手机底栏、平板双栏、桌面三栏。
enum GfsLayoutClass { compact, medium, expanded }

const double kCompactMaxWidth = 600;
const double kExpandedMinWidth = 980;

GfsLayoutClass gfsLayoutClass(double width) {
  if (width >= kExpandedMinWidth) return GfsLayoutClass.expanded;
  if (width >= kCompactMaxWidth) return GfsLayoutClass.medium;
  return GfsLayoutClass.compact;
}

extension GfsLayoutClassX on GfsLayoutClass {
  bool get isCompact => this == GfsLayoutClass.compact;
  bool get isExpanded => this == GfsLayoutClass.expanded;
}
