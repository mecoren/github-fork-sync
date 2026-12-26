# 需求：GPUI 新增 Feishu 皮肤（清透青蓝协同文档）

> 设计规范来源：受 飞书 Lark 设计语言启发的 DESIGN.md（`https://stringers.io/brands/md/feishu.md`，
> v3.1 定稿，含 v2 / v3 / v3.1 规则）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/feishu.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 飞书 Lark 的商标、Logo 或原业务素材**，
> 产品界面不出现 飞书 / Lark 品牌图形或业务素材。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` / `framework` 五套皮肤；本轮把
受 飞书 Lark 设计语言启发的「白纸、蓝字链接、高亮块、多维表格字段与彩色浅底深字标签——清透、
有序、像工具一样可靠」设计语言沉淀为共享 `feishu` 皮肤，并在 GPUI 端按原生组件完整落地。

## 2. 目标

1. `crates/gfs-skin` 新增 `feishu` 皮肤包（存储 ID `feishu`，显示名 `Feishu`，排序 50）：
   - 亮色数值对齐规范色彩表（画布 `#F7F9FC` / 白纸 `#FFFFFF` / 控件 `#F0F2F5` /
     线 `#DEE0E3` / 字 `#1F2329` / 次字 `#646A73` / 元信息 `#8F959E` / 主蓝 `#3370FF` /
     青 `#00D6B9` / 青深 `#00A28E` / 深靛 `#133C9A` / 淡紫 `#8E6CFF` / B50 `#F0F4FF` /
     B100 `#E1EAFF` / wathet `#EBF1FF` / 青浅底 `#D9F5F0` / 橙标签 `#FFF1E5` + `#DE7802` /
     紫标签 `#F2EDFF` + `#7F3BF5` / 红标签 `#FFECE8` + `#D83931` / 卡片描边 `#E4E6EA` /
     行线 `#EFF0F1`）；暗色为同结构反相（设计规范只定义亮色，应用保留暗色主题）；
   - 形状：卡片 12 / 按钮与输入框 8 / 标签 4 / 头像与图标 10 / 菜单 10 / 指标带 104，
     `flat = true`；
   - 图形：新增 `MetricLayout::DocCards`（仪表盘指标卡）、`PageHeaderStyle::Document`
     （文档头）；状态符号语义色；
   - 排版：页标题 26 Semibold、详情名 18 Semibold、空态标题 16 Medium、对话框 18 Semibold；
   - 新增 `FeishuTokens`：primary、teal、teal_ink、indigo、ai_lilac、blue_wash、blue_tint、
     wathet、teal_wash、orange_wash、orange_ink、purple_wash、purple_ink、red_wash、red_ink、
     card_border、line_soft、aura_blue / aura_teal / aura_lilac（晨雾光晕）、card_shadow、
     float_shadow。
2. GPUI `theme.rs` 映射 Feishu 色板与组件令牌，新增 `FeishuSkin` 运行时与 `card_shadow()` /
   `float_shadow()`；表头 40 / 工具栏 48 / 行高 44（仅 Feishu 派生）；卡片为白纸底 + 1px
   `#E4E6EA` 描边 + 极轻阴影。
3. GPUI 各页面按 Feishu 语言渲染（仅 `feishu` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：根视图蓝 / 青 / 淡紫三团晨雾光晕（只做背景、不参与布局）；白纸标题栏 + 主蓝
     品牌块 + 应用名 + 当前 Token 浅蓝软标签 + 白底主蓝焦点搜索框；透出光晕的侧栏（选中项
     白纸卡片 + 主蓝图标/文字、底部白纸 Token 卡片）；白纸页脚 + 细进度轨 + 蓝 / 青 / 深靛
     24×3 三段色条签名；
   - 仓库页：文档头（面包屑 `GitHub Fork 同步 > 仓库` → 36px 主蓝图标 + 26 Semibold 标题 +
     元信息行 + `共 N 项` 蓝标签 + 右侧按钮）；B50 高亮块 Callout 今日概览；四张仪表盘指标卡
     （彩色 22px 图标块 + 12 Medium 字段名 + 24 Semibold 数字 + 注释，落后上游数字用深靛）；
     仓库表为 44px 行高、无竖线的多维表式列表（浅底深字状态标签、圆角彩色图标块、`@owner`
     B100 提及胶囊、选中行 B50 + 2pt 主蓝竖线 + 实心主蓝图块、2pt 主蓝下划线视图标签）；
   - 检查器：白纸卡片 + 64px 清透青蓝硬边封面 + 图标压边 50%（3pt 白环与轻影）、18 Semibold
     仓库名、@提及 + 状态标签 + 公开/私有标签、引用块描述（左 2pt 线）、Callout 状态详情、
     两列字段网格（默认分支 / 语言 / Stars / 最近提交）与主蓝链接行、底部蓝描边 + 实心主按钮；
   - 令牌页 / 设置页：18px 页边距、880px 居中列；令牌页为 wathet 浅蓝卡片头（`TOKEN ·
     新增凭据`）消息卡片 + 白底输入框 + 当前令牌 B50 行 / 主蓝竖线 / 青色「当前」标签 + B50
     说明 Callout；设置页为「外观与偏好」分组（32px 彩色图标块行 + 下划线分段 / 蓝描边选择器）
     与「关于」分组 + 三段色条签名；
   - 空态 / 加载态：浅蓝圆角图标块 + 16 Medium 标题 + 13 说明；浮层：白纸卡片 + 发丝线 +
     浮层投影（菜单 / Toast / 对话框），菜单当前项主蓝勾选。
4. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 Feishu 选项，只按共享色板、
   圆角与排版通用渲染；本轮不修改其他 UI 端代码。
5. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui` 通过（新增
  `feishu_skin_matches_the_morning_mist_document_baseline`、
  `feishu_skin_maps_morning_mist_and_tag_tokens` 与 Feishu 按钮圆角 / 控件高度回归断言）。
- `cargo check --workspace -j 2` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`）：
  - `gpui-feishu-repos-light.png` / `gpui-feishu-repos-dark.png`；
  - `gpui-feishu-tokens-light.png` / `gpui-feishu-tokens-dark.png`；
  - `gpui-feishu-settings-light.png` / `gpui-feishu-settings-dark.png`。
- 设置页皮肤下拉可选「Feishu」并持久化到共享 `settings.json` 的 `skin` 字段。
