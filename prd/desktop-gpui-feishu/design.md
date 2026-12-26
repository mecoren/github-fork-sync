# 设计：GPUI Feishu 皮肤（清透青蓝协同文档）

## 1. 分层

```text
crates/gfs-skin/src/skins/feishu/
  mod.rs        SPEC：id "feishu"、显示名 "Feishu"、order 50、feishu: Some([..])
  tokens.rs     SHAPE / MOTIF（DocCards · Document）/ TYPOGRAPHY（Semibold）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、FeishuTokens

crates/gfs-skin/src/tokens.rs
  FEISHU_SKIN_ID、SkinPref 归一化、MetricLayout::DocCards、PageHeaderStyle::Document、
  FeishuTokens、SkinSpec.feishu / ResolvedSkin.feishu

apps/desktop-gpui/src/theme.rs
  FeishuSkin（Hsla 化）：primary / teal / teal_ink / indigo / ai_lilac / blue_wash /
  blue_tint / wathet / teal_wash / orange_wash / orange_ink / purple_wash / purple_ink /
  red_wash / red_ink / card_border / line_soft / aura_* / card_shadow / float_shadow
  card_shadow()（0 1 2）、float_shadow()（0 8 24）
  header_height() 40 / toolbar_height() 48 / row_height() 44（仅 Feishu）
  Palette::card() → 白纸 + 1px #E4E6EA + 圆角 12 + 轻影

apps/desktop-gpui/src/ui/* 与 app.rs
  app.rs        根视图叠加 feishu_aura 晨雾光晕层
  widgets.rs    按钮（圆角 8；主=主蓝实心、次=白底主蓝描边、选中=B50）、underline 分段、
                34px 白底主蓝焦点输入框、软标签 / 状态标签 / @提及 / 高亮块 / 彩色图标块、
                feishu_aura / feishu_cover_aura（多圈同心圆模拟径向光晕）、feishu_brand_bar、
                文档头（Document）、浅蓝图标块空态 / 加载态
  titlebar.rs   白纸标题栏 + 主蓝品牌块 + Token 蓝标签 + 搜索框 + 系统 caption
  nav.rs        透出光晕侧栏（选中白纸卡片）、白纸 Token 入口与下拉
  statusbar.rs  白纸页脚 + 青点 + 2px 进度轨 + 三段色条签名
  metrics.rs    MetricLayout::DocCards：四张 24pt 仪表盘指标卡
  repo_page.rs  18px 页边距、今日概览 Callout、放宽视图标签阈值
  repo_table.rs 40px 表头（激活列主蓝）、44px 行（line-soft 行线）、彩色图标块 + @提及、
                浅底深字状态标签、选中行 B50 + 2pt 主蓝竖线
  details.rs    封面压边检查器、引用块、Callout、两列字段网格、链接行、蓝描边/主按钮
  tokens_page.rs / settings_page.rs  880px 居中列、消息卡片头、当前令牌行、彩色图标行
  dialogs.rs / toasts.rs / table_menu.rs  白纸浮层 + 轻投影、主蓝/红标签图标与勾选
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色 |
|---|---|---|
| canvas | `#F7F9FC` | `#0F1216` |
| surface1（白纸） | `#FFFFFF` | `#171B21` |
| surface2（控件/轨道） | `#F0F2F5` | `#1E242C` |
| hairline / hairline_strong | `#DEE0E3` / `#C9CDD4` | `#2A3038` / `#3C4551` |
| ink / ink2 / ink3 | `#1F2329` / `#646A73` / `#8F959E` | `#EDEFF2` / `#A6AFBA` / `#6F7A86` |
| accent / accent_ink | `#3370FF` / `#3370FF` | `#3370FF` / `#6E9BFF` |
| action / on_action / hover / active | `#3370FF` / `#FFFFFF` / `#4E83FD` / `#285ACC` | 同左 |
| ok / warn / urgent | `#00A28E` / `#DE7802` / `#F54A45` | `#2FD6B8` / `#F0A44B` / `#FF6B66` |
| feishu.primary / teal / teal_ink / indigo / ai_lilac | `#3370FF` / `#00D6B9` / `#00A28E` / `#133C9A` / `#8E6CFF` | `#4E83FD` / `#00D6B9` / `#2FD6B8` / `#A9BEFF` / `#A88BFF` |
| blue_wash / blue_tint / wathet / teal_wash | `#F0F4FF` / `#E1EAFF` / `#EBF1FF` / `#D9F5F0` | `#16233F` / `#1B2E57` / `#182842` / `#12352F` |
| orange_wash / orange_ink | `#FFF1E5` / `#DE7802` | `#3B2A17` / `#F0A44B` |
| purple_wash / purple_ink | `#F2EDFF` / `#7F3BF5` | `#2A2145` / `#B394FF` |
| red_wash / red_ink | `#FFECE8` / `#D83931` | `#3A2020` / `#FF8A84` |
| card_border / line_soft | `#E4E6EA` / `#EFF0F1` | `#2A3038` / `#222830` |
| aura blue / teal / lilac | `#3370FF` 18% / `#00D6B9` 22% / `#8E6CFF` 14% | 22% / 16% / 17% |
| card_shadow / float_shadow | `rgba(31,35,41,.06)` / `rgba(31,35,41,.14)` | `rgba(0,0,0,.35)` / `rgba(0,0,0,.55)` |

