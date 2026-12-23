# 设计文档：Rune 桌面端（空气感玻璃）

## 1. 总体结构

```
apps/desktop-rune/
  Cargo.toml            包 github-fork-sync-rune，产物 github-fork-sync-rune.exe
  build.rs              图标与 VERSIONINFO 资源（与 GPUI 端同源）
  build-support/        windows-runtime 构建脚本
  resources/            app.ico、theme.json、icons/*.svg（Lucide，取自 GPUI Kit 资产）
  scripts/              capture-window.ps1、measure-performance.ps1
  src/
    main.rs             windows_subsystem 入口
    lib.rs              CLI、Boot、窗口选项、App 构建
    app.rs              状态接线、事件泵、效果、键盘、窗口 bounds、动画状态
    theme.rs            空气感玻璃设计令牌、线性/sRGB 转换、TextStyles
    icons.rs            内嵌 Lucide SVG 的静态 Icon 表
    ui/
      mod.rs            空气网格底 + 内容层 + 玻璃层，根视图与覆盖层顺序
      widgets.rs        玻璃/主题蓝胶囊按钮、圆形图标按钮、输入框面、中性分段胶囊、卡片/玻璃条/tile、徽章、空态
      titlebar.rs       60px 透明标题栏、玻璃搜索胶囊、36px 玻璃圆钮
      nav.rs            悬浮玻璃侧栏、surface-2 胶囊选中项、Token 菜单
      metrics.rs        26pt 卡片 + 四块 16pt tile 指标带
      repo_page.rs      仓库页、工具栏、内容卡片布局
      repo_table.rs     虚拟表格、表头、列拖拽、菜单、滚动条
      details.rs        详情栏、信息分组与悬浮玻璃操作条
      tokens_page.rs    令牌页（添加/编辑卡片 + 分组列表）
      settings_page.rs  设置页（26pt 卡片分组）
      statusbar.rs      状态栏
      table_menu.rs     表头/行右键菜单
      dialogs.rs        同步/删除确认（26pt 卡片对话框）
      toasts.rs         单槽 Toast（20pt 悬浮玻璃浮层）
```

### 1.1 复用边界

- `gfs-state`：页面/导航、筛选排序、检查/同步命令、Token 命令、表格数据、右键菜单数据、
  快捷键、Toast 生命周期、设置与 Vault 持久化、运行时事件。
- `gfs-model` / `gfs-settings` / `gfs-vault` / `gfs-runtime` / `gfs-fixture` /
  `gfs-platform`：模型、设置、DPAPI Vault、后台并发、演示数据、Mica 能力。
- 不修改 `apps/desktop-gpui`；不复制后端逻辑。UI 端只补充“怎么画、怎么响应输入”。

## 2. 依赖与工作区

