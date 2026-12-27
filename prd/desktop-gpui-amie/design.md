# 设计：GPUI Amie 皮肤（暖白日历纸上的粉彩时间块）

## 1. 分层与文件职责

```text
crates/gfs-skin/src/skins/amie/
  mod.rs        SPEC：id "amie"、显示名 "Amie"、order 100、amie: Some([..])
  tokens.rs     SHAPE（卡 16 / 控件 999 / 事件块 10 / 复选框 999 / metrics 68 / flat=false）
                MOTIF（MetricLayout::AgendaBand、PageHeaderStyle::Agenda、NumberStyle::Text）
                TYPOGRAPHY（30 Bold / 22 Semibold / 17 Semibold）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、AmieTokens（含六组粉彩三件套）

crates/gfs-skin/src/tokens.rs
  AMIE_SKIN_ID、SkinPref 归一化、MetricLayout::AgendaBand、PageHeaderStyle::Agenda、
  AmieTokens、SkinSpec.amie / ResolvedSkin.amie

crates/gfs-skin/src/skins/{apple,default,feishu,figma,framework,ikea,nomos,nothing,playdate,remarkable,teenage}/mod.rs
  补 amie: None

apps/desktop-gpui/src/skin.rs
  重导出 AmieTokens

apps/desktop-gpui/src/theme.rs
  AmieSkin（Hsla 化）+ pastel(index) -> (fill, ink_on_fill, edge) / card_shadow() / lift_shadow()
  row_height() 72 / header_height() 36 / toolbar_height() 44（仅 Amie）
  Palette::card() → 原样返回（网格直接印在暖白纸上）；Palette.surface → canvas（纸色固定覆盖层）
  apply() 对 Amie 关闭表格自带 hover/active/row_border/ring 矩形底色与 title_bar 底色

apps/desktop-gpui/src/ui/amie.rs
  纯函数（可单测）：
    event_height_log(m) = 44 + 18*log10(max(m, 1))
    block_tier(h)       → h < 72 ? TwoLine : ThreeLine
    WeekDay { label, day, is_today, is_weekend } / week_strip_days(today: Date) -> [WeekDay; 7]
    MiniDay { day, is_today, level } / mini_calendar_days(today: Date, levels: [u8; 14] 或按种子) 
    HOLE_RADIUS = 4.5 / hole_centers(width) -> [(f32, f32); 2]（y = 5.0，y + r = 9.5 < 10）
    tear_off_layout / rotation helper
  视觉组件（GPUI Div / Svg / canvas）：
    numeric()（theme::sans() + tnum feature）/ tracked_eyebrow(text)（用 U+200A hair space 模拟 +0.6 字距，避免全空格过宽）
    pastel(palette, index) -> Pastel { fill, ink, edge, soft_ink, icon_bg }
    paper_card(palette, div)（surface1 白底 + 1px hairline + 16 圆角 + card_shadow）
    edge_bar(color, top, bottom)（3pt 左竖条，rounded_l 跟随块圆角）
    calendar_mark(palette)（标题栏通用日历纸小图形：白纸 + 珊瑚顶条 + 2 孔）
    keycap / return_keycap（自绘 SVG return 箭头路径 M…，绝不使用 ↩ 字符）
    color_ring_avatar(palette, text, size)（内联 SVG 6 段圆弧 stroke + 纸白圆 + GPUI 文字）
    tear_off_calendar(palette, count_text)（多层单色内联 SVG 叠放，各层 <g transform="rotate(-4 …)">
      同圆心旋转，分别承载白纸/阴影、珊瑚条/孔、文字、6 枚贴纸，保证旋转 -4° 后文字与图形严格对齐且各自保色）
    mini_calendar_card(palette, today, levels)（14 格真实日期，格高 30，今天珊瑚描边）
    detail_value_row(palette, icon, value, note)（44pt 槽灰图标 + 只写值 + 灰注释）

apps/desktop-gpui/src/ui/amie_pages.rs
  整页布局（titlebar / nav / token_menu / statusbar / toast / repo_page / week_band /
  details / tokens_page / settings_page）与表格行 repo_row、单元格 repo_cell、表头 repo_th_label；
  共享文件只保留 2–5 行 `palette.amie.is_some()` 分发钩子与可见性开放（caption_cluster、
  checkbox_face、select_all_checkbox、settings choices 等设为 pub(crate) 复用），其余皮肤零影响。

apps/desktop-gpui/src/ui/*（共享文件中的 2–5 行钩子）
  widgets.rs    button / Tone::foreground（主 = 墨底白字实心胶囊 + 禁用 40%，次 = 白底发丝线胶囊，幽灵，危险 = 樱粉底 + 樱深墨字胶囊；
                Select = 墨胶囊白字）
                segmented（Amie 日历本切换：无轨道底、无彩点无 symbol、选中墨胶囊 + 白字 + 白 5pt 圆点、未选灰字 hover 浅纸灰）
                input_face（白底胶囊 999 + #EDEBE6 发丝线，聚焦墨描边）
                chip（白底发丝线胶囊小字 / 灰字）/ section_label（11 Semibold 眉标 + U+200A 字距）/ kbd（键帽：白底、1px 发丝线、底部 1.5pt 深边）
                status_symbol（Amie 分支：6pt 小圆点用对应粉彩 edge 或深墨，避免原彩柱方块杂色）
                page_header（Agenda 页头：今日日期眉标 + 30 Bold 负字距标题 + 15 Regular muted 副标题 + 右侧动作）
                empty_state / loading_state（保持骨架单色 + 一枚珊瑚小圆点缀）
  titlebar.rs   amie_titlebar + amie_search_box（胶囊搜索 + 右侧 Ctrl K 键帽）
  nav.rs        amie_nav（日历本列表，选中墨胶囊 + 白点）+ 底部 Token 白卡 + amie_token_menu
  repo_page.rs  Amie 页边距 20、无外边距卡片包裹 table_panel、工具栏直接印在纸上；page_actions 沿用并走 Amie button
  metrics.rs    Amie 分支 → week_band：白纸圆角 16 卡（高 68），左周条、右全天摘要（真实 metrics 数据）
  repo_table.rs render_th（select 列空、name 表头带 select-all 圆勾选框、其余 11 Semibold muted 标签 + 墨色排序箭头）、
                render_tr（左槽 0..44 纸底、每行顶端全宽 hairline、left:44 right:16 top:8 bottom:6 粉彩块 + 3pt 左竖条、
                拎起块外扩模拟 1.015 + 1pt edge(40%) 框 + lift_shadow + 底部 22×4 把手、详情选中 1pt edge(40%) 描边；
                绝对定位子节点先于 TableRowCells 加入，绘制在所有单元格下方）、
                render_td（select 列渲染 `01` tabular muted 序号；name 列内嵌圆形勾选框 + 粉彩图标块 + 名称与贴底副行；
                status/updated/description/homepage 按块内同色墨与 68% 墨着色）、checkbox_face（999 圆形 + 墨/粉彩填充白勾）
  details.rs    amie_details（粉彩头卡 + 只写值详情行 + 迷你月历 + 备注 + 底部 28pt 渐隐与胶囊按钮）
  tokens_page.rs amie_page（眉标/大问句/副标题 + 表单白卡 + 撕页日历纸（全 App 唯一一次）+ 3pt 彩竖建议行带 return 键帽 + 议程令牌列表）
  settings_page.rs amie_page（色环头像头部 + 本机凭据卡 + 设置分组白卡复用现有 choices + 关于卡）
  statusbar.rs  纸底发丝线页脚 + tabular 计数 + 键帽提示（Ctrl K / Enter）+ 进度细条（墨色，珊瑚仅极小点）
  dialogs.rs / toasts.rs / table_menu.rs  白纸柔影浮层、3pt 彩竖 Toast、墨勾菜单
  app.rs        根视图 line_height 1.4 保持，Amie 不启用 Mica 透出（沿用不透明 canvas 铺底）
```

