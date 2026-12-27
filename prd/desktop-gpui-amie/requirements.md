# 需求：GPUI 新增 Amie 皮肤（暖白日历纸上的粉彩时间块）

> 设计规范来源：受 Amie 设计语言启发（inspired by Amie）的 DESIGN.md
> （`https://stringers.io/brands/md/amie.md`，Amie v2 / v4 iter3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/amie.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Amie 的商标、Logo、吉祥物或原业务素材**；
> 界面内不出现 Amie 品牌字样、狗狗/训练业务文案或排行榜人物素材（「Amie」仅作为设置页皮肤选择器中的皮肤名称出现，与 Nomos / Figma / IKEA 一致）。

## 1. 背景与参考校准

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` / `framework` / `feishu` /
`teenage` / `nomos` / `remarkable` / `playdate` / `ikea` 皮肤；本轮新增第 12 套共享皮肤 `amie`
（存储 ID `amie`，显示名 `Amie`，排序 `order: 100`），并在 GPUI 基准端完整落地。

从规范与 `amie.jpg` 提炼的视觉灵魂与比例口径：

- **灵魂**：一张被晨光照着的暖白日历纸。99% 是纸白 `#FBFAF7`、纯白浮面 `#FFFFFF`、墨 `#1E1D1B`
  与灰 `#8F8C86`，少量粉彩只长在「事件块」上；色块面积 ≤ 30%。
- **不是卡片列表，是时间网格**：每行顶端 `#EDEBE6` 发丝线贯穿全宽；左槽 44pt 写序号 `01`…
  （像时刻标签，坐在纸白上）；粉彩事件块缩进在网格里（圆角 10、左 3pt 饱和竖边），块与块之间
  露出纸白；右侧留 16pt 纸白「溢出槽」让发丝线露出来，块右缘不进溢出槽。
- **参考图校准的密度与层级**（对照 `amie.jpg` 第 1、3 屏）：
  - 顶部一张白色圆角 16 浮起卡承载「周条」（一…日 + 日期，今天珊瑚 `#FF5F57` 实心圆白字，周末日期
    用 `faint` `#C4C1BA`）与右侧安静的全天摘要（真实仓库/Fork/落后计数，墨色 tabular 数字）。
  - 日历本切换（分段）未选**不带彩点**、无粉彩底；选中项为**墨色胶囊 + 白字 + 白色小圆点**。
  - 一屏完整看到 6 个事件块：默认窗口（1180×760）下首屏完整露出至少 6 行事件块。
  - 「拎起的块」每屏最多一个：默认给当前视图 N°1（若用户点击选中其他行，则拎起态跟随当前详情选中行，
    保证同一时刻至多一块处于拎起态）：`scale 1.015` 等效外扩、同色饱和边 1pt 40% 描边（**不用白色内描边**）、
    `black 12% y12 r22` 阴影、底部 22×4 拖拽把手。
  - 珊瑚只出现在：今天圆点、「现在」线（珊瑚 1.5pt + 7pt 圆点，圆点坐在左槽边线 `x=44` 上，线止于块右缘、
    不贴块）、主行动的一枚小圆点缀。一屏只有一处「主行动点缀」。
  - **一屏一团墨**：墨色实心大面积元素（主按钮）每屏最多一个；分段 / Tab 选中墨胶囊不计。

## 2. 功能与目标

### 2.1 `crates/gfs-skin` 共享令牌

1. 新增 `skins/amie/{mod.rs, palette.rs, tokens.rs}`，`SPEC.id = "amie"`、`SPEC.name = "Amie"`、`order = 100`。
2. 色板：
   - 亮色严格对齐规范：canvas `#FBFAF7`、surface1 `#FFFFFF`、surface2 `#F2F0EB`、hairline `#EDEBE6`、
     ink `#1E1D1B`、ink2 `#8F8C86`（muted）、ink3 `#C4C1BA`（faint）、accent/red `#FF5F57`、
     action `#1E1D1B` / on_action `#FFFFFF`；ok `#1D7A47`、warn `#B85B12`、urgent `#C7354B`（粉彩深墨语义色，
     不做大面积红底）；`components.shadow = true`。
   - 暗色规范未定义，按「暖夜书桌纸」同结构映射：canvas `#1B1A18`、surface1 `#252422`、surface2 `#302E2B`、
     hairline `#34322E`、ink `#F4F2EC`、ink2 `#A5A199`、ink3 `#6E6B64`、珊瑚保持 `#FF5F57`、action 反相暖白
     `#F4F2EC` / on_action `#1B1A18`。六组粉彩在暗色映射为「深彩底 + 同色系高对比亮墨 + 原饱和竖边」，
     块内文字与底色同色相且对比度 ≥ 4.5:1。
