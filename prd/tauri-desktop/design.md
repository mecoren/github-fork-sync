# 设计文档：Tauri 桌面端（与 GPUI 端 1:1 对等）

## 1. 总体结构

```
crates/gfs-session/        跨端状态机与视图数据（唯一行为来源，UI 无关）
apps/desktop-gpui/         GPUI 端：Session 的薄适配层（渲染/输入/窗口）
apps/desktop-tauri/
  src/                     React 前端：渲染、样式、动效、交互表现
  src-tauri/               Tauri 壳：命令、事件、窗口、持久化、CLI
```

依赖方向（无环）：

```
gfs-model ──┬─> gfs-github ──> gfs-runtime ──┐
            ├─> gfs-fixture                  ├─> gfs-session ──> apps/*
gfs-settings ──> gfs-vault ──────────────────┘
gfs-platform ──────────────────────────────────┘
```

## 2. `gfs-session` 设计

### 2.1 职责

- 持有全部跨端状态：page、nav_expanded、Vault、Settings、repos/view/statuses/counts、sync_selected、detail_id、query、only_forks、filter、sort、loading/checking/syncing/progress/session、editing/revealed_token、dialog、table_menu、token_menu_open、toast、last_sync、fixture、viewport_width、table_width、`Arc<TableData>`。
- 提供与 `app.rs` 同语义的变更方法，返回 `Effect`（异步任务、剪贴板、URL、焦点、toast 定时、列宽自适应）。
- `apply_events(Vec<AppEvent>)` 处理加载/检查/同步事件；session 过滤、16ms 批处理由适配层负责调度。
- 用 `DirtyArea` 标记变更区域，供 Tauri 端生成增量 patch；GPUI 端忽略。
- CLI 契约 `Cli::parse()`：`--theme`、`--page`、`--fixture`、`--opaque-window`。

### 2.2 迁移清单（自 `apps/desktop-gpui/src`）

| 来源 | 去向 |
|---|---|
| `app.rs` 状态字段与全部方法 | `gfs_session::Session` |
| `ui/repo_table.rs` 的 `RowCells/TableData/default_width/min_width/max_width/column_label/column_description/sort_key_for/visible_keys/reordered_order/cell_text/repo_details_text` | `gfs_session::table` |
| `ui/table_menu.rs` 的 `TableMenuAction/TableMenuItem/TableMenu/header_items/row_items` | `gfs_session::menus`（图标以 `MenuIcon` 枚举表达） |
| `ui/toasts.rs` 的 `ToastKind/Toast`、`ui/dialogs.rs` 的 `Dialog/DialogKind` | `gfs_session` |
| `app.rs` 的 `step_index/toggled_detail/clamp_details_width/table_name_width_for/table_area_width/segment_style` | `gfs_session`（含测试） |
| `theme.rs` 的 `mix/remainder/bezier` 公式 | 保留在 GPUI；Tauri 用构建期脚本预处理为 CSS 常量 |

不迁移：输入框/表格实体、窗口句柄、`repo_header_bounds`、列缘悬停/拖拽状态、滚动/悬停/动画/拖拽几何、渲染。

### 2.3 Effect

```rust
pub enum Effect {
    StartLoad  { session: u64, token: String, concurrency: usize },
    StartCheck { session: u64, token: String, rows: Vec<RepoRow>, concurrency: usize },
    StartSync  { session: u64, token: String, rows: Vec<RepoRow>, concurrency: usize },
    CopyText(String),
    OpenUrl(String),
    FocusSearch,
    ToastShown(u64),      // 适配层安排 5s 后 ClearToast
    FitColumn(String),    // 前端测量文本后回传列宽
}
```

### 2.4 GPUI 适配

`ForkSyncApp` 持有 `pub session: Session` 并实现 `Deref<Target = Session>`，UI 层字段读取基本不变；原方法保留同名签名，内部改为 `session.xxx()` + 执行 Effect + 同步表格实体（`TableData`/选中/滚动）+ `cx.notify()`。验证：现有测试全绿、fixture 截图与改造前逐像素一致（文本区域除外）。