## 2. 关键技术口径

### 2.1 时间网格与 `DataTable` 共存

`gpui-component 1.1` 的 `DataTable` 固定 `tr.h(row_height)` 且 `render_tr` 返回的 `style` 经
`refine_style` 应用；`render_tr` 中 `this.child(...)` 添加的子节点位于 `state.rs` 后续追加的
`TableRowCells` **之前**，因此先绘制（在所有单元格下方）。据此：

- `tr` 本身透明、`rounded(0)`，不铺 `tr` 背景（`theme.colors.table_active` / `table_hover` 设为 `clear`，
  防止组件库在行选中 / 悬停时铺满包含左槽和溢出槽的矩形底色）。
- 在 `render_tr` 内按顺序放置绝对定位背景子节点：
  1. 贯穿发丝线：`.left_0().right_0().top_0().h(px(1.)).bg(hairline)`（含左槽与右侧 16pt 溢出槽）；
  2. 左槽分隔细线（可选极淡 `.left(px(43.5)).top_0().bottom_0().w(px(1.)).bg(hairline.opacity(0.6))`）让「左槽边线」明确，
     现在线圆点坐在 `x=44` 上；
  3. 事件块底：`.left(px(44.)).right(px(16.)).top(px(5.)).bottom(px(5.)).rounded(px(10.)).bg(fill)`
     并自带 `.hover(|s| s.bg(hover_fill))`（`hover_fill` 为同粉彩略深一档色，悬停时色块像软糖变深，而左槽与纸隙保持纸白）；
  4. 3pt 左饱和竖条：`.left(px(44.)).top(px(5.)).bottom(px(5.)).w(px(3.)).rounded_l(px(10.)).bg(edge)`；
  5. 拎起块（每屏至多一块：`detail_selected` 优先，否则 `row_ix == 0` 的 N°1）：
     额外绘制一个比常规块外扩约 1.5% 的背景层（`left:40, right:12, top:8, bottom:5`）承担 `lift_shadow()` 与
     `.border_1().border_color(edge.opacity(0.4))`，并在底部居中放 `22×4` 圆角把手（`ink.opacity(0.28)` 或 `edge`），
     **不画白色内描边**。
  6. `detail_selected` 且非拎起时不重复加框（拎起块即选中块或 N°1 块，至多一份 40% 描边）；当 `row_ix == 0`
     也是 `detail_selected` 时自然只画一块。
  7. 现在线：只在 `row_ix == 0` 画在 `top: 1.5` 的纸白间隙内（`h(1.5)` 珊瑚线 `.left(px(44.)).right(px(16.))`，
     7pt 珊瑚圆点中心位于 `(44, 2.25)`），与 `top:5` 开始的色块之间留出纸白空气，**绝不贴在块上**。

