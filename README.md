# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的多端工具。GPUI 桌面端是功能与视觉基准，GPUI / Tauri 端共用 `gfs-session` 状态机；egui / Dioxus Native / iced / Slint / CPUI / Rune / mirui / Flutter 直接使用 `gfs-state`，Compose / React Native 经 `gfs-bridge` / `gfs-ffi` 复用同一状态机；桌面各端共享同一份设置与 Token 数据，移动端使用各自应用沙盒。

## 应用一览

| 应用 | UI 框架 | 目录 | 包名 | 产物 |
|---|---|---|---|---|
| GitHub Fork Sync 桌面端（默认） | Rust + GPUI（GPUI Kit 1.1） | `apps/desktop-gpui` | `github-fork-sync-gpui` | `github-fork-sync.exe` |
| GitHub Fork Sync Tauri 桌面端 | Rust + Tauri 2.13 + React 19 / TypeScript（WebView2） | `apps/desktop-tauri` | `github-fork-sync-tauri` | `github-fork-sync-tauri.exe` |
| GitHub Fork Sync iced 桌面端 | Rust + iced 0.14 | `apps/desktop-iced` | `github-fork-sync-iced` | `github-fork-sync-iced.exe` |
| GitHub Fork Sync egui 桌面端 | Rust + egui / eframe 0.38 | `apps/desktop-egui` | `github-fork-sync-egui` | `github-fork-sync-egui.exe` |
| GitHub Fork Sync Dioxus 桌面端 | Rust + Dioxus Native 0.8 alpha / Blitz 0.3 beta | `apps/desktop-dioxus` | `github-fork-sync-dioxus` | `github-fork-sync-dioxus.exe` |
| GitHub Fork Sync 多端 | Flutter 3.50.2 / Dart 3.14.2 | `apps/multi-flutter` | `github_fork_sync` | `github-fork-sync-flutter.exe`（Windows）/ `app-release.apk`（Android）/ iOS App |
| GitHub Fork Sync Slint 桌面端 | Rust + Slint 1.19.1 | `apps/desktop-slint` | `github-fork-sync-slint` | `github-fork-sync-slint.exe` |
| GitHub Fork Sync CPUI 桌面端 | Rust + CPUI 0.1.4（CPU 立即模式，无 GPU/WebView） | `apps/desktop-cpui` | `github-fork-sync-cpui` | `github-fork-sync-cpui.exe` |
| GitHub Fork Sync Rune 桌面端 | Rust + Rune（dev `62eb9134`，GPU 自绘） | `apps/desktop-rune` | `github-fork-sync-rune` | `github-fork-sync-rune.exe` |
| GitHub Fork Sync mirui 桌面端 | Rust + mirui 0.64.0（WGPU，保留式 ECS UI） | `apps/desktop-mirui` | `github-fork-sync-mirui` | `github-fork-sync-mirui.exe` |
| GitHub Fork Sync Compose 多端 | Kotlin 2.5.0 + Compose Multiplatform 1.13.0 + SaltUI 3.1.0 | `apps/multi-compose` | `ai.githubforksync.compose` | `GitHubForkSync.exe`（Windows）/ `composeApp-release-unsigned.apk`（Android） |
| GitHub Fork Sync Compose 移动端 | Kotlin 2.5.0 + Compose Multiplatform 1.13.0 + Miuix 0.9.5-rc06 | `apps/mobile-cmp` | `ai.githubforksync.mobile` | `github-fork-sync-mobile-<version>-android.apk` / `.aab`（Android） |
| GitHub Fork Sync React Native 移动端 | React Native 0.88.1 + React 19 / TypeScript（同步 TurboModule + Rust C ABI） | `apps/mobile-rn` | `github-fork-sync-rn` | `app-release.apk`（Android）/ iOS App |
| GitHub Fork Sync nsh 多端 | Rust + Native Shell (nsh) 0.10.1（纯 Rust root，自建 Nothing-inspired 设计系统） | `apps/multi-nsh` | `multi-nsh` | `github-fork-sync-nsh.exe`（Windows）/ `.nsh/out/github-fork-sync-nsh.apk`（Android）/ iOS App |

Flutter / Compose / React Native 端一份代码覆盖三档布局：

- `<600` 手机：底栏 + 单列 + 底部抽屉；
- `600–979` 平板：左侧导航栏（76px rail）+ 单内容栏；
- `≥980` 桌面：导航 / 表格（RN 为移动列表）/ 详情三栏；Flutter/Compose 桌面表格式布局与 GPUI 一致，RN 保留移动列表与详情侧栏。
  桌面端视觉、交互与数据行为以 GPUI 为基准；移动端保留触摸手势与移动布局。

## 框架说明

同一套 `crates/gfs-*` 后端接入了多种 UI 框架，用于对比原生 GPU、WebView、CPU 软件渲染与移动跨端方案的复用成本。各框架的渲染方式与差异如下（目录、包名与产物见上表）：

| 框架 | 渲染 / 运行方式 | 状态机 / 桥接 | 特点与差异 |
|---|---|---|---|
| GPUI（GPUI Kit 1.1） | 原生 GPU 绘制 | `gfs-session` | 功能与视觉基准；原生窗口命中测试，支持 Windows 11 贴靠布局；接入共享 `gfs-skin`（默认 / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / IKEA / reMarkable / Playdate / Amie / Monzo / PlayStation / Procreate / Tailscale），Apple 采用受 Apple iOS 26 启发的「空气感玻璃」设计语言（空气网格底、26pt 近白内容卡片、悬浮玻璃侧栏/搜索/圆钮、墨色分段与主操作、玉色正向信号），Figma 参考 Tauri 皮肤按受 Figma 设计语言启发的「画布 + 检查器」落地（点阵画布带、蓝色选框与尺寸标签、紫色协作者光标、产品图标块、与皮肤选择器同款的字段式按钮）；Framework 按受 Framework 设计语言启发的「工程纸 + 装配槽位」落地（四槽位图纸带、每屏唯一工业橙、规格表式表格、与皮肤选择器同款的槽位式按钮）；Feishu 按受 飞书 Lark 设计语言启发的「清透青蓝协同文档」落地（晨雾光晕、白纸卡片、文档头与封面压边、仪表盘指标卡、浅底深字标签与 @提及胶囊、视图下划线标签、消息卡片头与三段色条签名、圆角 8 蓝描边/实心按钮）；Teenage Engineering 按受 Teenage Engineering 设计语言启发的「铝壳仪器说明书 + 黑色点阵小屏」落地（型号头与巨型细数字、3pt 点阵柱小屏与四色编码器参数条、24pt 旋钮读数、机身灰条白键与橙色方键、无轨道小写分段 + 橙点、无投影浮层）；Nomos 按受 NOMOS Glashütte 设计语言启发的「银白表盘 + 蓝钢指针 + 发丝刻度」落地（无卡片无阴影、日期窗上下红点、204px 增长表盘与 60 格分钟刻度、文字分段 + 蓝钢短针、发丝线编号表格、参数表检查器、薄框登记卡、60 格刻度尺与表背波纹铭文）；reMarkable 按受 reMarkable 设计语言启发的「纸、墨、一支荧光笔」落地（暖灰纸底与 Sheet 纸页、点阵/横线模板只印在纸上、逐段笔压墨线与偏心手写圈、唯一一道荧光笔读数、页缩略图行、横线正文与横线书写页、Folio 布面封面）；Procreate 按受 Procreate 设计语言启发的「炭灰工具层 + 更深黑画布 + 压感笔触」落地（`#050506` 画布 / `#0E0E10` 底 / `#1C1C1E` 工具层 / `#2A2A2D` 面板、唯一选中蓝 `#2F7BF5`、√ 尺度 Catmull-Rom 圆形笔印颗粒笔触、绘图板 + 侧栏刻度 + 3 行笔刷库、4 行图层面板、变换框文字层输入、24pt 参考线空画布）；Tailscale 按受 Tailscale 设计语言启发的「暖白纸 + 点阵拓扑画布 + 近黑结果节点」落地（暖白纸 `#F9F7F6` 页底 / 白卡 10 圆角 1px edge 描边与 0 1 2 轻影、蓝 `#4B70CC` 主按钮 / 活跃链路 / 下划线 Tab、绿 `#1EA672` 在线状态点、14 根对数高度包条、等宽地址与日期、三段拓扑 Hero / 详情 / 令牌流向与设置页近黑终端块）；各皮肤均只借鉴色彩、字体、圆角与排版规范，不使用其商标、Logo 或业务素材 |
| Tauri 2.13 + React 19 | 系统 WebView2 | `gfs-session` | Web 前端（Vite + TypeScript）加 Rust 壳，依赖 WebView2 Runtime；界面采用受 Figma 设计语言启发的「画布 + 检查器」视觉体系（仅借鉴设计语言，不使用 Figma 商标、Logo 或业务素材） |
| iced 0.14 | wgpu | `gfs-state` | 保留模式；Win32 surface 仅支持 Opaque，无法透出 Mica；使用裁剪版 `iced_graphics` 减少字体加载 |
| egui / eframe 0.38 | wgpu / glow（OpenGL） | `gfs-state` | 立即模式；`--wgpu` 可切换渲染后端，仓库内 vendor 了 `egui_glow 0.38` |
| Dioxus Native 0.8 alpha + Blitz 0.3 beta | vello-cpu-softbuffer | `gfs-state` | 原生渲染，不用 WebView；默认低内存 CPU 后端 |
| Slint 1.19.1 | femtovg / 软件渲染 | `gfs-state` | 声明式 UI；按 GPL-3.0 使用；无 OpenGL 时可用 `SLINT_BACKEND=winit-software` 兜底 |
| CPUI 0.1.4 | CPU 软件渲染 | `gfs-state` | 立即模式，不依赖 GPU / WebView；vendor 补丁公开 `TextInput::bare` |
| Rune（dev 62eb9134） | 原生 GPU 自绘 | `gfs-state` | pre-release，按 dev 提交锁定；接入共享 `gfs-skin`（默认 / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / IKEA / reMarkable），Apple 皮肤采用受 Apple iOS 26 启发的「空气感玻璃」设计语言，Figma 在 Rune 中按共享色板/圆角/排版通用渲染；自绘标题栏支持 Windows 11 Snap Layouts，DWM Mica 可用 |
| mirui 0.64.0 | wgpu（WGPU 原生桌面窗口） | `gfs-state` | crates.io 最新版；保留式 ECS + 脏区重绘；内嵌 Geist（拉丁）+ MiSans（中文与符号，7,551 字符）MIRX 字体；接入共享 `gfs-skin`（默认 / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / IKEA / reMarkable），Apple 皮肤以空气渐变网格、悬浮玻璃侧栏/胶囊搜索与 26px 圆角近似「空气感玻璃」，Figma 按共享色板/圆角/排版通用渲染；支持字号缩放 100% / 110% / 125%，表格虚拟滚动 |
| Flutter 3.50.2 | Flutter 自绘引擎 | `gfs-ffi`（flutter_rust_bridge） | 一份代码覆盖 Windows / Android / iOS |
| Compose Multiplatform 1.13.0 + SaltUI 3.1.0 | Compose 运行时（桌面 Skiko） | `gfs-bridge` + `gfs-jni` | Kotlin / JVM 与 Android；视觉基准为 Salt Player |
| Compose Multiplatform 1.13.0 + Miuix 0.9.5-rc06 | Compose 运行时（Android / 桌面 Skiko 预览） | `gfs-bridge` + `gfs-jni` | 移动端 `apps/mobile-cmp`；Miuix 原生组件与 OS4 玻璃顶栏/胶囊底栏、左右滑动切页、主题与外观设置；后台线程初始化 + 500 行 `LazyColumn` |
| React Native 0.88.1 | 平台原生控件 | `gfs-ffi`（TurboModule + C ABI） | JS 只保存快照并渲染，业务状态全部在 Rust |
| nsh 0.10.1（Native Shell） | 平台原生视图（Win32 + Direct2D/DirectWrite；Android View + StaticLayout；iOS UIKit） | `gfs-state`（纯 Rust，无桥接） | 一份 Rust 代码覆盖 Windows / Android / iOS；不使用 nsh-miuix，改用应用自有 Nothing-inspired 设计系统（纯黑/冷灰、单一红色点缀、代码绘制 5×7 点阵数字、26px widget 圆角、胶囊控件与发丝线；只借鉴设计语言，不使用 Nothing 商标、Logo 或业务素材）；布局用 Taffy，纯 Rust root；原生标题栏与 46×32 caption |

