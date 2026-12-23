# 需求文档：Blood 桌面端（探索 / 可行性）

> 状态：探索结论，待用户确认范围；本阶段不写应用代码，不改变现有端与默认构建。

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI，功能与视觉基准）之外，探索增加一个 **Blood** 语言的
桌面端：`apps/desktop-blood`，包名 `github-fork-sync-blood`，产物
`github-fork-sync-blood.exe`。

- Blood 指 `https://github.com/anomalyco/blood` 的 `v0.0.19`（2026-12-12 起的 pre-alpha 项目，
  MIT 许可），使用其原生 GPU UI 工具包 `pkg/ui`（Win32 + DirectComposition + D3D12 +
  DirectWrite + IMM32 + UIA，零额外 DLL）与 `ui.app`。
- 业务状态、GitHub 网络访问、TLS、Token 加密持久化、后台运行时全部留在 Rust `crates/gfs-*`；
  Blood 端只通过仓库已有的 `crates/gfs-ffi` C ABI（JSON）读取快照、发送命令、消费效果，
  与 `apps/mobile-rn` 的接入方式相同。
- 功能与信息架构以 GPUI 为基准；UI 遵循 Windows 桌面习惯，不照搬 GPUI 自绘标题栏等实现。
- 不改动 GPUI / Tauri / Rune / nsh 等现有应用，不复制后端逻辑，不改变默认 `cargo run`。

## 2. 探索结论摘要

**技术上可做，但属于高不确定性实验端，不是可直接投产的稳定技术栈。**

1. **UI 路径成立**：Blood `pkg/ui` 具备原生桌面窗口、保留式布局、虚拟列表、文本输入/IME、
   辅助功能、主题、动画、阴影/渐变/圆角、无头测试与截图能力，足以承载三页桌面 UI。
   推荐架构为「Blood 写 UI + `gfs-ffi` C ABI 复用 Rust 状态机」。
2. **不能把 Blood 当纯后端语言用**：`pkg/tls` 与 `pkg/http` 的密码学实现被官方明确标注为
   pre-alpha、未审计、**不得用于生产**；GitHub 客户端、DPAPI Vault、运行时并发已经在
   `crates/gfs-*` 中稳定实现。把网络/加密/业务状态重写到 Blood 既违反 AGENTS.md
   「逻辑下沉 crates/、UI 端不得重写」，也会引入安全与维护风险。
3. **Windows 工具链是最大门槛**：`v0.0.19` 没有 Windows 预编译发布包（只有 Linux x86_64 /
   Linux arm64 / macOS arm64），Windows x64 为实验支持。本机已按官方冷启动流程完成验证：
   Linux seed 交叉发射 Windows LLVM IR → Windows 上 Clang 21 + lld-link 编译首版编译器 →
   用 Windows 编译器自举出 `blood.exe` 并通过 `hello` 测试。冷启动需要 WSL2/Linux 环境，
   发射 IR 峰值内存约 9.5 GB，**4 GB 内存的默认 WSL 无法完成**。
4. **与 GPUI 的差异是真实存在的**：Blood `pkg/ui` 在 Windows 上使用标准系统标题栏
   （非 60px 无边框自绘标题栏），`Style.glass`/`frost` 仅 macOS 可用，Windows 原生宿主
   不向应用投递右键/中键事件；窗口位置/最大化状态的读取与文本剪贴板写入没有直接的高级 API；
   虚拟表格、可拖动表头/分隔线、密码遮蔽输入框需要自绘或补丁。因此可实现**功能对等 +
   Windows 平台化视觉**，不能承诺逐像素对齐 GPUI，也不能承诺零上游改动。
