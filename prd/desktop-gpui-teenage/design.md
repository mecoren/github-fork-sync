# 设计：GPUI Teenage Engineering 皮肤（铝壳仪器说明书 / 黑色点阵小屏）

## 1. 分层

```text
crates/gfs-skin/src/skins/teenage/
  mod.rs        SPEC：id "teenage"、显示名 "Teenage Engineering"、order 60、teenage: Some([..])
  tokens.rs     SHAPE（12/8/10、flat）/ MOTIF（ScreenBoard · Model）/ TYPOGRAPHY（Thin · Light）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、TeenageTokens

crates/gfs-skin/src/tokens.rs
  TEENAGE_SKIN_ID、SkinPref 归一化、MetricLayout::ScreenBoard、PageHeaderStyle::Model、
  TeenageTokens、SkinSpec.teenage / ResolvedSkin.teenage

apps/desktop-gpui/src/theme.rs
  TeenageSkin（Hsla 化）：body / rule / key / key_edge / key_white / screen / screen_ink /
  screen_dim / screen_off / orange / orange_ink / blue / green / yellow / red
  row_height 44（其他皮肤 40 / Figma 30）、表头 36、工具栏 44；表头底色 surface2、
  行间发丝线由行自绘（table_row_border = clear）

apps/desktop-gpui/src/ui/* 与 apps/multi-nsh/src/theme.rs
  widgets.rs    按键（白 / 灰 / 橙三面 + 1.5pt 下沿，禁用态 40%）、普通按钮（白页灰键 / 墨色选中 /
                橙色主键 / 红危险键）、页头（型号头 + Thin 巨型数字）、黑屏空态、无轨道分段
                （小写标签 + 橙点，任何宽度保留文字）、点阵柱、四色编码器参数条、24pt 旋钮读数、
                灰底发丝线图标框、灰底输入框
  titlebar.rs   白铝壳标题栏 + 机身灰图标框 + `ST–1 fork sync` + 黑色搜索小屏
  nav.rs        机身灰侧栏 + 三颗白面方键（当前键 6pt 橙色 LED）+ 黑色 Token 小屏
  statusbar.rs  机身灰页脚 + 点阵进度小屏 + 四色编码器圆点
  metrics.rs    ScreenBoard：158px 黑色状态屏（巨型细数字 + 点阵柱 + 参数条）
  repo_page.rs  20px 页边距、型号头巨型数字、机身灰动作条（白键 + 橙色方键）
  repo_table.rs 44px 行、小写细字表头、`((01)) owner` 名称列、状态 + 旋钮、选中行橙 LED、
                墨色勾选框
  details.rs    检查器（型号头、22 Light 仓库名、黑屏 + 参数条、((n)) 说明 / 规格表 / 链接、
                机身灰动作条）
  tokens_page.rs / settings_page.rs  880px 居中列、规格表行、四色圆点、底部刻字
  dialogs.rs / toasts.rs / table_menu.rs  白纸 + 发丝线无投影浮层，语义只落在一颗 6pt 圆点
  app.rs        （无新增背景层；TE 为纯白铝壳平涂）
apps/multi-nsh/src/theme.rs
  Palette::weight 补 FontWeightToken::Thin → FontWeight::THIN（nsh 通用皮肤渲染需要）
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色 |
|---|---|---|
| canvas | `#FFFFFF` | `#0F0E12` |
| surface1（纸面） | `#FFFFFF` | `#17161B` |
| surface2 / body（机身灰） | `#F5F5F5` | `#1E1C22` |
| hairline / rule | `#E5E5E5` | `#2C2A31` |
| hairline_strong / key_edge | `#CCCCCC` | `#4A4750` |
| ink / ink2 / ink3 | `#0F0E12` / `#767676` / `#B2B2B2` | `#F5F5F2` / `#A7A4AD` / `#706D76` |
| accent / on_accent | `#0F0E12` / `#FFFFFF` | `#F5F5F2` / `#0F0E12` |
| action / on_action / hover / active | `#F05A24` / `#FFFFFF` / `#FF6C38` / `#D9480F` | 同左 |
| ok / warn / urgent / red | `#006837` / `#F05A24` / `#B81D13` / `#B81D13` | `#45B782` / `#FF6B33` / `#E85A50` / `#E85A50` |
| teenage.body / rule | `#F5F5F5` / `#E5E5E5` | `#1E1C22` / `#2C2A31` |
| teenage.key / key_edge / key_white | `#F5F5F5` / `#CCCCCC` / `#FFFFFF` | `#211F26` / `#111014` / `#2A282F` |
| teenage.screen / screen_ink / screen_dim | `#0F0E12` / `#F5F5F2` / `#767676` | `#08070A` / `#F5F5F2` / `#8A8890` |
| teenage.screen_off | `#FFFFFF` 7%（alpha 18） | `#FFFFFF` 9%（alpha 22） |
| teenage.orange / orange_ink | `#F05A24` / `#C8431A` | `#FF6B33` / `#FF8A5E` |
| teenage.blue / green / yellow / red | `#0071BB` / `#006837` / `#FAB413` / `#B81D13` | `#4BA8E8` / `#45B782` / `#FAB413` / `#E85A50` |

