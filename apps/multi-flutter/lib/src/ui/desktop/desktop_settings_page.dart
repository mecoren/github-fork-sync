import 'package:flutter/material.dart';

import '../../bridge/api.dart';
import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/desktop_metrics.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/palette.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';
import 'desktop_widgets.dart';

class DesktopSettingsPage extends StatelessWidget {
  const DesktopSettingsPage({super.key, required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: controller.metaN,
      builder: (context, meta, _) {
        return Padding(
          padding: const EdgeInsets.all(GfsLayout.pagePadding),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const DesktopPageHeader(title: '设置', subtitle: '外观、字号、并发与关于信息'),
              const SizedBox(height: 12),
              Expanded(
                child: SingleChildScrollView(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      _SettingCard(
                        title: '外观',
                        hint: '跟随系统或固定亮/暗主题',
                        control: DesktopSegmented(
                          segments: const [
                            DesktopSegment(
                              key: 'system',
                              label: '跟随系统',
                              icon: 'monitor',
                            ),
                            DesktopSegment(
                              key: 'light',
                              label: '亮',
                              icon: 'sun',
                            ),
                            DesktopSegment(
                              key: 'dark',
                              label: '暗',
                              icon: 'moon',
                            ),
                          ],
                          selected: meta.theme,
                          style: DesktopSegmentStyle.full,
                          onSelected: controller.setTheme,
                        ),
                      ),
                      const SizedBox(height: 12),
                      _SettingCard(
                        title: '字号缩放',
                        hint: '调整整个界面的字号与布局比例',
                        control: DesktopSegmented(
                          segments: const [
                            DesktopSegment(key: '1.0', label: '100%'),
                            DesktopSegment(key: '1.1', label: '110%'),
                            DesktopSegment(key: '1.25', label: '125%'),
                          ],
                          selected: _scaleKey(meta.fontScale),
                          style: DesktopSegmentStyle.full,
                          onSelected: (value) =>
                              controller.setFontScale(double.parse(value)),
                        ),
                      ),
                      const SizedBox(height: 12),
                      _SettingCard(
                        title: '并发数',
                        hint: '检查与同步时同时请求的仓库数量',
                        control: DesktopSegmented(
                          segments: const [
                            DesktopSegment(key: '2', label: '2'),
                            DesktopSegment(key: '4', label: '4'),
                            DesktopSegment(key: '8', label: '8'),
                          ],
                          selected: '${meta.concurrency}',
                          style: DesktopSegmentStyle.full,
                          onSelected: (value) =>
                              controller.setConcurrency(int.parse(value)),
                        ),
                      ),
                      const SizedBox(height: 12),
                      _AboutCard(controller: controller),
                    ],
                  ),
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  String _scaleKey(double scale) {
    if ((scale - 1.1).abs() < 0.01) return '1.1';
    if ((scale - 1.25).abs() < 0.01) return '1.25';
    return '1.0';
  }
}

class _SettingCard extends StatelessWidget {
  const _SettingCard({
    required this.title,
    required this.hint,
    required this.control,
  });

  final String title;
  final String hint;
  final Widget control;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      decoration: BoxDecoration(
        color: palette.layer,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: palette.stroke),
      ),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: context.type.style(13, color: palette.ink)),
                const SizedBox(height: 4),
                Text(hint, style: context.type.style(12, color: palette.muted)),
              ],
            ),
          ),
          const SizedBox(width: 16),
          control,
        ],
      ),
    );
  }
}

class _AboutCard extends StatelessWidget {
  const _AboutCard({required this.controller});

  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      decoration: BoxDecoration(
        color: palette.layer,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: palette.stroke),
      ),
      child: Row(
        children: [
          GfsIcon('info', size: 20, color: palette.accent),
          const SizedBox(width: 12),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'GitHub Fork 同步 ${appVersion()}',
                style: context.type.style(13, color: palette.ink),
              ),
              const SizedBox(height: 4),
              Text(
                'Rust + Flutter 3.50 · Windows 原生多端应用',
                style: context.type.style(12, color: palette.muted),
              ),
            ],
          ),
          const Spacer(),
          DesktopButton(
            label: 'GitHub API 文档',
            icon: 'square-arrow-out-up-right',
            onPressed: () => controller.openExternal(
              'https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository',
            ),
          ),
        ],
      ),
    );
  }
}