Rune 固定到 `dev` 提交 `62eb91342221d03f30280ffb2249132fde6822d1`（2026-12-22）。根
`Cargo.toml`：

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "62eb91342221d03f30280ffb2249132fde6822d1" }
```

该版本已退役旧的 `winit` / `wgpu-hal` / `naga` / `parley_engine` / `accesskit_*` /
`sctk-adwaita` 工作区补丁，窗口与 GPU 栈改为仓内 `rune-window` / `rune-gpu`，因此根
`Cargo.toml` 不再登记这些 `[patch.crates-io]`。

`apps/desktop-rune` 使用 `default-features = false`，显式启用 `accessibility`、`embedded-fonts`、
`icons`、`layer-effects`、`png`、`text-edit`、**`virtual-list`**。`virtual-list` 在新版从默认
特性拆出，遗漏时 `virtual_rows` 编译为空桩，仓库表格会空白且不报错；`rune-tooling` feature
启用 `rune/tooling`，供 `--snap`/`--tree`/`--script` 验证使用。

`gpu-allocator 0.28` 的 `windows` 依赖是 `>=0.53, <=0.62`；为避免其他端的 wgpu 解析到旧版
windows，仓库 `vendor/gpu-allocator/` 仍把该依赖收紧为 `0.62`，通过
`[patch.crates-io] gpu-allocator = { path = ... }` 接入。

## 3. 应用状态

```rust
pub struct ForkSyncApp {
    pub state: AppState,            // gfs-state
    pub search: TextEdit,           // Rune 文本编辑状态
    pub token_name: TextEdit,
    pub token_value: TextEdit,
    // UI-only：动画、指针、分段的测得的布局、列宽拖拽、窗口句柄、持久化去抖
}
```

- `AppState` 直接由 `Boot` 构造：Settings/Vault 加载、`AppRuntime` 通道、CLI 页与 fixture。
- `init()`：fixture 安装 500 行演示数据；否则有活动 Token 时立即加载仓库。设置/Vault 读取
  警告以 Error Toast 显示。
- 主题：`ThemeState { dark, palette, scale }` 每帧由设置 + 系统暗色 + CLI 覆盖解析；
  用户切换主题后清空 CLI 覆盖并持久化。
- 字号：所有 `TextStyle` 通过 `ThemeState::font(size)` 缩放；行高固定 1.4。

## 4. 事件循环与效果

`AppSpec::poll` 每帧执行：

1. `state.pump_events()` 批量消费 `gfs-runtime` 事件（加载/状态/进度/检查/同步）。
2. Toast 到期清理。
3. `take_effects()`：
   - `OpenUrl` → `Tx::open_url`
   - `CopyText` → `Tx::copy`
   - `FocusSearch` → `Tx::focus("search", false)`
   - `FitColumn` → Parley 测量后 `state.set_column_width`
4. 键盘移动详情行留下的 `pending_scroll_to_row` → `Tx::scroll_to_y("table-body", …)`。
5. 忙碌/动画/Toast 存在时 `Tx::wake_after(16ms/250ms)`；空闲时不安排唤醒，保持零重绘。
6. 窗口 bounds：读取 `WindowHandle::placement()`，变化时写 `SavedWindow` 并于 400ms 后
   保存；首帧只记录、不回写，避免启动时覆盖用户位置。

后台通道无需 Waker：加载/检查/同步进行期间 `poll` 以 16ms 节奏运行并消费事件；操作结束
后不再有事件。这与 GPUI 端 16ms 事件泵等价。

## 5. 根视图与窗口

- `App::new(spec).titlebar(Titlebar::new(60).controls(false))`：
  - Rune 的 Win32 `CustomFrame` 去掉原生标题栏，保留侧/底缩放边、Aero Snap、Alt+Space、
    系统菜单；最小化/关闭走 `Tx::minimize/close_window`。
  - `on_window` 取得原生 HWND 后安装 `gfs_platform::window::Platform::install_snap_layouts`：
    `WM_NCHITTEST` 在右上角 36×36 的最大化按钮内返回 `HTMAXBUTTON`（右侧 inset 54 = 右边距
    12 + 关闭 36 + 间距 6、顶部 12），Windows 11 因此浮出 Snap Layouts；
    `WM_NCLBUTTONDOWN/UP` 由子类直接 `ShowWindow(SW_MAXIMIZE/SW_RESTORE)`，避免系统与 Rune
    双重处理。窗口跨 DPI 移动时按 `GetDpiForWindow` 重新换算命中矩形。
- 窗口 1180×760、最小 980×640；恢复保存的逻辑位置/尺寸/最大化。最大化时保存
  `placement.restore` 的还原框而非铺满工作区的当前尺寸，避免还原尺寸被覆盖。
- `WindowBackdrop::Mica` + 透明窗口 + 根透明背景，仅在 `gfs_platform::supports_mica()` 且
  未传 `--opaque-window` 时启用；其余情况根填充 `window-bg`。
- 根布局（空气感玻璃两层）：
  - 空气网格底：`background #F6F6F7`（暗色 `#0E0E10`）+ 低对比线性渐变 + 三团极淡径向光晕
    （`air-ice` 上、`air-silver` 左下、`air-mint` 右下，均为 GPUI 主题色的浅淡派生）；内容层永不变玻璃。
  - 内容层：页面内容（26pt 近白卡片、12/16pt 内层 tile）与 36px 状态栏。
  - 玻璃层：60px 透明标题栏（玻璃搜索胶囊 + 36px 玻璃圆钮）、悬浮玻璃侧栏、详情操作条、
    对话框/菜单/Toast 浮层。
  - 覆盖层顺序：页面 → 对话框 → Toast → Token 菜单 → 表菜单。
