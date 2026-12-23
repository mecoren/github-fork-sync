# 设计：共享皮肤框架 `gfs-skin` 与 GPUI / nsh 接入

## 1. 分层

```text
crates/gfs-skin                 纯数据与解析，不依赖 UI 框架
  tokens.rs                     SkinPref / ShapeTokens / MotifTokens / TypographyTokens / 色板结构
  color.rs                      ColorScheme / Rgba（含旧 Mono 语义映射）
  dot.rs                        5×7 字模、点阵尺寸、圆盘掩码
  skins/mod.rs                  注册表 SKINS、resolve()、未知回退
  skins/default/                默认皮肤配置目录
    mod.rs                      SPEC 组装
    tokens.rs                   形状 / 图形 / 字体令牌
    palette.rs                  亮/暗色板与组件色
  skins/nothing/                Nothing 皮肤配置目录（存储 ID nothing）
    mod.rs
    tokens.rs
    palette.rs
  skins/apple/                  Apple 皮肤配置目录（存储 ID apple）
    mod.rs
    tokens.rs
    palette.rs                  含 MaterialTokens（空气/玻璃/暗影）

apps/desktop-gpui/src/skin.rs   仅 re-export 共享类型
apps/desktop-gpui/src/theme.rs  解析结果 -> Hsla / GPUI Kit Theme
apps/desktop-gpui/src/ui/*      原生 GPUI 组件

apps/multi-nsh/src/theme.rs     解析结果 -> nsh Hsla 的 Palette 包装
apps/multi-nsh/src/ui/*         原生 nsh 组件
```

`gfs-settings` 依赖 `gfs-skin` 并 `pub use gfs_skin::SkinPref`，保持现有
`use gfs_settings::SkinPref` 导入路径不变；`gfs-session` / `gfs-state` 的 `set_*` 继续写设置文件。

## 2. 开放皮肤 ID

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinPref(String);

impl SkinPref {
    pub const DEFAULT_ID: &'static str = "default";
    pub const NOTHING_ID: &'static str = "nothing";
    pub fn new(id: impl Into<String>) -> Self; // trim；空值 default；Nothing 大小写归一为 nothing；其余原样保留
    pub fn as_str(&self) -> &str;
    pub fn default_skin() -> Self;
    pub fn nothing() -> Self;
}
```

- 序列化为普通字符串（`"default"` / `"nothing"`），反序列化任何字符串都成功；`Nothing` 大小写归一到 `nothing`，其他未知 ID 原样保留；
- 未知 ID 在 `gfs_skin::resolve` 中回退 `default`，但设置值与显示保持原 ID 不丢失；
- 存储 ID 固定为 `nothing`，显示名为 `Nothing`；后续改名不改存储值。
- 新增皮肤：新建 `skins/<id>/` 配置目录，在 `skins/mod.rs` 声明模块并加入 `SKINS`；设置端与解析代码无需改动。

## 3. 内置皮肤包

| 字段 | default | nothing（Nothing） |
|---|---|---|
| 显示名 / 顺序 | 默认 / 0 | Nothing / 10 |
| 色板 | Linear 暖灰/蓝（与 `desktop-gpui/resources/theme.json` 一致） | 纯黑/纸白 + 冷灰 + 红 |
| 形状 | 14/8/9/7/6/7/12/6/6/12/4，96 高，有阴影 | 26/999/999/999/999/999/16/8/4/999/4，116 高，无阴影 |
| Motif | Semantic / Icon / InlinePanel / Text / None / Plain | Monochrome / DotDisc / WidgetTiles / DotMatrix / Paper / Labeled |
| 字体 | 页头 26 Normal；详情 16 Normal 无眉题；空态 14.5；对话框 15 | 页头 28 Light；详情 20 Light 有眉题；空态 22 Light；对话框 20 Light |
| Component | 选择轨道 surface1/选中 surface2/文字 ink；输入 surface1/强描边；导航选中 surface2；Toast surface1；菜单 surface1/悬停 surface2；shadow=true | 选择轨道 surface2/选中 paper/on_paper；输入 surface2/rule；导航选中 paper/on_paper；Toast paper/on_paper；菜单 surface2/悬停 surface1；shadow=false |

Nothing 色板沿用现有 GPUI/nsh 数值：深色 canvas `#000000`、tile `#181818`、tile2 `#232323`、
rule `#2C2C2C`、ink `#FFFFFF`、ink2 `#B1B3B3`、ink3 `#6F7070`、dot_off `#2A2A2A`、red `#E5162F`、
paper `#F4F4F4`、on_paper `#000000`、paper_dot_off `#D8D9D9`；浅色对应纸白反相。
默认色板从 `theme.json` 数值固化到共享包（用 GPUI 测试与 `theme.json` 对账）。

## 4. 解析接口

