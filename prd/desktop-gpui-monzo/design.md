# 设计：GPUI Monzo 皮肤（热珊瑚实物卡与圆角账本）

只借鉴 Monzo 设计语言的色彩、字体、圆角与排版语言，不使用 Monzo 商标、Logo、卡面品牌字样或业务素材。
所有数值与文案来自本应用真实的 `Session` / `RepoRow` / `RepoStatus` / `Vault` / `Settings` 数据。

## 1. 分层与文件

```text
crates/gfs-skin/src/skins/monzo/
  mod.rs        SPEC：id "monzo"、name "Monzo"、order 100、monzo: Some([..])，其余扩展令牌 None
  tokens.rs     SHAPE（22 面板 / 999 胶囊 / 正圆 row_icon 与 checkbox / metrics 248 / flat）·
                MOTIF（CoralLedger · Ledger · Semantic · Text）· TYPOGRAPHY（32 Bold / 28 Bold）
  palette.rs    亮 / 暗 ResolvedPalette、ComponentColors、MonzoTokens

crates/gfs-skin/src/tokens.rs
  MONZO_SKIN_ID、SkinPref 归一化、MetricLayout::CoralLedger、PageHeaderStyle::Ledger、
  MonzoTokens、SkinSpec.monzo / ResolvedSkin.monzo（其余 skins/*/mod.rs 补 monzo: None）

apps/desktop-gpui/src/
  skin.rs        重导出 MonzoTokens
  theme.rs       MonzoSkin（Hsla 化，含 navy=#091723 常量与 card_shadow()/float_shadow()）、
                 row_height=64 / header_height=40 / toolbar_height=48（仅 Monzo，测试先行）、
                 Palette::card → 22 圆角白卡无描边无投影、table_row_border 置 clear、测试
  ui/monzo.rs    纯视觉原语与纯函数（CoralCard 固定 1.586:1 / 20 圆角 / 唯一柔影）：
                 CORAL_RATIO=1.586、CARD_RADIUS=20、CARD_HEIGHT=248、MARGIN=20、COLUMN=980、
                 display()/sans()（禁 mono）、today()、money()（0.5 倍顶部对齐单位）、
                 avatar_tint()/avatar()（稳定散列淡彩 + 正圆 + 1pt hair 圈）、chip()（5 格芯片 canvas 0.75pt 细线）、
                 card_bars()（地平线 + 3pt 刻度 + 10pt 今日白柱 + 数值）、
                 coral_card()（CoralCardData：eyebrow/value/unit/name/serial/past，四象限不叠压）、
                 trend_bars()（14 圆头柱，末柱珊瑚色 + 柱顶数值）、
                 pot()（136/96 定高、wide 通栏排布、36 白圆 + 52 右上封面图标）、
                 streak_card() + activity_window() / consecutive_streak() / streak_dots() 纯函数、
                 bottom_fade()（canvas 0→100% 托底，左右 px 16）、page_header()、state()
  ui/titlebar.rs monzo_titlebar（画布底、圆标品牌、白胶囊搜索、白胶囊 Token 状态、caption_cluster）
  ui/nav.rs      monzo_nav + monzo_token_footer + monzo_token_menu（保留 token-menu* ID）
  ui/statusbar.rs Monzo 分支（账本摘要 + 珊瑚进度细线）
  ui/metrics.rs  monzo_metrics（左 CoralCard + 右 3 Pots 136 与汇总白卡 96，总高 248）
  ui/repo_page.rs Monzo 页边距 20、工具栏间距、LedgerGroup 组头条、白卡账本容器
  ui/repo_table.rs 圆形 checkbox、LedgerRow name_cell / MoneyText status_cell（扩 ahead 参数）、
                 选中淡底、分隔线从文字起不贯穿头像
  ui/details.rs  monzo_details（身份区无白卡 → 趋势白卡 → 四段合并账本卡 → 渐隐托底珊瑚主按钮 + 检查/打开，保留 details_splitter）
  ui/tokens_page.rs monzo_page（珊瑚行大标题 → 三 Pots → Token 账本组 → 底部渐隐输入胶囊 + 珊瑚圆发送键）
  ui/settings_page.rs monzo_page（会员卡 CoralCard → 3 个 56 白圆 RoundActions → StreakCard → 设置账本组 + 关于）、picker_button Monzo 胶囊分支
  widgets.rs     monzo_button / monzo_segmented / input_face / chip / page_header / empty_state / control_height=34 / Tone::foreground 分支
  app.rs         根行高 relative(1.45)（Monzo）
  dialogs.rs / toasts.rs / table_menu.rs  Monzo 圆角柔影浮层、无硬框、海军蓝当前项胶囊 / 白字勾
```