## 环境要求

- Windows 10/11 x64
- Rust 1.100.0（仓库内 `rust-toolchain.toml` 已锁定）
- MSVC 工具链（Visual Studio Build Tools，含 C++ 生成工具与 Windows SDK）
- Flutter **3.50.2**（Dart 3.14.2）；构建 Flutter 端前执行 `flutter --version` 确认
- Android 构建需要 Android SDK + NDK，并设置 `ANDROID_HOME` / `ANDROID_NDK_HOME`
- iOS 构建需要 macOS + Xcode（本仓库只在 Windows 上验证了工程配置）
- Tauri 端：Node.js ≥ 20.19 + pnpm（本仓库使用 pnpm 11），以及 WebView2 Runtime（Windows 11 自带；Windows 10 需安装 Evergreen Runtime）
- CPUI 端：无额外运行时依赖；CPU 软件渲染，不需要 GPU、WebView2 或 Node.js
- Rune 端：Rust 1.100 + MSVC；需要支持 D3D12 的 GPU（无 GPU 时 Rune 会回退 CPU 绘制）；不需要 WebView2、Node.js；首次构建需联网拉取 Rune 的 git 依赖
- Compose 端：JDK **25**（SaltUI 3.1.0 的 JVM 产物是 class file 69）、Gradle wrapper 9.8.1（首次运行自动下载）、Android SDK Platform 37.1 + NDK（Android 构建）、Rust Android targets（`aarch64-linux-android`、`x86_64-linux-android`）
- mobile-cmp 端：JDK **25**、Android SDK Platform **37.2**（Miuix 0.9.5-rc06 要求 compileSdk 37.2）+ build-tools 37 + NDK、Rust Android targets（`aarch64-linux-android`、`x86_64-linux-android`）；Gradle wrapper 9.9.4；使用 Miuix 0.9.5-rc06（`miuix-ui` / `miuix-preference` / `miuix-glass` / `miuix-blur` / `miuix-material` / `miuix-icons-symbol`）
- React Native 端：Node.js ≥ 22.11（本机 24）、JDK 17（Gradle 插件要求）、Android SDK 37 + NDK 27.1 + CMake 3.22.1；iOS 需 macOS + Xcode + CocoaPods。首次 Android 构建前执行 `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`。
- mirui 端：Rust 1.100 + MSVC；WGPU 原生桌面渲染（需要可用的 DirectX 12 / Vulkan 图形适配器），无需 WebView2、Node.js 或安装系统字体（Geist / MiSans 以 MIRX 内嵌）
- nsh 端：Windows 开发只需 Rust；Android / iOS 打包需要官方 `nsh` ≥ 0.10.1 发布包（`nsh-windows-x86_64.zip`，含 `bin/nsh.exe` 与预编译运行时；仅 `cargo install nsh-cli` 不含 Android 运行时；CLI、`nsh-core`/`nsh-base`/`nsh-platform-windows` 版本必须一致为 0.10.1）、Android SDK + JDK（Android）或 macOS + Xcode（iOS）。首次 Android 构建前执行 `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`。

Flutter 依赖首次拉取使用国内镜像（`pub.flutter-io.cn`）；若需要重新下载引擎产物：

```powershell
$env:FLUTTER_STORAGE_BASE_URL = "https://storage.flutter-io.cn"
```

## 启动

### GPUI（默认）

```powershell
# 仓库根目录（default-members 指向 desktop-gpui）
cargo run

# 或显式指定包
cargo run -p github-fork-sync-gpui -- --fixture --theme dark

# 应用目录
cd apps/desktop-gpui
cargo run
```

参数：`--theme dark|light`、`--fixture`、`--page repos|tokens|settings`。