3. 形状：事件块圆角 10（通过 `AmieTokens` / `row_icon_radius` 与表格自绘落实）、卡片 `panel_radius = 16`、
   按钮/分段/标签 `control_radius = segment_pill_radius = chip_radius = 999`、菜单 16 / 菜单项 10 /
   Toast 16 / 复选框 999（**圆形勾选框**）、`metrics_height = 68`、`flat = false`（允许浮起柔影）。
4. 图形与排版：
   - 新增 `MetricLayout::AgendaBand`（周条 + 全天摘要横带）、`PageHeaderStyle::Agenda`
     （11 semibold 眉标 + 30 bold 负字距页名 + 15 regular 副标题）；`NumberStyle::Text`（数字配 `tnum`）。
   - 字重层级扁平：页名 30 Bold、详情主标 22 Semibold、块标题 17 Semibold、正文 Regular、次级 Medium、眉标 11 Semibold。
5. 新增 `AmieTokens`：
   - 纸墨灰珊瑚：`paper`、`card`、`ink`、`muted`、`faint`、`hairline`、`edge_line`（键帽 1.5pt 深一档下沿）、
     `coral`、`coral_ink`、`icon_bg`、`card_shadow`、`card_shadow_soft`、`lift_shadow`；
   - 六组事件粉彩三件套（顺序严格为 **樱、橘、柠、薄荷、天、丁香**，第 5 项 index 4 为天蓝）：
     `fill: [Rgba; 6]`、`ink_on_fill: [Rgba; 6]`、`edge: [Rgba; 6]`，亮色精确等于规范 hex。
6. `SkinPref` 支持 `"amie"` 大小写与首尾空白归一；`SkinSpec` / `ResolvedSkin` 增加 `amie` 字段并接入
   `SKINS` 注册表与 `resolve`；其余 11 个 `SkinSpec` 构造补 `amie: None`。

### 2.2 GPUI 界面落地（全部功能与交互保持 GPUI 基准不变）

1. `theme.rs`：新增 `AmieSkin`（Hsla 化）与 `pastel(index)`、`card_shadow()`（`black 6% y4 r16` +
   `black 4% y1 r2`）、`lift_shadow()`（`black 12% y12 r22`）；`row_height = 72`（事件块净高 58px、纸白间隙 top:8/bottom:6 共 14px，保证首屏 6 块全部完整露出）、`header_height = 36`、`toolbar_height = 44`；
   `Palette::card()` 对 Amie 原样返回（时间网格直接坐在暖白纸底上，参考 `amie.jpg` 不套外框白卡）；
   `Palette.surface` 对 Amie 取 `canvas`（表头等固定覆盖层用纸色遮住滚过的事件块）；表格自带
   hover / selected / row_border / ring 全部设为 `clear`，由 Amie 自绘圆角色块。
2. 纯几何 / 日历事实（`ui/amie.rs` 纯函数 + 单元测试）：
   - 日期一律取本机真实日期（`OffsetDateTime::now_local()` 回退 UTC），不编时间戳与假数据；
     周条固定周一…周日，迷你月历为以今天结尾的 14 天真实连续日期（如 11-25 周三结尾 → 11-12 周四起）。
   - 时间块时长公式 `44 + 18·log10(m)`（`m = max(behind, 1)`）提供纯函数 `event_height_log` 与分档函数
     `block_tier(h)`（`<72` 两行、`>=72` 三行）；由于 `DataTable` 行高统一，行槽固定 72px（净块高 58 < 72），
     内容统一按 `<72` 两行档排布且**每块都有贴底的数据行**（第二行紧贴块下部，不留半截空色）。
   - 撕页日历纸几何纯函数保证装订孔圆心 `y` 与半径满足 `y + r ≤ 10`，落在珊瑚条上方白边内、绝不压字。