## 3. Tauri 壳（`src-tauri`）

### 3.1 依赖

`tauri = "2"`、`tauri-build = "2"`、`gfs-*`、`serde`、`serde_json`、`async-channel`、`arboard`（剪贴板）、`open`（浏览器）；复用 `build-support/windows-runtime.rs`（静态 VC 运行时）。

### 3.2 IPC

- `get_snapshot() -> SessionSnapshot`：首帧全量（用户、仓库 cells 等均已在 Rust 侧格式化）。
- `dispatch(cmd: Command) -> Vec<StatePatch>`：同步返回，保证点击→状态顺序；`Command` 覆盖 Section 2.1 的全部变更（含 `ApplyEvents`、`ViewportChanged`、`ClearToast`、`SystemThemeChanged`、`Ready` 由前端单独调用）。
- 后台事件：`AppEvent` 16ms 批处理 → `session.apply_events` → `emit("state://patch", patches)`。
- 增量 patch 按 `DirtyArea` 生成：Page/Settings/Vault/Query/Selection/Rows/Progress/Toast/Dialog/Menu/TableLayout/Form。状态流式更新只下发变化行（按 row id diff），避免每批重传 500 行。
- Token：快照只含掩码值；`reveal_token(id)` 与 `edit_token(id)` 按需下发明文；`Form` patch 通知前端清空/填充表单。

### 3.3 窗口

1180×760 居中、min 980×640、`decorations:false`、`transparent:true`、`shadow:true`、`visible:false`；首帧渲染后 `ready()` 显示并聚焦。按 `Settings.window` 恢复位置/尺寸/最大化；`Resized/Moved` 400ms 防抖保存，退出保存。Mica：`gfs_platform::supports_mica()`（Win11 22H2+ 且未传 `--opaque-window`）→ `set_effects(Mica, followsWindowActiveState)`；无论是否启用 Mica，Web 内容根背景都由 `--window-bg` 不透明填充，与 GPUI 的 RootPlugin 一致（否则暗色会透出壁纸色调）。自绘标题栏 46×32 按钮：最小化/切换最大化/关闭经 Window API；拖动与双击最大化用 `data-tauri-drag-region`。

### 3.4 构建集成

- 根 `Cargo.toml`：`members` 加 `"apps/*/src-tauri"`；`default-members` 保持 `apps/desktop-gpui`。
- `src-tauri/build.rs`：静态 VC 运行时 + `tauri_build`；若 `../dist` 不存在则创建空目录，保证 `cargo test --workspace` 在未构建前端时也可编译（release 构建前必须 `pnpm build`，README 明示）。
- `pnpm tauri build`（bundle 关闭）与 `pnpm build && cargo build --release -p github-fork-sync-tauri` 均需验证。

## 4. 前端设计（React）

- 单 store（snapshot + patch reducer）+ `useSyncExternalStore`；行组件 `memo` 按 cell 引用比较；虚拟列表只渲染可见行。
- 文件：`styles/tokens.css`（light/dark CSS 变量与派生色常量）、`styles/base.css`（字体栈、tnum、行高、滚动条隐藏）、`src/ipc.ts`、`src/store.ts`、`components/{TitleBar,Nav,Metrics,RepoView,RepoTable,Details,Dialogs,Toasts,Menu,StatusBar,Segmented,Button,Input,Tooltip,Icon,Spinner}`、`pages/{ReposPage,TokensPage,SettingsPage}`、`motion/{iconMotion,scrollGlide,pageEnter,segmented}.ts`。
- 所有文案/时间/状态/掩码/汇总来自 Rust；前端不做排序、筛选、格式化。

### 4.1 视觉规格（以 `theme.rs` 与 `ui/*.rs` 为准；`theme.json` 的 layout 段为 Argus 遗留，不采用）

