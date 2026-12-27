# 设计：GPUI reMarkable 启发皮肤（纸、墨、一支荧光笔）

## 1. 分层

```text
crates/gfs-skin/src/skins/remarkable/
  mod.rs        SPEC：id "remarkable"、显示名 "reMarkable"、order 80、remarkable: Some([..])
  tokens.rs     SHAPE / MOTIF（AnnotatedPage · Notebook · Monochrome）/ TYPOGRAPHY（全 Light）
  palette.rs    亮/暗 ResolvedPalette（纸墨灰阶）、ComponentColors、RemarkableTokens

crates/gfs-skin/src/tokens.rs
  REMARKABLE_SKIN_ID、SkinPref 归一化、MetricLayout::AnnotatedPage、PageHeaderStyle::Notebook、
  RemarkableTokens、SkinSpec.remarkable / ResolvedSkin.remarkable

apps/desktop-gpui/src/theme.rs
  RemarkableSkin（Hsla 化 + paper_shadow() = 0 1 0 Ink 6% r0 + 荧光笔渐变色标 alpha）
  header_height() 40 / toolbar_height() 44 / row_height() 52（仅 Remarkable）
  Palette::card() → 原样返回（页面本体印在 Paper 上，模板只画在 Sheet 纸页内）
  table_row_border = clear（行横线自绘）；根视图行高 1.6；表头列缘覆盖色 surface 取 Paper

apps/desktop-gpui/src/ui/remarkable.rs
  serif / serif_cjk / today / note_label / hairline / sheet / ruled_lines / dot_grid
  ink_pressures / ink_polyline（逐段笔压 + 关节圆点）/ ink_underline（手绘下划墨线）
  highlighter_geometry / marked_figure（单多边形 + linear_gradient 0.58→0.82，垫字下）
  circle_geometry / hand_circle（1.1 圈偏心椭圆，不闭合）/ page_thumb（3:4 小纸页，无圈）
  page_thumb_points / folio_cover（经纬交织 + 书脊折痕 + 纸标签）/ paper_mark / state / page_header

apps/desktop-gpui/src/ui/*
  widgets.rs    button（墨实心 / 纸底细框 / 幽灵 / 墨框危险，禁用 40%）、segmented（文字 + 手绘墨线滑动）、
                input_face（Sheet 底 2px 细墨框）、row_icon（裸灰阶线性图标）、chip / section_label /
                kbd（非等宽）、status_symbol（Monochrome）、page_header、empty_state / loading_state
  titlebar.rs   小纸页标记 + 句子式标题 + 纸面搜索框 + 日期与 Token 小字 + caption（关闭无红底）
  nav.rs        44px 墨水 Tab 条目 + 选中文字下手绘墨线 + 凭据入口 + 纸面 Token 下拉
  statusbar.rs  Paper 底 + 上缘发丝线 + 1.5pt 墨色进度线 + 衬线已选读数
  metrics.rs    MetricLayout::AnnotatedPage：点阵纸批注页（Marked Figure + 墨线折线 + 手写圈 + 页码）
  repo_page.rs  24px 页边距、无卡片、文字 Tab 工具栏、详情栏发丝竖分隔
  repo_table.rs 40px 表头 / 52px 行 / Page Row 页缩略图名称列 / 单色状态 / 墨底复选框 / 墨线选中行
  details.rs    页码 No. xx / N、衬线仓库名、30px 横线正文参数纸页、墨色下划线链接、底部三按钮
  tokens_page.rs 横线书写页（标题坐第一条线、输入坐线、右下墨色小圆发送键）+ 斜体编号 Token 列表
  settings_page.rs Folio 布面封面（唯一编织材质）+ 纸标签凭据行 + 52px 参数行 + 关于链接行
  dialogs.rs / toasts.rs / table_menu.rs  纸面薄框浮层、纸接触影、灰阶状态形、墨线当前项
```

## 2. 色板与语义映射（亮 / 暗）

