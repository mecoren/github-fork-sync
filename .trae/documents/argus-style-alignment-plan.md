# 界面按 Argus 风格统一改造计划

## 1. 目标与范围

用户诉求（已确认）：

1. 修复标题栏“不规范、位置不对”：主题切换按钮与窗口最小化/最大化/关闭按钮垂直错位。
2. 列表（仓库表格）样式按 `C:\Develop\project\00_AI\Argus` 的视觉规范重做。
3. 改造范围为“完整对齐 Argus”：标题栏、左侧导航、页面标题区、指标卡带、工具栏/筛选、表格列表、右侧详情栏、状态栏、令牌/设置页卡片、对话框按钮。
4. 表格“状态”列由彩色胶囊改为 Argus 的“圆点 + 文字”。

非目标：不改业务逻辑、数据流、GitHub 请求；不引入 Argus 的图表/置顶窗口功能（置顶按钮的位置由主题切换按钮替代）。

## 2. 现状分析（基于代码探索）

- 技术栈：GPUI + `gpui-kit = 0.11.0`（gpui-component 0.11 提供 DataTable / Input / Button），自绘无边框标题栏 + Mica 背景，见 [lib.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/lib.rs#L51-L73)。
- 标题栏 [titlebar.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/titlebar.rs)：
  - 栏高 48，主题按钮 32×32 在主轴上居中（上下各 8px）；窗口按钮 46×32 放在 `.items_start()` 容器里贴顶 → 两者垂直相差 8px，正是截图红框处。
  - 窗口按钮用 `IconName::Minus / Square / X` 通用图标，不是 Fluent 窗口字形，最小化线过细发虚。
  - 主题按钮与窗口按钮之间有 1px 竖分隔线；标题栏有 `border_b_1` 底边线。Argus 都没有。
- 表格 [repo_table.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/repo_table.rs)：
  - `render_th` 给每个表头格手刷 `palette.hover_strong` 灰底 → 出现整条灰色表头带。
  - 列定义使用 `.sortable()`，组件（gpui-component `state.rs::render_sort_icon`）会在每个可排序列尾部画 `ChevronsUpDown` 双箭头，截图里“仓库/状态/更新”右侧的小箭头即由此产生，且与 App 自己的排序状态无关。
  - 选中有 `accent.opacity(0.1)` 底色 + 2px 左条（上下缩进 3px）；无行悬停。
  - 状态列是带淡色底的圆角胶囊。
- 主题 [theme.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/theme.rs#L191-L205)：`table_head = hover-strong`、`table_row_border = stroke * 0.55`；而 Argus 两者均为透明。
- 指标 [metrics.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/metrics.rs)：4 张独立描边卡 + 12px 间隙；Argus 是一整条 128px 卡带、内部 1px 竖分隔。
- 状态栏 [statusbar.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/statusbar.rs)：横跨整窗（含导航下方）且有顶边线；Argus 的状态栏在内容列底部（导航右侧），无边框。
- 导航 [nav.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/nav.rs)：34px 行高、6px 圆角、2px 间距、右侧描边线、选中图标用 accent 色、无折叠按钮；Argus 为 36px 行高、4px 圆角、4px 间距、无右边线、顶部有 36px 折叠按钮。
- 页面标题 [widgets.rs](file:///c:/Develop/project/00_AI/github-fork-sync/src/ui/widgets.rs#L46-L76)：26px 标题 + 下方副标题 + 底部对齐操作；Argus 页面栏为单行 32px、20px display 字体标题、右侧 32px 工具按钮。
- 主题 token 与 Argus 的 `resources/theme.json` 基本一致，但 Palette 缺 `control / control-hover / control-edge / surface` 等语义，工具栏按钮/输入框无法按 Argus 的“控制面 + 更强底边”绘制。

## 3. Argus 视觉基线（本次要抄写的关键数值）

来源：`Argus/src-gpui/src/frontend/{caption.rs, layout.rs, tables/*, pages/vitals.rs, theme.rs}` 与 `Argus/docs/images/screenshot-en-light.png`。

### 3.1 标题栏（caption.rs / layout.rs toolbar）

- 总高 48；**无底边线**，背景与窗口一致。
- 左侧品牌：logo 24px + 应用名 14px，行内 gap 10，左内边距约 12。
- 搜索框：高 32、圆角 4、1px `stroke` 边框、`control` 背景、底边重 1px（control-edge）、前缀 16px 搜索图标；悬停 `control-hover`；有内容时边框 accent 55%、背景 `mix(control, accent, 9%)`、底部 1px accent；垂直居中（top = (48-32)/2）。
- 右侧窗口按钮：每个 **46×32**，贴窗口右上角（行顶部对齐），悬停 `control-hover`，按下 `press`，关闭悬停为 Windows 红 `danger` + 白字形；图标用 `WindowMinimize / WindowMaximize（最大化时 WindowRestore）/ WindowClose`。
- Argus 的“置顶”按钮与窗口按钮同尺寸、同一排、无分隔线；本项目用主题切换按钮占据该位置（保留原功能）。

### 3.2 表格列表（tables/）

- 行高 30，表头高 34（`DataTable::header_row_height(34)`）。
- **表头背景透明、行分隔线透明**（Argus `table_head = layer.opacity(0)`、`table_row_border = stroke.opacity(0)`）。
- 表头文字 12px：未排序列 `muted`；当前排序列 `ink` + MEDIUM，并在文字后紧跟 12px `ChevronUp/ChevronDown`（不画组件自带的双箭头）。
- 表头单元格悬停：`bg(hover)` + 圆角 4。
- 单元格左右内边距 10px。
- 行：圆角 4；悬停 `table_hover`（= `hover`）；选中 `accent.opacity(0.15)` 填充 + 左侧 3px accent 指示条（上下各缩进 8px，圆角 2）。
- 状态：7px 圆点 + 状态色文字，无胶囊底。
- 列表卡片：圆角 8、1px `stroke` 边框、`layer` 背景、`overflow_hidden`。
- 滚动条已在本项目 theme.rs 中按 Argus 实现（10px 透明轨、4px 圆角滑块、常显），保持不变。

### 3.3 指标带（pages/vitals.rs）

- 一整张卡：高 128、圆角 8、1px `stroke` 边框、背景为 `background.blend(layer)` 的不透明面（Argus 的 `chart_surface`）。
- 内部四列 `flex_1`，列间 1px `stroke` 竖分隔线；首尾列随卡片圆角裁切。
- 列内容：上内边距 11、左右 16、gap 5；第一行 `6px 彩色圆点 + 12px muted 标签`；数值 34px display 字体、字重约 330、行高 1.05、`ink` 色；底部说明 12px `muted`。

### 3.4 其他

- 页面栏：高 32 一行；标题 20px display、MEDIUM；右侧工具按钮 32px 高；页面内容左右边距 12。
- 左侧导航：宽 184 / 收起 48；内边距 4；条目高 36、圆角 4、间距 4、左右 12、文字 13；选中 `hover-strong` 底 + `ink` 文字（图标同色，不用 accent）+ 3×16 圆角 2 的左侧指示条；顶部 36px 折叠按钮（Menu 图标）。
- 状态栏：内容列底部，`pt 6 / pb 8 / px 16`，12px `faint` 文字，无边框。
- 工具按钮：高 32、圆角 4、1px `stroke` 边框、`control` 背景、重 1px 底边、悬停 `control-hover`、按下 `press`。
- 设置/令牌卡片：`px 16 / py 12`、圆角 6、1px `stroke`、`layer` 背景；标题 13、说明 12 muted、图标 20。

## 4. 改动清单

### 4.1 `src/theme.rs`

- `PAGE_PADDING` 16 → 12（页面内容边距对齐 Argus）。
- 新增 `Palette` 字段并填充：
  - `control = token("control")`、`control_hover = token("control-hover")`；
  - `control_edge`：新增 `fn remainder(under, over)`（照抄 Argus theme.rs），`remainder(stroke, stroke_strong)`；
  - `surface`：`{ a: 1., ..background.blend(layer) }`（Argus `chart_surface` 等价物）。
- 表格语义 token 改为 Argus 值：
  - `table = layer.opacity(0.)`
  - `table_head = layer.opacity(0.)`
  - `table_head_foreground = ink-2`
  - `table_row_border = stroke.opacity(0.)`
  - `table_active = accent.opacity(0.15)`
  - `table_active_border = accent.opacity(0.)`
  - `table_even = layer.opacity(0.)`
  - `input = control`（组件输入框默认面色）
- 新增 `pub fn display()` → `"Segoe UI Variable Display"`；`pub fn mix(a, b, t)`（照抄 Argus `mix`）供搜索框/选中态混色。
- 保留现有 `install_scrollbar`（已是 Argus 规格）。

### 4.2 `src/ui/widgets.rs`

- `button()`：改为高 32、左右 12、圆角 **4**、去掉 `shadow_xs()`（Argus 工具按钮无投影）；`icon_button()` 同步改为 32×32、圆角 4。
- 新增：
  - `control_edge(palette) -> Div`：`absolute left 3 right 3 bottom -1 h 1 bg(control_edge)`；
  - `accent_edge(color, width) -> Div`：`absolute left 3 right 3 bottom 0`；
  - `tool_button(id) -> Button`：32×32、圆角 4、1px `stroke` 边框、`control` 背景、内嵌 `control_edge`、悬停 `control_hover`、按下 `press`、图标 16、文字 `ink`，支持 `.loading()`（刷新按钮用）。
  - `segmented(entries)`：Argus 分段控件（轨道 `p2 + 1px stroke + 圆角 6 + layer 背景`；选项高 26、左右 10、圆角 4、12.5px；选中 `control_checked` 面 + `ink`，未选中 `muted`，悬停 `hover` + `ink`；可带 trailing 计数文本 `faint`）。
- `page_header()` 重写：单行 `h(32)`、`items_center`；标题 20px `display()` + MEDIUM；副标题 12px muted 与标题同行（gap 8，保留信息量，不增加行高）；右侧 actions。不再使用 26px 标题 + 副标题两行。
- `empty_state()`：图标 40px、`faint` 色；标题 13.5 MEDIUM；说明 12.5 muted；gap 3；action 使用 32px 工具按钮。用于详情空态与表格空态。

### 4.3 `src/ui/titlebar.rs`（重写布局）

结构：`h(48) flex items_center`，去掉 `border_b_1`。

1. 品牌区（`flex_shrink_0`，`window_control_area(Drag)`）：`GitFork` 图标 24（accent）+ “GitHub Fork 同步” 14px MEDIUM + 当前 Token 名 12px muted。
2. 搜索区（仅 `Page::Repos`）：外层 `flex_1 min_w_0 flex justify_center`，宽度 `(viewport*0.3).clamp(180, 480)`，高 32，圆角 4，1px 边框：
   - 默认：`border = stroke`，`bg = control`，内部 `control_edge`；
   - `app.query` 非空：`border = accent.opacity(0.55)`，`bg = theme::mix(control, accent, 0.09)`，底部 1px `accent_edge`；
   - hover：`bg(control_hover)`；
   - 内容：`Input::new(&app.search_input).small().cleanable(true).appearance(false).h_full().text_size(13).prefix(Icon::new(Search).small().text_color(muted/accent))`。
   - 搜索框不再紧贴品牌，改为在品牌与窗口按钮之间水平居中（Argus 行为）。
3. 右侧 caption 列：`.h_full().flex().flex_col()`，第一行按钮组，第二行 `.flex_grow(1.).window_control_area(Drag)`（Argus `title_row` 结构）。
   - 按钮统一 46×32：主题切换（`Contrast`，tooltip“切换主题”，点击 `set_theme`）、最小化（`WindowMinimize`）、最大化/还原（按 `window.is_maximized()` 切换 `WindowMaximize`/`WindowRestore`）、关闭（`WindowClose`）。
   - 悬停：普通按钮 `bg(control_hover)`；关闭 `bg(danger).text_color(on_danger)`；按下 `bg(press)`。
   - 删除主题按钮与窗口按钮之间的 1px 分隔线。

### 4.4 `src/ui/nav.rs`

- 容器：宽 184/48、`py(8) px(4)`、**去掉 `border_r_1`**、`flex_col gap(4)`。
- 顶部新增折叠按钮：36 高、左右 12、圆角 4、`Menu` 图标 16、`muted`，悬停 `hover` + `ink`，tooltip “收起导航/展开导航”，点击 `app.toggle_nav(window, cx)`；仅展开状态显示文字（收起时图标居中）。
- 条目：36 高、圆角 4、左右 12、文字 13、选中 `bg(hover_strong)` + `ink`（图标继承 `ink`，不再用 accent），未选中 `muted`，悬停 `hover`，按下 `press`。
- 指示条动画：行距变为 36 + 4 = 40；`indicator_top = selected*40 + 10`（16px 高指示条在 36px 行内居中）。
- 底部 Token 区：去掉卡片底/边框，改为条目样式（36 高、圆角 4、左右 12、悬停 `hover`）；`7px` 状态点 + 12.5px muted 名称。

### 4.5 `src/app.rs`

- 把状态栏从根节点移到内容列内部：
  - 根：`titlebar + div(flex_1){ nav | div(flex_1 flex_col){ page_area, statusbar } }`；
  - 这样导航延伸到窗口底部，状态栏只在内容列下方（与 Argus `body` 结构一致）。
- 页面入场动画、键盘处理、对话框/Toast 层保持不变。

### 4.6 `src/ui/statusbar.rs`

- 去掉 `border_t_1`；`px(16)`、`pt(px(6.))`、`pb(px(8.))`，高度仍为 28；文字 12px、`faint`；保留状态点、计数、进度条与并发信息。
- 进度条颜色/高度不变。

### 4.7 `src/ui/metrics.rs`

- 4 张卡合并为一条：
  - `h(128) flex_shrink_0 mx(px(12.)) my(px(12.))`、`rounded(8)`、`border_1(stroke)`、`bg(surface)`、`overflow_hidden`、四列 `flex_1`；
  - 第 2 列起 `border_l_1(stroke)`。
- 每列：`pt(11) px(16) flex_col gap(5)`：
  - 第一行：6px 彩色圆点 + 12px `muted` 标签（仓库总数=ink/muted 点、Fork=accent、落后=warning、已选=accent）；
  - 数值：34px `display()`、`FontWeight(330.)`、`line_height(1.05)`、`ink`（不再按指标给数值上色）；
  - 说明：12px `muted`。
- 卡片不可点击（Argus 的 vitals 卡可点开设备页；本项目无对应页面），因此不加悬停态。

### 4.8 `src/ui/repo_page.rs`

- 页面容器 `p(px(12))`（`theme::PAGE_PADDING`）。
- 头部：`widgets::page_header` 新样式；actions 中 “检查状态” 用 `tool_button` 风格的带文字按钮（h32、圆角 4、描边；图标+文字），“同步选中” 保留 primary 但 `h(32).rounded(4)`。
- 内容卡片：`border_color(palette.stroke)`（由 `stroke_strong` 降级）、`bg(palette.layer)`（由 `layer_strong` 降级）、圆角 8 不变、`overflow_hidden`。表格与详情栏仍共用一张卡，中间保留 1px 分隔 + 拖拽条。
- 卡片工具栏改为 Argus 风格：
  - 高 48、左右 12、**去掉 `border_b_1`**；
  - “只看 Fork” 复选框保留（组件 Checkbox）；
  - 1px×20px 竖分隔线保留；
  - 5 个状态筛选项改为 `widgets::segmented` 分段控件：选项文案 `全部/落后/领先/最新/异常`，尾部 `faint` 计数；去掉彩色圆点与胶囊底；
  - 右侧“重新加载”“显示/隐藏详情”改为两个 `tool_button`（32×32），保留 loading 与 tooltip。
- 表格：`DataTable::new(table).small().header_row_height(34).bordered(false).fixed_cols_border(false).stripe(false).scrollbar_visible(true, true)` 保持不变。
- 空态：Token 缺失/加载中/无仓库均改用新的 `widgets::empty_state`（Argus 风格图标+文案）。

### 4.9 `src/ui/repo_table.rs`

- 列定义：
  - 去掉全部 `.sortable()`（消除组件双箭头）；保留 `fixed_left/resizable(false)` 等；
  - 为内容列设置 `.paddings(Edges { left: 10, right: 10, top: 0, bottom: 0 })`；选择列 `paddings(0)`（复选框居中）。
- 删除 `perform_sort` 实现（不再由组件触发）。
- `render_th`：
  - 选择列：`size_full().items_center().justify_center()`，**不设背景**；
  - 其它列：`id`、`w_full h_full`、`flex items_center gap(2)`、`rounded(4)`、`cursor_pointer`、`hover(bg(hover))`；
  - 标签 12px：当前排序列 `ink` + MEDIUM，否则 `muted`；当前排序列在其后追加 12px `ChevronDown`（降序）或 `ChevronUp`（升序）；
  - `on_click`：同一列切换升降序，新列默认升序，调用 `app.set_sort(key, descending, cx)`（沿用 `SortKey::Name/Status/Updated`）。
- `render_tr`：
  - 保留 `id/relative`；`.rounded(px(4.))`；
  - 悬停：未选中时 `hover(bg(palette.hover))`；
  - 选中（详情）：`bg(accent.opacity(0.15))` + 左侧 3px 条（`top(8) bottom(8) w(3) rounded(2) bg(accent)`）；
  - 勾选同步的行：仅 `hover` 底色（不再叠加选中色）。
- `render_td`：
  - 名称列：fork 图标 16 + `owner/` muted + name 12.5 MEDIUM（保持）；左右由列 padding 提供；
  - 状态列：改为 `7px 圆点 + 12px 状态色文字`，**删除胶囊背景/高度/内边距**；
  - 更新列/描述列/主页列：字号 12，颜色 muted/faint/accent 保持。
- 复选框：尺寸 14 → 16、圆角 3 → 4、未选中边框用 `stroke_strong`（对齐 Windows 11/Argus 观感），选中仍为 accent 填充 + 白色勾。
- `render_empty`：改为新 `empty_state`（无图标或 40px Inbox 图标 + 12.5px muted 文案，可附“清除筛选”按钮），与 Argus 表格空态一致（Argus 表格空态只显示文字 + 可选清除按钮）。

### 4.10 `src/ui/details.rs`

- 背景由 `layer_strong` 改为 `layer`（与卡片一致），左侧 1px `stroke` 分隔保留。
- 空态：`IconName::Inbox`（或 `PanelRight`）40px `faint` + 标题 13.5 + 说明 12.5 muted，居中；修复图标过小、像“方框”的观感。
- 头部区（仓库名/描述）：`px(16) py(12)`，标题 14 MEDIUM，描述 12 muted。
- 状态行：去掉淡色胶囊底，改为 `7px 圆点 + 12.5px 状态色文字`（与列表一致）；错误详情块的 danger 淡底保留（Argus 的警告块同样有淡底）。
- 信息行（默认分支/上游/语言/Stars/最近更新）：保持 label 12 muted + 值 12.5 ink。
- 底部操作按钮：`h(32).rounded(4)`，间距不变；primary 仍用于“同步”。
- 分隔条拖拽逻辑保持不变（8px 热区 + 2×32 握把）。

### 4.11 `src/ui/settings_page.rs` / `src/ui/tokens_page.rs`

- 页面容器改为 `p(12)`；`page_header` 自动套用新样式。
- 设置卡片：`px(16) py(12)`、圆角 6、`border(stroke)`、`bg(layer)`；左侧图标 20 + 标题 13 + 说明 12 muted；右侧控件 32px 高（分段控件沿用现有实现，仅统一高度/字号）。
- 令牌“添加/编辑”卡与令牌行：圆角 6、边框 `stroke`、背景 `layer`（当前选中态仍用 accent 边框）；输入框高 32、圆角 4、边框 `stroke`、背景 `control` + `control_edge`；字段标签 12 muted。
- 按钮统一使用 `widgets::button()`（h32/圆角 4/无投影），主操作 primary。

### 4.12 `src/ui/dialogs.rs` / `src/ui/toasts.rs`

- 对话框圆角 10 → 8（Argus `radius_lg`），边框 `stroke`、背景 `flyout` 保持；按钮使用改版后的 `widgets::button`（圆角 4）。
- Toast 保持右下角（`bottom 42` 在 28px 状态栏之上仍成立），不改结构。

## 5. 关键假设与决策

1. 主题切换按钮并入窗口按钮组（占据 Argus “置顶”按钮的位置），不新增置顶功能；删除原竖分隔线。
2. 搜索框按 Argus 方式在品牌与窗口按钮之间居中；不做 Argus 的逐帧区域测量逻辑（窗口最窄 980px 时仍可用）。
3. 页面标题保留副标题文本，但与标题同行显示以避免头部变高（Argus 没有副标题；这样兼顾信息与高度）。
4. 状态胶囊改为圆点+文字后，颜色语义仍由 `Palette::status` 提供。
5. 表格空态不放大图标：Argus 表格空态是“文字 + 可选按钮”；详情栏空态才用图标+标题+说明。
6. 复选框继续使用项目现有的自绘 face（不换成组件 10px 小复选框），只调整尺寸为 16px。
7. 不复制 Argus 的 vitals 图表、分区表头、列筛选弹层等复杂交互，只复制其视觉参数。

## 6. 验证步骤

1. `cargo check`（确保 gpui-kit 0.11 API：`Input::prefix`、`window.is_maximized`、`IconName::WindowRestore` 均可用）。
2. 运行 fixture 并截图核对：
   - `cargo run -- --fixture`，用 `scripts/capture-window.ps1 -ProcessName github-fork-sync -Out .screenshots/argus-light.png` 截图；
   - `cargo run -- --fixture --theme dark`，同法截 dark 图。
3. 截图逐项核对：
   - 标题栏：主题按钮与最小化/最大化/关闭在同一 46×32 排、贴右上角；无分隔线、无底边线；窗口图标为标准字形；搜索框垂直居中、样式正确。
   - 列表：表头无灰底；仅当前排序列有单箭头；行悬停/选中（15% accent + 3px 左条）正确；状态为圆点+文字；无行分隔线。
   - 指标带为一张卡、四列带竖分隔线，数值用 display 字体。
   - 导航条目 36px/圆角 4、顶部折叠按钮可用；状态栏只在内容列底部、无顶边线。
4. 交互回归：切换主题、展开/收起导航、拖动详情分隔条、切换筛选分段、三列排序、打开令牌/设置页、同步确认对话框、Toast 显示。
5. 最小窗口 980×640 下检查：标题栏按钮不重叠、搜索框收缩不溢出、指标带四列可读、筛选分段不换行。

## 7. 风险与处理

- gpui-kit 组件内部会给表头追加排序图标：通过移除 `Column::sortable()` 并从 delegate 的 `render_th` 自行绘制箭头解决（已确认 0.11 `render_sort_icon` 的触发条件）。
- `Palette` 缓存键仍为 `(mode, primary)`：新增字段均由同一 token 源派生，不引入新的缓存失效条件。
- Mica 下透明背景与 `layer` 卡片叠加：表格/指标/导航均使用 Argus 同款半透明 layer，若观感偏灰，可在 `theme.rs` 用 `background.blend(layer)` 提升为不透明 `surface`（指标带已如此处理）。
- 状态栏移入内容列会影响导航底部空间：Token 区使用 `flex_1` 占位，不会贴边溢出。
