# 设计文档：GPUI 桌面端的 egui 1:1 复刻

## 1. 目标结构

```
apps/desktop-egui/                 # 新增 egui 桌面端，产物 github-fork-sync-egui.exe
  Cargo.toml
  build.rs                         # 静态 VC 运行时 + exe 图标/版本信息
  build-support/windows-runtime.rs
  resources/{app.ico, theme.json, icons/*.svg}
  scripts/{capture-window,compare-screenshots,measure-performance}.ps1
  src/
    main.rs / lib.rs
    app.rs                         # eframe::App + egui 交互状态 + 页面编排
    state.rs                       # 无 UI 依赖的状态机（app.rs 移植）
    state_table.rs                 # TableData/RowCells/列布局/菜单数据
    theme.rs / fonts.rs / icons.rs
    platform.rs                    # Mica/DWM、窗口边缘 resize、减少动效、AUMID
    bench.rs                       # --stats
    ui/{mod,layout,paint,widgets,scroll,titlebar,nav,statusbar,metrics,
        repo_page,table,details,tokens_page,settings_page,dialogs,toasts,table_menu}.rs
prd/desktop-egui-parity/{requirements,design}.md
```

不修改 `apps/desktop-gpui/**`；根 `Cargo.toml` 仅增加 egui 包的 dev profile 优化，`default-members` 保持 GPUI。

## 2. 关键技术决策

| 决策 | 选择 | 理由 |
|---|---|---|
| 共享逻辑 | 应用内复刻 `app.rs`，复用全部 `gfs-*` | 用户明确要求不改 GPUI；以逐方法移植与单测控制偏差 |
| UI 框架 | eframe/egui `=0.38.0`，默认 glow/OpenGL，`--wgpu` 可选 | 当前机器无独显，wgpu 软件适配器空 UI 就占约 628MB；glow 空 UI 约 85MB、完整 UI 约 140MB |
| 渲染器依赖 | vendor `egui_glow 0.38.0` + 根 `[patch.crates-io]` | 清华镜像 index 缺该版本，crates.io 已有源码；让 eframe 0.38 能启用低内存的 glow 后端 |
| 表格 | 完全自绘虚拟表格 | 固定列、两行表头、列拖拽/换位、边缘指示线等超出 `TableBuilder` 能力 |
| 滚动条 | 自绘常显滚动条 + 移植 Chromium 滚轮滑行 | 精确复刻 10/4/6px、最小长度、常显与手感 |
| 菜单/对话框/Toast | 自绘 `egui::Area` 浮层 | 复刻 250px/30px/4px/8px 菜单、440px 对话框与 Toast 样式 |
| 图标 | vendored Lucide SVG + resvg 栅格缓存 + Mesh 变换 | egui 无 SVG 渲染；缓存纹理保证滚动性能 |
| 字体 | 系统字体按族加载，TTC 用 ttf-parser 选 face | 保持 Segoe UI Variable/YaHei UI/Cascadia Mono 观感 |
| 窗口底色 | 主题底色始终不透明，同时设置 DWM Mica/暗色/圆角属性 | 实测 GPUI 的标题栏、导航与页面底色均为不透明主题色（#fafcff / #0b0d12）；OpenGL 透明表面会退化成系统边框灰 #f3f3f3，必须避免 |
| 构建 | eframe 默认特性裁剪；resvg 关闭文字/图片 | 降低启动与内存 |

依赖：`eframe`（`wgpu/accesskit/clipboard/links`）、`egui`、`resvg 0.46`、`ttf-parser 0.25`、`image 0.25`（png/ico）、`windows`（DWM/WindowsAndMessaging/Shell）、现有 `gfs-*` 与 workspace 依赖。

## 3. 状态移植

`state.rs` 保留 GPUI `ForkSyncApp` 的领域字段与命令，去掉 GPUI 实体/窗口类型：

