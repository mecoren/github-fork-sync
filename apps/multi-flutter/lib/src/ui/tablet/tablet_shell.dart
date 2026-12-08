import 'package:flutter/widgets.dart';

import '../../state/app_controller.dart';
import '../shell/app_shell.dart';

/// 平板（600–979）：复用手机壳但把底栏换成 76px 导航栏；仓库页在 ≥600 时
/// 以右侧详情面板呈现（见 `repos/repos_page.dart`），不再使用底部抽屉。
/// 保持功能与手机/桌面一致。
class TabletShell extends StatelessWidget {
  const TabletShell({super.key, required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) =>
      GfsShell(controller: controller, rail: true);
}
