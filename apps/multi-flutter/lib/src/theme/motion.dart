import 'dart:math' as math;

import 'package:flutter/animation.dart';

/// 与 `apps/desktop-gpui/src/theme.rs` 完全一致的缓动曲线。
const easeOut = Cubic(0.1, 0.9, 0.2, 1);
const easeEnter = Cubic(0.33, 1, 0.68, 1);
const easeMove = Cubic(0.33, 0, 0.1, 1);
const easeEnterBack = Cubic(0.34, 1.56, 0.64, 1);

/// 页面入场：160ms，opacity 0.4→1，上移 6px。
const pageEnterDuration = Duration(milliseconds: 160);
const pageEnterOffset = 6.0;

/// 底部导航指示条滑动 220ms。
const navIndicatorDuration = Duration(milliseconds: 220);

/// 详情抽屉开合 200ms。
const detailsDuration = Duration(milliseconds: 200);

/// 分段胶囊滑动 250ms。
const segmentDuration = Duration(milliseconds: 250);

/// 加载指示器 1200ms 线性循环。
const spinnerDuration = Duration(milliseconds: 1200);

/// Toast 生命周期 5s。
const toastLifetime = Duration(seconds: 5);

/// GPUI 的事件泵节流 16ms（≈60fps）。
const eventPumpInterval = Duration(milliseconds: 16);

/// 图标动效时长，与 `gfs-state/src/icon_name.rs` 的 `MotionKind::duration_ms` 一致。
int iconMotionDurationMs(String motion) {
  switch (motion) {
    case 'spinLarge':
      return 620;
    case 'spinSmall':
      return 420;
    case 'swing':
      return 460;
    case 'nudge':
      return 420;
    case 'pop':
      return 320;
    case 'blink':
      return 240;
    default:
      return 260;
  }
}

/// `there_and_back(t) = sin(pi * ease_enter(t))`：动效结束时回到静止姿态。
double thereAndBack(double t) {
  final eased = easeEnter.transform(t.clamp(0.0, 1.0));
  return math.sin(math.pi * eased);
}

/// GPUI 用 CSS cubic-bezier；Flutter 的 Cubic 已足够逼近。
double bezier(double x1, double y1, double x2, double y2, double t) =>
    Cubic(x1, y1, x2, y2).transform(t.clamp(0.0, 1.0));