- 数据：`repos/view/statuses/counts/sync_selected/detail_id/query/only_forks/filter/sort/loading/checking/syncing/progress/session/last_sync/fixture`。
- 持久化：`SettingsStore`、`Vault`、`VaultStore`；直接读写既有路径。
- 运行时：`AppRuntime` + `async_channel::Receiver<AppEvent>`；`pump_events()` 批量应用事件并按 `session` 丢弃过期事件。
- 命令：逐方法移植 `install_fixture/load_repos/check_status/check_single/request_sync/confirm_sync/apply_events/select_detail/show_detail/move_detail/select_all_visible/set_filter/set_sort/toggle_nav/toggle_details/...`。
- UI 解耦：
  - `Window` → `viewport_width: f32`；`table_width` 由 UI 每帧写入。
  - `cx.open_url/write_to_clipboard` → `Effect::{OpenUrl,CopyText,FocusSearch,FitColumn}` 队列。
  - 表格滚动位置不在 state 中，键盘移动详情时写 `pending_scroll_to_row: Option<usize>`，UI 消费并滚到视口顶部。
  - Toast 使用 `deadline: Instant`；UI 按剩余时间请求重绘。
- `state_table.rs` 移植 `RowCells/TableData`（预格式化文本，滚动帧不重复格式化）、列默认/最小/最大宽度、`reordered_order`、`cell_text/repo_details_text`、菜单项构造。
- 键盘：UI 负责把 egui 输入翻译为 `(key, modifiers, typing)` 并调用 state 的 `handle_key`；优先级与 `app.rs` 完全一致；被处理时从 egui 输入中消费该按键。

## 4. 渲染与交互

### 4.1 主题与字体

- `theme.rs` 解析与 GPUI 相同的 `theme.json`，构建 `Palette`（含 `surface`、`control_edge`、`status` 映射），提供 `bezier/ease_*` 与字号缩放。
- `fonts.rs` 在窗口创建阶段安装 `sans/display/mono` 三族：Segoe UI Variable Text/Display → Microsoft YaHei UI → Yu Gothic UI → Meiryo → Segoe UI Symbol；Mono 用 Cascadia Mono。
- 文本测量用于搜索占位/Ctrl+F 提示/分段宽度/按钮宽度/列自适应。
- 已知差异：ab_glyph 不支持可变字体字重与光学尺寸，指标大数字字重近似；以截图校准。

### 4.2 图标与动效

- 40 个 Lucide SVG 复制到本应用 resources；加载时替换为白色，resvg 以 2× 目标像素栅格化并缓存纹理。
- 静止图标用 `painter.image`；Spin/Swing/Nudge/Pop/Blink/Enter 用 Mesh 做平移/缩放/旋转/透明度。
- 动效参数、图标语义映射、减少动态效果行为逐项移植 `icon_motion.rs`。
- 页面入场 160ms、导航指示条 220ms、详情宽度 200ms、分段胶囊 250ms 均按 GPUI 曲线实现，并在动画期间 `request_repaint`。

### 4.3 表格

- 固定列（选择 36、名称）与可水平滚动列分离；表头固定、行虚拟化，只绘制可见行。
- 表头两行汇总/列名/排序箭头；点击排序，右键菜单，hover/active 态；列边缘 4px 命中，2px accent 指示线。
- 行选中/勾选/hover 底色、3px 左侧条、复选框、主页链接。
- 列宽拖动：min/max、双击 fit（文本+表头+汇总，设备像素取整 + 20px 内边距）；松手写回 `TableLayout`。
- 列拖动换位：幽灵面板（16×4 内边距、1px 描边、md 阴影）与 2px 插入线；隐藏列保留相对位置。
- 滚动：自定义 ScrollState；垂直/水平滚动条常显；滚轮按 100/3px/行、6–12 帧 Chromium 曲线滑行，Shift+滚轮水平；触摸板像素直接滚动；键盘选中滚到顶部。

### 4.4 窗口

- eframe 无边框窗口；标题栏拖动用 `ViewportCommand::StartDrag`，双击切换最大化；窗口按钮用 Minimize/Maximize/Close；边缘 6px 用 BeginResize。
- 取 HWND 设置 DWM 暗色、圆角、Mica、扩展边框；失败降级不透明。
- 每帧比较 `outer_rect`，400ms 防抖保存窗口 bounds；退出立即保存。
- `SPI_GETCLIENTAREAANIMATION` 控制减少动态效果；设置 AUMID 区分任务栏。
- 已知边界：最大化按钮的 Snap Layouts 面板不保证出现。

