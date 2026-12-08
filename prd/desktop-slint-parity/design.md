# 设计文档：GPUI 桌面端的 Slint 1:1 复刻

## 1. 技术栈（2026-12）

| 项 | 选择 | 依据 |
|---|---|---|
| UI 框架 | `slint = "=1.19.1"`（2026-11-24，当前最新；MSRV 1.95，仓库锁定 Rust 1.100.0） | 已在仓库外 spike 中用本机 + 清华镜像完整编译通过，镜像无缺包 |
| 语言版本 | edition `1.19`（`CompilerConfiguration::with_edition`） | 1.19 起语言行为变化按 edition 生效，编译器对未声明的 `slint!` 给出弃用警告 |
| 后端 | winit 0.30.2（Slint 自带） | 与 egui 端同代，窗口互操作方式一致 |
| 渲染器 | femtovg（OpenGL）为主，software 兜底 | 事件驱动、按需重绘；启动快、内存小。software 不支持透明窗口，兜底时退回不透明窗口 |
| 文本栈 | parley + fontique + skrifa，swash 栅格化（Slint 1.16+ 自带） | 可变字体按轴实例化 |
| Slint features | `std`、`backend-winit`、`renderer-femtovg`、`renderer-software`、`accessibility`、`compat-1-2`、`raw-window-handle-06`、`unstable-winit-030`、`unstable-fontique-012` | 后两项暴露 winit 窗口访问与字体集合 API，均随 `=1.19.1` 锁定 |
| 构建期工具 | `slint-build = "=1.19.1"`（`build.rs` 编译 `ui/*.slint`） | `.slint` 编译进二进制，运行时不解释 |

不选 Skia（需从 GitHub 拉预编译二进制、体积与内存更大，对本界面无收益）与 Vello（实验性）。

## 2. 目标结构

```
crates/gfs-state/                 # 新 crate：与 UI 框架无关的应用状态机
  src/lib.rs                      # AppState：页面/选择/筛选/排序/检查同步/令牌/菜单/键盘/Toast/对话框
  src/state_table.rs              # TableData/RowCells/列规格/右键菜单数据
  src/icon_name.rs                # Icon 枚举与悬浮动效语义
  src/layout.rs                   # 状态机用到的布局常量（导航宽、详情栏宽、页面内边距…）
apps/desktop-slint/               # 新增 Slint 桌面端，产物 github-fork-sync-slint.exe
  Cargo.toml / build.rs
  build-support/windows-runtime.rs
  resources/{app.ico, theme.json, icons/*.svg}
  scripts/{capture-window,compare-screenshots,measure-performance,ui-drive}.ps1
  ui/
    app.slint                     # 根窗口：标题栏/导航/页面/状态栏/浮层
    theme.slint                   # global Theme：Rust 写入的色板属性 + 字号缩放函数
    state.slint                   # global Ui（快照、模型）与 global Actions（回调）
    components/                   # icon button segmented text-field checkbox spinner
                                  # tooltip menu dialog toast empty-state scroll-view
    shell/                        # titlebar nav statusbar
    repos/                        # repo_page metrics toolbar table details
    tokens_page.slint settings_page.slint
  src/
    main.rs / lib.rs              # 启动、CLI、后端与窗口属性
    app.rs                        # 装配：状态机 ↔ Slint 桥接、事件泵、效果执行
    bridge.rs                     # 快照同步（差异 → 模型/属性）
    theme.rs fonts.rs platform.rs input.rs scroll_glide.rs stats.rs
prd/desktop-slint-parity/         # 本文档
```

`gfs-state` 以 egui 端已验证的 UI 无关实现（`state.rs` / `state_table.rs` / `icon_name.rs`）为蓝本提取，并逐方法对照 GPUI `app.rs` 复核；不改动 `apps/desktop-egui/**`。根 `Cargo.toml` 只追加 `gfs-state`、`slint`、`slint-build` 到 `[workspace.dependencies]` 与 Slint 包的 dev profile。

## 3. 关键技术决策