- 组件令牌：分段轨透明（GPUI 自绘下划线标签；其他端通用分段为 `#F0F2F5` 轨道 + 白键 +
  主蓝字）；输入框白底 + `#DEE0E3` 描边、聚焦主蓝描边 + 2px 16% 浅蓝焦点环；侧栏选中
  `#F0F4FF`；菜单 / Toast 白底 + `#E4E6EA` 描边；暗色同结构反相。

## 3. 组件映射

- **晨雾光晕**：`widgets::feishu_aura` 放在根视图 `.absolute()` 层（高 420px、`overflow_hidden`），
  三团光晕的圆心与半径按容器宽度比例计算（0.46 / 0.38 / 0.30 × 宽度），由 24 圈低透明度
  同心圆叠加模拟高斯模糊，中心累计透明度等于令牌 alpha、边缘衰减到 0；光晕永不参与布局。
  检查器封面 `feishu_cover_aura` 用 `blue_wash → teal_wash` 135° 斜向渐变 + 同款光晕，硬边结束。
- **文档头**：面包屑 `GitHub Fork 同步 > 仓库`（12 N500）→ 36px 主蓝圆角 10 图标（白字）+
  26 Semibold 标题 + 13 元信息行与 `共 N 项` 蓝标签；操作按钮右对齐。
- **高亮块 Callout**：B50 底、圆角 8、左侧 16px 主蓝线性图标（Lightbulb / Info）+ 13 正文；
  用于仓库页今日概览、检查器状态详情与令牌页加密说明。
- **仪表盘指标卡**：`MetricLayout::DocCards`，高 104，四张白纸卡片（圆角 10、1px
  card_border、轻影、10px 间距）：22px 彩色图标块 + 12 Medium 字段名，24 Semibold 数字
  （落后上游用深靛）+ 12 ink3 注释。
- **视图标签栏**：`segmented` 的 Feishu 分支：无轨道底、选项 32px 高（轨道 34）、圆角 6
  悬停 B50、选中主蓝 Medium + 底部 2pt 主蓝下划线（保留滑动动画）；表格宽度阈值 +160，
  详情栏展开时仍保留文字标签。
- **多维表列表**：表头 40px（12 Medium 列名，激活列主蓝 + 箭头）；行高 44px、`line_soft`
  0.5pt 行线、无竖线无斑马纹；名称列 28px 彩色图标块（按仓库 ID 取蓝/青/橙/紫/靛浅底深字）
  + 14 Medium 名称 + 20px `@owner` B100 胶囊；状态列 22px 浅底深字标签（落后橙 / 领先蓝 /
  最新青 / 异常红 / 未检查中性，带 5px 同色圆点）；选中行 B50 底 + 上下留 9px 的 2pt 主蓝
  竖线 + 实心主蓝图块；主页链接主蓝 12.5。
- **检查器**：白纸卡片 + 64px 封面；图标 38px + 3pt 白环压封面下沿 50%（外扩 6px 环，轻影）；
  18 Semibold 全名；@提及 + 状态标签 + 公开（青）/ 私有（橙）标签；引用块描述（左 2pt
  `#DEE0E3` 竖线、13 文本）；正文滚动区：状态详情 Callout、`字段` 两列网格（默认分支 /
  语言 / Stars / 最近提交，12 ink3 字段名 + 13 Medium 值）、`链接` 30px 横线行（上游 / 本项目 /
  主页，12.5 主蓝链接）；底部三枚等宽按钮（打开 / 检查蓝描边，同步主蓝实心）。
- **按钮**：统一 `control_height 34`、圆角 8、13 Medium、内边距 14、禁用态 40%；`Primary` =
  主蓝实心白字（悬停 `#4E83FD` / 按下 `#285ACC`）；`Secondary` = 白底 + 1px 主蓝描边 + 主蓝字
  （悬停 B50）；`Select` = B50 底主蓝字；`Ghost` 透明（悬停 B50 + 主蓝字）；`Danger` = 红实心。
