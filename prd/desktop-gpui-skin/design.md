# 设计：GPUI 桌面端皮肤系统（阶段一）

## 1. 模型

```text
(SkinId × ThemeMode) ──resolve──> Palette {
    colors / action / status / dot / paper / red,
    ShapeTokens,
    MotifTokens,
    dark,
}
```

- `SkinId`：`Default | Mono`，对应共享设置 `SkinPref`。
- `ThemeMode`：继续由 `System / Light / Dark` 解析，皮肤不干预明暗决策。
- `Palette`：当前皮肤在当前明暗下的解析结果，保持 `Copy`。所有 UI 渲染函数继续接收 `&Palette`，不新增全局查找或额外参数。
- `Palette::current(cx)` 的线程局部缓存键由 `(ThemeMode, primary)` 改为 `(SkinId, ThemeMode)`；切换皮肤后键必变，不会读取旧色板。
- 当前皮肤通过 `theme::apply(skin, mode, window, cx)` 写入 GPUI 全局；该函数是唯一同时更新 GPUI Kit `Theme` 与自绘令牌的位置。

## 2. 文件与职责

| 文件 | 职责 |
|---|---|
| `apps/desktop-gpui/src/skin.rs` | `SkinId`、`ShapeTokens`、`MotifTokens`、单色皮肤双模式色板常量与解析辅助；不依赖 UI 组件 |
| `apps/desktop-gpui/src/theme.rs` | `Palette` 扩展、皮肤解析、缓存、`theme::apply`、GPUI Kit 主题同步、字体辅助 |
| `apps/desktop-gpui/src/ui/*.rs` | 使用 `palette.shape` / `palette.motif`，移除本地圆角常量与按皮肤 ID 的分支 |
| `crates/gfs-settings/src/lib.rs` | `SkinPref` 与 `Settings.skin`（`#[serde(default)]`） |
| `crates/gfs-session/src/lib.rs` | `set_skin`：写设置、保存、标脏 Settings |
| `apps/desktop-gpui/src/app.rs` | `set_skin`：更新会话设置并调用 `theme::apply` |
| `apps/desktop-gpui/src/ui/settings_page.rs` | 「通用」分组新增「皮肤」分段选择 |
| `apps/desktop-gpui/src/lib.rs` | 启动时读取已保存皮肤并传给 `theme::apply` |

## 3. 形状令牌（`ShapeTokens`）

| 字段 | Default | Mono | 用途 |
|---|---|---|---|
| `panel_radius` | 14 | 26 | 数据面板、详情栏、对话框、设置分组 |
| `control_radius` | 8 | 999 | 按钮、输入框、浏览器选择、导航项 |
| `segment_track_radius` | 9 | 999 | 分段轨道 |
| `segment_pill_radius` | 7 | 999 | 分段选中滑块 |
| `chip_radius` | 6 | 999 | 属性 chip、标签、Token 当前徽标 |
| `row_icon_radius` | 7 | 999 | 列表行图标块（Mono 为圆形） |
| `menu_radius` | 12 | 16 | 令牌菜单、表头/行右键菜单、子菜单容器 |
| `menu_item_radius` | 6 | 8 | 菜单项与子菜单项 |
| `table_radius` | 6 | 4 | 表格表头命中层与数据行 |
| `toast_radius` | 12 | 999 | Toast 胶囊 |
| `checkbox_radius` | 4 | 4 | 16px 复选框 |
| `metrics_height` | 96 | 116 | 概览指标区高度（Mono 为点阵读数预留） |
| `flat` | false | true | 是否禁用投影（Mono 全平面） |

以下尺寸保持为现有布局常量，不随皮肤变化，避免影响 GPUI 与状态机共享的几何计算：`TITLEBAR_HEIGHT`、`NAV_WIDTH`、`NAV_RAIL`、`PAGE_PADDING`、`DETAILS_WIDTH`、`ROW_HEIGHT=40`、`HEADER_HEIGHT=36`、`TOOLBAR_HEIGHT=44`。