3. 标题栏（`titlebar.rs`）：暖白纸底无下框线；左侧自绘「日历纸」小标记（白纸 + 珊瑚顶条 + 两颗孔，通用图形非 Logo）
   + Semibold 应用名；中间白底 999 胶囊搜索框（1px `#EDEBE6` 发丝线，聚焦墨色描边，右侧 `Ctrl K` 键帽）；
   右侧主题切换与系统 caption 按钮（圆角 8/圆形，关闭悬停珊瑚 `#FF5F57`）。
4. 侧栏（`nav.rs`）：日历本列表语义——纸白底；展开时眉标 `日历本 · CALENDARS`（字距 +0.6）与折叠圆钮；
   40px 高条目，未选透明底墨灰字、**无彩点**，选中为墨色实心胶囊（圆角 999、白字、右侧白色 5px 小圆点）；
   底部 Token 卡为白底 16 圆角卡片 + 3pt 粉彩竖边 + Token 名 + 键帽提示；收起态仅图标与白色圆点指示选中。
5. 仓库页（`repo_page.rs` / `metrics.rs` / `repo_table.rs`）：
   - 页头：眉标（今日真实日期 `M月D日 · 星期X`）+ 30 Bold 负字距「仓库」+ 15 Regular 灰副标题；右侧动作组
     「重新加载」「检查状态」为白底发丝线胶囊，「同步选中 (N)」为全页唯一墨色实心大胶囊（禁用态 40%）。
   - 周条 + 全天摘要横带（`MetricLayout::AgendaBand`）：白纸圆角 16 + 发丝线 + 双层柔影卡，左侧 7 列周条
     （今天珊瑚圆白字、周末 faint），右侧真实统计 `全天 · 共 N 个仓库 / M 个落后 / 已选 K 个` 与 select-all
     圆形勾选框（或表格 `name` 表头放 select-all，见 design.md 唯一落点）。
   - 工具栏直接印在纸底上：`Fork / 全部` 与状态筛选两组 Amie 分段（选中墨胶囊 + 白点、无彩点无粉彩）+ 详情开关。
   - 时间网格表格：`select` 列（36px，位于 0..44 左槽内）渲染 muted tabular `01`… 序号，表头留空；
     `name` 表头左侧放 select-all 圆形勾选框；`name` 单元格内为「圆形勾选框 + 同色粉彩图标块 + 名称（17/14 Semibold
     同色深墨）/ 贴底 owner·数据行（同色 68% 墨）」；其余列文字用块内同色深墨或同色 68% 墨；状态列用同色深墨小字 +
     浅底深字小胶囊（不引入第六种色相之外的杂色）；每行顶端全宽 `#EDEBE6` 发丝线；右侧 16pt 溢出槽露出网格线；
     拎起块带 22×4 把手与 12% y12 r22 投影；选中详情行加 1pt 同色饱和边 40% 描边。
6. 检查器（`details.rs`）：对应 `detail` 屏——顶栏眉标 `榜单 · 第 N 位`（按当前可见列表真实名次）→
   **粉彩头卡**（颜色 = 该行在列表中的粉彩三件套，3pt 左竖边、圆角 16；48px 图标块与名称横排、tagline 在下、
   右下大号落后数 `×N`）→ **事件详情行 ×4**（44pt 槽放 15pt 灰色线性图标，**只写值不写重复字段名**，值后灰色小注释）
   → **迷你月历卡**（14 格对齐真实日期，格高 30，数字用 tabular，深浅按真实 Stars/落后数据归一映射，
   今天珊瑚 1.5pt 描边圆角格并写数值/日期）→ **备注卡**（为什么涨/状态原因与仓库描述，首屏完整可读）→
   底部 28pt 纸白渐隐 + 胶囊按钮组（主「同步」墨胶囊为该栏唯一一团墨，若与页头主按钮同屏竞争则页头保留唯一墨团、
   检查器主按钮用墨字白底胶囊——见 design.md 统一口径）。