GPUI 设置页可切换共享 `gfs-skin` 的「默认 / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / IKEA / reMarkable / Playdate / Amie / Monzo / PlayStation / Procreate / Tailscale」，偏好写入
`%APPDATA%\github-fork-sync\settings.json` 的 `skin` 字段（与 Rune / nsh 共用）。
Apple 皮肤启用空气网格底、近白内容卡片（受光描边与柔影）、悬浮玻璃侧栏/标题栏搜索与圆钮、
墨色分段胶囊与主操作；Default / Nothing 保持各自原有不透明视觉。Apple 皮肤只借鉴
受 Apple 设计语言启发的色彩、字体、圆角与排版规范，不使用 Apple 的商标、Logo 或业务素材。
Figma 皮肤参考 Tauri 端的「画布 + 检查器」视觉体系：白底黑字与 `board` 点阵画布、仓库页
通栏画布带（巨型「落后上游」被蓝色选框贴住，带四角方手柄、`behind / repos` 尺寸标签与紫色
协作者光标「你」）、三枚 `board` 属性字段、产品图标块、UI3 分段、与皮肤选择器同款的字段式
按钮（`board` 填充、字段圆角 5、无描边）与白色画框检查器；令牌页与设置页为铺满点阵画布上的
844px 画框堆栈。只借鉴色彩、字体、圆角与排版语言，
不使用 Figma 的商标、Logo 或业务素材。
Framework 皮肤受 Framework 设计语言启发：冷白工程纸底与发丝线、A–D 四槽位装配图纸带
（唯一橙色实心槽 + 斜线空槽）、巨型 40 Medium 数字与 2pt 细轨、规格表式 40px 行高仓库列表、
选中行 orange-wash + 2pt 橙线 + 橙色模块卡、与皮肤选择器同款的槽位式按钮（圆角 6；主按钮 ink 填充、次按钮 sheet + line 描边）、斜线阴影空槽空态与仅接触线
阴影的浮层；令牌页与设置页为 20px 页边距、880px 居中列、槽位代号与图签。只借鉴色彩、字体、
圆角与排版语言，不使用 Framework 的商标、Logo 或业务素材。
Feishu 皮肤受 飞书 Lark 设计语言启发：近白画布 `#F7F9FC` 上的蓝 / 青 / 淡紫晨雾光晕、
白纸卡片与极轻阴影、三色品牌（主蓝 `#3370FF` / 青 `#00D6B9` / 深靛 `#133C9A`）与页脚
24×3 三段色条签名；文档头（面包屑 + 36px 主蓝图标 + 26 Semibold 标题 + 统计标签）、
高亮块 Callout、四张仪表盘指标卡；仓库表为 44px 行高、无竖线的多维表式列表（浅底深字
状态标签、圆角彩色图标块、@提及胶囊、选中行 B50 浅蓝底 + 2pt 主蓝竖线、2pt 蓝下划线视图
标签）；检查器为清透青蓝封面 + 图标压边 50%（3pt 白环）、引用块描述、Callout 状态详情、
两列字段网格与蓝描边/实心按钮；令牌页为 wathet 浅蓝卡片头的消息卡片 + 当前令牌 B50 行；
设置页为彩色图标块分组行、下划线分段与蓝描边选择器。只借鉴色彩、字体、圆角与排版语言，
不使用 飞书 Lark 的商标、Logo 或业务素材。
Teenage Engineering 皮肤受 Teenage Engineering 设计语言启发：白铝壳 `#FFFFFF`、机身灰
`#F5F5F5`、发丝线与 `ST–1` 型号头、Thin / Light 极细字与巨型细数字；黑色 10pt 圆角小屏里
是 3pt 方点点阵柱与四色编码器参数条（蓝 / 绿 / 白 / 橙，橙格指向屏上橙色元素）、列表行右侧
24pt log 旋钮读数；按键为 8pt 圆角方键 + 1.5pt 下沿（白键只上机身灰条、页面主动作为橙色方键），
分段为小写文字 + 当前项橙点，图标框为机身灰底 + 发丝线；浮层无投影；令牌页与设置页为 20px
页边距、880px 居中列、规格表与底部四色刻字。只借鉴色彩、字体、圆角与排版语言，不使用
Teenage Engineering 的商标、Logo 或业务素材。
Nomos 皮肤受 NOMOS Glashütte 设计语言启发：镀银表盘 `#F2F1EC` 与磨砂镀层 `#FAF9F6` 底、
印刷黑 `#151515` 与石墨灰 `#6B6A66`、发丝线与 0–2pt 控件圆角，页面没有卡片、阴影、渐变与毛
玻璃；只有指针是回火蓝 `#2A4B9B`（选中短针、链接、主按钮细框与表盘双针），日历红 `#D23A2A`
只做 ≤6pt 圆点（日期窗上下两颗 + 表背一颗，每屏 ≤3 处）。标题栏含 20px 表盘标记、宽字距品
牌铭文、34px 细框胶囊搜索框与日期窗；侧栏 40px 条目 + 2pt 蓝钢短针；仓库页为 34 Light 页名、
文字分段视图标签 + 16×2 蓝钢短针、204px 增长表盘带（60 格分钟刻度、1/10/100/1000 对数刻度
印在 10/12/2/4 点位、时针 = 已选 Fork、分针 = 落后上游、6 点副表盘 = 落后占比、12 点位
`FORK SYNC` 铭文）与三栏读数、44px 发丝线编号表格（单色状态、直角复选框、选中行蓝钢短针）、
无卡片参数表检查器（状态 / 默认分支 / 语言 / Stars / 最近提交 / 上游仓库 + 链接行 + 蓝钢细框
同步按钮）；令牌页为薄框登记卡、磨砂胶囊输入框、编号列表与 60 格刻度尺；设置页为 52px 参数
表行、薄框关于卡 + 蓝钢圆箭头、60 格刻度尺与 130px 表背铭文（20° 波纹带、上弧「仓库同步」、
下弧正向「FORK SYNC」、圆心版本号一次与红点）。只借鉴色彩、字体、圆角与排版语言，不使用
NOMOS Glashütte 的商标、Logo 或业务素材。
IKEA 皮肤受 IKEA 设计语言启发：纸白 `#FFFFFF` 页面、印刷黑 `#111111` 与 1.5pt 墨框、货架浅灰
`#F5F5F5`、唯一动作蓝 `#0058A3`、每屏一块满宽 `#FFDB00` 黄价签（1.5pt 墨框、18px 内边距、大写粗体品名
与描述两段式、巨号落后数 ≥ 描述字号 7 倍且单位 0.34 倍顶部对齐大写高度，不使用 baselineOffset）、
「新品」红 `#CC0008` 只写小字；直角物件与胶囊按钮 / 分类 chip / 输入框并存，无投影、渐变与毛玻璃。
GPUI 落地：标题栏小吊牌标记 + Verdana Bold 品牌名 + 货架灰胶囊搜索框 + 日期；侧栏 40px 条目 + 3px 蓝针；
仓库页黄价签带 + 分类 chip 分段 + 56px 吊牌行表格（44px 货架灰图标方底、大写粗体品名、红色「需同步」、
直角 1.5pt 复选框、选中行货架底 + 蓝针）；详情吊牌（顶部正中穿绳孔、62px 落后数、GH-`<id>` 货号框、
两格自提框、共用灰线参数表与三枚胶囊按钮）；令牌页说明书式新增面板（大号步骤号、共用墨线格子）+
购物清单便签（56px 行距浅蓝横线背景、小圆点、右下纯几何小铅笔）；设置页清单式 56px 行（圆点 + 粗体
标题 + 白底墨框胶囊选择器）与墨框关于卡；页脚纸卷尺条（上半刻度、下半应用名）；暗色为「仓库自提区」
深灰货架 + 保持亮黄底与固定墨色的价签。只借鉴色彩、字体、圆角与排版语言，不使用 IKEA 的商标、Logo
或原业务素材。
reMarkable 皮肤受 reMarkable 设计语言启发（inspired by reMarkable）：暖灰纸面 `#EEEDE8` 与一页纸
`#F7F6F2`、近黑的墨 `#1C1C1A` 与石墨灰 `#77756F`，唯一彩色是荧光笔黄 `#EED65C`（每屏 ≤1 处，只涂在仓库页
批注页衬线大读数的下半身：斜切两端、左右出头 ≤3pt、同一多边形内 0.58→0.82 一笔渐深，绝不写字、不做按钮色；
语义强调、链接、主按钮、状态与危险提示一律回到墨与石墨灰阶）。页面本体直接印在纸底上，点阵（点径 1.2pt、
间距 16pt）与横线（30pt）模板只出现在纸页上；圆角为纸的直角或 2pt（按钮 4pt），纸的投影只有 `0 1 0`
Ink 6% 接触线，无渐变、无毛玻璃、无彩色图标；中文大标题用宋体衬线，拉丁与数字大读数、编号与页码用
Garamond 衬线，正文与标签 Regular 无衬线，全界面不用 Medium 及以上字重、不全大写、不加大字距、不用等宽字
装饰。标题栏为小纸页墨标 + 纸面搜索框 + 日期小字；侧栏为墨水 Tab（选中项文字下画一道手绘墨线）；仓库页
为笔记本页眉（一行小字抬头 + 32 Light 大标题）、分类文字 Tab（选中下划一道手绘墨线）、点阵批注页（真实
落后提交数的逐段笔压墨线折线 1.4–2.0pt + 3.5pt 终点墨点 + 1.1 圈偏心手写椭圆 + 圈左外标注 + 右下页码，
荧光笔读数为全屏唯一一处）、Page Row 页缩略图表格（3:4 小纸页墨线缩略图不画圈 + 名称与 owner 两行、单色
状态、方框墨勾复选框、选中行 Sheet 纸色 + 墨竖线）与横线正文检查器（`No. xx / N` 页码、30pt 横线纸参数表
字坐线上、墨色下划线链接、底部墨色实心同步按钮）；令牌页为横线书写纸（标题坐第一条线、输入行坐在横线上
且聚焦描重、右下角墨色小圆发送键）与 Garamond Italic 斜体编号列表；设置页为 Folio 布面封面（两向经纬细线
交织 + 书脊折痕，全 App 唯一一次编织材质）+ 纸标签凭据行 + 52px 参数行与紧跟列表的关于页脚；浮层均为纸底
薄框与接触影。只借鉴色彩、字体、圆角与排版语言，不使用 reMarkable 的商标、Logo 或业务素材。
Playdate 皮肤受 Playdate 设计语言启发（inspired by Playdate）：整个 App 是明黄线稿机身
`#FFC72C`，内容放进一块不发光的 1-bit 反射屏（`#B1AEA7` 为白像素、`#312F28` 为黑像素，屏内只有
两色、无灰字无透明无渐变，层级靠字号、粗细、反白与抖动）；机身上只用丝印黑 `#1D1C18` 与极小面积
暗部黄 `#E2A700`（按键侧壁）。屏为 8pt 圆角、2pt 丝印墨描边 + 右下 5pt 50% 棋盘格硬投影；中文只用
Semibold / Regular，数字、日期、计数、按键字母与箭头用 5×7 像素字（整数倍放大、0 不带斜杠、→/←
6 列宽）；键帽导航（黄面 + 2pt 描边 + 底部 4pt 厚度，选中的那颗按下去变墨黑黄字）、A/B 键、
摇柄（转轴圆骑屏右边框、12pt 柄臂、22×40 胶囊握把 + 2pt 横纹 + 4pt 抖动硬投影，只在屏右侧
26pt 让位区）、弹性像素柱图（过去 50% 抖动 + 2pt 实顶，今天实心并标像素数值）与像素挂锁。
仓库页为机身页头 + 反白分段 + 单块反射屏（24pt 反白状态条 → 最大落后数像素大字与真实状态分布
柱图 → 抖动分隔 → 系统菜单式 44px 表格：像素名次与框像素图标、像素状态符与 `×N` 落后像素字、
选中行整条反白、同步行 25% 点阵、行间 25% 点阵）；检查器为第二块反射屏 + 屏下键帽动作组；
令牌页 / 设置页为 880px 居中列单块反射屏与屏下 Ⓐ/Ⓑ 提示 / 像素刻字，设置页锁区带像素挂锁与
全 App 唯一的 4×4 Bayer 抖动壁纸（3px 格，底部密→顶部疏）；暗色为「关机态」：机身变暗为
`#322A16`，反射屏与像素黑保持不变。只借鉴色彩、字体、圆角与排版语言，不使用 Playdate 的
商标、Logo 或业务素材。
Amie 皮肤受 Amie 设计语言启发（inspired by Amie）：暖白日历纸 `#FBFAF7` 上的单色骨架
（墨 `#1E1D1B`、灰 `#8F8C86`、faint `#C4C1BA`、发丝线 `#EDEBE6`）与少量粉彩事件块——「一点点颜色，
比整片都是颜色更多彩」。事件粉彩按樱 / 橘 / 柠 / 薄荷 / 天 / 丁香六组（fill / 同色深墨 / 饱和竖边）
循环，只长在事件块、图标块与色环上；珊瑚 `#FF5F57` 只给周条今天圆点、时间网格「现在」线
（7pt 圆点坐在左槽边线上，1.5pt 线止于块右缘、绝不贴块）与极小点缀。形状为卡片 16 圆角 + 双层柔影、
事件块 10 圆角 + 3pt 左饱和竖边、按钮/分段/输入框全胶囊、圆形勾选框，键帽为白底 1px 发丝线 +
底部 1.5pt 深边（回车箭头用自绘 SVG 路径，不用 `↩` 字符）。GPUI 落地：标题栏通用日历纸小标 +
胶囊搜索（`Ctrl F` 键帽）；侧栏日历本列表未选无彩点、选中墨色胶囊 + 白点；仓库页 30 Bold 日期页头 +
68px 周条 / 全天真实摘要横带（今天珊瑚圆白字、周末 faint）+ 无轨道墨胶囊分段 + 时间网格（每行顶端
发丝线贯穿全宽、左槽 44pt 序号 `01`…、块缩进且右侧留 16pt 纸白溢出槽、每屏最多一个「拎起的块」
带 1pt 40% 同色边描边与 22×4 拖拽把手、块净高 58 两行且贴底数据行，首屏完整露出 ≥6 块）；检查器
粉彩头卡 + 只写值详情行（44pt 灰图标槽）+ 14 天真实日期迷你月历（今天珊瑚描边写真实数值）+ 备注 +
底部 28pt 渐隐与胶囊按钮；令牌页带全 App 唯一一次的 -4°「撕页日历纸」（装订孔在珊瑚条上方白边内不压字、
纸角 6 枚粉彩小贴纸）与自绘 return 键帽建议行；设置页为 6 段粉彩色环头像 + 28pt 灰底图标分组白卡；
一屏最多一团墨实心大按钮（分段/侧栏选中墨胶囊不计）；暗色为「暖夜书桌纸」同构色板与深彩底亮墨事件块。
只借鉴色彩、字体、圆角与排版语言，不使用 Amie 的商标、Logo 或业务素材。
Monzo 皮肤受 Monzo 设计语言启发（inspired by Monzo）：带蓝调米白底 `#EEF1F5` 上排白色圆角账本卡（22pt 圆角、无硬描边无阴影，靠底色差分层），
文字用深海军蓝 `#091723` 不用纯黑、次级用石板灰 `#6B7585`，热珊瑚 `#FF4F40` 是一块实物而不是主题色——每屏最多一块整面珊瑚
（`1.586:1` 信用卡比例、20pt 圆角、平涂、白 18% 内描边、左上白 10%→0 哑光高光与唯一一层 `coral 25%` 柔影），其余位置只用珊瑚点一个点
（趋势「当前」柱、令牌发送圆键、详情同步胶囊）。GPUI 落地：仓库页指标带左侧 CoralCard（最大落后仓库 `MoneyText` + 5 格芯片 +
白 30% 地平线 / 3pt 刻度 / 10pt 白柱 `CardBars` + 卡号式 `{forks} → {repos}` 数据，点击展开详情），右侧配定高 136 桃/薄荷/淡紫三 Pots
与定高 96 汇总白卡；下面接「今天」事实组头与 LedgerRow 账本表（64px 行、44pt 正圆发丝圈头像、Semibold 名称 + slate 说明、
右侧 `MoneyText`（0.5 倍单位顶部对齐、tabular、不用等宽字体）与小字 `{ahead} → {behind}`，分隔线从文字起不贯穿头像/勾选圈）；
详情合并为画布身份区（不套白卡）+ 14 圆头柱趋势白卡 + 四段发丝线分隔账本白卡 + 渐隐托底珊瑚同步主按钮；令牌页末行珊瑚大标题、
三枚定高 Pots（点击聚焦输入框）、令牌账本组与底部渐隐托底的输入胶囊 + 珊瑚圆发送键；设置页为珊瑚会员卡、三个 56pt 白色圆键
RoundActions、由真实提交日期算出连续活跃天数的 7×4 `StreakCard` 点阵与复用全部业务选择器的设置账本组；侧栏与菜单选中项垫
海军蓝 8% 淡胶囊（Liquid Glass 桌面适配），分段内层 32px / 14 Medium，按钮全胶囊禁用 40%。暗色为参考图「深海军蓝夜航」映射
（底 `#0B1823`、卡 `#132433`），珊瑚卡与珊瑚色保持 `#FF4F40` 不变。只借鉴色彩、字体、圆角与排版语言，不使用 Monzo 的商标、Logo
或业务素材。
PlayStation 皮肤受 PlayStation 设计语言启发（inspired by PlayStation）：主机待机时深海里的安静——整块屏幕沉在极深的海军蓝
`#030817` 里，一束偏冷蓝光 `#0A3A8C` 从顶部斜照，唯一的高光是被选中的那一个东西（放大一点、套一圈带间隙的白色 2pt 焦点框）。
玻璃面 `#0F1C36 @72%` 20 圆角 + 受光细边、白字 `#F4F7FB` / Mist `#8E9BB4`、PS Blue `#0070D1` 只给主按钮 / 进度 / 选中短针
（全屏 ≤ 5%）、亮蓝 `#3C9BFF` 给深底上的蓝色数字；四色几何符号 △ `#3FD1A8` ○ `#FF5A6E` × `#7FA8FF` □ `#F08BD0` 只在
× 按键、按键提示、四键菱形与信息卡标题出现（几何重绘，透明度 ≤ 90%）；亮色为「浅海白昼」同构映射（冷调海雾底 `#E9F0F9`、
白玻璃面、深海军蓝字、墨色焦点框）。GPUI 落地：透出光束的标题栏（四键菱形小标 + 玻璃胶囊搜索 + Token 胶囊）、悬浮玻璃侧栏
（选中项白色胶囊 + Abyss 深字）、玻璃 Token 下拉、Abyss 状态栏与玻璃 Toast；仓库页为主机首页图标横排（按真实落后数排序，榜首
84pt 持有全屏唯一焦点框、其余 56pt 75% 透明度）+ 紧凑英雄区（× 按键 62 Thin 大数字 + 12 根 4pt 针状序列末根白）+ 无轨道文字
分段（五个筛选标签全露，选中白 Medium + 2pt PS Blue 短下划线）+ 58px 主机列表行（36pt 玻璃图标块 + 18 Light 落后数 + 3pt 对数
进度条 + 正圆勾选 + 选中行 Glow 淡底与 3pt PS Blue 短针）；详情栏按主机游戏主页结构（76pt 图标 → 32 Light 多行不截断名称 →
行动排紧跟标题：焦点框 + PS Blue 胶囊「× 打开 GitHub」+ 玻璃「△ 检查」「□ 同步」→ × 按键落后数 + 针状序列 → 两张玻璃信息卡
□ 仓库信息 / ○ 同步状态 → 页底按键提示）；令牌页为问一问结构（34 Light 多行大标题、120pt 四键菱形 + Beam 光晕开机画面、
三条无底色建议行、带焦点框的输入台与蓝色 × 圆键、玻璃令牌列表当前行短针与当前胶囊）；设置页为居中资料页（120pt 玻璃圆盘四键
徽记、带焦点框的登录台 + 蓝色 × 圆键、偏好设置玻璃列表、页尾按键提示与 footer 贴底）。只借鉴色彩、字体、圆角与排版语言，
不使用 PlayStation 的商标、Logo 或业务素材。
Procreate 皮肤受 Procreate 设计语言启发（inspired by Procreate）：界面是一圈压低的炭灰工具，正中一块更深黑画布。
暗色两层黑为画布 `#050506`、页面底 `#0E0E10`、工具层 `#1C1C1E`、浮出面板 `#2A2A2D`，发丝线白 8%，主文字 `#F2F2F2`、
次级 `#9A9A9F`、未选中 `#5A5A5F`，唯一选中蓝 `#2F7BF5` 同时用于选中行、当前颜色圆点与选中笔触；亮色把底 / 工具层 / 面板
抬成 `#E8E8EC` / `#F2F2F4` / `#FFFFFF`，画布恒为 `#050506`（绝不出现白纸画布）。每个仓库是一支笔：以真实落后提交数为笔压，
√ 尺度 + Catmull-Rom 曲线盖一串圆形笔印（间距 = 直径 × 0.12，起笔 8% 淡出、收笔 6% 收尖到 20%，透明度 0.10–0.42、
直径 ±12%、法线 ±18% 抖动，固定种子），笔压下限 25%。GPUI 落地：绘图板（左 40pt 同高侧栏刻度 + 170px 黑画布 ×N 蓝笔触 +
下方名称与 why，右侧 3 行按落后降序的笔刷库，当前行整行蓝底）、56px 图库行（34px 8 圆角深色图标块 + 名称 / owner +
20 Semibold 落后数 + 4 圆角复选框，选中行整行蓝底）；详情为侧栏刻度 + 192px 黑画布 → 28 Bold 名称 + ×N → 4 行图层行
（44×34 黑缩略图，首行蓝底）→ 四段检查器 → 底部动作组；令牌页是黑画布上套 1pt 蓝框与四角白芯圆钮的标题文字层 +
画布底文字层输入（未就绪发送键为 `ink3` 灰）+「已保存的令牌」图层面板；设置页是铺 24pt 绘图参考线的空画布（唯一蓝色实心按钮）+
居中小标题浮出面板式偏好设置与紧贴页脚；全界面使用系统字（不用等宽字体）、13pt 浮出面板、6pt 画布圆角与 8pt 控件圆角。
只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材。
Tailscale 皮肤受 Tailscale 设计语言启发（inspired by Tailscale）：暖白纸上一张画得清楚的私网拓扑——每个仓库是一台挂着名字、
等宽地址与状态点的设备，它为什么落后，就是连到它身上的那条线。浅色底 `#F9F7F6`（不是冷白）、卡片纯白 10 圆角 + 1px `#DAD6D5`
描边 + 唯一 `0 1 2` 5% 轻影、发丝线 `#EEEBEA`、三档暖灰 `#AFACAB` / `#706E6D` / `#2E2D2D` 与近黑标题 `#1F1E1E`；
蓝 `#4B70CC` 只给主按钮、活跃链路与下划线 Tab，绿 `#1EA672` 只给在线 / 已最新状态点，无渐变无玻璃无大投影；暗色为「暖夜纸」
同构映射（底 `#1B1A19`、卡 `#242322`、蓝 `#7C99E0`、绿 `#38BC8A`、锚点 `#0F0E0E`），灰阶保持偏红暖调不滑向冷蓝灰。
等宽只排 ASCII：仓库地址 `owner/name`、日期 `2026-12-28`、`from → to` 数字与终端命令用等宽，中文一律无衬线。GPUI 落地：
仓库页 Hero 卡是一块 12pt 细点网格的拓扑画布（上游节点 ⋯ 虚线 `tracks` ⋯ 仓库节点 —— 活跃蓝线 `-N` —— 近黑结果节点
「大数字 + 本地领先」）+ why 原句 + 14 根对数高度包条（过去柱 ink-2 35%、今天绿，真实最近提交日分布，显示 `x/14`）；
标题栏右上状态行 `● N 已最新 · M 落后`；设备表为 56px 行（36pt 圆角 8 图标块 + 名称 + 等宽 `owner/name` → 中间包条 →
右侧落后数 / `ahead → behind` / 等宽日期），表头纸色底 12 Medium ink-2，控制台式下划线 Tab（选中 ink-0 + 2pt 蓝底线），
选中行整行 blue-50；详情栏最小 420 宽：设备头（图标、22 Semibold 名称、等宽地址、状态点与 `fork`/`public`/`stars` 胶囊）→
what 一段 → 拓扑画布讲 why → 同屏 14 仓库落后数走势卡（细线 + 3pt 节点，末点 7pt 绿带光环，无面积渐变）→ 等宽键值块 →
底部实心白栏（打开 / 检查 / 同步此仓库）；令牌页是「令牌流向」三节点拓扑（你的令牌 ⋯encrypt⋯ DPAPI 加密 ——online——
近黑 GitHub 节点）+ 控制台输入（等宽 `›` 提示符 + 蓝色发送键）+ 已保存令牌列表（当前项浅蓝底 + `active` 胶囊）；
设置页为登录拓扑画布（这台电脑 ⋯ 虚线 offline / 活跃蓝线 active ⋯ GitHub）+ 蓝色管理按钮、单行密度偏好设置白卡
（复用全部业务选择器）+ 唯一近黑终端块 `$ fork-sync status`（repos / behind / auth 三行等宽状态）+ 页脚。
只借鉴色彩、字体、圆角与排版语言，不使用 Tailscale 的商标、3×3 点阵 Logo 图形或业务素材。

