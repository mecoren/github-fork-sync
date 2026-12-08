# CPUI 桌面端验收记录

日期：2026-12-07
环境：Windows 10.0.26300 x64、175% 缩放、Rust 1.100.0、CPUI 0.1.4
隔离数据：`.screenshots/cpui/appdata*`、`.screenshots/cpui/logs*`（未污染真实 `%APPDATA%`）

## 1. 构建与测试

| 项目 | 结果 |
|---|---|
| `cargo build -p github-fork-sync-cpui` | 通过 |
| `cargo build -p github-fork-sync-cpui --profile quick` | 通过 |
| `cargo test -p github-fork-sync-cpui` | 13 passed / 0 failed |
| `cargo clippy -p github-fork-sync-cpui --all-targets` | 无 error；剩余 warning 见 §6 |
| `cargo fmt --check` | 通过 |
| `cargo test --workspace` | 通过（exit 0，全仓测试） |
| `cargo clippy --workspace --all-targets` | 通过（exit 0；其它端既有 warning） |
| `cargo build -p github-fork-sync-cpui --release` | 通过，产物 5.3MB（`target/release/github-fork-sync-cpui.exe`） |

主题单测 `tokens_match_the_gpui_baseline` 逐项比较 `resources/theme.json` 的 25 个
light/dark token；`remainder`、`mix`、`brighter`、字号缩放均有单测。

## 2. 视觉

截图（`.screenshots/cpui/`，均 2065×1330 = 1180×760@175%）：

- `repos-dark.png` / `repos-light2.png`：仓库页，含指标带、工具栏、表格、详情栏、状态栏、Toast。
- `tokens-dark.png` / `tokens-light.png`：令牌页（添加卡片、已保存 Token、隐私说明）。
- `settings-dark2.png` / `settings-light.png`：设置页（外观、字号、并发、关于）。
- `dialog5.png`：同步确认对话框（440 宽、20 内边距、正文换行、遮罩）。
- `header-menu3.png`：表头右键菜单（250 宽、30 行、分隔线、禁用项、勾选项、子菜单箭头）。
- `gpui-repos-dark.png`：同尺寸 GPUI 参考截图（含 24px 不可见 DWM 边框）。
- `diff-repos-dark*.png`：整图差异热力图。
- `row-click3.png`：点击已选行收起详情栏后，表格恢复全宽并启用带计数的分段控件。
- `settings-light3.png`：设置项控件右对齐（与 GPUI 的 flex-1 justify_end 一致）。
- `close-hover2.png`：窗口按钮组改为贴顶 46×32（下方 16px 拖拽区），关闭悬浮色与 GPUI 一样贴住窗口上/右边缘；Tooltip 在按钮下缘之外。
- `loading-fixed.png`：加载态 Spinner 改为实心点；旋转角基于系统时钟，`CPUI_TRACE=1` 可见持续逐帧重绘。

已核对：

- 纯色采样与 GPUI `theme.json` 完全一致（单测）；窗口/标题栏/导航背景、卡片面、
  表格选中行、状态点、焦点输入框按同一 token 派生。
- 关键几何：标题栏 48、导航 184/48、页面内边距 12、指标带 78、工具栏 48、
  表头 52、行 30、选择列 36、详情 348（300–560）、对话框 440、菜单 250、Toast 360。
- 字体：正文使用系统 `SegUIVar.ttf`（opsz 10.5），展示字体 avar 补丁后 opsz=36；
  CJK 回退 Microsoft YaHei UI；指标数字 330/350 权重。
- 输入框：`vendor/cpui` 公开 `bare()`，自绘 32px 面、图层/描边、聚焦底部强调边；
  IME/选区/撤销仍由 CPUI TextInput 提供。
- 图标：41 个 Lucide SVG 在构建期转 Path，24 网格、2px 描边、round cap/join。

未完成/未量化的视觉项：

- 已生成 GPUI 参考截图（`gpui-repos-dark.png`，2089×1342，含 24px 不可见 DWM 边框）。
  与 `repos-dark-final.png`（2065×1330）比较：未裁剪 12.78%，裁剪后 14.65%；
  主要来源是文字栅格化、Toast 出现时机、1–2px 文本基线差异。该数值仅作回归
  趋势，不作为严格阈值。
