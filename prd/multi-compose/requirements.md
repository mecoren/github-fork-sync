# Compose Multiplatform 多端需求

## 1. 目标

在 `apps/multi-compose` 新增一套 Compose Multiplatform 客户端，满足：

- 桌面端（Windows/JVM）在功能、交互上与 `apps/desktop-gpui` 对等；视觉基准切换为 Salt Player（Windows/Android）的界面语言，组件库使用 SaltUI 3.1.0（用户确认）。
- 移动端（Android，iOS 保留源码）与桌面端功能集合一致，按窗口宽度分档，采用触摸优先的交互方式。
- 业务逻辑不重写：筛选、排序、状态机、菜单、文案、Token 加密、GitHub API 全部复用 `crates/gfs-*`。
- 架构符合仓库约定：后端在 `crates/`，应用在 `apps/`，README 与 PRD 同步更新。

## 2. 平台与分档

| 宽度 | 布局 | 交互基准 |
|---|---|---|
| `< 600dp` | 手机：顶栏 + 单列仓库列表 + 底部导航 + 状态栏 | 触摸：点击、长按、下拉刷新、底部面板、返回键 |
| `600–979dp` | 平板：76dp 图标导航栏 + 单列内容 | 触摸，保留更宽的留白与更大的触控区 |
| `≥ 980dp` | 桌面：48px 标题栏 + 184/48px 侧栏 + 表格 + 348px 详情栏 + 状态栏 | 鼠标/键盘：悬停、右键菜单、列拖拽、快捷键 |

iOS 本轮只交付源码与配置，Windows 开发机不做编译/运行验证。

## 3. 功能清单（桌面端基准）

### 3.1 启动与窗口

- CLI：`--theme light|dark`、`--page repos|tokens|settings`、`--fixture`、`--opaque-window`。
- 默认窗口 1180×760，最小 980×640，居中；恢复上次窗口位置/尺寸/最大化。
- 48px 无边框标题栏：品牌图标、标题、当前 Token 名、居中搜索框、主题切换、最小化/最大化/关闭。
- Windows 11：Mica（build ≥ 22621 且未传 `--opaque-window`）、暗色标题栏、圆角、最大化按钮 Snap Layouts。
- 窗口 bounds 变化 400ms 防抖保存，退出时保存。

### 3.2 导航与页面

- 侧栏展开 184px / 收起 48px；三项：仓库、令牌、设置。
- 36px 导航项、3×16 指示条、220ms 指示条动画。
- 页面切换 160ms 入场（透明度 0.4→1，上移 6px）。
- 底部状态栏：Token、仓库/Fork 数、进度、已选、并发数。

### 3.3 仓库页

- 页头、78px 指标带（仓库数、Fork 数、落后数、已选）。
- 工具栏：Fork/全部、状态分段（全部/落后/领先/最新/异常+计数）、检查状态、同步选中、详情开关；按宽度三档降级。
- 两行 52px 表头、30px 行高、36px 选择列、名称列默认 280px。
- 列：选择、名称、状态、更新、描述、主页；固定选择列与名称列，其余横向滚动。
- 列宽拖动、列序拖动、双击边缘自适应、隐藏列、自动宽度、全宽、恢复默认列。
- 表头右键菜单与行右键菜单（含子菜单），位置夹紧与翻转。
- 行悬停、详情选中（accent 15% + 3px 左边条）、同步勾选。
- 详情栏：默认 348px、300–560px、可用空间收紧；8px 分隔条拖动、双击复位；状态、错误、字段、快捷操作。
- 空状态：无 Token、加载中、筛选无结果。
- 滚动：常显滚动条（4/6px）、滚轮 glide（100/3 px 每行、6–12 帧）、Shift+滚轮横向。
- 工具提示：500ms 延迟、300ms 宽限、14px、1px 描边、阴影。

### 3.4 检查与同步

- 检查当前筛选结果中的 Fork；逐行状态与进度；完成后 Toast 汇总。
- 同步所有已勾选 Fork（跨筛选结果）；确认对话框；结果分类：已更新、本来最新、冲突、失败。
- 冲突/失败详情展示；无自动重试、无轮询、无取消（保留 generation 丢弃旧事件）。
- fixture 模式：500 条仓库、416 Fork、3 条预选、确定性检查/同步结果。

### 3.5 Token

