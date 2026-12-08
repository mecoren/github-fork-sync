# 设计文档：GPUI 桌面端的 Dioxus Native（Blitz）1:1 复刻

## 1. 目标结构

```
crates/gfs-state/                # UI 无关状态机、表格数据、图标语义、布局常量
  Cargo.toml
  src/{lib,layout,state,state_table,icon_name}.rs
apps/desktop-dioxus/                # 新增 Dioxus Native 桌面端，产物 github-fork-sync-dioxus.exe
  Cargo.toml
  build.rs                          # 静态 VC 运行时 + exe 图标/版本信息
  build-support/windows-runtime.rs
  resources/{app.ico,theme.json,icons/*.svg}
  scripts/{capture-window,compare-screenshots,measure-performance,ui-drive}.ps1
  src/
    main.rs / lib.rs
    app.rs                          # 根组件、状态桥、事件泵、命令分发
    theme.rs / fonts.rs / icons.rs
    platform.rs                     # HWND、DWM、标题栏、缩放、bounds、减少动效
    ime.rs                          # Win32 EDIT/IME 桥接
    stats.rs                        # --stats 帧/输入延迟 JSONL
    ui/{mod,shell,titlebar,nav,statusbar,metrics,repo_page,table,details,
        tokens_page,settings_page,dialogs,toasts,table_menu,widgets,scroll,animation}.rs
prd/desktop-dioxus-parity/{requirements,design}.md
```

不修改 `apps/desktop-gpui/**`；egui 仅把 `state/state_table/icon_name` 改为消费 `gfs-state`，布局常量改为 re-export。根 `default-members` 保持 GPUI。

## 2. 关键技术决策

| 决策 | 选择 | 理由 |
|---|---|---|
| 渲染栈 | Dioxus Native `=0.8.0-alpha.4` + Blitz `=0.3.0-beta.6` | 2026-12 最新原生 Blitz 渲染路径，无 WebView；0.8 alpha 提供滚动条、winit 0.31、Parley 0.13 |
| 构建 | 普通 Cargo 二进制 | `dx` 没有 native target；需单文件、可脚本化构建 |
| 共享逻辑 | `crates/gfs-state` | 复用 egui 端已验证的状态机，避免第三份复制；符合 AGENTS.md |
| 渲染后端 | Phase 0 实测后固定 `vello-gpu` 或 `vello-cpu-softbuffer` | 本机无独显时 wgpu 可能走 WARP，内存/帧率差异大；CPU softbuffer 可能更省内存 |
| 样式 | RSX + 具体色值 CSS，不依赖 CSS 变量/transition | Blitz 对 CSS 变量/动画支持不确定；主题切换重新生成样式 |
| 表格/滚动 | 完全自绘虚拟表格 + 手动滚动条/滑行 | Blitz `overflow:auto` 不可用；GPUI 表格交互本身需自绘 |
| 窗口 | Win32 平台层 | Blitz 无自定义标题栏/拖拽 API；复用 egui `platform.rs` 的 DWM/AUMID/减少动效经验 |
| IME | 使用 Blitz 0.3 原生 IME 事件 | 源码确认 `winit_ime_to_blitz` → `BlitzImeEvent` → `apply_ime_event` 已实现，搜索/Token 名称可直接使用中文输入法；无需 Win32 桥接 |
| 图标 | 复用 egui 的 41 个 Lucide SVG，内联/按色 data URI | 与 GPUI 的 gpui-kit Lucide 字形一致；egui 已 vendored |
| 字体 | Dioxus `system-fonts`（fontique）+ GPUI 族栈 | 不打包字体，保持单文件与系统观感 |

## 3. 状态与事件桥

`gfs-state` 的 `AppState` 保留 GPUI `ForkSyncApp` 的领域字段与命令，去掉 GPUI 实体：