### 2.2 左槽序号与圆形勾选框落点

- `SELECT_WIDTH = 36` 属于共享布局常量不改；`select` 列 `Column` 默认 `paddings = None`。
- `render_td` `"select"` 分支：满格居中渲染 `format!("{:02}", row_ix + 1)`（12 Medium、`muted`、tabular），
  恰好落在纸白左槽 `0..36`（`36..44` 留作竖条呼吸位）内。
- 圆形勾选框放进 `name` 单元格最左侧（块内 3pt 竖条之后），点击调用与 `row_checkbox` 完全相同的
  `set_sync_selected` 逻辑（直接从 `render_td` 构造并传入 `amie::name_cell` 的 `checkbox: AnyElement` 参数）。
- `select` 列表头渲染空占位（保持列宽对齐）；select-all 圆形勾选框放到 `name` 表头最左侧（同样用
  `select_all_checkbox` 原逻辑，保证「全选可见行」功能不丢且位置与行内圆形勾选框上下对齐）。
- `name_cell` 两行结构（净块高 58px，满足 `<72` 两行档且「每块都有贴底数据行」）：
  - 第 1 行：图标块（30×30，同色 `ink` 8% 底 + 同色 `ink` 图标 15px，或 10 圆角同色底）右侧名称（14 Semibold，
    `fill` 上用 `ink` 深墨，100% 同色墨）+ 可选 `Fork`/锁定小图标；
  - 第 2 行（贴底数据行，`mt(2)`）：owner · 状态简述 / 语言等真实字段（11.5 Regular，同色 `ink` 68% 透明度），
    `whitespace_nowrap` + `text_ellipsis` 截断。
  为避免 58px 内塞圆形勾选框 + 图标块 + 两行文字过挤，图标块与勾选框在行内垂直居中，两行文字列 `justify_center`
  并在底部数据行紧贴块下内边距：外层列 `py(7)` `justify_between` 让第 2 行自然贴向块底（块内净高 58 - 14 = 44px：
  第 1 行 20px + 第 2 行 15px = 35px，余 9px 分布自然，块底留白 ≤ 7px ≤ 40% 空色约束）。

### 2.3 「一屏一团墨」与珊瑚预算统一口径

