# 设计：GPUI Tailscale 启发皮肤（暖白纸 / 拓扑画布 / 近黑结果节点）

> 规范：`https://stringers.io/brands/md/tailscale.md`（tailscale-v2 · iter3 定稿）与参考图
> `https://stringers.io/brands/refs-zh/tailscale.jpg`。只借鉴色彩、字体、圆角与排版语言；
> 不使用 Tailscale 商标、3×3 点阵 Logo 图形或原业务素材。

## 1. 设计语言转译

| 规范概念 | App 内的落点 |
|---|---|
| 暖白纸 `#F9F7F6`、白卡、暖灰阶 | 页面底 `canvas #F9F7F6`、卡片 `surface1 #FFFFFF`、发丝线 `#EEEBEA`、描边 `edge #DAD6D5`、三级暖灰 `#AFACAB / #706E6D / #2E2D2D`、近黑 `#1F1E1E` |
| 蓝 = 可点 / 活跃链路；绿 = 在线 | 主按钮 / 活跃链路 / 下划线 Tab 蓝 `#4B70CC`（暗 `#7C99E0`）；绿 `#1EA672`（暗 `#38BC8A`）只给在线 / 已最新状态点与包条今天柱 |
| MagicDNS 主机名 = 设备身份证 | 仓库地址 `owner/name` 等宽 11 ink-2（行副行、详情头、键值块） |
| 设备 IP / `from → to` | 落后数 `N`（等宽 15 Medium ink-0）与 `ahead → behind`（等宽 11 ink-2） |
| 包条（14 根对数高度柱） | `packet_heights` / `packet_strip`：行内按该仓库最近提交日、Hero 按全部仓库最近提交日在 14 天窗口的分布；过去柱 ink-2 35%，今天柱绿，用高度编码 |
| 网络拓扑图（节点 + 连线） | `topology()`：UPSTREAM ⋯ 虚线 `tracks` ⋯ FORK —— 蓝线 `-N` —— 近黑 BEHIND 节点（0 落后时灰线 `0`）；令牌页「令牌流向」与设置页登录拓扑共用画布与链路原语 |
| `tailscale status` 键值块 / 终端块 | 详情等宽键值块（默认分支 / 上游 / 语言 / stars / 可见性 / 最近提交 / 编号）；设置页近黑终端块 `$ fork-sync status` |
| 标签胶囊 `tag:server` | `tag_capsule`：等宽 11、ink-2、1px edge、圆角 4、内距 6×2（内容只放 ASCII：`fork` / `public` / `stars N` / `active` / `dpapi`） |
| 控制台式下划线 Tab | `tailscale_segmented`：无轨道无胶囊，选中 ink-0 Medium + 2pt 蓝底线，未选 ink-2；计数 11 等宽 |
| 按钮 | `tailscale_button`：34px、圆角 8、禁用 40%；主按钮蓝底白字，次按钮白卡 + 1px edge，选中 blue-50 + 蓝字 + 蓝描边，幽灵 ink-2，危险红底白字 |
| 卡片 | 10 圆角 + 1px edge + 唯一 `0 1 2` 5% 轻影；无渐变、无玻璃、无大投影 |
| 暗色 | 「暖夜纸」同构映射：底 `#1B1A19`、卡 `#242322`、描边 `#474442`、蓝 `#7C99E0` / 动作 `#5B7ED6`、绿 `#38BC8A`、近黑锚点 `#0F0E0E`；灰阶偏红暖调 |
| 禁止项 | 冷蓝灰底、渐变、玻璃、霓虹、紫色；3×3 点阵 Logo 或其近似（品牌小标用「墨点—蓝线—白卡节点」节点连线母题） |

等宽字体（Cascadia Mono）只排 ASCII：`owner/name`、`2026-12-28`、`from → to`、命令与状态词
（`BEHIND` / `ONLINE` / `active`）；中文一律无衬线（Segoe UI Variable / 雅黑）。

## 2. 四屏 → 桌面三页映射

