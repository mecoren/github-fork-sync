# 设计文档：Rune 桌面端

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
    theme.rs            GPUI 设计令牌、线性/sRGB 转换、TextStyles
    icons.rs            内嵌 Lucide SVG 的静态 Icon 表
    ui/
      mod.rs            根视图与覆盖层顺序
      widgets.rs        按钮、图标按钮、输入框面、分段控件、复选框、Spinner、空态
      titlebar.rs       48px 标题栏、搜索框、窗口按钮
      nav.rs            导航、指示条、Token 菜单
      metrics.rs        指标带
      repo_page.rs      仓库页、工具栏、卡片布局
      repo_table.rs     虚拟表格、表头、列拖拽、菜单、滚动条
      details.rs        详情栏与宽度拖拽
      tokens_page.rs    令牌页
      settings_page.rs  设置页
      statusbar.rs      状态栏
      table_menu.rs     表头/行右键菜单
      dialogs.rs        同步/删除确认
      toasts.rs         单槽 Toast
```

### 1.1 复用边界

- `gfs-state`：页面/导航、筛选排序、检查/同步命令、Token 命令、表格数据、右键菜单数据、
  快捷键、Toast 生命周期、设置与 Vault 持久化、运行时事件。
- `gfs-model` / `gfs-settings` / `gfs-vault` / `gfs-runtime` / `gfs-fixture` /
  `gfs-platform`：模型、设置、DPAPI Vault、后台并发、演示数据、Mica 能力。
- 不修改 `apps/desktop-gpui`；不复制后端逻辑。UI 端只补充“怎么画、怎么响应输入”。

## 2. 依赖与工作区

Rune 的渲染/窗口/文本栈依赖其自家 fork。根 `Cargo.toml` 增加：

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "3510090ceca50458afdf2a1166d36712862a558e" }
```

`[patch.crates-io]` 同步固定同一 rev 的 `winit`、`wgpu-hal`、`naga`、`parley_engine`、
`accesskit_windows/macos/atspi_common/unix`、`sctk-adwaita`。

`gpu-allocator 0.28` 的 `windows` 依赖是 `>=0.53, <=0.62`；Cargo 在图里已有 0.57 时会
复用 0.57，而 Rune 的 `wgpu-hal` fork 会把 `wgpu` 的 `ID3D12Device` 直接交给
`gpu-allocator`，两边必须是同一个 `windows 0.62`。仓库 `vendor/gpu-allocator/` 只把该依赖
收紧为 `0.62`，通过 `[patch.crates-io] gpu-allocator = { path = ... }` 接入；受影响面仅限
使用 `gpu-allocator 0.28` 的 Rune 与 egui（wgpu 30）。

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

- `App::new(spec).titlebar(Titlebar::new(48).controls(false))`：
  - Rune 的 Win32 `CustomFrame` 去掉原生标题栏，保留侧/底缩放边、Aero Snap、Alt+Space、
    系统菜单；最小化/关闭走 `Tx::minimize/close_window`。
  - `on_window` 取得原生 HWND 后安装 `gfs_platform::window::Platform::install_snap_layouts`：
    `WM_NCHITTEST` 在右上角 46×32 的最大化按钮内返回 `HTMAXBUTTON`，Windows 11 因此浮出
    Snap Layouts；`WM_NCLBUTTONDOWN/UP` 由子类直接 `ShowWindow(SW_MAXIMIZE/SW_RESTORE)`，
    避免系统与 Rune 双重处理。窗口跨 DPI 移动时按 `GetDpiForWindow` 重新换算命中矩形。
- 窗口 1180×760、最小 980×640；恢复保存的逻辑位置/尺寸/最大化。最大化时保存
  `placement.restore` 的还原框而非铺满工作区的当前尺寸，避免还原尺寸被覆盖。
- `WindowBackdrop::Mica` + 透明窗口 + 根透明背景，仅在 `gfs_platform::supports_mica()` 且
  未传 `--opaque-window` 时启用；其余情况根填充 `window-bg`。
