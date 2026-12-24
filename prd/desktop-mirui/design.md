# 设计文档：mirui 桌面端

## 1. 技术栈与模块划分

```
apps/desktop-mirui/
  src/
    main.rs            二进制入口（release 隐藏控制台）
    lib.rs             启动引导、App 装配、CLI、事件泵、窗口同步
    app.rs             AppState 的 mirui Model 封装：响应式字段 + 全部命令
    theme.rs           gfs-skin -> mirui Theme（3 皮肤 × 2 明暗）与系统明暗
    effects.rs         Effect 执行（链接、剪贴板、搜索聚焦、FitColumn）
    ui/
      mod.rs
      shell.rs         标题栏、导航、状态栏、页面容器、Token 菜单
      repos.rs         仓库页：页头、指标、工具栏、空态
      table.rs         虚拟化表格：表头/行/列宽/列序/滚动/菜单入口
      details.rs       详情栏
      tokens.rs        令牌页
      settings.rs      设置页
      overlays.rs      表头/行/链接/皮肤/浏览器菜单、对话框、Toast
      widgets.rs       通用基元（按钮、分段、图标、徽标、点阵数字、空态）
```

- 状态机全部来自 `gfs_state::AppState`；UI 层只读取快照并调用其方法，效果统一走 `Effect` 队列。
- `gfs_state::AppState` 不实现 `Clone`，因此封装在一个 `#[model] struct MiruiApp` 中；对外暴露少量 `#[observe]` 字段（`rev`、`page`、`only_forks`、`filter`、`sort`、`query`、`loading`、`checking`、`syncing`、`progress`、`toast`、`dialog`、`menu_rev`、`skin`、`theme`、`font_scale`、`concurrency`、`nav_expanded`、`details_shown`、`details_width`、`table_width`、`scroll_key` 等）作为订阅点，每次 `AppState` 变更后 `bump()` 递增 `rev` 并同步字段。列表/表格内容在 `${ ... }` 表达式中读取 `rev()` 后从状态机取快照（`Arc` 零拷贝）。

## 2. 响应式与渲染策略

- mirui 是保留式 ECS + 脏区重绘：`ui!` 构建的组件树常驻；`$` 绑定监听 `#[observe]` 字段并在变化时只标记相关属性。
- 表格采用「固定行高 + Scroll 容器 + 可视窗口切片」虚拟化：
  - `Scroll` 容器 `content_height = rows * 30`，`content_width = total_columns_width`，方向 `Both`，非弹性。
  - `ScrollChanged` 写回 `scroll_y` / `scroll_x` 到 Model；可视范围 `start..end` 由 `scroll_y` 与视口高度（由 `SizeChanged` 或常量估算）计算。
  - 可视行以 `position: Absolute` 置于内容层的 `top = row_index * 30`，横向由各列固定宽度累加；同一可视范围内滚动由框架移动内容，不触发重建。
  - 列表变化时仅重建可视行（`walk` 可视索引）；列结构变化（隐藏/顺序）在可视行内自然重建。
- 视口宽度通过根节点 `SizeChanged` 写入状态；页面/详情栏/指标/工具栏布局全部由响应式宽度推导。
- 字体缩放：所有字号乘 `font_scale` 后取整到 0.5；行高保持 30（与 GPUI 表格一致）。

## 3. 主题与皮肤

- `theme::register_all(app)` 为 3 套皮肤 × 2 种明暗注册 6 个 Theme（ID：`gfs-{skin}-{dark|light}`），颜色映射到 mirui 语义 token 与一组自定义 token：
  - 语义映射：`Surface=canvas`、`OnSurface=ink`、`SurfaceVariant=surface2`、`OnSurfaceVariant=ink2`、`Outline=hairline_strong`、`Primary=action`、`OnPrimary=on_action`、`Secondary=action_hover`、`Tertiary=accent`、`Success=ok`、`Error=urgent`、`Shadow=shadow`。
  - 自定义：`gfs.canvas/surface1/surface2/hairline/hairline_strong/ink/ink2/ink3/hover/press/control/control_hover/accent/accent_ink/on_accent/action/on_action/action_hover/action_active/dot_off/paper/on_paper/red/ok/warn/urgent/on_urgent/flyout/tip/scrim/scroll_thumb/...`；组件色 `gfs.choice_*`、`gfs.input_*`、`gfs.nav_*`、`gfs.toast_*`、`gfs.menu_*`；材质色 `gfs.glass_*`、`gfs.air_*`、`gfs.rim_*`、`gfs.jade`、`gfs.ember`。
- 皮肤切换/明暗切换时通过 `commands.set_theme("gfs-...")` 切换并重绘；系统明暗启动时读取 Windows `AppsUseLightTheme` 注册表，运行期通过定时器（1s）轻量轮询（仅当偏好为 System 时）以模拟系统主题变化。
- 形状/图案令牌（圆角、flat、dot matrix、glass）由 `theme::SkinView` 资源提供，每次皮肤切换后更新。

## 4. 应用引导与事件循环

```rust
let surface = WgpuSurface::builder()
    .title("GitHub Fork 同步").size(1180, 760).min_size(980, 640)
    .vsync(true).build()?;
let mut app = App::builder(surface)
    .config(AppConfig::desktop())
    .build();
```