## 4. 图形策略（`MotifTokens`）

通用组件按策略枚举分支，页面只传语义数据，不判断皮肤 ID。

| 字段 | Default | Mono | 落地 |
|---|---|---|---|
| `status_symbol` | `Semantic` | `Monochrome` | 单色点/环/描边方块/细环 |
| `empty_state` | `Icon` | `DotDisc` | 列表空态用 9×9 点阵圆盘；详情空态改用无红点的圆形图标，避免同屏两个红点 |
| `metric_layout` | `InlinePanel` | `WidgetTiles` | 四块独立 26px tile，10px 间距 |
| `number_style` | `Text` | `DotMatrix` | 5×7 点阵数字；超长或含不支持字符时回退等宽/展示字体 |
| `inverted_surface` | `None` | `Paper` | 仓库页「落后上游」为全屏唯一反白块 |
| `page_header` | `Plain` | `Labeled` | 等宽英文眉题 + `( N )` 计数；详情栏加 `REPOSITORY` 眉题与 Light 名称 |

### 4.1 点阵组件（`ui/dot_matrix.rs`）

- 5×7 字模：`0-9`、`×`/`x`/`X`、`:`、`-`、`.`；`0` 为椭圆无斜线。不支持的中文、逗号等不丢字符，
  由调用方检测 `supports()` / `dot_number()` 返回 `None` 后回退文本。
- 点径与点距：指标默认 dot 4 / gap 1.5（7 行高 37px）；5 位以内用默认档，6 位数降到
  dot 3.5 / gap 1.2，7 位以上回退文本。未亮点始终绘制 `dot_off`。
- 点阵圆盘：9×9 网格、`dx² + dy² <= 18` 掩码（61 个点），中心 `red`，其余 `dot_off`，
  空白格透明占位；scale 1.15 用于桌面空态。
- 三点加载：5px 点、透明度 1.0 / 0.55 / 0.25，替代单色皮肤的旋转环。

### 4.2 页面配方与红色预算

- **仓库页**：`REPOSITORIES` 眉题 + Light 28 标题 + `( N )` 计数；四块指标 tile 依次为
  反白「落后上游」（点阵 + 红点）、「已选 Fork」（点阵）、「仓库总数」「Fork 数」（展示字体）。
  全屏最多 2 个点阵读数、1 块反白。红点只在 `repos > 0` 且当前筛选结果非空时出现；无 Token
  或筛选为空的空态由点阵圆盘中心红点承担，此时指标区红点关闭。详情栏、表格、工具栏无红。
- **令牌页**：`TOKENS` 眉题 + 计数；当前 Token 行左侧红点 + 反白「当前」胶囊，其余行左侧用
  `dot_off`；空列表使用点阵圆盘空态。输入框、保存按钮均为胶囊，不再引入第二个红色。
- **设置页**：`SETTINGS` 眉题；分组圆角 26、分段胶囊、无阴影、无红色。
- **详情栏**：`REPOSITORY` 眉题，仓库名 Display Light 20，Private 标签为反白胶囊，状态符号单色；
  未选择仓库时使用圆形线稿图标而非点阵圆盘，避免与列表空态形成两个红点。
- **对话框/Toast/菜单**：对话框标题 Light 20；危险确认只让确认按钮使用红色，危险图标在单色
  皮肤下改为 `ink`；Toast 为反白胶囊且无红色；菜单 16px 圆角、无阴影，悬停用 `surface1` 与
  容器 `surface2` 区分。标题栏与状态栏保持纯画布与发丝线。

## 5. 色板映射

### 5.1 单色皮肤（`skin::mono_palette(dark)`）

