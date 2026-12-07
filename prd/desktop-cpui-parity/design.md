# GitHub Fork 同步 · CPUI 桌面端设计

## 1. 架构

```
apps/desktop-cpui
  Cargo.toml / build.rs / build-support/
  resources/{app.ico,theme.json,icons/*.svg,LICENSE-LUCIDE}
  scripts/{capture-window,compare-screenshots,measure-performance,ui-drive}.ps1
  src/
    main.rs            入口
    lib.rs             run(): CLI/设置/Vault/Runtime/Session/窗口
    app.rs             cpui::App、事件泵、Effect、动画与计时
    theme.rs           调色板、CSS 颜色、mix/remainder/brighter/bezier
    fonts.rs           SegUIVar 安装、Display avar 补丁、CJK 回退
    icons.rs           41 个 Lucide SVG → Path；窗口控制字形
    keymap.rs          GPUI/Tauri 快捷键映射
    platform.rs        DWM/减少动效/AUMID/打开链接/剪贴板/HWND 查找
    stats.rs           --stats JSONL、--screenshot Offscreen
    table.rs           虚拟表格几何/绘制/命中/滚动
    details.rs         详情栏几何/绘制/splitter
    ui/
      kit.rs           文本、按钮、输入框、复选框、滚动条、Tooltip
      titlebar.rs  nav.rs  statusbar.rs  metrics.rs  segmented.rs
      menus.rs  dialogs.rs  toasts.rs
      pages/{repos,tokens,settings}.rs
```

数据全部来自 `gfs-state::AppState`：`TableData/RowCells/ColumnSpec`、菜单模型、
指标/状态栏、对话框、Toast、Token 表单、快捷键与表格布局算法。新端只实现绘制、
命中与把输入映射成状态机方法；不复制筛选/排序/菜单/表格布局逻辑。

> 说明：AGENTS 中「新增桌面端复用 gfs-session」写于 gfs-state 提取之前。当前
> egui/Dioxus/Slint/Flutter 四个端均复用 gfs-state；它包含运行时、事件泵、快捷键
> 与表格视图模型，是当前跨端状态层的实际实现。CPUI 端遵循同一架构，gfs-session
> 继续作为 GPUI/Tauri 的适配层，不复制其业务逻辑。

## 2. 渲染模型

CPUI 是立即模式：每帧 `App::ui` 重述界面；只有输入/尺寸/动画/唤醒时重绘。
自定义控件以 `ui.canvas(w, h).paint(|p| ...)` 实现，Canvas 的 `Response` 提供
`hovered/pressed/clicked/double_clicked/focused`，`Painter` 提供：

- `rounded/rect/line/circle/fill_path/stroke_path/text/measure/theme/response`；
- 字体测量：`ui.font_system().measure(Font::ui(size), text)`；
- 文本：`Painter::text` 左上角定位；用 `Metrics{ascent,descent}` 垂直居中。

选择 Canvas 而非内置控件的原因：CPUI Button/TextInput/Scrollbar 的尺寸、间距、
状态色不可逐控件覆盖；GPUI 端全部为自绘控件，必须等价自绘才能 1:1。

- 按钮/导航/菜单行/表格行 = 单个 Canvas，内部按响应态选色并绘制图标+文本；
- 可点击子区域（复选框、主页链接）用独立 Canvas 叠在行 Canvas 之后；
- 段落文本（说明、对话框正文）用 `ui.text` + 固定宽度换行；
- 覆盖层用 `ui.overlay(Place::At/Center/Fill)` 或根容器绝对定位。

## 3. 主题与字体

`theme.rs` 从 `resources/theme.json` 读取 token，派生 `surface` 与 `control_edge`，
并构造 CPUI `Theme`：

- `background=window-bg`、`foreground=ink`、`muted_foreground=ink-3`、
  `accent=accent`、`danger/success/warning` 同源；
- `surface/border/border_strong/ring` 透明（内置控件不画外壳）；
- `font_size=13*scale`、`control_height=32`、`row_height=30`、`radius=4`、
  `radius_lg=8`、`spacing=8`、`motion=0`（动画全部显式驱动）；
- 选择色 `accent@0.25`，caret 用 CPUI 的 accent。

字体安装（`fonts.rs`）：

- 正文：`FontSpec::Path("%WINDIR%/Fonts/SegUIVar.ttf")`（默认 opsz=10.5）；
- 回退：`Microsoft YaHei UI`、`Segoe UI Symbol`；mono：`Cascadia Mono`、`Consolas`；
- 展示：读取同一 TTF，改写 `avar` 使 opsz 恒为 +1（36），改名后以
  `FontSpec::Bytes`/`Path` 注册为自定义栈，权重 350；
- 实测：`Segoe UI Variable Text` 作为 FontSpec::Name 返回 NotFound，因此必须走
  Path/Bytes；Path 与 CJK 回退已在 Win10 26300 验证。

## 4. 输入框

`vendor/cpui` 的 `bare()` 已公开并保留 32px 全高。应用侧：

```
row(h32, rounded4, border stroke, bg layer_strong, focus_within→accent mix)
  ├─ 左侧图标（Canvas）
  ├─ text_input(...).bare().w_fill()   // 无自带边框/水平内边距
  └─ 右侧提示/清除（Canvas）
```

- 聚焦：2px accent 底边（覆盖层 Canvas 条，点击转发焦点）。
- 有内容：border `accent@0.55`、bg `mix(control, accent, 0.09)`、1px 底边。
- IME、选区、撤销/重做、剪贴板由 CPUI TextInput 提供。

## 5. 图标

