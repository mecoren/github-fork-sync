# 执行计划：mirui 桌面端端到端交付

## 0. 前置核对（2026-12-25）

- 主分支：`main` 与 `origin/main` 均指向 `b8b41c4`（`feat(mirui): 搭建 mirui 0.64 桌面端骨架与主题字体基础`），无分叉。
- 远端分支 `origin/feat/desktop-cpui`、`origin/feat/desktop-dioxus`、`origin/feat/mobile-rn`、`origin/feat/multi-flutter`、`origin/master` 均已是 `main` 的祖先（独有提交数为 0），无需合并。
- `mirui` 最新版本核对：crates.io `mirui` 最新版本 / 最新稳定版本均为 **0.64.0**（2026-12-23 发布），`Cargo.lock` 已锁定 `=0.64.0`，`wgpu` 后端；`mirx` 同为 `=0.64.0`。
- 功能基准：`apps/desktop-gpui`（页面布局、业务能力、快捷键、持久化口径）；视觉延续 `apps/desktop-mirui` 既有风格与共享 `gfs-skin`（默认 / Nothing / Apple × 明暗）。
- 工作分支：`feat/mirui-e2e`；每个大步骤完成后合入 `main` 并推送 `origin/main`。

## 1. 功能基准对照矩阵

| 模块 | GPUI 基准能力 | mirui 初始状态 | 处理节点 |
|---|---|---|---|
| 字体/中文渲染 | 系统字体全量中文 | `play_ui.mirx` 仅 836 字，缺「仓库/令牌/名称/所属/户/息」等 | P1-0 |
| 标题栏/搜索 | 图标、占位、清空、Ctrl+F 键帽 | 图标与占位重叠、键帽被裁切、无清空 | P1-1 |
| 导航/状态栏/Token 菜单 | 184/48、三页、底部 Token 菜单 | 基本可用，菜单无悬停态 | P1-1 / P2-2 |
| 仓库页头/指标/工具栏 | 三操作、四指标、范围/状态筛选、详情开关 | 已实现；筛选计数/禁用态需回归 | P1-2 |
| 表格 | 500 行虚拟滚动、排序、列隐藏/拖宽/双击 Fit/拖拽换位、表头/行右键菜单、空态 | 缺拖拽换位、空态、表头半选态、水平滚动条 | P1-3 |
| 详情栏 | 字段、状态卡、上游/主页链接（左键打开/右键打开方式）、拖宽 300–560、固定操作区 | 底部操作区被裁切、链接无右键菜单、缺拖宽握把 | P1-4 |
| 菜单/对话框/Toast | 右键菜单、皮肤/浏览器下拉（勾选当前项）、确认框、5s Toast | 基本可用；无悬停高亮/当前项勾选 | P1-5 |
| 快捷键/剪贴板 | Ctrl+F/B/1-3/A/C/Shift+C、/、Space、方向/Home/End/PageUp/Down、Esc 优先级 | 复用 gfs-state；需逐项回归 | P1-5 |
| 令牌页 | 增删改查、切换、显隐、编辑回填、输入掩码/清除、空态 | 缺输入掩码与清除按钮 | P1-6 |
| 设置页 | 皮肤/外观/字号/并发/外部链接/关于 | 已实现；下拉缺当前项勾选 | P1-7 |
| 持久化/互操作 | 设置/窗口/列布局/详情宽/起始页互通；退出保存 | 缺退出时冲刷窗口几何、缺少 bounds 有效性校验 | P1-8 |
| 页面切换动效 | 160ms 淡入上浮，减少动效时瞬时 | 未实现 | P1-9 |
| 皮肤与视觉 | 默认 / Nothing / Apple 明暗 6 套 | 令牌已桥接；视觉需打磨 | P2 |
| 性能 | 500 行流畅、静止低占用、无热路径分配 | 50ms/每帧重复系统探测、行重建策略待优化 | P3 |

## 2. 阶段一 · 功能对齐（功能第一）

目标：对照上表补齐全部功能点，所有交互可达、持久化正确，任何功能未对齐不进入阶段二。