## 5. 实现步骤

1. 生成 PRD；采集 GPUI 启动/内存/截图基线。
2. 搭建应用骨架、依赖、字体/主题/图标/窗口 spike，验证 Mica、渲染性能。
3. 移植状态机与表格数据，补齐单元测试。
4. 实现自绘控件、外壳、仓库页/表格/详情。
5. 实现 Tokens/Settings/对话框/Toast/菜单与全部快捷键。
6. 完成窗口与持久化，执行样式/功能/性能三维验证，更新 README/PRD。

## 6. 验证

- 静态：`cargo fmt --check`、`cargo clippy -p github-fork-sync-egui --all-targets`、`cargo test -p github-fork-sync-egui`。
- 构建：`cargo build -p github-fork-sync-egui --release` → `target/release/github-fork-sync-egui.exe`；全仓 `cargo build --release` 仍产出 GPUI exe。
- 视觉：固定 DPI/尺寸/主题，临时 `APPDATA` + `--fixture`，截图并排与差异热力图；关键几何 ≤1px、色值与令牌一致。
- 功能：按 requirements.md 清单逐项勾选，包含真实 Token 流程与两版交替启动的数据互操作。
- 性能：外部脚本测量启动/内存/输入到重绘；`--stats` 记录滚动/动效帧耗时 p50/p95/p99；目标见 requirements.md。

## 7. 风险

| 风险 | 应对 |
|---|---|
| 字体字重/光学尺寸差异 | 分族加载 + 截图校准；必要时评估静态实例化 |
| Mica/透明表面失败 | spike 验证，失败降级不透明并记录 |
| 全帧重绘 CPU 偏高 | 只画可见行、缓存纹理/文本、空闲不重绘 |
| 复刻行为偏差 | 逐方法移植、移植现有单测、功能清单验收 |
| 两版共享设置/Token | 临时 APPDATA 隔离测试；交替启动验证 |
| CJK 字体内存 | 关闭默认字体、只加载必要 face、复测后调整 |

## 8. 最终验证结果（2026-12-05）

### 8.1 视觉

- 固定 DPI（pixels_per_point=1.75）、1180×760、`--fixture`、独立 APPDATA，GPUI 与 egui 各采集亮/暗两张全窗口截图。
- GPUI 截图带 12px DWM 不可见边框，裁剪后与 egui 同为 2065×1330；像素差异：
  - 亮色 `diff-light.png`：9.931%（272758 / 2746450 像素）。
  - 暗色 `diff-dark.png`：8.480%（232902 / 2746450 像素）。
- 差异热力图显示剩余差异集中在字体栅格（亚像素/字重）与鼠标悬停 tooltip；卡片、表格、工具栏、详情栏的边界基本重合。
- 详情栏标题分隔线：GPUI 538–539px、egui 540–541px；补充正文 16px 顶部内边距后，信息行文本带与 GPUI 对齐到 1–2 个物理像素（≤1.1 逻辑像素）。
- 纯色采样（亮）：两版标题栏/导航均为 `(250,252,255)`，卡片表面 `(253,254,255)`；暗色标题栏/导航均为 `(11,13,18)`。
- 关键修复：egui 使用不透明主题底色（与 GPUI 实测输出一致），避免 OpenGL 透明表面退化成系统边框灰 `#f3f3f3`；CLI `--opaque-window` 由 `gfs-platform::supports_mica()` 统一处理。

### 8.2 功能

以下均已通过 fixture + UI 驱动脚本验证：

