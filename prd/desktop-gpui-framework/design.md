# 设计：GPUI Framework 皮肤（工程纸 + 装配槽位）

## 1. 分层

```text
crates/gfs-skin/src/skins/framework/
  mod.rs        SPEC：id "framework"、显示名 "Framework"、order 40、framework: Some([..])
  tokens.rs     SHAPE / MOTIF（SlotStrip）/ TYPOGRAPHY（Semibold）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、FrameworkTokens

crates/gfs-skin/src/tokens.rs
  FRAMEWORK_SKIN_ID、SkinPref 归一化、MetricLayout::SlotStrip、
  FontWeightToken::Semibold、FrameworkTokens、SkinSpec.framework / ResolvedSkin.framework

apps/desktop-gpui/src/theme.rs
  FrameworkSkin（Hsla 化）：steel / orange / orange_ink / orange_wash / ok / contact
  contact_shadow()（0 1 0 接触线）、card()（sheet 底 + 发丝线 + 圆角 12）
  header_height() 40 / toolbar_height() 48 / row_height() 40（仅 Framework）

apps/desktop-gpui/src/ui/*
  widgets.rs    button/Tone、segmented、input_face、chip、section_label、kbd、
                framework_dots（8pt 点阵）、framework_hatch（45° 斜线空槽）、
                framework_status_symbol、framework_title_tag、framework_page_header、
                framework_state
  titlebar.rs   Framework 标题栏 + 搜索槽 + caption
  nav.rs        Framework 侧栏 / Token 入口 / Token 下拉
  statusbar.rs  纸面 + 上缘发丝线 + 2pt ink 进度轨
  metrics.rs    MetricLayout::SlotStrip：A–D 四槽位装配图纸带 + 巨型数字 + 细轨
  repo_page.rs  20px 页边距、工具栏 12px 内边距
  repo_table.rs 40px 表头、40px 行、规格表列名、选中行橙线/橙模块、模块卡图标
  details.rs    Framework 检查器：INSPECTOR 眉题、料号式 PRIVATE/PUBLIC、规格表链接行
  tokens_page.rs / settings_page.rs  880px 居中列、槽位代号、输入槽面板、分组标注
  dialogs.rs / toasts.rs / table_menu.rs  浮层圆角、发丝线与接触线阴影
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色 |
|---|---|---|
| canvas（paper） | `#F4F6F8` | `#101214` |
| surface1（sheet） | `#FFFFFF` | `#181B1F` |
| surface2（well） | `#E9EDF1` | `#0C0E10` |
| hairline（grid） / hairline_strong（line） | `#E1E5EA` / `#B9C0C8` | `#2A2F35` / `#4A515A` |
| ink / ink2（graphite） / ink3（mute） | `#15181C` / `#565D66` / `#8A929B` | `#EEF1F4` / `#A8B0B9` / `#737C86` |
| accent / accent_ink（选中、链接、焦点） | `#15181C` | `#EEF1F4` |
| action / on_action（ink 主按钮） | `#15181C` / `#FFFFFF` | `#EEF1F4` / `#101214` |
| ok / urgent / warn | `#2E8B57` / `#15181C` / `#C8431A` | `#2E8B57` / `#EEF1F4` / `#F07A4C` |
| steel | `#D3D8DE` | `#3A4047` |
| orange / orange_ink / orange_wash | `#F45A27` / `#C8431A` / `#FDEBE3` | `#F45A27` / `#F07A4C` / `#3A1C10` |
| contact（`0 1 0` 接触线） | `rgba(21,24,28,.059)` | `rgba(0,0,0,.431)` |

- 规范不引入红色：`urgent` 与 `red` 均为 ink；错误状态用 ink 告警图标 + 文案表达。
- 组件令牌：分段轨 well / 选中键 sheet + ink 描边 / 文字 ink；输入槽 well 底 + line 描边、
  聚焦 ink 描边；侧栏选中 sheet 底 + ink 描边；菜单 / Toast sheet 底 + grid 描边，无投影。

## 3. 组件映射

- **按钮**：`control_height = 34`；`button_radius()` 对 Framework 所有 Tone 统一返回槽位圆角 6
  （与设置页皮肤选择器 / 输入槽同款，不再使用 999 胶囊）——`Primary` = ink 填充 + 白字 13.5
  Semibold，悬停 / 按下走 `action_hover/active`；`Secondary` / `Select` = sheet 底 + 1px line
  描边 + ink 文字，悬停 well 底 + ink 描边，按下 `press`；`Ghost` = 透明槽位键（悬停 well）；
  `Danger` = ink 填充（无红色，`on_urgent` 文字）；禁用态整体 40% 不透明度。页头、检查器、
  令牌、设置、空态与对话框按钮全部经 `widgets::button` / `icon_text_button` 走同一规则。
- **分段控件**：well 轨道圆角 6、2px 内边距；选中键 sheet 底 + 1px ink 描边、圆角 4；
  13px，选中 Medium；计数 mono 10.5。
- **输入框**：32px、圆角 6、well 底 + 1px line 描边，悬停 `control_hover`，聚焦 1px ink 描边；
  无焦点光晕。
- **图签**：`framework_title_tag(code, count)` 渲染 `DWG / PCS / REV` 三格 mono 9.5 小表，
  用于页头右侧。