| 规范四屏 | GPUI 页面 | 结构 |
|---|---|---|
| boards（今日榜单） | 仓库页 `repos` | 等宽面包屑页头（`REPOS / YYYY-MM-DD` + 30 Semibold「今日仓库」+ `N repos` 胶囊 + 状态行 `● N 已最新 · M 落后` + 动作按钮）→ Hero 拓扑卡（白卡内 12pt 细点网格画布 + 三段节点/链路 + why 原句 + 近 14 天提交包条 `x/14`）→ 白卡设备表（下划线 Tab 工具栏 + `LIST · N 个仓库 / M 个落后` 组头 + 56px 行）→ 右侧详情栏 |
| detail | 详情栏 `details` | 顶栏 `DEVICE / 仓库详情` + 收起按钮 → 设备头（44 图标块、22 Semibold 名称、等宽地址、状态点 + 短状态词、`fork` / `public` / `stars N` 胶囊）→ what 描述 → 拓扑卡（点阵画布 + why 原句 + 状态注记）→ 同屏 14 仓库落后走势卡（`trend_line`，3pt 节点 + 末点 7pt 绿带光环）→ 等宽键值块 + 上游链接 → 底部实心白栏（打开 / 检查 / 同步此仓库） |
| ask（问一问） | 令牌页 `tokens` | 页头 → 「令牌流向」白卡（你的令牌 ⋯`encrypt`⋯ DPAPI 加密 ——`online`/`offline`—— 近黑 GitHub 节点 + 当前 Token 说明）→ 新令牌白卡（`NEW TOKEN` 眉标 + 等宽 `›` 提示符输入 + 蓝色方形发送键禁用 40% + 编辑取消）→ 已保存令牌白卡（当前项 blue-50 + `active` 胶囊 + 使用 / 显示 / 编辑 / 删除） |
| me（我的） | 设置页 `settings` | 页头「这台设备」→ 登录拓扑白卡（这台电脑 ⋯ offline/active ⋯ GitHub + 蓝色「管理 / 添加 Token」）→ 单行密度偏好设置白卡（皮肤选择器、外观 / 字号 / 并发下划线分段、外部链接下拉 + 关于行）→ 唯一近黑终端块 `$ fork-sync status`（`repos` / `behind` / `auth`）→ 页脚版本 + 日期 |

桌面适配要点：
- 移动端底部 Tab 栏 → 左侧 PAGES 侧栏（184/48，blue-50 选中 + 蓝图标文字 + Token 页脚）；
- 移动端底栏实心 → 详情底部实心白栏与页脚纸面；标题栏与状态栏均为纸底 + 发丝线；
- 详情栏三段拓扑在 348 宽会过挤，Tailscale 下默认最小有效宽度 420（仍可拖动放大、双击复位）；
- 「每屏恰好一个近黑锚点」按每个内容区成立：Hero / 详情为结果节点、令牌页为 GitHub 节点、设置页为终端块。

## 3. 代码结构

- `crates/gfs-skin/src/skins/tailscale/{mod.rs,palette.rs,tokens.rs}`：`SPEC`、亮暗色板与 `TailscaleTokens`。
- `crates/gfs-skin/src/tokens.rs`：`TAILSCALE_SKIN_ID`、`MetricLayout::TopologyBand`、`PageHeaderStyle::Breadcrumb`、`TailscaleTokens`。
- `apps/desktop-gpui/src/ui/tailscale.rs`：纯视觉原语与纯函数——`sans/display/mono`、`iso_date/today_iso/today_cn`、`commit_day_window`、`packet_heights/packet_strip`、`trend_points/trend_line`、`topology_canvas`（12pt 细点网格）、`node_card`、`link_connector`（1pt edge / 1.5pt 蓝线 + 5pt 实心圆点 / 虚线 + 等宽规则标签）、`topology`、`login_topology`、`terminal_block`、`tag_capsule`、`page_header`、`state`、`same_screen_series`；含日期 / 窗口 / 对数刻度 / 走势归一化单元测试。
- `apps/desktop-gpui/src/ui/tailscale_shell.rs`：标题栏（节点连线小标 + `FORK SYNC / 页名` + 白卡搜索 + Token 胶囊 + 窗口按钮）、PAGES 侧栏、TOKENS 下拉、等宽状态栏、白卡 Toast。
- `apps/desktop-gpui/src/ui/tailscale_pages.rs`：仓库页（Hero 拓扑卡 + 包条、下划线 Tab 工具栏、DataTable 行 / 单元格 / 表头 / 复选框）。
- `apps/desktop-gpui/src/ui/tailscale_pages/{details,tokens,settings}.rs`：详情、令牌、设置。
- 共享接入：`theme.rs`（Palette::card / table_head / 行高 56 / 表头 40）、`widgets.rs`（按钮、分段、输入面、page_header、空态）、`dialogs.rs`、`table_menu.rs`、`settings_page.rs`（picker + 页入口分发）、`repo_page.rs` / `details.rs` / `tokens_page.rs` / `repo_table.rs`（页与表分发）、`titlebar.rs` / `nav.rs` / `statusbar.rs` / `toasts.rs`（外壳分发）、`app.rs`（行高 1.45）。

## 4. 验证记录（2026-12-28）

- `cargo test -p gfs-skin`：24 passed（含 `tailscale_skin_matches_the_warm_paper_topology_baseline`）。
- `cargo check` / `cargo build -p github-fork-sync-gpui`：通过。
- Fixture 截图（`.screenshots/gpui-tailscale-{repos,tokens,settings}-{light,dark}.png`，1180×760，
  `--fixture`）：亮暗 6 图核对暖白纸底 / 白卡 edge / 点阵画布 / 包条 / 下划线 Tab / 近黑锚点（结果节点与终端块）/
  详情最小 420 宽拓扑 / 令牌流向 / 设置页首屏完整显示终端块与页脚；无 panic、无布局溢出。
- 已知差异：Rune / mirui / nsh 仅通过注册表自动出现 Tailscale 选项并按共享色板 / 圆角 / 排版通用渲染，
  未单独实现 GPUI 专属拓扑页；桌面端详情栏打开时 Hero 与详情各自有一个近黑结果节点（按左右内容区各一处锚点）。
