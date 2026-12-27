# 设计：GPUI Playdate 启发皮肤（明黄线稿机身 / 1-bit 反射屏）

## 1. 分层

```text
crates/gfs-skin/src/skins/playdate/
  mod.rs        SPEC：id "playdate"、显示名 "Playdate"、order 90、playdate: Some([..])
  tokens.rs     SHAPE（8/4、flat）/ MOTIF（PixelBoard · Handheld · Pixel · Monochrome）/
                TYPOGRAPHY（全 Semibold）
  palette.rs    亮/暗 ResolvedPalette、ComponentColors、PlaydateTokens

crates/gfs-skin/src/tokens.rs
  PLAYDATE_SKIN_ID、SkinPref 归一化、MetricLayout::PixelBoard、PageHeaderStyle::Handheld、
  NumberStyle::Pixel、PlaydateTokens、SkinSpec.playdate / ResolvedSkin.playdate

apps/desktop-gpui/src/theme.rs
  PlaydateSkin（Hsla 化）：body / screen / ink / shade / pixel
  card() → 反射屏面（银灰底 + 2pt 丝印墨描边 + 8pt 圆角）；row_height 44；table 头与行选中不铺第三色

apps/desktop-gpui/src/ui/playdate.rs
  glyph / wide_glyph / pixel_text / pixel_width   5×7 像素字（→ ← 6 列宽、0 无斜杠、整数倍放大）
  dither_canvas（Half / Quarter / Bayer）          50% 棋盘格 / 25% 点阵 / 4×4 Bayer 渐变
  backdrop / face / screen / sheet                 5pt 偏移抖动硬投影 + 屏 / 机身线稿卡
  inverted_bar / dither_rule / keycap_face         反白选中条 / 2pt 点阵分隔 / 键帽
  ab_key / ab_hint / crank / pixel_bars / bayer    A/B 键 / 摇柄 / 弹性像素柱图 / Bayer 壁纸
  pixel_art / padlock / status_symbol / state     像素图形 / 挂锁 / 状态符号 / 空态加载态
  page_header / section_title / screen_button*     机身页头 / 屏内小键

apps/desktop-gpui/src/ui/*
  widgets.rs     按钮（键帽：次键黄面 + 4pt 墨黑厚度，主/选中/危险 = 按下去的墨黑黄字，幽灵，禁用 40%）、
                 页头、分段（机身反白条）、输入框（反射屏小框）、空态 / 加载态、工具键按下去态
  titlebar.rs    明黄机身标题栏 + 2pt 下缘线 + 像素 FS 屏标 + 屏内搜索框 + 像素日期
  nav.rs         明黄侧栏 + 三颗键帽导航 + Token 小屏 + 线稿 Token 下拉
  statusbar.rs   明黄页脚 + 2pt 上缘线 + 像素计数 + 方块像素进度条
  repo_page.rs   playdate_page：页头 + 机身分段工具栏 + 单块反射屏（反白状态条 / 数据带 / 柱图 /
                 系统菜单表）+ 右侧摇柄 + 检查器栏
  repo_table.rs  像素黑表头 + 2px 实线；44px 行；像素名次 / 框像素图标；状态符号 + ×N 像素字；
                 像素勾选框；选中行整条反白；同步行 25% 点阵；行间 25% 点阵
  details.rs     playdate_details：反白状态条 + 像素名次头 + 大号落后像素数 + 真实柱图 +
                 抖动的说明 / 参数 / 链接 + 屏下键帽动作组
  tokens_page.rs / settings_page.rs  880px 居中列单块反射屏（添加 / 编辑 + 已保存列表；锁区 +
                 Bayer 壁纸一次 + 偏好行 + 关于行）与屏下 Ⓐ / Ⓑ 提示 / 像素刻字
  dialogs.rs / toasts.rs / table_menu.rs  黄机身线稿浮层 + 2pt 墨线 + 抖动硬投影；Toast 用按键字母
```

## 2. 色板（亮 / 暗）

| 语义 | 亮色 | 暗色（关机态） |
|---|---|---|
| canvas / body（机身黄） | `#FFC72C` | `#322A16` |
| surface1 / screen（反射屏） | `#B1AEA7` | `#B1AEA7`（不变） |
| ink（丝印黑） | `#1D1C18` | `#F5E7BE` |
| ink2 / ink3 | `#1D1C18` | `#F5E7BE` |
| shade（机身暗部，仅极小面积） | `#E2A700` | `#211A0C` |
| pixel（像素黑） | `#312F28` | `#312F28`（不变） |
| hover / press | `#E2A700` / `#E2A700` | `#4A3D1C` / `#3C3219` |
| accent / on_accent | `#312F28` / `#B1AEA7` | `#FFC72C` / `#2A2312` |
| action / on_action / hover / active | `#1D1C18` / `#FFC72C` / `#312F28` / `#312F28` | `#FFC72C` / `#2A2312` / `#FFD65C` / `#E6B324` |
| ok / warn / urgent / red | 全 `#1D1C18` | 全 `#F5E7BE` |
| flyout / tip / scrim | `#FFC72C` / `#1D1C18` / `#1D1C18` 55% | `#3A3019` / `#F5E7BE` / `#000000` 63% |