- 根布局：
  - 48px 标题栏；
  - `row`（导航 + `col`(页面 + 状态栏)）；
  - 覆盖层顺序：页面 → 对话框 → Toast → Token 菜单 → 表菜单。
- 页面入场：160ms，`opacity 0.4→1`、向上 6px；`reduce motion` 时直接落位。

## 6. 视觉实现

### 6.1 颜色

`theme.json` 的 sRGB 颜色解析后转换为 **线性 RGB**（Rune `Color` 存线性光）；混色/叠色/
提亮在 sRGB 空间计算后再转回线性，与 GPUI 的 `mix/blend/brightness` 口径一致。

- `remainder` 生成控制面更强底边；`control_edge` 用 `pin(3,None,3,-1)` 1px 线。
- 输入框：空闲 `layer_strong` + `stroke` + 更强底边；聚焦 2px accent 底边；有内容
  accent 55% 描边 + 淡 accent 面 + 1px accent 底边。
- 表格固定表头/固定列使用不透明预合成色（`blend(window-bg, layer)`），保证滚动时行不
  透底。

### 6.2 字体与图标

- `AppSpec::families = (SANS, MONO)`，SANS 为与 GPUI 相同的 CSS 回退链。
- `TextStyles` 统一 400 字重；正文 13、标签 12、表头汇总 15、页标题 20、指标数字 22/330。
- `display_*` 使用 `TextStyle::optical_size(size)` 取 Segoe UI Variable 的 display 光学尺寸。
- 文本栅格使用 `FontSmoothing::DirectWrite`（Rune 为 Windows/Chromium 提供的 DirectWrite
  + Skia gamma 模式）。实测 DirectWrite / WindfoilChromium / ClearType / WindfoilRgb / Off
  五种模式，头部整体差异相差 ≤0.2%、文本区域相差 ≤2%，没有一种能消除与 GPUI 的字形差异；
  保留语义最匹配的 DirectWrite。
- 图标直接使用 GPUI Kit 资产中的 Lucide SVG（同路径/描边），`Icon::svg` 静态内嵌；
  窗口按钮的黑色填充图标通过 `icon_one_color()` 着色。

### 6.3 分段控件

- 轨道 2px 内边距、2px 间隔、6px 圆角、1px 描边、layer 底。
- 选项 26px 高、4px 圆角、图标/文字/计数；选中胶囊 5px 圆角、control_checked 面、
  1px 描边、亮色不透明面加 1px 阴影。
- 选中项几何通过 `El::on_layout` 回填，切换时以 250ms 的 Fluent 曲线滑动；首次布局不滑动。

### 6.4 动效与图标动作

- 导航指示条 220ms、详情栏 200ms、页面 160ms、分段 250ms，均使用 GPUI 的 cubic-bezier。
- 图标悬浮动效按图标语义选择 Spin/Swing/Nudge/Pop/Blink，时长 240–620ms，结束后精确
  回到静止姿态；`cx.is_reduced_motion()` 时禁用。
- Spinner：10 点方向实心点 + 细环，1.2s/圈；由 Live/帧唤醒驱动。

## 7. 表格

### 7.1 结构

```
col#table-body [scroll_xy, on_scroll_offset]
  col [width = 全部列宽]
    row#table-header [sticky_top(0), 底边 1px]
      select 36px [sticky_left(0)]
      name   280px [sticky_left(36)]
      status / updated / description / homepage
    col [growth(GrowthSpec), virtual_rows(500, 30)]
      row#row-{id} [fill = 普通/悬停/同步选中/详情选中]
        select / name / …
```

- 垂直虚拟化只挂载可视区 + 2 个视口 overscan；`virtual_rows_version` 由表格数据指针、
  详情 id、同步选中集合、悬停行、详情栏开关构成，保证同步/详情变化时已挂载行重绘。
- 固定表头与固定列使用 `sticky_top/sticky_left`，并填不透明行底色，滚动内容从下方穿过。
- 行高 30px、表头 52px；表头两行：15px 汇总 + 12px 列名 + 排序箭头。
- 选中行 3px accent 左条绘制在单元格之后，避免被固定列覆盖。