| 决策 | 选择 | 理由 |
|---|---|---|
| 状态机落点 | 新 crate `gfs-state`，两端共用逻辑不再第三份复制 | AGENTS.md 要求跨端功能逻辑下沉 crates；egui 的实现已无 UI 依赖，可原样提取 |
| UI 写法 | 全部自绘组件，不使用 `std-widgets` 的视觉 | 内置样式无法逐像素对齐 GPUI 的自定义控件 |
| 数据流 | Rust 持有 `AppState`；每次变更后把快照推入 Slint 全局属性与模型 | Slint 为保留模式，绑定只在依赖变化时重算 |
| 表格 | Slint 内手写虚拟化：只实例化可见行 | `ListView`/`StandardTableView` 无法同时满足固定列、两行表头、列拖拽与自定义滚动条 |
| 滚动 | 原生滚轮事件在 winit 钩子中接管，移植 Chromium 滑行 | Slint 默认滚轮步长与 GPUI 不同，接管后曲线与手感完全一致 |
| 菜单/对话框/Toast/Tooltip | 根节点下的自绘浮层 | 需要精确的定位、阴影与出入场；内置 `Tooltip` 不可配置延迟与位置 |
| 动效 | Slint `animate` 驱动一个进度属性，位姿按 GPUI 公式计算；曲线用 `cubic-bezier` 缓动 | 逐帧公式与 GPUI 相同，且无需 Rust 逐帧参与 |
| 图标 | Lucide SVG 经 `@image-url` 嵌入，`colorize` 着色 | Slint 原生支持 SVG，无需栅格缓存 |
| 键盘 | winit 键盘事件在 Slint 处理前拦截并转交状态机 | 与 GPUI 的 `handle_key` + `stop_propagation` 语义一一对应 |
| 文本输入 | Slint `TextInput`（无外框）+ 自绘外框 | 编辑、选区、撤销、IME 交给框架，外观对齐 GPUI |
| 窗口 | winit 属性钩子创建无边框窗口；`WindowMoveArea` 拖动；`drag_resize_window` 缩放；DWM 设 Mica/暗色/圆角 | 与 egui 端同一套 Win32 做法 |
| 变更检测 | 以 `Arc<TableData>` 指针判断表格是否重建，重建后逐行比较后 `set_row_data` | 状态机零改动即可获得行级更新 |

## 4. 架构：状态、数据流与桥接

```
gfs-runtime(tokio) ─AppEvent▶ async_channel ▶ spawn_local 事件泵 ▶ AppState::pump_events
                                                                            │
用户输入 ─Actions 回调▶ AppState 命令 ───────────────────────────────────────┤
                                                                            ▼
                                                                    bridge::sync()
                                                          ┌─────────────────┴─────────────────┐
                                                    表格行模型                       Ui 快照属性
                                                VecModel<RowCells>            页面/计数/进度/菜单/对话框/Toast
                                                                            │
                                                              Effect 队列：OpenUrl / CopyText / FocusSearch / FitColumn
```

- **`AppState`**（`gfs-state`）：与 egui 端 `state.rs` 相同的字段与命令，去掉 egui 特有的遮罩 workaround；`Effect` 改为由各端解释。保留 `handle_key(key, KeyMods, typing) -> bool`。
- **事件泵**：与 GPUI 同构——`rx.recv().await` 取首条，`try_recv` 收齐一批，应用后等待 16ms 再取下一批，经 `slint::spawn_local` 在 UI 线程执行。空闲时无轮询、无重绘。
- **`bridge::sync()`**：在任何会改变状态的入口之后调用（回调、事件泵、键盘、定时器）。
  - 表格：`Arc::ptr_eq` 变化则按行比较 `RowCells`，只对变化行 `set_row_data`；行数变化才 `set_vec`。
  - 标量与开关：组装成一个 Slint `struct` 快照整体写入；Slint 只在属性值真正变化时才触发重绘。
  - `pending_scroll_to_row` 转成表格滚动偏移写入。
- **效果**：`CopyText → slint::platform::Clipboard`；`OpenUrl → slint::platform` 的打开链接；`FocusSearch` 置位全局属性，由搜索框的 `FocusScope` 消费；`FitColumn` 触发测量（见 5.1）。
- **Toast**：状态机给出 `deadline`，桥接用 `slint::Timer::single_shot` 在到期时调用 `expire_toast`；新 Toast 取代旧 Toast 时旧定时器因 id 不符而空转，与 GPUI 一致。

## 5. 渲染与交互

### 5.1 主题、字体与文本

