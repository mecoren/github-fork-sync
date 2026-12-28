# 设计：GPUI Procreate 启发皮肤（炭灰工具层 / 更深画布 / 压感笔触）

只借鉴 Procreate 设计语言的色彩、字体、圆角与排版语言，不使用 Procreate 商标、Logo、
App 图标与彩虹渐变，不使用任何官方作品、插画、摄影或商业字体文件。
所有数值与文案来自本应用真实的 `Session` / `RepoRow` / `RepoStatus` / `Vault` / `Settings` 数据；
没有 14 天历史就用当前列表的 13 个仓库 + 当前仓库画一笔，不伪造数据。

## 1. 分层与文件

```text
crates/gfs-skin/src/skins/procreate/
  mod.rs        SPEC：id "procreate"、name "Procreate"、order 120、procreate: Some([..])
  tokens.rs     SHAPE（13 面板 / 8 控件 / 6 芯片 / 4 复选 / 252 指标带 / flat）·
                MOTIF（BrushBoard · Gallery · Semantic · Icon · Text）·
                TYPOGRAPHY（22 Semibold / 28 Bold / 16 Semibold / 15 Semibold）
  palette.rs    亮 / 暗 ResolvedPalette、ComponentColors、ProcreateTokens

crates/gfs-skin/src/tokens.rs
  PROCREATE_SKIN_ID、SkinPref 归一化、MetricLayout::BrushBoard、PageHeaderStyle::Gallery、
  ProcreateTokens、SkinSpec.procreate / ResolvedSkin.procreate（其余 skins/*/mod.rs 补 procreate: None）

apps/desktop-gpui/src/
  skin.rs        重导出 ProcreateTokens
  theme.rs       ProcreateSkin（Hsla 化，float_shadow() = 0 12 32）；
                 row_height=56 / header_height=36 / toolbar_height=44（仅 Procreate，测试先行）、
                 Palette::card → 13 圆角面板灰 + 发丝线无投影、table_row_border 置 clear、
                 table_hover / table_active / list ring 适配、测试
  ui/procreate.rs    纯视觉原语与压感笔触引擎：
                 CANVAS_RADIUS=6、PANEL_RADIUS=13、GRID_STEP=24、MARGIN=16、COLUMN=900、
                 sans()/display()（系统字，禁等宽）、tabular()、today()、
                 StrokeDab、pressure_radius（√ 尺度 + 25% 下限）、
                 catmull_rom_samples / next_rand（xorshift32）/ stroke_dabs（规范 §4 颗粒与收尖）、
                 stroke_paint / stroke_canvas / canvas_surface / drawing_grid / transform_box /
                 current_color_dot / scale_ruler（√ 高度方钮）/ layer_thumb / layer_row /
                 app_tile / brush_preview / page_header / panel_title / state
  ui/procreate_shell.rs  标题栏（48 共享高度 chrome + 图库标 + 居中搜索 + Token 胶囊 + 22 当前颜色圆点 +
                 caption_cluster）、侧栏（184/48、三导航项选中整行蓝底）、Token 页脚与
                 13 圆角浮出菜单、状态栏（安静摘要 + 2pt 蓝进度 + 键位提示）、Toast
  ui/procreate_pages.rs  仓库图库页（页头 → 绘图板 + 3 行笔刷库 → 分段工具栏 → 组头 → 表格）、
                 repo_th_label / repo_row / repo_cell / procreate_checkbox
  ui/procreate_pages/details.rs  画布模式详情（顶栏 → 侧栏刻度 + 192 黑画布 → 名称 + ×N →
                 4 行图层面板 → 四段检查器 → 底部动作组）
  ui/procreate_pages/tokens.rs   黑画布 + 变换框标题文字层 + 画布内文字层输入 + 令牌图层面板
  ui/procreate_pages/settings.rs 24pt 参考线空画布（唯一蓝色实心按钮）+ 偏好设置 + 关于 + 紧贴页脚
  widgets.rs     procreate_button / procreate_segmented / input_face / page_header / empty_state /
                 control_height=34 / Tone::foreground / tool_button / chip / section_label / kbd 分支
  titlebar.rs / nav.rs / statusbar.rs / details.rs / repo_page.rs / tokens_page.rs / settings_page.rs /
  toasts.rs / dialogs.rs / table_menu.rs / repo_table.rs / app.rs  按 `palette.procreate` early-return 接入
```

## 2. 色板与令牌（亮 / 暗）