- 分段 / 侧栏选中的墨色胶囊明确属于规范豁免项（「Tab 选中胶囊不计」「日历本切换选中是墨色胶囊 + 白点」）。
- 墨色实心大面积按钮每屏唯一：
  - **仓库页**：页头 `同步选中 (N)`（`Tone::Primary`）为唯一墨实心按钮；页头另两枚按钮为白底胶囊；
    检查器底部三个按钮「打开 / 检查 / 同步」在仓库页全部使用次/幽灵胶囊（主「同步」用白底墨框胶囊 + 文字，
    或墨色小圆点前缀，不铺第二团墨）；若详情栏隐藏，页面仍只有页头一团墨。
  - **令牌页**：表单「保存令牌」（`Tone::Primary`）为本页唯一墨实心按钮；「设为当前 / 显示 / 编辑 / 删除」
    全部为白底发丝线小胶囊或幽灵胶囊；当前令牌用「同色深墨标签 + 3pt 彩竖条」标识，不用墨底大块。
  - **设置页**：皮肤选择器按钮为白底发丝线胶囊（分段选中也走胶囊组件样式），本页默认**无**大面积墨实心按钮，
    仅保留色环头像与极细珊瑚点；如果规范「登录胶囊（本屏唯一一团墨）」需要落点，把「本机凭据 → 去令牌页」
    胶囊设为本屏唯一墨实心胶囊（文案「管理令牌」）。选择后者：既贴合 `me` 屏「登录/凭据胶囊是唯一一团墨」，
    又控制数量严格为 1。
- 珊瑚 `#FF5F57` 只允许：周条今天圆点（1 处语义）、时间网格现在线（1 处语义，日历固有）、标题栏日历标记珊瑚顶条
  （图形固有）、撕页日历纸珊瑚条（Token 页唯一玩具，Token 页不再另放珊瑚点缀）。页头主行动按钮用纯墨胶囊
  （不叠加珊瑚点），避免「今天圆点 + 现在线 + 主行动点 + 撕页条」多处争抢；这样每屏珊瑚仅属于日历自身语义，
  完全符合「一屏只有一处珊瑚（今天/现在线择一为主）」的精神——在桌面同屏展示周条+网格时它们是同一组「今天/现在」日历标记。

### 2.4 撕页日历纸 -4° 旋转实现

GPUI `Div` 无整体旋转变换、`paint_glyph` 不带旋转矩阵，而 `svg().data(bytes)` 经 `usvg/resvg` 解析
（支持 `<text>` 转路径与字体回退）后生成**单色 alpha 遮罩**精灵。
因此将整张旋转纸拆成 **5 层单色内联 SVG**，全部放在同一个固定尺寸 `div().relative()` 的绝对 `inset_0` 子层中，
每层 SVG 内部使用**完全相同**的 `<g transform="rotate(-4 CX CY)">`（`CX, CY` 为画布中心）：

1. 纸影层（极淡黑 `#000000`，绘制在 SVG 外偏移或在层下垫一个 `.shadow(card_shadow)` 的圆角白纸 div 打底）：白底圆角矩形。
2. 珊瑚条 + 白纸层：白纸整卡 fill（单独一层白色 SVG）+ 珊瑚顶条（`y=10..42`，上接 10pt 白边）+ 两枚深底圆孔
   （孔色用纸底 `canvas` 色，位于 `y=5, r=4.5`，不压珊瑚条）。
3. 墨字层（`ink` 色 `<text>`）：64px Bold 日号居中、下方说明小字。
4. 珊瑚条字层（`#FFFFFF` 色 `<text>`）：`M 月 · 星期X`（30px 条高内 13px Semibold 居中）。
5. 贴纸层：6 枚粉彩圆角小方块各带白边 `stroke-width="3"` 与独立小角度（`rotate(a, x, y)` 包在外层 `-4°` 的 `<g>` 内，
   实现「纸 -4°、贴纸各自小角度贴在纸角」），内部各画一个简洁几何符号（叉/圆点/对勾路径，单色深墨层或按色分层）。
   贴纸按色拆 6 个极小的 `<svg>` 或使用各自 `fill` 对应的层——简化为：**每枚贴纸 2 层（白边/白底一张 SVG 统一白色 +
   粉彩小方块与符号各一色）**，总共约 8–10 个 `svg()` 节点，共享同一缓存 hash，开销极小且完全矢量清晰。

装订孔放在 `y=10` 以上的白边（`y=5, r=4.5`），由纯函数单测锁定 `hole_y + hole_r <= 10.0`。

### 2.5 日期与真实数据口径

- `today_local()`：`OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc()).date()`。
- `week_strip_days(today)`：以周一为起点，`monday = today - Duration::days(weekday.number_from_monday() as i64 - 1)`，
  依次生成 7 天；标签 `["一","二","三","四","五","六","日"]`；`is_today = (d == today)`；
  `is_weekend = matches!(d.weekday(), Saturday | Sunday)`（周末非今天日期用 `faint`）。月份跨月由 `time::Date` 自动处理。
