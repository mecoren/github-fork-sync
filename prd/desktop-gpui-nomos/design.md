# 设计：GPUI Nomos 皮肤（银白表盘上的蓝钢指针）

## 1. 分层

```text
crates/gfs-skin/src/skins/nomos/
  mod.rs        SPEC：id "nomos"、显示名 "Nomos"、order 70、nomos: Some([..])
  tokens.rs     SHAPE / MOTIF（DialBand · Dial · Monochrome）/ TYPOGRAPHY（Light）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、NomosTokens

crates/gfs-skin/src/tokens.rs
  NOMOS_SKIN_ID、SkinPref 归一化、MetricLayout::DialBand、PageHeaderStyle::Dial、
  NomosTokens、SkinSpec.nomos / ResolvedSkin.nomos

apps/desktop-gpui/src/theme.rs
  NomosSkin（Hsla 化）：silver / frosted / print / graphite / blue / red / rule / rule_soft / stripe
  header_height() 40 / toolbar_height() 48 / row_height() 44（仅 Nomos）
  Palette::card() → 原样返回（页面就是表盘：无卡片、无圆角、无阴影）
  table_row_border = clear（行线由 Nomos 自绘）；根视图行高 1.45

apps/desktop-gpui/src/ui/nomos.rs
  serif / tracked（普通空格模拟宽字距）/ today / eyebrow / hairline / rule_soft / thin_frame
  date_window / minute_ruler / dial_angle / dial / caseback / caliber_row
  blue_circle_arrow / spinner / state / mark / page_header

apps/desktop-gpui/src/ui/*
  widgets.rs    button（胶囊；主/选中 = 蓝钢细框 + 蓝钢字，次 = 发丝细框，幽灵，危险 = 墨框，
                禁用 40%）、segmented（文字 + 16×2 蓝钢短针滑动）、input_face（34px 磨砂胶囊）、
                chip（纯石墨灰小字）、section_label（铭文眉题）、kbd、page_header、空态 / 加载态
  titlebar.rs   20px 表盘标记 + 品牌铭文 + 胶囊搜索框 + 日期窗 + Token + caption
  nav.rs        40px 条目 + 左侧 2pt 蓝钢短针 + Token 眉题入口 + 磨砂 Token 下拉
  statusbar.rs  镀银底 + 上缘发丝线 + 2pt 蓝钢细进度线
  metrics.rs    MetricLayout::DialBand：204px 增长表盘 + 三栏读数 + 说明
  repo_page.rs  24px 页边距、无卡片、20px 检查器间距 + 发丝竖线
  repo_table.rs 40px 表头 / 44px 行 / 窄衬线编号 / 单色状态 / 直角复选框 / 选中行蓝针
  details.rs    无卡片检查器：23 Light 仓库名、参数表、链接行、三枚胶囊按钮
  tokens_page.rs  880px 居中列、薄框登记卡、编号列表、刻度尺
  settings_page.rs  52px 参数表行、薄框关于卡 + 蓝钢圆箭头、表背铭文
  dialogs.rs / toasts.rs / table_menu.rs  磨砂薄框浮层、红点提示、蓝针当前项
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色 |
|---|---|---|
| canvas（silver） | `#F2F1EC` | `#161615` |
| surface1（frosted） | `#FAF9F6` | `#1D1D1B` |
| surface2（well） | `#E9E7E0` | `#232320` |
| hairline（rule 18%） | `#1515152E` | `#F1EFE82E` |
| hairline_strong | `#15151552` | `#F1EFE85C` |
| ink（print） | `#151515` | `#F1EFE8` |
| ink2（graphite） | `#6B6A66` | `#A5A39C` |
| ink3 | `#8A8882` | `#7E7C76` |
| accent / accent_ink（blue） | `#2A4B9B` | `#8FA8E0` / `#9DB4E8` |
| action / on_action | `#2A4B9B` / `#F2F1EC` | `#8FA8E0` / `#161615` |
| red / urgent | `#D23A2A` | `#E05B4D` |
| ok / warn | `#151515` / `#6B6A66` | `#F1EFE8` / `#A5A39C` |
| rule_soft（12%） | `#1515151F` | `#F1EFE81F` |
| stripe（约 3–4%） | `#15151508` | `#F1EFE80A` |

- 蓝是线不是面：`accent/action` 只出现在指针、选中短针、链接与主按钮描边 / 文字；主按钮为
  蓝钢细框胶囊，不铺蓝色大面积底。
- 红永远是点：日期窗上下各一颗 4px 红点、表背圆心上方一颗 4px 红点；表格状态符号与
  链接一律单色（点 / 环 / 空心方）；危险对话框用一颗红点 + 墨色细框确认按钮。
- 组件令牌：分段轨透明（Nomos 自绘文字 + 蓝钢短针；其他端通用分段为 6% 墨轨 + 磨砂键）；
  输入框磨砂底 + 发丝细框、聚焦蓝钢细框；侧栏选中透明 + 蓝钢针；菜单 / Toast 磨砂底 + 发丝框。

