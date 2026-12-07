import Clipboard from '@react-native-clipboard/clipboard';
import { Linking } from 'react-native';
import type { EffectDto } from '../bridge/dto';

export async function openUrl(url: string): Promise<void> {
  try {
    await Linking.openURL(url);
  } catch {
    // GPUI 的 cx.open_url 失败也不弹错误；保持同样行为。
  }
}

/** 执行 Rust 状态机抛出的副作用。 */
export async function runEffects(
  effects: EffectDto[],
  focusSearch: () => void,
): Promise<void> {
  for (const effect of effects) {
    switch (effect.kind) {
      case 'open_url':
        await openUrl(effect.text);
        break;
      case 'copy_text':
        Clipboard.setString(effect.text);
        break;
      case 'focus_search':
        focusSearch();
        break;
      case 'fit_column':
        // 移动端单列布局没有列宽概念，与 Flutter 端一样 no-op。
        break;
    }
  }
}