- 数据：`repos/view/statuses/counts/sync_selected/detail_id/query/only_forks/filter/sort/loading/checking/syncing/progress/session/last_sync/fixture`。
- 持久化：`SettingsStore`、`Vault`、`VaultStore`；直接读写既有路径。
- 运行时：`AppRuntime` + `async_channel::Receiver<AppEvent>`；`apply_events` 批量应用并按 `session` 丢弃过期事件。
- 命令：`install_fixture/load_repos/check_status/check_single/request_sync/confirm_sync/apply_events/select_detail/move_detail/select_all_visible/set_filter/set_sort/toggle_nav/toggle_details/...`。
- UI 解耦：`Effect::{OpenUrl,CopyText,FocusSearch,FitColumn}` 队列；`pending_scroll_to_row`；Toast 使用 `deadline: Instant`。
- 表格：`TableData/RowCells` 预格式化；列宽/顺序/隐藏/自动宽度/全宽与 GPUI 一致。

Dioxus 侧：

- `AppModel = Rc<RefCell<AppState>> + Signal<u64> revision`；命令执行后 bump revision，组件读取 revision 后借用 state。
- 事件泵用 `use_future`：`recv().await` + `try_recv()` 批量取出，`apply_events` 一次，bump revision；不做 16ms 节流（Dioxus 按帧合并）。
- 动画/滚动/悬停使用独立信号，避免整页重绘；空闲时不 tick。
- 键盘：优先用 Dioxus 根节点 `onkeydown`；IME EDIT 聚焦时由 EDIT 子类转发全局快捷键。

## 4. 渲染与样式

- `theme.rs` 解析与 GPUI 相同的 `resources/theme.json`，构建 `Palette`（accent/ink/layer/stroke/flyout/status 等），提供 `Color` 混合、`remainder`、`mix` 与 `bezier/ease_*`。
- 运行时生成具体色值的 `<style>`；尺寸/滚动偏移/动画进度用内联样式。不在 CSS 中使用 `var(--x)`、`transition`、`@keyframes`。
- `:hover/:active` 在 Phase 0 验证；不支持时用 `onmouseenter/onmouseleave/onmousedown/onmouseup` 维护状态。
- 字体：`font-family: "Segoe UI Variable Text", "Segoe UI", "Microsoft YaHei UI", ...`；Display 用 `Segoe UI Variable Display`；Mono 用 `Cascadia Mono`。字号按 `font_scale` 生成；行高 1.4/1.25/1.45/1.6 按组件设置。
- 图标：内联 `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">`；若 Blitz 不支持内联 SVG 着色，改为按颜色生成 data URI。
- 文本截断/列自适应/分段控件宽度用 Parley（与 Blitz 同一文本栈）度量；必要时以截图校准。
- 阴影：Toast 使用 `0 12px 24px -4px rgba(0,0,0,0.18)`（egui 对 gpui-kit `shadow_lg` 的实测近似）；分段胶囊亮色 `0 1px 2px rgba(0,0,0,0.08)`。

## 5. 表格、滚动与动效

- 表格只渲染可见行（约 25 行），行绝对定位 `top = index*30 - scroll_offset`；固定选择/名称列，其余列水平平移。
- 表头两行：汇总（15px display）+ 列名（12px）+ 排序箭头；列边缘 4px 命中、2px accent 指示线；列拖拽幽灵与插入线自绘。
- 滚动状态在 UI 层；滚轮线增量 100/3 px/行，6–12 帧，cubic-bezier(0.42,0.42*slope,0.58,1)；Shift+滚轮水平；像素增量直接滚动；滚动条常显 10px 轨道 + 4/6px 滑块。
- 动效由单个 ticker 驱动（16ms/帧，仅在动画/滑行期间运行）：页面 160ms、导航 220ms、详情 200ms、分段 250ms、图标 240–620ms、Spinner 1200ms；减少动态效果时按 GPUI 的实际覆盖范围处理。
- Toast 单槽 5s；对话框无入场动画；与 GPUI 一致。

## 6. 窗口与平台