- 页面入场：160ms，`opacity 0.4→1`、向上 6px；`reduce motion` 时直接落位。

## 6. 视觉实现

### 6.1 颜色与材质

`resources/theme.json` 与 `theme.rs::Palette` 一一对应；sRGB 解析后转换为线性 RGB（Rune
`Color` 存线性光），混色/叠色在 sRGB 空间计算后再转回线性。

- 主题色与 `apps/desktop-gpui/resources/theme.json` 逐项一致（2026-12-23 起）：
  - 亮色：`accent #2B62EF`、`accent-ink #2B62EF`、`on-accent #FAFAFF`、`ink #1B1B1F`、
    `titanium #5D5D67`、`titanium-2 #8B8B94`、`window-bg #F6F6F7`、`surface #FFFFFF`、
    `tile #EFEFF2`、`hair/stroke #00000012`、`stroke-strong #0000001F`、
    `hover rgb(0 0 0 / 0.04)`、`press #E5E5EA`、`control rgb(0 0 0 / 0.035)`、
    `success/jade #2F9B6B`、`warning #B5851B`、`danger/ember #D9603A`、
    `scrim rgb(15 15 20 / 0.32)`、`flyout/tip rgb(255 255 255 / 0.98)`。
  - 暗色：`accent #497EF7`、`on-accent #F5F5FA`、`ink #EDEDEF`、`titanium #A0A0A8`、
    `titanium-2 #75757D`、`window-bg #0E0E10`、`surface #161618`、`tile #1D1D20`、
    `hair/stroke #FFFFFF12`、`stroke-strong #FFFFFF20`、`hover rgb(255 255 255 / 0.045)`、
    `press #252529`、`control rgb(255 255 255 / 0.05)`、`success/jade #4CB782`、
    `warning #F0BF4C`、`danger/ember #F2784B`、`scrim rgb(0 0 0 / 0.55)`、
    `flyout rgb(22 22 25 / 0.98)`、`tip rgb(27 27 30 / 0.98)`。
  - 解析器支持 `#rrggbbaa`（GPUI 的 `#00000012` 等发丝线写法），`Palette` 单元测试断言亮/暗
    accent、画布、ink、tile、success/warning/danger 与 GPUI 色值一致。
  - 强调蓝用途与 GPUI 一致：主按钮（Tone::Accent 填充 `accent`）、复选框、输入框焦点描边、
    链接（地址/主页）、进度环与进度条、Toast Info 图标、详情选中行 14% 浅底 + 3px 左条、
    列指示线、指标带「已选 Fork」状态点、Checking 状态点/Spinner。删除等破坏性操作为危险橙实心胶囊。
  - 中性选中态（导航/分段/Token 菜单/详情栏开关）使用 `tile` (surface-2) 胶囊 + 发丝描边 + 墨色文字，
    不给整段状态文字染色（状态色只出现在状态点/符号上，`Palette::status` 映射与 GPUI 相同：
    Behind→warning、Ahead→titanium、Latest/Synced→jade/success、Problem→ember/danger、
    Checking→accent、Unknown→faint）。
- 内容卡片 `widgets::card`：26pt 连续圆角 + `surface` 填充 + 顶部→底部 `rim` 受光描边
  + `shadow(8, 36, shadow@0.06)`，并裁切子元素。玻璃条 `widgets::glass_bar`：`backdrop_blur(16)`
  + `glass-strong` 半透明染 + 玻璃受光描边 + 柔和阴影；玻璃面控件不叠第二层模糊。
- 表格固定表头/固定列使用不透明预合成色 `Palette::surface = blend(background, surface)`。

### 6.2 字体与图标

- `AppSpec::families = (SANS, MONO)`；SANS 为 `Segoe UI Variable Text / Segoe UI /
  Microsoft YaHei UI / Yu Gothic UI`，DISPLAY 优先 `Segoe UI Variable Display`。
- `TextStyles` 提供 400/500/600/700 四档：中文不低于 12pt；标题 30 bold；数字 `hero` 28
  semibold 且带 `tnum`；正文行高 1.4–1.45；`display_*` 使用 `optical_size`。