5. **必须先过 PoC 门槛再进入全量移植**：PoC 要证明（a）Windows Blood 能构建/测试，
   （b）Blood 能调用 `gfs_ffi.dll` 的 C ABI，（c）`pkg/ui` 能编译并打开/无头渲染窗口，
   （d）500 行虚拟列表的交互与帧率可接受。任一不满足就停在探索结论，不继续堆应用代码。
   **2026-12-23 本机 PoC 已执行：§7.1 四项门槛全部通过**（证据见 `design.md` §4.2 /
   §4.2.1）；其中 500 行 `VList` 已通过 FakeShell 验证只实例化可见行窗口（≤20 行），
   真实 GPU 下完整表格滚动帧率、列宽拖拽、IME/遮蔽、剪贴板等交互项留待 M0/M1 原型验证。

## 3. 目标与非目标

### 3.1 目标

1. 新增独立应用 `apps/desktop-blood`，不进入 Cargo workspace（Blood 有自己的包与
   `package.lock`），通过 `gfs-ffi` 复用全部业务逻辑。
2. 实现与 GPUI 对等的功能集合：仓库列表/筛选/排序/检查/同步、Token 管理与 DPAPI 存储、
   设置、主题、字号、窗口与列布局偏好、`--fixture` 500 行演示模式。
3. 复用 GPUI 的配置与数据：默认读取 `%APPDATA%\github-fork-sync\settings.json`、
   `tokens.dat` 与 `%LOCALAPPDATA%\github-fork-sync\logs`，可与 GPUI 交替启动。
4. 提供可复现的 Blood Windows 工具链引导脚本、应用构建/启动脚本与测试；
   根 `README.md` 增加应用表、框架表、环境要求、启动/编译/构建与产物说明。
5. 记录并显式标注与 GPUI 的视觉/交互差异（标准标题栏、无毛玻璃、右键菜单入口等）。

### 3.2 非目标

- 不把 `crates/gfs-*` 的逻辑、GitHub HTTP 客户端、TLS、Vault、并发运行时重写为 Blood。
- 不使用 `pkg/http`、`pkg/tls` 或 `std.crypto` 承载 GitHub API / Token 安全。
- 不替换默认 GPUI 端，不删除或修改任何现有应用。
- 不要求在第一个版本提供自定义无边框标题栏或逐像素视觉回归；若必须，需单独评估
  Blood Win32 宿主补丁或上游贡献。
- 不追求 Linux/macOS 构建（本仓库其他端均以 Windows 为主验证平台；Blood 的 Windows 支持
  本身仍是实验性的）。

## 4. 技术基线

| 项 | 值 |
|---|---|
| Blood 版本 | `v0.0.19`（固定 tag；pre-alpha，1.0 前无向后兼容承诺；MIT） |
| UI 包 | `ui`、`ui.app`（`.Blood` 源依赖；`allow_ffi: true`，回调 `blood_ui_live_relayout_cb`） |
| Windows 宿主 | `pkg/ui/win/`：Win32 + DirectComposition + D3D12 + DirectWrite + IMM32 + UIA |
| 后端桥接 | `crates/gfs-ffi`：`cdylib`，导出 `gfs_app_*` C ABI + JSON，已有 React Native 使用方 |
| 目标平台 | Windows 10/11 x64（AVX2），D3D12 GPU |
| 现有源码基线 | `crates/gfs-state` / `gfs-model` / `gfs-settings` / `gfs-vault` / `gfs-runtime` / `gfs-fixture` / `gfs-platform` |
| 视觉基准 | `apps/desktop-gpui/resources/theme.json` 与 GPUI 布局/交互；Windows 平台适配见 §6 |

Blood `v0.0.19` 的发布页只有 Linux 与 macOS 预编译包，没有 `blood-0.0.19-windows-x86_64.zip`；
`.github/workflows/windows.yml` 的冷启动产物需要 GitHub 登录下载。仓库内 `prd/desktop-rune-parity/`
是本仓库最近一次新增桌面端的 PRD 先例，本端沿用相同文档与接入流程。

## 5. 功能需求

功能清单与 GPUI 基准一致；具体验收项以 GPUI 端实际行为为准，下列为 Blood 端必须覆盖的范围。

