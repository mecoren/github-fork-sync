# GitHub Fork Sync — React Native 移动端

`apps/mobile-rn` 是 GPUI 桌面端的 React Native 移动端复刻。业务状态机、筛选/排序、菜单、
文案、Token 加密与同步全部来自 Rust `crates/gfs-*`；JS 只保存快照、渲染界面并转发触摸操作。

- 应用包名：`github-fork-sync-rn`
- Android applicationId：`ai.githubforksync.rn`
- 产物：`android/app/build/outputs/apk/release/app-release.apk`；iOS `GitHubForkSync.app`
- 技术栈：React Native 0.88.1 / React 19 / TypeScript 6 / Hermes / New Architecture /
  FlashList / react-native-svg / Zustand；动画使用 RN Animated native driver。

## 环境要求

- Node.js ≥ 22.11（实测 24）、npm
- JDK 17（RN 0.88 的 Gradle 插件要求；JDK 21 不能替代工具链）
- Android SDK 37、build-tools 37、NDK 27.1.12297006、CMake 3.22.1
- Rust 1.100 + Android targets：
  ```powershell
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  ```
- iOS：macOS + Xcode + CocoaPods；先运行 `scripts/build-ios-rust.sh` 生成 `ios/Rust/GfsFFI.xcframework`。

Gradle wrapper 使用腾讯镜像下载 Gradle 9.4.1；`android/local.properties` 需指向本机 Android SDK
（该文件已在 `.gitignore` 中）。

## 启动（开发）

```powershell
cd apps/mobile-rn
npm ci

# 终端 1
npm start

# 终端 2
$env:JAVA_HOME = "C:\path\to\jdk-17"
npm run android
```

## Release / fixture 验证

```powershell
cd apps/mobile-rn/android
$env:JAVA_HOME = "C:\path\to\jdk-17"
.\gradlew.bat assembleRelease
# 产物：app\build\outputs\apk\release\app-release.apk

adb install -r app\build\outputs\apk\release\app-release.apk
adb shell am start -n ai.githubforksync.rn/.MainActivity --ez fixture true --es theme dark --es page repos
```

启动参数（Android Intent extras / iOS 启动参数）：`--fixture`、`--theme dark|light`、
`--page repos|tokens|settings`。不传 `--theme` 时使用设置中的主题。

Gradle 的 `preBuild` 会自动执行 `scripts/build-android-rust.ps1`，把 `crates/gfs-ffi` 交叉编译为
`android/app/src/main/rust/<abi>/libgfs_ffi.a`。只构建 `arm64-v8a,x86_64`；可用
`-Pgfs.abis=arm64-v8a` 或 `-Pgfs.skipRust=true` 控制。

## 检查与测试

```powershell
cd apps/mobile-rn
npm run typecheck
npm run lint
npm test

# Rust C ABI
cd ..\..
cargo test -p gfs-ffi
```

`npm test` 包含：

- 与 `theme.json` / `theme.rs` 逐值核对的色板与布局 parity 测试；
- 图标动效时长映射；
- 快照 store 的选中集/缓存列稳定性；
- Controller 的 rows revision 拉取、命令直通与 copy effect；
- Button / Checkbox / Segmented / RepoRow 的组件行为。

## 视觉验证

```powershell
cd apps/mobile-rn
powershell -File scripts/capture-screenshots.ps1 -Name repos-dark -Theme dark -Page repos
powershell -File scripts/measure-performance.ps1
```

截图与性能 JSON 写入仓库根 `.screenshots/verify-rn/`（已忽略）。完整场景列表与结果见
`prd/mobile-rn-parity/verification.md`。

## 结构

```
specs/NativeGfsCore.ts        TurboModule codegen 规格
src/bridge/                   JSON 封装与 DTO
src/state/                    Zustand store + Controller（16ms pump）
src/theme/                    GPUI 令牌、排版、动效、移动端尺寸
src/ui/                       外壳、仓库/令牌/设置页、抽屉、组件
android/app/src/main/cpp/     appmodules + gfsbridge CMake/JNI
android/app/src/main/java/    Kotlin TurboModule、Keystore、系统栏
ios/GfsCore/                  Objective-C++ TurboModule、Keychain
scripts/                      Rust 交叉编译、截图、性能
```

## 已知边界

- iOS 工程与链接配置已完成，但 Windows 上无法构建/运行，需 macOS 最终验证。
- 桌面专属窗口控制、Mica、分栏/列宽拖拽、悬停 Tooltip、常显滚动条与键盘快捷键不做呈现复刻；
  对应功能通过触摸 UI、字段面板与系统手势实现。
- Windows 深路径 worktree 下 CMake 可能触发 260 字符限制；可在短路径副本中构建，仓库源码不变。