| 语义 | 亮色 | 暗色（夜读暗纸） |
|---|---|---|
| canvas / paper（底 Paper） | `#EEEDE8` | `#22211F` |
| surface1 / sheet（面 Sheet） | `#F7F6F2` | `#2B2A27` |
| surface2（纸色深一档） | `#E6E4DD` | `#353430` |
| ink（墨） | `#1C1C1A` | `#ECEAE2` |
| ink2 / graphite（石墨） | `#77756F` | `#A3A099` |
| ink3（浅石墨） | `#8F8C85` | `#7D7A74` |
| highlighter（荧光笔） | `#EED65C`（alpha 0.58→0.82） | `#EED65C`（alpha 0.30→0.42） |
| dot（点阵 16% / 14%） | `#1C1C1A` α41 | `#ECEAE2` α36 |
| rule（横线 9%） | `#1C1C1A` α23 | `#ECEAE2` α24 |
| hairline（发丝 10%） | `#1C1C1A` α26 | `#ECEAE2` α28 |
| contact（纸影 6% y1 r0） | `#1C1C1A` α15 | `#0E0E0D` α110 |
| folio / weave（Folio 布面） | `#E2E0D8` / Ink 7% | `#2E2D2A` / 墨 6% |
| accent / accent_ink / action / urgent / red | `#1C1C1A`（全墨） | `#ECEAE2`（全暖墨） |
| on_action / on_accent / on_urgent | `#F7F6F2` | `#22211F` |
| ok / warn | `#1C1C1A` / `#77756F` | `#ECEAE2` / `#A3A099` |
| scrim | Ink 25%（α64） | `#121210` α140 |

关键决策：
- **荧光黄绝不进入语义色**：`accent`、`accent_ink`、`action` 都是墨色。这样 Rune / mirui / nsh
  通用渲染出的按钮、链接、选中态全是纸墨灰阶，不会出现「黄底黄字」或「黄字看不清」；
  荧光黄只通过 `RemarkableTokens.highlighter` 传给 GPUI 的 `marked_figure` 一处专用绘制。
- **暗色荧光笔降不透明度**：亮色纸 `#F7F6F2` 上 0.58→0.82 的 `#EED65C` 与墨字对比度 >11:1；
  暗色纸 `#2B2A27` 上若仍用 0.82，浅墨字 `#ECEAE2` 对比度会掉到 2:1，因此暗色笔刷透明度取
  0.30→0.42，叠底后仍是明显的一道黄，但浅墨字对比度 >7:1。
- **为什么 `Palette::card()` 返回原容器**：规范 §3「模板只出现在纸上，不铺满底色」与参考图里大面积
  Paper 底 + 局部 Sheet 纸页一致；表格区、侧栏、检查器本体直接在 Paper 上排布，批注页、横线参数页、
  书写页、Folio 标签与浮层才用 `remarkable::sheet()` 画 Sheet 纸 + 接触影。
- **字体取舍**：规范 §2 拉丁与数字大读数用高对比衬线（New York / Source Serif 替代），本机已装
  `Garamond`（含 Italic，厚薄对比强、旧式数字有手写笔记感）直接用作大读数、编号与页码衬线；
  规范 §2 中文大标题写 PingFang SC Light，而 4 屏参考图中文大标题（「时令」「树册」「黑松」）均为
  衬线宋体——实际落地用系统宋体 `SimSun`（横细竖粗自带 Light 观感，且避免变量字体 legacy 族名 DirectWrite 匹配回退无衬线），渲染字重取 Regular，全界面不出现 Medium 及以上字重，不用等宽字体装饰。

## 3. 笔、圈、荧光笔几何（规范 §3 精确落地）

- **逐段笔压墨线**（`ink_pressures` + `paint_ink_segments`）：
  给定 `n` 个节点（≥2）与确定性种子 `seed`，第 `i` 段宽度
  `w_i = 1.4 + 0.6 * (0.5 + 0.5 * sin(seed*0.7 + i*1.37))`，严格落在 `[1.4, 2.0]` pt 内且逐段起伏；
  每段用 `PathBuilder::stroke(w)` 直线段连接（不平滑曲线、不填充面积色块），并在每个折点与起止点
  画半径 `w/2` 的实心小圆消除 lyon 默认 Butt 线帽的方角，形成圆头圆角；`end_dot = true` 时终点再落
  直径 3.5pt（r=1.75）实心墨点。手绘下划线 `ink_underline` 复用同一笔压引擎，画在 4px 高的 canvas 里，
  节点横坐标均分、纵向带 ±0.45px 的微小抖动，不画终点大墨点（用于 Tab 下划线与侧栏选中标记）。