- 组件令牌：输入框机身灰底 + 发丝线、聚焦墨色描边（暗色反相）；分段轨透明、当前项墨色文字 +
  4pt 橙点；侧栏选中为白键（暗色键面）+ 橙 LED；菜单 / Toast 白底 + 发丝线；`shadow = false`，
  所有浮层无投影。
- 四色固定顺序：蓝 / 绿 / 白 / 橙（参数条、设置行首、页脚、刻字）；颜色只出现在点、LED、
  按键与小屏图形上；一屏之内橙色大面积不超过一颗按键。

## 3. 组件映射

- **型号头**：左侧 `ST–1`（12 Normal）+ 小写页名（11 Light），右侧 `MM月DD日`（10.5 Light ink3）；
  下方巨型 Thin 数字（52，`repos` 等）或 Thin 页标题（34，`设置`）+ 小写英文词 + 中文说明，
  底部发丝线；页面动作组右对齐。
- **按键**：统一 8pt 圆角、1.5pt 深一档下沿（`teenage_key_edge`）、13 Light，禁用态 40%。
  `White` 仅放在机身灰条（动作条 / 侧栏 / 页面动作组 / 检查器底栏）；白页上的按钮用 `Grey`
  （body 灰键面）；`Orange` 为唯一信号键；页面级主动作 = 橙色方形箭头键 + 白键动作文字。
- **黑色小屏**：10pt 圆角、`screen` 底；顶部等宽小字 `((nn)) 标题` + `ST–1`；点阵柱每根由
  3pt 方点组成，未亮点为 7% 白，亮起为屏幕白 / 唯一橙柱；下沿参数条为四格（彩色圆点 + 小写
  标签 + 等宽值，无分隔线、每格 ≤5 字符）。橙格必须指向屏上橙色元素：仓库页 `behind` ↔ 橙柱
  `behind`；检查器 `behind` ↔ 橙柱 `behind`；空态橙柱只作示例信号。
- **仓库页状态屏**：158px 高、12px 上下留白；左侧巨型细数字 `500` + `repos`，右侧 6 根点阵柱
  （behind / ahead / latest / problem / unknown / pick，橙柱 behind）；参数条
  `forks / latest / pick / behind`（全部为真实状态，不用凑数派生值）。
- **动作条**：仓库页与检查器底部为机身灰条（`body` + `rule` 发丝线 + 8pt 圆角），内放白键与
  橙色方键；令牌页保存键为橙色 Check 键（`Primary`），取消 / 设为当前为灰键（`Secondary`）。
- **分段**：无轨道、无胶囊；小写 13 Light 标签 + 当前项下 4pt 橙点（未选透明占位保持基线），
  任何宽度下都显示文字（TE 不使用图标型分段），计数只进 tooltip。
- **表格**：44px 行、机身灰表头（11 Light 小写列名，激活列转墨 + 11px 排序箭头）、无竖线、
  行底 1px `rule` 发丝线；名称列 = 26px 灰底发丝线图标框 + `((01))  owner`（10 Light ink3）+
  15 Light 仓库名；状态列 = 6pt 语义色点（落后橙 / 领先蓝 / 最新绿 / 异常红 / 检查黄）+ 12.5
  Light 状态 + 24px 旋钮（270° 刻度、7 根短刻度、指针按 `ln(1+v)/ln(1+max)` 定位，全榜最大
  落后数为离群值指针亮橙）；选中行 `body` 底 + 左侧 6pt 橙 LED（不铺大块橙色）；同步勾选行
  `hover` 底；勾选框为墨色方键（选中 = 墨底白勾，部分 = 白横线）。
- **图标框**：机身灰底 + 发丝线描边 + 8pt 圆角（行内 26 / 检查器 34 / 设置关于 34），
  避免白底图标在白页上消失。
- **检查器**：型号头 `ST–1 repo / inspector`；图标框 + `((01)) owner` + 22 Light 全名 +
  状态色点 / 状态文字 / `· public|private|archived`；128px 黑色小屏（Thin 状态词 38 + 副标签
  `upstream status` + 4 根点阵柱 + 参数条 `branch / lang / stars / behind`）；滚动正文按
  `((n))` 分组：`what it is`、`why`（状态色点 + 12.5 Light 详情）、`spec list`（5–6 行规格表）、
  `links`（规格表行链接）；底部机身灰动作条放白键「打开 / 检查」+ 橙色方键「同步」。