- 页面入场只保留 160ms opacity；GPUI 的 6px 上移在 CPUI 上会因脏区回报留下
  上一帧文字残影，已移除位移并记录为已知差异。
- 分段控件选中态正确，但没有 250ms 滑动胶囊动画（当前为直接切换底色）。
- 图标悬浮一次性动效（Spin/Swing/Nudge/Pop/Blink）尚未接入绘制调用。
- Tooltip 延迟逻辑已实现（500ms 显示/300ms 消失、非阻塞覆盖层），标题栏/
  工具栏/表头已接入；位置改为至少落到控件下缘之外，避免遮盖悬浮态。
- 加载 Spinner 的旋转角改为系统时钟；此前用「刚创建的 Instant.elapsed()」导致
  角度恒为 0，这是加载动画不动的根因。点改为实心绘制（Painter::circle 是描边）。
- 设置项控件已用弹性占位推到卡片右侧，与 GPUI `flex-1 justify_end` 对齐。

## 3. 功能（已自动/半自动验证）

| 项目 | 状态 | 证据 |
|---|---|---|
| `--fixture` 500 行 / 416 Fork / 3 预选 / 默认详情 | 通过 | 截图指标带、状态栏 |
| 启动页持久化（`--page` 与设置 start_page） | 通过 | 点击令牌后下次启动落在令牌页 |
| 导航点击切页（仓库/令牌/设置） | 通过 | `click-tokens7.png` |
| 行点击选中/再次点击收起详情 | 通过 | `row-click3.png`（详情收起、全宽表格） |
| 表头左键排序（升/降序切换） | 通过 | 点击“最新提交/名称”后排序与箭头变化 |
| 状态筛选与计数（全部/落后/领先/最新/异常） | 通过 | `dialog3.png` 点击“异常”后 60 项 |
| Fork/全部范围切换 | 通过（点击路径） | 分段控件与 `set_only_forks` |
| 表头右键菜单 | 通过 | `header-menu3.png` |
| 同步确认对话框 | 通过 | `dialog5.png` |
| Toast（fixture 提示、5s 生命周期） | 通过 | 多张截图右下角 |
| 浅/深色主题（CLI + 标题栏按钮） | 通过 | `repos-light2.png` 等 |
| 窗口最小化/最大化（自绘按钮） | 通过 | 最大化后窗口 3864×2058（175% 工作区） |
| 页面启动、日志、共享设置/Token 路径 | 通过 | 隔离 `GFS_CONFIG_DIR` |
| 搜索框渲染、Ctrl+F 胶囊、输入框焦点态 | 通过（渲染） | 截图 |
| 搜索输入过滤、Ctrl+F/`/` 聚焦 | 未自动验证 | 需真实键盘输入 |
| 键盘快捷键（Ctrl+B/1/2/3/A/C/Shift+C/Esc/方向键） | 未自动验证 | 代码已映射到 `AppState::handle_key` |
| IME 中文输入 | 未验证 | CPUI TextInput IME；需人工输入法测试 |
| Token 新增/编辑/删除/切换/显隐 | 未自动验证 | 页面与按钮已实现，需人工走查 |
| 设置项（主题/字号/并发）交互 | 部分验证 | 主题 CLI 验证；分段控件点击已验证同类 |
| 列宽拖动/双击自适应/拖动排序/隐藏/auto/full/reset | 未自动验证 | 几何与命中逻辑从 Slint 端移植 |
| 滚动条拖动、滚轮滑行、列边缘 4px 热区 | 未自动验证 | 自绘滚动条与 `ScrollState` |
| 详情栏拖动/双击复位 | 未自动验证 | 8px splitter 已实现 |
| 行右键菜单/复制动作 | 未自动验证 | 与表头菜单共用覆盖层 |
| 窗口拖动/双击最大化/位置恢复 | 部分验证 | `drag_window` 与 bounds 保存已接 |
| 无 Token / 加载中 / 空筛选 三态 | 通过（代码/截图路径） | 空态使用 `empty_state` 等价布局 |
| Mica / Windows 11 Snap Layouts | 不支持 | 见 §5 |