- 中文与拉丁/数字间保留半角空格（如「500 个仓库」「1 小时前」）。
- 文本栅格使用 `FontSmoothing::DirectWrite`。
- 图标直接使用 GPUI Kit 资产中的 Lucide SVG，`Icon::svg` 静态内嵌；窗口按钮使用
  `icon_one_color()` 着色。

### 6.3 分段控件

- 轨道 40px 高、全圆角、3px 内边距、`surface` 底 + 发丝描边；选项 34px 高、全圆角。
- 选中项为 `tile` (surface-2) 胶囊 + 发丝描边 + 墨色文字/图标，未选中为钛色图标/文字；
  图标模式 34×34 圆形。与 GPUI 的 surface-1 轨道 / surface-2 胶囊配色一致。
- 选中项几何通过 `El::on_layout` 回填，切换时以 250ms 曲线滑动；首次布局不滑动。

### 6.4 动效与图标动作

- 详情栏 200ms、页面 160ms、分段 250ms，均使用 cubic-bezier；导航选中为中性 surface-2 胶囊，无滑动指示条。
- 图标悬浮动效按图标语义选择 Spin/Swing/Nudge/Pop/Blink，时长 240–620ms，结束后精确
  回到静止姿态；`cx.is_reduced_motion()` 时禁用。
- Spinner：细轨道环 + 12 点方向实心点，1.2s/圈；由 Live/帧唤醒驱动。
- Toast 到期前在 `poll` 中按 ≤250ms 剩余时间调度 `wake_after`，空闲时也能按时消失。

## 7. 表格

### 7.1 结构

```
col#table-body [scroll_xy, on_scroll_offset]
  col [width = 全部列宽]
    row#table-header [sticky_top(0), 底边 1px hair]
      select 36px [sticky_left(0)]
      name   280px [sticky_left(36)]
      status / updated / description / homepage
    col#table-rows [growth(GrowthSpec), virtual_rows(500, 38)]
      row#row-{id} [fill = 普通/悬停/同步选中/详情选中，发丝线分隔]
        select / name / …
```

- 垂直虚拟化依赖 Rune 的 `virtual-list` 特性（必须显式启用）；只挂载可视区 + 2 个视口 overscan；
  `virtual_rows_version` 由表格数据指针、详情 id、同步选中集合、悬停行、详情栏开关构成，
  保证同步/详情变化时已挂载行重绘。
- 固定表头与固定列使用 `sticky_top/sticky_left`，并填不透明行底色，滚动内容从下方穿过。
- 行高 38px、表头 56px；表头两行：16px 半粗汇总 + 12pt 列名 + 排序箭头；行内 24pt tile 图标井
  （radius 8）+ 13pt 名称 + 12pt owner；选中行主题蓝 14% 浅底 + 3px 主题蓝左条（与 GPUI 一致）。
- 行高常量统一取 `theme::ROW_HEIGHT`（`app::scroll_to_row` 不再引用共享的 30px 常量）。

### 7.2 滚动条

不使用框架滚动条包装（它会把 viewport 高度变成 0）。应用自绘：

- 10px 透明轨道；滑块 4px（悬停 6px），圆角 3px，最小 17px，常显。
- 位置/长度由 `ScrollPos` 计算，写入 `Live<[f32;4]>`，滚动帧只走 Live 更新，不重建视图。
- 滑块可拖动：`Tx::scroll_bar_to` 按指针位置滚动，源标记为 Direct；竖向/横向在右下角
  互让 10px。
- 轨道空白处按下不再定位滑块，而是翻一页：竖向使用 `Tx::scroll_page`（90% 视口、夹紧），
  横向按 90% 视口计算后 `scroll_to_x`；本次手势内的后续移动不转成拖动。
- 滚轮/触摸板/Shift+滚轮由 Rune 的 scroll viewport 原生处理；启动时显式配置
  `wheel_line(100.0)`、`wheel_glide(true)`、`WheelCurve::Chromium`。

### 7.3 列交互

- 表头按下位置距右缘 ≤4px 判定为列宽拖拽；否则为换位拖拽。
- 列宽拖拽直接写 `settings.repo_table.widths` 并按 min/max 收口，松手后保存；拖动期间
  在列右缘画 2px 主题蓝指示线。
- 换位先把单元格内指针坐标换算到固定列右缘，再与可移动列的累计宽度比较得出目标下标，
  松手调用 `state.move_column`；修正了此前直接与全局坐标比较导致落点偏右的问题。