| 项 | 值 |
|---|---|
| 字号/行高/字体 | 13px 基准 ×0.8–1.5；1.4；`Segoe UI Variable Text/Display` → `Segoe UI` → `Microsoft YaHei UI` → `Yu Gothic UI` → `Meiryo` → `Segoe UI Symbol`；mono `Cascadia Mono/Code/Consolas`；`tnum` |
| 布局 | 标题栏 48、导航 184/48、页面内边距 12、指标带 78（上下 12）、状态栏内容高约 30、表格工具栏 48、表头 52、行 30、详情 348（300–560）、对话框 440、toast 360、菜单 250 |
| 控件 | 按钮/输入框 32 高、圆角 4；分段轨道圆角 6/选项 26 高；复选框 16（圆角 4）；标题按钮 46×32；菜单行 30；toast 圆角 8 |
| 色板 | `theme.json` light/dark；`control_edge = remainder(stroke, stroke-strong)`；surface = window-bg 上叠 layer；输入面 filled = mix(control, accent, 0.09)；hover 淡色 = mix(layer_strong, accent, 0.05)；由构建脚本按 GPUI 公式预计算 |
| 滚动条 | 轨道 10px 透明；滑块 4px/圆角 2/内缩 3/最短 17；悬停 6px/圆角 3/内缩 2；常显 |
| 动效 | 页面 160ms（1-(1-t)³，透明度 0.4+0.6t，上移 6px）；导航指示条 220ms；分段胶囊 250ms `ease_move(0.33,0,0.1,1)`；详情 200ms/拖动 0ms；Orbit spinner 1200ms 匀速；图标动效见 `icon_motion.rs`（Spin/Swing/Nudge/Pop/Blink/Enter，260–620ms，`sin(π·ease_enter(t))`）；toast 5s；事件批处理 16ms；窗口保存防抖 400ms |
| 滚轮 | 行滚动 100/3 px 每行，6–12 帧（Chromium kInverseDelta），cubic-bezier(0.42,0.42s,0.58,1)，可中途接力，设备像素对齐；像素滚动即时应用 |
| 阴影 | toast `shadow_lg` 取自 gpui-kit 规格；分段胶囊 0 1px 2px rgba(0,0,0,.08)（仅当胶囊面不透明） |

## 5. 功能对照矩阵（两版逐项验证）

| # | 功能 | GPUI 触发 | Tauri 等价实现 |
|---|---|---|---|
| 1 | 启动/恢复窗口 | `Settings.window` + observe bounds | 同左（400ms 防抖、退出保存） |
| 2 | Mica/不透明 | `WindowBackgroundAppearance` | `set_effects` + 不透明根背景（同 GPUI RootPlugin） |
| 3 | 主题 | 系统/亮/暗 + `--theme` | 同左（Tauri window theme 监听） |
| 4 | 页面切换 | 导航/`--page`/Ctrl+1/2/3 | 同左 + 160ms 入场 |
| 5 | 导航折叠 | 点击/`Ctrl+B` | 同左（220ms 指示条） |
| 6 | Token 菜单 | 侧栏底部/空态跳转 | 同左（向上展开、选中指示条） |
| 7 | 搜索 | 输入→即时过滤；Ctrl+F、`/`、Esc 清空 | 同左 |
| 8 | Fork/全部、状态筛选 | 分段控件 + 计数 | 同左（紧凑层级 940/700） |
| 9 | 排序 | 表头点击/菜单升序降序 | 同左（同键切换方向） |
| 10 | 虚拟表格 | 500 行滚动/状态更新不整表重绘 | 同左（虚拟化 + 行级 patch） |
| 11 | 列拖宽 | 列缘拖拽 + 2×40 指示线 + 列宽持久化 | 同左（结束回传列宽） |
| 12 | 列换位 | 拖动表头 | 同左（幽灵按 gpui-kit 规格） |
| 13 | 列隐藏/恢复 | 表头右键「选择列…」 | 同左（名称列不可隐藏） |
| 14 | 自动宽度/全宽 | 菜单开关 | 同左（名称列吸收剩余空间） |
| 15 | 列宽自适应 | 双击列缘/菜单 | 前端文本测量，公式同 `fitted_width` |
| 16 | 表头右键菜单 | 排序/隐藏/自适应/选择列/自动/全宽/重置 | 同左（250px、30 行、子菜单） |
| 17 | 行右键菜单 | 详情/打开/复制子菜单/检查/勾选/同步/全选 | 同左（复制文案逐字一致） |
| 18 | 行选择与详情 | 点击切换、详情栏展开/收起、左缘 3px 条 | 同左 |
| 19 | 同步勾选 | 复选框/全选/空格 | 同左（三态表头） |
| 20 | 详情栏 | 348px、拖宽、双击复位、内容/状态/错误块/信息行/主页链接/三按钮 | 同左 |
| 21 | 检查状态 | 全部可见 Fork/单仓库、进度、toast | 同左（`Phase::Check`） |
| 22 | 同步 | 勾选→确认框→执行、冲突/失败文案、统计 | 同左 |
| 23 | fixture | 500 行、演示 Token、模拟检查/同步结果 | 同左（同文案） |
| 24 | Token 管理 | 添加/编辑/取消/掩码/显示/设为当前/删除确认 | 同左（DPAPI、共享 tokens.dat） |
| 25 | 设置 | 主题/字号/并发（2/4/8） | 同左（字号只缩放文字） |
| 26 | 键盘 | Esc/Ctrl+F/B/1/2/3/A/C/Shift+C/`/`/Space/方向/Home/End/PgUp/PgDn | 同左（输入态判断一致） |
| 27 | 状态栏 | Token/仓库数/进度条/已选/并发 | 同左 |
| 28 | 减少动效 | `cx.reduce_motion` | `prefers-reduced-motion` |

