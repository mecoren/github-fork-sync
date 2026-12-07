import type { TurboModule } from 'react-native';
import { TurboModuleRegistry } from 'react-native';

/**
 * Rust gfs-state 的同步 JSI 入口。
 *
 * 所有方法都是同步的：命令返回值与首屏快照都在 JS 线程直接拿到，
 * 与 Flutter 端 flutter_rust_bridge 的同步调用语义一致。
 * 业务逻辑不在 JS 侧实现，这里只传 JSON。
 */
export interface Spec extends TurboModule {
  /** 创建 Rust AppState，返回 { meta, rows, version, pages, effects }。 */
  create(optionsJson: string): string;
  /** 通用命令：{ ok, data } 或 { ok: false, error }。 */
  call(method: string, argsJson: string): string;
  meta(): string;
  rows(): string;
  pump(): boolean;
  effects(): string;
  /** 没有滚动目标时返回 -1。 */
  scrollTarget(): number;
  destroy(): void;
  /** Android Intent / iOS 启动参数中的 --fixture/--theme/--page。 */
  launchOptions(): string;
  appVersion(): string;
  navPages(): string;
  /** 同步 Android 系统栏配色；iOS 为 no-op。 */
  setSystemBars(dark: boolean): void;
}

export default TurboModuleRegistry.getEnforcing<Spec>('NativeGfsCore');