- 启动顺序：日志 → 读 settings → 解析 CLI → 读 vault → `AppRuntime::new()`（双向 channel）→ 构建 Model（`AppState::with_options`）→ 注册主题/资源 → `compose` 根节点 → 安装 App 级事件（Key、PointerDown 右键、TextEditing Changed）→ fixture/load。
- 事件泵：`App::on_event` 回调无法直接访问后台 `Receiver` 以外的状态时，使用 `app.add_system` 每帧系统：`state.pump_events()` 若收到事件则 bump；同时检查 `toast` 过期、`effects` 队列、窗口尺寸/位置变化（防抖 400ms）、主题变更（系统明暗轮询）、fx 动画推进。系统只在有变化时触发响应式更新，静止时 mirui 自动停在 Idle。
- 退出：`Quit` 通知/窗口关闭时保存设置（`AppState::save_settings`）。

## 5. 交互实现映射

| GPUI | mirui 实现 |
|---|---|
| 悬停/按压态 | 内置 Button/Switch/Checkbox 自带 `WidgetState`；自绘可交互 `View` 使用 `HoverChanged` + `Pressed/Released` 写 Model 或直接用 `Button` 样式 |
| 右键菜单 | 行/表头节点 `on PointerDown` 过滤 `PointerButton::Secondary`，用 `event.x/y` 打开状态机菜单 |
| 拖拽列宽 | 表头列缘 4px 热区 `DragStart/DragMove/DragEnd` + `PointerMove` 位置换算 |
| 拖拽详情栏 | 分隔条 `DragStart/Move/End` 调 `begin_details_drag/drag_details/end_details_drag` |
| 双击列缘 fit | `Tap(2)` 或连续 Tap 计数触发 `Effect::FitColumn` |
| 搜索框 | 共享 `TextDocument` Model（容量 512）+ `TextInput`，`TextEditing::Changed` 同步 query；`commands.focus` 聚焦（通过 `PointerFocus`/`FocusRequest` 或 `TextEditing` 请求） |
| 键盘 | `app.on_event(Key::EVENT, ...)` 换算 `PhysicalKey` 与 `KeyModifiers`；输入焦点态由 `FocusChanged` 维护 |
| 复制文本 | 隐藏的 `TextDocument` + 选中全部 + `commands.clipboard().copy(editor)`，或 surface 原生写；优先使用一个不可见但已挂载的 `TextInput` 代理实现任意文本写剪贴板 |
| Toast | 定时系统检查 `state.toast.deadline` |
| 对话框/菜单遮罩 | 根节点 `Stack` 顶层条件渲染全屏 `View` + 面板；`on Tap` 外部关闭 |
| 图标 | `Icon` + 内嵌 SVG path（复用 `resources/icons/*.svg`，由 build.rs 编译为静态路径或 runtime `Path`） |

图标方案：mirui `Icon` 使用 `path!` 编译期宏或 `Path` 运行时路径。为控制体积与构建复杂度，使用与 GPUI/CPUI 相同的 Lucide SVG 集合（`apps/desktop-cpui/resources/icons` 可复用为源，复制到 `apps/desktop-mirui/resources/icons`），通过 `build.rs` 生成 `icon_paths.rs`（`pub const ICON_*: &str`），运行时解析为 `Path` 并用 `Icon` 绘制。若解析开销明显，再优化为编译期路径常量（Phase 3）。

## 6. 测试与验证

- 单元测试：`theme` 映射（3 皮肤 × 2 明暗关键色与 GPUI 调色板一致）、表格可视切片计算、列宽约束、CLI 解析、`AppState` fixture 驱动冒烟。
- 集成/无头功能测试：使用 `App::headless` 或状态机直接驱动 fixture，验证筛选/排序/检查/同步/Token/设置/快捷键状态转换。
- 运行验证：`--fixture --theme dark --page repos|tokens|settings` 截图核对；可交互检查菜单、详情、列宽、拖拽。
- 性能验证：启动耗时、内存、500 行滚动帧时间、输入延迟；对比 GPUI 端记录数据。
- 命令：`cargo fmt --check`、`cargo clippy -p github-fork-sync-mirui --all-targets`、`cargo test -p github-fork-sync-mirui`、`cargo build -p github-fork-sync-mirui --release`（工作区级检查在最终验收执行）。

## 7. 风险与应对

| 风险 | 应对 |
|---|---|
| mirui API 与文档细节差异 | 以 `.tmp/mirui` 源码与 gallery 示例为准，先小步验证编译 |
| wgpu 首次编译耗时长 | 依赖已缓存；后续增量编译，必要时使用 `--profile quick` |
| 任意文本剪贴板无直接命令 | 挂载隐藏 `TextInput` 代理 + TextDocument 选中复制；验证无效则直接用 `Surface::write_clipboard`（需 crate 内构造，不可行时改用 Win32 `SetClipboardData`） |
| 自绘控件密度大 | 先保证功能完整，再逐项打磨视觉；共用 `widgets.rs` 基元保持一致性 |
| 500 行表格性能 | 固定行高虚拟化 + 可视行重建；避免每帧克隆全量数据（`Arc` 快照） |