- 导航三页切换、页面入口动画、`--page` 启动参数。
- 表格列宽拖动、双击自适应、列拖动换位（状态列移到最新提交之后）、详情分隔条拖动。
- 表头右键菜单及“选择列”子菜单；行右键菜单及“复制”子菜单；导航底部 Token 菜单（向上展开）。
- 检查状态（416 个 Fork 模拟）与完成 Toast；同步确认对话框、开始同步、结果 Toast（0 更新 / 1 最新 / 1 冲突 / 1 失败）。
- `Ctrl+F` 聚焦搜索、输入过滤（rust → 83 个仓库）、`Escape` 清空搜索。
- 方向键移动详情行并滚动到视口顶部、`Space` 切换同步勾选、`Ctrl+A` 全选 416 个 Fork。
- 主题按钮切换亮/暗；窗口双击标题栏最大化、Alt+F4 退出、重启恢复最大化、再次双击还原为 1180×760。
- 设置页字号/并发/外观控件、令牌页新增/编辑/掩码/当前标记布局与 GPUI 对齐。

### 8.3 性能（同机、同参数顺序测量）

启动到主窗口可见（3 次中位数）：

| 版本 | 启动 | 结论 |
|---|---|---|
| GPUI quick | 1740.9 ms | 基准 |
| egui quick（glow） | 785.6 ms | 快约 55% |
| egui release（glow） | 1756.0 ms（最终重建后单次 1306.3 ms） | 与 GPUI quick 基本持平，满足 ≤ GPUI+100ms |

稳定内存（启动 30s 后，Windows 已完成工作集修剪）：

| 指标 | GPUI quick | egui quick | egui release | 结论 |
|---|---|---|---|---|
| Working Set | 96.25 MB | 126.45 MB | 142.71 MB | quick +30.2MB、release +46.5MB，均满足 ≤ GPUI+50MB |
| Private | 77.20 MB | 116.30 MB | 125.20 MB | quick +39.1MB、release +48.0MB |

- 10s 时的 Working Set 尚未被系统修剪（egui release 151.7MB），30s 后回落至 142.7MB；本表采用稳定值。
- 完整 LTO 的 release 启动与 GPUI quick 基本持平；quick 版 egui 启动明显更快。

- `--stats` 连续滚动帧耗时：p50 ≈ 6.1–7.0 ms，p95 ≈ 9.6–12.2 ms，满足 p95 ≤ 16.7 ms。
- 空 UI 基线：wgpu 约 628MB，glow 约 85MB；因此默认 glow 是当前环境下内存达标的关键。
- 首个 120 帧窗口包含启动/字体安装，出现过一次 18.7s 的帧间隔离群值（非渲染耗时）；稳定滚动窗口的 p95 均低于 16.7ms。

### 8.4 残余差异

- 真实 Mica 透出：GPUI 的 DirectComposition 表面在本机实测同样呈现不透明主题色；egui 采用不透明底色后视觉一致。DWM Mica 属性仍设置，但在当前合成路径下不产生透出效果。
- 字体栅格：egui ab_glyph 与 GPUI 的字体管线不同，字重/亚像素存在细微差别；可变字体光学尺寸无法完全复刻。
- 窗口边框：GPUI 外层有 12px DWM 不可见边框，egui 无边框窗口无此区域；内容几何一致。
- 关于页按需求显示 `Rust + egui`；最大化按钮的 Windows Snap Layouts 悬浮面板不保证出现。
- 标题栏 tooltip 的触发时序不同，截图中可能只有一侧显示。

## 9. 布局对齐审计（2026-12-08）

- 设置卡高度不再固定 63px：按标题/提示的缩放行盒与最大 32px 控件计算，110%/125% 字号下不裁切。
- 令牌添加卡高度按字段行与提示换行计算（约 152px @100%），安全说明高度按文本换行计算，不再固定 152/60px。
- 状态栏高度改用共享 `status_bar_height(scale)`；分段阈值读取 `gfs-state::layout`。
- 其余已知差异（字形栅格、Mica、Snap Layouts）保持不变。

### 第二轮复核（2026-12-08 晚）

- 复核标题栏、导航、指标带、工具栏、表头、行高、详情栏与状态栏，均与 GPUI 一致；本轮无代码改动。
- 暗色截图重新采集成功（此前“暗色未生效”为本机会话现象，非代码缺陷）；125% 下详情地址标签仍单行裁剪，记录在 `prd/layout-parity/design.md`。
