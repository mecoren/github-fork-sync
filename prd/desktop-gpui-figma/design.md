# 设计：GPUI Figma 皮肤（画布 + 检查器）

## 1. 分层

```text
crates/gfs-skin/src/skins/figma/
  mod.rs        SPEC：id "figma"、显示名 "Figma"、order 30、figma: Some([..])
  tokens.rs     SHAPE / MOTIF / TYPOGRAPHY
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、FigmaTokens

crates/gfs-skin/src/tokens.rs
  FIGMA_SKIN_ID、SkinPref 归一化、MetricLayout::CanvasBand、FigmaTokens
  SkinSpec.figma / ResolvedSkin.figma（Option<[FigmaTokens; 2]>）

apps/desktop-gpui/src/theme.rs
  FigmaSkin（Hsla 化）：dot / select_tint / measure / lime / row_sync /
  cursor[5] / tile_bg[7] / tile_fg[7] / shadow / shadow_ring / frame_radius / field_radius
  card()（白底 + 1px 发丝线）、float_shadow()、frame_shadow()
  header_height() 52 / toolbar_height() 48 / row_height() 30（仅 Figma）

apps/desktop-gpui/src/ui/*
  widgets.rs    按钮 Tone、UI3 分段、输入框、键帽、产品图标块 tile_icon、
                点阵画布 figma_dots、画框 figma_frame、页头、空态/加载态、chip、状态点
  titlebar.rs   Figma 标题栏 + 搜索框 + caption
  nav.rs        Figma 侧栏 / Token 入口 / Token 下拉
  statusbar.rs  白底 + 上缘发丝线
  metrics.rs    MetricLayout::CanvasBand：画布带 + 选框 + 尺寸标签 + 协作者光标 + 属性字段
  repo_page.rs  画布带负边距全宽、内容区 14px 上间距、卡片
  repo_table.rs 52px 表头（列名 + 汇总）、30px 行、产品图标块、状态点、选中样式、空态
  details.rs    INSPECTOR 检查器、28px 图标块、board 字段、Tone::Select 同步按钮
  tokens_page.rs / settings_page.rs  铺满画布 + 844px 画框堆栈 + 评论卡 / 版本铭牌
  dialogs.rs / toasts.rs / table_menu.rs  浮层圆角、边框与浮动阴影
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色 |
|---|---|---|
| canvas / surface1 | `#FFFFFF` | `#111111` |
| surface2（board） | `#F5F5F5` | `#1A1A1A` |
| hairline / hairline_strong | `#E6E6E6` / `#D4D4D4` | `#2A2A2A` / `#3D3D3D` |
| ink / ink2 / ink3 | `#000000` / `#5E5E5E` / `#9A9A9A` | `#F5F5F5` / `#A8A8A8` / `#6E6E6E` |
| accent（select）/ accent_ink | `#0D99FF` | `#0D99FF` |
| action / on_action（黑色胶囊） | `#000000` / `#FFFFFF` | `#F5F5F5` / `#000000` |
| ok / warn / urgent | `#24CB71` / `#FF7237` / `#FF3737` | `#24CB71` / `#FF7237` / `#FF5A5A` |
| dot | `#D4D4D4` | `#333333` |
| select-tint / row-sync | `#E5F4FF` / `#FAFAFA` | `#0F2F47` / `#181818` |
| 七组图标块（浅底/前景） | 蓝 `#E5F4FF/#0D99FF`、紫 `#F1E5FF/#9747FF`、粉 `#FFE0FC/#FF24BD`、绿 `#CFF7D3/#14AE5C`、橙 `#FFDFCC/#FF5C16`、靛 `#EBEBFF/#4D49FC`、石板 `#E3ECF2/#252D41` | 对应深底 + 提亮前景（见 `figma/palette.rs`） |

浮动阴影亮色 `0 2 8 rgba(0,0,0,.08) + 0 0 0.5 rgba(0,0,0,.2)`，暗色 `0 2 8 rgba(0,0,0,.5) +
0 0 0.5 rgba(255,255,255,.18)`；画框阴影主体取 75%。

## 3. 组件映射

- **选框**：1px 蓝描边（GPUI 边框粒度）紧贴巨型数字，四角 7px 白底蓝边方手柄，下方
  居中蓝底白字 11px 等宽尺寸标签 `behind / repos`；`repos = 0` 时描边/手柄/标签降为
  40% 且不显示光标。
- **协作者光标**：16px 紫箭头（`#874FFF` / 暗 `#9A6BFF`，白描边 1.5）画布路径绘制 +
  12px Medium 白字「你」名牌，贴在选框右侧。
- **产品图标块**：`tile_icon(palette, index, icon, size)`，按仓库 `id % 7` 稳定取色，
  圆角 `size × 0.25`（20→5、28→7、32→8、40→10）。
- **画布带**：`metric_layout = CanvasBand`；`figma_dots` 用 canvas 绘制 16pt 间距的
  1.2pt 圆点（`board` 底）。