| Palette 字段 | 深色 | 浅色 |
|---|---|---|
| `canvas` | `#000000` | `#F4F4F4` |
| `surface1`（tile） | `#181818` | `#FFFFFF` |
| `surface2`（tile2） | `#232323` | `#EDEDED` |
| `hairline` / `hairline_strong`（rule） | `#2C2C2C` | `#D8D9D9` |
| `ink` | `#FFFFFF` | `#0A0A0A` |
| `ink2`（muted） | `#B1B3B3` | `#595A5A` |
| `ink3`（faint） | `#6F7070` | `#6F7070` |
| `dot_off` | `#2A2A2A` | `#D8D9D9` |
| `red` | `#E5162F` | `#C8102E` |
| `paper` / `on_paper` | `#F4F4F4` / `#000000` | `#181818` / `#F4F4F4` |
| `paper_dot_off` | `#D8D9D9` | `#2A2A2A` |
| `hover` / `press` | `#202020` / `#2F2F2F` | `#EDEDED` / `#DEDEDE` |
| `scrim` | 黑色 77% | 黑色 43% |
| `scroll_thumb` / hover | `#3C3C3C` / `#6F7070` | `#B1B3B3` / `#6F7070` |

语义映射：

- `accent` / `accent_ink` = `ink`（选中、进度、焦点、链接都回到单色）；
- `on_accent` = `on_paper`；
- `action` / `on_action` = `paper` / `on_paper`（主按钮为反白胶囊）；
- `ok` / `warn` = `ink2` / `ink`（常规状态单色）；
- `urgent` = `red`、`on_urgent` = `on_paper`（仅危险操作或指定的唯一红色信号使用）；
- `flyout` = `surface2`，`tip` = `paper`（阶段二可调整）。

### 5.2 默认皮肤

继续读取 `resources/theme.json`，`Palette` 新字段按现有语义补齐：`dot_off = ink3@35%`、`red = urgent`、`paper = ink`、`on_paper = canvas`、`paper_dot_off = canvas`、`action = accent`、`on_action = on_accent`。默认视觉与改造前一致。

## 6. GPUI Kit 同步

`theme::apply` 在调用 `Theme::change` 后一次性写入：

- 语义色：`background = canvas`、`foreground = ink`、`surface = surface1`、`primary = action`、`primary_foreground = on_action`、`accent = surface2`、`border = hairline`、`input = surface1`、`ring = accent_ink`、`selection = accent@28%`、`destructive = urgent`。
- 旧色：`popover = flyout`、`list/group_box/input = surface1`、`list_hover = hover`、`link = accent_ink`、`table` 系列（Default 保持透明表头/无分隔；Mono 使用 hairline 行分隔、tile2 悬停/选中）、`button` 系列、`overlay = scrim`、`title_bar`（Default 透明；Mono 为 canvas）与 `title_bar_border`（Mono 为 hairline）。
- 圆角：`theme.radius = control_radius`、`theme.radius_lg = panel_radius`。
- 阴影：Mono 将语义阴影置空，并在自绘浮层的 `.shadow_lg()` 调用处按 `!palette.shape.flat` 条件跳过；Default 保持现状。
- 滚动条：颜色来自 `Palette.scroll_thumb*`；Mono 仍为细滑块，轨道透明。

窗口底色：根视图始终绘制 `palette.canvas`，Mono 为不透明纯黑/纸白；沿用现有窗口创建与 Mica 配置，不新增平台窗口接口。

## 7. 切换与持久化

```text
settings_page「皮肤」分段
  -> ForkSyncApp::set_skin(SkinPref)
     -> Session::set_skin -> settings.skin = value; save(); mark(Settings)
     -> theme::apply(value, resolve_theme(settings.theme, window), window, cx)
     -> self.after(effects, cx) // 根视图重绘
```

- 启动：`lib.rs` 先读 `settings_store.value.skin`，在 `theme::apply` 时使用；`--theme` 仍只覆盖本次运行的明暗。
- 切换：`theme::apply` 先写入当前皮肤全局，再更新 GPUI Kit 主题并触发窗口重绘；`Palette::current` 以新皮肤为缓存键生成解析结果。
- 异常/旧配置：`Settings` 的 `#[serde(default)]` 与 `SkinPref::default()` 使缺失字段回退 `Default`；枚举按 `lowercase` 序列化为 `default` / `nothing`。

