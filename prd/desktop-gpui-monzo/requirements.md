# 需求：GPUI Monzo 皮肤（热珊瑚实物卡与圆角账本）

受 [Monzo 设计语言](https://stringers.io/brands/md/monzo.md)（DESIGN.md v3 定稿）启发的设计规范落地，只借鉴色彩、字体、圆角与排版语言，
不使用 Monzo 的商标、Logo、插画角色、官方摄影或任何业务素材；界面文案、图标（GPUI 内置 Lucide 通用图标）与数据均来自本应用自身。

参考校准：`https://stringers.io/brands/refs-zh/monzo.jpg` 四屏参考图实际为烘焙主题稿，其珊瑚主卡比例、超大 Heavy 数字、白色圆角卡、
淡彩三格罐卡、深海军蓝次级屏与宽松留白用于校准比例与视觉密度；组件结构与文案口径以 DESIGN.md §0–§6 及编号更大的 §7–§9 修订为准。

## 目标

- 在 `gfs-skin` 新增 `monzo` 皮肤包（显示名 `Monzo`，`order: 100`，追加在 `SKINS` 末尾不改变既有皮肤下标），提供亮 / 暗色板、
  `ShapeTokens` / `MotifTokens`（新增 `MetricLayout::CoralLedger`、`PageHeaderStyle::Ledger`）/ `TypographyTokens` 与 `MonzoTokens`；
  `SkinPref::new` 对 `"Monzo"` 等大小写与空白变体归一化为 `"monzo"`。
- 色彩与灵魂：
  - 亮底 `#EEF1F5`（带蓝调米白）、白卡 `#FFFFFF`、深海军蓝 `#091723` 代替纯黑、次级石板灰 `#6B7585`、发丝线 `#E3E7EE`、热珊瑚 `#FF4F40`。
  - 白卡 22pt 圆角、无硬描边、无阴影，靠底色差分层；按钮与输入框胶囊；圆头像带 1pt `#E3E7EE` 发丝圈。
  - **整块珊瑚每屏最多一块**（珊瑚实物卡）；其余位置珊瑚只做「点 / 细柱 / 主行动胶囊 / 发送圆键 / 标题计数」等小面积强调；珊瑚上只放白字。
  - 暗色按参考图第 2 屏「深海军蓝夜航」适配：底 `#0B1823`、卡 `#132433`、文字 `#F3F6FA`；珊瑚卡与珊瑚强调色保持 `#FF4F40` 不变，淡彩罐与点阵换成暗底可读同系色。
- 字体与数字：
  - 展示数字与标题用 `Segoe UI Variable Display`（中文回退微软雅黑），Bold/Heavy 观感；正文与功能文字用 `Segoe UI Variable Text`。
  - `MoneyText`：整数大号 Bold，单位 / 符号为 0.5 倍字号且顶部对齐（不用 baselineOffset）；数字开启 tabular（沿用根 `tnum` 并显式声明），`→` 两侧留空。
  - **Monzo 分支不使用等宽字体**（含 Token 值、编号、卡号式数据行）。
- 标志性组件（`ui/monzo.rs`）：
  - `CoralCard`：严格信用卡比例 `1.586:1`、20pt 圆角、平涂珊瑚 + 白 18% 内描边 + 左上白 10%→0 哑光斜向高光 + 唯一柔影（coral 25%、blur 24、y 12）。
    左上白 75% eyebrow，右上 5 格芯片（白 22% 底 + 0.75pt 细线分格），左中大号白色 `MoneyText` 与仓库名，左下卡号式 tabular 数据（如 `{forks} → {repos}`），
    右下 `CardBars`（白 30% 地平线 + 过去日 3pt 小刻度 + 今天 10pt 白圆头柱 + 柱顶白色 tabular 数值），装饰与文字分区不叠压。点击选中该仓库并打开详情。
  - `TrendBars`：14 根圆头柱，非高亮柱海军蓝 16%（暗色为浅蓝白 15%），当前柱珊瑚色并在柱顶标数值（用于详情趋势卡，真实数据驱动，不伪造历史）。
  - `LedgerGroup` / `LedgerRow`：组头左「今天 · 事实摘要」右「合计」，13 Semibold slate、不加感叹号 / emoji；白 22 圆角卡内行高 ≥64（取 64），
    44 正圆图标头像 + Semibold 16 名称 + 13 slate 说明 + 右侧 `MoneyText` 与小字 `{ahead} → {behind}`；行分隔线从文字处开始，不贯穿头像与勾选圈。
  - `Pots`：桃 `#FFD9C7` / 薄荷 `#CDEEE9` / 淡紫 `#E4DDFB` 实色淡彩罐；左上 36pt 白圆图标，文字在下方海军蓝，右上角 52pt 同色大图标（海军蓝 6%，与文字象限错开）；
    上方两块固定高 136，下方通栏固定高 96（绝不使用 Spacer 拉高）。
  - `StreakCard`：白卡左宽体大号连续天数 `N` + 小半号「天」，右 7×4 点阵（连续已过的日子 `dot_done`、今天一颗珊瑚点、其余 hair 色）；N 来自已加载仓库真实最近提交日期的连续活跃天数。
  - 底部主按钮托底：详情珊瑚胶囊主按钮与令牌页输入胶囊 + 珊瑚圆形发送键下方 / 背后垫 canvas 0%→100% 渐隐托底（规范允许的唯一界面层渐变之二）。
  - 分段胶囊：内层选项 32 高、14 Medium、完整胶囊；选中项深海军蓝实心白字（暗色为浅底深字胶囊），未选中白底 slate 字，轨道淡蓝灰 `#E7ECF3`。
  - 按钮：完整胶囊、禁用态 40% 不透明度；`widgets::button` 主按钮默认深海军蓝底白字（避免与仓库页珊瑚卡抢唯一珊瑚面），详情页同步主按钮与发送键显式用珊瑚。
  - 导航（桌面侧栏对 Liquid Glass 底栏的适配）：画布色无硬框侧栏，40–44px 圆角条目，选中项垫海军蓝 8% 淡胶囊、图标文字转海军蓝，未选中 slate；
    底部 Token 入口为浮起白胶囊（柔影），下拉菜单当前项同样用海军蓝 8% 淡胶囊而非实心重块。
- 四页映射（桌面习惯，信息架构与功能不减少）：
  - **仓库页（boards）**：日期眉题 + 粗体大标题 + 右侧动作；指标带 = 左侧 `1.586:1` CoralCard（最大落后仓库，点击选中）+ 右侧上方 3 个定高 Pots 概览（选中同步 / Fork 数 / 仓库总数）+ 下方白底汇总条（不拉成横幅）；分段胶囊筛选；LedgerGroup 组头（左「今天 · N 个仓库 / M 个在落后」，右「合计落后 X 次」）+ 白色账本仓库表（保留排序、列宽、复选、右键菜单、详情栏等全部能力）。
  - **详情栏（detail）**：合并为「①身份区（画布上直接排：72 圆头像、名称、居中超大 MoneyText、海军蓝 8% 状态胶囊，不另套白卡，避免卡片汤）→ ②趋势白卡（14 根圆头柱，当前选中仓库为珊瑚柱并标数值，数据取自当前列表真实落后数）→ ③一张合并账本白卡（为什么落后 / 这是什么 / 来源 / 更新与属性四段，发丝线分隔，slate 13 组标题）」；底部 canvas 渐隐托底上的珊瑚胶囊「同步此仓库」+ 次胶囊「检查」「打开」（保留 `sync_single` / `check_single` / `open_url` 与详情拖拽把手）。
  - **令牌页（ask）**：大标题第二行 / 计数用珊瑚色 + slate 副标；上方两块定高 136 淡彩罐 + 下方通栏定高 96 淡彩罐（当前凭据 / 已保存数量 / 新增引导，点击可聚焦对应输入框）；中段白色 LedgerGroup 令牌列表（保留设为当前、显示/掩码、编辑、删除及既有控件 ID）；底部钉在状态栏上方的输入胶囊组（名称胶囊 + Token 值胶囊 + 珊瑚圆形发送键，带 canvas 渐隐托底，编辑态提供取消胶囊）。
  - **设置页（me）**：顶部一张珊瑚会员卡（`CoralCard` 会员卡变体，展示当前凭据 / 仓库账本规模）；下方一排 3 个 56pt 白色圆键 RoundActions（图标海军蓝、下方标签，分别跳仓库页、令牌页、切换明暗主题——全部真实可点）；中段 `StreakCard` 连续活跃天数卡填补留白；下方设置账本组（复用 `skin_choices` / `theme_choices` / `scale_choices` / `concurrency_choices` / `browser_choice` 全部真实业务控件，皮肤选择器与浏览器选择器改为白底胶囊无硬框）+ 薄白卡关于区与页脚。
- 标题栏 / 状态栏 / 浮层：标题栏透明画布底无硬下边线，通用 `GitFork` 圆标 + 名称、白胶囊搜索框、白胶囊 Token 状态、复用 `caption_cluster`（保留 Snap Layouts 与窗口控制）；状态栏为画布色安静账本摘要 + 珊瑚细进度线；对话框 / 菜单 / Toast 无硬框、圆角柔和、白底（Toast 为深海军蓝反白胶囊）+ 柔影；保留全部元素 ID 与回调。
- 保留其他皮肤（Default / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / reMarkable / Playdate / IKEA）原分支不回归；
  不改动工作区已有的未提交 `remarkable.rs` / `repo_table.rs` / `tokens_page.rs` 用户改动逻辑；Rune / mirui / nsh 通过注册表自动出现 Monzo 选项并按共享色板/圆角/排版通用渲染。

## 验收标准

- TDD：先写 `gfs-skin` 与 GPUI `theme` 失败测试并确认按预期失败（RED），实现后全部转绿。
- `cargo test -p gfs-skin` 通过：注册表顺序与唯一性、`SkinPref` 归一化、亮暗色板、`MonzoTokens` 关键值、`MetricLayout::CoralLedger`、`PageHeaderStyle::Ledger`、其他皮肤 `monzo` 字段为 `None`。
- `cargo test -p github-fork-sync-gpui` 通过：Monzo 主题映射测试、连续天数与 7×4 点阵纯函数测试，以及既有全部回归。
- `cargo check --workspace`（复用本地 `target/`，`-j 2`）通过：其他端无穷尽匹配破坏。
- `cargo fmt --check`、`cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过，`cargo build`（或 `--profile quick` / `--release`）产出 `github-fork-sync.exe`。
- fixture 截图核对（只写 `/.screenshots/`，隔离配置 `GFS_CONFIG_DIR` 指向 `.tmp/` 子目录）：仓库（含选中详情）/ 令牌 / 设置 × 亮 / 暗色，人工看图迭代比例、对比度与唯一珊瑚面规则。
- `README.md` 与 `AGENTS.md` 同步 Monzo 皮肤说明与「只借鉴设计语言、不使用商标 Logo 素材」声明；截图与临时配置不被 git 跟踪。