## 2. 色板与令牌（亮 / 暗）

| 语义 | 亮色 | 暗色（夜航海军蓝） |
|---|---|---|
| canvas | `#EEF1F5` | `#0B1823` |
| surface1 | `#FFFFFF` | `#132433` |
| surface2 / hover | `#F4F6FA` | `#1B3043` / `#1A2E40` |
| hairline（hair） | `#E3E7EE` | `#243B4F` |
| ink（深海军蓝 / 夜白） | `#091723` | `#F3F6FA` |
| ink2（slate） | `#6B7585` | `#9AA8B8` |
| ink3 | `#8C96A6` | `#73869B` |
| coral / on_coral | `#FF4F40` / `#FFFFFF` | `#FF4F40` / `#FFFFFF` |
| coral_ink（可读珊瑚小字） | `#D93829` | `#FF8A7E` |
| coral_shadow（coral 25%） | `#FF4F40` a=64 | 同左 |
| card_rim / card_sheen | 白 18%（a=46）/ 白 10%（a=26） | 同左 |
| chip_fill / chip_line / horizon | 白 22%（56）/ 白 40%（102）/ 白 30%（77） | 同左 |
| bar_track（非当前趋势柱） | 海军蓝 16%（a=41） | 浅蓝白 15%（a=38） |
| glass_pill（导航/胶囊选中底） | 海军蓝 8%（a=20） | 白 9%（a=24） |
| segment_track | `#E7ECF3` | `#0E1D2A` |
| action / on_action（常规主按钮） | `#091723` / `#FFFFFF` | `#F3F6FA` / `#091723` |
| ok / warn / urgent | `#1D9D92` / `#D9821F` / `#FF4F40` | `#3CC6B9` / `#FF9A3C` / `#FF4F40` |
| pot_peach / pot_mint / pot_lilac | `#FFD9C7` / `#CDEEE9` / `#E4DDFB` | `#3B2B24` / `#173633` / `#2B2644` |
| pot_ink / pot_muted / pot_cover | `#091723` / `#46556A` / 海军蓝 6%（a=15） | `#F3F6FA` / `#B8C6D6` / 白 6%（a=15） |
| dot_done（连续点阵已过日） | `#091723` | `#DCE8F5` |
| toast_bg / toast_fg | `#091723` / `#FFFFFF` | `#F3F6FA` / `#091723` |
| scrim | 海军蓝 30%（`#091723` a=76） | `#050D15` a=170 |

- `avatar_bg: [Rgba; 6]`：六色柔和头像底（桃橙 / 粉 / 黄绿 / 薄荷 / 雾蓝 / 卡其淡彩），配 1pt `hair` 外圈与海军蓝（暗色 `ink`）通用图标；
  取色按仓库名稳定散列，不使用任何品牌头像素材。
- 辅助色板仅作头像 / 罐卡淡彩底，不做大面积按钮色块；全 App 禁止纯黑 `#000000` 与等宽字体渲染 Monzo 文本。

## 3. 关键实现口径

- **MoneyText 顶部对齐**：`items_start` + 整数 `line_height(0.95)` + 小字 `pt((size - unit_size) * 0.24)`，字号比 `unit_size = size * 0.5`；
  支持前缀（如 `×`）与后缀单位（如 `次`），均用 `display()` + Bold/Semibold + tabular，不用 `baselineOffset`、不用等宽字体。
- **CoralCard 唯一珊瑚实物面**：固定高 `H = 248`、宽 `W = H * 1.586`（约 393.3）；外层 `div` 承担 coral 25% / blur 24 / y 12 柔影，
  卡体圆角 20、bg coral；内部绝对定位 `inset_0 rounded(20) border_1 border_color(card_rim)` 做 1pt 内描边（不遮挡事件），
  再叠 `linear_gradient(135, white10 → clear)` 斜向哑光高光；内容 `p(16)` 分左列文字与右下 `CardBars`，两者矩形不相交。
