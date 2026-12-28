# 设计：GPUI PlayStation 启发皮肤（深海光场 / 白色焦点框 / 四键几何符号）

> 规范：`https://stringers.io/brands/md/playstation.md`（v2 移动端设计语言 · iter3 定稿）与参考图
> `https://stringers.io/brands/refs-zh/playstation.jpg`。只借鉴色彩、字体、圆角与排版语言；
> 不使用 PlayStation 的商标、Logo 或业务素材，△ ○ × □ 一律几何重绘。

## 1. 设计语言转译

| 规范概念 | App 内的落点 |
|---|---|
| 深海底 Abyss `#030817`（不用纯黑） | 全局底 `canvas #030817`（亮色为浅海雾 `#E9F0F9`）；标题栏 / 侧栏外缘 / 状态栏都不铺实底，让光束透出 |
| 顶部冷光束 Beam `#0A3A8C` | `beam_backdrop`：顶部中心多圈低透明度同心圆叠加的径向冷光（中心累计 50% 渐隐，高 420）；根视图 `app.rs` 常驻 |
| 玻璃面 Glass `#0F1C36 @72%` | 卡片 / 侧栏 / 输入台 / 菜单 / Toast：`ps.glass` + 1px 受光细边 `glass_rim` + 20 圆角（菜单 / Toast 18），**无卡片投影与渐变** |
| 字 White `#F4F7FB` / Mist `#8E9BB4` | 标题、数字、名称用 White；说明、出处、轴标、未选标签用 Mist；亮色映射为深海军蓝 `#07162E` / `#566884` |
| PS Blue `#0070D1`（全屏 ≤ 5%） | 主行动胶囊、× 圆键、进度条填充、选中短针、选中下划线、针状序列；不做大面积铺底 |
| 亮蓝 Glow `#3C9BFF` | 深底上需要被读出的蓝色数字 / 链接（详情链接行、落后语义、当前令牌胶囊字） |
| 四色符号 △ `#3FD1A8` ○ `#FF5A6E` × `#7FA8FF` □ `#F08BD0` | 只在 × 按键、按键提示、四键菱形、信息卡标题、Toast 状态符号上出现；`face_symbol` / `face_cluster` 几何重绘，90% 透明度 |
| 焦点框（一屏一个） | `focus_ring`：`RoundedRectangle(r+5).stroke(white, 2)` + 3pt `focus_gap` 间隙（亮色墨框）；只给这一屏按 × 会发生的那件事 |
| 乘号即按键 | `x_key` / `x_glyph`：几何 ×，尺寸 = 字号 × 0.32，线宽 = 字号 × 0.04（夹 1.4–2.4）与 Thin 数字同笔触，竖直居中于数字 x 高；用于榜单 / 详情倍数与圆键 |
| 四键菱形（Face Cluster） | `face_cluster`：△ 上 ○ 右 × 下 □ 左；品牌小标、空态主视觉、令牌页开机画面、设置页头像徽记 |
| 图标横排（Home Row） | 仓库页指标带 `MetricLayout::HomeRow`：按真实落后数排序，榜首 84pt + 焦点框，其余 56pt 75% 透明度，右侧自然截断出血 |
| 针状序列（Needles） | `needles`：4pt 宽圆头、log 高度、PS Blue 55%，末根白色 100% = 今天 / 当前焦点；榜单取同屏前 12 个仓库，详情取同屏 12 个仓库且末根 = 当前仓库 |
| 奖杯进度条 | 仓库行状态列 3pt 细条：轨道白 10%、填充 PS Blue、长度 = `log(1+v) / log(1+max)`（`progress_bar`） |
| 按键提示栏 | `key_hints` / `hint_item`：四色符号 + Mist 文字；详情页 `× 打开 ○ 返回 △ 检查 □ 同步`、设置页 `× 管理令牌 ○ 返回仓库 △ 打开文档 □ 切换明暗`，可点击项悬停转白 |
| 控制中心白色胶囊 | 侧栏选中项、Token 菜单当前项、工具开关选中态、分段文字下划线：选中 = 白胶囊 + Abyss 深字；不选 = Mist |
| 细而大的字 | 页名 32 Light、详情名 32 Light（多行换行不截断）、令牌大标题 34 Light、设置页名 30 Light、Hero 数字 Thin（62 / 50）、卡片标题 15 Regular；英文小标签全大写宽字距（细空格模拟 +1.5） |
| 禁止项 | 纯黑 `#000`、霓虹紫粉渐变、漂浮符号 / 粒子、满宽方块柱、遮罩压暗焦点框、一屏多个焦点框 |

