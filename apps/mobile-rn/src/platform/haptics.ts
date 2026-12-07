import ReactNativeHapticFeedback, {
  HapticFeedbackTypes,
} from 'react-native-haptic-feedback';

export type HapticKind = keyof typeof HapticFeedbackTypes;

/** 移动端触摸反馈；失败时静默（模拟器/无振动硬件）。 */
export function haptic(type: HapticKind = 'impactLight'): void {
  try {
    ReactNativeHapticFeedback.trigger(type, {
      enableVibrateFallback: false,
      ignoreAndroidSystemSettings: false,
    });
  } catch {
    // 触觉反馈不可用时不影响功能。
  }
}