- **5 格芯片**：32×24、圆角 5、白 22% 底；`canvas` + `PathBuilder::stroke(px(0.75))` 画两条竖线与左右横线（上下贯通中竖线、中央独立格），形成 5 格。
- **CardBars（§8.1）**：底部一条白 30% 1pt 地平线（`canvas` 或 1px div），过去 13 天为线上 3pt 宽、高 5–9pt 的小白刻度（白 55%），
  今天为宽 10pt、圆角 999 的白色圆头柱（高度按落后比例在 22–48pt 间），柱顶上方写白色 Semibold tabular 数值（不与左侧 MoneyText 重叠）。
- **表格分隔线不穿头像**：Monzo 下 `theme.colors.table_row_border = clear`；`render_tr` 不画整行底线；`render_td` 对非 `select` 列在内容外层画底线，
  `name` 列的底线用 `absolute().bottom_0().left(px(54.)).right_0().h(px(1.))` 从文字起点（44 头像 + 间距之后）画起。
- **仓库行 MoneyText 数据**：`status` 列右对齐 `money(behind, "次", 22)` + 下方 `"{ahead} → {behind}"`（12px tabular slate，箭头两侧空格）；
  非 Behind 状态显示 `status_text`（slate / teal / coral_ink）与小字计数。`status_cell` 增加 `ahead: u32` 参数，仅 `render_td` 一个调用点传入 `statuses.get(&cells.id)`。
- **趋势卡真实数据**：不伪造 14 天历史。取当前 `table_data()` 前 13 个仓库落后提交数作为海军蓝 16% 圆头柱，第 14 根为当前选中仓库（珊瑚色 + 柱顶数值），
  卡标题写「同屏对比」、副标写「前 13 个与当前选中 · 落后提交数」，如实说明口径。
- **Streak 连续活跃天数**：从 `app.repos` 的 `latest_commit_at` 收集有提交的本地日历日集合；若今天有提交从 today 往前数连续天数，
  否则若昨天有提交从昨天往前数（今天点仍标珊瑚），其余为 0；`streak_dots(streak)` 输出 28 格（4×7）：`27` 号为今天（珊瑚点），
  倒数第 2 到第 `streak+1` 个过去格为 `Done`（`dot_done`），其余为 `Empty`（`hair`）。纯函数配单元测试。
- **唯一珊瑚检查**：仓库页主按钮走 `Tone::Primary` = 深海军蓝，只有 CoralCard 是一块整面珊瑚；设置页 CoralCard 是唯一整面珊瑚；
  令牌页没有 CoralCard，珊瑚用于标题计数行、Pots 之外的小圆点与底部圆形发送键（小面积点状）；详情栏在仓库页内不渲染 CoralCard（它在表格左侧指标带内，同屏仅指标带一块珊瑚卡）。

## 4. 非 Monzo 回归保护

- 所有 Monzo 分支以 `palette.monzo.is_some()`（或 `palette.monzo` `Some` 解构）为界，early-return 置于各皮肤分支链中互不干扰的位置，
  不改 Default / Nothing / Apple / Figma / Framework / Feishu / Teenage / Nomos / reMarkable / Playdate / IKEA 的既有分支与条件。
- `SkinSpec` 新字段 `monzo` 在其余 11 个 `skins/*/mod.rs` 显式写 `monzo: None`；`SKINS` 数组仅在末尾追加 `monzo::SPEC`，既有下标不变。
- 新增枚举变体 `CoralLedger` / `Ledger` 只被共享注册表与 GPUI 使用，其他端按 `==` / `matches!` 比较，通用回退到共享色板/圆角/排版。
- `status_cell` 扩参仅影响 `repo_table.rs` 内部私有函数与唯一调用点；`ahead` 从 `self.data.statuses` 读取。

## 5. 验证记录

### 5.1 TDD（RED → GREEN）

