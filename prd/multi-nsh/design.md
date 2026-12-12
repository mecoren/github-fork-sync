> 2026-12-12 起，`apps/multi-nsh` 已升级到 **nsh 0.9.0 + nsh-miuix 0.1.5**，UI 全面改用 miuix 组件，视觉基准由 GPUI 像素对齐改为 miuix / HyperOS 设计规范。当前版本的验收口径见 `prd/multi-nsh-miuix/`，本文件中关于 0.8.1 / GPUI 视觉对等的描述仅作历史记录。

# 设计：multi-nsh

## 1. 目录与依赖

```
apps/multi-nsh/
  Cargo.toml        package `multi-nsh`，bin `github-fork-sync-nsh`
  nsh.json          nsh CLI 的 root / app id
  resources/theme.json   与 GPUI 端逐字节一致
  resources/icons/*.svg  GPUI Kit 0.11 的 Lucide 图标
  src/
    lib.rs          App root、窗口属性、页面切换、覆盖层
    main.rs         Windows 下 run_app；其他平台由 nsh CLI 构建
    store.rs        gfs-state 与 nsh signals 的桥
    secure.rs       平台数据目录；Android Keystore 包裹 AES 数据密钥
    theme.rs        主题/色板/滚动条主题 + 单元测试
    icons.rs        SVG 图标
    ui/             titlebar/nav/metrics/statusbar/repo_page/repo_table/details/
                    mobile/repo_mobile/tokens_page/settings_page/dialogs/toasts/
                    table_menu/widgets
```

后端只依赖 `crates/gfs-*`：`gfs-state` 是唯一状态机；`gfs-settings` / `gfs-vault` /
`gfs-runtime` / `gfs-model` / `gfs-fixture` / `gfs-platform` 直接复用。无 FFI/JNI 桥。

## 2. 状态与响应式

- `Store` 持有 `AppState`、`revision: Signal<u64>` 与 UI-only signals（页面、主题、字号、搜索焦点、
  Token 表单、拖动状态）。
- 每次状态机变更后 `after()` 执行 `Effect`（复制、打开 URL、聚焦搜索、列宽 fit），并把 `revision+1`。
- 小区域用 `dynamic` 读 revision 重建（工具栏、导航、指标、详情、覆盖层）；表格行用绑定 + `virtual_list`
  只更新可见行，避免每次输入重建 500 行。
- 主题/字号/页面切换由根 `dynamic` 重建整页；标题栏输入框不随 revision 重建，保证焦点/光标稳定。

## 3. 视觉

- `theme.json` -> `Palette`；颜色含 `rgb(... / a)` 与十六进制；`surface = window-bg over layer`。
- 布局常量全部来自 `gfs_state::layout`；字号乘 `settings.font_scale`，几何常量不缩放。
- 滚动条通过 `nsh_base::set_scrollbar_theme` 配置为 10px 轨道、4px 滑块（悬停 6px）、常显、17px 最小长度。
- 标题栏：`TitleBarStyle::Hidden`，`TitleBarOptions.height = 32`，原生 caption 占右侧 46×32×3；
  主题按钮紧邻其左。
- 页面入场：`AnimatedValue` 0→1，160ms；opacity 0.4→1，translateY 6→0。
- 详情宽度：状态机 + 信号 + 16ms 定时器，200ms ease-out；拖动时立即跟手。

## 4. 关键交互

- nsh 的父级 mouse move/up/press 监听会截获子级命中，因此拖动不挂在整张卡片上：
  分栏/列宽拖动在按下后显示全尺寸 capture 覆盖层，由覆盖层接收 move/up。
- 覆盖层（对话框、Token 菜单、表格菜单）使用“背景层负责关闭 + 面板作为兄弟节点”的结构，
  避免父级 press 截获面板按钮。
- 装饰性 SVG 图标 `pointer_events: None`，点击落到按钮/行本身。

## 5. 窗口与平台

- `WindowAttributes`：隐藏标题栏 32px、最小内容尺寸 980×640、不透明窗口背景（不用 Mica，与 GPUI 的实际渲染一致）。
- 保存 `content_bounds` 尺寸与窗口外框位置，避免每次启动因外框尺寸增长。
- Windows 用 `cargo run`；Android/iOS/macOS/Linux 用 `nsh run/package --target ...`。

### Android 移动端

- 根布局按 `nsh_core::element::is_desktop()` 分流：桌面保留标题栏 + 导航栏 + 状态栏；手机使用
  `ui/mobile.rs` 的安全区顶栏 + 底部三标签（仓库/令牌/设置）。