## 2. 四屏 → 桌面三页 + 详情栏映射

| 规范四屏 | GPUI 落点 | 结构 |
|---|---|---|
| boards（今日榜单） | 仓库页 `repos`（沿用既有分支） | 宽字距眉标 + 32 Light 页名 + 玻璃计数胶囊 + 动作组 → 玻璃指标带（Home Row + 紧凑英雄区 + × 按键 62 Thin 落后数 + 12 根针状序列）→ 玻璃面板内无轨道文字分段工具栏（Fork / 全部 + 全部 / 落后 / 领先 / 最新 / 异常，五个筛选全部露出）→ `BOARD · N 个仓库 / M 个落后` 组头 → 58px 主机列表行（36pt 玻璃图标块 + 名称 / owner + 18 Light 落后数 + 3pt 对数进度条 + 正圆勾选，选中行 Glow 淡底 + 3pt PS Blue 短针） |
| detail | 详情栏 `details`（新增） | `DETAIL · 仓库详情` 顶栏 → 76pt 图标 + 来源 / 可见性眉标 → 32 Light 名称（多行不截断）+ 副题 + 描述 → **行动排紧跟标题**：焦点框 + PS Blue 胶囊「× 打开 GitHub」（右键选浏览器）+ 玻璃「△ 检查」「□ 同步」→ × 按键 + 50 Thin 落后数 + 针状序列 → 两张玻璃信息卡（□ 仓库信息 / ○ 同步状态与三条链接行）→ 页底按键提示 |
| ask（问一问） | 令牌页 `tokens`（新增） | `TOKENS · 日期` 眉标 + 34 Light 两行大标题 + 说明 → 120pt 四键菱形 + Beam 光晕（开机画面）→ 三条无底色建议行（○ 当前生效 / △ 回到仓库 / □ 外观与皮肤）→ **焦点框包住输入台**（名称 / Token 输入 + 蓝色 × 圆键 + 编辑态取消）→ 已保存令牌玻璃列表（当前行 Glow 淡底 + 3pt PS Blue 短针 + 当前胶囊 + 使用 / 显示 / 编辑 / 删除） |
| me（我的） | 设置页 `settings`（新增） | 居中 `PROFILE · 日期` 眉标 → 120pt 玻璃圆盘 + 四键菱形徽记 + Beam 光晕 → 30 Light「这台电脑」→ **焦点框包住登录台**（当前令牌信息 + 蓝色 × 圆键进入令牌页）→ 偏好设置玻璃列表（皮肤 / 外观 / 字号 / 并发 / 外部链接全部业务选择器 + 关于行）→ 页尾按键提示 + footer 贴底 |

桌面适配要点：
- 移动端底部 Tab 栏 → 左侧悬浮玻璃侧栏（184 / 48，20 圆角 + 受光细边，选中项白色胶囊 + Abyss 深字，底部 Token 胶囊）；
- 移动端顶部搜索 → 桌面标题栏居中玻璃胶囊搜索（`Ctrl F`，仅仓库页）；标题栏 / 状态栏透出 Beam 冷光，只用发丝线分隔；
- 移动端控制中心底栏的白色胶囊语言 → 侧栏选中项、Token 下拉当前项、工具开关选中态、分段选中下划线；
- 「一屏一框」按内容区成立：仓库页焦点框在榜首图标，详情栏打开时让位给详情主按钮；令牌页在输入台；设置页在登录台；
- 详情栏默认 360 宽可拖拽 / 双击复位：标题允许换行不截断，信息卡纵向堆叠，内容超出时内部滚动，页底按键提示固定；
- 全部业务交互（筛选 / 排序 / 列宽 / 右键菜单 / 详情拖拽 / 令牌增删改切 / 设置切换 / 外部链接右键选浏览器）
  与 GPUI 基准共用同一组元素 id 与回调。

## 3. 代码结构