关键决策：
- **屏内只有两色**：`playdate_details` / `repo_page` 屏内正文与表头一律用 `pd.pixel`，选中行整条
  `bg(pd.pixel)` + `pd.screen` 字，不用透明度、灰色文字或语义色；柱图「过去」用 50% 棋盘格 +
  2pt 实顶，不引入灰色。
- **暗色 = 关机态**：规范说夜间可让机身变暗、屏不变（反射屏不发光）；因此亮暗唯一变化的是
  机身 / 丝印 / 暗部，`screen` 与 `pixel` 严格保持一致，确保任何主题下屏内都是同两块「材质」。
- **键帽与厚度**：次键 / 幽灵键用黄面 + 2pt 丝印墨描边 + `BoxShadow(0,4,ink,blur=0)` 的 4pt
  墨黑厚度（把按键「厚度」当实体边，而非模糊投影）；主键 / 选中 / 危险键没有厚度、整颗墨黑、
  黄字，等同「按下去」；禁用态统一 40% 不透明度。
- **像素字**：仅整数倍放大（2 / 3 / 5），0 不带斜杠；`→ / ←` 单独 6 列宽、箭头头部 2 级台阶；
  `pixel_width` 按（字宽 + 1 列间距）精确计算，中文标签仍用系统 Semibold。

## 3. 标志性组件几何

- **屏（`face` + `backdrop`）**：`#B1AEA7` 面、2pt 丝印墨描边、8pt 圆角；外层相对容器底部放 5pt
  右下偏移的 50% 棋盘格硬投影（`dither_canvas(ink, Half, 2)` 裁在圆角内），无模糊、无内阴影。
- **摇柄（`crank`）**：56×136 画布，放在屏外层 `right(-30)`、`bottom(64)`（列表旁），占屏右侧
  26pt 让位区 + 30pt 机身留白；转轴圆心 local (26,16) 恰在屏右边框上（r10，先墨描边 2pt +
  机身黄内芯 + 中心 r3 墨点）；柄臂从圆心斜向握把顶，先 16pt 墨线再 12pt 机身黄内芯（留 2pt
  描边）；握把为 22×40 圆角 11 墨色胶囊 + 18×36 圆角 9 机身黄内芯 + 中间 18×2 墨横纹；
  握把右下偏移 4px 画 2px 格 50% 棋盘格硬投影。
- **柱图（`pixel_bars`）**：高度弹性（桌面 92 / 检查器 78）；实心柱 = 像素黑，过去柱 = 50% 棋盘格
  填充 + 2pt 实顶；零值保留 4px 基线；起点柱与最大柱顶用像素字（scale 2）标真实数值。
- **Bayer 壁纸（`bayer`）**：3px 格，按 4×4 Bayer 阈值在 `screen` 上打 `pixel` 像素；密度随纵向
  位置从顶部 0 增至底部 100%，仅设置页锁区出现一次（56px 高，圆角 4 裁切）。
- **像素挂锁（`padlock`）**：9×11 字模，`..#####..` 锁梁 + 实心 9×5 锁体；锁孔 = 上 2 行
  `###...###`（3 格宽圆孔）+ 下 2 行 `####.####`（1 格竖槽），最后一行 `#########` 封底，
  避免读成十字；单元测试锁死字模。
- **键帽（`keycap_face`）**：38px 高、圆角 8、2pt 墨描边；未选黄面 + 4px 墨黑下沿；选中墨黑底 +
  黄字 + Semibold；导航展开态含图标 + 中文标签，收起态只留图标（36px 方键）。

## 4. 移动规范到桌面的映射

