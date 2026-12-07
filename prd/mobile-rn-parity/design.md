# 设计：React Native 移动端（mobile-rn）

## 1. 架构

```
React 19 UI（只做展示/交互）
  └─ Zustand 快照 store
      └─ NativeGfsCore TurboModule（同步 JSI）
          └─ C ABI + camelCase JSON（crates/gfs-ffi/src/c_abi.rs）
              └─ gfs_ffi::AppHandle
                  └─ gfs-state（唯一业务状态机）
                      ├─ gfs-runtime / gfs-github
                      ├─ gfs-vault / gfs-settings
                      └─ async_channel 事件泵
```

- 命令后立即刷新快照，保持点击顺序；busy 时 16ms `pump`，空闲停止。
- `rows` 仅在 `table_revision` 变化时拉取；`meta` 每次拉取。
- Toast 由 Rust 维护 5s deadline，JS 只按 `remainingMs` 定时 pump。
- 副作用 `open_url/copy_text/focus_search` 在 JS 执行；`fit_column` 移动端 no-op。

## 2. Rust 桥（`crates/gfs-ffi`）

- `src/c_abi.rs`：`gfs_app_create/call/meta/rows/pump/effects/scroll_target/destroy/free_string/last_error`。
- `dto.rs` 全部 DTO 增加 `serde::Serialize` + `serde(rename_all = "camelCase")`；
  不修改 FRB 生成代码，Dart 侧不受影响。
- C ABI 覆盖 Flutter 端的全部命令；错误返回 `{"ok":false,"error":...}`，不 panic
  （mobile profile 为 panic=abort）。
- 配置：`settings_path`、`vault_path`、`log_dir`、32 字节 `vault_key`、`page/theme/fixture`、
  `viewport_width`；移动端必须走 `VaultStore::at_with_key_bytes`。
- 测试：`tests/c_abi.rs` 覆盖 fixture 快照、筛选/排序/菜单、Token 跨实例持久化、配置错误。

## 3. 原生模块

- `specs/NativeGfsCore.ts` + `package.json` 的 `codegenConfig`。
- Android：
  - `NativeGfsCoreModule.kt` 继承生成的 `NativeGfsCoreSpec`，同步方法直通 JNI；
  - `gfs_jni.cpp` 做 UTF-8/UTF-16 与指针搬运；
  - `gfsbridge` CMake target 链接 `libgfs_ffi.a`，单独 `.so`；RN 默认 `appmodules` 保留，
    否则 `PlatformConstants` 等核心模块缺失；
  - Keystore AES-GCM 主密钥加密 32 字节数据密钥，密文存应用私有 SharedPreferences；
  - `--fixture/--theme/--page` 通过 Intent extras；`setSystemBars` 同步系统栏亮暗。
- iOS：
  - `ios/GfsCore/GfsCore.mm` 实现生成的 `NativeGfsCoreSpec`；
  - Keychain `AfterFirstUnlockThisDeviceOnly` 保存数据密钥；
  - `scripts/build-ios-rust.sh` 构建 device/sim 静态库并合成 `GfsFFI.xcframework`；
  - `GfsCore.podspec` 链接 XCFramework 并携带字体。

## 4. 数据与启动

1. 原生读取沙盒路径、Keystore/Keychain 密钥、启动参数。
2. `gfs_app_create` 创建 `AppHandle`（加载设置/Vault，启动 runtime；fixture 或 Token 自动加载）。
3. 返回首快照 `{meta, rows, version, pages, effects}`；JS store 初始化并执行 effects。
4. 页面渲染；有 Token 时 Rust 后台加载，JS 16ms pump 直到 loading/checking/syncing 结束。

## 5. 视觉实现

- `src/theme/tokens.ts`、`palette.ts`、`typography.ts`、`motion.ts`、`mobileMetrics.ts`。
- `src/ui/widgets/*`：Button、Checkbox、Segmented、FilterChip、Spinner、TextField、Sheet、
  Surface、Icon。视觉尺寸按 GPUI，触摸热区按移动端扩展。
- 动画全部使用 `Animated` + native driver（transform/opacity）；抽屉拖拽使用 PanResponder。
- 图标为构建期 SVG 组件，避免运行时解析；图标按压动效按 `gfs-state/icon_name.rs` 采样。

## 6. 文件布局

```
apps/mobile-rn/
  specs/NativeGfsCore.ts
  src/{bridge,state,theme,platform,ui}/
  android/{app/src/main/{cpp,java,rust,res,assets}}
  ios/{GfsCore,Fonts,Rust(GfsFFI.xcframework 生成)}
  __tests__/, __mocks__/
  scripts/{build-android-rust.ps1,build-android-rust.sh,build-ios-rust.sh,...}
```

## 7. 安全

- 数据密钥从不进入 JS：原生生成/读取后直接拼进 Rust 启动配置。
- Android：AndroidKeyStore AES-256-GCM 保护数据密钥；iOS：Keychain。
- `tokens.dat` 仍为 `GFSV1` + nonce + AES-GCM；与 Flutter 移动端格式一致。
- iOS Keychain/Android Keystore 失效时，Rust 会自动备份旧 Token 文件并给出错误 Toast。

## 8. 性能口径

- 同设备 Android Flutter 版为公平基线；GPUI 为 Windows 原生进程，仅作参考。
- 目标：release 冷启动 ≤ Flutter + 150ms；滚动 janky frames <5%、p95 ≤16.7ms；
  同步命令 p95 ≤16ms；5s PSS ≤ Flutter +15%（或 +80MB）；空闲 CPU 接近 0。
- 手段：Hermes bytecode、R8/资源裁剪、inline requires、FlashList 复用、Reanimated 之外的
  native-driver 动画、按 revision 拉取 rows、busy 才 pump、仅首屏/已访问页挂载。

## 9. 兼容与边界

- 不修改 GPUI 等现有应用；`gfs-ffi` 仅新增 serde/C ABI，Flutter 行为不变。
- Windows 上无法构建/截图 iOS；只校验工程与脚本。
- 长路径 worktree 下 CMake 可能触及 Windows 260 字符限制；验证时可将应用镜像到短路径构建，
  仓库源码不变。
- 桌面专属窗口/分栏/列宽/快捷键不适用，差异见 requirements §5。
