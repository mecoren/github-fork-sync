# 设计：multi-nsh nsh 0.10.1 + Nothing-inspired 界面

## 1. 依赖与升级

```toml
# apps/multi-nsh/Cargo.toml
nsh-base = { version = "=0.10.1", default-features = false }
nsh-core = "=0.10.1"
nsh-platform-windows = { version = "=0.10.1", default-features = false, features = ["svg"] }
```

- 移除 `nsh-miuix = "=0.1.5"`。`nsh-base` 只保留行为组件（Button、Checkbox、Tabs、
  Input、Menu、Dialog），外观全部由应用绘制。
- 根 `Cargo.toml` 的 `[patch.crates-io] nsh-core` 同步到 `vendor/nsh-core` 0.10.1，
  并在 `vendor/nsh-core/src/core/layout_tree.rs` 的 `FlexWrap` 匹配重新补通配兜底。
- `nsh-upgrade` 0.10 对本应用的 Rust 代码无破坏性 API 变更；旧的 `nsh-miuix` 调用全部
  被本地设计层替换。

## 2. 主题令牌（`src/theme.rs`）

| token | 深色 | 浅色 | 用途 |
|---|---|---|---|
| `background` | `#000000` | `#F4F4F4` | 页面底色（OLED 纯黑 / 纸白） |
| `tile` | `#181818` | `#FFFFFF` | widget、面板、卡片 |
| `tile2` | `#232323` | `#EDEDED` | 次级面、未选胶囊、输入框 |
| `rule` / `stroke` | `#2C2C2C` | `#D8D9D9` | 发丝线、边框 |
| `ink` | `#FFFFFF` | `#0A0A0A` | 主文字、点阵亮点 |
| `muted` | `#B1B3B3` | `#595A5A` | 次要文字 |
| `faint` | `#6F7070` | `#6F7070` | 注释、单位、编号 |
| `dot_off` | `#2A2A2A` | `#D8D9D9` | 未点亮 LED 点 |
| `red` | `#E5162F` | `#C8102E` | 每屏最多一处红色点缀 |
| `paper` / `on_paper` | `#F4F4F4` / `#000000` | `#181818` / `#F4F4F4` | 反白 widget |
| `paper_dot_off` | `#D8D9D9` | `#2A2A2A` | 反白块未亮点 |
| `hover` / `press` | `#202020` / `#2F2F2F` | `#EDEDED` / `#DEDEDE` | 交互态 |
| `scrim` | 黑色 77% | 黑色 43% | 模态遮罩 |

形状与间距：

- `RADIUS_WIDGET = 26`（指标/面板/卡片）、`RADIUS_CAPSULE = 999`（按钮/分段/输入框）、
  `RADIUS_SMALL = 8`（菜单项/小件）。
- `GUTTER = 16`，`WIDGET_GAP = 10`，`RAIL_WIDTH = 184` / `NAV_RAIL = 48`，
  `RAIL_BREAKPOINT = 1080`。

字体：

- Windows：`Segoe UI Variable Text/Display` + `Cascadia Mono`；macOS：`PingFang SC` +
  `SF Mono`；Android：`sans-serif` + `monospace`；其他：`Noto Sans CJK SC` + `monospace`。
- 中文标题 ≥24pt 用 Light，其余 Regular，禁止 Semibold/Bold；中文不加重字距。
- 拉丁眉题/编号使用等宽 + `letter_spacing 1.4`，不作用于中文。

## 3. 组件层（`src/ui/widgets.rs` / `icons.rs`）

- `eyebrow` / `title_text` / `body_text` / `mono_text`：统一排版入口。
- `pill_button`：Primary（`paper` 底）、Secondary（`tile2` 底）、Danger（`red` 底）；
  胶囊高度桌面 34 / 移动 42，带 hover/active/focus-visible/disabled。
- `icon_button`：Circle / Ghost / Paper 三种圆形按钮，线稿 SVG 图标。
- `dot_number`：5×7 点阵数字，支持 `0-9`、`×`、`:`、`-`、`.`；未亮点始终绘制。
- `empty_disc`：9×9 圆形掩码点阵盘，中心一颗红点。
- `checkbox`：基于 `nsh_base::checkbox` 的无障碍行为，外观为 16px 小圆角方框 +
  白色对勾/横线。