| 规范移动屏 | GPUI 桌面映射 |
|---|---|
| boards | 仓库页：机身页头 + 反白分段 + 单块反射屏（反白状态条 → 第 1 名像素读数与真实状态柱图 → 系统菜单表）+ 摇柄 + 左侧键帽导航 |
| detail | 右侧检查器反射屏：反白状态条 + 像素名义头 + 大号落后像素数 + 真实柱图 + 说明 / 参数 / 链接 + 屏下键帽动作组 |
| ask | 令牌页：单块反射屏里的 01 添加 / 编辑表单与 02 已保存菜单列表 + 屏下 Ⓐ / Ⓑ 键位提示 |
| me | 设置页：单块反射屏 = 锁区（像素挂锁 + Bayer 壁纸一次）+ 偏好菜单行 + 关于行 + 屏下像素刻字 |
| 底部键帽 Tab | 左侧明黄侧栏三颗键帽（184/48 与共享布局一致）；选中的那颗按下去 |

## 5. 非 Playdate 回归保护

所有 Playdate 样式以 `palette.playdate.is_some()` 为界：共享组件（按钮 / 分段 / 输入框 / 页头 /
空态 / 工具键）与各页面（标题栏 / 侧栏 / 页脚 / 仓库页 / 表格 / 检查器 / 令牌页 / 设置页 /
浮层）都在其他皮肤分支之前或与其并列的独立判断里处理；`MetricLayout::PixelBoard`、
`PageHeaderStyle::Handheld`、`NumberStyle::Pixel` 新变体仅由共享注册表与 GPUI 使用，
其余端按 `==` 比较自然回退通用渲染；`SkinSpec.playdate` 在其他皮肤 SPEC 中全为 `None`。
`theme.rs` 的 `table_hover` / `table_active` 对 Playdate 回到屏面同色，避免黄色悬停漏进屏内。

## 6. 验证记录（2026-12-27）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets`：通过，本轮代码 0 warning。
- `cargo test -p gfs-skin -p github-fork-sync-gpui`：通过（gfs-skin 18 passed、GPUI 43 passed，
  含 `playdate_skin_matches_the_yellow_body_and_reflective_screen_baseline`、
  `pixel_font_covers_numbers_and_six_column_arrows`、
  `padlock_keyhole_is_three_wide_hole_then_one_wide_slot` 与
  `playdate_skin_maps_yellow_body_and_reflective_screen_tokens`）。
- `cargo build -p github-fork-sync-gpui`：成功。
- fixture 截图核对（`/.screenshots/`，隔离配置 `GFS_CONFIG_DIR=.tmp/playdate-one-<name>`，
  `skin: "playdate"`，`--fixture`，1180×760）：
  - `gpui-playdate-repos-light.png` / `gpui-playdate-repos-dark.png`：明黄机身页头与像素日期、
    键帽导航（选中按下去墨黑黄字）、反白分段、单块反射屏（24pt 反白状态条、最大落后数 12 像素
    大字、真实状态分布柱图：落后实心 + 其余 50% 抖动与 2pt 实顶、抖动分隔、系统菜单式 44px
    表格：像素名次与框像素图标、像素状态符与 `×N`、像素勾选框、行间 25% 点阵）、屏右侧摇柄
    （转轴骑边框、柄臂、胶囊握把 + 横纹 + 抖动硬投影）与检查器反射屏（反白状态条、大号落后
    像素数、真实落后 / 领先柱图、说明 / 参数 / 链接、屏下键帽动作组）；暗色关机态机身变暗、
    反射屏与像素黑不变；
  - `gpui-playdate-tokens-light.png` / `gpui-playdate-tokens-dark.png`：880px 居中列单块反射屏
    （反白状态条、屏内小框输入框、`保存令牌` 反白小键、抖动分隔、当前令牌整条反白行与
    显示 / 编辑 / 删除小键、`03 · 建议` 三条编号菜单）、屏下 Ⓐ 保存令牌提示与像素 TOKEN 刻字，
    Toast 为黄机身线稿小卡 + 按键字母 + 抖动硬投影；
  - `gpui-playdate-settings-light.png` / `gpui-playdate-settings-dark.png`：单块反射屏（反白
    状态条 + 像素版本号、像素挂锁 + 本机凭据、全 App 唯一的 4×4 Bayer 壁纸渐深地平线
    56px、屏幕内反白分段与线框选择器（皮肤选择器当前显示 Playdate）、关于行）、屏下像素刻字；
  - `gpui-playdate-empty-repos-light.png`：无 Token 空态（屏内像素钥匙图形 + 屏内说明 + 主键帽
    动作、右侧检查器空态）。
- 未单独做截图验证：鼠标点击切换皮肤 / 菜单 / 对话框 / 确认框（本机 GPUI 窗口输入注入受限），
  由单元测试与各分支代码路径核对。
- 残留说明：令牌页在桌面 760 高度下内容较短，屏按内容取高后下方仍有较大黄机身留白；已按
  ask 页补 `03 · 建议` 三条像素编号菜单缓解，属桌面端移动规范适配差异。
