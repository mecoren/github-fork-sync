# 设计：GPUI 苹果皮肤材质与排版落地

## 1. 分层

GPUI 与 Rune 共用同一份 `gfs-skin` Apple 令牌，不新增皮肤字段：

```text
Palette（theme.rs，Copy）
  colors / shape / motif / typography / components（共享令牌映射）
  materials：air_ice / air_silver / air_mint / layer / rim / glass × 4 / ink_rim / jade / ember / shadow
  glass_effect（仅 Apple 为 true）
  surface（layer 叠在 canvas 上的不透明合成色，供表头/列缘覆盖）
```

- `Palette::resolve` 读取 `resolved.materials` 与 `resolved.components`，转换为 `Hsla`；
  非玻璃皮肤由 `MaterialTokens::from_palette` 回退为不透明表面且 `glass_effect = false`。
- 新增样式方法（仅在 `glass_effect` 时启用材质，否则输出与改造前一致的不透明面板/控件）：
  - `card()`：26pt 圆角 + `layer` 填充 + 受光描边 + `y 8 / blur 18` 投影；
  - `glass_bar(radius)`：`glass_strong` 半透明面 + 受光描边 + 柔和阴影（侧栏、操作条、弹层）；
  - `glass_control(radius)`：`glass` 浅面 + 受光描边（按钮、输入框、玻璃圆钮）；
  - `tile_radius()` / `tile_radius_lg()`：26 − 14 = 12、26 − 10 = 16 的同心圆角。
- GPUI 无径向渐变与背景模糊，空气网格用三层极低对比斜向线性渐变（冰蓝上、薄荷右下、
  暖银左下）近似；玻璃以半透明染 + 顶部 1px 内高光（inset `BoxShadow`）+ 柔和投影表达。

## 2. 页面映射

| 区域 | Apple 处理 |
|---|---|
| 根视图 | 画布 `#F3F4F6` 上叠 `widgets::air_mesh`；其他皮肤只铺画布 |
| 标题栏 | 透明底；左侧 30px 图标井 + 15pt 应用名 + 当前 Token；中间 36px 玻璃搜索胶囊；右侧 36px 玻璃圆钮（主题切换 + 最小化/最大化/关闭，关闭悬停余烬色），保留原生 Snap Layouts 命中区 |
| 侧栏 | 悬浮玻璃面板（展开 inset 10 / 收起 3，面板内边距 8/3，26pt 圆角）；选中项为组件令牌的墨色胶囊（暗色反相浅胶囊）；底部 Token 入口为玻璃胶囊；Token 菜单 20pt 圆角 + tile 选中行 |
| 页头 | 30pt Bold Display 标题 + 13pt 钛色副标题；右侧操作组为玻璃胶囊按钮；`( N )` 与眉题只在 Nothing 出现 |
| 指标带 | `metrics_height = 108` 内容卡片内嵌四块 16pt tile；12pt 标签 + 28pt Semibold 大数字 + 12pt 说明；语义点保持总数/Fork/落后/已选口径 |
| 仓库表 | 表格面板改用 `card()`；工具栏 54px（12px 边距），表头 44px；分段控件为 40px 轨道 + 34px 选项，选中项为墨色玻璃胶囊（暗色反相）、未选项钛色 medium；行高 40px 保持不变，名称 14pt medium、表头 12.5pt medium |
| 详情栏 | `card()` + 头部 18pt Bold 名称（Public/Private 移入 tile chips，避免窄栏截断）；状态框与链接组为 16pt tile；底部操作条改悬浮胶囊玻璃条（打开/检查玻璃胶囊 + 同步墨色主胶囊） |
| 令牌页 | 添加面板与已保存列表改用 `card()`；输入框为 36px 玻璃胶囊；当前 Token 徽标为 tile 胶囊 |
| 设置页 | 分组改用 `card()`，行内边距 18/14，标题 14.5pt medium；分段胶囊与下拉选择器统一为 34px 玻璃控件 |
| 对话框 / Toast / 菜单 | 对话框 `layer_strong` + 强投影；Toast `toast_bg` 胶囊 + 强投影；菜单 `menu_bg` 20pt 圆角 + 强投影，悬停用 `menu_hover` |
| 空态 / 加载态 | 64px 玻璃圆球 + 23pt Bold 标题 + 13pt 钛色说明；表内空态与详情空态共用 |

## 3. 布局不变量

- `gfs-state::layout` 的导航/页边距/详情夹取/表格计算常量不改；`TITLEBAR_HEIGHT=48`、
  `NAV_WIDTH=184`、`NAV_RAIL=48`、`ROW_HEIGHT=40` 不变。
- GPUI 局部工具栏高度（Apple 54）与表头高度（Apple 44）由 `theme::toolbar_height()` /
  `theme::header_height()` 派生，非 Apple 仍为 44/36。
- 控件高度由 `widgets::control_height()` 派生（Apple 34，其余 30）；输入框 Apple 36、其余 32。
- 按钮/输入/分段/菜单的 Apple 颜色直接使用共享 `ComponentColors`（choice、nav、input、toast、menu）。

## 4. 非 Apple 回归保护

所有新样式都以 `palette.glass_effect` 为界；Default / Nothing 走原有分支，色值、圆角、
高度、字号、阴影与悬停行为保持原样。截图核对 Default / Nothing 暗色仓库页与改造前一致。

## 5. 验证（2026-12-23）

- 单测新增：`theme::tests::apple_skin_exposes_liquid_glass_materials`、
  `blend_over_composites_translucent_layer_on_opaque_base`；GPUI 18 tests 通过。
- 截图（`/.screenshots/`）：`gpui-apple-repos-light-v2.png`、`gpui-apple-repos-dark.png`、
  `gpui-apple-tokens-light-v2.png`、`gpui-apple-tokens-dark.png`、
  `gpui-apple-settings-light-v2.png`、`gpui-apple-settings-dark.png`、
  `gpui-apple-empty-light.png`、`gpui-apple-repos-light-wide.png`、
  `gpui-default-repos-dark-v2.png`、`gpui-nothing-repos-dark-v2.png`。
- 未验证：弹层/对话框/Toast 的鼠标交互截图受本机 GPUI 输入注入限制，按渲染分支与单元测试核对。