- **装配图纸带**：`MetricLayout::SlotStrip`，高 140，sheet 底 + 1px grid 描边 + 8pt/1pt 点阵；
  顶部 `ASSEMBLY SHEET · 仓库概览` 与 `DWG RS-01 · REV 1.0`；左侧四个 76×66 槽位 A–D：
  已装 = sheet 底 + ink 轮廓；空槽 = well 底 + 45°/5pt 斜线 + 「+」；当前槽 = orange 实心 +
  白字 ≥13 Medium（代号为 sheet 底橙字小标签）；右侧为 40 Medium 巨型「落后上游」、
  mono `repos`、150×2 ink 细轨与说明。
- **表格**：表头 40px，11.5 Medium 列名（激活转 ink + 箭头）；行高 40px，0.5pt 横线分隔；
  名称列 26px 模块卡图标（sheet/line 或选中橙）+ 14 Medium 仓库名 + 12 graphite owner；
  状态列 12.5 + `framework_status_symbol`（最新/已同步 ok 6pt 点，落后 ink 点，领先空心环，
  异常 ink 告警，未知 mute 空心点）；更新时间 mono 11.5 graphite；选中行 orange-wash +
  2pt 橙竖线 + 橙色模块卡，复选框 ink 填充白勾。
- **检查器**：sheet 面板 + 发丝线；`INSPECTOR · 零件详情` mono 10.5 眉题；30px 模块卡 +
  17 Semibold 仓库全名 + 料号式 PRIVATE/PUBLIC 标签；状态行；chip 行（sheet + grid 描边
  圆角 4）；13 graphite 描述；「状态详情」well 底 + 发丝线卡片；「链接」规格表式 36px
  横线行（左 56px 中文名 + 右 mono 11 地址）；底部三枚等宽槽位式按钮（打开/检查次按钮、
  同步 ink 主按钮，圆角 6）。
- **令牌页**：20px 页边距、880px 居中列；01 输入槽面板（标题 + `INPUT SLOT` 等宽副标、
  well 输入槽 + 槽位式按钮）；「已保存的 Token」分组标注 + 等宽计数；48px 横线，
  当前令牌行 orange-wash + 2pt 橙线 + 橙模块 + 橙字「当前」（全屏唯一橙色陈述）。
- **设置页**：20px 页边距、880px 居中列；「首选项 05」分组：01–05 槽位代号方块 +
  14.5 Medium 标题 + 12 说明 + 右侧分段 / 输入槽式选择器；「关于 01」分组（30px 模块卡 +
  标题 + `GFS-GPUI-{version}` 等宽版本 + 文档次按钮）；底部等宽版本行。
- **浮层**：对话框 440 / 内边距 24 / gap 16 / 圆角 12 / sheet + grid 描边 + 接触线；
  Toast 360 圆角 8；菜单 250 宽、圆角 8、行圆角 4、sheet 底 + grid 描边 + 接触线；
  Token 下拉同款，当前项 well 底 + ink 勾选。
- **空态 / 加载态**：132×84 空槽（well 底 + 斜线阴影 + line 轮廓）内置图标或墨色转环，
  下方 17 Semibold 标题与 13 说明；保留现有 CTA 按钮。

## 4. 非 Framework 回归保护

所有 Framework 样式以 `palette.framework.is_some()` / `MetricLayout::SlotStrip` 为界：
Default、Nothing、Apple、Figma 继续走原分支；新增的 `SlotStrip` 与 `Semibold` 仅由共享
注册表与 GPUI 使用，其他端按原有比较逻辑回退到通用渲染。

## 5. 验证（2026-12-26）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets`：0 warning。
- `cargo test -p gfs-skin -p github-fork-sync-gpui`：gfs-skin 12 passed、GPUI 20 passed。
- `cargo check --workspace -j 2`：通过（默认并行度下并发编译 `gpui-kit` / `rune-runtime` /
  `blitz-dom` 会触发 rustc OOM，属本机内存限制）；`cargo check -p github-fork-sync-rune -p github-fork-sync-mirui -p multi-nsh` 通过。
- `cargo build -p github-fork-sync-gpui`：成功。
- fixture 截图（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/framework-<page>-<theme>`，
  `skin: "framework"`，`--fixture`，1180×760）：
  - `gpui-framework-repos-light.png` / `gpui-framework-repos-dark.png`：装配图纸带（四个
    A–D 槽位，选中仓库时橙色只落在选中行：orange-wash + 2pt 橙线 + 橙色模块卡）、规格表式
    40px 表格、模块卡图标、检查器与三枚槽位式按钮；
  - `gpui-framework-tokens-light.png` / `gpui-framework-tokens-dark.png`：01 输入槽面板、
    当前令牌行唯一橙色陈述、等宽掩码与图签；
  - `gpui-framework-settings-light.png` / `gpui-framework-settings-dark.png`：01–05 槽位代号
    行、输入槽式皮肤选择器（当前显示 Framework）、分段控件与「关于 01」。
- 按钮样式修正（2026-12-26，用户反馈截图）：主/次/选中按钮此前按框架规范形状令牌画成 999
  胶囊（与设置页皮肤选择器 / 输入槽的槽位语言不一致），已统一改为槽位圆角 6 高 34 的
  `button_radius()` 规则并覆盖页头 / 检查器 / 令牌 / 设置 / 空态 / 对话框全部按钮；新增单测
  `framework_and_figma_buttons_follow_their_field_radius` 防止退回 999 胶囊。
- 未单独验证：鼠标点击切换皮肤与弹层/对话框交互截图（本机 GPUI 窗口输入注入受限）；由单元
  测试与各分支代码路径核对。
