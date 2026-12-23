# 设计：Rune 接入 `gfs-skin` 与 Apple 皮肤包

## 1. 共享层扩展

- `crates/gfs-skin/src/tokens.rs`：
  - 新增 `APPLE_SKIN_ID = "apple"`；
  - 新增 `MaterialTokens`（空气三点、card layer/rim、glass 各态与受光描边、jade/ember wash、shadow、
    `glass_effect`）；`SkinSpec.materials: Option<[MaterialTokens; 2]>`，`ResolvedSkin.materials`。
  - Default / Nothing 不提供 materials，`resolve()` 用 `MaterialTokens::from_palette(palette, flat)`
    生成不透明回退（glass_effect=false）。
- `crates/gfs-skin/src/skins/apple/{mod.rs,tokens.rs,palette.rs}`：
  - Shape：面板 26、控件/分段/chip/toast 999、图标块 10、菜单 20/12、表格 8、checkbox 6、指标高 108；
  - Motif：Semantic 状态、Icon 空态、InlinePanel 指标、Text 数字、无免白块、Plain 页头；
  - Typography：页头 30 Bold、详情 28 Bold、空态 30 Bold、对话框 20 Bold；
  - 亮/暗 `ResolvedPalette` + `ComponentColors` + `MaterialTokens`（浅色按 DESIGN.md，
    深色按同结构反相）。
- 注册表 `SKINS = [default, nothing, apple]`；`SkinPref` 大小写归一 `apple`，未知 ID 仍原样保留。

## 2. Rune 适配

- `apps/desktop-rune/Cargo.toml` 增加 `gfs-skin`，移除不再使用的 `serde_json`。
- `theme.rs`：
  - 删除运行时读取 `resources/theme.json` 的 `design()/token()` 与手写 setter；
  - `Palette::build(dark, skin)` → `gfs_skin::resolve` → 映射为 Rune `Color`（sRGB 解码到线性）；
  - 新增 `shape`、`glass_effect` 字段与 `card_radius()/tile_radius()/tile_radius_lg()`；
  - `ThemeState::new(dark, scale, skin)`；保留 `status()`、`TextStyles`、字体与动画曲线。
- `app.rs`：
  - `palette` / `theme_state` / `fit_column_width` 读取 `state.settings.value.skin`；
  - 新增 `set_skin`（`gfs_state::set_skin`，写共享 `settings.json`）。
- `ui/widgets.rs` / `ui/mod.rs`：
  - `card()`：Apple 用半透明 layer + rim + 阴影；非玻璃皮肤用不透明 `surface` + 发丝线 + 按 `flat` 决定阴影；
  - `glass_bar()` / `glass_control()`：仅 Apple 使用 backdrop blur 与玻璃 rim，其余回退不透明表面/边框；
  - `button()` 圆角由 `shape.control_radius` 决定（≥999 用胶囊）。
  - 根视图的 air mesh 与线性渐变仅 `glass_effect` 为真时绘制；非玻璃皮肤纯画布。
  - 面板/tile 圆角改从当前皮肤派生（nav/detail/dialog/metrics/widgets）。
- `ui/settings_page.rs`：在“外观”前新增“皮肤”分段，选项遍历 `gfs_skin::skins()`；
  选中后 `app.set_skin(SkinPref::new(spec.id))`。

## 3. 设计映射（Apple）

| 角色 | 浅色 | 深色 |
|---|---|---|
| air / canvas | `#F3F4F6` | `#0E0F12` |
| air-ice / air-silver / air-mint | `#E4ECF4` / `#F1EEEA` / `#E3F0EA` | `#121B29` / `#17171B` / `#10201B` |
| content surface (layer) | `#FFFFFF @0.90` | `#1B1C20 @0.90` |
| inner tile | `#F4F4F6` | `#24252A` |
| ink / titanium / titanium-2 | `#111114` / `#63636A` / `#9C9CA3` | `#F2F3F5` / `#A6A7AE` / `#73757D` |
| jade / ember | `#1A9E6F` / `#D9480F` | `#3BCB96` / `#FF6B4A` |
| primary ink glass | `#111114 @0.86` + 白字 | `#F2F3F5 @0.90` + 墨字 |

- 主操作：墨色玻璃胶囊（浅色），暗色反相浅玻璃胶囊；不使用蓝色主按钮。
- 玉色仅用于成功/最新与正向数据；`warn` 使用钛色，`Problem` 使用余烬。
- 表格/布局常量、行高、标题栏/侧栏尺寸保持 Rune 原有桌面布局不变。

## 4. 验证（2026-12-23）

- 新增 Apple pack 测试：`gfs-skin` 10 tests（Apple 色板/材质/形状/字体与回退）。
- Rune：`cargo test -p github-fork-sync-rune --lib` 通过（8 tests）。
- 截图（`/.screenshots/`）：`shared-rune-apple-dark.png`、`shared-rune-apple-light.png`、
  `shared-rune-default-dark.png`、`shared-rune-apple-settings.png`。
- 未验证：Rune 设置页鼠标点击切换受本机输入注入限制；以配置文件启动核对三套皮肤渲染。
