import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';

import '../bridge/dto.dart';

/// 执行 Rust 状态机抛出的副作用（与 GPUI 的 `cx.open_url` / `cx.write_to_clipboard` 对应）。
class PlatformEffects {
  const PlatformEffects();

  Future<void> run(
    List<EffectDto> effects, {
    required void Function() focusSearch,
    required void Function(String key) fitColumn,
  }) async {
    for (final effect in effects) {
      switch (effect.kind) {
        case 'open_url':
          await openUrl(effect.text);
        case 'copy_text':
          await Clipboard.setData(ClipboardData(text: effect.text));
        case 'focus_search':
          focusSearch();
        case 'fit_column':
          // 桌面端据此重新测量并写回列宽；移动端没有列宽概念，回调为空实现。
          fitColumn(effect.text);
      }
    }
  }

  Future<void> openUrl(String url) async {
    final uri = Uri.tryParse(url);
    if (uri == null) return;
    await launchUrl(uri, mode: LaunchMode.externalApplication);
  }
}