## 6. 构建与文档

- 新增 README「应用一览」两行、两套启动/开发/构建命令、前置条件（Rust 1.100、Node 24/pnpm、WebView2、MSVC）、数据位置、目录结构。
- AGENTS.md「已知边界」补充：Tauri 端依赖系统 WebView2；`gfs-vault/gfs-platform` 仍为 Windows 专用。
- `.gitignore`：`node_modules/`、`apps/desktop-tauri/{dist,src-tauri/gen}`。

## 7. 验证与性能

1. 静态：fmt/clippy/test（workspace）、`tsc --noEmit`、`vite build`。
2. 视觉：两版同窗口与设置，fixture 逐状态截图（Phase 0 基线 + 完成后复拍），`pixelmatch` 差异图；非文本区域逐像素一致，文本区域并排评审；125%/150% 缩放抽查。
3. 性能（release，3 次中位数）：启动（PresentMon 首帧/窗口可见）、内存（进程树私有工作集，含 WebView2 子进程）、帧率（脚本滚动与 500 条状态更新）、交互延迟（点击→区域变化，±10ms）。数据与本计划结论写入本文档附录；若内存/冷启动劣于 GPUI，报告差距与优化项（WebView2 启动参数、首帧后显示等）。
4. 产物：`target/release/github-fork-sync.exe`、`target/release/github-fork-sync-tauri.exe`；截图与基准数据仅存 `/.screenshots/`。

## 8. 已知差异

1. Win11 贴靠布局浮出（原生 HTMAXBUTTON）无法在 Tauri 自绘标题栏复现；其余窗口交互一致。
2. 文本抗锯齿/字形差异；同字体、同字号、同字重、同行高、同 tnum。
3. WebView2 依赖与多进程内存/冷启动成本。
4. 设置页「关于」副标题为 Tauri 文案。

## 9. 验证记录（2026-12-05）

### 9.1 静态检查

- `cargo fmt --check`、`cargo clippy --workspace --all-targets`：通过（0 warning）。
- `cargo test --workspace`：通过，53 个单元测试 + doc-tests（gfs-session 20 个，GPUI 12 个，其余见各 crate）。
- `pnpm run typecheck` / `pnpm run build`：通过；产物 `dist/assets/index-*.js`。
- `cargo build --profile quick -p github-fork-sync-tauri --features custom-protocol`：产出
  `target/quick/github-fork-sync-tauri.exe`，可独立运行（嵌入 dist）。
- `pnpm tauri build --debug --no-bundle`：通过，Tauri CLI 自动启用 `custom-protocol`。
- `cargo build --release -p github-fork-sync-tauri --features custom-protocol`：已实际构建成功，
  产物 `target/release/github-fork-sync-tauri.exe`（5.8 MB，LTO + strip），独立运行验证通过。