### CPUI

```powershell
# 仓库根目录
cargo run -p github-fork-sync-cpui -- --fixture --theme dark --page repos

# 应用目录
cd apps/desktop-cpui
cargo run -- --fixture
```

参数：`--theme dark|light`、`--fixture`、`--page repos|tokens|settings`；`--opaque-window` 可共用启动脚本，但 CPUI 始终使用不透明窗口。CPUI 端与 GPUI 共用设置、Token 与 `gfs-state` 状态机；输入法、窗口与无障碍走系统接口，不依赖 WebView。

### Rune

```powershell
# 仓库根目录
cargo run -p github-fork-sync-rune

# 演示模式（无需 Token，500 行模拟仓库）
cargo run -p github-fork-sync-rune -- --fixture --opaque-window

# 指定页面与主题
cargo run -p github-fork-sync-rune -- --page tokens --theme dark

# 应用目录
cd apps/desktop-rune
cargo run
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。
Rune 端使用 Rune 自绘 GPU 渲染与原生 IME；自定义 60px 透明标题栏保留系统缩放边缘、Aero Snap、
Alt+Space 与右键系统菜单。Windows 11 支持时使用 DWM Mica，`--opaque-window` 可关闭。
与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json` 与 `tokens.dat`。
Rune 已接入共享 `gfs-skin` 皮肤系统，设置页可切换「默认 / Nothing / Apple / Figma」；桌面端与
GPUI / nsh 共用 `settings.json` 中的 `skin`。Apple 皮肤采用受 Apple iOS 26 启发的「空气感玻璃」
设计语言（空气网格底、26pt 近白内容卡片、同心内层 tile、玻璃侧栏/圆钮、墨色玻璃主操作、
玉色正向信号），只借鉴色彩、字体、圆角与排版规范，不使用 Apple 的商标、Logo 或业务素材；
Default / Nothing 在 Rune 中使用不透明表面回退，Apple 才启用空气渐变与背景模糊材质。
Figma 皮肤在 Rune 中按共享色板（白底黑字、`#0D99FF` 选框蓝、五原件与七组产品图标块）、
圆角与排版通用渲染，完整的画布带/选框/光标等「画布 + 检查器」语法在 GPUI 端落地。
GPUI 端使用同一套 Apple 令牌渲染空气网格、内容卡片与玻璃控制层（GPUI 无背景模糊，以半透明
玻璃染、受光描边与柔和投影近似）；nsh 端仍按共享色板/圆角/排版通用渲染。

Rune 为 pre-release，依赖固定到 `dev` 提交 `62eb9134`（2026-12-22）。该版本已退役旧的
`wgpu-hal`/`naga`/`winit`/`parley_engine`/`accesskit_*` 工作区补丁，升级时只需同步根
`Cargo.toml` 的 `rune` rev 并重跑 `cargo check --workspace`。`apps/desktop-rune` 关闭了
Rune 默认特性，必须显式保留 `virtual-list`（否则 `virtual_rows` 编译为空桩、表格不显示行）；
验证用 `--features rune-tooling` 重新开启 `--snap`/`--tree`/`--script`。

### mirui

```powershell
# 仓库根目录
cargo run -p github-fork-sync-mirui

# 演示模式（无需 Token，500 行模拟仓库）
cargo run -p github-fork-sync-mirui -- --fixture --theme dark --page repos

# 指定页面与主题
cargo run -p github-fork-sync-mirui -- --page tokens --theme light

# 应用目录
cd apps/desktop-mirui
cargo run -- --fixture
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--page repos|tokens|settings`；`--opaque-window`
可共用启动脚本。mirui 端使用 crates.io 最新版 **mirui 0.64.0**（`mirx` 0.64.0、WGPU 后端），
采用保留式 ECS + 脏区重绘并复用 `gfs-state` 状态机；内嵌 Geist（拉丁）与 MiSans（中文与符号，
7,551 个映射字符）MIRX 字体，字体覆盖由 `tests/font_coverage.rs` 校验。接入共享 `gfs-skin` 的
「默认 / Nothing / Apple / Figma」皮肤：Apple 采用受 Apple iOS 26 启发的「空气感玻璃」设计语言
（空气网格底、26pt 近白内容卡片、悬浮玻璃侧栏与胶囊搜索/圆钮，只借鉴色彩、字体、圆角与排版规范，
不使用 Apple 商标、Logo 或业务素材），Default / Nothing 使用不透明表面；Figma 按共享色板/圆角/
排版通用渲染（完整「画布 + 检查器」在 GPUI 端）。设置页可切换皮肤、外观、
字号（100% / 110% / 125%）、并发与外部链接，表格行高与指标带高度随字号等比缩放。
与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json` 与 `tokens.dat`（窗口几何、列布局、
详情宽、起始页均互通），支持 `GFS_CONFIG_DIR` / `GFS_LOG_DIR` 覆盖目录。

```powershell
# 无头交互回归（16 项）、字体覆盖校验与模型单测
cargo test -p github-fork-sync-mirui