| 语义 | 暗色（规范 §2） | 亮色（白昼工作台） |
|---|---|---|
| void（画布，恒黑） | `#050506` | `#050506`（不变） |
| bg（页面底） | `#0E0E10` | `#E8E8EC` |
| chrome（工具层） | `#1C1C1E` | `#F2F2F4` |
| panel（浮出面板） | `#2A2A2D` | `#FFFFFF` |
| ink（主文字） | `#F2F2F2` | `#141416` |
| ink2（次级文字） | `#9A9A9F` | `#5F5F66` |
| ink3（未选中 / 轨道） | `#5A5A5F` | `#8E8E96` |
| hair（发丝线） | `#FFFFFF` 8%（a=20） | `#141416` 11%（a=28） |
| blue / row_selected | `#2F7BF5` | `#2F7BF5` |
| on_blue / stroke | `#FFFFFF` / `#F2F2F2` | `#FFFFFF` / `#F2F2F2` |
| grid / canvas_line / canvas_ink2 | 白 8% / 白 8% / 白 45% | 同左（画布恒黑所以两套一致） |
| knob_core | `#FFFFFF` | `#FFFFFF` |
| dock | `#1C1C1E` | `#F2F2F4` |
| scale_track / row_hover | 白 15% / 白 6% | 墨 15% / 墨 6% |
| float_shadow | 黑 38%（a=96） | 墨 13%（a=34） |

- **两层黑**：`void (#050506) < bg (#0E0E10) < chrome (#1C1C1E) < panel (#2A2A2D)` 的明度阶梯在暗色成立；
  亮色画面底 / 工具层 / 面板抬成浅灰与白，但 **画布永远是 `#050506`**，不会出现白纸矩形。
- **选中即蓝**：被选中的图库行 / 导航项 / 当前令牌行 / Token 菜单当前项整行 `#2F7BF5` + 白字；
  标题栏 22pt 颜色圆点、绘图板 / 详情黑画布上的选中笔触、分段选中文字与 2pt 下划线、勾选框同为这个蓝；
  未激活的发送按钮是 `ink3` 灰，不抢蓝（规范 §2、§5）。
- 禁止彩虹色、渐变、霓虹、发光与玻璃效果；唯一柔影只用于浮层（面板 / 菜单 / 对话框 / Toast）。

## 3. 压感笔触引擎（规范 §4）

- **尺度**：`pressure_radius(value, max, max_diameter)` 用 √(value/max) 映射半径，
  并保底为最大直径的 25%：`max_radius * (0.25 + 0.75 * √ratio)`。
- **路径**：`catmull_rom_samples` 把序列点映射到画布 `pad_x = 7%`、`pad_y = 16%` 的绘图区
  （y 轴按 √ 笔压抬升），以 Catmull-Rom 曲线每段 20 步采样；单点序列按水平重复两点绘制。
- **圆印序列**：`stroke_dabs(values, width, height, seed)` 先按弧长重采样，
  每印直径 = `height * 0.32` 的 clamp(18–58) × 笔压系数；步进 = `直径 × 0.12`（至少 0.6pt）；
  - 起笔前 8%：alpha 按 `progress / 0.08` 渐出；
  - 收笔最后 6%：半径收尖到 20%；
  - 颗粒：xorshift32 固定种子 → alpha 0.10–0.42、直径 ±12%、法线方向 ±18% 直径偏移；
  - 结尾不加圆点 / 箭头 / 坐标轴，尺度交给侧栏刻度。
- **绘制**：`stroke_paint` / `stroke_canvas` 用圆角 quad 批量画圆形笔印（不依赖渐变 / 发光），
  `brush_preview` 复用同一引擎画笔刷行 84×24 小预览，`layer_thumb` 用 `[2,6,4,9,7,10,5]`
  画 44×34 缩略图笔触片段。
- **真实数据口径**：绘图板与详情画布取当前列表最多 13 个其他仓库的落后数 + 当前仓库（末点 = 笔尖，
  永远在最右）；没有历史的仓库显示空画布 + 24pt 参考线，不编造 14 天序列。

## 4. 标志性组件几何

- **画布（`canvas_surface`）**：`void` 底、6pt 圆角、1px 白 8% 描边、`overflow_hidden`；
  空画布叠 `drawing_grid`（24pt 方格、白 8%）。
- **绘图板（仓库页指标带，252 高）**：左 42pt 侧栏刻度 `scale_ruler`（与画布等高 170：竖轨 + 顶部最大值 / 底部 0 +
  √ 高度方钮 10×10、1.5pt 蓝边白芯）；中间弹性列：170px 黑画布（规范上限 <= 170；
  左上角 ×N 优先占位避开笔尖）+ 底部一句 why 12pt（产品名只在右侧笔刷库行出现一次）；
  右侧 338px 笔刷库面板（30px 标题行「笔刷库 / 按落后降序」+ 3 行 64px 笔刷行 + 44px 页脚汇总）。