### 5.1 启动与窗口

- CLI 兼容参数：`--theme dark|light`、`--fixture`、`--page repos|tokens|settings`；
  `--opaque-window` 可接受为兼容参数（Blood 端始终为不透明/系统窗口）。
- 初始窗口 1180×760，最小 980×640；系统标题栏、缩放边、最大化/还原、Aero Snap 与
  Windows 11 Snap Layouts 由原生窗口提供。
- 支持系统暗色/亮色跟随与主题切换；Windows 11 可用时由 `pkg/ui` 宿主启用 DWM Mica。
- 窗口尺寸偏好持久化：至少持久化宽高；位置与最大化状态的恢复取决于 `pkg/ui` 是否能暴露
  对应 API（当前 `ui.WindowInfo` 只有 `w`/`h`/`scale`/`focused`，见 §6 风险）。
- 启动时从 `gfs-ffi` 获取初始快照；创建失败时展示错误并退出，不 panic。

### 5.2 导航与页面

- 三页：仓库、令牌、设置；侧栏展开 184px / 收起 48px；当前页与折叠状态持久化。
- `Ctrl+1/2/3` 切页、`Ctrl+B` 折叠导航；Token 入口菜单可切换、管理当前 Token。
- 页面切换与主要动效遵循系统「减少动态效果」偏好。

### 5.3 仓库页

- 页头、指标带（总数/Fork/落后/已选）、工具栏（Fork/全部范围、状态筛选、检查状态、
  同步选中 N、详情栏开关）与 GPUI 信息结构一致。
- 表格：500 行虚拟滚动；全选/半选/单选、固定与可横向滚动的列、排序、列宽拖拽与
  双击自适应、列换位、隐藏/恢复列、全宽/自动宽度、表头与行菜单。
- 行内容：图标井、名称/owner、状态点与文案、最近提交相对时间、描述、主页链接、
  选中行强调色底与 3px 左条；支持粘贴/打开链接。
- 详情栏：默认 348px、可拖宽、双击恢复、显示状态/错误/信息分组；打开浏览器、检查、
  同步按钮；空 Token / 加载中 / 暂无仓库空态。
- 检查与同步：批量检查当前过滤结果、单个检查、批量同步确认、单条同步、进度与状态实时
  更新、结果 Toast、忙碌时禁用操作；`--fixture` 使用 500 行演示数据并模拟结果。

### 5.4 令牌页

- 新增/编辑 Token（名称、令牌值、显示/隐藏、保存、取消）；编辑当前 Token 或切换后重新加载仓库。
- 列表展示当前标记、设为当前、显示/隐藏、编辑、删除确认；删除当前 Token 后按状态机回退。
- Token 持久化与 GPUI 共用 `%APPDATA%\github-fork-sync\tokens.dat`，由 Rust DPAPI 加解密。
- 输入框使用 `ui.TextField`，中文 IME 走 Windows IMM32；令牌值遮蔽若 `pkg/ui` 无内建
  密码模式，则用自绘遮罩/受控显示实现（列入 PoC 验证项）。

### 5.5 设置页

- 外观：跟随系统/亮/暗；字号 100%/110%/125%；并发 2/4/8。
- 关于：版本号、`Rust + Blood` 框架说明、GitHub API 文档链接。

### 5.6 键盘、剪贴板与菜单

- 快捷键与 GPUI 一致：`Ctrl+F`、`Ctrl+B`、`Ctrl+1/2/3`、`Ctrl+A`、`Ctrl+C`、
  `Ctrl+Shift+C`、`/`、`Space`、方向键/`Home`/`End`/`PageUp`/`PageDown`、`Escape`；
  输入框聚焦时文本编辑快捷键优先交给 `ui.TextField`。
- 复制到系统剪贴板：`CopyText` 效果由 Blood 端执行；若 `pkg/ui` 高级 API 不暴露写剪贴板，
  通过 Win32 FFI（`OpenClipboard`/`SetClipboardData`）或上游 API 补齐。