- `segmented` / `filter_chips`：基于 `nsh_base::tabs/tab`，白色胶囊指示器滑动。
- `field_input`：胶囊输入框（`nsh_base::input`），focus 时边框变 `ink`。
- `loading_state`、`page_header`、`hairline`、`red_dot`、`status_marker`、`tag`。

状态符号保持单色线稿语言：`Behind` 为白点，`Ahead` 为白环，`Latest/Synced` 为灰点，
`Problem` 为白色描边小方块，`Checking` 为半透明环，`Unknown` 为弱点；红色只由每屏
唯一指定组件承担（见 §4）。

## 4. 页面配方与红色约束

- **外壳**（`shell.rs`）：
  - 桌面标题条：品牌（FORK SYNC `( 01 )`）+ 当前 Token + 页面眉题 + 居中搜索胶囊 +
    刷新/主题圆形按钮 + 138px 原生 caption 预留。
  - 侧栏 184/48px：展开/收起按钮（`id:nav-toggle`）、仓库/令牌/设置项（`id:nav-*`）、
    底部当前 Token 菜单（无红点）。
  - 宽 <1080px：隐藏侧栏，显示底部胶囊导航（三页等分、选中项白字 + 4px 白点）。
  - 移动端：详情页顶部返回圆钮 +「仓库详情」；内容页自行 `pt_safe_area_plus`。
  - 桌面状态栏：仓库数/已选/并发 + 运行状态，发丝线分隔，无红色。
- **仓库（桌面 `repo_page.rs` / 表格 `repo_table.rs`）**：
  - 页面头：`REPOSITORIES` +「仓库 ( 500 )」+ 副标题。
  - 指标：反白「落后上游」点阵数字块（**全屏唯一红点**，仅当有可见仓库时出现）+
    三个同规格点阵数字 tile（已选 Fork / 仓库总数 / Fork 数）；四个 tile 的标签、
    点阵读数与说明排版保持一致，未选点用 `dot_off` 绘制。
  - 工具栏：Fork/全部 胶囊分段 + 状态筛选胶囊 + 检查/同步/详情按钮；表格宽度
    <940px 时筛选折到第二行（`scroll().horizontal()` 必须有固定高度，避免 `flex_1`
    在纵向主轴上塌缩为 0）。
  - 工作区：`tile` 26px 圆角面板内嵌发丝线表格；选中行 `tile2` + 左侧白色指示条；
    自绘复选框；列宽/列顺序拖拽与表头/行右键菜单保留（`nsh_base::Menu`）。
    横向滚动支持拖拽底部滑块、点击轨道跳转，以及表头/列表正文上的
    `Shift + 滚轮` 与触控板横向滑动；普通滚轮仍由 `list` 原生纵向滚动。
  - 无 Token / 无结果：点阵盘 + 中心红点 + 文案 + 主按钮（此时指标区不显示红点）。
  - 详情栏：26px tile 面板、圆形仓库图标、反白/次级 tag、`( 1 ) 同步状态` /
    `( 2 ) 仓库信息` 编号分段、发丝线 facts、底部固定三枚胶囊操作钮。
- **仓库（移动端 `repo_mobile.rs`）**：
  - 安全区头部 + 搜索胶囊 + 两列点阵 widget（反白「落后上游」带红点 / 深色「已选 Fork」）
    + TOTAL/FORKS 单行读数。
  - 工具栏：Fork/全部 分段 + 三枚 40px 圆形按钮（全选/检查/同步，同步为反白圆钮）+
    出血横向滚动筛选胶囊。
  - 列表：`nsh list` 虚拟列表，行高 96，发丝线分隔；每行 = 自绘复选框 + 圆形线稿
    仓库图标 + 名称/owner/描述 + 右侧状态与时间；无卡片底。
  - 全屏详情：`details.rs` 复用；移动端详情页状态为 Behind/Problem 时状态行红点作为
    本屏唯一红色。
