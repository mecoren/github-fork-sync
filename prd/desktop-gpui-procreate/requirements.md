# 需求：GPUI 新增 Procreate 启发皮肤（炭灰工具层 / 更深画布 / 压感笔触）

> 设计规范来源：受 Procreate 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/procreate.md`，Procreate-v2 · 画布 v3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/procreate.jpg`）。
> 参考图实际为香氛主题稿，用其暗色炭灰卡片、蓝色选中、圆角面板与视觉密度校准比例；
> 组件结构与文案口径以 DESIGN.md §0–§9 为准。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Procreate 的商标、Logo 或原业务素材**；
> 界面图标全部使用 GPUI Kit 内置通用 Lucide 图标，不附带任何商业字体文件。

## 1. 背景

共享 `gfs-skin` 已有 Default / Nothing / Apple / Figma / Framework / Feishu /
Teenage Engineering / Nomos / IKEA / reMarkable / Playdate / Amie / Monzo 等皮肤。
本轮把「工具退后、画布向前」的画画工作台气质——一圈压低的炭灰工具，正中一块更深黑画布，
每个仓库的 14 天曲线是一笔带颗粒的压感笔触——沉淀为共享 `procreate` 皮肤，并在 GPUI 端按
桌面习惯完整落地（左侧工具导航 + 图库列表 + 右侧检查器），功能、快捷键与信息架构仍以 GPUI 为基准。

## 2. 目标

1. `crates/gfs-skin` 新增 `procreate` 皮肤包（存储 ID `procreate`，显示名 `Procreate`，排序 120，
   追加在 `SKINS` 末尾不改变既有皮肤下标）：
   - 暗色严格对齐规范色彩表：画布 `void #050506`、页面底 `bg #0E0E10`、
     工具层 `chrome #1C1C1E`、浮出面板 `panel #2A2A2D`、主文字 `ink #F2F2F2`、
     次级 `ink2 #9A9A9F`、未选中图标 / 轨道 `ink3 #5A5A5F`、
     发丝线 `hair #FFFFFF 8%`、选中 / 当前颜色 / 主按钮蓝 `blue #2F7BF5`；
   - 亮色按「白昼工作台」映射：底 `#E8E8EC`、工具层 `#F2F2F4`、面板 `#FFFFFF`、墨字 `#141416`；
     **画布 `void` 亮暗恒为 `#050506`（画布永远比周围更黑，绝不出现白纸画布）**，
     选中蓝、白色笔触与网格线保持与暗色一致；
   - 形状：浮出面板 / 菜单 / 表格 / Toast 圆角 13，画布圆角 6（由 GPUI 画布原语固定），
     按钮 / 输入框 / 分段 / 行图标 8，芯片 6，复选框 4，指标带 252，`flat = true`；
   - 图形：新增 `MetricLayout::BrushBoard`（绘图板 + 压感笔触 + 侧栏刻度）、
     `PageHeaderStyle::Gallery`（图库页头）；状态语义保留小面积色点，空态用深色小画布图标，
     数字使用 tabular 系统字；
   - 排版：页标题 22 Semibold、详情名 28 Bold、空态 16 Semibold、对话框 15 Semibold；
     面板小标题 15 Semibold 居中；正文行 15、元信息 12；**不使用等宽字体**；
     大字只给 28pt 详情名与倍数数字；
   - 新增 `ProcreateTokens`：void / bg / chrome / panel / ink / ink2 / ink3 / hair / blue /
     on_blue / grid / canvas_line / canvas_ink2 / row_selected / row_hover / scale_track /
     stroke / dock / knob_core / float_shadow；
   - `SkinPref::new` 对 `"Procreate"` 等大小写与空白变体归一化为 `"procreate"`；
     其他皮肤 SPEC 的 `procreate` 字段显式为 `None`。
2. GPUI `theme.rs` 映射色板与组件令牌，新增 `ProcreateSkin`（`float_shadow()` 为 13pt 浮层柔影）；
   `row_height` 56、`header_height` 36、`toolbar_height` 44；
   `Palette::card()` 返回 13 圆角 + 发丝线 + 面板灰（无投影，投影只给浮层）；
   表格行分隔 / 悬停交给自绘行，禁用表格默认直角 focus 描边。
