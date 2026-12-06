import 'package:flutter/widgets.dart';

import '../layout/breakpoints.dart';
import '../state/app_controller.dart';
import 'desktop/desktop_shell.dart';
import 'shell/app_shell.dart';
import 'tablet/tablet_shell.dart';

/// 一套代码按窗口宽度分档：手机底栏 / 平板双栏 / 桌面三栏。
class AppAdaptiveShell extends StatelessWidget {
  const AppAdaptiveShell({super.key, required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        return switch (gfsLayoutClass(constraints.maxWidth)) {
          GfsLayoutClass.compact => GfsShell(controller: controller),
          GfsLayoutClass.medium => TabletShell(controller: controller),
          GfsLayoutClass.expanded => DesktopShell(controller: controller),
        };
      },
    );
  }
}