- **荧光笔涂抹**（`highlighter_geometry` + `marked_figure`）：
  参数 `(text_w, text_h)` 对应读数文字框；字高 `text_h` 的下 40% 高度为 `band_h = text_h * 0.40`
  （桌面 54px 读数配 60px 行盒，`band_h = 24` 略含笔锋余量，视觉正盖数字下半身），多边形四角做
  斜切错位：左上 `(x0, y0 + 2.5)` → 右上 `(x1, y0 - 1.5)` → 右下 `(x1 - 1.2, y1)` → 左下
  `(x0 + 1.0, y1 - 1.8)`，`x0 = 左缘 - 3`、`x1 = 右缘 + 3`（左右出头严格 ≤3pt，两端斜切不齐）。
  渲染时为避免「path 渐变刷兼容性不确定」与任何分段叠色风险，采用 `highlighter_strips` 把这个斜切
  四边形按 x 等分为 **40 个互不重叠的竖条**：每条上下边界严格沿四边形斜边插值（整条落在多边形内部），
  alpha 按 `i / (count - 1)` 从 `hl_alpha_start` 单调插值到 `hl_alpha_end`（相邻步长仅 0.6%，肉眼连续）。
  因为相邻细条在物理上不重叠，永远不会出现 iter2 的「两块色叠加成深色方砖」，也不会出现渐变色块断档。
  在 DOM 层级上画布放在文字**下方**，文字在上层保持纯墨 `ink`，等价于「正片叠底在墨字下面」的效果。
  暗色下笔刷 alpha 取 0.30→0.42（共享色板扩展令牌不变色，GPUI `RemarkableSkin` 按 `dark` 给出两个 alpha），
  保证浅墨字对比度 >7:1。
- **手写圈**（`circle_geometry` + canvas）：
  输入终点墨点 `(dot_x, dot_y)`；椭圆宽 `48`（rx 24）、高 `36`（ry 18），满足 ≥44×32pt；
  圆心 `ccx = dot_x + 4`、`ccy = dot_y - 8`（向右上偏 (+4, −4) 的方向并略加纵向偏移，使墨点落在椭圆
  左下部内部：`((dot_x-ccx)/rx)^2 + ((dot_y-ccy)/ry)^2 ≈ 0.028 + 0.198 < 1`）。
  起笔角 `angle0 = 225°`（屏幕坐标系左上），顺向扫过 `396°`（`1.1 × 360°`）不闭合，终点停在左下偏左，
  与起笔留出可见缺口；用 48 个直线小段拟合椭圆（直线段连接、不平滑曲线），线宽 1.35pt。
  折线最后一段以斜率自然伸进椭圆左下部的墨点，避免规范 §7.5 记录的「水平线横穿圆心读成 ⊖」问题：
  在组装批注折线时，若倒数第二点与终点接近水平，把终点墨点纵向微沉 3px（仍在真实数值比例误差内
  不可感）或将圈左外标注文字放在 `dot_x - rx - 12` 上方，保证标注与墨线净距 ≥8pt。圈左外标注用
  Graphite 12px 小字，放在圈的左侧外面（`right = ccx - rx - 10`）。
- **页缩略图**（`page_thumb` / `page_thumb_points`）：
  3:4（28×38）小 Sheet 页 + 发丝框 + 4 条 Ink 8% 淡横线 + 4 节点墨线小图（线宽 1.0–1.3pt）+
  终点 2pt 墨点；`page_thumb_points(behind, ahead, seed)` 返回 `[f32; 4]` 归一化纵坐标（0=顶 1=底），
  由 `behind`（越大末点越高）、`ahead` 与 `seed` 确定性推出，无随机漂移；**函数签名不接受也不绘制圈**，
  用单元测试锁死「缩略图不画圈」。
- **Folio 封面**（`folio_cover`）：
  封面底层 `bg(folio)`；canvas 先画一组横向细线（间距 3.2px，色 `weave`），再画一组纵向细线
  （间距 3.2px，色 `weave`），两组线交叉叠出布面经纬交织感（两批 path 各只 `build()` 一次，
  几百根线一次 tessellation，开销可忽略）；`left = 14px` 处画 2px 宽书脊折痕（深一档线 + 右侧 1px
  浅纸色受光线）。纸标签用普通 flex 布局浮在封面之上，内容为产品自身名称与凭据行，不含任何第三方品牌。

## 4. 非 Remarkable 回归保护

- 所有 GPUI 分支以 `palette.remarkable.is_some()` 为界，并放在 `nomos` 等其他自定义皮肤分支之后或并列的
  `if` 返回分支里，不改写其他皮肤原有代码路径（公共高度函数 `row_height` / `header_height` /
  `toolbar_height` / `control_height` 只在 Remarkable 命中时返回新值）。
- `MetricLayout::AnnotatedPage` 与 `PageHeaderStyle::Notebook` 新枚举变体仅由共享注册表和 GPUI 使用；
  其他端（nsh / mirui / Rune）只做 `==` / `matches!` 比较，对新变体自然回退通用渲染；`SkinSpec` 与
  `ResolvedSkin` 新增的 `remarkable` 可选字段在其余 8 套 SPEC 中全为 `None`。
- `close_button` 的浅墨悬停条件从 `nomos` 扩为 `nomos || remarkable`（两者 `urgent` 虽非红，但都不希望
  关闭按钮悬停铺深色块）；`tool_button` 的 toggled 态对 Remarkable 只把图标转墨色 + 细墨框，不铺色块。