3. GPUI 新增 `ui/procreate.rs` 视觉原语与压感笔触引擎（规范 §4）：
   - **笔压半径** `pressure_radius`：√ 尺度、低值保底为最大直径的 25%；
   - **笔触引擎** `stroke_dabs`：沿 Catmull-Rom 曲线盖圆形笔印（dab），间距 = 直径 × 0.12
     （至少 0.6pt），起笔前 8% 由 0 渐出，收笔最后 6% 收尖到 20%，
     每印透明度 0.10–0.42 抖动、直径 ±12% 抖动、沿法线 ±18% 直径随机偏移，
     固定 xorshift32 种子保证同一仓库每次画出同一笔；结尾不加圆点 / 箭头 / 坐标轴；
   - 画布 `canvas_surface`（`void` 底、6pt 圆角、白 8% 细边、裁切）、
     空画布绘图参考线 `drawing_grid`（24pt 方格、`hair` 色，仅空画布出现）、
     文字层变换框 `transform_box`（1pt 蓝框 + 四角白芯蓝边小圆钮，只用在当前文字层）、
     当前颜色圆点（22pt、白描边 1.5、蓝芯）、
     侧栏刻度 `scale_ruler`（与画布等高的竖轨、轨顶 / 轨底标最大 / 起始值、方钮按 √ 高度停靠）、
     图层缩略图 `layer_thumb`（44×34 小黑画布：笔触片段 / 图标 / `Aa` / 纯色）、
     图层行 `layer_row`、应用图标块 `app_tile`（8 圆角深色小画布）、
     笔刷预览 `brush_preview`、图库页头 `page_header`、浮出面板头 `panel_title` 与空态 / 加载态。
4. GPUI 各页面按 Procreate 语言渲染（仅 `procreate` 皮肤生效）：
   - **外壳**：48 标题栏（共享 `TITLEBAR_HEIGHT`，`chrome`、下缘发丝线；左侧 26pt 深色图库图标 +「图库 / Fork 同步」，
     仓库页中间居中搜索框，右侧 Token 胶囊 + 22pt 当前颜色圆点 + 系统 caption），
     184/48 侧栏（`bg`、三导航项，选中项整行蓝底白字），状态栏（安静摘要 + 细进度条 + 键位提示），
     浮出 Token 下拉（13 圆角面板灰 + 居中标题「当前 Token」+ 行间发丝线 + 当前项蓝底），
     Toast（13 圆角面板灰 + 柔影 + 蓝 / 纸白 / 红小色点）；
   - **仓库页（boards → 图库）**：图库页头（眉标「图库 · 仓库」+ 今天日期 + 22 Semibold「仓库图库」
     + 计数 + 一句口径 + 动作组）→ **绘图板**（左 42pt 与画布等高的侧栏刻度 + 170px 黑画布上的蓝色压感笔触，
     左上角 ×N 与「当前仓库 · 末点为笔尖」，下方仅保留 why 一句；右 338px 三行笔刷库：
     应用图标块 + 名称 / `ahead → behind` + 白色笔触预览 + ×落后数，当前行整行蓝底白字）→
     13 圆角工具层面板（分段工具栏：Fork / 全部 + 全部 / 落后 / 领先 / 最新 / 异常，选中蓝字 +
     2pt 蓝下划线；右侧详情开关）→ 组头「图库 · 当前列表 N 个仓库 / 合计落后 X 次」→
     56px 图库行表格（34px 深色图标块 + 15 名称 / 12 owner、状态列 20 Semibold 落后数与
     `ahead → behind`、16px 4 圆角复选框；选中行整行蓝底白字；保留排序、列宽、拖拽、
     右键菜单与详情开关）；
   - **详情栏（detail → 画布模式）**：40px 顶栏（`画布 · 仓库详情` + 收起按钮）→ 滚动内容：
     侧栏刻度 + 192px 黑画布（蓝色压感笔触 + 左上 ×N）→ 28 Bold 仓库名 + ×N + owner / 分支 /
     状态小色点 → 图层面板（15 Semibold「图层」+ 4 行图层行：为什么落后 / 这是什么 / 来源 /
     更新与属性，首行整行蓝底 + 44×34 黑缩略图 + 右侧编号与勾选框）→ 浮出面板式检查器
     （为什么落后 / 这是什么 / 来源 / 更新与属性四段，保留上游链接与全部字段）→
     底部动作组（打开 / 检查 / 同步此仓库，保留 `details-*` id、右键浏览器菜单与拖拽把手）；
   - **令牌页（ask → 黑画布 + 变换框标题层 + 画布内文字层输入）**：图库页头「画布 · 令牌 / 令牌」→
     320px（编辑态 356px）黑画布：左上「新画布 · TOKEN / 当前：…」、套着 1pt 蓝框与四角白芯圆钮的
     28 Bold 标题文字层与副文、底部 1px 分隔线上是画布内文字层输入（名称 190px + Token 弹性 +
     40px 圆形发送键；未输入时发送键为 `ink3` 灰、就绪后才转蓝；聚焦输入框下方 2pt 蓝线与
     左侧 2pt 蓝光标；编辑态提供取消编辑）→「已保存的令牌 · N」面板（居中标题 + 圆角行列表：
     44×34 小黑画布缩略图 + 15 名称 / 12 掩码、当前项整行蓝底 +「当前」胶囊、非当前项「使用」、
     显示 / 隐藏 / 编辑 / 删除动作；空态为铺参考线的 150px 黑画布）→ 密文保存说明页脚；
   - **设置页（me → 空画布 + 偏好设置 + 紧贴页脚）**：880px 居中列：184px 铺 24pt 参考线的空画布
     （顶部「我的画布 · 设置 · 日期」，中央凭据状态 + **全页唯一蓝色实心按钮**
     「管理 Token / 添加 Token」）→ 13 圆角「偏好设置」浮出面板（居中标题 + 发丝线分隔：
     皮肤 / 外观 / 字号缩放 / 并发数 / 外部链接，复用既有全部真实业务选择器）→
     13 圆角「关于」面板（34px 深色图标块 + 版本 + 打开文档）→ 紧贴页脚的设计语言声明；
   - **浮层**：对话框 = 面板灰 + 13 圆角 + 发丝线 + 柔影 + 顶部居中小标题；
     菜单当前项 / 勾选蓝、悬停浅灰；输入框 = 34px、8 圆角、最深黑画布底 + 发丝线、聚焦换蓝细边；
     按钮 = 34px、8 圆角、主 / 选中蓝底白字、次 / 幽灵 / 危险、禁用态 40%。