- **令牌（`tokens_page.rs`）**：
  - 页面头 +「添加 / 编辑」tile 卡片：名称 / TOKEN 胶囊输入框 + 显示/隐藏圆钮 +
    主保存钮；移动端纵向堆叠。
  - 已保存令牌：单块 tile 列表（发丝线分隔），当前令牌左侧红点（**本屏唯一红**）+
    `CURRENT` 反白 tag；空列表使用点阵盘红点空态。
  - 底部为带锁图标的本地加密说明（DPAPI / Android Keystore，不出现真实 Token）。
- **设置（`settings_page.rs`）**：
  - 最大宽度 780 居中；`SYSTEM` +「设置」+ 发丝线分组：外观 / 字号缩放 / 并发数 /
    关于 / GitHub API 文档；无红色。
  - 点击设置行打开 `nsh_base::dialog` 模态选择器（( 1 )( 2 )( 3 ) 编号选项，
    选中项反白，`picker-option-*` test id），立即生效并关闭。
  - 底部点阵装饰 + `GITHUB FORK SYNC / VERSION 0.2.0` 铭牌。
- **对话框 / Toast / 菜单**：
  - `dialogs.rs`：`nsh_base::dialog` + `overlay` 全屏遮罩 + 26px tile 卡片；
    删除确认唯一红色在确认按钮，同步确认红色在眉题红点。
  - `toasts.rs`：`paper` 反色胶囊 + 线稿图标，位于内容区底部居中，作为全屏唯一反白块。
  - `table_menu.rs`：`nsh_base::Menu` + 32px 菜单项 + 发丝线分隔 + 子菜单级联；
    手机平台由 nsh 自动转为底部面板。
  - `theme.rs` 的 `status()` 保持单色，不再返回彩色状态。

## 5. 状态与响应式

- 所有业务变更仍调用 `Store::mutate` → `gfs-state` → `revision` 信号驱动 `dynamic`。
- `Store::set_viewport`：侧栏真实宽度 = 184（展开）/48（收起），与 `gfs-state`
  基准一致，移除 miuix 262px 补偿；<1080px 隐藏侧栏、`nav_expanded=false` 时
  `viewport - 0 + 48` 供状态机扣除。
- 侧栏折叠按钮 `id:nav-toggle` 保留旧测试契约；底部导航仅移动端/窄桌面渲染。
- 设置选择器新增 `Store::settings_picker` 信号；Esc、返回手势、点击遮罩均关闭。

## 6. 验证记录（2026-12-22/23）

通过：

- `cargo fmt -p multi-nsh -- --check`
- `cargo clippy -p multi-nsh --all-targets`（无警告）
- `cargo test -p multi-nsh`（5 passed）
- `cargo build -p multi-nsh`
- `cargo check -p multi-nsh -p github-fork-sync-dioxus`（验证 nsh-core 0.10.1 补丁与
  taffy `flexbox_balance` 同仓构建）

fixture 截图（本地忽略目录 `/.screenshots/`）：

- 桌面深色/浅色 1180×760：`nothing-repos-dark.png`、`nothing-light-repos.png`、
  `nothing-tokens-dark.png`、`nothing-tokens-light.png`、`nothing-settings-dark.png`、
  `nothing-settings-light.png`；收窄工具栏修复后复拍 `nothing-dark.png`。
- 窄桌面 980×640：`nothing-narrow-dark.png`（底部导航 + 两行工具栏）。
- 宽桌面 1600×900：`nothing-wide-dark.png`。
- 强制 mobile 分支 420×860：`nothing-m-repos-dark.png`、`nothing-m-repos-light.png`、
  `nothing-m-tokens-dark.png`、`nothing-m-settings-dark.png`、
  `nothing-m-detail-dark.png`。

未验证 / 边界：

- 未在无锁屏桌面会话做真实鼠标/键盘回归（右键菜单、设置模态、对话框、拖拽）。
- 未用 Android/iOS 真机重新打包：本机 nsh CLI 为 0.10.0 nightly，与 0.10.1 依赖不匹配；
  且根 workspace 的 `vendor/nsh-core` 路径补丁会被 nsh CLI 拒绝，使用 CLI 前需临时移除并
  恢复（详见 README 注记）。
- 强制移动端截图使用桌面窗口隐藏标题栏，预览中右上角原生 caption 按钮会覆盖内容；
  真实 Android/iOS 由系统安全区处理，无此覆盖。