| 节点 | 内容 | 交付标准 | 验收条件 | 预估 |
|---|---|---|---|---|
| P1-0 | 字体重制 | 基于 MiSans Regular 烘焙 7,551 字符 MIRX（10/12px 8-bit 灰度 + 24px SDF 15–48ppem），替换 `misans_ui.mirx` 并更新字体说明 | 探针覆盖全部应用文案；fixture 三页中文无缺字 | 0.5d |
| P1-1 | 外壳修复 | 搜索框左内边距/占位/清空按钮/Ctrl+F 键帽；Token 菜单选中后关闭；焦点描边 | 空/有内容/聚焦三态截图正确；Ctrl+F 可用 | 0.5d |
| P1-2 | 仓库页回归 | 页头三操作禁用态、四指标、范围/状态筛选、响应式收起 | 500 行 fixture 逐项操作与计数核对 | 0.5d |
| P1-3 | 表格补全 | 表头拖拽换位（含插入指示）、表头半选态、空态、主页单元格左键打开/右键打开方式、列宽拖拽/Fit/隐藏持久化 | 拖列后顺序写回 settings；空态可见；右键菜单项全覆盖 | 2d |
| P1-4 | 详情栏 | 中间内容滚动、底部固定操作区、上游/主页链接左键/右键、拖宽 300–560 与双击复位 | 全部操作可达；拖动/复位/持久化正确 | 1d |
| P1-5 | 浮层与输入 | 菜单悬停高亮、皮肤/浏览器当前项勾选、对话框/Toast/Esc/快捷键/剪贴板逐项验证 | 逐项通过；Esc 优先级符合 PRD 3.7 | 1d |
| P1-6 | 令牌页 | Token 输入掩码（失焦掩码/聚焦原文/眼睛切换）、名称与 Token 清除按钮、保存校验/编辑回填/删除确认 | 新增/编辑/切换/显隐/删除全流程通过 | 0.5d |
| P1-7 | 设置页 | 皮肤/外观/字号/并发/浏览器/关于；下拉当前项勾选；切换即时生效并落盘 | 3 皮肤 × 2 明暗即时生效；settings.json 正确 | 0.5d |
| P1-8 | 持久化与窗口 | 退出/关闭保存、窗口 bounds 校验与恢复、防抖写回、与 GPUI 设置互通 | 连续启动 3 次窗口位置/页面/列布局保持 | 0.5d |
| P1-9 | 页面过渡与阶段验收 | 160ms 淡入上浮（系统减少动效时瞬时）；fmt/clippy/test/build；三页明暗 fixture 截图与功能核对 | 阶段一检查表全绿；提交合并推送 | 0.5d |

## 3. 阶段二 · UI 优化

目标：保持现有设计语言与共享皮肤，不偏离核心视觉；提升层级、密度、状态表达与细节一致性。

| 节点 | 内容 | 交付标准 | 验收条件 | 预估 |
|---|---|---|---|---|
| P2-1 | 默认皮肤打磨 | 间距/圆角/描边/字重/层级对齐 GPUI 基准观感；工具栏、表头、行高亮、详情头 | 并排截图无明显错位/粗糙边缘 | 1d |
| P2-2 | Nothing / Apple 皮肤 | Nothing 点阵/反白/单一红点；Apple 空气网格底、近白卡片、玻璃胶囊/阴影（mirui `BackgroundBlur`/`DropShadow` 近似） | 3 皮肤 × 明暗三页截图核对 | 1d |
| P2-3 | 交互与动效 | 悬停/按压/焦点环、菜单/弹层进出场、Toast 出入场、选中态、滚动条/拖拽指示统一 | 交互巡检无跳变、无错位、无残留 | 0.5d |
| P2-4 | 阶段验收 | 6 主题 × 3 页面截图；视觉差异记录；提交合并推送 | 无风格偏离/无明显布局瑕疵 | 0.5d |

## 4. 阶段三 · 性能优化与生产交付

目标：基于 mirui 保留式 ECS + 脏区重绘特性做针对性优化，保证 500 行流畅、静止低占用、启动与输入响应达标。

| 节点 | 内容 | 交付标准 | 验收条件 | 预估 |
|---|---|---|---|---|
| P3-1 | 虚拟化与响应式刷新 | 表格行仅在数据/选择/列变更时重建；悬停不重建；可视切片 + 备用行；列表变更不重建整表 | 500 行滚动/悬停无事件绑定重建、无警告 | 1d |
| P3-2 | 轮询/绘制/缓存 | 系统主题 1s 节流、窗口几何按需轮询；撤销每帧重复系统探测；按需刷新与静态文本缓存；滚动过渡平滑 | 空闲 CPU 接近 0；滚动无卡顿；无 `Capacity(Storage(Busy))` 警告 | 1d |
| P3-3 | 布局瑕疵修复 | 修复窄屏/125% 字号/详情栏极值/低分辨率下的裁切与重叠 | 1180×760、980×640、1600×900、125% 巡检通过 | 0.5d |
| P3-4 | 全量验证与交付 | `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、`cargo build --release`；fixture 功能/兼容性/性能记录；最终提交合并推送 | 全部命令通过，交付物可运行，无已知功能缺失 | 1d |

## 5. 验证命令

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release
cargo run -p github-fork-sync-mirui -- --fixture --theme dark --page repos
```

运行产物：`target/release/github-fork-sync-mirui.exe`；截图与验证输出只写入本地忽略目录 `.screenshots/`、`.tmp/`。

## 6. 风险与决策