- `resources/theme.json` 为 GPUI 令牌的副本，`include_str!` 编译进二进制；`theme.rs` 移植 GPUI 的色板派生（`mix`、`remainder`、`surface`、状态色），结果写入 `Theme` 全局属性。字号统一经 `Theme.font(n) = n × 缩放`。
- **字体解析（已实测）**：fontique 能按族名解析 `Segoe UI Variable Text`、`Segoe UI Variable Display`、`Microsoft YaHei UI`、`Cascadia Mono`，并按请求字重下发 `wght` 轴值（如 330、600），不做伪粗体。`Segoe UI Variable Text` 的轴值 `opsz=10.5` 恰为字体默认实例，正文可与 DirectWrite 输出同一套字形。
- **Display 切片**：DirectWrite 的 `Segoe UI Variable Display` 是 `opsz=36` 的命名实例，而 fontique 不下发 `opsz`。处理方式：启动时读取系统 `SegUIVar.ttf`（已确认含 `avar` 表），在内存中把 `opsz` 的轴映射改为「默认值 → Display 端」，以私有族名注册进 Slint 的共享字体集合，供标题/指标数字/表头汇总使用。读取或注册失败时退回系统族并按截图校准字重，记为已知差异。
- **CJK 回退**：通过 `append_fallbacks` 把汉字回退固定为 `Microsoft YaHei UI`，与 GPUI 的回退链一致。
- **行高与基线**：GPUI 以 `1.4em` 行盒居中文本，Slint 默认按字体自然行高居中；文本元素显式设为 `1.4 × 字号` 的高度并用 `vertical-alignment: center`，基线差异以截图校准到 ±1px。
- **列宽自适应的文本测量**：在 Slint 内用隐藏 `Text` 的 `preferred-width` 测量，保证与渲染同一引擎、同一缓存。

### 5.2 图标与动效

- 40 个 Lucide SVG 与 4 个实心标题按钮字形复制到 `resources/icons`，按 GPUI 的尺寸表使用。
- 悬浮动效（Spin/Swing/Nudge/Pop/Blink/Enter）：用状态过渡把进度属性从 0 动画到 1，`easing` 取对应的 `cubic-bezier`，位姿按 GPUI 公式计算，例如 Spin 的转角 `−2π·(1 − p)`、往复类 `Δ·sin(π·p)`。减少动态效果时不过渡。
- 加载圈：环形轨道 28% 透明 + 实心圆点，1200ms 线性循环；减少动态效果时停在 12 点钟。
- 页面入场、导航指示条、分段胶囊、详情栏宽度直接用 `animate` 声明，Slint 重定向动画时从当前值起算，与 GPUI 的过渡行为一致。

### 5.3 表格

- 组件内保存 `scroll-x` / `scroll-y`（对齐到物理像素）。可见行数 = `⌈高度 / 30⌉ + 1`，`for i in 可见行数` 实例化固定数量的行，每行绑定 `rows[首行 + i]`；表头固定，仅绘制可见行。
- 选择列与名称列为固定列，其余列在 `Clip` 内按 `scroll-x` 平移，两组共用 `scroll-y`。
- 表头两行：汇总（Display 15px）与列名/排序箭头（12px）；1px `stroke` 底线贯穿整宽。
- 行：详情选中 `accent@0.15` + 左侧 3px accent 条；同步勾选 `hover` 底色；悬停 `hover`。
- 列宽拖动：列缘两侧各 4px 命中区，指示线 2px；拖动中宽度只改本地属性，松手后回调 `set_column_width`。双击列缘或菜单「自动调整此列宽度」走 5.1 的测量。
- 列拖动换位：幽灵面板（`px 16 py 4`、1px `stroke`、`shadow_md`、90% 不透明）与 2px `#3b82f6` 插入线；固定列不可跨越。
- 表格聚焦环：仅键盘聚焦时在表格外围画 3px `accent@0.5`。

### 5.4 滚动

- 仓库表格：`MouseWheel` 的行滚动事件在 winit 钩子中接管并阻止 Slint 默认滚动；每行 `100/3 px`，目标偏移累积后按 `scroll_glide.rs` 移植的曲线滑行（6–12 帧、`cubic-bezier(.42, .42·slope, .58, 1)`、跨段继承速度），由 `slint::Timer` 以 60Hz 推进，结束后停止定时器。Shift+滚轮转水平。
- 触摸板像素滚动直接应用并取消滑行；偏移逐帧对齐物理像素。
- 详情栏、令牌页、设置页共用同一个滚动容器组件：行滚动直接应用（无滑行），滚动条样式相同。
- 滚动条：轨道 10px 透明、滑块 4px、悬停/拖动 6px、最小长度 17、常显。

