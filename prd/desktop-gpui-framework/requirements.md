# 需求：GPUI 新增 Framework 皮肤（工程纸 + 墨线 + 装配槽位）

> 设计规范来源：受 Framework 设计语言启发的 DESIGN.md（`https://stringers.io/brands/md/framework.md`）
> 与 4 屏移动端参考图（`https://stringers.io/brands/refs-zh/framework.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Framework 的商标、Logo 或原业务素材**，
> 产品界面不出现「Framework」以外的品牌图形或业务素材。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` 四套皮肤；本轮把
Framework-inspired 的「冷白工程纸 + 细墨线 + 每屏唯一工业橙」设计语言沉淀为共享
`framework` 皮肤，并在 GPUI 端按原生组件完整落地。

## 2. 目标

1. `crates/gfs-skin` 新增 `framework` 皮肤包（存储 ID `framework`，显示名 `Framework`，
   排序 40）：
   - 亮色数值对齐规范色彩表（paper `#F4F6F8` / sheet `#FFFFFF` / well `#E9EDF1` /
     grid `#E1E5EA` / line `#B9C0C8` / steel `#D3D8DE` / ink `#15181C` /
     graphite `#565D66` / mute `#8A929B` / orange `#F45A27` / orange-ink `#C8431A` /
     orange-wash `#FDEBE3` / ok `#2E8B57`），暗色为规范第 7 节的「蓝图负片」反相；
   - 链接、选中、焦点、进度统一用 ink，**橙色只做每屏唯一的「当前 / 被换上的那一件」**；
   - 形状：图纸面板 12 / 槽位 6 / 标签 4 / 菜单 8 / 指标带 140；GPUI 按钮统一走槽位圆角 6
     （与皮肤选择器 / 输入槽同款，不退回 999 胶囊）；
   - 图形：新增 `MetricLayout::SlotStrip`（四槽位装配带）、`PageHeaderStyle::Labeled`；
   - 排版：新增 `FontWeightToken::Semibold`，页标题 28 Semibold、详情名 17 Semibold、
     对话框 / 空态标题 17 Semibold，标注走等宽 10.5，说明 13–15；
   - 新增 `FrameworkTokens`：steel、orange、orange_ink、orange_wash、ok、contact
     （`0 1 0 rgba(21,24,28,.06)` 接触线阴影）。
2. GPUI `theme.rs` 映射 Framework 色板与组件令牌，新增 `FrameworkSkin` 运行时与
   `contact_shadow()`；表头 40 / 工具栏 48 / 行高 40（仅 Framework 派生）。
3. GPUI 各页面按 Framework 语言渲染（仅 `framework` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：工程纸标题栏（ink 轮廓模块卡品牌块 + `TOKEN` 料号标签 + well 搜索槽）、
     `PAGES` 侧栏（选中 = sheet 底 + ink 轮廓「已装槽位」+ 等宽序号）、纸面状态栏；
   - 仓库页：页头 mono 标注 + 28 Semibold 标题 + 图签（DWG/PCS/REV）+ ink 主按钮；
     点阵图纸「装配带」先画 A–D 四个固定槽位（当前槽为唯一橙色实心槽，空槽为 well 底
     斜线阴影 + 「+」），再放巨型 40 Medium「落后上游」数字与 2pt 细轨；表格为规格表式
     0.5pt 横线行、无竖线无斑马纹、40px 行高、模块卡图标、ink 状态点（ok 只给最新/已同步，
     异常用 ink 告警不引入红色）；选中仓库行 = orange-wash 底 + 2pt 橙线 + 橙色模块卡；
     检查器含等宽眉题、料号式 PRIVATE/PUBLIC、规格表链接行与槽位式操作按钮；
   - 令牌页 / 设置页：20px 页边距、880px 居中列、`01` 槽位代号、输入槽面板、分组标注 +
     等宽计数；当前令牌行是唯一橙色陈述；设置控件为 well 轨道 + ink 描边 sheet 选中键
     与输入槽式选择器；
   - 空态 / 加载态：斜线阴影空槽；浮层：sheet + 发丝线 + 仅接触线阴影（菜单 / Toast /
     对话框），无毛玻璃、无大投影；
   - 按钮：统一槽位圆角 6、高 34（与设置页皮肤选择器 / 输入槽同款）——主按钮 ink 填充白字、
     次/选中按钮 sheet 底 + line 1px 描边、幽灵键透明、危险操作 ink 填充；禁用态 40% 不透明度；
     页头、检查器、令牌、设置、空态与对话框的按钮全部走同一套规则，无 999 胶囊。
4. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 Framework 选项，只按
   共享色板、圆角与排版通用渲染；本轮不修改其他 UI 端代码。
5. 不新增第三方依赖；不改变窗口几何、布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（0 warning）。
- `cargo test -p gfs-skin -p gfs-settings -p github-fork-sync-gpui` 通过
  （新增 `framework_skin_matches_the_engineering_sheet_baseline`、
  `framework_skin_maps_engineering_paper_and_orange_tokens`、
  `framework_and_figma_buttons_follow_their_field_radius`）。
- `cargo check --workspace` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`）：
  - `gpui-framework-repos-light.png` / `gpui-framework-repos-dark.png`；
  - `gpui-framework-tokens-light.png` / `gpui-framework-tokens-dark.png`；
  - `gpui-framework-settings-light.png` / `gpui-framework-settings-dark.png`。
- 设置页皮肤下拉可选「Framework」并持久化到共享 `settings.json` 的 `skin` 字段。
