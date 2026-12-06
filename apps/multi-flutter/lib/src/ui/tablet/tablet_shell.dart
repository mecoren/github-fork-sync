import 'package:flutter/widgets.dart';

import '../../state/app_controller.dart';
import '../shell/app_shell.dart';

/// 平板（600–979）：第一阶段复用手机壳的导航与内容，后续把底栏替换为
/// 导航栏并让详情以侧滑抽屉呈现。保持功能与手机/桌面一致。
class TabletShell extends StatelessWidget {
  const TabletShell({super.key, required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) =>
      GfsShell(controller: controller, rail: true);
}