7. 令牌页（`tokens_page.rs`）：对应 `ask` 屏——眉标 → 30 Bold 大标题 → 副标题 → 左侧/上方令牌表单白卡
   （胶囊输入框、主保存按钮为墨胶囊、取消次胶囊）→ 右侧/下方放**全 App 唯一一次**的「撕页日历纸」
   （168×150 白纸、顶部 10pt 白边内两枚装订孔、32pt 珊瑚条写 `M 月 · 星期X`、64pt Bold 当日日号、下方灰字真实
   `共 N 枚令牌`，整体旋转 -4°，纸角贴 6 枚粉彩圆角小贴纸代表六色事件，白边 3pt、各自小角度、柔影，全部自绘 SVG
   图形不用 `↩` 等系统 emoji 字符）→ 已保存令牌「今日议程」卡：每行 48px、3pt 粉彩竖条 · 图标 · 名称 · 灰字掩码截断 ·
   同色/墨色状态与胶囊操作钮（设为当前 / 显示 / 编辑 / 删除）；底部三条建议行用 **3pt 彩竖条**（不用描边小方块），
   首条右侧带**自绘回车键帽**（白底、1px 发丝线、底部 1.5pt 深一档阴影边 + 自绘 return 箭头路径，严禁 `↩` 字符）。
8. 设置页（`settings_page.rs`）：对应 `me` 屏——顶部「色环头像」（纸白圆 + 墨色字「仓」+ 外圈 6 段粉彩色弧 SVG）
   + 标题与版本副标；「本机凭据」卡（白底圆角 16）+ 「偏好设置」分组卡（56px 行、28pt 灰底圆角图标块、复用
   `skin_choices` / `theme_choices` / `scale_choices` / `concurrency_choices` / `browser_choice`）+ 关于卡
   （GitHub API 文档胶囊按钮）；页脚附真实数据说明与刻度细线贴近底部，不留 1/3 空白纸。
9. 浮层：`dialogs.rs`（白纸 16 圆角 + `#EDEBE6` 发丝线 + 双层柔影，危险对话框眉标前一颗珊瑚小点、按钮全胶囊）、
   `toasts.rs`（白纸 16 圆角 + 3pt 粉彩竖边 + 柔影，无大面积色块）、`table_menu.rs`（白纸 16 圆角 + 发丝线 + 柔影、
   项圆角 10、hover 浅纸灰、当前项墨色勾选）。

## 3. 验收标准

1. 单元测试：`gfs-skin` 新增 Amie 色板/粉彩顺序/暗色/形状/SkinPref 断言；GPUI `theme.rs` 新增 `AmieSkin` 映射测试；
   `ui/amie.rs` 新增时长公式、`<72`/`≥72` 分档、周条周一…周日与周末标记、14 天序列 `2026-11-25 → 2026-11-12` 对齐、
   装订孔不压字几何断言。全部先失败后通过（TDD）。
2. 跨端：`cargo check --workspace` 通过（Rune / mirui / nsh 等经注册表自动出现 `Amie` 选项，按共享色板/圆角/排版通用渲染）。
3. 视觉核对：使用 `GFS_CONFIG_DIR` 隔离配置 + `--fixture` 在 1180×760（及 1440×900）下截取仓库 / 令牌 / 设置
   × 亮 / 暗共 6 张图（含选中行拎起态与无详情态抽查），存入已被忽略的 `/.screenshots/`，逐张看图核对：
   彩色面积 ≤30%、一屏一团墨、珊瑚预算克制、首屏 ≥6 个事件块、时间网格贯穿发丝线可见、无 Amie 商标/Logo/业务素材。
4. 仓库门禁：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、
   `cargo build --release`（或 `--profile quick`）通过；同步更新 `README.md` 与 `AGENTS.md`；
   不执行 `git commit` / `git push`，不改动或还原用户未提交的其他修改，不使用 `git add -f`。