5. 桌面端适配：规范为移动端 4 屏（boards / detail / ask / me）；桌面端以左侧工具导航替代底部
   工具组 dock（标题栏 22pt 颜色圆点保留「当前颜色」语义），以内联表格 + 右侧检查器替代
   移动端列表与全屏详情；侧栏刻度在桌面绘图板中作为独立左槽，与画布共用 √ 高度口径。
6. 其他端：Rune / mirui / nsh 等通过 `gfs_skin::skins()` 自动出现 Procreate 选项，
   只按共享色板、圆角与排版通用渲染；本轮不修改其他 UI 端代码。
7. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（本轮代码 0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui` 通过，含：
  - `gfs-skin`：`procreate_skin_matches_the_canvas_stroke_baseline`（注册顺序、名称、
    亮暗色板、`ProcreateTokens`、`BrushBoard` / `Gallery`、形状 / 排版、其他皮肤 `procreate` 为 `None`）
    与 `SkinPref::new("Procreate")` 归一化；
  - GPUI：`procreate_palette_resolves_two_blacks_and_selection_blue`（`theme.rs` 映射、行高 / 表头 /
    工具栏高度、禁用等宽字）以及 `ui/procreate.rs` 的 4 个笔触引擎测试
    （√ 笔压 / 25% 下限、固定种子颗粒范围与确定性、8% 淡入与 6% 收尖、单点与空序列健壮性）。
- `cargo check --workspace` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`，1180×760，隔离配置
  `GFS_CONFIG_DIR=.tmp/procreate-one-<page>-<theme>`，`skin: "procreate"`）：
  - `gpui-procreate-repos-light.png` / `gpui-procreate-repos-dark.png`；
  - `gpui-procreate-tokens-light.png` / `gpui-procreate-tokens-dark.png`；
  - `gpui-procreate-settings-light.png` / `gpui-procreate-settings-dark.png`；
  - 人工核对暗色两层黑（画布比工具层更深）、唯一选中蓝、无彩虹色 / 渐变 / 发光、无白纸画布。
- 设置页皮肤下拉出现「Procreate」并持久化到共享 `settings.json` 的 `skin` 字段。