### 9.2 视觉对比方法

- 两版均以 `--fixture --opaque-window` 启动（排除 Mica 活动/非活动状态的系统色调差异），窗口 1180×760 逻辑像素、175% 缩放。
- 使用 `apps/desktop-tauri/scripts/capture-window.ps1` 抓取物理像素窗口截图；
  `apps/desktop-tauri/scripts/visual-diff.ps1` 做逐像素对比。
- 已对比：仓库页（含详情栏、选中/勾选行、工具栏、指标带）、令牌页、设置页、同步确认框、表头右键菜单。
- 结果：布局、色板、字体尺寸、图标、边框、滚动条与菜单结构与 GPUI 截图一致；背景色逐像素相等
  （`#fafcff`/`#fdfeff`/`#feffff` 等在两张图中完全一致）。
- 对齐后仍存在差异的像素集中在文本字形边缘、1px 边框/圆角与 1px 分割线上：前者来自 DirectWrite 与
  Chromium 的抗锯齿差异；后者来自 175% 缩放下 GPUI 按 1.75 物理像素解析边框、Chromium 做设备像素吸附。
  两版在 100% 缩放下该差异会消失。

### 9.3 功能冒烟

- fixture 启动：500 个仓库 / 416 个 Fork，默认选中 3 个 Fork、详情指向 `rust-lang/sample-repo-001`；
  toast「已加载 500 条模拟仓库（fixture 模式）」按 5 秒消失。
- 交互（通过截图坐标点击真实窗口）：选中行 → `SelectDetail`；点击「同步选中」→ `RequestSync` → 确认框；
  表头右键 → `OpenHeaderMenu { key: "name" }` → 菜单项/禁用/勾选状态与 GPUI 一致。
- `--page tokens|settings|repos`、`--theme`、`--opaque-window`、`--fixture` 均按 GPUI 口径生效。
- 主题切换按钮、`Ctrl+B`（导航折叠/展开）、设置页导航切换、窗口化尺寸跨重启恢复均已实测；
  最大化/最小化/关闭使用 Tauri Window API 与 GPUI 的窗口控制行为一致。

### 9.4 实施中发现并修正的问题

1. Tauri dev 构建按约定加载 `devUrl`，`cargo run -p` 需先启动 Vite；README 已按此描述。
2. Tauri 窗口隐藏时 `scale_factor()` 可能为 1.0，按逻辑尺寸恢复会把窗口缩小 1/DPI；
   已改为用目标显示器缩放把逻辑尺寸换算成物理像素后再 `set_size/set_position`。
3. Tauri v2 的 CSP 需要 `connect-src ipc: http://ipc.localhost` 才能完成 IPC；已加入。
4. `Session::view` 存仓库下标，前端按仓库 id 渲染；IPC 的 `view` 字段改为 id 列表。
5. 令牌页「添加 Token」卡片在 GPUI 中是列布局，Tauri 初版误用设置卡片行布局；已改为 `.token-add-card`。
6. 窄窗口下同步按钮首次误用 accent 色调；已与 GPUI 的 `tool_button`（plain）对齐。
7. Tauri 的 dev/prod 由 `tauri/custom-protocol` feature 决定，不是 `debug_assertions`；
   直接 `cargo build` 会按开发模式加载 `devUrl`。README、quick/release 构建命令均已显式加该 feature。
8. 最大化/最小化时窗口坐标与尺寸不代表窗口化状态：保存逻辑只写窗口化尺寸 + `maximized` 标志，
   最小化时跳过保存；恢复时先按显示器缩放设置窗口化尺寸，首帧显示后再最大化。
   视口宽度换算统一使用显示器缩放，避免最大化时 `scale_factor` 退回 1.0 导致布局错乱。
9. 暗色 + Mica 时 DWM backdrop 默认跟随**系统**主题，深色界面会透出浅色 Mica。已新增
   `set_native_theme` 命令：前端在应用主题/系统主题变化时同步窗口 DWM 主题。