- **UI3 分段**：`board` 轨道圆角 8 + 2px 内边距，选中白块（暗色 `#333333`）圆角 6 +
  `hairline` 描边 + 1px 浅阴影；13px，选中 Medium。
- **「当前」徽章**：`select` 蓝底、白字 11 Medium、圆角 3，与尺寸标签同一套蓝底白字规则。
- **按钮**：`control_height = 34`；与 Tauri 端 `.btn` 一致，所有色调统一 full 胶囊
  （`control_radius = 999`）：`Primary` 为黑色主行动胶囊（暗色反相白底黑字）、
  `Secondary`（白底发丝线）、`Select`（`select-tint` + 蓝字蓝边）、`Danger`（红底白字）、
  `Ghost`（幽灵）同样使用 full 胶囊；禁用态与 `.btn:disabled` 一致，整体降到 40%
  不透明度；工具栏当前项（`tool_button` toggled）为 select 蓝底白图标圆形。
- **下拉选择器**：设置页皮肤/浏览器选择器采用字段形态：32px 高、`board` 填充、字段圆角 5、
  无描边、悬停 `control_hover`。
- **输入框**：32px、字段圆角 5、`board` 底无描边，悬停 `control_hover`，聚焦 1px 蓝边
  + 0.5 外描边。
- **页头 / 检查器**：等宽 11px `ink-3` 眉题 + 34px Light 标题 + 13px `ink-2` 副标；
  检查器眉题 `INSPECTOR`、20px Regular 仓库全名、18px chip、`board` 地址字段（等宽 11px）。
- **表格**：表头 52px：`name` / `status` / `updated` 先显示 15px Regular 汇总再显示
  11px `ink-3` 列名；行高 30px；状态用 7px 五原件色圆点；选中行 `select-tint` + 3px 蓝条，
  勾选行 `row_sync`，复选框 16px 圆角 4、蓝色勾选。
- **画布页**：令牌/设置页页头保持白底，正文为铺满点阵画布的可滚动区域，内容为 844px
  居中画框堆栈（gap 24）：框名 11px `ink-3` + 白画框圆角 12 + 画框阴影；令牌页含评论卡
  （图钉 + 靛蓝头像 + 作者 + 等宽副标 + 正文），设置页含 32px 图标块行与版本铭牌。
- **浮层**：对话框 440px / 内边距 24 / gap 16 / 圆角 16 / `flyout` + 发丝线 + 浮动阴影；
  Toast 360px 圆角 16；菜单 250px 宽、圆角 12、`menu_bg`、发丝线、30px 行、行圆角 5。

## 4. 非 Figma 回归保护

所有 Figma 样式均以 `palette.figma.is_some()` / `MetricLayout::CanvasBand` /
`palette.shape` 为界：Default、Nothing、Apple 继续走原分支；`Tone::Select` 仅在
Figma 检查器使用；`row_height()` / `header_height()` / `toolbar_height()` 对其他皮肤
返回原常量。

## 5. 验证（2026-12-25）

- `cargo fmt -p gfs-skin -p github-fork-sync-gpui -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets`：0 warning。
- `cargo test -p gfs-skin -p gfs-settings -p github-fork-sync-gpui`：gfs-skin 11 passed、
  gfs-settings 9 passed、GPUI 19 passed。
- `cargo check --workspace`：通过（仅 desktop-dioxus 原有未使用项警告）。
- `cargo build -p github-fork-sync-gpui`：成功，`target/debug/github-fork-sync.exe`。
- fixture 截图（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/figma-config`）：
  - `gpui-figma-repos-light.png`、`gpui-figma-repos-dark.png`：页头、画布带选框/尺寸标签/
    光标/属性字段、52px 表头汇总、30px 行与图标块/状态点、`INSPECTOR` 检查器、Toast；
  - `gpui-figma-tokens-light.png`、`gpui-figma-tokens-dark.png`：铺满画布、新增/已保存
    画框、黑色/白色胶囊保存按钮、`select-tint` 当前行 + 蓝底黑字「当前」、评论卡；
  - `gpui-figma-settings-light.png`、`gpui-figma-settings-dark.png`：首选项/关于画框、
    32px 图标块、UI3 分段、皮肤下拉显示 Figma、版本铭牌；
  - `gpui-figma-empty-light.png`：点阵画布 + 白画框 + 蓝色图标块 + 黑色胶囊「添加 Token」、
    0 数据时选框降透明度且无光标；
  - `gpui-figma-fix-check.png`、`gpui-figma-fix-check-dark.png`、`gpui-figma-fix-disabled.png`
    （`GFS_CONFIG_DIR=.tmp/figma-check` / `.tmp/figma-check-dark` / `.tmp/figma-check-disabled`）：
    页头按钮修正为 full 胶囊（次级白底发丝线、主行动黑色/暗色白色胶囊）、禁用态 40% 不透明度。
- 未单独验证：对话框与右键菜单的鼠标交互截图（GPUI 窗口自动化注入受限）；对应分支与样式
  由 `cargo test` / `clippy` 与 Tauri 端同源配方核对。