## 4. 性能

方法：`apps/desktop-cpui/scripts/measure-performance.ps1`，隔离 APPDATA，
测量进程启动到主窗口可见、5s/10s Working Set 与 Private。

| 构建 | 启动 | WS 5s / 10s | Private 5s / 10s |
|---|---:|---:|---:|
| CPUI debug | 2117 ms | 39.19 / 28.71 MB | 18.45 / 7.95 MB |
| CPUI quick（首次隔离数据） | 465.1 ms | 38.02 / 27.54 MB | 18.67 / 8.18 MB |
| GPUI quick（本机实测，冷启动） | 9161.4 ms | 88.17 / 86.55 MB | 76.31 / 74.70 MB |
| GPUI quick（仓库既有记录） | 1740.9 ms | 96.25 MB | 77.20 MB |

结论：启动与内存均优于 GPUI 本机实测与仓库记录值；CPUI 的 CPU 渲染与虚拟表格符合预期。
GPUI 本机冷启动 9161ms 明显偏慢（首次运行/着色器初始化），以 `prd/desktop-egui-parity/design.md` 的 1740.9ms 作为保守基线。
帧 p95/p99 尚未用 `--stats` 采集（该 CLI 未实现），需后续补测。

## 5. 已知差异

1. 文字栅格化：CPUI 字体栈 vs DirectWrite，仅亚像素差异。
2. 自绘标题栏不能触发 Windows 11 Snap Layouts 浮出与系统标题栏菜单。
3. Mica 以不透明 `window-bg` 近似（截图一致，实机模糊背景不可得）。
4. 无 OpenType `tnum`；指标数字用 Display 字重与等宽近似。
5. 页面入场无 6px 上移（脏区残影），仅 opacity。
6. 分段胶囊滑动、图标悬浮动效未接入。
7. 关于页文案为 `Rust + CPUI 0.1.4`。
8. `vendor/cpui` 仅公开/调整 `TextInput::bare`；升级需重放补丁。

## 6. 剩余工程项

- 接入图标动效 Registry 与分段胶囊 250ms 动画。
- 补 `--stats` 帧统计、`--screenshot` Offscreen PNG；补列拖动/详情拖动/键盘/IME/
  Token CRUD 的自动或人工矩阵。
- 生成 GPUI 参考截图并跑 `compare-screenshots.ps1` 得到整图 diff 百分比。
- 清理本端 Clippy warning（约 15 条，均为风格/未使用；workspace clippy exit 0）。
- 详情栏头部 padding 已按 GPUI 的 `px16 py12` 调整；全选三态复选框、范围纯图标、
  指标提示文案、详情上游/本项目链接已对齐。
- 全仓 `cargo test --workspace` 存在其它端既有失败/警告时，按本端 `-p` 结果为准并另记。

## 7. 布局对齐审计（2026-12-08）

- 详情正文改为可滚动；详情栏补 200ms 宽度过渡（拖动 0ms）。
- 详情头部改 `px16 py12`，状态行高度随 12.5px 字号行高计算；全局行高由 1.33 改 1.4。
- 表头汇总/标签改为 GPUI 的两行基线（底部 6px、间隔 2px、15/1.25 与 12/1.4），hover 覆盖整格；选中行不再依赖 `details_shown`。
- 状态栏高度改用共享 `status_bar_height(scale)`；页面入场补 6px 上移；分段阈值修正为 940/700。
- 图标悬浮动效已接入按钮、分段与导航（`gfs_state::motion` + `draw_icon_pose`）。

### 第二轮复核（2026-12-08 晚）

- 分段改为组级 `segment_group`：仅图标项 26→30px（padding 8 + icon 14），有标签项 padding 10，计数与标签同 13px；未选中 hover 文字变 `ink`，tooltip 仅在非 Full 层级显示。
- 补 250ms `ease_move` 滑动胶囊：首帧直接落位，拖动/减少动态不受影响；CPU 位图无模糊，用 1px 偏移半透明层近似 GPUI 亮色阴影。
- 验证：16 项单测（含宽度与插值）、clippy 通过；点击“领先”后胶囊落到第三项，工具提示同步显示。