- 目标下标与起始列不同时，在表头绘制 2px 主题蓝插入线：右移画在被跨过列的右缘，
  左移画在目标列左缘；起始列本身不画，避免拖动一开始就出现误导线。
- 悬停列右缘时绘制指示线并把光标改为 `ResizeColumn`；双击同位置按可见行测量并自适应列宽
  （`Effect::FitColumn`）。
- 表头左键排序（同列切换升/降序），右键打开列菜单；行右键先选中详情再打开菜单。

## 8. 输入

- `text_input(&TextEdit, style)` + `El::on_edit` 把编辑写回应用状态；搜索框的
  `on_input_change` 立即更新 `state.query` 并重建视图。
- 焦点通过 `on_focus_change` 跟踪；Ctrl+F `/` 使用 `Tx::focus("search", false)`。
- `on_key_capture` 把 Rune 键位映射为 `gfs-state` 的键名（`escape`、`f`、`space`、
  `up/down/home/end/pageup/pagedown` 等），`typing = tx.text_focused()`；命中即消费。
- 文本输入框的 caret/selection 颜色按主题设置；Token 输入框 `secure(true)` +
  `revealed(bool)`，与列表的显隐状态分离。
- IME 使用 Rune 原生 IMM32 链路；不在应用层做隐藏 EDIT 桥接。

## 9. 覆盖层

- 表菜单：250px 面板、6px 内边距、1px 发丝描边、18pt 连续圆角、不透明 flyout、34px 行高、
  10px 图标/间距、10pt 行圆角；子菜单左右翻转并夹在窗口内。
- 对话框：全窗口 `scrim` 遮罩（吸收点击）、440px 面板、26pt 连续圆角、24px 内边距、16px 间距、
  `surface` 填充 + 受光描边与柔和阴影；图标井 44pt，取消为玻璃胶囊，确认为主题蓝主胶囊
  （删除为危险橙实心胶囊 + `on-danger` 文字）。
- Toast：右下 20/42px、360px、20pt 圆角、tip 面 + 玻璃受光描边、阴影、13px 文本、5s；
  到期前按 ≤250ms 间隔调度唤醒；Info 图标用主题蓝、Success 用成功绿、Error 用危险橙。
- Token 菜单：侧栏底部向上展开，18pt 圆角、6px 内边距、36px 行高、当前项 surface-2 胶囊 + 对勾。

## 10. 持久化与互操作

- 复用 `SettingsStore`/`VaultStore`，路径与 GPUI 相同。
- 保存：主题、字号、并发、导航展开、详情栏显示/宽度、窗口 bounds、起始页、列布局。
- 不保存：搜索、筛选、排序、勾选、详情选择、显隐、菜单/对话框状态。
- 窗口 bounds 以逻辑点写回；实测把窗口移到 (100,100) 后保存为 `x=106.857, y=100`，
  与 GPUI 保存内容原点（含 12px 不可见边框的 6.86pt 偏移）的口径一致。

## 11. 验证方法

- **元素树/截图**：`cargo build -p github-fork-sync-rune --features rune-tooling` 后，用无头
  `--snap`/`--tree`（1180×760、scale 1/1.5）输出 PNG 与元素树；真实窗口用
  `apps/desktop-rune/scripts/capture-window.ps1` 截取。截图写入本地被忽略的 `/.screenshots/`。
- **脚本输入**：`--script` 驱动点击/右键/键盘等，验证导航折叠、Token 菜单、表头/行菜单、
  同步对话框、行挂载、主题切换等；业务行为仍由 `gfs-state` 单元测试覆盖。
- **视觉核对**：对照 DESIGN.md 的色彩/字体/圆角/排版/玻璃层规则逐项检查，不再与 GPUI 做
  像素差（视觉语言已独立）。
- **性能**：quick/release 二进制，外部 PowerShell 采样启动到窗口可见、5s/10s Working Set
  与 Private；无头 `--script` 记录帧 CPU p50/p95；空闲 10s 检查无持续重绘。
- **回归**：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、
  `cargo test --workspace`、`cargo build --release`。

## 12. 验证结果