- `crates/gfs-skin/src/skins/playstation/{mod.rs,palette.rs,tokens.rs}`：`SPEC`（order 120）、亮暗色板与 `PlaystationTokens`。
- `crates/gfs-skin/src/tokens.rs`：`PLAYSTATION_SKIN_ID`、`MetricLayout::HomeRow`、`PageHeaderStyle::Console`、`PlaystationTokens`。
- `apps/desktop-gpui/src/ui/playstation.rs`：纯视觉原语与纯函数——`FaceSymbol`、`face_symbol`、`face_cluster`、`focus_ring`、
  `beam_backdrop`、`face_disc`、`hero_face`、`x_key` / `x_glyph`、`key_number`、`needles`、`progress_bar`、`app_tile`、`repo_tile`、
  `console_button`、`round_x_button`、`card_title`、`page_header`、`state`、`hint_chip`、`key_hints`、`round_action`、`status_color`、
  `wide_label`、`today`；含 × 键比例 / 焦点框外扩 / 针状序列对数高度 / 奖杯进度 / 宽字距单元测试。
- `apps/desktop-gpui/src/ui/playstation_shell.rs`：标题栏（四键菱形小标 + `FORK SYNC / 页名` + 玻璃搜索 + Token 胶囊）、
  悬浮玻璃侧栏、Token 下拉、状态栏、玻璃 Toast。
- `apps/desktop-gpui/src/ui/playstation_pages.rs`：页面分发 + 共用件（`glass_panel`、`details_splitter`、`kv_row`、`link_row`、`hint_item`）。
- `apps/desktop-gpui/src/ui/playstation_pages/{details,tokens,settings}.rs`：详情、令牌、设置。
- 共享接入：`theme.rs`（`PlaystationSkin`、玻璃 `card`、行高 58 / 表头 40 / 工具栏 48、表头与选中自绘）、`widgets.rs`（按钮 / 分段 /
  输入面 / 页头 / 空态 / 标签 / 工具开关 / 状态符号 / 语义色）、`dialogs.rs`、`table_menu.rs`、`settings_page.rs`（选择器胶囊 + 页入口分发）、
  `metrics.rs`（HomeRow 指标带）、`repo_page.rs` / `repo_table.rs`（仓库页与表格分支）、`details.rs` / `tokens_page.rs` / `settings_page.rs`（页分发）、
  `titlebar.rs` / `nav.rs` / `statusbar.rs` / `toasts.rs`（外壳分发）、`app.rs`（光束背景与行高 1.45）。

## 4. 验证记录（2026-12-28）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 4`：退出码 0，0 告警。
- `cargo test -p gfs-skin -p github-fork-sync-gpui --lib -j 4`：gfs-skin 24 passed、GPUI 71 passed，0 failed。
- `cargo build -p github-fork-sync-gpui -j 4`：成功（`target/debug/github-fork-sync.exe`）。
- Fixture 截图（`.screenshots/gpui-playstation-{repos,tokens,settings}-{dark,light}.png` 与
  `gpui-playstation-empty-{repos,tokens}-dark.png`，1180×760，隔离 `GFS_CONFIG_DIR=.tmp/playstation-one-*`，`skin: "playstation"`）：
  - repos 亮暗：Abyss + 顶部 Beam、悬浮玻璃侧栏白色选中胶囊、玻璃指标带（榜首 84pt + 焦点框、× 62 Thin、12 根针状序列末根白）、
    无轨道文字分段、58px 主机列表行 + 3pt 对数进度条、详情栏行动排（焦点框 + × 打开 GitHub / △ 检查 / □ 同步）与信息卡；
  - tokens 亮暗：34 Light 两行大标题、120pt 四键菱形 + Beam 光晕、三条无底色建议行、带焦点框的输入台与蓝色 × 圆键、
    已保存令牌当前行 Glow 淡底 + 3pt PS Blue 短针 + 当前胶囊；
  - settings 亮暗：居中 `PROFILE` 眉标、120pt 玻璃圆盘四键徽记、带焦点框的登录台 + 蓝色 × 圆键、偏好设置玻璃列表、
    页尾按键提示与 footer 在首屏贴底栏上方完整可见；
  - empty：无 Token 时仓库页空态（四键玻璃圆盘 + 添加 Token 主按钮）与令牌页空态（空列表四键菱形）。
- 已知差异：Rune / mirui / nsh 仅通过注册表自动出现 PlayStation 选项并按共享色板 / 圆角 / 排版通用渲染，
  未单独实现 GPUI 专属页面；移动端参考图为单列布局，桌面端按上述适配重排为侧栏 + 主区 + 详情栏；
  规范中的「今日奖杯分级 / 底栏渐隐遮罩」属于移动端榜单组件，桌面端以筛选计数 + 状态栏 / 玻璃面板承担同等信息。