### 5.5 浮层

- 表头菜单、行菜单（含子菜单）、Token 下拉、对话框、Toast 均为根节点下的自绘浮层，顺序与 GPUI 一致：对话框 → Toast → Token 菜单 → 表格菜单。全窗口透明捕获层处理点击外部关闭。
- 菜单项模型由 `TableMenuItem` 生成；点击回调 `table_menu_click(index, sub)`，悬停回调 `table_menu_hover`，逻辑全部在状态机。
- Tooltip：单个全局浮层，各控件悬停时上报文本与锚点矩形；500ms 后出现、离开 300ms 后消失、按下即隐藏，上方 12px 居中，放不下时翻到下方。浮层打开期间不显示表头 Tooltip。
- 所有自绘交互控件加 `FocusScope` 与 `accessible-role`/`accessible-label`，保留 Tab 遍历与 UIA 语义。

### 5.6 窗口与平台

- `BackendSelector::backend_name("winit")` + 窗口属性钩子：`with_decorations(false)`、`with_transparent(Mica)`、尺寸/最小尺寸/位置/最大化/标题。femtovg 初始化失败时改用 software 并退回不透明窗口。
- 标题栏空白区用 `WindowMoveArea` 拖动（由系统执行，保留贴边分屏）；双击切换最大化。四周 6px 为缩放热区，调用 winit 的 `drag_resize_window`。
- 取 HWND 后设置 DWM 暗色、圆角、Mica；主题切换时更新暗色。窗口事件钩子订阅 `ThemeChanged`，「跟随系统」无需轮询。
- `SPI_GETCLIENTAREAANIMATION` 判断减少动态效果（启动时读取一次）；`SetCurrentProcessExplicitAppUserModelID` 设 AUMID。
- 窗口 bounds：`Moved`/`Resized` 后 400ms 防抖保存；最大化时保留上次的窗口化尺寸。

### 5.7 键盘与焦点

- winit 键盘事件在 Slint 处理前进入钩子，转成 `(key, KeyMods, typing)` 交给 `handle_key`；返回 `true` 则 `PreventDefault`，等价于 GPUI 的 `stop_propagation`。`typing` 取自三个输入框 `has-focus` 的或。
- 未被状态机处理的按键原样交给 Slint，输入框因此保留完整的编辑快捷键与 IME。

## 6. 实现步骤与每步验证

| # | 步骤 | 验证方式 |
|---|---|---|
| 1 | 采集 GPUI 基线：固定尺寸/DPI/主题的截图矩阵、启动/内存/帧耗时 | 脚本输出 PNG 与 JSON 存 `.screenshots/verify-slint/` |
| 2 | 应用骨架：后端选择、无边框/透明/Mica、字体注册（含 Display 切片）、`--stats` | 空窗口截图与 GPUI 并排；Mica 生效截图；指标带数字与 GPUI 放大对比 |
| 3 | 提取 `crates/gfs-state` | 移植单测 + 新增键盘/事件/令牌行为单测全过；`cargo clippy -p gfs-state` |
| 4 | 桥接与外壳：同步、事件泵、效果；标题栏/导航/状态栏/页面切换 | 三页 × 两主题截图；Ctrl+B/1/2/3 行为 |
| 5 | 仓库页：指标带、工具栏三档降级、表格、详情栏 | 截图矩阵；`ui-drive.ps1` 用同一组坐标在两版上点击结果一致；滚动帧耗时 p50/p95/p99 |
| 6 | 令牌页、设置页、对话框、Toast、Tooltip、全部快捷键 | 功能清单逐项勾选 |
| 7 | 窗口与持久化收尾；三维验证；更新 README 与 PRD | 全量 fmt/clippy/test/build；性能对比表；两版交替启动验证数据互操作 |

## 7. 验证方案