- 打开 URL：`OpenUrl` 效果交给系统默认浏览器（`ui.desktop` 或 Win32 `ShellExecuteW`）。
- 表头/行菜单：保留同一菜单内容与键盘操作；由于 Windows 宿主不投递右键/中键，除菜单按钮外
  可用 `Shift+F10`/菜单键或显式「更多」按钮触发，并在文档中说明与 GPUI 的差异。

### 5.7 弹层与 Toast

- 同步确认、删除确认对话框；单槽 Toast 5 秒自动消失；Token 菜单、表头/行菜单层级与 GPUI 一致。
- 覆盖层阻挡背景输入，`Escape` 按「Token 菜单 → 表菜单 → 对话框 → 清空搜索」顺序关闭。

## 6. Blood / Windows 平台差异与已知边界

| 范围 | GPUI 基准 | Blood `pkg/ui` 现状 | 处理 |
|---|---|---|---|
| 标题栏 | 自绘 60px 透明标题栏，自定义 Snap Layouts 命中 | `pkg/ui/win` 使用标准 `WS_OVERLAPPEDWINDOW` | 第一版用系统标题栏，内容区放搜索/主题切换；不承诺无边框 |
| 玻璃/毛玻璃 | 侧栏、标题栏、Toast 半透明 + 模糊 | `Style.glass`/`frost` 仅在 macOS 可用；Windows 只有 DWM 背景材质 | 使用不透明 `surface`/`window-bg` 卡片与描边，保留 DWM Mica/暗色标题栏 |
| 右键/中键 | 右键打开表头/行菜单 | Win32 宿主只投递左键 | 提供显式菜单按钮 + 键盘菜单键；不伪造右键事件 |
| 窗口位置/最大化 | 恢复位置、尺寸、最大化 | `ui.WindowInfo` 只有宽高/缩放/焦点；`Runner.open` 无位置参数 | 先持久化尺寸；位置/最大化恢复列为上游需求或后续补丁 |
| 文本剪贴板写入 | `CopyText` 效果 | 高级 API 未直接暴露，宿主底层有 `host_clipboard_write` | 评估通过 Win32 FFI 实现，或提升为 `pkg/ui` API |
| 令牌值遮蔽 | 密码式输入框 | `ui.FieldSpec` 无密码模式 | 自绘遮蔽或受控组件；PoC 验证可编辑性 |
| 表格 | 固定列/横向滚动/拖拽/虚拟行 | 有 `VList`、`on_input`、`scroll`、`canvas`，无现成数据网格 | 用 `VList` + 自定义表头/滚动条/拖拽实现，工作量与性能风险最高 |
| 桌面集成 | 通知、凭据等 | `ui.desktop` 在 Windows 不支持通知与存储凭据；本应用不需要 | Token 走 Rust DPAPI；不依赖 `ui.desktop` 的凭据能力 |
| 网络/TLS | Rust `gfs-github` | Blood `pkg/http`/`pkg/tls` 未审计、IPv4、无透明解压等 | 不使用；全部经 `gfs-ffi` |
| 工具链 | Cargo/Rust 稳定 | v0.0.19 无 Windows 预编译；pre-alpha、API 会变 | 固定 `v0.0.19` 与源码校验，提供 bootstrap 脚本；接受升级成本 |

## 7. 验收标准

### 7.1 PoC 阶段（进入正式应用代码前）

1. 在 Windows 上从源码冷启动得到 `blood.exe`，`blood --version` 报告 `0.0.19`，
   `blood new hello && blood test && blood build` 可运行。
2. 一个最小 Blood 程序经 `gfs-ffi` 调用 `gfs_app_version`/`gfs_app_create`/`gfs_app_initial`
   成功，并能释放返回字符串、销毁实例；`--fixture` 下能读到 500 行快照（500 条 fixture
   仓库；默认仅 Fork 视图 416 行，`set_only_forks(false)` 后 500 行，均由 `gfs-state`
   决定）。