> 12.1–12.5 为旧版（Rune `3510090c`、与 GPUI 1:1 对齐阶段）的历史记录，保留作性能与功能基线；
> 视觉对齐结论已被 2026-12-22 的「空气感玻璃」改版取代，见 12.6。

### 12.1 视觉

- GPUI 当前实现以 DPI-aware `PrintWindow` 在 1180×760、175% 缩放下抓取（2089×1342 含
  12px 外观边）；Rune 无头渲染同逻辑尺寸（2065×1330）。
- 对齐内容原点后逐像素比较 light 主题（Rune 无头不透明渲染 vs GPUI 真实窗口）：平均通道差
  ≈ 2.8%（0–255），主要来自字形栅格；
  在导航选中底、行选中底、指标卡、表头、输入框面、滚动条等纯色区域采样，RGB 与 GPUI
  **完全一致**（如 `#ebeff5`、`#dde7fd`、`#fcfdff`）。
- 关键几何：表格卡片右缘/详情栏分隔线 GPUI 1445px vs Rune 1435px，内容原点相差 10px，
  逻辑误差 0；表头 52、行高 30、选择列 36、名称列 280、详情栏 348 一致。
- 暗色、浅色、Mica、对话框、菜单/子菜单、Token 菜单、Toast、空态/加载态均逐项截图检查。
  真实 Mica 窗口的 DWM 背景由系统合成，`PrintWindow` 对两端的截取会混入桌面/采样差异；
  不透明渲染下的表头、行、卡面、导航选中底等纯色区域与 GPUI 完全一致。
- 图标复用了 GPUI Kit 资产中的同一批 Lucide SVG（路径与 2px 描边相同）。

### 12.2 功能

- 已用脚本自动验证：Ctrl+F 聚焦与输入过滤、IME 提交（`preedit` + `commit`）、行点击/键盘
  上下移动详情、复选框勾选、表头排序、表头/行右键菜单与子菜单、隐藏列、恢复列、自动列宽、
  列宽拖拽、列换位、详情栏拖拽、垂直/水平滚动条拖拽、滚轮、页面切换、导航折叠、主题切换、
  检查/同步对话框与 fixture 同步结果、Token 保存（DPAPI 落盘）。
- Snap Layouts：`WM_NCHITTEST` 在最大化按钮返回 `HTMAXBUTTON`（9），悬停浮出六种布局；
  真实鼠标点击可最大化/还原。最大化后设置写入还原框 `1180×760` 且 `maximized=true`，
  重新启动保持最大化，恢复后回到原位置。
- 列换位：拖动 `status` 越过 `updated` 中线时插入线在 `[751, 242, 2, 52]`（`updated` 右缘），
  松手后顺序为 `updated, status`，与指示线一致。
- 滚动条轨道：在竖向轨道空白处单击后 `v-thumb.y` 从 242 移到 257.9（约一页 90% 视口），
  首行从 `sample-repo-001` 变为 `sample-repo-485`，不再跳到指针位置。
- 所有快捷键由 `gfs-state` 统一判定；Rune 只做键名映射，未重写业务行为。
- 未使用用户已保存的真实 Token 发起 GitHub 网络请求（避免使用真实凭据）；真实网络链路由
  共享的 `gfs-github`/`gfs-runtime` 及其在 GPUI 端的既有验证覆盖，Rune 端只消费同一事件。

### 12.3 性能（quick / release，同机、同 1180×760、175%）

| 指标 | GPUI | Rune | 结论 |
|---|---|---|---|
| 启动到窗口可见（quick，预热后中位数） | 742 ms | 313 ms | Rune 更快 |
| 启动到窗口可见（release，预热后） | 742 ms（quick 参照） | 335 ms | Rune 更快 |
| 冷启动（首次，含 Rune 依赖/着色器缓存） | 1215–2863 ms | 2600–4522 ms | 同一量级 |
| Working Set @5s（quick / release） | 85.2 MB | 202.7 / 201.6 MB | **未达标（2.4×）** |
| Private @5s（quick / release） | 73.4 MB | 198.5 / 199.1 MB | **未达标（2.7×）** |
| GPU 进程内存（local / non-local） | 58.6 / 2.7 MB | 47.5 / 37.6 MB | Rune GPU local 更低，non-local 更高 |
| 空闲 10–35s | 稳定 | 稳定，无增长 | 无泄漏 |
| 空闲重绘 | 无 | 无（headless 在 rest 帧不绘制） | 一致 |

