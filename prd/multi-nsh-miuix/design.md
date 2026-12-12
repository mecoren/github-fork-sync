# 设计：multi-nsh 升级 nsh 0.9 + nsh-miuix

## 1. 依赖与版本

```toml
nsh-core = "=0.9.0"
nsh-base = { version = "=0.9.0", default-features = false }
nsh-miuix = "=0.1.5"          # 依赖 nsh-core/base 0.9
nsh-platform-windows = { version = "=0.9.0", default-features = false, features = ["svg"] }
```

`nsh-miuix` 是纯 Rust crate（`#[native_module]` 同时导出 TSX），Rust 端直接
`use nsh_miuix::*;`。它自带 `ThemeScope`、语义色板、MiSans、580 个 Miuix 符号图标。

## 2. 应用结构

```
ThemeScope (appearance, global_scale, surface)
└── Scaffold
    ├── top_bar: TopAppBar（页标题、副标题、操作；移动端全屏详情时为返回 + 标题）
    ├── navigation_rail: NavigationRail（桌面 ≥1080px，glass，官方 262px，
    │   header: 折叠按钮，footer: 当前 Token）
    │   或 bottom_bar: NavigationBar（移动端 / 桌面 <1080px）
    ├── snackbar: Snackbar / Toaster
    └── children: 当前页
```

- **桌面窗口**：`window()` 保留 hidden titlebar（32px 拖拽条 + 原生 caption），
  条内使用 miuix 语义色、`Icon`、`IconButton`；其下是 `Scaffold`。
- **移动端**：无 titlebar；`Scaffold` 的 `TopAppBar` 处理安全区顶部，
  `NavigationBar` 处理安全区底部；Android 返回手势先关闭全屏详情。
- **页面切换**：沿用 `Store.page` 信号 + 根 `dynamic`，不使用 `NavStack`
  （三页是并列顶层导航，不是栈；详情页在移动端仍是页内状态）。

## 3. 页面与组件映射

| 现有元素 | 新实现 |
|---|---|
| 根容器 / 背景 / 字体 | `ThemeScope`（`appearance`、`global_scale`、`surface`） |
| 左侧导航 + 折叠 | `NavigationRail`（`glass(true)`、`collapsed`、`header` 折叠按钮、`footer` 当前 Token） |
| 导航项 | `NavigationRailItem`（`label`、`icon`、`selected`） |
| 移动端底栏 | `NavigationBar` + `NavigationBarItem` |
| 页标题 / 副标题 / 操作 | `TopAppBar` + `IconButton` / `Button` |
| 搜索框 | `SearchBar`（受控 `value` + `Change`）或 `TextField` |
| 筛选 / 分段控件 | `TabRow` + `Tab`（官方分段导航） |
| 设置表单 | `SmallTitle` + `Card` + `SpinnerPreference`（Dialog 模式）+ `ArrowPreference`（官方 preference 行） |
| 指标卡 / 卡片 / 容器 | `Card`（`variant`、`padded`）、`Surface` |
| 主按钮 / 次按钮 / 图标按钮 | `Button`、`TextButton`、`IconButton` |
| Token 输入 / 设置输入 | `TextField`（`value`、`label`、`masked`、`error`） |
| 开关 / 选择 | `Switch`、`Checkbox`、`RadioGroup`、`Slider` |
| 右键菜单 / 列菜单 | `DropdownMenu` + `DropdownMenuItem` / `Separator` / `Sub` |
| 确认 / 删除对话框 | `Dialog`（`open`、`confirm`/`cancel`、`destructive`） |
| Toast / 通知 | `Snackbar` / `Toaster` |
| 表格 | `virtual list` + `Surface`/`Card` 行 + `MiuixText` + `Divider`；表头菜单 `DropdownMenu` |
| 详情栏 | `Card` + `ScrollArea` + `MiuixText` |
| 图标 | `Icon(Icons::…)`，不再维护 SVG 资源 |
| 进度 / 徽标 | `ProgressIndicator`、`Badge` |
| 状态栏 | `Surface` + `MiuixText` + `Badge` |

## 4. 主题与字号

- `ThemeScope.appearance` 由 `ThemePref` 映射：System → 按 `dark()` 决定 Light/Dark，
  Light/Dark 强制对应值。
- `ThemeScope.global_scale` 绑定现有 `font_scale`（0.8–1.5），保留三档 100/110/125%。
- 应用自有状态色（落后/领先/最新/异常）使用 miuix 语义 token：`ERROR`、`PRIMARY`、
  `SUCCESS`、`ON_SURFACE_VARIANT_SUMMARY`，通过 `theme().color(...)` 读取。