- **静态**：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`。
- **构建**：`cargo build -p github-fork-sync-slint --release` → `target/release/github-fork-sync-slint.exe`；全仓 `cargo build --release` 仍产出 GPUI exe。
- **样式**：复用 egui 端的 `capture-window.ps1` / `compare-screenshots.ps1`（进程名参数化），在 1180×760、100% 缩放、`--fixture --opaque-window`、亮暗两套主题下采集三页及各状态（工具栏三档、详情开合、菜单、对话框、Toast、空态），输出差异百分比与热力图。几何用 Slint MCP 的 `get_element_properties` 逐项核对第 4.2 节数值（误差 ≤1px），纯色取样核对令牌值。
- **功能**：按 requirements 第 3 节清单逐项验证；`ui-drive.ps1` 的坐标点击在两版上结果一致；MCP `click_element`/`dispatch_key_event` 做元素级驱动；真实 Token 流程与两版交替启动的数据互操作。
- **性能**：`measure-performance.ps1` 同流程测两端启动与内存（各 5 次取中位数）；`--stats` 以 `set_rendering_notifier` 记录帧间隔，以 winit 事件时间戳到该帧渲染完成计算输入延迟。
- 证据全部留在本地已被忽略的 `.screenshots/`，不入库。

## 8. 风险

| 风险 | 应对 |
|---|---|
| Display 切片的 `avar` 重映射不成立 | 第 2 步先行 spike；失败则退回系统族并校准字重，记为已知差异 |
| swash 与 DirectWrite 的字形栅格差异（笔画粗细、基线） | 截图校准行高与基线；差异限定在亚像素级 |
| femtovg 依赖 OpenGL，远程桌面等环境可能只有软件渲染 | software 兜底并退回不透明窗口 |
| 可见行随滚动整体换绑，行边界处可能有抖动 | 先按固定槽位实现并测量；不达标时改为环形复用行槽位 |
| 根 `Cargo.toml` / `Cargo.lock` 被并发修改 | 每次编辑前重读，只做追加；构建失败时再同步 |
| 复刻行为偏差 | 状态机与 GPUI 逐方法对照并保留单测；功能清单验收 |

## 9. 待确认决策

| # | 决策 | 推荐 | 备选 |
|---|---|---|---|
| 1 | 状态机落点 | 新 crate `gfs-state`（符合 AGENTS.md；egui 暂不切换） | 像 egui 一样在 Slint 应用内复制一份 |
| 2 | Slint 许可 | 以 GPLv3 使用 Slint（应用源码保持 MIT，无额外界面义务） | Royalty-free 2.0：需在关于页放 `AboutSlint`，与 1:1 视觉冲突 |
| 3 | 等宽数字 `tnum` | 接受为已知差异 | 追加运行时 GSUB 补丁把 `tnum` 并入默认 feature |
| 4 | egui 端是否切换到 `gfs-state` | 本次不动，作为后续独立任务 | 本次一并迁移（需与正在修改它的会话协调） |

## 10. 验收记录（2026-12-06）

本机环境：Windows 11 Insider（26300），175% DPI，物理分辨率 2065×1330；GPUI 与 Slint 均以 `--fixture --opaque-window`、1180×760 逻辑尺寸对比。证据在本地 `.screenshots/verify-slint/{gpui,slint}/`。

### 10.1 样式（整图像素差异，含全部文字反锯齿）

| 场景 | 差异 | 说明 |
|---|---|---|
| 外壳（标题栏/导航/状态栏） | 1.1–1.6% | 仅字形反锯齿 |
| 仓库页（默认） | 7.5% | 表格文本度量差（数字/中文宽度、tnum） |
| 令牌页 亮/暗 | 1.94–1.99% | 字形反锯齿；UI 元素几何一致 |
| 设置页 亮/暗 | 2.06–2.24% | 同上 |
| 令牌编辑 / 保存后 / 显示明文 / 删除对话框 / 删除确认 | 1.73–2.10% | 与 GPUI 同状态逐像素对齐 |
| 设置 110% / 125% 字号 | 2.04% / 3.52% | 字形随字号放大，反锯齿像素随之增多 |
| 设置切亮色 / 并发数 2 | 2.14% / 2.07% | 主题与设置行为一致 |
| 悬停提示（标题栏主题按钮） | 提示区域 15.9%，整图 7.59%（仓库页表格文本差异） | 面板位置/尺寸与 GPUI 一致，差异为字形栅格 |

几何核对：令牌卡片 58px、添加卡片 154.1px、设置卡片 65px（随字号缩放）、分段轨道 32px、菜单/对话框/Toast 的位置与 GPUI 逐个对照（误差 ≤1px）。设置卡片高度按提示文案换行后的行数计算，125% 下“并发数”提示换行为两行，与 GPUI 一致。

悬停提示：标题栏主题、导航开关、工具栏（详情开关；紧凑模式的检查/同步）、紧凑分段项、详情页三个操作按钮、上游/本项目/主页链接、令牌卡编辑/删除、表头列说明均按 GPUI 文案接入；500ms 出现、300ms 消失，按下鼠标立即收起。提示位置按 gpui-kit 实测改为指针右下 13px（非需求初稿写的“触发物上方居中”）。

### 10.2 功能

- 令牌页：编辑（名称/明文/掩码填充）、保存修改（写 `tokens.dat` 并清空输入）、取消编辑、明文显示切换、删除确认（危险按钮）与删除后空态/提示条，均与 GPUI 同状态截图一致。
- 设置页：主题切换（system/light/dark 立即生效并写 `settings.json`）、字号 100/110/125%（界面与状态栏高度同步缩放）、并发 2/4/8（状态栏“已选 3 · N 并发”同步）。
- 持久化：窗口位置/尺寸/最大化在 400ms 防抖后写入，退出时再写一次；重启后按保存值还原（1600×900 与最大化均已验证）。
- 快捷键/对话框/Toast/滚动滑行沿用第 4、5 步验证；工作区测试全过（Slint 13 项，含滚动滑行与列宽测量）。

### 10.3 性能（release，5 次中位数）

| 指标 | GPUI | Slint（默认 femtovg） | Slint（软件渲染兜底） |
|---|---|---|---|
| 启动到窗口可见 | 809ms | 2034ms | 1300ms |
| Working Set（10s） | 84.8MB | 114.0MB | 46.1MB |
| Private Bytes（10s） | 74.5MB | 127.4MB | 23.9MB |

**环境限制（重要）**：本机 OpenGL 子系统异常，最小 Slint 样例在 femtovg 下同样黑屏，Slint 实际验证与截图均使用 `SLINT_BACKEND=winit-software`。因此 femtovg 的启动/内存数据受故障驱动路径污染，不代表正常机器；软件渲染的内存显著低于 GPUI，启动多约 0.5s（winit 首帧 + 软件栅格，进程内里程碑显示应用侧初始化仅 25ms）。帧间隔与输入延迟在本机无法可靠测量：PrintWindow 采样精度约 31–39ms，且软件渲染不支持渲染通知器；`--stats` 在可用环境下才输出帧数据。发布前建议在 OpenGL 正常的机器复测 femtovg 三项指标。

### 10.4 仍存差异（与需求 4.4 节一致）

1. 字形反锯齿与中文/数字宽度：比例数字（未启用 tnum）导致多位数总宽差 1–8px，“110%/125%”分段与部分计数文字可见细微宽度差。
2. 关于页文案为 `Rust + Slint`（GPUI 为 `Rust + GPUI Kit`）。
3. 最大化按钮的 Snap Layouts 悬浮面板与标题栏右键系统菜单未实现。
4. Mica 透出无法用 PrintWindow 截图验证（GPUI 与 Slint 均设置同一 DWM 属性）；为可截图对比，两端均以 `--opaque-window` 采集。
5. 图标为 Lucide SVG 重绘，个别图标（眼睛/齿轮等）与 GPUI 的笔画在 1px 内差异。
6. 表格列右缘悬停时会显示 2px 主题色指示线与可拖动行为，但系统光标未切换为 `col-resize`（Slint 光标由命中元素决定，需要为每条列缘额外铺设命中层；已验证的拖动与指示线不受影响）。

## 11. 布局对齐审计（2026-12-08）

- 表头汇总 Label 的 y 由 1.5px 改为 4.45px（父矩形内），与 GPUI 的 8.45px 绝对基线一致。
- `HeaderCell` 的 TouchArea 绑定 `Ui.table-cursor`：列缘显示 `col-resize`、普通区域 `pointer`；Rust 端已产生的 cursor 状态不再闲置。
- 其余已知差异（Snap Layouts、Mica 截图、tnum、字形栅格）保持不变。

### 第二轮复核（2026-12-08 晚）

- 125% 下详情描述按 12px 测高、实际以 15px 渲染，第二行被裁；`details_heights()` 改为乘 `font_scale`，并把 scale 纳入测量缓存键。重拍 125% 截图确认描述两行完整。
- 状态栏文字与 125% 基线差约 3px，属字体度量/垂直居中差异，记录在 `prd/layout-parity/design.md`。