- **笔刷行**：34px 8 圆角深色图标块（蓝选中行上仍为黑画布 + 白 40% 边）、
  14 Medium 名称 / 11.5 `ahead → behind`、84×24 笔触预览（白 / 蓝）、右侧 13 Semibold `×N` + 「落后」；
  当前行整行 `row_selected` 蓝底 + 白字，其余悬停 `row_hover`；点击调用 `show_detail`。
- **图库行（56px）**：`app_tile` 34 深色块 + 15 名称 / 12 owner、状态列 20 Semibold 落后数 + 10.5「落后」
  + 11 tabular `ahead → behind`、更新时间 12 tabular、16px 4 圆角复选框（选中蓝底白勾）、
  行间发丝线（蓝行上换白 18%）；选中行整行蓝底白字；保留 `cells.row_id` / `checkbox_id`、
  排序表头、列宽拖拽、右键菜单、链接点击。
- **详情画布**：40px 顶栏 + 滚动区（侧栏刻度 192 高 + 192 黑画布 + 左上 ×N / 口径小字）→
  28 Bold 仓库名 + 16 Semibold ×N + 元信息行 → 图层面板（34px 标题行 + 4 行 56px 图层行）→
  四段检查器（发丝线分隔，保留字段与链接）→ 底部 10pt 动作条（打开 / 检查 74px 固定、
  同步此仓库弹性主按钮）。
- **图层面板行**：44×34 小黑画布缩略图（笔触 / 图标 / `Aa` / 纯色圆点）+ 15 Medium 名称 +
  12 内容 + 11 序号 + 16 4 圆角勾选框；首行整行蓝底白字。
- **令牌页黑画布**：320px（编辑态 356）黑画布；顶部 11pt「新画布 · TOKEN · 当前：…」；
  标题文字层套 `transform_box`（1pt 蓝框 + 四角 9px 白芯蓝边圆钮）；底部 1px 分隔线上是
  40px 文字层输入（加载即蓝色 2pt 光标 + 灰色占位 + 2pt 蓝下划线），名称 190px / Token 弹性 /
  40px 圆形发送键（未就绪 `ink3` 灰、就绪 `blue` 白箭头 / 编辑态白勾）。
- **设置空画布**：184px 高、铺 24pt 参考线、顶部 11pt 眉标与日期、中央 28px 图标 + 17 Semibold
  凭据状态 + 12pt DPAPI 说明 + 34px 高 8 圆角 **全页唯一蓝色实心按钮**（「管理 Token / 添加 Token」）；
  偏好设置 5 行 54px 最小行高 + 关于面板 + 页脚在 1180×760 内一屏可见无需滚动。
- **浮层**：`float_shadow()` 0 12 32；对话框 / 菜单 13 圆角、面板灰、1px 发丝线、顶部居中 15 Semibold 标题；
  输入框 34px、8 圆角、`void` 底 + 发丝线、聚焦蓝边；按钮 34px、8 圆角、禁用 40%。

## 5. 移动规范到桌面的映射

| 规范移动屏 | GPUI 桌面映射 |
|---|---|
| boards | 仓库页：图库页头 + 绘图板（左刻度 + 黑画布蓝笔触 + 右 3 行笔刷库）+ 分段工具栏 + 56px 图库表格 |
| detail | 右侧检查器：侧栏刻度 + 192 黑画布蓝笔触 → 名称 + ×N → 4 行图层面板 → 四段检查器 → 底部动作组 |
| ask | 令牌页：黑画布（变换框标题文字层 + 画布底文字层输入 + 灰色未激活发送键）+ 令牌图层面板 |
| me | 设置页：24pt 参考线空画布（唯一蓝色实心按钮）+ 浮出面板式偏好设置 + 关于 + 紧贴页脚 |
| 底部工具组 dock / 底部 Tab | 左侧 184/48 工具导航（选中整行蓝底）+ 标题栏 22pt 当前颜色圆点；状态栏保留安静摘要与键位提示 |
| 侧栏刻度 / 绘图板 | 桌面绘图板中作为独立左槽，与黑画布共用 √ 高度口径；详情画布旁同构 192 高刻度 |

## 6. 非 Procreate 回归保护

- 所有 Procreate 分支以 `palette.procreate.is_some()`（或 `palette.procreate` `Some` 解构）为界：
  共享组件（按钮 / 分段 / 输入框 / 页头 / 空态 / 工具键）与各页面（标题栏 / 侧栏 / 页脚 /
  仓库页 / 表格 / 检查器 / 令牌页 / 设置页 / 浮层）在原分支链中独立判断，其他皮肤不受影响。
