# 需求：GPUI IKEA 皮肤（黄价签、吊牌、说明书与购物清单）

受 [IKEA 设计语言](https://stringers.io/brands/md/ikea.md) 启发的移动端设计规范，只借鉴色彩、字体、圆角与排版语言，
不使用 IKEA 的商标、Logo、原业务素材或官方摄影。桌面端以 GPUI 为功能与视觉基准，其他端通过共享注册表自动出现该皮肤。

## 目标

- 在 `gfs-skin` 新增 `ikea` 皮肤包（显示名 IKEA，order 80），提供亮 / 暗色板、形状 / 图形 / 排版令牌与 `IkeaTokens`。
- GPUI 完整落地「官网给骨架、门店给灵魂」的视觉体系：
  - **黄价签（PriceTag）**：满宽 `#FFDB00`、1.5pt 墨框、18px 内边距，每屏唯一一块；巨号落后数（≥ 描述字号 7 倍）+ 0.34 倍单位顶端对齐大写高度（禁止 baselineOffset）；品名大写粗体 + 描述两段式；底部一行汇总。
  - **价格写法**：数字 Verdana Bold，符号 / 单位仅 0.30–0.38 倍且顶部对齐，不用大号 `×`。
  - **吊牌（HangTag）**：详情栏 1.5pt 墨框竖卡，顶部正中穿绳孔（空心圆 + 一小段绳）；图标 + 品名 + 描述 + 价格 + 货号框（Verdana Bold 10.5、真实仓库 ID）；底部两格自提信息框（默认分支 | 最近提交）。
  - **吊牌行（TagRow）**：仓库表 56px 行，左 44px 货架浅灰方底 + 图标，中间大写品名 + owner，右列落后状态与红色「需同步」小字。
  - **装配说明书（Booklet）**：令牌页新增 / 编辑面板 1.5pt 墨框，格子共用 1px 墨线分隔，左上 Verdana Bold 大号步骤号。
  - **购物清单（Notepad）**：令牌列表与设置页为浅蓝横线便签，横线按 56px 行距画在背景里；条目前小圆点（非勾选框）；右下角斜放纯几何小铅笔（浅木三段六棱身 + 削尖木面 + 石墨尖）。
  - **纸卷尺（TapeStrip）**：页面底部 40px 纸卷尺条，上半细黑刻度（每 7 格加长），下半单独一行印应用名，不覆盖刻度；进度线为动作蓝。
  - **按钮 / 分段 / 输入框**：完整胶囊；主按钮动作蓝底白字粗体，次按钮白底 + 1.5pt 墨框，危险红底白字，禁用 40%；分类 chip 选中黑底白字、未选中白底 + 1px 灰框；输入框货架浅灰胶囊、聚焦白底蓝描边。
- 暗色按规范遗留提示做成「仓库自提区」：深灰货架 + 黄色价签保持亮黄底与固定墨色；蓝色在暗底略抬亮。
- 保留其他皮肤（Default / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / reMarkable / Playdate）原分支，不回归。

## 验收标准

- `cargo test -p gfs-skin` 通过：注册表 ID / 顺序、`SkinPref` 归一化、亮暗色板、`IkeaTokens`、`MetricLayout::PriceTag`、`PageHeaderStyle::Headline`。
- `cargo test -p github-fork-sync-gpui` 通过：主题色板映射测试与既有回归。
- `cargo check --workspace`（`-j 2`）通过。
- `cargo fmt --check` 与 `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 无新增告警。