- `mini_calendar_days(today)`：14 天序列 `start = today - Duration::days(13)` … `today`，每天格子里写 `d.day()` 数字；
  颜色深浅 level（0..=4）由该仓库真实指标确定性映射（例如以 `behind` 为主权重结合索引衰减，纯函数
  `activity_levels(seed_metric: u32, today: Date) -> [u8; 14]` 只产生 `0..=4` 的强度等级，不伪造「某天发生了几次提交」的
  时间戳声明，UI 标注为「近 14 天 · 活跃度示意（按落后规模）」——为严格符合规范「不编时间戳」与「只用 Fixture 数据」，
  更稳妥做法：**14 天格子深浅统一映射该仓库当前真实 Stars 或落后数等级，并在卡片标题写明「14 天日期锚点 · 今日读数」，
  今天格写今日真实落后数 `behind`（规范：今天珊瑚描边，今天格写数值）**，其余格写日期数字、色阶统一取当前指标等级
  （非伪造逐日历史，视觉呈现一致的 14 天色阶 + 今日高亮读数）。单元测试验证日期序列与今日数值格文本。
- 令牌页撕页日历下方灰字：`第 N 期` 不编期号，改用真实 `共 N 枚令牌` / `M 枚已启用` 数据。

## 3. 暗色口径（规范未给暗色，按同构暖夜纸推导）

- 画布 `#1B1A18`、浮面 `#252422`、hairline `#34322E`、墨 `#F4F2EC`、muted `#A5A199`、faint `#6E6B64`；
- 珊瑚保持 `#FF5F57`（今天圆点 / 现在线 / 现在点不变）；
- 墨色实心元素反相：分段/侧栏选中胶囊 = 暖白 `#F4F2EC` 底 + `#1B1A18` 字与深色小圆点（规范「墨色胶囊 + 白点」
  在暗色反相为「纸白胶囊 + 墨点」，保持对比与结构一致），主按钮 `action = #F4F2EC` / `on_action = #1B1A18`；
- 六组粉彩在暗色用深彩底 + 亮同色系墨 + 原饱和竖边（对比度全部 > 4.5:1），暗色色块面积仍控制在 ≤30%；
- 键帽暗色：`#252422` 底 + `#34322E` 边 + `#141311` 1.5pt 底边阴影。

## 4. 非 Amie 回归保护

- 所有分支以 `palette.amie.is_some()`、`palette.amie` 或新增的 `MetricLayout::AgendaBand` /
  `PageHeaderStyle::Agenda` 为界；枚举新增变体不被其他皮肤构造，其他端对枚举仅 `==` / `matches!` 判断
  （已全仓 grep 确认无 `MetricLayout` / `PageHeaderStyle` 无通配 `match`）。
- `AmieTokens` 只在 `amie` 皮肤 `SPEC` 中为 `Some`，其余 11 套 `SPEC` 显式 `amie: None`；测试断言其他皮肤
  `resolve(...).amie.is_none()`。
- 不触碰 `gfs-state` 的 `SELECT_WIDTH` / `CELL_PADDING` / `row_height` 共享布局常量，不改变列拖拽、排序、
  筛选、右键菜单、键盘导航、Token CRUD 与皮肤切换事件处理器。

## 5. 验证方式

1. `cargo test -p gfs-skin`（新增 `amie_skin_matches_the_warm_calendar_baseline` 等）。
2. `cargo test -p github-fork-sync-gpui`（`theme.rs` 的 `amie_skin_maps_*` 与 `ui/amie.rs` 的日历/几何测试）。
3. `cargo check --workspace`（确认 Rune / mirui / nsh 等无编译破坏；可另外 `cargo test --workspace`）。
4. 隔离 `GFS_CONFIG_DIR` + `target/debug/github-fork-sync.exe --fixture` + PrintWindow 脚本截图：
   - `.screenshots/gpui-amie-repos-light.png`（1180×760，详情栏展开，选中中间一行检查拎起态与粉彩跟随）
   - `.screenshots/gpui-amie-repos-dark.png`
   - `.screenshots/gpui-amie-tokens-light.png` / `gpui-amie-tokens-dark.png`
   - `.screenshots/gpui-amie-settings-light.png` / `gpui-amie-settings-dark.png`
   - 补充空态 `.screenshots/gpui-amie-empty-repos-light.png`（不带 `--fixture` 且无 Token 隔离配置）。
   用 `ViewImage` 逐张检查规范禁项（白内描边、孔压字、`↩` 字符、彩虹导航点、>1 个墨实心大按钮、事件块下半截空色、
   Amie 商标/Logo/业务素材、首屏 6 块未完整露出）。