- `SkinSpec` 新字段 `procreate` 在其余 15 个 `skins/*/mod.rs` 显式写 `procreate: None`；
  `SKINS` 仅在末尾追加 `procreate::SPEC`。
- 新增枚举变体 `BrushBoard` / `Gallery` 只由共享注册表与 GPUI 使用，其他端按 `==` / 分支自然回退
  通用色板 / 圆角 / 排版渲染。
- 不改窗口几何、共享布局常量、既有快捷键、元素 ID 与回调；不新增第三方依赖。

## 7. 验证记录（2026-12-28）

- `cargo fmt --all -- --check`：通过（同时格式化工作区中并行未提交皮肤的格式差异）。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2`：退出码 0；Procreate 相关代码 **0 告警**
  （仅剩 `ui/tailscale.rs` 既有 `too_many_arguments` 1 条警告，非本皮肤）。
- `cargo test -p gfs-skin --lib procreate`：`procreate_skin_matches_the_canvas_stroke_baseline` 通过（gfs-skin 全量 24 passed）。
- `cargo test -p github-fork-sync-gpui --lib procreate`：5 passed（`pressure_radius` / 固定种子颗粒 /
  8% 淡入与 6% 收尖 / 单点与空序列健壮性 / `procreate_palette_resolves_two_blacks_and_selection_blue`）；
  GPUI 全量 `--lib` 68 passed、1 条无关失败 `ui::tailscale::tests::packet_heights_use_log_scale_and_keep_zero_bar_visible`
  （工作区并行未提交的 tailscale 皮肤测试，未改动其语义）。
- `cargo check -p github-fork-sync-gpui --lib -j 2`：通过（退出 0）。`cargo check -p github-fork-sync-rune -p github-fork-sync-mirui -p multi-nsh`
  因 Rune / nsh 依赖需从零重建、耗时超出本轮等待窗口而中止，未作为通过项；`gfs-skin` 新字段已补入全部皮肤 SPEC，
  其余端只经注册表按共享色板 / 圆角 / 排版通用渲染，无枚举穷尽匹配需要改动。
- `cargo build -p github-fork-sync-gpui -j 2`：成功（`target/debug/github-fork-sync.exe`）。
- fixture 截图核对（仅写入已忽略的 `/.screenshots/`，1180×760，隔离 `GFS_CONFIG_DIR=.tmp/procreate-one-<page>-<theme>`，
  `skin: "procreate"`；`--fixture --theme <theme> --page <page>` 显式传参避免残留 start_page）：
  - `gpui-procreate-repos-dark.png` / `gpui-procreate-repos-light.png`：两层黑阶梯、绘图板 170 画布 + 等高校准刻度、
    3 行笔刷库当前行整行蓝底、56px 图库行选中蓝底白字、右侧检查器画布 / 标题 / 动作组；线框采样页面底
    暗 `#0E0E10` / 亮 `#E8E8EC`、工具层 `#1C1C1E` / `#F2F2F4`，画布两套均 `#050506`。
  - `gpui-procreate-tokens-dark.png` / `gpui-procreate-tokens-light.png`：黑画布 + 1pt 蓝框白芯四角变换框标题层、
    画布底文字层输入与 `ink3` 未就绪发送键、已保存令牌面板当前行整行蓝底与「当前」胶囊。
  - `gpui-procreate-settings-dark.png` / `gpui-procreate-settings-light.png`：24pt 参考线空画布（亮暗均黑）+ 唯一蓝色实心
    「管理 Token」、居中标题偏好设置面板（皮肤下拉显示 Procreate）、关于面板与页脚一屏可见。
  - `gpui-procreate-empty-repos-dark.png`：无 Token 空态（参考线空画布、添加 Token 主按钮、选择一支笔检查器占位）。
- 修复并验证影响整机编译 / 测试的共享阻塞：移除 `widgets.rs` 重复的 `nomos_button` / `nomos_segmented`、
  补 `metrics.rs` PlayStation 图标横排 tile 缺少的 `.id()`、修复 `playstation.rs` / `tailscale.rs` 借用逃逸、
  `playstation.rs` 测试模块改显式导入（避免 `use super::*` 导入 `gpui_kit` 同名 `test` 宏遮蔽内置 `#[test]`）、
  修正 Procreate 仓库行与表格内置 hover 重复设置导致的 panic（选中行改绝对底层铺蓝，悬停由主题 `table_hover` 接管）。