## 3. 组件映射

- **增长表盘**（`nomos::dial`）：204px；外圈 1px 发丝圆；60 格分钟刻度（5 的倍数长 11px、其余
  7.5px，主刻 1.15pt / 次刻 0.75pt）；对数映射 `angle = 300° + 60° × log10(max(v,1))`（夹在
  1–1000），数字 1 / 10 / 100 / 1000 印在 10 / 12 / 2 / 4 点位（0.705R，Garamond 10.5）；
  铭文 `FORK SYNC` 在 0.5R；时针长 0.38R、宽 ≤3% R，分针长 0.66R、宽 ≤2% R，均用短锥针尖
  填充三角；分针与时针下方先画 1.5pt 表盘色描边（`silver`）避让印刷层；中心蓝钢圆帽 + 表盘色
  细环；6 点副表盘圆心 0.52R、半径 0.20R，写落后占比与「落后占比」；整页仅此一块大表盘。
- **日期窗**：29×30px、1px 发丝框、磨砂底、18pt Garamond 日期，上下各一颗 3.5px 日历红点。
- **刻度尺**：60 格竖刻（0.75pt / 主刻 1.1pt 加高），每 5 格加长加深；用于令牌页与设置页页脚。
- **表背铭文**（`nomos::caseback`）：外圈 1px 发丝圆 + 内圈 0.80R 细圆；内圈以内（0.76R）画
  4pt 宽明暗交替的格拉苏蒂条纹，整体倾斜 20°，只画暗带（`stripe`，3–4% 不透明度）；上弧
  「仓库同步」4 字按 -42°/-14°/14°/42° 顺弧排放，下弧「FORK SYNC」逐字保持正向并沿下半圆
  180°±56° 排布；圆心上方一颗 4px 红点，圆心仅印一次版本号 `v0.2.0`。
- **按钮**：34px 高、完整胶囊（圆角 999）、13px；Primary / Select = 透明底 + 1px 蓝钢描边 +
  蓝钢文字（Medium），悬停 5% 墨色层；Secondary = 透明底 + 1px 发丝描边 + 墨字，悬停墨色
  描边；Ghost = 纯文字；Danger = 1px 墨色描边 + 墨字（不写红字）；禁用态整体 40% 不透明度。
- **分段控件**：一排文字、无轨道底、18px 间距；选中项墨色 Medium，下方 16×2 蓝钢短针随选项
  250ms 滑动；计数为 10.5 Light 石墨灰；标签恒显示（仓库页强制 `SegmentStyle::Full`）。
- **输入框**：34px 高、磨砂镀层底、完整胶囊 + 1px 发丝描边，聚焦换成蓝钢描边；无焦点光晕。
- **表盘带**：`MetricLayout::DialBand`，高 236，上下发丝线，无卡片；左侧 204 表盘，右侧
  眉题「01 · 同步表盘 / 对数刻度 1 – 1000」、三栏读数（分针·落后上游 / 时针·已选 Fork /
  仓库总数，32 Light 数字 + 11 单位 + 11.5 注释）与一行说明。
- **仓库表**：表头 40px（11 Medium 石墨灰列名，激活列墨色 + 蓝钢小箭头）；44px 行高、
  `rule_soft` 横线；名称列 22px 窄衬线序号 + 14px 线性图标 + 14 仓库名 + 12 石墨灰 owner；
  状态列 12px 单色符号 + 12.5 文字；选中行无底色，左侧 2pt×20 蓝钢短针；复选框 15px 直角
  1px 框，选中翻印刷黑；主页链接蓝钢 12.5。
- **检查器**：无卡片；眉题「仓库详情 · REPOSITORY」+ PUBLIC/PRIVATE；23 Light 仓库全名；
  `@owner · Fork · 已归档`；单色状态行；13 石墨灰描述；状态详情（左 1px 发丝线）；
  「参数 · CALIBER」40px 参数表行（左列 84px 石墨灰标签 / 右列 13 正文 / `rule_soft` 分行）；
  「链接 · LINKS」40px 链接行（蓝钢值，点击打开、右键选择浏览器）；底部三枚等宽胶囊按钮
  （打开 / 检查发丝细框、同步蓝钢细框）。
- **令牌页**：24px 页边距、880px 居中列；眉题「凭据 · CREDENTIAL」+ 1px 发丝细框直角登记卡
  （标题 16 + `DPAPI 本机加密` 眉题、名称 / Token 磨砂胶囊输入框、说明与蓝钢细框保存按钮）；
  「已保存 · SAVED」+ 数量，发丝线列表 56px 行：窄衬线 01 编号 + 14 名称 + 12 Light 掩码 +
  当前项蓝钢短针与蓝钢「当前」/ 非当前 Ghost「设为当前」+ 幽灵图标按钮；底部 60 格刻度尺 +
  12 石墨灰说明。