# 生成三皮肤 × 明暗 × 三页、菜单/对话框/空态与多尺寸/字号缩放巡检截图
# 输出到 .tmp/mirui-shots/*.ppm（已被 .gitignore 忽略）
cargo test -p github-fork-sync-mirui --test visual_snapshots -- --ignored
```

### Tauri

开发模式（Tauri CLI 会启动 Vite 并运行调试构建，Vite 端口为 5273）：

```powershell
cd apps/desktop-tauri
pnpm install
pnpm tauri dev
```

调试构建（`cargo run`）按 Tauri 约定加载 `devUrl`，因此需要先单独启动 Vite：

```powershell
# 终端 1
cd apps/desktop-tauri
pnpm dev

# 终端 2（仓库根目录）
cargo run -p github-fork-sync-tauri -- --fixture
```

运行嵌入前端资源的独立构建（不依赖 Vite；`quick` 使用 release 配置但关闭 LTO，适合验证）：

```powershell
cd apps/desktop-tauri
pnpm build
cd ..\..
cargo build --profile quick -p github-fork-sync-tauri --features custom-protocol
target\quick\github-fork-sync-tauri.exe --fixture
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。Tauri 端与 GPUI 共用 `gfs-session` 状态机、设置与 Token；使用系统 WebView2，因此依赖 WebView2 运行时。

Tauri 端当前使用最新稳定版 `tauri 2.13.1` / `tauri-build 2.8.1` / `@tauri-apps/cli 2.13.1`（`@tauri-apps/api 2.13.0`）。
界面采用受 Figma 设计语言启发的「画布 + 检查器」视觉体系（只借鉴色彩、字体、圆角与排版语言，不使用 Figma 的商标、Logo 或业务素材）：
亮色白底黑字、点阵画布带、蓝色选框与尺寸标签、紫色多人光标、彩色名牌、7 组产品图标块、UI3 分段控件、黑色胶囊主按钮、
铺满点阵画布的令牌/设置页，以及白色检查器详情栏；暗色为同结构反相。中文页标题 34px Light、拉丁巨型数字 48px Regular，
全界面只用 300/400/500 字重，等宽字体仅用于数字与拉丁字符串。功能、快捷键与信息架构仍以 GPUI 为基准，视觉不再与 GPUI
逐像素对齐；详见 [`prd/desktop-tauri-figma/design.md`](prd/desktop-tauri-figma/design.md)。

### iced

```powershell
# 仓库根目录
cargo run -p github-fork-sync-iced

# 演示模式 / 指定页面
cargo run -p github-fork-sync-iced -- --fixture
cargo run -p github-fork-sync-iced -- --page tokens

# 应用目录
cd apps/desktop-iced
cargo run
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。iced 端始终使用不透明窗口背景：wgpu 的 Win32 HWND surface 只支持 `Opaque` alpha 模式，无法像 GPUI 那样透出 Mica；亮/暗背景由同一份主题令牌绘制，静态视觉与 GPUI 的 Mica 背景一致，`--opaque-window` 可共用启动脚本但对 iced 端无额外效果。iced 与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json` 与 `tokens.dat`。

iced 端使用 iced 0.14 + wgpu 渲染；筛选/排序、表格布局、检查/同步流程、Token 与菜单数据复用 `gfs-state`（与 egui / Slint / CPUI 同一份状态机），应用层只保留窗口、输入焦点与动画。`apps/desktop-iced/vendor/iced_graphics` 只为字体系统做了裁剪（不再全量加载 Windows Fonts 目录），其余与 iced_graphics 0.14.0 一致，通过根 `Cargo.toml` 的 `[patch.crates-io]` 接入。

### egui

```powershell
# 仓库根目录
cargo run -p github-fork-sync-egui
cargo run -p github-fork-sync-egui -- --fixture --opaque-window

# 应用目录
cd apps/desktop-egui
cargo run
```

参数同上，另支持 `--wgpu`、`--stats`。

### Dioxus Native

```powershell
# 仓库根目录
cargo run -p github-fork-sync-dioxus

# 演示模式（无需 Token，500 行模拟仓库）
cargo run -p github-fork-sync-dioxus -- --fixture --opaque-window

# 指定初始页面、主题与帧统计
cargo run -p github-fork-sync-dioxus -- --page tokens --theme dark --stats

# 应用目录
cd apps/desktop-dioxus
cargo run
```

参数：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`、`--stats`（输出到 `GFS_STATS_PATH`，默认日志目录下的 `dioxus-stats.jsonl`）。

Dioxus 端使用 Dioxus Native + Blitz 原生渲染，不用 WebView、不用 `dx serve/bundle`；默认 `vello-cpu-softbuffer` 后端（低内存）。Blitz 0.3 beta 自带 IME 组合输入链路，中文输入法可用于搜索框/Token 名称；本仓库尚未在实机验收候选框与组合文本，若表现异常以 GPUI 端为准。依赖版本在 `apps/desktop-dioxus/Cargo.toml` 精确锁定。

### Slint

```powershell
# 仓库根目录
cargo run -p github-fork-sync-slint

# 带演示数据与固定主题（截图 / 对比用）
cargo run -p github-fork-sync-slint -- --fixture --opaque-window --theme dark

# 应用目录
cd apps/desktop-slint
cargo run
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`；另支持 `--stats` 记录首帧与帧间隔（输出到 `GFS_STATS_PATH`，默认日志目录下的 `slint-stats.jsonl`）。无 OpenGL 的环境可用软件渲染兜底：

```powershell
$env:SLINT_BACKEND = "winit-software"
cargo run -p github-fork-sync-slint -- --fixture --opaque-window
```

Slint 许可：Slint 库以 `GPL-3.0-only / Royalty-free-2.0 / Software-3.0` 三选一发布，本端按 **GPL-3.0** 使用；应用自身源码仍为 MIT，二进制整体按所选 Slint 许可分发。

### nsh（Windows / Android / iOS / macOS / Linux）

Windows 开发不需要 nsh CLI，直接按 Cargo 启动：

```powershell
# 仓库根目录
cargo run -p multi-nsh -- --fixture --theme dark --page repos

# 应用目录
cd apps/multi-nsh
cargo run -- --fixture
```

参数：`--theme dark|light`、`--fixture`、`--page repos|tokens|settings`。

UI 层基于 **nsh 0.10.1 原生控件 + `nsh-base` 行为组件**，不依赖 `nsh-miuix`，由
`apps/multi-nsh/src/theme.rs` 与 `src/ui/widgets.rs` 构成应用自有的 Nothing-inspired
设计系统（只借鉴设计语言，不使用 Nothing 的商标、Logo 或业务素材）：OLED 纯黑底、
`#181818`/`#232323` widget 层级、冷灰文字、每屏最多一处 `#E5162F` 红色点缀、代码绘制
5×7 点阵数字（未亮点保留）、中文 Light 标题（≥24pt 且不加粗）、26px widget 圆角、
999px 胶囊按钮/分段/输入框、0.5–1px 发丝线，以及「全暗点阵圆盘 + 中心红点」空态。
桌面端为 48px 标题条 + 184/48px 侧栏（<1080px 切底部导航）+ 仓库/详情三栏工作区；
移动端为安全区头部 + 单列布局 + 底部胶囊导航 + 全屏详情。仓库表格是业务数据网格，
用发丝线、自绘复选框与 nsh `list`/`Menu`/`dialog` 组合实现；设置项选择器、确认框与
Toast 使用应用自有样式，全窗口覆盖层宿主保持 `pointer_events(BoxNone)`。
桌面窗口窄于 1080px 时侧栏切换为底部导航，仓库工具栏在表格宽度不足 940px 时把筛选胶囊
折到第二行。

Android / iOS / macOS / Linux 由 nsh CLI 构建与打包（在 `apps/multi-nsh` 目录执行），
CLI 版本需 ≥ 0.10.1，且与 `nsh-core`/`nsh-base`/`nsh-platform-windows` 的 0.10.1 对齐：

```powershell
nsh check                         # Rust + TSX 检查
nsh test                          # 无头测试（cargo test + 测试文件）
nsh run --target android          # 模拟器或已连接设备
nsh package --target android --run
nsh package --target ios          # 需要 macOS + Xcode
nsh package --target macos        # 需要 macOS
nsh package --target linux        # 需要 GTK 4 开发依赖
```

> 注：根 `Cargo.toml` 的 `[patch.crates-io] nsh-core` 指向 `vendor/nsh-core`，只用于修复
> 同 workspace（Dioxus/Blitz 开启 `taffy/flexbox_balance` 时）的 `FlexWrap` 穷尽匹配。
> 官方 nsh CLI 会拒绝指向非 nsh checkout 的 `nsh-core` 路径补丁（报
> `which is in no nsh checkout`）；执行上述 `nsh` CLI 命令前需临时移除该 patch 并执行
> `cargo update -p nsh-core`，跑完后恢复 `Cargo.toml` 与 `Cargo.lock`。纯 Cargo 启动/检查/
> 构建命令不受此限制。

### Flutter（Windows / Android / iOS）

```powershell
cd apps/multi-flutter

# Windows 桌面端（Debug，CMake 会自动构建并复制 gfs_ffi.dll）
flutter run -d windows --dart-entrypoint-args "--fixture --opaque-window --theme dark"

# 启动已构建的 exe
.\build\windows\x64\runner\Release\github-fork-sync-flutter.exe --fixture --theme dark --opaque-window

# Android（Gradle 会按 ABI 交叉编译 Rust 库）
flutter run -d <android-device-id>
flutter run -d <android-device-id> --dart-define=GFS_FIXTURE=true

# iOS：先在 macOS 上生成静态库，再用 Xcode 运行
./scripts/build-ios-rust.sh
```

Flutter 端参数与 GPUI 一致：`--theme`、`--fixture`、`--opaque-window`、`--page`；移动端用 `--dart-define=GFS_FIXTURE/GFS_PAGE/GFS_THEME`。验证用参数 `--screenshot <png>` 与 `--size 1180x760` 会把界面离屏渲染为固定逻辑尺寸的 PNG（不受 DPI/遮挡影响）。

Flutter Windows 与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat` 与日志目录，可交替启动验证互操作。Android/iOS 使用应用沙盒 + `flutter_secure_storage` 中的 32 字节密钥 + AES-256-GCM。

### Compose Multiplatform（Windows / Android）

```powershell
# 先构建 Windows JNI（仓库根目录）
cargo build -p gfs-jni

cd apps/multi-compose
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"

# Windows 桌面端（GPUI 视觉/交互基准）
.\gradlew.bat :composeApp:run --args="--fixture --theme dark"
.\gradlew.bat :composeApp:run --args="--fixture --page tokens"

# 移动端分档预览（同一套代码，<600dp 底栏 / 600–979dp 图标栏 / ≥980dp 桌面三栏）
.\gradlew.bat :composeApp:run --args="--fixture --size 420x800"

# Android：构建 JNI -> APK -> 安装（fixture 模式便于无 Token 验证）
powershell -File scripts/build-android-jni.ps1
.\gradlew.bat :composeApp:assembleDebug
adb install -r composeApp/build/outputs/apk/debug/composeApp-debug.apk
adb shell am start -n ai.githubforksync.compose/.MainActivity --ez fixture true
```

参数与 GPUI 一致：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`；`--size WxH` 仅用于桌面端分档预览。Android 通过 Intent extra `fixture`/`page`/`theme` 传入同等参数。

