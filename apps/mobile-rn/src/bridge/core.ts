import NativeGfsCore from '../../specs/NativeGfsCore';
import type {
  EffectDto,
  Envelope,
  InitPayload,
  LaunchOptions,
  MetaSnapshot,
  RowsSnapshot,
} from './dto';

export class GfsBridgeError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'GfsBridgeError';
  }
}

export interface GfsCore {
  create(viewportWidth: number): InitPayload;
  call<T = unknown>(method: string, args?: Record<string, unknown>): T;
  meta(): MetaSnapshot;
  rows(): RowsSnapshot;
  pump(): boolean;
  effects(): EffectDto[];
  scrollTarget(): number;
  destroy(): void;
  launchOptions(): LaunchOptions;
  setSystemBars(dark: boolean): void;
}

function parseJson<T>(raw: string, label: string): T {
  try {
    return JSON.parse(raw) as T;
  } catch (error) {
    throw new GfsBridgeError(`${label} 返回了无法解析的 JSON：${String(error)}`);
  }
}

function envelope<T>(raw: string, label: string): T {
  const parsed = parseJson<Envelope<T>>(raw, label);
  if (!parsed.ok) {
    throw new GfsBridgeError(parsed.error ?? `${label} 失败`);
  }
  return parsed.data as T;
}

function parseLaunchOptions(raw: string): LaunchOptions {
  const parsed = parseJson<Partial<LaunchOptions>>(raw, 'launchOptions');
  return {
    fixture: Boolean(parsed.fixture),
    page: parsed.page ?? null,
    theme: parsed.theme ?? null,
    scenario: parsed.scenario ?? null,
  };
}

/**
 * 同步 JSI 封装。业务逻辑全部在 Rust；这里只负责 JSON 编解码与错误转换。
 */
export const nativeCore: GfsCore = {
  create(viewportWidth: number): InitPayload {
    const raw = NativeGfsCore.create(JSON.stringify({ viewportWidth }));
    const parsed = parseJson<InitPayload & { ok: boolean; error?: string }>(
      raw,
      'create',
    );
    if (!parsed.ok) {
      throw new GfsBridgeError(parsed.error ?? 'Rust 核心初始化失败');
    }
    return {
      meta: parsed.meta,
      rows: parsed.rows,
      version: parsed.version,
      pages: parsed.pages,
      effects: parsed.effects ?? [],
    };
  },

  call<T = unknown>(method: string, args: Record<string, unknown> = {}): T {
    return envelope<T>(
      NativeGfsCore.call(method, JSON.stringify(args)),
      method,
    );
  },

  meta(): MetaSnapshot {
    return envelope<MetaSnapshot>(NativeGfsCore.meta(), 'meta');
  },

  rows(): RowsSnapshot {
    return envelope<RowsSnapshot>(NativeGfsCore.rows(), 'rows');
  },

  pump(): boolean {
    return NativeGfsCore.pump();
  },

  effects(): EffectDto[] {
    return envelope<EffectDto[]>(NativeGfsCore.effects(), 'effects');
  },

  scrollTarget(): number {
    return NativeGfsCore.scrollTarget();
  },

  destroy(): void {
    NativeGfsCore.destroy();
  },

  launchOptions(): LaunchOptions {
    return parseLaunchOptions(NativeGfsCore.launchOptions());
  },

  setSystemBars(dark: boolean): void {
    NativeGfsCore.setSystemBars(dark);
  },
};