- **设置页**：24px 页边距、880px 居中列；「外观与偏好 · PREFERENCES」52px 参数表行（标题 14 +
  说明 12 + 右侧 34px 发丝细框胶囊选择器 / 文字分段 + 蓝钢短针）；「关于 · ABOUT」1px 薄框
  登记卡（眉题 + 22 Light 应用名 + 12.5 说明 + 38px 蓝钢圆箭头）；页脚 60 格刻度尺 + 130px
  表背铭文，完整落在 1180×760 首屏内。
- **外壳**：标题栏 48px、镀银底 + 下缘发丝线，左侧 20px 发丝表盘标记（`nomos::mark`）+ 宽字距
  品牌铭文，仓库页中间 34px 磨砂胶囊搜索框（Ctrl F 细框键帽），右侧日期窗 + 当前 Token 点 +
  系统 caption（关闭悬停墨色、不用红底）；侧栏右缘发丝线、40px 条目、选中项左侧 2pt×16 蓝钢
  短针（展开缩进 8px、收起 4px）、底部 Token 眉题 + 蓝钢短针；页脚上缘发丝线、5px 状态点、
  2pt 蓝钢细进度线。
- **浮层**：对话框 440 / 内边距 24 / 2px 直角 / 磨砂底 + 发丝框 + 无投影，危险时一颗 4px 红点，
  取消发丝细框、确认墨色细框（危险）/ 蓝钢细框；Toast 360 / 2px 直角 / 磨砂薄框，5px 状态点
  （错误红、其余墨 / 石墨灰）；菜单与 Token 下拉 2px 直角 / 磨砂底 + 发丝框 / 无投影，当前项
  2pt×12 蓝钢短针，分隔线 `rule_soft`。
- **空态 / 加载态**：72px 发丝分钟刻度圆（空态内嵌静止双针与 16px 线性图标，加载态为蓝钢
  秒针 1.5s 绕环）+ 18 Light 标题 + 13 石墨灰说明；`--fixture` 无 Token 场景已验证。

## 4. 非 Nomos 回归保护

所有 Nomos 样式以 `palette.nomos.is_some()` / `MetricLayout::DialBand` / `PageHeaderStyle::Dial` /
`StatusSymbolStyle::Monochrome` 为界：Default、Nothing、Apple、Figma、Framework、Feishu、
Teenage Engineering 继续走原分支（Nomos 分支均置于其他分支之前）；新增枚举变体仅由共享注册表
与 GPUI 使用，其他端按原有 `==` / `matches!` 比较回退到通用渲染。`Palette::card()` 仅对 Nomos
返回无样式容器，其他皮肤卡片不变。

## 5. 验证（2026-12-26）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2`：0 warning。
- `cargo test -p gfs-skin -p github-fork-sync-gpui -j 2`：gfs-skin 15 passed、GPUI 27 passed
  （新增 Nomos 注册表 / 色板映射 / 按钮胶囊回归与 `dial_angle` 对数刻度、`tracked` 字距断言）。
- `cargo check --workspace -j 2`：通过（1m09s；仅既有 `github-fork-sync-dioxus` dead-code warning，默认并行度会触发本机 rustc OOM，沿用 `-j 2`）。
- `cargo build -p github-fork-sync-gpui -j 2`：成功。
- fixture 截图（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/nomos-one-<page>-<theme>`，
  `skin: "nomos"`，`--fixture`，1180×760；空态用 `.tmp/nomos-empty-repos-light` 且不带
  `--fixture`、`--page repos`）：
  - `gpui-nomos-repos-light.png` / `gpui-nomos-repos-dark.png`：日期窗（上下红点）、204px
    增长表盘（100 在 2 点位、1000 在 4 点位、蓝钢双针、6 点副表盘 24%、`FORK SYNC` 铭文）、
    三栏读数、文字分段 + 蓝钢短针 + 计数、44px 发丝线编号列表（`01` Garamond、单色状态、
    选中行蓝针、直角复选框）、参数表检查器与发丝 / 蓝钢细框胶囊按钮；暗色同结构反相；
  - `gpui-nomos-tokens-light.png` / `gpui-nomos-tokens-dark.png`：薄框登记卡、磨砂胶囊输入框、
    蓝钢细框保存按钮、编号列表当前项蓝钢短针与「当前」、60 格刻度尺与说明；
  - `gpui-nomos-settings-light.png` / `gpui-nomos-settings-dark.png`：52px 参数表行、
    文字分段 + 蓝钢短针、发丝细框胶囊选择器、薄框关于卡 + 蓝钢圆箭头、刻度尺与完整表背铭文
    （波纹带、上弧「仓库同步」、下弧正向「FORK SYNC」、圆心 `v0.2.0`、圆心上红点）；
  - `gpui-nomos-empty-repos-light.png`：无 Token 空态（72px 刻度圆 + 静止双针 + 线性图标、
    「还没有可用的 Token」、蓝钢细框「添加 Token」按钮）与空检查器。
- 未单独验证：鼠标点击切换皮肤与弹层 / 对话框 / Toast 交互截图（本机 GPUI 窗口输入注入
  受限）；由单元测试、设置页皮肤下拉复用 `gfs_skin::skins()` 与各分支代码路径核对。
