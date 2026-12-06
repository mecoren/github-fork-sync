import 'package:flutter/material.dart';

import '../../bridge/api.dart';
import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 设置页：外观、字号缩放、并发数与关于，选项与 GPUI 端完全一致。
class GfsSettingsPage extends StatelessWidget {
  const GfsSettingsPage({super.key, required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: controller.metaN,
      builder: (context, meta, _) {
        final p = context.palette;
        return ListView(
          padding: const EdgeInsets.all(GfsLayout.pagePadding),
          children: [
            _SettingCard(
              title: '外观',
              description: '跟随系统时会随设备亮暗模式自动切换。',
              child: GfsSegmented(
                segments: const [
                  GfsSegment(key: 'system', label: '跟随系统'),
                  GfsSegment(key: 'light', label: '亮色'),
                  GfsSegment(key: 'dark', label: '暗色'),
                ],
                selected: meta.theme,
                onSelected: controller.setTheme,
              ),
            ),
            const SizedBox(height: 10),
            _SettingCard(
              title: '字号缩放',
              description: '按比例缩放全部文本，与桌面端使用同一套字号阶梯。',
              child: GfsSegmented(
                segments: const [
                  GfsSegment(key: '1.0', label: '100%'),
                  GfsSegment(key: '1.1', label: '110%'),
                  GfsSegment(key: '1.25', label: '125%'),
                ],
                selected: _scaleKey(meta.fontScale),
                onSelected: (key) => controller.setFontScale(double.parse(key)),
              ),
            ),
            const SizedBox(height: 10),
            _SettingCard(
              title: '并发数',
              description: '检查与同步时同时进行的网络请求数量。',
              child: GfsSegmented(
                segments: const [
                  GfsSegment(key: '2', label: '2'),
                  GfsSegment(key: '4', label: '4'),
                  GfsSegment(key: '8', label: '8'),
                ],
                selected: _concurrencyKey(meta.concurrency),
                onSelected: (key) => controller.setConcurrency(int.parse(key)),
              ),
            ),
            const SizedBox(height: 10),
            GfsCard(
              padding: const EdgeInsets.all(14),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      GfsIcon('book', size: 18, color: p.accent),
                      const SizedBox(width: 8),
                      Text('关于', style: context.type.style(14)),
                    ],
                  ),
                  const SizedBox(height: 8),
                  Text(
                    'GitHub Fork Sync ${appVersion()}',
                    style: context.type.style(12.5),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    'Flutter 移动端 · 与 GPUI 桌面端共享 Rust 核心',
                    style: context.type.style(11.5, color: p.muted),
                  ),
                  if (meta.fixture) ...[
                    const SizedBox(height: 2),
                    Text(
                      '演示模式：500 条模拟仓库，检查与同步为本地模拟',
                      style: context.type.style(11.5, color: p.warning),
                    ),
                  ],
                  const SizedBox(height: 10),
                  GfsButton(
                    label: 'GitHub API 文档',
                    icon: 'square-arrow-out-up-right',
                    onPressed: () =>
                        controller.openExternal('https://docs.github.com/rest'),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
          ],
        );
      },
    );
  }

  String _scaleKey(double scale) {
    if ((scale - 1.1).abs() < 0.01) return '1.1';
    if ((scale - 1.25).abs() < 0.01) return '1.25';
    return '1.0';
  }

  String _concurrencyKey(int value) {
    if (value >= 8) return '8';
    if (value >= 4) return '4';
    return '2';
  }
}

class _SettingCard extends StatelessWidget {
  const _SettingCard({
    required this.title,
    required this.description,
    required this.child,
  });

  final String title;
  final String description;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    return GfsCard(
      padding: const EdgeInsets.all(14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title, style: context.type.style(14)),
          const SizedBox(height: 2),
          Text(
            description,
            style: context.type.style(11.5, color: context.palette.muted),
          ),
          const SizedBox(height: 8),
          child,
        ],
      ),
    );
  }
}