10. 仅同步 DWM 主题仍与 GPUI 不一致：GPUI 的根表面由 gpui-component 的 `RootPlugin` 固定绘制
   主题背景色，Mica 只在窗口圆角边缘可见，暗色实际是纯 `window-bg`（#0b0d12）；Tauri 初版让
   `html/.app` 在 Mica 模式透明，桌面壁纸的蓝灰色调透了出来。已移除透明规则，根背景始终使用
   `--window-bg`。实测暗色 (11,13,18)、亮色 (250,252,255) 均与 GPUI 截图逐像素一致。

### 9.5 已知差异（与实现无关或平台固有）

1. Windows 11 贴靠布局浮出无法在 Tauri 自绘标题栏复现（原生 HTMAXBUTTON 命中）。
2. 文本抗锯齿/字形渲染差异；同字体、同字号、同字重、同行高、同 `tnum`。
3. 175% 等分数缩放下 1px 边框的物理像素吸附差异。
4. WebView2 运行时依赖与多进程内存/冷启动成本（实测见附录）。
5. 设置页「关于」副标题使用 Tauri 文案。

## 10. 性能实测（quick profile，2026-12-05）

环境：Windows 11 x64（build 26300），显示缩放 175%（物理 3864×2058，逻辑 2208×1176），WebView2 158.0.4370.45，
两版均使用 `--fixture --opaque-window`，窗口 1180×760 逻辑像素，3 次运行取中位数。
启动口径：进程启动 → 出现 >200×200 的可见主窗口；GPUI 在创建窗口时即显示，Tauri 在首帧后显示（对 Tauri 更严格）。

| 指标 | GPUI | Tauri | 结论 |
|---|---|---|---|
| 启动（中位数） | 1685 ms（3472 / 685 / 1685） | 1405 ms（1405 / 1138 / 1440） | Tauri 略快 |
| 私有内存（8s 空闲） | 74.7 MB | 267.5 MB（267–362） | Tauri 约 3.6×，WebView2 架构成本 |
| 工作集（8s 空闲） | 87 MB | 400 MB（400–421） | 同上 |
| 进程数 | 1 | 7 | 应用 17 MB + WebView2 约 240 MB 私有 |

- 内存差距来自 WebView2 的浏览器/渲染器/GPU/崩溃收集等多进程，无法通过前端代码消除；
  已启用 Tauri 官方建议的启动参数（关闭 msWebOOUI/msPdfOOUI/msSmartScreenProtection），
  并采用“首帧后再显示窗口”减少白屏时间。
- 启动数据方差较大（首次冷启动更慢），报告中保留全部样本；两版均在同一台机器、同一缩放比例下测量。
- FPS 与点击→画面延迟：本机未安装 PresentMon，未取得可信的呈现帧时间序列；两版均使用系统合成器
  （60 Hz 及以上），滚动/动效均以 rAF/CSS 合成层驱动。建议后续用 PresentMon 对脚本化滚动与 500 行状态
  更新做同口径测量，再把数据补入本节。未测项目不声称优于 GPUI。

## 11. 布局对齐审计（2026-12-08）

- 横向滚动可用宽度在纵向滚动条出现时扣除 10px，最后一列不再被常显滚动条遮挡。
- 表头列缘命中时给 `.table-header` 加 `.resizing`，`.th-hit` 显示 `col-resize`；与 GPUI 的列缘 resize 行为一致。
- 已知差异（Snap Layouts、WebView2 内存、字形栅格、1px 吸附）保持不变。

### 第二轮复核（2026-12-08 晚）

- 逐项核对标题栏 48、导航 184/48、页面 12、指标 78、工具栏 48、表头 52、行 30、详情 348（300–560）、选择列 36、名称 280（180–900）、单元格 10，均与 GPUI 一致；本轮无代码改动。
- `tokens.css` 的 `--status-height: 30px` 未被引用且与共享 30.8 不一致，仅记录、不删除（既有死变量）。
- `tsc --noEmit` 通过；`vite build` 仍因本机缺少 rolldown 原生 binding 无法执行。