## 5. 验证记录

验证日期：2026-12-27。

- `gfs-skin` 测试：`cargo test -p gfs-skin --lib -j 2 --offline` 安静窗口全量 **21 passed, 0 failed**
  （含 `remarkable_skin_matches_the_paper_ink_highlighter_baseline`、注册表顺序与大小写归一化断言）。
- GPUI 单元测试：安静窗口 `cargo test -p github-fork-sync-gpui --lib -j 2 --offline` **43 passed, 0 failed**
  （含 `remarkable_skin_maps_paper_ink_and_highlighter_tokens`、
  `remarkable_buttons_use_paper_and_ink_without_highlighter_text` 与 7 项笔压 / 荧光笔出头与切片零重叠 /
  手写圈偏心 / 页缩略图无圈 / 折线边界 / 圈左外标注净距 ≥8pt 测试）。
  另用工具链原生 `rustc --test` 直接从 `remarkable.rs` 抽取纯几何函数独立编译运行，7/7 通过。
- `clippy`：我们的全部代码在 `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 下
  **0 错误、0 警告**；包内剩余 clippy warning 均落在并行 Playdate / Amie 分支的行上，无一属于本皮肤。
- 格式：我们改动的 21 个 `.rs` 文件用工具链 `rustfmt --check --edition 2024` 检查全部通过。
- 下游兼容：`cargo check -p github-fork-sync-rune -p github-fork-sync-mirui -p multi-nsh -j 2 --offline`
  **exit=0 通过**，证明 `SkinSpec` / `ResolvedSkin` 新字段与 `MetricLayout` / `PageHeaderStyle` 新变体
  对 Rune / mirui / nsh 无破坏。
- 构建与生产代码检查：`cargo build -p github-fork-sync-gpui -j 2 --offline` 成功；
  最终源码快照 `cargo check -p github-fork-sync-gpui --lib -j 2 --offline` **exit=0**。
- fixture 截图（`/.screenshots/`，隔离 `GFS_CONFIG_DIR`、1180×760 客户区，逐张人工目视核对）：
  - `gpui-remarkable-repos-light.png` / `gpui-remarkable-repos-dark.png`：宋体衬线页名 `仓库`、点阵批注纸
    （`119` 下半身荧光笔左右精确出头 3pt、逐段笔压墨线、偏心手写圈与净距标注 `末笔落后 5 次`、页码 `1 / 10`）、
    分类文字 Tab 手绘墨线下划线、Page Row 3:4 页缩略图（不画圈）、空心方框墨勾、单色状态、
    `No. 01 / 416` 与横线正文 5 行坐线上、墨色实心同步按钮；暗色荧光笔 0.33→0.46 alpha 下浅墨字清晰；
    每屏荧光笔严格 1 处且只在批注页；
  - `gpui-remarkable-tokens-light.png` / `gpui-remarkable-tokens-dark.png`：横线书写纸标题坐第一条线、
    无外框输入行坐线、右下角墨色（暗色反相）小圆发送键、Garamond Italic `01` 编号与「当前」小墨线、
    无重复底线、页脚紧跟列表（0 处荧光笔）；
  - `gpui-remarkable-settings-light.png` / `gpui-remarkable-settings-dark.png`：Folio 经纬编织封面与书脊折痕、
    纸标签 Garamond Italic `Fork Sync` 与唯一凭据行、皮肤选择器显示并选中 `reMarkable`（从隔离
    `settings.json` 的 `"skin": "remarkable"` 正常加载，验证持久化读取）、52px 参数行与墨线下划线、
    紧跟列表的关于页脚与墨色下划线链接（0 处荧光笔）；
  - `gpui-remarkable-empty-repos-light.png`：无 Token 场景，批注页画真实零基线与手写圈、标注 `平稳，无落后`
    不压线，纸页空态与墨色 `添加 Token` 主按钮。
- 并行工作区与提交说明：本轮工作区同时有多个 IDE 代理并行新增其他皮肤（IKEA / Playdate / Amie / Monzo 等），
  其中 IKEA 代理在 `12a6de7` 提交中主动同步提交了本皮肤 09:46 前的代码与 PRD；本代理自身未执行任何
  `git add` / `git commit` / `git push`。并行代理在共享文件上的中途写入与共享缓存 `build.gc` 曾导致部分
  全量检查在中间时刻报他人文件的临时错误，已通过 `CARGO_BUILD_GC_ENABLED=false`、精确锚点合并与安静窗口
  复测隔离验证。另外，为解除链接出 exe 的阻塞，给 Playdate 分支 `settings_page.rs` 的 `.child(token_name)`
  加过一处行为等价的 `.to_owned()`（修复其 `&str` 借用触发 E0521）。