```rust
pub fn skins() -> &'static [SkinSpec];
pub fn find(id: &str) -> Option<&'static SkinSpec>;
pub fn resolve(id: &str, scheme: ColorScheme) -> ResolvedSkin; // 未知 -> default
```

`ResolvedSkin` 是 `Copy` 结构：`id / name / palette / shape / motif / typography / components`。

共享 crate 不包含：
- 平台字体家族选择（Windows/macOS/Android 仍由各端 theme.rs 决定）；
- 布局/密度（导航宽度、行高、栅格、移动端安全区）；
- 颜色到框架类型的转换（`Hsla` / `Color` 由适配器完成）；
- 图形绘制（只提供字模/圆盘数据，GPUI/nsh 各自绘制）。

## 5. GPUI 适配

- `apps/desktop-gpui/src/skin.rs` 仅 re-export `gfs_skin` 类型（兼容现有 `crate::skin::*` 导入）。
- `theme.rs::Palette::resolve` 调 `gfs_skin::resolve`，把 `Rgba` 转 `Hsla`；删除本地默认/单色色板构造与
  `resources/theme.json` 运行时读取；保留测试对 `theme.json` 的数值对账。
- `Palette` 增加 `typography`；页头、详情名称、空态、对话框标题改读共享 TypographyTokens。
- 点阵绘制保留 `ui/dot_matrix.rs`，字符位图与圆盘掩码改读 `gfs_skin::dot`。
- 设置页皮肤控件改为注册表生成的列表/选择器（可随皮肤数量增长），不再写死两项；
  当前选项显示注册表名称，写入 `SkinPref::new(id)`。
- 默认 / Nothing 通过共享 ComponentColors 或既有令牌保持原视觉。

## 6. nsh 适配

- `multi-nsh/src/theme.rs`：`Palette` 包裹 `gfs_skin::ResolvedSkin` 的转换结果：
  - 保留现有字段名（background/tile/tile2/rule/ink/muted/faint/dot_off/paper/on_paper/...）；
  - 增加 `action/on_action/action_hover/action_active/control/control_hover/success/warning/danger/`
    `components/shape/motif/typography`；
  - `Palette::new(dark, scale, skin)` 调用共享 resolve；`font()` 与 `status()` 保留；
  - 提供圆角/字重辅助方法，组件代码不再直接引用固定圆角常量（布局间距常量保留）。
- 通用组件消费令牌：
  - `pill_button`：action 主按钮、control 次按钮、danger 危险按钮；圆角 control。
  - `icon_button`：control 半径；Circle/Ghost/Paper 用共享色。
  - `checkbox`：checkbox 半径、action 选中面、on_action 勾选。
  - `segmented` / `filter_chips`：choice 轨道/胶囊/文字与分段圆角。
  - `field_input`：input 背景/描边/聚焦色与胶囊圆角。
  - `page_header`：`motif.page_header == Labeled` 显示眉题 + 计数；否则仅标题 + 副标题；
    字号/字重读 typography。
  - `status_marker`：Semantic 使用彩色语义符号，Monochrome 保持现有点/环/方块。
  - `empty_visual`：DotDisc 使用点阵圆盘，Icon 使用线稿圆形占位；调用点替换 `empty_disc`。
  - `title_text`：字重由 typography 决定。
- 页面：
  - `metrics`：WidgetTiles 保持现有四块点阵；InlinePanel 渲染单面板四列（移动端 2×2）。
  - `shell`：标题条/导航/底部栏选中项使用组件导航色与 control 半径；标题条搜索用 input 令牌。
  - `details/dialogs/toasts/table_menu/tokens_page/settings_page`：面板圆角、Toast/菜单颜色、
    详情页标题规则、危险色与文本数字改读共享令牌；不改变布局与交互。
- 设置：
  - `SettingsPicker::Skin` 新增；设置页在「外观」前增加「皮肤」行，值显示当前注册表名称；
  - picker 选项由 `gfs_skin::skins()` 生成，选择后 `Store::set_skin` -> `AppState::set_skin` ->
    保存共享 `settings.json`，更新 `skin` signal 并重绘；
  - 桌面端与 GPUI 的 `Settings.skin` 共用，移动端使用本地设置文件。

## 7. 兼容与验证

- `Settings.skin` 取值为 `"default"` / `"nothing"`；旧配置缺字段回退 `"default"`；
  未知字符串保留且渲染回退 default。
- 单测：
  - `gfs-skin`：ID 规范化/未知回退、默认与 Nothing 色板关键值、形状/motif/typography、
    注册表唯一 ID、字模与圆盘掩码；
  - `gfs-settings`：缺省/往返/未知 ID 保留；
  - GPUI：默认色板与 `theme.json` 对账、Nothing 令牌、16 项现有 UI 测试（点阵/色板 9 项在 gfs-skin）；
  - nsh：现有 store/table tests + 共享皮肤解析测试（Palette 构造与默认/Nothing）。
