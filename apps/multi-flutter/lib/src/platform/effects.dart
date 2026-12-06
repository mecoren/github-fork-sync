import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';

import '../bridge/dto.dart';

/// 执行 Rust 状态机抛出的副作用（与 GPUI 的 `cx.open_url` / `cx.write_to_clipboard` 对应）。
class PlatformEffects {
  const PlatformEffects();

  Future<void> run(
    List<EffectDto> effects, {
    required void Function() focusSearch,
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
          // 移动端列表没有列宽概念，宽度动作映射为「字段占满整行」。
          break;
      }
    }
  }

  Future<void> openUrl(String url) async {
    final uri = Uri.tryParse(url);
    if (uri == null) return;
    await launchUrl(uri, mode: LaunchMode.externalApplication);
  }
}