Compose 端视觉基准为 **Salt Player for Windows / Android 的界面语言**（用户确认），组件库使用 **SaltUI 3.1.0**：全高侧栏、白色内容区、彩色导航图标、独立指标卡、胶囊按钮与底部悬浮状态栏；移动端为大标题 + 2×2 指标卡 + 胶囊筛选 + 白色列表。SaltUI 以 Apache-2.0 许可使用。

Compose Windows 与 GPUI 共用 `%APPDATA%\github-fork-sync` 下的设置、DPAPI Token 与日志；Android 使用应用沙盒目录 + Android Keystore 包裹的 32 字节 AES-256 密钥（`gfs-vault` 注入密钥路径）。

### Compose Multiplatform 移动端（mobile-cmp，Android + 桌面预览）

```powershell
# 仓库根目录：构建桌面 JNI（桌面单测加载 gfs_jni.dll）
powershell -NoProfile -ExecutionPolicy Bypass -File apps/mobile-cmp/scripts/build-desktop-jni.ps1

cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"

# 桌面 420×900 移动布局预览（仅用于视觉验收，不是发布目标）
.\gradlew.bat :composeApp:run --args="--fixture --theme light --page repos --size 420x900"
.\gradlew.bat :composeApp:run --args="--fixture --theme dark --page tokens --size 420x900"

# Android：构建 arm64-v8a / x86_64 JNI -> Debug APK -> 安装
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-android-jni.ps1
.\gradlew.bat :composeApp:assembleDebug
adb install -r composeApp/build/outputs/apk/debug/composeApp-debug.apk
adb shell am start -n ai.githubforksync.mobile.debug/ai.githubforksync.mobile.MainActivity --ez fixture true
```

参数：Intent extras `fixture` / `page` / `theme` / `frameStats`（`--ez fixture true`、`--es page tokens`、`--es theme dark`）；桌面预览支持 `--fixture --theme --page --size WxH --list-preview`。`frameStats` 仅供 `scripts/perf-check.ps1` 采集帧耗时。

`apps/mobile-cmp` 技术栈固定为 Compose Multiplatform + **Miuix**（无其他 UI 框架/第三方组件库）：全部页面与组件使用 Miuix 原生实现，包括 `GlassTopAppBar`（OS4 玻璃顶栏 + 渐进模糊大标题）、`GlassNavigationBar`（OS4 胶囊底栏）、`GlassIconButton`、`OverlayBottomSheet`、`OverlayDialog`、`OverlayDropdownPreference`、`SwitchPreference`、`ArrowPreference` 与 Miuix `Scaffold`/`Card`/`Button`/`TextField`/`PullToRefresh`；图标统一使用 Miuix 图标库（`miuix-icons-symbol` 变量符号，28dp 画布，与设置项图标同源）；三页通过 `HorizontalPager` 支持左右滑动切换（Miuix 弹簧动画），设置页包含主题设置子页（系统主题色、主题颜色 20 项含自定义 6 位十六进制颜色输入、调色风格 9 项、深色主题 跟随系统/总是开启/总是关闭、纯黑背景、底栏切换触感）和关于子页；暗色页面底与卡片面按 `#101010` / 纯黑 `#000000` 处理；新增外观偏好通过本地 `UiPrefs` 持久化（Android SharedPreferences / 桌面 Preferences），主题模式、字号与并发仍由 Rust 状态机持久化。业务状态继续由 Rust `gfs-bridge` 提供，`gfs-jni` 新增 `ai.githubforksync.mobile.core.NativeBridge` 导出别名，不影响 `multi-compose`。

Android 使用独立包名 `ai.githubforksync.mobile`（Debug 为 `.debug` 后缀）、应用沙盒 + Android Keystore 包裹的 32 字节 AES-256 密钥；与 `multi-compose` 可共存安装，不读取桌面 `%APPDATA%` 数据。

### React Native（Android / iOS）

```powershell
cd apps/mobile-rn
npm ci

# 终端 1：Metro（调试构建需要）
npm start

# 终端 2：安装并启动 Android 调试版
npm run android
```

Release / fixture 验证（Gradle 会自动交叉编译 `crates/gfs-ffi` 并打包静态库）：

```powershell
cd apps/mobile-rn/android
$env:JAVA_HOME = "C:\path\to\jdk-17"   # Gradle 插件要求 JDK 17
.\gradlew.bat assembleRelease
# 产物：apps/mobile-rn/android/app/build/outputs/apk/release/app-release.apk

adb install -r app\build\outputs\apk\release\app-release.apk
adb shell am start -n ai.githubforksync.rn/.MainActivity --ez fixture true --es theme dark --es page repos
```

启动参数通过 Android Intent extras / iOS 启动参数提供：`--fixture`、`--theme dark|light`、`--page repos|tokens|settings`。
`--theme` 只影响本次运行，与 GPUI 一致。

iOS（macOS）：

```bash
cd apps/mobile-rn
./scripts/build-ios-rust.sh
cd ios
pod install
# 打开 GitHubForkSync.xcworkspace 运行
```

RN 端业务逻辑全部来自 Rust `gfs-state`（经 `gfs-ffi` 的新 C ABI）；JS 只存快照与渲染。
Android 使用应用沙盒 + Android Keystore AES-GCM 密钥；iOS 使用 Keychain 密钥；不读取桌面
`%APPDATA%` 数据。

## 编译与检查

```powershell
# Rust
cargo fmt --check
cargo clippy --workspace --all-targets
cargo clippy -p multi-nsh --all-targets
cargo test --workspace
cargo test -p multi-nsh
cargo build
cargo build -p github-fork-sync-dioxus
cargo build -p github-fork-sync-cpui
cargo build -p github-fork-sync-rune
cargo build -p github-fork-sync-mirui
cargo build -p github-fork-sync-iced
cargo build -p github-fork-sync-egui
cargo build -p github-fork-sync-slint
cargo build -p github-fork-sync-tauri
cargo build -p multi-nsh

# Tauri 前端
cd apps/desktop-tauri
pnpm run typecheck
pnpm run build

# Flutter
cd apps/multi-flutter
flutter analyze
dart format --output=none --set-exit-if-changed .
flutter test

# Compose Multiplatform
cd apps/multi-compose
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
.\gradlew.bat :composeApp:desktopTest
.\gradlew.bat :composeApp:assembleDebug

# Compose Multiplatform 移动端（mobile-cmp）
cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-desktop-jni.ps1
.\gradlew.bat :composeApp:desktopTest
.\gradlew.bat :composeApp:lintDebug
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/parity-check.ps1

# React Native
cd apps/mobile-rn
npm run typecheck
npm run lint
npm test
```

`flutter test` 中的桌面冒烟测试会加载 `../../target/debug/gfs_ffi.dll`，运行前请先执行：

```powershell
cargo build -p gfs-ffi
```

## 构建（生产）

```powershell
# GPUI（默认）
cargo build --release
# 产物：target/release/github-fork-sync.exe

# CPUI
cargo build -p github-fork-sync-cpui --release
# 产物：target/release/github-fork-sync-cpui.exe

# Rune
cargo build -p github-fork-sync-rune --release
# 产物：target/release/github-fork-sync-rune.exe

# mirui
cargo build -p github-fork-sync-mirui --release
# 产物：target/release/github-fork-sync-mirui.exe

# nsh（Windows）
cargo build -p multi-nsh --release
# 产物：target/release/github-fork-sync-nsh.exe

# nsh（Android）
cd apps/multi-nsh
nsh package --target android
# 产物：apps/multi-nsh/.nsh/out/github-fork-sync-nsh.apk

# iced
cargo build -p github-fork-sync-iced --release
# 产物：target/release/github-fork-sync-iced.exe

# Tauri（先构建前端，再带 custom-protocol 编译）
cd apps/desktop-tauri
pnpm install
pnpm build
cd ..\..
cargo build --release -p github-fork-sync-tauri --features custom-protocol
# 产物：target/release/github-fork-sync-tauri.exe（需要系统 WebView2）
# 也可使用：cd apps/desktop-tauri && pnpm tauri build

# egui
cargo build -p github-fork-sync-egui --release
# 产物：target/release/github-fork-sync-egui.exe

# Dioxus
cargo build -p github-fork-sync-dioxus --release
# 产物：target/release/github-fork-sync-dioxus.exe

# Slint
cargo build -p github-fork-sync-slint --release
# 产物：target/release/github-fork-sync-slint.exe

# Flutter Windows（Release；POST_BUILD 会构建并复制 gfs_ffi.dll）
cd apps/multi-flutter
flutter build windows --release
# 产物目录：build/windows/x64/runner/Release/
#   github-fork-sync-flutter.exe
#   gfs_ffi.dll
#   flutter_windows.dll / data/ / 插件 dll

# Flutter Android
flutter build apk --release
# 产物：build/app/outputs/flutter-apk/app-release.apk

# Compose Multiplatform Windows（Jpackage 可分发目录）
cd apps/multi-compose
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -File scripts/build-desktop-jni.ps1
.\gradlew.bat :composeApp:createDistributable
# 产物：composeApp/build/compose/binaries/main/app/GitHubForkSync/GitHubForkSync.exe

# Compose Android（先执行 scripts/build-android-jni.ps1）
.\gradlew.bat :composeApp:assembleRelease
# 产物：composeApp/build/outputs/apk/release/composeApp-release-unsigned.apk

# Compose Multiplatform 移动端 Android（APK + AAB + SHA-256 + build-info）
cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Build
# 产物：apps/mobile-cmp/dist/github-fork-sync-mobile-<version>-android.apk / .aab / .sha256 / build-info.json

# React Native Android（Gradle 自动构建 Rust 静态库）
cd apps/mobile-rn/android
$env:JAVA_HOME = "C:\path\to\jdk-17"
.\gradlew.bat assembleRelease
# 产物：apps/mobile-rn/android/app/build/outputs/apk/release/app-release.apk
```

快速验证 Rust 发布行为可用 `cargo build --profile quick`（未 strip）。

## CI 与发布

GitHub Actions 工作流位于 `.github/workflows/`：

- `ci.yml`：`push` / `pull_request` 到 `main`、`master` 时运行；同一 ref 的新推送会取消上一轮。
- `release.yml`：默认发布，只发 GPUI 桌面端。推送 `v*` tag 时创建正式 Release；也支持在 Actions 页手动运行，`dry_run` 默认 `true`（只构建并上传 workflow artifact，不创建 GitHub Release）。
- `release-preview.yml`：其他 UI 端的单端预览发布，只能在 Actions 页手动运行：选择 `app`（`cpui` / `rune` / … / `all`），`dry_run` 默认 `true`，取消勾选后创建 `<app>-v<version>` 预发布。
- `mobile-cmp-release.yml`：mobile-cmp 专用发布流水线。`main` 分支修改 `apps/mobile-cmp/**` 或 Rust 桥后自动构建 Beta 预发布（`mobile-cmp-v<version>-beta.<run_number>`）；推送 `mobile-cmp-v<version>` tag 或手动选择 `stable` 发布正式版（要求 `MOBILE_CMP_KEYSTORE_*` secrets）；`dry_run` 默认 `true`。

### CI 检查项

| Job | Runner | 内容 |
|---|---|---|
| `fmt` | ubuntu | `cargo fmt --all --check` |
| `tauri-frontend` | ubuntu | `pnpm install --frozen-lockfile` / `typecheck` / `build` |
| `rust` | windows | `cargo clippy --workspace --all-targets --locked`、`cargo test --workspace --locked`、`cargo build --workspace --locked`（覆盖 9 个 Rust 桌面端） |
| `flutter` | windows | 构建 `gfs-ffi`、`flutter analyze --no-fatal-infos --no-fatal-warnings`（error 阻断）、`dart format --set-exit-if-changed`、`flutter test` |
| `compose` | windows | JDK 25 + Android SDK 37.1，`desktopTest`、`assembleDebug` |
| `mobile-cmp` | windows | JDK 25 + Android SDK 37.2，`build-desktop-jni.ps1`、`desktopTest`、`lintDebug`、`assembleDebug` |
| `rn` | ubuntu | `npm ci`、`typecheck`、`lint`、`test` |