内存差距定位（同机实测）：

- 空白 Rune 应用（仅窗口 + 黑底）≈ 114 MB WS；加入 `AppState`/运行时 ≈ 135 MB；完整
  设置页 ≈ 178 MB；500 行 fixture 仓库页 ≈ 199 MB。说明差距主要来自 Rune 的 wgpu/文本/
  渲染栈（GPU non-local 与 CPU 堆），不是业务数据或列表虚拟化。
- 尝试并排除：裁剪 Rune 特性（音频/视频/图片编解码/拼写）只减小二进制（32.3→29.9 MB），
  内存不变；缩短字体回退链、关闭 CPU-first、DirectWrite 字体平滑、1–2 MB GPU 子分配块
  均无改善（CPU-first Off 反而更差）。Rune 默认已使用 4–8 MB 低内存策略。
- 结论：在 175% DPI、1180×760 下，Rune 的固有内存高于 GPUI；本端已通过虚拟行、Live
  滚动条、空闲零重绘与特性裁剪避免额外增长，但无法在框架层面消除该差距。该指标为已知
  未达标项，功能/视觉/启动/帧预算不受影响。

### 12.4 帧与交互

quick + `rune/tooling`、500 行 fixture、1180×760 @175%、滚动 5 次 + 折叠导航 + 切换页面：

| 运行 | 帧 CPU p50 | p95 | p99 | 超过 16.67ms |
|---|---|---|---|---|
| 首次（着色器/管线冷） | 0.61 ms | 15.49 ms | 38.92 ms | 8 / 180（仅页面切换） |
| 预热后第 1 次 | 0.24 ms | 1.33 ms | 6.00 ms | 0 / 180 |
| 预热后第 2 次 | 0.23 ms | 1.09 ms | 6.01 ms | 0 / 180 |

- 首帧（含 GPU 初始化/管线）33–90 ms；窗口可见时间见 12.3。
- 500 行表格滚动、悬停、滚动条拖动均在 p95 ≤1.4 ms 内；页面切换动画是唯一可能超过
  16.67 ms 的路径，且只在首次冷启动出现。
- 调试构建 1200 帧 at-rest 的帧 CPU p50 ≈ 3.2 ms；空闲时不产生强制重绘（headless 报告
  “the window draws none”）。

### 12.5 差异收敛结果

| 已知差异 | 结果 |
|---|---|
| 最大化按钮不触发 Snap Layouts | **已修复**：Win32 子类化返回 `HTMAXBUTTON`，浮出与点击均可用 |
| 滚轮逐帧曲线不同 | **已对齐**：100pt/格 + Chromium 曲线 + 6–12 帧；175% 下时长差约 1 帧 |
| 轨道单击直接定位滑块 | **已修复**：空白处单击按 90% 视口翻页 |
| 列换位无插入线 | **已修复**：2px 插入线与实际落点一致 |
| 字形亚像素差异 | **保留**：已对比五种平滑模式，无模式消除；DirectWrite 保留 |

### 12.6 已知未达标项

- 内存：见 12.3。Rune 的 wgpu/文本/渲染栈在 Windows 上的固定开销使空白应用即约
  114 MB；本项目已做特性裁剪、虚拟行、Live 滚动条与空闲零重绘，仍无法达到 GPUI 的 85 MB。
  该差距不随数据量显著增长（设置页 178 MB、500 行 203 MB），不属于泄漏或业务数据占用。

### 12.7 2026-12-22 空气感玻璃改版验证

- **Rune 升级**：`rune` rev 更新到 `62eb9134`（2026-12-22），移除根 `Cargo.toml` 中已退役的
  8 条 `[patch.crates-io]`；`apps/desktop-rune` 显式启用 `virtual-list`。未启用时表格
  `table-rows` 高度为 0、不挂载行；启用后元素树确认 `table-rows` 高度 15808（416 行 × 38px），
  `repo-row-*` 每行 38px。