- 新增/编辑/删除/切换当前 Token；名称与值校验；掩码显示与明文切换。
- Windows 使用 DPAPI，与 GPUI 共用 `%APPDATA%\github-fork-sync\tokens.dat`。
- Android 使用应用沙盒路径 + Android Keystore 包装的 32 字节 AES-256 密钥。
- 删除需确认；激活后重新加载仓库；损坏文件备份提示。

### 3.6 设置

- 主题：跟随系统/亮/暗；字号 100/110/125%；并发 2/4/8；关于信息。
- 所有设置立即持久化；与 GPUI 共用 `settings.json`。
- 系统主题只在启动/切换时解析，不实时跟随（与 GPUI 一致）。

### 3.7 键盘与剪贴板

`Ctrl+F`、`Ctrl+B`、`Ctrl+1/2/3`、`Ctrl+A`、`Ctrl+C`、`Ctrl+Shift+C`、`/`、`Escape`（优先级：Token 菜单→表格菜单→对话框→清空搜索）、`Space`、方向键/Home/End/PgUp/PgDn。输入框聚焦时跳过破坏性快捷键。

### 3.8 移动端触摸

- 下拉刷新仓库；长按仓库行打开操作面板。
- 筛选/排序/详情/Token 切换使用底部面板，支持下滑关闭。
- 底部导航三项；44dp 最小触控区；安全区适配。
- 返回键优先级：对话框→表格菜单→Token 面板→详情面板。
- 不出现悬停、右键、列拖拽等桌面专属交互。

## 4. 视觉规格（Salt Player / SaltUI 3.1.0）

视觉基准为 Salt Player for Windows / Android 的界面语言，组件库使用 SaltUI 3.1.0；GPUI 只保留功能与信息架构。

桌面壳按 Salt Player 截图：全高浅灰侧栏（App 图标 + 折叠、彩色导航图标、选中灰底 + 蓝色竖条、底部 Token 入口）、白色内容区、右上角窗口按钮、大标题、独立白色指标卡、白色内容卡片、底部悬浮胶囊状态栏。移动端按 Salt Player Android：白底、大标题、2×2 指标卡、胶囊筛选、白色列表项、底部导航、列表上方悬浮状态胶囊。

- 主题：`SaltTheme(configs = SaltConfigs.default(isDarkTheme = ...))`；颜色读取 `SaltTheme.colors`（highlight / text / subText / background / subBackground / popup / stroke / onHighlight / success / warning / error）。
- 控件：按钮使用 SaltUI `Button`（Filled / Subtle / Plain / Destructive，Small/Regular），卡片使用 SaltUI `Card`，确认对话框使用 SaltUI `BasicDialog` + `DialogTitle`。
- SaltUI 未提供的组件按相同语言新增：表格、标题栏、侧栏、状态栏、分段控件、搜索框、Toast、右键菜单、底部面板。统一使用 Salt 语义色、`SaltTheme.shapes`、`SaltTheme.textStyles`、胶囊分段与 SaltUI 阴影。
- 标题使用 `SaltTheme.textStyles.largeTitle`（24sp SemiBold）；正文/说明使用 `main`/`sub`；指标数值使用 `largeTitle`。
- 动效沿用 SaltUI 控件的默认动效与 `GfsMotion`（页面 160ms、导航 220ms、详情 200ms、分段 250ms）。
- 图标为同一套 Lucide SVG；Android 不支持 SVG painter，构建期生成路径表。

## 5. 性能

- 500 行列表滚动帧时间 p95 ≤ 16.7ms，p99 ≤ 33ms。
- 点击/筛选/菜单操作到画面更新的延迟不高于 GPUI 实测（允许 1 帧测量噪声）。
- 启动到首帧、5s 空闲内存与 GPUI 对比并如实记录；JVM 结构性下限不作为虚假达标理由。
- 不引入轮询、后台刷新或额外网络请求。

## 6. 验收

1. SaltUI 3.1.0 主题、按钮、卡片、对话框实际生效；缺失组件按 SaltUI 语言实现。
2. 桌面/移动端关键页面截图与 SaltUI 视觉一致；文字栅格化差异单独记录。
3. 桌面 28 项功能矩阵与移动端触摸矩阵全部通过。
4. 性能报告与构建命令可复现（桌面端需 JDK 25）。
5. README、PRD、验证文档齐全；GPUI 代码零改动。