## 8. 设置页

「通用」分组第一行：

- 标题：皮肤
- 说明：切换整套色彩、圆角与图形语言
- 控件：`widgets::segmented`，选项「默认」「Nothing」，ID 分别为 `skin-seg-default` / `skin-seg-mono`，当前值来自 `app.settings.value.skin`。

## 9. 验证

- 单测：`gfs-settings` 旧 JSON 缺 `skin` 回退默认、保存/读取往返；`theme` 默认令牌断言继续通过，新增 Mono 深/浅色板断言与形状令牌断言。
- 截图：改造前默认皮肤基线；改造后默认皮肤在 1180×760 暗/亮仓库、令牌页无差异，设置页仅新增一行；Mono 只验证令牌/圆角切换与无阴影，暂不验收点阵图形。
- 命令：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、`cargo build -p github-fork-sync-gpui`。

## 10. 阶段一验证记录（2026-12-23）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy --workspace --all-targets`：通过（其余端既有 warning 不变）。
- `cargo check --workspace`：通过。
- 单测：`gfs-settings` 8 passed、`gfs-session` 21 passed、`github-fork-sync-gpui` 18 passed。
- `cargo test --workspace`：`github-fork-sync-cpui` 与 `github-fork-sync-iced` 各有一个既有的
  GPUI 主题基线快照断言失败（`light.on-accent` 与 theme.json 版本不一致，本轮未改 `theme.json`
  或两端代码）；排除这两端后 workspace 其余测试全部通过。
- fixture 截图（`/.screenshots/`）：默认皮肤暗/亮仓库页、默认设置页、单色皮肤暗/亮仓库页、
  单色设置页、单色亮色令牌页。默认皮肤的色板与形状常量保持原值（单测断言），仓库页视觉核对
  通过；未保存改造前同窗口截图做逐像素 diff，设置页新增“皮肤”行属于预期变化。
- 持久化：用 `GFS_CONFIG_DIR` 临时目录写入 `"skin":"mono"` 启动后，窗口保存设置仍保留
  `"skin":"mono"`，再次启动仍为单色皮肤。
- 未验证：当前桌面会话的 Win32 鼠标注入对 GPUI 窗口无效，设置页点击切换未做自动化回归；
  切换代码与 `set_theme` 共用 `theme::apply`、`cx.refresh_windows()` 与 `after()` 通知路径，
  并额外通知表格/输入框实体重绘。

## 11. 阶段二验证记录（2026-12-23）

- `cargo clippy -p github-fork-sync-gpui --all-targets`：通过（无 warning）。
- `cargo test -p github-fork-sync-gpui --lib`：23 passed，新增点阵字模、零字形、点阵尺寸、
  圆盘掩码（61 点 + 中心红点）与点阵档位测试。
- fixture 截图（`/.screenshots/`）：`nothing2-mono-dark-repos-fresh.png`、
  `nothing2-mono-light-repos.png`、`nothing2-mono-dark-tokens-fresh.png`、
  `nothing2-mono-light-tokens.png`、`nothing2-mono-dark-empty-fixed.png`、
  `nothing2-mono-dark-narrow.png`（980×640）、`nothing2-mono-dark-scale125.png`（字号 125%）、
  `phase2-default-dark-repos-fresh.png`（默认皮肤回归）。
- 规则核对：仓库页 2 个点阵（落后上游/已选 Fork）、1 个反白块、反白块唯一红点；令牌页仅当前
  Token 行红点 + 反白「当前」徽标；无 Token 空态仅点阵圆盘中心红点（详情空态改为无红点圆形图标）；
  设置/详情/状态栏/标题栏无红；980×640 与 125% 字号下指标 tile、页头与矩阵读数不裁切。
- 默认皮肤仓库页与阶段一一致，未受新页面配方影响。