3. 一个最小 `pkg/ui` 程序在 Windows 上编译通过，能打开窗口或用无头模式渲染一帧。
4. 无头测试（`ui.FakeShell`）可通过；记录冷启动/构建/运行耗时与 IR 发射峰值内存。

**PoC 实测结果（2026-12-23）**：以上 4 项全部通过；实测耗时、版本指纹、FFI/窗口/无头
渲染/虚拟列表与 FakeShell 证据、以及未验证项详见 `design.md` §4.2 与 §4.2.1。PoC 产物
仅在本机临时目录，未新增仓库代码或跟踪文件。

### 7.2 功能对等阶段

- `--fixture` 下三页可切换，500 行列表可滚动、筛选、排序、勾选、打开详情、检查、同步确认。
- Token 新增/切换/删除/掩码显示可用，重启后与 GPUI 共用同一个 `settings.json`/`tokens.dat`。
- 全部 GPUI 快捷键、菜单项、对话框、Toast、列宽/列换位/隐藏列、设置项可操作。
- `blood check`、`blood test` 通过；应用脚本可重复构建；界面验证截图仅存于 `/.screenshots/`。
- README 完整更新（应用表、框架表、环境要求、启动/检查/构建命令与产物路径），命令经实际运行验证。
- 不存在 Blood 侧业务规则复制；所有命令/快照字段来自 `gfs-ffi`；新增桥接方法只做透传。

## 8. 风险与暂停条件

| 风险 | 影响 | 缓解 / 暂停条件 |
|---|---|---|
| Windows Blood 工具链冷启动复杂、需 Linux 交叉发射 IR | 新机器/CI 无法一键构建 | 提供 `scripts/bootstrap-blood.ps1` + 文档；固定版本与校验和；若引导无法在干净环境复现则暂停全量移植 |
| Blood pre-alpha，API 随时变化 | 升级会破坏应用/构建 | 固定 `v0.0.19` 与 `package.lock`；把 Cel 依赖封装在少量桥接/主题文件；不随 Blood 主干漂移 |
| `pkg/ui` Windows 宿主实验性，表格/剪贴板/窗口恢复有缺口 | 无法达到完整功能对等 | 先做 PoC；缺 API 时评估 Win32 FFI 小补丁或上游提交；不把缺口伪装成已完成 |
| 性能未知（虚拟列表、D3D12 宿主、帧分配） | 500 行滚动可能不达标 | 用 `--fixture` 实测启动、滚动、交互延迟与内存；若明显低于 GPUI 则暂停并记录 |
| 安全（Blood TLS/加密未审计） | Token/网络数据风险 | 完全不使用 Blood 网络与加密栈，全部走 Rust `gfs-ffi` |
| 右侧菜单/标题栏等交互差异 | 用户预期不一致 | 在 PRD 与 README 明确差异；提供等价入口与快捷键 |

**停止条件**：PoC 阶段任一门槛失败，或表格/输入/窗口能力需要大范围修改 Blood 编译器/宿主
且无法用最小补丁解决时，停止在探索报告，不进入全量移植。

## 9. 待确认决策

1. **方向**：是否按本 PRD 的推荐方案（A：`apps/desktop-blood`，Blood UI + `gfs-ffi` C ABI）
   立项？还是只保留探索报告？
2. **范围**：先做 PoC（§7.1）验收后再决定全量，还是一次性推进功能对等？
3. **视觉取舍**：接受「标准 Windows 标题栏 + 不透明卡片 + 保留 DWM Mica」的平台化视觉，
   还是要求自绘无边框标题栏/逐像素 GPUI 对齐（需要上游/宿主编译改动）？
4. **工具链策略**：是否允许仓库新增 Blood 冷启动脚本与版本固定说明，并在 README 中把
   Blood 工具链列为该端的额外环境要求？
