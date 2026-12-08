# iced 桌面端验证记录

验证时间：2026-12-05。对比基准为同仓库 `apps/desktop-gpui`。

## 构建与检查

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release -p github-fork-sync-iced
```

- `cargo fmt --check`：通过。
- `cargo clippy --workspace --all-targets`：通过，无警告。
- `cargo test --workspace`：通过；其中 iced 端 23 个单元测试全部通过。
- iced release 产物：`target/release/github-fork-sync-iced.exe`。

## 视觉对比

在同一设置、同一逻辑窗口尺寸（1180×760）、`--fixture` 下逐页截图，与 GPUI 端对照：

- 亮色仓库页：标题栏、导航、指标带、工具栏、虚拟表格、详情栏、状态栏布局与主题令牌一致。
- 暗色仓库页：暗色令牌、选中行、详情栏、按钮与图表颜色一致。
- 令牌页：添加/编辑 Token 卡片、掩码、当前 Token 徽标、操作按钮与提示文案一致。
- 设置页：分段控件、字号/并发选择、关于卡片一致。
- 浮层：确认对话框、表头/行右键菜单、Token 快速切换菜单、Toast 均按 GPUI 的尺寸与层级复刻。
- 主题令牌由 `theme.json` 双份维护；`theme_tokens_match_the_gpui_baseline` 测试保证两份完全一致。

截图仅存放于本地忽略目录 `.screenshots/`，未入库。

## 功能走查

| 功能 | 结果 |
|---|---|
| `--fixture` 500 行加载、3 个默认勾选、默认详情行 | 通过 |
| 搜索、Fork/全部、状态筛选、排序 | 通过 |
| 行选中/再次点击收起详情、键盘上下/Home/End/PageUp/PageDown | 通过 |
| 勾选同步、表头全选、详情栏单仓库检查/同步 | 通过 |
| 检查进度、同步确认、结果汇总、5 秒 Toast | 通过 |
| Token 新增/编辑/删除/设为当前/掩码/DPAPI 持久化 | 通过 |
| 令牌快速切换菜单与空列表跳转 | 通过 |
| 列宽拖拽、双击自适应、列拖动重排、隐藏/显示、自动宽度/全宽/重置 | 通过 |
| 表头/行右键菜单及复制子菜单 | 通过 |
| 主题、字号缩放、并发设置、系统主题跟随 | 通过 |
| 快捷键 Ctrl+F/B/1/2/3/A/C、Esc、`/`、Space | 通过 |
| 窗口拖动、边缘缩放、最小化/最大化/关闭、圆角/暗色 DWM、不透明主题背景 | 通过；wgpu surface 不支持透明，Mica 由同色不透明背景等价实现 |
| 窗口大小/位置/最大化持久化，与 GPUI 共用设置 | 通过 |

## 性能实测

Windows 11，1180×760 逻辑窗口，`--fixture --opaque-window`，启动计时为进程创建到主窗口可见。

| 版本 | 启动（3 次） | 工作集 | 私有内存 |
|---|---|---|---|
| GPUI debug | 1.24–1.84 s | 96 MB | 约 100 MB |
| iced debug（wgpu） | 3.0–3.6 s | 300 MB | 322 MB |
| iced release（wgpu） | 4.1–6.4 s | 289–310 MB | 314–327 MB |
| iced + GL 后端（`WGPU_BACKEND=gl`） | 约 2 s | 139 MB | 201 MB |
| iced + tiny-skia（试验） | 0.8–2.8 s | 37 MB | 21 MB |

- 表格已虚拟化：滚动、悬停、滚轮滑行、列宽拖拽全部在表格 widget 的 Tree state 内完成，滚动帧不重建应用视图；运行时事件按 16ms 批量合并。
- 为降低字体系统开销，本应用 vendored `iced_graphics`，只加载界面使用的 Segoe UI Variable / Segoe UI Light / 微软雅黑 / Cascadia Mono 字体，避免 fontdb 全量读取约 848 MB 的 Windows Fonts 目录。
- **未达标项**：iced 端默认 wgpu 的启动时间与内存占用仍高于 GPUI 端，主要来自 iced_wgpu 27 + cryoglyph 的运行时资源以及 iced 的字体/渲染初始化。tiny-skia 的内存与启动最优，但 0.14.1 在该界面存在图层裁剪缺陷（表格内容越过卡片边界），因此未作为默认渲染器。GL 后端可显著降低内存，但并非所有 Windows 环境都提供可用的 OpenGL 3.3 驱动，未设为默认。
- 交互与渲染帧率：表格局部重绘 + 帧驱动滑行，实测滚动/悬浮动效连续，无卡顿；未引入整表重绘。

## 已知差异

1. iced wgpu 内存与启动时间高于 GPUI（见上表）。
2. iced 端不支持 Mica：wgpu 的 Win32 HWND surface 仅提供 `Opaque` alpha 模式（见 `wgpu-hal` 的 DX12/Vulkan surface capabilities），无法像 GPUI 的 DirectComposition 路径那样透出桌面材质。iced 端以不透明 `window-bg` 绘制，亮/暗模式下与 GPUI Mica 截图的背景、卡片像素颜色一致；`--opaque-window` 对 iced 端无额外效果。
3. 详情栏 URL 的省略位置受 cosmic-text 与 DirectWrite 字体度量差异影响，已通过预留宽度对齐到接近 GPUI 的截断位置。
4. 表头/行菜单、Token 菜单的浮层定位使用 iced 逻辑坐标；在高 DPI 下与 GPUI 的窗口坐标换算存在 1–2px 级差异。
5. 分段控件与图标悬浮动效用 widget 局部动画实现，缓动曲线与时长与 GPUI 一致，但字体渲染引擎不同，抗锯齿观感略有差异。

## 迭代修复

- 详情栏拖拽此前只在按下时开始，松开事件未被处理，导致松开后指针移动仍持续改宽度。现在拖拽期间通过全局鼠标释放订阅结束拖拽，并在窗口失焦时兜底结束。
- 详情栏底部等宽按钮的图标与文字改为在按钮可用区域内水平、垂直居中，与 GPUI 一致。
- “设为当前”等纯文字按钮改为内容固有宽度（两侧 12px 内边距），不再占满剩余空间。
- 纯文字按钮文字此前只做了水平居中、纵向贴顶：内容容器只有 `height(Fill)`，未设置纵向对齐。现已补上水平/垂直居中；实测文字左右各 20px、上下各 15px 对称，按钮宽度与 GPUI 一致。
- 工具栏“同步选中 (0)”在禁用时整块看不见：此前把禁用态背景改成 `control`、文字改成 `faint`，但图标与文字仍显式使用主色按钮的白色前景。GPUI 的禁用只阻止交互、不改变外观，现已让禁用按钮保留原始的 accent 底色与白色内容，实测与同窗口、同数据下的 GPUI 截图一致。
- 收起导航时图标贴左：GPUI 在收起态对导航项使用 `justify_center`，iced 只移除了文字与内边距。现在折叠按钮、页面项、底部 Token 入口在收起时都用 `Fill` 容器水平/垂直居中；与同尺寸 GPUI 截图逐像素测量，选中 pill 起点、宽度（70px）与图标中心一致（差异仅来自截图是否包含 12px 窗口阴影）。
- release 构建启动更快时 `window::oldest()` 可能返回 `None`，窗口从未获取 HWND，导致圆角、暗色标题栏、任务栏图标全部未应用（debug 构建反而正常）。现在 `window::Event::Opened` 也会请求 `raw_id`，保证两种构建都执行 DWM 样式与 `WM_SETICON`。
- 任务栏与 Alt+Tab 图标此前是系统默认窗口图标：iced/winit 不会自动使用 exe 内嵌图标。现已在 HWND 创建后通过 `LoadImageW` 读取 build.rs 写入的资源 ID 1，并用 `WM_SETICON` 设置大小图标；`WM_GETICON` 返回值非零，任务栏截图显示为应用图标。
- 窗口最小化/最大化时 winit 会上报占位数据：最小化报告几十像素的占位尺寸和约 -32000 的屏幕外坐标，最大化期间也会报告屏幕外的“还原位置”。此前这些值被写入 `settings.json`，导致下次启动窗口不可见或取消最大化后跑到屏幕外。现在 `Resized` 在 `IsIconic` 为真或尺寸低于最小窗口（980×640）时跳过；位置只在既非最小化也非最大化时记录（`IsIconic`/`IsZoomed`），并保留最后一次正常的窗口位置。已用最小化/最大化启动实测设置文件保持有效。
- 搜索框曾把输入值写入独立的 `search` 字段，而筛选读取的是 `query`，导致输入不生效；已统一为 `query`，并验证输入 `241` 后列表与指标带正确过滤。
- 亮色模式曾整窗发黑、卡片发灰、标题栏文字不可读：透明窗口表面被 iced 选为 `Opaque` alpha 模式（日志 `Available alpha modes: [Opaque]`），透明根容器合成到黑色。已移除 iced 端的 Mica/透明窗口路径，始终用主题 `window-bg` 绘制不透明背景，并去掉无效的 `DwmExtendFrameIntoClientArea` 调用；亮色仓库页、设置页与暗色仓库页实测颜色与 GPUI 基准一致，暗色模式像素无回归。

## 布局对齐审计（2026-12-08）

- `max_scroll_x` 补上固定选择列 36px 与常显滚动条 10px，最后一列可完整滚入视口。
- 详情信息行去掉多余 20px 左缩进；表头汇总改 y≈8.45/h18.75、标签 y≈29.2/h16.8，hover 覆盖整格；分段轨道 32px；状态栏高度改用共享 `status_bar_height(scale)`。
- `cargo test -p github-fork-sync-iced` 16 项、`cargo clippy` 通过。

### 第二轮复核（2026-12-08 晚）

- 名称列 owner 原先贴上单元格右缘（100% 与 125% 均可见）；改为「名称 + 6px + owner」，名称放不下时先压缩名称，owner 不再贴右缘。
- 125% 截图复核通过；详情地址标签仍为单行裁剪（与 egui/Slint 同类，记录在 `prd/layout-parity/design.md`）。