- **共享 crate RED**：先只加 `MonzoTokens` / 枚举 / `SkinSpec` 字段定义而不注册，跑 `cargo test -p gfs-skin monzo`（22s 内）→ 2 个测试按预期运行时失败：`SkinPref::new("Monzo")` 左 `"Monzo"` 右 `"monzo"`，`find("monzo")` 断言为假。实现注册与归一化后全绿。
- **GPUI 与纯函数 RED**：先在 `ui/monzo.rs` 写纯函数测试 + `unimplemented!()` 桩、`theme.rs` 写行高/表头/工具栏高度断言而保留旧高度函数 → `cargo test -p github-fork-sync-gpui --lib monzo` → 4 个测试全部按预期运行时失败：`row_height` 左 `40.0` 右 `64.0`，`consecutive_streak` / `streak_dots` 触发 `not implemented`。实现后 4 项转绿，再扩充 `MonzoSkin` 亮暗映射与禁用等宽字断言。

### 5.2 命令验证（PowerShell / Bash 实测通过）

- `cargo fmt` 与 `cargo fmt --check`：通过（无 diff）。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets --offline`：退出码 `0`，Monzo 代码 **0 告警**（输出中的剩余告警均位于并行会话新增的 `amie` 文件及 `skins/mod.rs` 的 `&SKINS` / Amie hex 字面量，非 Monzo 引入）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui --offline`：全部通过 —— `gfs-skin` **21 passed / 0 failed**，GPUI `lib` **56 passed / 0 failed**（含全部既有皮肤回归与 Amie 测试），bin / doc-tests 0 failed。
- 跨端兼容：`cargo check -p github-fork-sync-mirui -p github-fork-sync-rune -p multi-nsh --offline` → 三个客户端全部 `Finished`，新增 `MetricLayout::CoralLedger` / `PageHeaderStyle::Ledger` 不破坏其他端（三端设置均遍历 `gfs_skin::skins()`，自动出现 Monzo 选项并按共享色板/圆角/排版通用渲染）。
- `cargo test -p gfs-settings --offline`：**9 passed / 0 failed**（含 `skin` 设置 JSON 往返与未知皮肤 ID 保留测试）。
- `cargo build --offline`（仓库根目录，`default-members` 指向 GPUI）：成功，产物 `target/debug/github-fork-sync.exe`。
- `cargo build --profile quick --offline`：成功（优化构建，`target/quick/github-fork-sync.exe` 已生成）。

### 5.3 fixture 截图核对（8 组，均落盘于已被忽略的 `/.screenshots/`）

配置隔离：每个 case 使用独立 `.tmp/monzo-shots/<case>-cfg` 作为 `GFS_CONFIG_DIR`、`.tmp/monzo-shots/<case>-logs` 作为 `GFS_LOG_DIR`（以无 BOM UTF-8 写最小 `settings.json`），不读写用户真实 `%APPDATA%` 配置；通过命令行 `--fixture --theme <t> --page <p>` 启动；每轮按进程 PID 的 `MainWindowHandle` + `PrintWindow(PW_RENDERFULLCONTENT)` 截图并只结束该 PID（不与其他并行会话的 `github-fork-sync.exe` 混淆），启动前/后将鼠标移到窗口外 `(5,5)` 并等待超过 5s Toast 存活期（7s）以免遮挡按钮与触发误点排序。所有截图经 `git check-ignore -v` 确认命中 `/.screenshots/`，无图片入库。