- mirui 0.64 的 MIRX 字体需在 Windows 上预烘焙（官方 `icu` 在 Windows 未启用 subsetting）：采用 `pyftsubset` 预裁剪 + 本地烘焙工具生成多表示字体，产物入库，不引入运行时依赖。
- mirui 无内置 TextInput 掩码/清除：用「失焦遮罩文案 + 聚焦原文 + 右侧显隐/清除按钮」实现，不改变底层文本编辑与 IME 行为。
- 页面切换动效使用 mirui 原生 `enter:` Presence（160ms tween 淡入上浮），由 `MotionPolicy::Reduced` 在系统关闭动画时自动瞬时。
- 性能以 mirui 的保留式模型为准：避免在高频悬停路径递增全局 `rev` 导致表格重建；系统探测移入低频节流。

## 7. 执行记录（2026-12-25）

| 阶段 | 提交 | 内容 | 验证 |
|---|---|---|---|
| 计划 | `392edf6` | 新增三阶段执行计划与功能基准对照矩阵 | 文档评审 |
| P1 基线 | `bf4a342` | 三页功能基线；以 MiSans Regular 重烘焙完整 MIRX 字体（7,551 映射字符 / 7,767 字形，10px/12px 灰度 + 24px SDF 15–48ppem） | `font_coverage` 通过 |
| P1 | `9d3ad75` | 功能对齐：事件容量 64 修复快速输入丢字；搜索框清空/键帽/描边；自绘表头与行 checkbox（半选态）、空态、列换位指示线、列宽 Fit、纵/横滚动条；详情中间滚动 + 固定操作区 + 链接右键 + 拖宽 300–560/双击复位；菜单悬停与勾选；Token 掩码/显隐/清除/编辑/删除；设置即时生效；窗口 bounds 校验/恢复/退出冲刷；页面 160ms 入场（减少动效时瞬时） | 14 项无头交互测试 + 三皮肤明暗截图 |
| P2 | `2564c98` | UI 优化：Nothing 点阵数字/反白指标/点阵空态；Apple 空气网格底/玻璃侧栏/玻璃胶囊搜索/26px 圆角；菜单/对话框/Toast 动效与悬停；修复 Toast 遮挡、详情底部裁切、浅色空态不可见 | 39 张快照 + 人工巡检 |
| P3 | `b99ee5a` | 性能优化：`ResolvedSkin` 解析缓存、71 个自定义 token 编译期键常量、悬停/拖拽走观察字段不再递增 `rev` 重建表、定时器 50→250ms、系统明暗 1s / 窗口几何 250ms 节流 + 400ms 防抖、退出冲刷 bounds；`table_rows` 可视切片 ±2，行高与指标带随字号缩放；清理未用事件；新增 Home/End/PageUp 与焦点快捷键、对话框遮罩/菜单外部点击关闭测试；README 补 mirui 条目 | 5 单元 + 1 字体覆盖 + 16 无头交互通过；980×640、1600×900、125% 巡检并修复指标卡裁切与两行重叠 |
| P3 补 | `dac8cdd` | 修复 WGPU 桌面事件循环 `ControlFlow::Poll` 空闲空转：`AppBuilder::max_fps(60)` 启用 mirui 帧率节拍 | release 空闲 CPU 5s 采样 4844ms → 328ms（−93%），两轮烟测退出码 0、设置与窗口 bounds 正常写回 |
| 文档 | 本提交 | 校验结果与已知边界记录 | — |

### 验证结果

- `cargo fmt --check`：通过（并行改动出现前）；`cargo fmt -p github-fork-sync-mirui --check`：通过。
- `cargo clippy -p github-fork-sync-mirui --all-targets`：通过，无警告。
- `cargo test -p github-fork-sync-mirui`：22 通过 / 0 失败 / 1 忽略（`visual_snapshots`，`--ignored` 生成 39 张 `.ppm` 快照）。
- `cargo build -p github-fork-sync-mirui --release`：通过，产物 `target/release/github-fork-sync-mirui.exe`（25,334,784 字节）。
- WGPU 实机烟测（`GFS_CONFIG_DIR` / `GFS_LOG_DIR` 隔离）：默认皮肤 repos 与 Apple + 125% 字号 tokens 两轮均正常启动/优雅退出（退出码 0），`settings.json` 写回窗口 bounds（1196×799 外框）与设置；日志无 mirui 告警。
- 布局巡检：1180×760（100%）、980×640（展开/收起导航）、1600×900、125%（默认 / Nothing / Apple）截图核对通过。
- 并行改动说明：验证期间工作区出现另一并行会话的未提交改动（`crates/gfs-skin` 新增 figma 皮肤、`apps/desktop-gpui/src/**`），workspace 级 `cargo clippy --workspace --all-targets` / `cargo test --workspace` 被该未完成改动阻塞（`github-fork-sync-gpui` 引用尚未导出的 `FigmaTokens`），不属于本任务提交范围；mirui 在该状态下通过全部自身检查，且 `theme::tests::registers_every_shared_skin_times_two_schemes` 已改为跟随 `gfs_skin::skins()` 动态计数，以兼容上游新增皮肤。