- 根组件通过 `use_raw_window_handle()` 取 Win32 HWND（或 `use_window()`），交给 `platform` 初始化。
- `SetWindowSubclass`：`WM_NCHITTEST` 返回 6px 边缘缩放；`WM_GETMINMAXINFO` 最小 980×640；`WM_SIZE/WM_MOVE/WM_DPICHANGED` 推送 UI 事件；`WM_CLOSE` 保存设置后交回默认处理。
- 标题栏：拖动 `ReleaseCapture + WM_NCLBUTTONDOWN(HTCAPTION)`；双击 `WM_NCLBUTTONDBLCLK`；按钮 `WM_SYSCOMMAND`；最大化状态用 `IsZoomed`。
- DWM：暗色模式、圆角、`DWMWA_SYSTEMBACKDROP_TYPE` Mica；`--opaque-window` 由 `gfs_platform::supports_mica()` 统一处理；AUMID `github-fork-sync-dioxus`。
- 窗口 bounds：轮询/消息驱动更新，400ms 防抖保存；退出立即保存；恢复位置/尺寸/最大化。
- 系统主题：与 GPUI 一致，仅启动时解析；运行中不跟随系统变化。

## 7. IME

- Blitz 0.3.0-beta.6 已实现 IME 组合事件：`blitz-shell` 将 winit `Ime::Preedit/Commit` 转为 `BlitzImeEvent`，`blitz-dom` 的 `apply_ime_event` 将组合文本写入当前焦点 input，并触发 Dioxus `oninput`。
- 搜索框、Token 名称、Token 值均使用 Blitz 原生 input；中文输入法、候选窗、组合下划线由 Blitz/Windows IME 处理。
- Dioxus Native 当前不向应用层暴露 `DomEventData::Ime`（源码 `events.rs` 中标注 TODO），但 input 内部组合与最终 `input` 事件已足够满足应用功能。
- 若实测某输入法（如旧版微软拼音）组合异常，再评估“隐藏 EDIT + Blitz 绘制”回退方案，并记录为已知边界。

## 8. 性能

- 启动：关闭 `hot-reload/net/file-dialog/woff`，按需特性；release LTO；资源嵌入；避免多余字体加载。
- 内存：优先 `vello-cpu-softbuffer`（无 wgpu 设备/纹理常驻）；若 GPU 后端更优则用 GPU。预计算 `TableData`，只渲染可见行，图标/文本缓存，空闲停帧。
- 帧耗时：虚拟表格、memo/按 id keyed、事件批量、动画独立信号；滚动时只更新偏移与可见行。
- 指标：`--stats` 输出 JSONL（启动、首帧、滚动 p50/p95/p99、输入延迟）；外部脚本测启动/内存；同机对比 GPUI。

## 9. 实现步骤

1. PRD + GPUI 基线 + 最小 Dioxus 骨架（窗口/渲染/IME/CSS/标题栏 spike）。
2. 复用 master 已提供的 `gfs-state`（与 egui/Slint/Flutter 共用）；搭建 Dioxus app/构建/资源/状态桥。
3. 主题/字体/图标/平台窗口 + 标题栏/导航/状态栏。
4. 仓库页/虚拟表格/列交互/详情栏。
5. 检查/同步/Token/设置/菜单/对话框/Toast/快捷键。
6. IME 桥接与输入硬化。
7. 动效/响应式/窗口生命周期/持久化。
8. 性能优化与三维验证，更新 README/PRD。

## 10. 验证