### 7.2 滚动条

不使用框架滚动条包装（它会把 viewport 高度变成 0）。应用自绘：

- 10px 透明轨道；滑块 4px（悬停 6px），圆角 2px，最小 17px，常显。
- 位置/长度由 `ScrollPos` 计算，写入 `Live<[f32;4]>`，滚动帧只走 Live 更新，不重建视图。
- 滑块可拖动：`Tx::scroll_bar_to` 按指针位置滚动，源标记为 Direct；竖向/横向在右下角
  互让 10px。
- 轨道空白处按下不再定位滑块，而是翻一页：竖向使用 `Tx::scroll_page`（90% 视口、夹紧），
  横向按 90% 视口计算后 `scroll_to_x`；本次手势内的后续移动不转成拖动。
- 滚轮/触摸板/Shift+滚轮由 Rune 的 scroll viewport 原生处理；启动时显式配置
  `wheel_line(100.0)`、`wheel_glide(true)`、`WheelCurve::Chromium`，与 GPUI 的每格
  100px/6–12 帧/`cubic-bezier(0.42, 0, 0.58, 1)` 对齐。

### 7.3 列交互

- 表头按下位置距右缘 ≤4px 判定为列宽拖拽；否则为换位拖拽。
- 列宽拖拽直接写 `settings.repo_table.widths` 并按 min/max 收口，松手后保存；拖动期间
  在列右缘画 2px accent 指示线。
- 换位先把单元格内指针坐标换算到固定列右缘，再与可移动列的累计宽度比较得出目标下标，
  松手调用 `state.move_column`；修正了此前直接与全局坐标比较导致落点偏右的问题。
- 目标下标与起始列不同时，在表头绘制 2px accent 插入线：右移画在被跨过列的右缘，
  左移画在目标列左缘；起始列本身不画，避免拖动一开始就出现误导线。
- 悬停列右缘时绘制 40px 高的 accent 指示线并把光标改为 `ResizeColumn`；双击同位置按
  可见行测量并自适应列宽（`Effect::FitColumn`）。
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

- 菜单：250px 面板、4px 内边距、1px 更强描边、8px 圆角、不透明 flyout、30px 行高、
  10px 图标/间距，子菜单左右翻转并夹在窗口内。
- 对话框：全窗口 0.28 黑色遮罩（吸收点击）、440px 面板、20px 内边距、16px 间距。
- Toast：右下 20/42px、360px、8px 圆角、tip 面、阴影、12px 文本、5s。
- Token 菜单：导航底部向上展开，32px 行高、当前项 3px accent 指示条。

## 10. 持久化与互操作

- 复用 `SettingsStore`/`VaultStore`，路径与 GPUI 相同。
- 保存：主题、字号、并发、导航展开、详情栏显示/宽度、窗口 bounds、起始页、列布局。
- 不保存：搜索、筛选、排序、勾选、详情选择、显隐、菜单/对话框状态。
- 窗口 bounds 以逻辑点写回；实测把窗口移到 (100,100) 后保存为 `x=106.857, y=100`，
  与 GPUI 保存内容原点（含 12px 不可见边框的 6.86pt 偏移）的口径一致。

## 11. 验证方法

- **元素树/截图**：Rune 无头渲染（`--snap`、`--tree`）在 1180×760、scale 1/1.75 下输出
  PNG 与 JSON；对照 GPUI 真实窗口的 DPI-aware `PrintWindow` 截图做并排与像素差。
- **脚本输入**：`--script` 驱动点击、右键、拖拽、滚轮、键盘、IME，验证排序、菜单、
  列宽/换位、详情拖拽、搜索过滤、检查/同步、Token 保存、主题切换。
- **性能**：quick/release 二进制，外部 PowerShell 采样启动到窗口可见、5s/10s Working Set
  与 Private；无头 `--script` 记录帧 CPU p50/p95；空闲 10s 检查无持续重绘。
- **回归**：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、
  `cargo test --workspace`、`cargo build --release`。

## 12. 验证结果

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

