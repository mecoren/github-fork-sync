# 需求：GPUI 苹果皮肤补齐 Liquid Glass 视觉语言

> 设计规范来源：受 Apple 设计语言启发的 DESIGN.md（iOS 26 Liquid Glass，
> `https://stringers.io/brands/md/apple.md`）与 4 屏移动端参考图
> `https://stringers.io/brands/refs-zh/apple.jpg`。
> 只借鉴色彩、字体、圆角、排版与材质语言，**不使用 Apple 的商标、Logo、品牌字体或原业务素材**。

## 1. 背景

共享 `gfs-skin` 已提供 `apple` 皮肤包（色板、形状、排版与 `MaterialTokens`），Rune 端已于
2026-12-23 按空气感玻璃语言渲染；但 GPUI 端当前只消费了色板、圆角与少数排版令牌，
`MaterialTokens` 未接入渲染：背景是平灰画布，卡片纯白无投影/受光描边，标题栏、侧栏、
分段、输入框与菜单仍是旧 Linear 控件，页头/详情标题未使用 Apple 排版令牌。
结果是设置里选了 Apple，界面仍「不够苹果」。

## 2. 目标

1. GPUI 在 `apple` 皮肤（`materials.glass_effect = true`）下渲染完整的空气感玻璃语言：
   - 空气网格底（`air` + `air-ice` / `air-silver` / `air-mint` 低对比光晕）；
   - 内容层近白半透明卡片（26pt 圆角、受光描边、极轻投影），内层同心 tile（12/16pt）；
   - 控制层玻璃材质（侧栏、标题栏搜索与圆钮、次级按钮、输入框、分段轨道、详情操作条、
     弹层、Toast）；
   - 墨色玻璃主操作与墨色分段选中胶囊，无 `#0071E3` 蓝色主操作；
   - 参考图比例：30pt Bold 页头 + 钛色副标题、28pt Semibold 指标数字、宽松表头/工具栏、
     34px 胶囊按钮、40px 分段轨道；中文保持系统字体栈（Segoe UI Variable + Microsoft YaHei UI）。
2. 保持桌面端信息架构与布局不变量：导航宽度 184/48、页面边距、详情栏夹取、表格行高与
   状态机计算不变；不照搬移动端底栏/单列。
3. 默认（Default）与 Nothing 皮肤视觉不变；非玻璃皮肤继续使用不透明表面回退。
4. 设置、令牌、弹层、对话框、菜单与 Toast 与仓库页使用同一套 Apple 材质与圆角。

## 3. 验收

- `cargo fmt --check`、`cargo clippy -p github-fork-sync-gpui --all-targets`、
  `cargo test -p github-fork-sync-gpui --lib`、`cargo build -p github-fork-sync-gpui` 通过。
- fixture 截图核对（仅写入 `/.screenshots/`）：
  - Apple 亮/暗仓库页（含详情栏与玻璃操作条）、令牌页、设置页、空态；
  - Default / Nothing 暗色仓库页与改动前一致（不出现空气网格、投影或控件尺寸变化）。
- 宽窗口下分段胶囊显示标签与计数，选中项为墨色玻璃胶囊；窄表格退化为图标胶囊。
- 不新增第三方依赖，不改动其他 UI 端。