`release.yml`（默认发布）会先复用 `ci.yml` 全量检查，CI 不绿不会进入构建和发布。`release-preview.yml` 不重跑全量 CI：`main` 的 push 已跑过门禁，预览只验证目标端能编译、能打包。

### 发布流程（默认 GPUI）

默认渠道只发布 GPUI 桌面端。版本以根 `Cargo.toml` 的 `[workspace.package].version` 为准；tag 名必须等于 `v<version>`：

```powershell
# 例如版本为 0.3.0
git tag v0.3.0
git push origin v0.3.0
```

推送 tag 后，工作流先跑全量 CI，再构建 GPUI exe，最后由 `publish` 作业生成 `SHA256SUMS` 并创建 GitHub Release。重复推送同一 tag 时通过 `gh release upload --clobber` 幂等更新。

注意：tag 指向的提交必须已包含 `.github/workflows/`；首次发布前先把工作流提交推送到远端，再打 tag。

### 其他端预览发布

其余 UI 端不随默认版本发布，按需单独出包：

1. Actions → `release-preview` → Run workflow；
2. `app` 选择 `cpui` / `rune` / `nsh` / `iced` / `egui` / `dioxus` / `slint` / `tauri` / `flutter` / `compose` / `rn`，或 `all`（除 GPUI 外的全部端）；
3. 先保留 `dry_run` 跑一遍确认 artifact 正常；要真正发版时取消勾选 `dry_run`。

| 选择 | tag | Release |
|---|---|---|
| 单个端（如 `cpui`） | `cpui-v<version>` | 预发布，只含该端产物 |
| `all` | `preview-v<version>` | 预发布，含除 GPUI 外全部端产物 |

预览 Release 固定标记为 prerelease，因此仓库 Latest 始终是默认的 GPUI 正式版。版本号与默认发布共用 `[workspace.package].version`，不单独维护各端版本。同一版本重复发布会覆盖已有资产（`gh release upload --clobber`），但 Release 的 tag 仍指向首次创建时的提交；需要重建时先删除该 Release 再重发。

### Release 产物（默认 GPUI + 其他端预览）

版本号取 tag（如 `0.3.0`）。“渠道”列说明该资产出现在哪个 Release：

| UI 端 | 渠道（Release tag） | Release 资产 |
|---|---|---|
| GPUI（默认） | `v<version>` 正式版 | `github-fork-sync-<version>-windows-x64.exe` |
| CPUI | `cpui-v<version>` 预发布 | `github-fork-sync-cpui-<version>-windows-x64.exe` |
| Rune | `rune-v<version>` 预发布 | `github-fork-sync-rune-<version>-windows-x64.exe` |
| nsh | `nsh-v<version>` 预发布 | `github-fork-sync-nsh-<version>-windows-x64.exe`、`github-fork-sync-nsh-<version>-android.apk` |
| iced | `iced-v<version>` 预发布 | `github-fork-sync-iced-<version>-windows-x64.exe` |
| egui | `egui-v<version>` 预发布 | `github-fork-sync-egui-<version>-windows-x64.exe` |
| Dioxus | `dioxus-v<version>` 预发布 | `github-fork-sync-dioxus-<version>-windows-x64.exe` |
| Slint | `slint-v<version>` 预发布 | `github-fork-sync-slint-<version>-windows-x64.exe` |
| Tauri | `tauri-v<version>` 预发布 | `github-fork-sync-tauri-<version>-windows-x64.exe` |
| Flutter | `flutter-v<version>` 预发布 | `github-fork-sync-flutter-<version>-windows-x64.zip`、`github-fork-sync-flutter-<version>-android.apk` |
| Compose | `compose-v<version>` 预发布 | `github-fork-sync-compose-<version>-windows-x64.zip`、`github-fork-sync-compose-<version>-android.apk` |
| Compose 移动端（mobile-cmp） | `mobile-cmp-v<version>` 正式版 / `mobile-cmp-v<version>-beta.<run>` 预发布 | `github-fork-sync-mobile-<version>-android.apk`、`.aab`、`.sha256`、`build-info.json` |
| React Native | `rn-v<version>` 预发布 | `github-fork-sync-rn-<version>-android.apk` |

Windows 的 Flutter / Compose 产物是目录压缩包：解压后分别运行 `github-fork-sync-flutter.exe` / `GitHubForkSync.exe`；Flutter 包内已带 `gfs_ffi.dll`，Compose 包内已带 `gfs_jni.dll`。

### 签名与校验

- Windows exe 未做代码签名，首次运行可能出现 SmartScreen「未知发布者」提示。
- Android APK 统一使用仓库内公开的 `apps/mobile-rn/android/app/debug.keystore`：Flutter / Compose / nsh 在 CI 中先 zipalign 再 apksigner 重签，RN 构建本身即使用该 keystore。四个 APK 可跨版本覆盖安装，但该密钥公开，仅用于安装验证；正式分发需替换为自己的 release keystore。
- 下载 `SHA256SUMS` 后可校验完整性：

```powershell
# Windows
Get-FileHash .\github-fork-sync-0.3.0-windows-x64.exe -Algorithm SHA256
```

```bash
# Linux / macOS
sha256sum -c SHA256SUMS
```

iOS 需要 macOS + Xcode（Flutter / RN / nsh 三端），本轮未纳入 CI/Release；Compose iOS 配置存在但同样未验证。

## 数据位置

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`（Windows）；移动端为沙盒内 AES-GCM 文件
- React Native：Android `filesDir/github-fork-sync/{settings.json,tokens.dat,logs}`；iOS Application Support 同结构。
  数据密钥由 Android Keystore / iOS Keychain 保护，不进入 JS。
- nsh：Windows 与 GPUI 共用以上路径；Android 使用沙盒内 `files/nsh/com.githubforksync.nsh/`
  （`settings.json`、`tokens.dat`、`tokens.key`、`logs`），32 字节 AES 数据密钥由 Android Keystore
  主密钥加密后写入 `tokens.key`，主密钥本身不出 Keystore。
- 支持 `GFS_CONFIG_DIR` / `GFS_LOG_DIR` 覆盖目录
- Compose Windows 与 GPUI 共用以上设置/Token/日志；Compose Android 使用沙盒目录与 Android Keystore 密钥
- mobile-cmp：Android 使用独立应用沙盒 `files/github-fork-sync/{settings.json,tokens.dat,logs}`，32 字节 AES 数据密钥由 Android Keystore 的 AES-GCM 主密钥包裹后存入 SharedPreferences；与 `ai.githubforksync.compose` 数据互不影响

## 已知差异与边界

各端功能集合与 GPUI 基准一致，以下差异来自框架或平台限制：

- 窗口能力：GPUI 使用原生命中测试，支持 Windows 11 贴靠布局；Tauri / CPUI 使用自绘标题栏，无法复现贴靠布局浮出。
- Mica：iced 的 wgpu Win32 surface 仅支持 Opaque，始终不透明；Compose 通过 Win32/DWM 实现 Mica 与圆角，Windows 11 Snap Layouts 尚未复现；CPUI 与 nsh 使用不透明 `window-bg`（与 GPUI 实际渲染一致）。
- 字体：CPUI 无 `tnum` 特性；iced 使用裁剪版 `iced_graphics`，只加载界面用到的系统字体。
- 输入法：Dioxus Native 的 IME 组合输入链路尚未在实机验收，异常时以 GPUI 为准；CPUI 走系统输入法接口。
- 移动端：RN 不恢复桌面 `start_page`，使用独立应用沙盒与 Keystore/Keychain 密钥；Compose iOS 本轮未完成运行验证；RN iOS 需 macOS + Xcode + CocoaPods。
- mobile-cmp：Android 为发布目标、桌面仅作 420×900 预览；iOS 源码结构保留但需 macOS/Xcode，本轮未构建验证；不提供桌面列拖拽/悬停 Tooltip/快捷键，字段排序、显隐、列顺序、自动宽度与全宽全部映射为触控操作。
- 平台依赖：`gfs-vault` / `gfs-platform` 直接调用 Windows API，新增非 Windows 端时需按 target 门控或抽出平台接口。
- 外部链接：GPUI 端可选择本机注册表登记的浏览器打开仓库地址、主页与文档（右键链接临时选择，或在设置页「外部链接」里设默认），选择写入共享 `settings.json` 的 `open_browser`；其余端当前仍使用系统默认浏览器。
- 补丁维护：`vendor/cpui` 与 `apps/desktop-iced/vendor/iced_graphics` 是定向补丁，升级对应框架时必须重新应用并重跑视觉矩阵；`vendor/nsh-core` 为 `FlexWrap` 匹配补通配兜底，避免 taffy 0.16.1 的 `flexbox_balance` 变体在 workspace 构建时导致 nsh 编译失败（nsh 不使用该能力），升级 nsh 时同样需重新应用。
- nsh：Windows 端使用 Win32 + Direct2D/DirectWrite 与 nsh 自绘标题栏，原生 46×32 caption 提供 Windows 11 贴靠布局；窗口始终使用不透明 `window-bg`（GPUI 的 Mica 被主题背景覆盖，两端亮/暗背景逐像素一致），`--opaque-window` 可共用启动脚本但对 nsh 无额外效果。表格列宽拖拽与列顺序拖拽均已实现，图标悬停动效与 GPUI 一致。Android 使用移动端布局（安全区顶栏、底部导航、单列仓库列表、全屏详情）与 Android Keystore 保护的 Token 存储；iOS 需 macOS + Xcode，本轮未构建验证。
- Rune：自绘标题栏使用 `Titlebar::new(60).controls(false)` 并按「空气感玻璃」重排（透明标题栏、悬浮玻璃侧栏、26pt 内容卡片、主题蓝主操作与中性 surface-2 选中胶囊），保留系统缩放边缘、Aero Snap、Alt+Space 与右键系统菜单；通过 Win32 子类化把最大化按钮命中为 `HTMAXBUTTON`（右侧 inset 54 = 右边距 12 + 关闭 36 + 间距 6），Windows 11 Snap Layouts 浮出与最大化/还原点击均可用。滚轮显式对齐 GPUI 的 100px/格、Chromium 曲线与 6–12 帧（175% DPI 下单格约少 1 帧）；滚动条轨道空白单击翻页，列换位显示插入线。文本使用 DirectWrite 模式，系统字体栈为 Segoe UI Variable / Microsoft YaHei UI。
- Tauri：使用最新稳定版 Tauri 2.13.1 / tauri-build 2.8.1 / CLI 2.13.1；界面采用受 Figma 设计语言启发的「画布 + 检查器」视觉体系（画布带、选框、尺寸标签、多人光标、产品图标块、UI3 分段、黑色胶囊主按钮、铺满画布页；只借鉴色彩、字体、圆角与排版语言，不使用 Figma 商标、Logo 或业务素材），视觉不再与 GPUI 逐像素对齐；功能、快捷键与信息架构仍与 GPUI 基准一致。
- mirui：使用 crates.io 最新版 mirui 0.64.0（WGPU 保留式渲染，无 WebView）；窗口最小 980×640，内嵌 Geist / MiSans MIRX 字体；字号缩放为 100% / 110% / 125%，行高与指标带等比缩放，列宽保持像素宽度（窄窗口通过横向滚动查看其余列）；`--opaque-window` 可共用启动脚本；Apple 皮肤以空气渐变网格、悬浮玻璃与 26px 圆角近似背景模糊材质，Default / Nothing 为不透明表面；Figma 皮肤按共享色板/圆角/排版通用渲染。
- CI / Release：当前只构建 Windows 桌面与 Android APK；iOS 需 macOS + Xcode，未纳入本轮流水线，手动构建方式见上文「启动」「编译与检查」「构建（生产）」章节。
- 签名：Windows 产物未做代码签名；Android APK 使用仓库内公开 debug keystore 签名，仅用于安装验证，正式分发需替换 release keystore。

## 验证脚本

Flutter 端脚本位于 `apps/multi-flutter/scripts/`：

```powershell
# 离屏截图（固定逻辑尺寸，自动隔离 APPDATA/LOCALAPPDATA）
powershell -File scripts/screenshot-scenario.ps1 -Name repos-dark -Size 1180x760 -Page repos -Theme dark
powershell -File scripts/screenshot-scenario.ps1 -Name mobile-dark -Size 390x844 -Page repos -Theme dark