截图文件（窗口 1456×908，亮暗各 4 组）：
- `gpui-monzo-repos-light.png` / `gpui-monzo-repos-dark.png`：日期眉题 + 32 Bold「仓库」+ 玻璃计数胶囊 + 深海军蓝主按钮；左侧 1.586:1 CoralCard（白 75% eyebrow、右上 5 格芯片、白色 `12 次落后` MoneyText、仓库名、`416 → 500` tabular 串、右下白 30% 地平线 + 3pt 刻度 + 10pt 白柱与数值、柔影），右侧定高 136 桃/薄荷/淡紫三 Pots + 定高 96 汇总白卡（全屏唯一一块整面珊瑚）；32px 深海军蓝实心/白底胶囊分段、「今天 · 事实 / 合计落后」slate 组头、白 22 圆角账本表（64px 行、44 发丝圈圆头像、Semibold 16 名称 + 13 slate owner、右侧 MoneyText + `{ahead} → {behind}`、正圆海军蓝勾选框、从文字起点连续不穿头像的发丝线）。
- `gpui-monzo-detail-light.png` / `gpui-monzo-detail-dark.png`：详情栏首屏完整露出①画布直排身份区（圆头像、名称、超大 MoneyText、海军蓝 8% 状态胶囊 + 分支胶囊，不套白卡）与②趋势白卡（13 根直身圆头 `bar_track` 柱 + 当前选中珊瑚柱与柱顶数值，真实数据口径标注）；底部 canvas 渐隐托底上「打开 / 检查」白胶囊与「同步此仓库」珊瑚胶囊完整无遮挡。
- `gpui-monzo-tokens-light.png` / `gpui-monzo-tokens-dark.png`：两行大标题（末行可读珊瑚色）+ slate 副标与「本机加密」胶囊；上方两枚定高 136 淡彩罐（白圆图标左上、52pt 封面图标右上与文字错开）+ 定高通栏 96 淡紫罐；令牌账本白卡组（正圆头像、非等宽掩码、海军蓝 8%「当前」胶囊）；底部钉在状态栏上方的 38px 输入胶囊 + 珊瑚圆形右箭头发送键与渐隐托底。
- `gpui-monzo-settings-light.png` / `gpui-monzo-settings-dark.png`：珊瑚会员卡 CoralCard（全屏唯一整面珊瑚）、三个 56pt 实物白圆键 RoundActions（仓库/令牌/切明暗，海军蓝图标，暗色下仍白圆清晰）、`StreakCard`（宽体 MoneyText「11 天」+ 7×4 点阵：连续已过天 `dot_done`、今天一颗珊瑚点、其余 hair，数据来自真实最近提交日期）、复用全部真实选择器的设置账本白卡组与关于卡。

### 5.4 看图迭代修订（3 轮截图）

1. 首轮发现配置 BOM 导致回退 Default → 改无 BOM `WriteAllText` 重拍；发现分隔线在列 padding 间断开 → 改为 `render_tr` 内一条从 `SELECT_WIDTH + CELL_PADDING + 56` 到行右缘的连续线。
2. 二轮发现详情底部按钮与令牌珊瑚发送键被 5s fixture Toast 遮挡、详情身份区偏高导致趋势卡截半、暗色 RoundActions 深蓝圆配深蓝图标不可见 → 调整脚本等待 7s 与光标外移；身份区与趋势卡紧凑化；RoundActions 固定为规范实物白圆 + 海军蓝图标；输入胶囊统一 38px；品牌圆标改玻璃淡胶囊。
3. 三轮发现趋势非零柱因 pill 全圆角在 16–20px 高度下像圆豆 → `TrendBars` 改用 `canvas` 绘制**仅柱顶圆角 + 直柱身**的多边形柱，优先取真实 `behind > 0` 的 13 个仓库与当前仓库对比，视觉不再退化为「圆点 + 棍」。

### 5.5 已知边界与未注入验证项

- **参考图与规范出入**：`https://stringers.io/brands/refs-zh/monzo.jpg` 实际为烘焙主题四屏稿（乡村酸面包等），与 `DESIGN.md` 的银行账本文字不完全对应。实现严格按 `DESIGN.md`（§7–§9 优先于 §0–§6）的组件与色板，参考图用于校准珊瑚主卡比例、Heavy 大数字、白卡密度、淡彩罐三格与暗色第 2 屏深海军蓝夜航质感。
- **桌面适配差异**：移动端 Liquid Glass 底部 Tab 胶囊映射为桌面侧栏的玻璃选中淡胶囊与浮起白胶囊 Token 入口；令牌页大标题「最后一行珊瑚色」在桌面排为第二行计数标题；详情四段合并账本卡位于趋势卡下方滚动区（首屏完整露出①②两块，与移动端滚动详情一致）；`SF Pro Heavy Expanded` / Oldschool Grotesk 在 Windows 用 `Segoe UI Variable Display` Bold 替身（中文回退雅黑），字宽 `Expanded` 未强行模拟。
- 未做全局鼠标/键盘注入测试（当前机器有多个并行会话同时打开 `github-fork-sync.exe`，注入输入会串扰他端窗口）；菜单弹出态、对话框、编辑态令牌表单未单独截图，相关分支复用既有回调与元素 ID 并通过编译与单元测试核对。
