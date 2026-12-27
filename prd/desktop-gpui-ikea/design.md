# 设计：GPUI IKEA 皮肤（黄价签、吊牌、说明书与购物清单）

只借鉴 IKEA 设计语言的色彩、字体、圆角与排版语言，不使用 IKEA 的商标、Logo、插画角色、官方摄影或任何业务素材；
界面文案、图标与数据均来自本应用自身。

## 1. 分层

```text
crates/gfs-skin/src/skins/ikea/
  mod.rs        SPEC：id "ikea"、显示名 "IKEA"、order 80、ikea: Some([..])
  tokens.rs     SHAPE（直角物件 / 999 胶囊）/ MOTIF（PriceTag · Headline）/ TYPOGRAPHY（Bold）
  palette.rs    亮 / 暗 ResolvedPalette、ComponentColors、IkeaTokens

crates/gfs-skin/src/tokens.rs
  IKEA_SKIN_ID、SkinPref 归一化、MetricLayout::PriceTag、PageHeaderStyle::Headline、IkeaTokens、
  SkinSpec.ikea / ResolvedSkin.ikea

apps/desktop-gpui/src/theme.rs
  IkeaSkin（Hsla 化）：ink / shelf / line / rule / blue / yellow / on_yellow / new / pencil_*
  header_height() 40 / toolbar_height() 48 / row_height() 56（仅 IKEA）
  Palette::card() → 直角白纸 + 2px 墨框（近似 1.5pt），无投影、无渐变

apps/desktop-gpui/src/ui/ikea.rs
  numeric（Verdana）/ today / frame / sku / sku_text / tag_hole / price / page_header /
  ruled_lines / tape_ticks / pencil / state

apps/desktop-gpui/src/ui/*
  widgets.rs   按钮（胶囊：主蓝底白字粗体、次白底墨框、幽灵、危险红底）、分类 chip 分段、
              输入框（货架浅灰胶囊，聚焦白底蓝描边）、chip、小标题、键帽、大标题、空态
  titlebar.rs  白纸标题条 + 下缘墨线；小吊牌标记 + Verdana Bold 品牌名；货架灰胶囊搜索框；
               Token 状态细框胶囊 + 日期；caption 关闭只做墨色悬停
  nav.rs       白纸侧栏 + 浅灰竖线；40px 条目，选中货架浅灰底 + 3px 动作蓝短针 + 粗体墨字；
               Token 细框小牌与 1.5pt 墨框下拉
  statusbar.rs 纸卷尺条：上半刻度、下半应用名 + Token / 仓库 / 进度（蓝细线）
  metrics.rs   MetricLayout::PriceTag：黄价签（最大落后仓库、巨号落后数 + 单位顶部对齐）
  repo_page.rs 16px 页边距、分类 chip 筛选栏、重置货架间距
  repo_table.rs 40px 货架牌表头 / 56px 吊牌行 / 44px 货架灰图标方底 / 大写粗体品名 /
               直角 1.5pt 复选框 / 选中行货架底 + 3px 蓝针 / 状态列红色「需同步」
  details.rs   吊牌：墨框竖卡 + 穿绳孔 + 图标 / 品名 / 描述 / 62px 落后数 / 货号框（GH-<id>）/
               两格自提框 + 共用 1px 灰线参数表与链接 + 三枚胶囊按钮
  tokens_page.rs 说明书式新增面板（大号步骤号 + 共用墨线格子）+ 购物清单便签列表（浅蓝横线、
               小圆点、右下小铅笔）+ 蓝「当前」胶囊
  settings_page.rs 购物清单式 56px 设置行（圆点 + 粗体标题 + 蓝/墨胶囊选择器）+ 关于墨框卡
  dialogs.rs / toasts.rs / table_menu.rs 白纸直角墨框浮层、无投影、危险红点 / 红胶囊、当前项蓝勾
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色（仓库自提区） |
|---|---|---|
| canvas（paper） | `#FFFFFF` | `#1A1917` |
| surface1 | `#FFFFFF` | `#242320` |
| surface2（shelf） | `#F5F5F5` | `#2E2C28` |
| hairline（line） | `#DFDFDF` | `#3D3A34` |
| hairline_strong（ink 框线） | `#111111` | `#F2EFE6` |
| ink | `#111111` | `#F2EFE6` |
| ink2 | `#484848` | `#BCB7AA` |
| ink3 | `#767676` | `#8C877B` |
| accent / accent_ink（blue） | `#0058A3` | `#4C9AD6` / `#6FB2E4` |
| action / on_action | `#0058A3` / `#FFFFFF` | `#0058A3` / `#FFFFFF` |
| red / urgent / new | `#CC0008` | `#FF5F55` |
| yellow / on_yellow | `#FFDB00` / `#111111` | `#FFDB00` / `#111111` |
| rule（便签横线） | `#C9D7E6` | `#3C4A59` |
| pencil_wood / tip / lead | `#E8C48A` / `#F2D9A8` / `#3A3A3A` | `#C9A66B` / `#D9BC86` / `#CFCBC0` |

- 禁止蓝底黄字大色块；黄只做价签底，蓝只做按钮 / 链接 / 数据高亮，红只写「需同步 / 已归档」小字与状态符号。
- 组件令牌：分类 chip 选中黑底白字、未选中白底灰框；输入框浅灰胶囊、聚焦白底蓝描边；侧栏选中浅灰底 + 蓝针；
  菜单白纸墨框、项悬停浅灰；阴影关闭（`flat = true`）。

## 3. 关键实现口径

- **价格写法**：`ikea::price` 数字 Verdana Bold、line-height 0.84；单位字号 0.34×，容器 `items_start` +
  `padding-top = 0.26 × (大字号 − 小字号)` 近似 `(A₁ − C₁) − (A₂ − C₂)` 顶端对齐大写高度，不使用 baselineOffset。
- **便签横线**：`ikea::ruled_lines` 用 canvas 按 56px 行距绘制，作为绝对定位背景；内容以 56px 行高对齐横线，
  小铅笔 `ikea::pencil` 以 canvas 填充多边形绘制三段木身 + 削尖面 + 石墨尖，斜放在右下。
- **卷尺条**：`ikea::tape_ticks` 只画顶部 10px 间距刻度（每 7 格加长）；应用名与摘要放在下方独立一行，不压刻度。
- **1.5pt 墨框**：GPUI 以 `border_2()` 近似物件外框，分隔线用 1px `line`；按钮 / 复选框用 `border(px(1.5))`。

## 4. 非 IKEA 回归保护

所有 IKEA 样式以 `palette.ikea.is_some()` / `MetricLayout::PriceTag` / `PageHeaderStyle::Headline` 为界，且分支置于
其他皮肤分支之前或并列条件中；新增枚举变体仅由共享注册表与 GPUI 使用，其他端按 `==` / `matches!` 比较回退通用渲染。

## 5. 验证

- `cargo test -p gfs-skin` 通过（含新增 IKEA 注册表 / 色板 / 令牌断言）。
- `cargo test -p github-fork-sync-gpui` 通过（含 `ikea_skin_maps_price_tag_and_notepad_tokens`）。
- `cargo check --workspace -j 2`、`cargo fmt --check`、`cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2`。