- **输入框**：34px、圆角 8、白底 + `#DEE0E3` 描边，悬停 `#C9CDD4`，聚焦主蓝描边 + 2px
  16% 浅蓝焦点环；占位 13 ink3。
- **令牌页**：消息卡片头 40px wathet 浅蓝底（主蓝 KeyRound 图标 + 12 Medium `TOKEN · 新增凭据`
  + 右侧 `DPAPI 本机加密`）；已保存列表 52px 行，当前项 B50 底 + 2pt 主蓝竖线 + 实心主蓝图块
  + 青色「当前」标签，非当前项蓝描边「设为当前」；底部 B50 说明 Callout。
- **设置页**：分组标题 13 Medium ink2 + 白纸卡片；行 32px 彩色图标块（蓝/青/橙/紫/靛）+ 14
  Medium 标题 + 12 说明 + 右侧下划线分段 / 蓝描边选择器；关于卡片 40px 主蓝图块 + `v0.2.0`
  蓝标签 + 蓝描边文档按钮；页脚三段色条 + 版本 12 ink3。
- **浮层**：对话框 440 宽 / 24 内边距 / 圆角 12 / 白纸 + card_border + `float_shadow`，头部
  36px 蓝/红浅底图标块 + 18 Semibold 标题；Toast 360 / 圆角 10 / 白纸 + `float_shadow`，
  图标主蓝 / 青深 / 红；菜单 / Token 下拉 白纸 + 圆角 10 + `float_shadow`，行圆角 6、悬停 B50、
  当前项主蓝勾选。
- **空态 / 加载态**：64px 浅蓝圆角 18 图标块（B100 描边）+ 16 Medium 标题 + 13 说明；加载中
  块内为主蓝旋转指示器。

## 4. 非 Feishu 回归保护

所有 Feishu 样式以 `palette.feishu.is_some()` / `MetricLayout::DocCards` /
`PageHeaderStyle::Document` 为界：Default、Nothing、Apple、Figma、Framework 继续走原分支
（Feishu 分支均置于 framework / figma 分支之前，不影响其匹配）；新增的 `DocCards` 与
`Document` 仅由共享注册表与 GPUI 使用，其他端按原有 `==` 比较回退到通用渲染。

## 5. 验证（2026-12-26）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2`：0 warning。
- `cargo test -p gfs-skin -p github-fork-sync-gpui -j 2`：gfs-skin 13 passed、GPUI 22 passed
  （新增 `feishu_skin_matches_the_morning_mist_document_baseline`、
  `feishu_skin_maps_morning_mist_and_tag_tokens` 与 Feishu 按钮圆角 / 控件高度断言）。
- `cargo check --workspace -j 2`：通过（2m04s；`github-fork-sync-dioxus` 的既有 dead-code
  warning 与本轮无关）。
- `cargo build -p github-fork-sync-gpui -j 2`：成功。
- fixture 截图（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/feishu-one-<page>-<theme>`，
  `skin: "feishu"`，`--fixture`，1180×760）：
  - `gpui-feishu-repos-light.png` / `gpui-feishu-repos-dark.png`：晨雾光晕与侧栏选中白纸卡片、
    文档头（面包屑 + 主蓝图标 + 26 Semibold 标题 + `共 500 项` 标签）、B50 今日概览 Callout、
    四张 24pt 指标卡（落后上游深靛数字）、视图下划线标签（Fork / 全部与五个状态标签均显示
    文字）、44px 多维表式行（彩色图标块 + `@owner` 胶囊 + 浅底深字状态标签 + 选中行 B50 /
    2pt 主蓝竖线）、封面压边检查器（64px 清透青蓝封面、3pt 白环图标、引用块、两列字段网格与
    可见的上游链接行）、蓝描边次按钮与主蓝实心主按钮；暗色同结构反相；
  - `gpui-feishu-tokens-light.png` / `gpui-feishu-tokens-dark.png`：wathet 卡片头消息卡片、
    白底输入框、当前令牌 B50 行 + 2pt 主蓝竖线 + 青色「当前」标签、B50 加密说明 Callout；
  - `gpui-feishu-settings-light.png` / `gpui-feishu-settings-dark.png`：彩色图标块分组行、
    下划线分段、蓝描边皮肤选择器（当前显示 Feishu）、关于卡片与三段色条签名。
- 未单独验证：鼠标点击切换皮肤与弹层 / 对话框 / Toast 交互截图（本机 GPUI 窗口输入注入
  受限）；由单元测试与各分支代码路径核对。