- 截图：GPUI 与 nsh 各截默认/Nothing × 暗/亮仓库页，nsh 额外截设置页皮肤行；
  默认 GPUI 回归、nsh Nothing 保持现有视觉；其他端不参与。

## 8. 实施记录（2026-12-23）

- 共享 crate `crates/gfs-skin` 已创建，内置皮肤按目录拆分：`skins/default/`、
  `skins/nothing/`，每套包含 `mod.rs` + `tokens.rs` + `palette.rs`。
- Nothing 存储 ID 直接定为 `nothing`（未发布过旧皮肤，不做 `mono` 兼容）；
  显示名为 `Nothing`，未知 ID 原样保留并回退默认。
- GPUI：设置页皮肤控件改为注册表驱动的 `gpui_kit::component::select::Select`；
  `theme.rs` 删除本地色板/皮肤常量，只做共享 ResolvedSkin → Hsla/GPUI Kit 映射；
  `ui/dot_matrix.rs` 改读共享字模与圆盘掩码。
- nsh：`theme.rs` 改为共享 ResolvedSkin 的 Hsla 包装；通用控件、导航、指标区、
  空态、详情、对话框、Toast、菜单与设置页皮肤选择器已接入；`InlinePanel` 默认指标与
  `WidgetTiles` Nothing 指标并存，新增 `SettingsPicker::Skin` 与 `Store::set_skin`。
- 测试：`cargo test -p gfs-skin` 9 passed、`gfs-settings` 9 passed、`gfs-session` 21 passed、
  `github-fork-sync-gpui` 16 passed、`multi-nsh` 7 passed。
- 构建/检查：`cargo check --workspace` 通过；`cargo build -p github-fork-sync-gpui`、
  `cargo build -p multi-nsh` 通过。
- 截图（`/.screenshots/`）：`shared-gpui-default-dark.png`、`shared-gpui-nothing-dark.png`、
  `shared-gpui-settings-dark.png`、`shared-nsh-default-dark.png`、
  `shared-nsh-nothing-dark.png`、`shared-nsh-nothing-light.png`、
  `shared-nsh-default-light.png`。
- Clippy：`cargo clippy -p gfs-skin -p gfs-settings -p gfs-session -p gfs-state -p github-fork-sync-gpui -p multi-nsh --all-targets` 通过（无 warning）。
- 未验证：GPUI/nsh 设置页的鼠标点击切换仍受本机输入注入限制未自动化回归；两套皮肤的
  配置启动渲染已核对。其他端（Tauri/CPUI/Rune/Compose 等）本轮未迁移。


## 9. 后续接入：Rune + Apple（2026-12-23）

- Rune 已接入 `gfs-skin`，设置页皮肤选项遍历注册表：默认 / Nothing / Apple；
  `settings.skin = "apple"` 时使用 Apple 皮肤，Default/Nothing 使用不透明材质回退。
- Apple 皮肤包位于 `skins/apple/`，新增 `MaterialTokens`（空气网格、玻璃/受光描边、玉色/余烬 wash、shadow）；
  其余皮肤 `materials: None`，解析时从色板派生 `glass_effect = false` 的不透明回退。
- 详细规范与验证记录见 `prd/desktop-rune-apple/{requirements,design}.md`。

## 10. 后续接入：GPUI Apple 材质（2026-12-23）

- GPUI `theme.rs` 的 `Palette` 增加 `MaterialTokens` 与 `ComponentColors` 映射、`glass_effect`、
  空气底合成面 `surface`，以及 `card()` / `glass_bar()` / `glass_control()` 样式方法；
  `Palette::resolve` 读取 `resolved.materials` 与 `resolved.components`，非 Apple 回退不透明。
- 根视图仅在 `glass_effect` 时叠加 `widgets::air_mesh`；标题栏透明并改为 36px 玻璃搜索胶囊与
  玻璃圆钮；侧栏改为悬浮玻璃面板（墨色选中胶囊、玻璃 Token 入口）；指标带内嵌 tile；
  表格/详情/令牌/设置面板使用 `card()`；分段控件使用共享 `choice` 组件令牌（墨色选中胶囊、
  40px 轨道/34px 选项）；输入框、按钮、对话框、Toast、菜单按玻璃材质渲染。
- 排版：页头 30 Bold Display + 钛色副标题，指标数字 28 Semibold，详情名称 18 Bold，
  分段选中 semibold；非 Apple 皮肤保留原有字号/字重/高度（Apple 局部：工具栏 54、表头 44、
  控件 34、输入框 36；共享布局常量仍为 48/184/48/40）。
- 详细规范与验证记录见 `prd/desktop-gpui-apple/{requirements,design}.md`。