- 表格/卡片间距使用 `Size`/组件 token，不再读取 `theme.json`。

## 5. 交互保留

- 搜索：`SearchBar` 受控；`Effect::FocusSearch` 仍尝试聚焦（组件支持 `ElementRef` 时）。
- 表格：保留 `virtual list`、列宽拖拽、列顺序拖拽、右键菜单、行选择；行/表头用 miuix
  文本与分割线，表头菜单换成 `DropdownMenu`。
- 详情：保留分栏拖拽（全尺寸 capture 层，nsh 命中规则不变）与 200ms 过渡。
- 覆盖层：优先使用 `Dialog` / `DropdownMenu` 自带遮罩与命中，删除自绘遮罩。
- 移动端：`NavigationBar` 切换三页；仓库卡片列表用 `Card`；详情全屏 `Card` + `ScrollArea`。

## 6. 验证

1. `cargo check -p multi-nsh` 增量通过。
2. `cargo fmt --check`、`cargo clippy -p multi-nsh --all-targets`、`cargo test -p multi-nsh`、`cargo build`。
3. Windows 运行 `cargo run -p multi-nsh`，逐页走查；截图存 `/.screenshots/`。
4. 宽/窄窗口各截图一次，确认侧边栏折叠与移动壳切换（按 `is_desktop()`，不按宽度）。
5. Android：`nsh package --target android`（本机若无 nsh 发行版则记录为未验证）。


## 7. 实施记录（2026-12-12）

- 依赖已固定：`nsh-core/nsh-base/nsh-platform-windows = 0.9.0`、`nsh-miuix = 0.1.5`。
- 0.8→0.9 的实际破坏面只有两处：`virtual_list` → `list`、`set_clipboard` →
  `set_clipboard_text`。
- 外壳：`ThemeScope`（appearance / global_scale / surface）→ 桌面 `Scaffold` +
  `NavigationRail`（header 折叠按钮、footer 当前 Token 的 `DropdownMenu`）/ 移动端
  `Scaffold` + `NavigationBar`；顶部 `TopAppBar` 提供页标题与刷新操作，桌面标题栏内嵌
  miuix `SearchBar`。
- 页面：仓库页为 miuix 徽标/卡片指标 + `TabRow` 筛选 + 数据网格 + 详情栏；令牌页为
  `TextField` + `Button` + `Card` + `Badge` + `IconButton`；设置页为 `TabRow` 分段 +
  `Card`；确认框 `Dialog`；Toast `Snackbar`（放在 `Scaffold.snackbar` 槽）；右键菜单
  `DropdownMenu`。
- 焦点：`ElementRef::on_focus_in/out` 观察搜索与 Token 输入框，恢复快捷键输入守卫；
  `Ctrl+F` 仍调用 `search_ref.focus()`，组件根不是输入节点时可能不聚焦（待真机键盘验证）。
- 验证：`cargo fmt --check`、`cargo clippy -p multi-nsh --all-targets`、`cargo test -p multi-nsh`
  （5 passed）、`cargo build -p multi-nsh` 通过；Windows fixture 截图（dark/light、
  repos/tokens/settings）与临时移动端预览截图确认布局。会话处于锁屏，鼠标/键盘交互无法实测；
  Android 未构建（本机无 nsh CLI 发行版与 Android NDK，`cargo check --target aarch64-linux-android` 在 aws-lc-sys 处因缺少 `aarch64-linux-android-clang` 失败）。

## 8. 第二轮：官方布局约定与响应式（2026-12-12 晚）

### 8.1 组件与布局

- 设置页从三段 `TabRow` 改为官方 preference 结构：`SmallTitle("外观与布局")` +
  `Card`（外观 / 字号 / 并发三个 `SpinnerPreference`，`Mode = Dialog`，
  `HorizontalDivider` 分隔）+ `SmallTitle("关于")` +
  `Card`（版本信息 + `ArrowPreference` 打开 GitHub API 文档）。
  设置项仍写回原 `gfs-settings`，功能不变。
  `DropdownPreference` 的内联弹层会被 `Card` 的圆角 `overflow_hidden` 裁剪
  （桌面实测只显示前两项）；`SpinnerPreference` 的 Dialog 走 `overlay()`，
  不受祖先裁剪，桌面与移动端都能完整显示三个选项。
- 令牌页列表标题改用 `SmallTitle`；详情栏、状态栏、标题栏与操作栏的硬编码 1px 分割线
  改用 `HorizontalDivider`，状态栏文本改用 `MiuixText`（Footnote2 / Muted）。
- 移动端全屏详情去掉自绘 52px 页头，复用 `Scaffold` 的 `TopAppBar`：
  `navigation` 槽放返回按钮、标题显示「仓库详情」，与 Android 返回手势一致。