- **令牌页**：20px 页边距、880px 居中列、`((01)) add token / edit token` 面板（标题条右
  `DPAPI 本机加密`，灰底发丝线输入框 240px 名称 + 弹性 token，说明文字 + 灰键取消 / 橙色
  保存键）；`((02)) saved tokens` 列表（54px 行，当前项机身灰底 + 6pt 橙 LED + `current`，
  非当前项灰键「设为当前」，眼睛 / 编辑 / 删除为 Ghost 图标键）；`((03))` 密文保存说明。
- **设置页**：20px 页边距、880px 居中列；`((1)) preferences` 卡片规格表 5 行（行首 6pt 四色
  编码器圆点蓝 / 绿 / 白（带发丝环）/ 橙 / 蓝循环、13.5 Light 标题 + 12 Light 说明、右侧
  无轨道分段 / 灰色选择器键：皮肤、外观、字号缩放、并发数、外部链接）；`((2)) about` 卡片；
  底部四色刻字 `github fork sync · ST–1 · v0.2.0` + 四色圆点。
- **空态 / 加载态**：264×116 黑色小屏（等宽 `ready` / `loading…` + 图标框或旋转指示器 + 点阵柱）
  + 22 Light 标题 + 13 Light 说明 + 可选灰键动作；`((n))` 分组与规格表复用在令牌 / 设置页。
- **浮层**：对话框 440 / 24 内边距 / 12pt 圆角 / 白底 + 发丝线无投影，头部 36px 图标块
  （蓝 / 橙 / 红浅底）；Toast 360 / 10pt 圆角 / 白底 + 发丝线，语义色只落在一颗 6pt 圆点；
  菜单 / 皮肤下拉 / 表格菜单 10pt 圆角、行 6pt 圆角、悬停机身灰，当前项墨色勾选。

## 4. 移动规范到桌面的映射

| 规范移动屏 | GPUI 桌面映射 |
|---|---|
| boards | 仓库页：型号头巨型 `500` + 状态小屏 + 分段 + 列表（含旋钮读数） |
| detail | 右侧检查器：仓库名 + 状态小屏 + `((n))` 说明 / 规格表 / 链接 + 底部机身条按键 |
| ask | 令牌页：表单卡片与灰键 / 橙键动作；不做 2×2 打击垫（桌面没有 ask 会话） |
| me | 设置页：`((1)) preferences` / `((2)) about` 规格表 + 底部四色刻字；侧栏与页脚承担导航白键 |
| 底部导航 | 左侧机身灰侧栏三颗白面方键（宽度 184/48 与共享布局一致） |

## 5. 非 Teenage 回归保护

所有 Teenage 样式以 `palette.teenage.is_some()` / `MetricLayout::ScreenBoard` /
`PageHeaderStyle::Model` 为界，分支均置于其他皮肤分支之前或独立判断：Default、Nothing、Apple、
Figma、Framework、Feishu（以及并行新增皮肤）继续走各自分支。`ScreenBoard` 与 `Model` 仅由共享
注册表与 GPUI 使用，其他端按原有 `==` 比较回退到通用渲染。

## 6. 验证（2026-12-26）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2`：本轮 Teenage 代码 0 warning
  （同工作区并行开发的 nomos 皮肤有 2 条其自身 warning，不属本轮改动）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui -j 2`：通过（gfs-skin 15 passed、
  GPUI 27 passed，含并行皮肤新增用例）。
- `cargo check --workspace -j 2`：通过（1m50s；仅 `github-fork-sync-dioxus` 既有 dead-code
  warning，与本轮无关）。
- `cargo build -p github-fork-sync-gpui -j 2`：成功。
- fixture 截图（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/teenage-one-<page>-<theme>`，
  `skin: "teenage"`，`--fixture`，1180×760）：
  - `gpui-teenage-repos-light.png` / `gpui-teenage-repos-dark.png`：白铝壳 + 机身灰侧栏白键 +
    `ST–1` 型号头 + 巨型细数字、黑色状态屏（点阵柱 + `forks / latest / pick / behind` 参数条）、
    小写分段 + 橙点（1180 宽详情展开时仍保留文字）、灰表头 44px 行（`((01)) owner` 名称、状态点 +
    旋钮、选中行橙 LED）、检查器黑屏与底部机身条白键 + 橙色方键；暗色同结构反相；
  - `gpui-teenage-tokens-light.png` / `gpui-teenage-tokens-dark.png`：`((01)) add token` 面板、
    灰底输入框、橙色「保存 Token」键、`((02))` 当前 Token 行（机身灰底 + 6pt 橙 LED + `current`）、
    `((03))` 密文说明；
  - `gpui-teenage-settings-light.png` / `gpui-teenage-settings-dark.png`：`((1)) preferences`
    规格表行（四色编码器圆点 + 无轨道分段 / 灰键选择器，皮肤显示 Teenage Engineering）、
    `((2)) about` 与底部四色刻字。
- 未单独验证：鼠标点击切换皮肤与弹层 / 对话框 / Toast / 滚到离群行的橙色旋钮交互截图
  （本机 GPUI 窗口输入注入受限）；由单元测试与各分支代码路径核对。