`resources/icons/*.svg` 为 41 个 Lucide 图标（24 网格、stroke 2、round cap/join）。
构建期用 `svgtypes` 把 `<path>/<circle>/<line>/<rect>/<polyline>` 归一化为
Move/Line/Cubic/Close 列表，生成 `icons_generated.rs`；运行时按尺寸缩放为
`cpui::Path` 并 `stroke_path`。窗口最小化/最大化/还原/关闭用几何路径手绘。
图标悬浮动效复用 GPUI 端时长/曲线（Spin/Swing/Nudge/Pop/Blink/Enter）。

## 6. 表格与滚动

不使用 CPUI 内置 Table/Scrollbar：

- 自管 `scroll_y`、`scroll_x`、`glide`；`ui.input()` 读取 `scroll/scroll_x`，
  `request_repaint_after` 驱动 16ms 动画帧；
- 滚轮 100/3 px 每行、6–12 帧 cubic-bezier(.42,.42·slope,.58,1)、中断继承速度；
- 只绘制可见行（约 25 行）+ 上下 spacer；固定选择/名称列，余列水平偏移；
- 自绘滚动条：10px 轨道、4→6px 滑块、min 17、始终可见、可拖动；
- 表头/列宽/顺序/隐藏全部调用 Session 的方法；命中测试用 `ui.pointer()` 与行矩形。

## 7. 事件与状态

启动顺序：logger → SettingsStore/Vault 加载 → `Cli::parse()` → `AppRuntime::new()` →
`Session::new` → 应用 warning toast → 构建 `Options`（主题/字体/窗口 bounds）→
`cpui::run`。

- `Session::apply_events` 消费 `AppEvent`；`Session` 方法返回 `Vec<Effect>`；
- Effect：StartLoad/StartCheck/StartSync → runtime；CopyText → `ui.copy_text` 或
  platform；OpenUrl → ShellExecuteW；FocusSearch → 记录 focus 请求；ToastShown →
  5s 后 `clear_toast`；FitColumn → 测量文本后回传列宽；
- 事件泵：`ui.waker()`/AppControl waker + `rx.recv`；忙时 16ms 批量 drain；
  空闲不轮询；动画/Toast/Tooltip/窗口防抖用 `request_repaint_after`；
- `save_window_bounds` 400ms 防抖；`App::close_requested` 保存设置后返回 true。

## 8. 窗口与平台

- `Options::new(title).size(1180,760).min_size(980,640).decorations(false)`
  `.app_id("github-fork-sync-cpui")`；保存位置/尺寸；首帧恢复最大化。
- 自绘标题栏：`Container::drag_window()`；最小化/最大化/关闭调用 `Ui` 方法；
  双击由 CPUI 的 drag_window 处理。
- DWM：CPUI 不暴露 HWND；启动后 `EnumWindows` 按 PID+标题找到窗口，
  `DwmSetWindowAttribute` 设置暗色/圆角；Mica 仅在透明窗口可行时启用，否则
  不透明 `window-bg`（截图与 GPUI 一致）。失败只记日志，不阻塞启动。
- 减少动效：`SPI_GETCLIENTAREAANIMATION`；打开链接/剪贴板用 `windows` crate。
- IME/无障碍：TextInput/Canvas 的 AccessKit；自绘控件补 aria_role/label。

## 9. 验证与工程

- `cargo fmt --check`、`cargo clippy --workspace --all-targets`、
  `cargo test --workspace`、`cargo build -p github-fork-sync-cpui --release`。
- 单元测试：theme token 与 GPUI theme.json、颜色派生、列宽/hit-test、菜单几何、
  快捷键映射、Effect。
- Offscreen：`Offscreen::new(1180,760,scale)` + `Context::frame` + `Snapshot` →
  `--screenshot` PNG，用于确定性回归。
- 视觉矩阵/性能脚本与 Dioxus/Slint 端同口径；证据只放 `/.screenshots/`。

## 10. Phase 0 实测记录（2026-12-07）

- CPUI 0.1.4 + Rust 1.100 在 Windows x64 编译通过（冷构建约 9 分钟）。
- `Segoe UI Variable Text` 作为 Name → NotFound；`Segoe UI Variable`、Path
  `SegUIVar.ttf`、`Microsoft YaHei UI`、`Cascadia Mono` 均 Ok。
- FontSystem 使用 SegUIVar + YaHei：13px metrics ascent 14.03 / descent 3.26，
  “仓库”宽度 26px，CJK 回退生效。
- `bare()` 补丁后输入框可用；窗口 1180×760@175% 截图 2065×1330 正常，
  Canvas 图标/Path/描边/圆角/透明层渲染正常。
- Display avar 补丁：运行时可读取并改写系统 SegUIVar.ttf，单测通过；展示字体
  以两个自定义栈（Display 400 / Metric 350）注册。
- 窗口：自绘最小化/最大化/关闭按钮可用；最大化后窗口 3864×2058（175% 工作区）；
  位置/尺寸/最大化写入共享 settings，400ms 防抖。
- 覆盖层：同步确认对话框、表头右键菜单、Toast、标题栏/表头 Tooltip 均已在
  2065×1330 截图验证；全窗口遮罩只用于对话框/菜单，Toast/Tooltip 使用 At 覆盖层，
  不阻塞底层点击。
- 性能：`--profile quick` 启动 465.1ms，Working Set 38.0/27.5MB，
  Private 18.7/8.2MB（5s/10s，隔离数据）；GPUI quick 本机冷启动 9161ms、
  Working Set 88/87MB。详细见 `verification.md`。
- 剩余：ICON 悬浮动效、分段胶囊滑动、`--stats`/`--screenshot`、键盘/IME/Token CRUD
  的人工或自动矩阵。