# 与基准截图比较（输出差异百分比与热力图）
powershell -File scripts/compare-screenshots.ps1 -Reference <png> -Candidate <png> -OutFile <diff.png>

# 启动/内存（5s/10s Working Set、Private Bytes）
powershell -File scripts/measure-performance.ps1 `
  -ProcessPath .\build\windows\x64\runner\Release\github-fork-sync-flutter.exe `
  -AppName flutter-release

# 输入到可见重绘延迟（hover 像素变化轮询）
powershell -File scripts/measure-input-latency.ps1 `
  -ProcessPath .\build\windows\x64\runner\Release\github-fork-sync-flutter.exe `
  -AppName flutter
```

mobile-cmp 端脚本位于 `apps/mobile-cmp/scripts/`：

```powershell
# 发版构建（版本 bump / 单测 / Lint / JNI / APK+AAB / 签名校验 / SHA-256）
cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Build

# 常态化对标校验，输出 dist/mobile-cmp-report.md
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/parity-check.ps1

# Android 滚动帧耗时采样（需先 adb install release/debug APK，输出 dist/frame-stats.json）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/perf-check.ps1
```

发布、灰度与回滚步骤见 [`prd/mobile-cmp/release.md`](prd/mobile-cmp/release.md)，验收与性能记录见 [`prd/mobile-cmp/verification.md`](prd/mobile-cmp/verification.md)。

Compose 端脚本位于 `apps/multi-compose/scripts/`：

```powershell
# 捕获可见窗口（本地验证）
powershell -File apps/multi-compose/scripts/capture-window.ps1 -ProcessName java -OutFile .screenshots/verify-compose/desktop.png

# 右键/点击模拟
powershell -File apps/multi-compose/scripts/click-window.ps1 -ProcessName java -X 308 -Y 469 -Button right

# Android JNI 构建
powershell -File apps/multi-compose/scripts/build-android-jni.ps1
```

截图与性能证据只写入已被忽略的 `.screenshots/`。

Dioxus 端脚本位于 `apps/desktop-dioxus/scripts/`，可用 `capture-window.ps1`、`compare-screenshots.ps1`、`measure-performance.ps1` 与 `ui-drive.ps1` 做同样的截图/性能/交互验证。CPUI 端脚本位于 `apps/desktop-cpui/scripts/`（`capture-window.ps1`、`measure-performance.ps1`、`click-relative.ps1`）。

其余桌面端同样带有 `scripts/` 验证脚本：

- `apps/desktop-gpui/scripts/`：`capture-window.ps1`、`make-icon.ps1`
- `apps/desktop-iced/scripts/`：`capture-window.ps1`、`make-icon.ps1`
- `apps/desktop-egui/scripts/`：`capture-window.ps1`、`compare-screenshots.ps1`、`measure-performance.ps1`、`ui-drive.ps1`
- `apps/desktop-slint/scripts/`：`capture-matrix.ps1`、`capture-window.ps1`、`compare-screenshots.ps1`、`measure-frames.ps1`、`measure-performance.ps1`、`ui-drive.ps1`
- `apps/desktop-tauri/scripts/`：`capture-window.ps1`、`visual-diff.ps1`、`bench.ps1`、`ui-click.py`、`send-keys.py`、`gen-icons.mjs`
- `apps/desktop-rune/scripts/`：`capture-window.ps1`、`compare-screenshots.ps1`、`measure-performance.ps1`（另有 `--snap`/`--tree` 无头截图与元素树）

Rune 端脚本位于 `apps/desktop-rune/scripts/`，并提供无头截图/元素树与脚本输入：

```powershell
# 真实窗口（DPI-aware PrintWindow）
Start-Process target\quick\github-fork-sync-rune.exe -ArgumentList '--fixture','--opaque-window','--theme','dark'
powershell -File apps/desktop-rune/scripts/capture-window.ps1 -ProcessName github-fork-sync-rune -Out .screenshots/rune-dark.png

# 无头截图 + 元素树（需先执行 cargo build -p github-fork-sync-rune --features rune-tooling；
# 该特性打开 --snap/--tree/--script，生产构建默认不带）
cargo build -p github-fork-sync-rune --features rune-tooling
target\debug\github-fork-sync-rune.exe --fixture --opaque-window --theme light `
  --snap .screenshots/rune-repos.png --tree .screenshots/rune-repos.json `
  --size 1180x760 --scale 1.5 --at 0.5 --settle

# 启动/内存
powershell -File apps/desktop-rune/scripts/measure-performance.ps1 `
  -ProcessPath (Resolve-Path target\quick\github-fork-sync-rune.exe) `
  -AppName rune-quick `
  -OutFile .screenshots/perf-rune-quick.json

# 两张截图的差异百分比
powershell -File apps/desktop-rune/scripts/compare-screenshots.ps1 `
  -Reference .screenshots/gpui.png -Candidate .screenshots/rune.png -OutFile .screenshots/diff.png
```

React Native 端脚本位于 `apps/mobile-rn/scripts/`：

```powershell
# 通过 adb 启动 fixture 并截图（输出到 .screenshots/verify-rn/）
powershell -File scripts/capture-screenshots.ps1 -Name repos-dark -Theme dark -Page repos

# 冷启动 / PSS / 帧统计（需已安装 release APK 与 connected emulator）
powershell -File scripts/measure-performance.ps1
```

## 目录结构

```
.github/workflows/   GitHub Actions：ci.yml（推送/PR 检查）、release.yml（tag 默认发布 GPUI）、
                     release-preview.yml（手动发布其他端预览）
crates/             后端逻辑（gfs- 前缀 crate）
  gfs-model         领域模型与展示格式化
  gfs-github        GitHub REST API 客户端
  gfs-runtime       异步任务编排与事件通道
  gfs-settings      配置持久化与文件日志
  gfs-vault         Token 存储（Windows DPAPI / 移动端 AES-GCM）
  gfs-platform      Windows 平台能力探测
  gfs-fixture       演示数据（--fixture 模式）
  gfs-session       跨端状态机、菜单模型与表格视图数据（GPUI / Tauri 共用）
  gfs-state         与 UI 无关的应用状态机（egui / Dioxus / iced / Slint / CPUI / Rune / Flutter，
                    Compose 与 RN 分别经 gfs-bridge / gfs-ffi 复用）
  gfs-ffi           Flutter / React Native 桥接层（flutter_rust_bridge + C ABI）
  gfs-bridge        Compose 多端的 JSON 快照/命令桥（复用 gfs-state）
  gfs-jni           gfs-bridge 的 JNI 导出（Desktop JVM / Android）
apps/               前端 UI 应用
  desktop-gpui/       GPUI 桌面端（功能/视觉基准）
  desktop-iced/       iced 桌面端（iced 0.14 + wgpu，复用 gfs-* 后端）
    vendor/iced_graphics/  字体系统裁剪补丁（通过 [patch.crates-io] 接入）
  desktop-tauri/      Tauri 桌面端（React 前端 + src-tauri 壳）
  desktop-egui/       egui 桌面端
  desktop-dioxus/     Dioxus Native 桌面端
  desktop-slint/      Slint 桌面端
  desktop-cpui/       CPUI 桌面端（CPU 立即模式，自绘 GPUI 等价控件）
  desktop-rune/       Rune 桌面端（Rune dev 提交，自绘 GPU/IME/标题栏）
  desktop-mirui/      mirui 桌面端（mirui 0.64.0 + WGPU，保留式 ECS UI，内嵌 Geist/MiSans MIRX 字体）
  multi-flutter/      Flutter 多端（Windows / Android / iOS）
    lib/src/ui/desktop/   桌面三栏：标题栏、导航、表格、详情、页面
    lib/src/ui/tablet/    平板双栏
    lib/src/ui/shell|repos|tokens|settings/  手机底栏布局与页面
    lib/src/ui/widgets/   共享设计系统组件
    windows/              Windows runner + DWM 外观通道
    android/ ios/         移动端工程（Gradle / Xcode）
  multi-compose/      Compose Multiplatform 多端（Windows / Android / iOS 配置）
    composeApp/src/commonMain/  设计令牌、桌面三栏、移动分档、共享页面
    composeApp/src/desktopMain/ 窗口/JNA/系统字体
    composeApp/src/androidMain/ MainActivity、Android Keystore、JNI 加载
    scripts/                    JNI 构建、截图、点击模拟

  mobile-rn/          React Native 移动端（Android / iOS，同步 TurboModule + Rust C ABI）
    src/                应用外壳、仓库/令牌/设置页、主题、store/controller
    android/ ios/       原生 TurboModule 与 Rust 静态库构建
    specs/ scripts/     codegen 规格、交叉编译/截图/性能脚本
  multi-nsh/          nsh 多端（Native Shell 0.10.1，纯 Rust root，自建 Nothing-inspired 设计系统）
    src/                状态桥接、主题令牌、Keystore、桌面/移动页面与自绘控件
    resources/          应用图标
vendor/             第三方源码定向补丁（egui_glow 0.38、CPUI 0.1.4、gpu-allocator 0.28、nsh-core 0.10.1）
prd/                需求与设计文档
  architecture-refactor/ 架构优化与结构梳理的需求与设计
  layout-parity/         非 GPUI 端布局对齐与框架特性补齐的需求与设计
  github-fork-sync-desktop/ 早期需求与设计（冻结档案，不回改）
  desktop-slint-parity/  Slint 桌面端的需求与设计
  desktop-iced/          iced 桌面端的需求、设计与验证记录
  desktop-egui-parity/   egui 桌面端的需求与设计
  desktop-dioxus-parity/ Dioxus 桌面端的需求与设计
  desktop-cpui-parity/   CPUI 桌面端的需求、设计与验证记录
  desktop-rune-parity/   Rune 桌面端的需求、设计与验收记录
  desktop-mirui/         mirui 桌面端的需求、设计、执行计划与验证记录
  tauri-desktop/         Tauri 桌面端的需求与设计
  desktop-tauri-figma/   Tauri 桌面端最新 Tauri + Figma-inspired 界面重设计的需求、设计与验证记录
  multi-flutter-parity/  Flutter 多端的需求、设计与验证记录
  multi-compose/         Compose 多端的需求、设计与验证记录
  mobile-rn-parity/      React Native 移动端的需求、设计与验证记录
  multi-nsh/             nsh 多端早期需求与设计（nsh 0.8.1 历史记录）
  multi-nsh-miuix/       nsh 0.9 + nsh-miuix 升级的需求、设计与验收记录（历史）
  multi-nsh-nothing/     nsh 0.10.1 + Nothing-inspired 界面重设计的需求、设计与验证记录
```

结构约定见 [`AGENTS.md`](AGENTS.md)：后端逻辑一律放 `crates/`（`gfs-` 前缀），前端应用一律放 `apps/<app-name>/`，新增端复用 `crates/`，不要复制后端代码。