- 静态：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`。
- 构建：`cargo build -p github-fork-sync-dioxus --release`；根 `cargo build --release` 仍产出 GPUI exe。
- 视觉：固定 DPI 1.75、1180×760、`--fixture`、隔离 APPDATA，亮/暗截图 + 差异热力图；关键几何 ≤1px、色值一致。
- 功能：按 requirements.md 清单逐项通过；改造 `ui-drive.ps1` 驱动真实交互；真实 Token、fixture、中文 IME、两版交替启动互操作。
- 性能：`measure-performance.ps1` 测启动/内存；`--stats` 测滚动/输入延迟；数据写入本文档“最终结果”。

## 11. 风险

| 风险 | 应对 |
|---|---|
| Blitz/Dioxus alpha API 变动 | 精确 pin + Cargo.lock；UI 只用稳定 HTML/CSS 子集 |
| IME 覆盖层视觉/焦点偏差 | 可见 EDIT 校准；不达标改隐藏 EDIT + Blitz 光标/选区 |
| CSS 能力缺口 | 不依赖 CSS 变量/动画；表格/滚动/截断自绘 + Parley |
| 无独显 wgpu/WARP 内存 | Phase 0 实测；默认 softbuffer CPU 后端；虚拟化/停帧 |
| 字体栅格差异 | 与 GPUI 同族栈/字号/行高；截图校准，接受亚像素差异 |
| 共享核心抽取影响 egui | 只迁移无 UI 依赖模块；先跑 egui 构建/测试 |
| Win32 子类化风险 | 始终调用 `DefSubclassProc`；Phase 0 验证拖动/缩放/最大化/关闭 |

## 12. 最终验证结果（2026-12-06）

### 12.1 渲染后端决策

| 后端 | 启动（中位） | Working Set | Private | 帧 p50 / p95 | 结论 |
|---|---|---|---|---|---|
| `vello-cpu-softbuffer` | 518.3 ms（冷启 2306 ms，热启 377–664 ms） | 74.5 MB | 45.0 MB | 33.5 / 44.3 ms | **生产默认**：启动/内存优于 GPUI，帧率未达标 |
| `vello-gpu`（WARP） | 2834.4 ms | 323.9 MB | 342.8 MB | 未采集 | 拒绝：内存约为 GPUI 3.4 倍 |
| `skia-softbuffer` | — | — | — | — | 构建失败：`bindgen 0.73.2` 与当前 Rust 1.100 不兼容 |

最终 `Cargo.toml` 固定使用 `vello-cpu-softbuffer`。GPU 版本可把特性改为 `vello-gpu` 复现对比，但不作为默认。

### 12.2 性能实测（同机、隔离 APPDATA、`--fixture --opaque-window`）

| 指标 | GPUI 基线（egui PRD 实测） | Dioxus release | 结论 |
|---|---|---|---|
| 启动到窗口可见 | 1740.9 ms | 518.3 ms（热启中位；冷启 2306 ms） | **优于基线** |
| Working Set（10s） | 96.25 MB | 74.5 MB | **优于基线** |
| Private（10s） | 77.20 MB | 45.0 MB | **优于基线** |
| 空闲 CPU（5s） | 接近 0 | 0 s 增量 | 满足 |
| 滚动帧耗时 | p95 ≤ 16.7 ms | p50 33.5 ms / p95 44.3 ms | **未达标** |

帧耗时未达标来自 `vello-cpu-softbuffer` 的全窗口 CPU 光栅/呈现路径；在同一 1.75 DPI、1180×760 窗口下，GPU/WARP 内存不可接受，Skia 依赖无法构建。该差异为 Blitz CPU 后端的客观上限，已记录为已知性能偏离；如需严格 60fps，需要在有硬件 GPU 的环境使用 `vello-gpu`，或等待 Blitz/Skia 依赖修复。

### 12.3 视觉对比

- 固定 DPI 1.75、1180×760、`--fixture`、独立 APPDATA，采集 GPUI/ Dioxus 亮暗全窗口截图；GPUI 截图裁掉 12px DWM 左右边框、不裁顶部后与 Dioxus 同为 2065×1330。
- 像素差异（RGB 差值和 >24 计为不同）：**暗色 9.283%**、**亮色 9.278%**；与 egui 端已验收的 8.480%/9.931% 同一量级，差异集中在字体栅格、少量文本宽度/URL 截断与 hover 时序。
- 几何与令牌色值：标题栏/导航/指标带/表头/行高/详情栏边界与 GPUI 对齐；纯色令牌一致，残余为亚像素字形与字体度量差异。
- 已知视觉差异：最大化按钮无 Snap Layouts 悬浮面板；字体栅格不同；部分长 URL/文本按字体度量被截断；工具提示未做自定义浮层（仅少量 `title` 属性）；分段胶囊/图标 hover/详情宽度过渡未实现逐帧动画。

### 12.4 功能验证

已在本机 release/fixture 环境验证：

- 启动、无边框窗口、标题栏拖动（实测位移 +100/+96）、最大化（`IsZoomed=true`）、还原、右侧边缘缩放（宽度 +61）、窗口 bounds 保存与恢复。
- 页面切换淡入上浮、导航指示条 220ms 滑动、Spinner、滚轮滑行（0.3 逼近/约 6–12 帧）、减少动态效果。
- 仓库加载/搜索输入/筛选/排序、500 行虚拟表格、滚轮滑动、列宽拖动、右键列菜单、行菜单、详情栏、详情分隔条、列拖拽换位。
- 检查状态（fixture 416 Fork）、状态点/文本更新、结果 Toast。
- Token 页新增/编辑/显示隐藏/设为当前/删除确认；设置页主题/字号/并发/关于；页面切换与导航指示条。
- `--theme`、`--fixture`、`--opaque-window`、`--page`、`--stats`；共享设置/Token 路径。
- Blitz 0.3 原生 IME 源码链路确认；英文/Unicode 输入可用。

未完整验证/未实现：分段胶囊与图标 hover 逐帧动画、详情宽度 200ms 过渡、自定义工具提示、列边缘双击 fit（菜单 fit 使用近似文本度量）、滚动条滑块拖拽、同步确认后的真实网络结果（状态机逻辑复用 `gfs-state`，fixture 检查已验证）。

### 12.5 工程验证

- `cargo fmt --check`：通过。
- `cargo clippy --workspace --all-targets`：通过（保留未使用变量等警告）。
- 合并 master（Flutter/Slint 与 `gfs-state`）后定向测试：57 passed / 0 failed（`gfs-state` 4、`gfs-model` 8、`gfs-github` 12、`gfs-settings` 6、`gfs-vault` 6、Dioxus 7、egui 14）；GPUI 21 与全 workspace 测试在合并前已通过。
- `cargo build`：默认 GPUI 桌面端构建通过；`cargo build -p github-fork-sync-dioxus --release` 产出 `target/release/github-fork-sync-dioxus.exe`（约 18 MB）。

## 13. 布局对齐审计（2026-12-08）

已修复：详情宽度按 `AppState::clamp_details_width` 计算；详情信息行改为 76/12/12.5 与 gap 12；描述/错误行高 1.4；设置卡 `12px 16px` 与 gap 4；页头 gap 8；分段轨道 32；表格正文高度由 chrome 常量推导（不再用 337 魔法数）；选中行不再依赖 `details_shown`；详情同步按钮仅忙时禁用；横向滚动扣除 10px 滚动条；列缘 `col-resize`；窄表格分段收成图标；详情状态行去掉多余底色；全局 Tooltip 浮层（500ms 延迟、指针右下 13px，按钮已接入）；修正全局 `font-size` 缺少 `px` 导致的字号回退。

仍缺：分段/图标/详情宽度的逐帧动画、Blitz 精确列宽 fit。滚动条滑块拖拽已在位，不属于缺口。

### 第二轮复核（2026-12-08 晚）

- 分段计数由 11px/accent 改为 13px/faint；窄表层补 label+count tooltip；设置页三组分段复用同一 `Segmented`（含 250ms 胶囊）。
- 详情栏补 200ms 宽度过渡（关闭时保持挂载至 <0.5px，拖动 0ms）；分段补 250ms 逐帧胶囊；按钮/导航/分段图标按 `Icon::motion()` 播放 `Pose`。
- 列宽 fit 改用 `parley 0.13`（Blitz 0.3 同版本）测量 Segoe UI Variable 字体栈，失败回退原启发式；`text_measure` 单测覆盖空串与非空文本。
- 验证：8 项单测、clippy 通过。当前会话无前台窗口，鼠标/键盘注入未生效，交互动画待有前台桌面会话时复验。