- **改动范围**：`theme.json` / `theme.rs`（空气感玻璃令牌、圆角、排版；2026-12-23 起主题色与 GPUI
  `theme.json` 对齐）、`ui/mod.rs`（空气网格与玻璃层）、`widgets.rs`（卡片/玻璃条/主题蓝主按钮/
  中性分段/输入面/复选框）、`titlebar.rs`（60px 透明标题栏 + 玻璃搜索胶囊 + 36px 圆钮）、`nav.rs`
  （悬浮玻璃侧栏 + surface-2 选中胶囊）、`metrics.rs`（26pt 卡片 + 16pt tile + 语义状态点）、
  `repo_page.rs` / `repo_table.rs`（26pt 内容卡片、56px 表头、38px 行、tile 图标井、发丝线、主题蓝
  选中行/链接/复选框）、`details.rs`（tile 信息分组 + 悬浮玻璃操作条 + 主题蓝同步）、`tokens_page.rs` /
  `settings_page.rs`（26pt 卡片分组与 40px 输入面）、`statusbar.rs`、`dialogs.rs`（26pt 对话框）、
  `table_menu.rs`、`toasts.rs`（20pt 浮层）。
- **截图校验**（`.screenshots/`，本地忽略）：
  - `final-repos-light.png` / `final-repos-dark.png`（改色前记录）、`theme-light.png` / `theme-dark.png`
    （2026-12-23 对齐 GPUI 主题色后）：26pt 内容卡片、四块 16pt 指标 tile、主题蓝主按钮/复选框/
    选中行/链接、中性 surface-2 导航与分段选中胶囊、38px 行与 24pt tile 图标井。
  - `final-tokens-light.png`、`theme-tokens.png`：40px tile 输入框、26pt 添加卡片、当前 Token
    中性胶囊 + 成功绿点、主题蓝「保存 Token」。
  - `final-settings-light.png`、`theme-settings.png`：26pt 卡片分组 + 中性分段胶囊 + 36pt 图标井。
  - `final-rail-light.png`：收起侧栏为 36×36 圆形 surface-2 选中胶囊与圆形 Token 入口。
  - `final-row-menu.png` / `rune-ui-token-menu.png` / `rune-ui-sync-dialog.png`：18pt 菜单、
    中性当前 Token 项、26pt 对话框。
  - `final-compact2.png`：980×640 紧凑布局；详情栏 300px 下两枚 36px 玻璃圆钮 + 主题蓝「同步」
    胶囊完整显示。
  - `final-quick-light.png`：`--profile quick` 生产二进制真实窗口（1196×768，PrintWindow）
    在 8 秒后 Toast 已自动消失，详情操作条、表格虚拟行与空气网格底正常。
- **回归**：`cargo fmt --check -p github-fork-sync-rune`、`cargo clippy -p
  github-fork-sync-rune --all-targets --features rune-tooling -- -D warnings`、`cargo test -p
  github-fork-sync-rune`（8 个单元测试通过）与 `cargo build -p github-fork-sync-rune --profile
  quick` 均通过；验证产物只写入 `/.screenshots/` 与 `/.tmp/`。

### 12.8 2026-12-23 主题色与 GPUI 对齐

- `theme.json` 的亮/暗主题改为 GPUI `resources/theme.json` 的同名令牌值：accent 亮 `#2B62EF` /
  暗 `#497EF7`，画布/内容面/tile/文字/边框/成功/警告/危险/hover/control/flyout/scrim 逐项一致；
  `theme.rs` 解析器新增 `#rrggbbaa` 支持，`Palette::status` 与 GPUI 同映射。
- UI 强调色用途与 GPUI 对齐：主按钮/保存/同步/对话框确认改主题蓝，复选框、选中行 14% 浅底 +
  3px 左条、地址/主页链接、输入框焦点描边与 caret、进度环/条、Toast Info 图标、列指示线、
  指标带「已选 Fork」状态点使用主题蓝；导航/分段/Token 菜单/详情开关改为中性 surface-2 胶囊；
  状态文本统一墨色，语义色只染状态点/错误卡；删除按钮与关闭按钮 hover 使用危险橙实心。
- 单元测试 `palette_matches_gpui_theme_colors` 断言亮/暗 accent、画布、ink、tile、
  success/warning/danger 的 sRGB 值；截图 `theme-light.png` / `theme-dark.png` /
  `theme-tokens.png` / `theme-settings.png` 对照检查通过。