### 8.2 响应式

- `NavigationRail` 使用 miuix 官方 262px 展开宽度，填满 `Scaffold` 的导航槽；
  `gfs-state` 仍按 GPUI 基准 184/48 推算表格宽度，`Store::set_viewport` 用
  `width - actual_nav + state_nav` 补偿，列宽、水平滚动与详情栏 clamp 与真实内容宽度一致。
- 桌面窗口 <1080px：隐藏侧栏、显示底部 `NavigationBar`；≥1080px 显示侧栏。
  窗口缩放时若用户未手动切换过侧栏，自动折叠/展开 `nav_expanded`；手动切换后不再自动改。
- 仓库工具栏按 `state.table_width < 940` 切换两行：第一行 Fork/全部 + 操作按钮，
  第二行筛选页签；解决 1180 默认宽度下筛选页签被裁切、980 最小宽度下按钮与详情栏重叠。

### 8.3 验证

- `nsh 0.9.0 check` 通过；`nsh 0.9.0 test` 5 passed；`nsh 0.9.0 build` 通过
  （官方 CLI 来自 v0.9.0 release，commit `24aaed6`）。
- `cargo fmt --check`、`cargo clippy -p multi-nsh --all-targets`、`cargo test -p multi-nsh`、
  `cargo build -p multi-nsh` 通过。
- Windows fixture 截图矩阵：1180×760 dark/light（repos / tokens / settings）、
  980×640 窄屏（底部导航 + 两行工具栏）、1600×900 宽屏；临时强制移动端 420×860
  （列表 / 令牌 / 设置 / 全屏详情）确认移动端布局。截图在本地忽略目录 `/.screenshots/`。
- 会话仍处于锁屏，鼠标与 `PostMessage` 均无法到达应用：侧栏折叠、筛选/搜索、右键菜单、
  对话框、Toast、下拉框展开等交互没有实机点击验证；本轮的交互结论只到编译、单元测试与
  静态布局级。

### 8.4 全窗覆盖层拦截点击（Android 实测发现）

`lib.rs` 里对话框/表格菜单的宿主是铺满全窗的绝对定位 `view()`。nsh 的命中测试
按盒子边界判定，即使没有背景，这个空宿主也会吞掉整窗点击。表现是桌面与 Android
的侧栏、按钮、底栏全部无响应（桌面锁屏时被误判为无法注入输入）。修复为
`pointer_events(PointerEvents::BoxNone)`：宿主自身不参与命中，空白处点击穿透，
对话框/菜单打开时其子节点仍正常接收。

桌面端修复后仍需在未锁屏的会话复测鼠标；Android 端在 Pixel_9_Pro_XL（x86_64，
Android 17）上用 `adb shell input tap` 做真实触控验证。

### 8.5 Android 实机验证（x86_64 模拟器，2026-12-12）

- `nsh 0.9.0 package --target android --abi x86_64` 产出
  `apps/multi-nsh/.nsh/out/github-fork-sync-nsh.apk`（18.2MB，仅 `lib/x86_64/libnsh.so`），
  安装到 Pixel_9_Pro_XL（Android 17 / API 37，约 448×997dp）。
- 修复 8.4 的全窗覆盖层后，`adb shell input tap` 真实触控通过：
  底部导航切换三页；令牌页输入名称与 Token → 保存（Snackbar「Token 已保存」、
  列表更新、掩码只显示尾 4 位）；删除图标 → 原生 `Dialog` → 确认删除
  （Snackbar「Token 已删除」、回到空态）；设置页 `SpinnerPreference` 对话框 →
  选择「浅色」→ 全局亮色（行内值同步更新为「浅色」）；强杀重启后主题与 Token 仍在
  （Android Keystore + AES 持久化）。
- arm64-v8a 的 `libnsh.so` 在中断前已成功构建（23m19s）；armv7 未完成
  （为模拟器验证改打 x86_64）。默认双 ABI APK 未在本轮重新打包。
- 未验证：Android 仓库列表/详情（打包的 app 不支持 `--fixture`，且无有效 Token）；
  软键盘遮挡与返回手势只走查了 IME 抬升和返回键；iOS / macOS / Linux 未运行。

### 8.6 桌面端 Spinner 对话框（锁屏会话）

设置页改用 `SpinnerPreference(Mode = Dialog)` 后，桌面端通过 `PostMessage` 点击「外观」
行打开对话框：三个选项与「确定」完整可见，选择「深色」后行内值与主题同步。此前
`DropdownPreference` 的内联弹层被 `Card` 的 `overflow_hidden` 裁掉第三项，因此弃用。