- 仓库页改为单列：搜索、2×2 指标卡、筛选/操作行、仓库卡片列表；点卡片进入全屏详情页，
  顶部返回按钮与 Android 返回手势都回到列表。
- Token 页输入框在手机上纵向排列，Token 卡片改为两行卡片；设置页的标签与控件改为上下布局。
- 数据目录为 nsh 的应用沙盒目录。首次启动生成 32 字节 AES 数据密钥，用 Android Keystore 中
  `gfs_vault_key_v1` 主密钥（AES-256-GCM，不可导出）加密后写入 `tokens.key`；`gfs-vault` 用该
  数据密钥以 AES-256-GCM 读写 `tokens.dat`。
- Android 返回键通过 `on_back_press` 先关闭详情页；在列表页交回系统退出应用。

## 6. 验证记录（2026-12-09 增补：导航底栏、图标悬停动效、输入框对齐、列顺序拖拽）

| 项目 | 结果 |
|---|---|
| `cargo test -p multi-nsh` | 10 passed（含 3 个列顺序拖拽单元测试） |
| `cargo clippy -p multi-nsh --all-targets` | 本 crate 0 warning（仓库既有 gfs-settings 2 warning） |
| `cargo build -p multi-nsh` | 成功 |
| Windows dark 1180×760 截图 vs GPUI | 8.45%（mean 8.0） |
| Windows light 截图 | 7.96%（mean 8.35） |
| Tokens 页 | 4.37%（mean 3.6） |
| Settings 页 | 4.21%（mean 3.56） |
| 交互 | 筛选、搜索、行选择、详情开关、右键菜单、Token 新增/删除、对话框已验证 |
| 启动（窗口可见，fixture） | nsh 582ms；GPUI 734ms |
| 启动（设置页 / 令牌页） | nsh 316ms / 406ms；GPUI 432ms / 436ms |
| 内存（3 轮中位数，fixture） | Working Set nsh 84.45MB / GPUI 83.75MB；Private nsh 68.86MB / GPUI 64.24MB |
| 空载 CPU | nsh 0%；GPUI 1.56–1.88% |
| Android（2026-12-09） | `.nsh/out/multi-nsh.apk`（39.2MB / 39,219,808 字节，arm64-v8a + armeabi-v7a）构建成功；Pixel_9_Pro_XL 安装启动，移动端底栏/单列/详情/设置页截图通过。此后 `nsh.json` 的 `name` 改为 `github-fork-sync-nsh`，构建产物随之为 `github-fork-sync-nsh.apk` |
| 导航折叠 | headless `platform: windows` 测试：`id:nav-toggle` 点击后宽度 184 → 48；悬停四个导航图标无异常 |
| 底栏布局 | Token 选择器固定在侧栏底部、状态栏回到页面列内；展开/折叠两种宽度与 GPUI 截图对齐 |
| 输入框 | 占位文字与输入文字同为左 10px；空态不显示清除按钮，Token 空态仅在右侧显示眼睛图标 |
| 图标动效 | 侧栏、主题按钮、工具栏、详情操作、Token 操作与分段控件接入一次性悬停动效（旋转/摆动/轻推/弹跳/眨眼） |
| 列顺序拖拽 | 用户补充实现：表头按下 6px 阈值后拖动，accent 指示线预览落点；3 个单元测试通过 |
| Windows dark 重测 | `final-repos-clean.png`（--opaque-window）vs GPUI 8.403%，低于 8.445% 基线 |
| Android Token | 新增 Token 保存成功（Keystore 生成 `tokens.key`）；强制停止并重启后 Token 列表仍为 1，证明 Keystore + AES 持久化可用 |
| 快捷键与滚动（2026-12-10） | Ctrl+F 改绑在窗口内容内（`KeyScope::App` + `When::Always` + `OverFocused::Always`）：App 根上的绑属于宿主窗口，按键到不了 `app_window()` 的可见窗口；实测按下后搜索框聚焦、可输入。行悬浮高亮移除（GPUI 基准的行没有悬浮底色）。表头转发竖向滚轮给列表（列表 `on_scroll` 记录偏移，表头 `on_wheel` 按 `wheel_line_height` 折算后 `scroll_to_offset`）：实测指针停在表头上列表每档滚动 100px，与正文一致 |

## 7. 待办

- Windows 快捷键的合成输入自动化验证：Ctrl+F 已用键盘事件注入实测通过；Ctrl+B / Ctrl+1/2/3 等其余快捷键仍走根视图 `on_key_down`，与 GPUI 的全局行为对齐待后续处理。
- iOS 构建与运行验证（需 macOS + Xcode）。
- Android 移动端交互仍建议在解锁的模拟器/真机上复测返回手势、软键盘遮挡与长列表滚动。
