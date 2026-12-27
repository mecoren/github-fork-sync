# 需求：GPUI 新增 Figma 皮肤（参考 Tauri 端「画布 + 检查器」视觉体系）

> 设计规范来源：受 Figma 设计语言启发的 DESIGN.md（`https://stringers.io/brands/md/figma.md`）
> 与 4 屏移动端参考图（`https://stringers.io/brands/refs-zh/figma.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Figma 的商标、Logo 或原业务素材**，
> 产品界面不出现「Fig」字样。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` 三套皮肤；Tauri 端整套界面采用
受 Figma 启发（inspired by Figma）的「画布 + 检查器」视觉体系，但 GPUI 的设置页没有
可选用的 Figma 皮肤。本轮把 Tauri 端的色彩、字体、圆角与排版语言沉淀为共享
`figma` 皮肤，并在 GPUI 端按原生组件完整落地。

## 2. 目标

1. `crates/gfs-skin` 新增 `figma` 皮肤包（存储 ID `figma`，显示名 `Figma`）：
   - 亮色数值对齐规范 v2 色彩表，暗色为同结构反相；
   - 形状：卡片 16 / 按钮胶囊 999（选择器另用字段圆角 5；GPUI 的 Figma 主/次级/选中
     按钮与选择器同用字段圆角 5）/ UI3 分段轨 8 +
     选中块 6 / 字段 5 / 菜单 12 / 画框 12 / 图标块 = 边长 × 0.25 / 画布带高 174 /
     表头 52 / 行高 30；
   - 图形：语义五原件状态点、`CanvasBand` 指标布局、带框名的页头、详情检查器眉题；
   - 排版：页标题 34 Light、详情名 20 Regular、对话框/空态标题 15 Medium、
     巨型数字 48 Regular（GPUI 无字距 API，负字距以 Light/Display 近似）；
   - 新增 `FigmaTokens`：点阵色、`select-tint`、`measure` / `lime`、五原件光标色、
     七组产品图标块（蓝/紫/粉/绿/橙/靛/石板）、勾选行底色与浮动阴影色。
2. GPUI `theme.rs` 映射 Figma 色板与组件令牌，新增 `FigmaSkin` 运行时结构与
   `card()` / 浮动阴影 / 画框阴影辅助；表头与工具栏高度、表格行高按皮肤派生。
3. GPUI 各页面按 Figma 语言渲染（仅 `figma` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：白底发丝线标题栏（黑色 24px 品牌图标块 + 发丝线分隔的 Token + `board`
     搜索框 + 32×32 圆角 caption）、`PAGES` 导航（36px 项、选中 `select-tint` + 蓝色
     3×16 指示条）、底部 Token 入口用 20px 产品图标块、白底状态栏；
   - 仓库页：页头操作按钮（重新加载 / 检查状态 / 同步选中）与设置页皮肤选择器同款的
     字段按钮——`board` 填充、字段圆角 5、无描边、`ink` 文字，悬停 `control_hover`、
     按下 `press`，禁用态整体 40% 不透明度；通栏点阵画布带（框名「仓库概览」+ 白画框 + 被蓝色选框贴住的巨型
     「落后上游」+ 四角方手柄 + `behind / repos` 尺寸标签 + 紫色光标「你」+ 三枚
     `board` 属性字段）；白色圆角 16 工作区卡片；52px 表头带列汇总；30px 行高、
     7 色产品图标块、7px 状态点、`select-tint` 选中行 + 3px 蓝条；`INSPECTOR` 检查器
     （28px 图标块、20px 仓库名、26px/20px 垂直密度按 30/40/48 桌面换算、chip、
     `board` 地址字段、评论式评论卡与三枚字段按钮（打开 / 检查 / 同步均为 `board` 填充、
     字段圆角 5、无描边））；
   - 令牌页 / 设置页：铺满点阵画布 + 居中 844px 画框堆栈（框名 11px `ink-3`、
     白画框圆角 12 + 浅阴影）、字段按钮主操作、评论卡与底部版本铭牌；
   - 弹层：对话框 440/24/16、Toast 360/16 + 浮动阴影、菜单 12px 圆角 + 发丝线 +
     浮动阴影、Token 菜单当前项 `select-tint` + 蓝字 + 左侧蓝条；
   - 空态 / 加载态：点阵画布上的白色画框（40px 产品图标块 + 15 Medium 标题 +
     12.5 说明 + 字段按钮 CTA）。
4. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 Figma 选项，只按
   共享色板、圆角与排版通用渲染；本轮不修改其他 UI 端代码。
5. 不新增第三方依赖；不改变窗口几何、布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt -p gfs-skin -p github-fork-sync-gpui -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（0 warning）。
- `cargo test -p gfs-skin -p gfs-settings -p github-fork-sync-gpui` 通过
  （新增 `figma_skin_matches_the_canvas_inspector_baseline`、
  `figma_skin_maps_canvas_and_inspector_tokens`）。
- `cargo check --workspace` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`）：
  - `gpui-figma-repos-light.png` / `gpui-figma-repos-dark.png`（含检查器与空/暗态）；
  - `gpui-figma-tokens-light.png` / `gpui-figma-tokens-dark.png`；
  - `gpui-figma-settings-light.png` / `gpui-figma-settings-dark.png`；
  - `gpui-figma-empty-light.png`（无 Token 空态）；
  - `gpui-figma-fix-check.png` / `gpui-figma-fix-check-dark.png` / `gpui-figma-fix-disabled.png`
    （页头按钮字段形态与禁用态 40% 不透明度）。
- 设置页皮肤下拉可选「Figma」并持久化到共享 `settings.json` 的 `skin` 字段。
