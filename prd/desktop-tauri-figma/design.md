# 设计：Tauri 桌面端 Tauri 2.13.1 + Figma-inspired「画布 + 检查器」界面

## 1. 依赖升级

- 根 `Cargo.lock` 通过 `cargo update -p tauri -p tauri-build` 升级：
  `tauri 2.13.0 → 2.13.1`、`tauri-build 2.8.0 → 2.8.1`、`tauri-codegen`/`tauri-macros`/`tauri-runtime` → 2.13.x 对应版本、
  `tauri-utils 2.11.0 → 2.11.1`、`tauri-runtime-wry 2.13.0 → 2.14.0`。
- `apps/desktop-tauri/package.json` 保持 `latest` 说明符；`pnpm-lock.yaml` 只更新 `@tauri-apps/cli 2.13.0 → 2.13.1` 及其 11 个平台二进制包
  （`@tauri-apps/api` 2.13.0 已是当前 npm 最新），其余 devDependencies 保持原有锁定版本（typescript 7.0.2、vite 8.4.1、@types/react 19.3.3）。
- 无 API 迁移：命令、窗口 builder、`set_effects`、`set_background_color` 等用法在 2.13.1 保持兼容。
- `src-tauri/src/lib.rs` 仅更新 `--opaque-window` 的 WebView 底色常量以匹配新画布（亮 `#ffffff` / 暗 `#111111`）。

## 2. 主题令牌（`src/styles/tokens.css`）

### 2.1 亮色（规范 v2 色彩表）

| token | 值 | 用途 |
|---|---|---|
| `canvas` / `window-bg` | `#FFFFFF` | 页面、检查器、画框底 |
| `board` | `#F5F5F5` | 画布带、点阵底、属性字段、分段轨、输入框底 |
| `dot` | `#D4D4D4` | 画布点阵（16px 间距、1.2px 点） |
| `rule` / `stroke` | `#E6E6E6` | 发丝线、卡片描边 |
| `ink` / `ink-2` / `ink-3` | `#000000` / `#5E5E5E` / `#9A9A9A` | 主文字 / 次级说明 / 框名标签 |
| `select` / `select-tint` | `#0D99FF` / `#E5F4FF` | 选框、尺寸标签、分段/导航选中、复选框 |
| `measure` | `#FF3737` | 危险/错误（红） |
| `lime` | `#E4FF97` | 保留令牌（focus 亮色） |
| 五原件 | 红 `#FF3737` · 橙 `#FF7237` · 紫 `#874FFF` · 蓝 `#00B6FF` · 绿 `#24CB71` | 光标、名牌、状态点 |
| `success` / `warning` / `danger` | `#24CB71` / `#FF7237` / `#FF3737` | 状态与语义色 |
| `cta-bg` / `cta-ink` | `#000000` / `#FFFFFF` | 黑色胶囊主按钮、品牌图标块 |
| 产品图标块 7 组 | 蓝 `#E5F4FF/#0D99FF` · 紫 `#F1E5FF/#9747FF` · 粉 `#FFE0FC/#FF24BD` · 绿 `#CFF7D3/#14AE5C` · 橙 `#FFDFCC/#FF5C16` · 靛 `#EBEBFF/#4D49FC` · 石板 `#E3ECF2/#252D41` | 仓库/令牌/设置图标块 |

### 2.2 暗色（同结构反相）

`canvas #111111`、`board #1A1A1A`、`dot #333333`、`rule #2A2A2A`、`ink #F5F5F5`、`ink-2 #A8A8A8`、`ink-3 #6E6E6E`、
`select #0D99FF`、`select-tint #0F2F47`、`cta-bg #F5F5F5` / `cta-ink #000000`；产品图标块改用深色底 + 提亮前景，
保留 7 色对应关系。

### 2.3 字体与排版

- 字体栈：`Inter` → `Segoe UI Variable Text/Display` → `Segoe UI` → `Microsoft YaHei UI` → `Noto Sans SC`（本地系统字体，无网络加载）。
- 等宽：`Geist Mono` → `Cascadia Mono` → `SF Mono` → `Consolas`；仅用于尺寸标签、掩码 Token、URL、序号与英文眉题。
- 字号梯度：11 框名/标签 · 12 说明 · 13 正文 · 15 小标题/列汇总 · 20 详情名 · 22 字段数值 · 34 页标题 · 48 巨型数字。
- 字重：全界面仅 300 / 400 / 500。页标题中文 34px **Light (300)**、字距 -0.02em；巨型数字 48px Regular、字距 -0.03em；
  正文 400；仓库名/按钮/选中分段/小标题 500。
- `tnum` 用于数字表格与数值；中文不套用等宽字体。

### 2.4 形状与阴影

- 字段/尺寸标签/小徽章 5px（尺寸标签 3px 按规范）；分段轨 8px、选中块 6px；图标块 = 边长 × 0.25（20→5、28→7、32→8）；
  画框 12px；卡片/浮层 16px；按钮与胶囊 999px。
- 阴影仅用于浮动元素：`--shadow-float: 0 2px 8px rgba(0,0,0,.08), 0 0 0.5px rgba(0,0,0,.2)`；
  画布画框 `--shadow-frame` 使用更浅的同结构阴影。

## 3. 外壳与组件

- **标题栏**（48px）：白底 + 下缘发丝线；左侧黑色圆角方块品牌图标（白色 git-fork 图形，不使用任何外部商标）+
  应用名 14px Medium + 当前 Token 12px（左侧发丝线分隔）；居中搜索框为 `board` 填充、圆角 5、聚焦 1.5px 蓝色描边，
  保留 `Ctrl+F` 等宽提示；右侧 46×32 系统 caption 按钮（悬停 `board`、关闭红底白图标）。
- **导航**（184/48）：白底 + 右缘发丝线；展开时顶部 `PAGES` 等宽小字；导航项 36px 高圆角 8，选中为 `select-tint` 底 +
  蓝色图标 + 3px 蓝色指示条；底部 Token 选择器使用 20px 产品图标块（激活靛蓝 / 未选石板）+ 名称 + 下拉箭头。
- **状态栏**：白底 + 上缘发丝线；12px `ink-3`，进度条为蓝色细条。
- **按钮**：34px 高胶囊。主按钮 `btn-accent` 为黑底白字（暗色反相白底黑字）；次按钮白底发丝线；详情同步用
  `select-tint` + 蓝字蓝色描边；危险红底白字；ghost 仅图标。一屏最多一个黑色胶囊主按钮。
- **分段控件**：`board` 轨道（圆角 8、内边距 2）+ 白色/深灰选中块（圆角 6、浅阴影），13px；宽度按文字自适应，不截断；
  保留 250ms 滑动胶囊动效与计数。
- **画布带 / 画框 / 框名**：点阵 `board` 通栏带，白色画框无描边、12px 圆角、浅阴影；框名 11px `ink-3` 位于画框左上方 6px。
- **选框 / 尺寸标签 / 光标**：选框 1.5px 蓝描边紧贴数字，四角 7px 白底蓝边方手柄；下方居中蓝色尺寸标签（白字 11px 等宽）；
  紫色 16px 箭头 + 「你」名牌（12px Medium 白字）贴在选框右侧；`repos=0` 时选框隐形化且不显示光标。
- **产品图标块**：7 组浅底/饱和前景按仓库 `id % 7` 稳定取色，名称列 20px、详情/令牌 28px、设置 32px。
- **菜单 / 对话框 / Toast / Tooltip**：菜单 250px 宽、圆角 12、发丝线 + 浮动阴影、30px 行高（保持定位公式）；
  对话框 440px、圆角 16、24px 内边距；Toast 360px、圆角 16；Tooltip 反色底（亮色黑底白字 / 暗色白底黑字）圆角 5。
- **空态 / 加载态**：点阵画布 + 白色画框 + 40px 产品图标块 + 标题/说明；无 Token 时黑色胶囊 CTA「添加 Token」。

## 4. 页面配方

- **仓库**：页头 `REPOSITORIES` 等宽眉题 + 34px Light「仓库」+ 副标 + 右侧「重新加载仓库」次按钮 →
  画布带（框名「仓库概览」，白色画框内左侧选中巨型「落后上游」数字 + 尺寸标签 `behind / repos` + 紫色光标「你」，
  右侧三枚属性字段：仓库总数 / Fork 数 / 已选 Fork）→ 白色圆角 16 工作区卡片（工具栏 + 虚拟表格）+ 白色检查器详情栏。
  表格：表头 52px（列标签 11px `ink-3`、汇总 15px Regular）、行高 30px、选择列 36px；悬停 `board`，详情选中行
  `select-tint` + 左侧 3px 蓝条，勾选行 `#FAFAFA`；复选框选中蓝底白勾；状态点使用五原件色；名称前 20px 图标块。
- **详情检查器**：等宽 `INSPECTOR` 眉题 + 28px 图标块 + 20px 仓库全名 + 权限 chip（Private 用紫色图标块同色系）；
  描述 12.5px `ink-2`；上游/本项目地址为 `board` 属性字段（等宽 URL、蓝色链接）；状态行为 `board` 字段；
  信息行为发丝线分隔的 label/value；底部三枚胶囊按钮（打开/检查次按钮 + 同步蓝调按钮）。
- **令牌**：页头 `TOKENS` + 34px Light「令牌」→ 铺满点阵画布（居中 844px 堆栈）：
  框名「新增/编辑 Token」+ 白色画框（名称 240px + Token 自适应输入框、`board` 填充、聚焦蓝描边、黑色胶囊「保存 Token」）→
  框名「已保存的 Token（n）」+ 白色画框（行内 28px 图标块、名称 13px Medium、掩码等宽 11px、当前行 `select-tint` + 蓝底黑字「当前」徽章、
  设为当前/显示隐藏/编辑/删除按钮）→ 评论卡（白底、左下直角的图钉 + 靛蓝头像）承载本地加密说明。
- **设置**：页头 `SETTINGS` + 34px Light「设置」→ 铺满点阵画布：
  框名「首选项」+ 白色画框（三行：32px 图标块 [蓝 contrast / 紫 list / 绿 git-fork] + 标题/说明 + 右对齐分段）；
  框名「关于本应用」+ 白色画框（石板图标块 + 版本/副标 + 「GitHub API 文档」次按钮）；
  画布底部居中 `GITHUB FORK SYNC · VERSION <version>` 等宽铭牌。

## 5. 改动文件

- `apps/desktop-tauri/src/styles/tokens.css`：重写主题令牌（亮/暗、产品图标块、阴影、圆角）。
- `apps/desktop-tauri/src/styles/app.css`：重写全部组件样式（画布带/选框/光标/图标块/分段/胶囊/检查器/画布页/浮层）。
- `apps/desktop-tauri/src/components/{TitleBar,Nav,Metrics,RepoPage,RepoTable,Details,primitives}.tsx`：品牌图标块、导航标签与
  Token 图标块、画布带主视觉、图标块行、检查器、`btn-select` 色调。
- `apps/desktop-tauri/src/pages/{TokensPage,SettingsPage}.tsx`：铺满画布 + 白色画框配方、评论卡、设置图标块与版本铭牌。
- `apps/desktop-tauri/src-tauri/src/lib.rs`：仅 `--opaque-window` 底色常量。
- `Cargo.lock`、`apps/desktop-tauri/pnpm-lock.yaml`：Tauri 最新稳定版。
- `README.md`、`AGENTS.md`：补充 Tauri 最新版本与设计语言说明。

## 6. 不变项

- `gfs-session`、`view.rs`、`commands.rs` 的业务状态、文案、菜单模型、快捷键判定、虚拟滚动、列拖拽与持久化均不改动。
- 窗口几何：标题栏 48、导航 184/48、工具栏 48、表头 52、行高 30、选择列 36、详情栏 348（300–560）、caption 46×32、
  菜单 250/30/9、对话框 440、toast 360 保持不变；画布带高度 164px（< 760 的 45%）。

## 7. 验证记录（2026-12-23）

### 7.1 依赖与静态检查

- `Cargo.lock`：`tauri 2.13.1`、`tauri-build 2.8.1`、`tauri-codegen`/`tauri-macros`/`tauri-utils` 2.8.1/2.11.1、
  `tauri-runtime` 2.13.1、`tauri-runtime-wry 2.14.0`。
- `pnpm exec tauri --version` → `tauri-cli 2.13.1`；`@tauri-apps/api 2.13.0`、`@tauri-apps/cli 2.13.1`。
- 通过：`cargo fmt --check`；`cargo clippy -p github-fork-sync-tauri --all-targets --features custom-protocol`（0 warning）；
  `cargo test -p github-fork-sync-tauri --features custom-protocol`（0 failed）；`pnpm run typecheck`；
  `pnpm run build`（typescript 7.0.2 / vite 8.4.1）；`cargo build -p github-fork-sync-tauri --features custom-protocol`
  → `target/debug/github-fork-sync-tauri.exe`。
- `cargo test --workspace`：除 `github-fork-sync-cpui` 的既有失败 `theme::tests::tokens_match_the_gpui_baseline`
  （`light.on-accent` CPUI `#fcfcfc` vs GPUI `theme.json` `#fafaff`，该文件与 CPUI 均未在本轮改动）外，其余测试通过。

### 7.2 视觉核对（`--fixture --opaque-window`，截图仅存 `/.screenshots/`）

- 亮色 / 暗色仓库页（1180×760）：`tauri-figma-repos-light2.png`、`tauri-figma-repos-dark.png`——
  页头 34px Light 中文标题 + 等宽眉题、画布带点阵 + 白画框「仓库概览」、选框 + 四角方手柄 + 蓝色尺寸标签 `119 / 500` +
  紫色光标「你」、三枚图标块属性字段、工具栏 UI3 分段、黑色圆形同步主按钮、表格产品图标块与五原件状态点、
  检查器详情栏与三枚胶囊操作钮。
- 亮色 / 暗色令牌页、设置页：`tauri-figma-tokens-light.png`、`tauri-figma-tokens-dark.png`、
  `tauri-figma-settings-light.png`、`tauri-figma-settings-dark.png`——铺满点阵画布、白色画框 + 左上框名、
  黑色胶囊「保存 Token」（暗色反相为白底黑字）、当前 Token 行 `select-tint` + 蓝底黑字「当前」徽章、评论卡（图钉 + 靛蓝头像）
  、32px 设置图标块与分段控件、底部版本铭牌。
- 空态 / 既有交互视觉：`tauri-figma-empty-light.png`（无 Token：点阵画布 + 白画框 + 产品图标块 + 黑色胶囊「添加 Token」，
  0 数据时选框与尺寸标签降为 40% 不透明度）、`tauri-figma-toast-light.png`（圆角 16 白色 Toast）、
  `tauri-figma-menu-light.png` / `tauri-figma-rowmenu-light.png`（表头/行右键菜单：圆角 12 白面板、发丝线、浮动阴影、30px 行高、
  禁用态与子菜单箭头）。
- 窄窗口与字号缩放：`tauri-figma-repos-narrow.png`（980×640）、`tauri-figma-repos-scale125.png`（字号 125%）——
  画布带按 `--font-scale` 等比增高（174→217.5px），选中数字、尺寸标签、光标与字段不重叠；详情地址标签与设置标签宽度按字号缩放，
  125% 下不再折行。
- 本轮修正：画布带高度 164→174px 给尺寸标签留出呼吸空间；紧凑工具栏的同步按钮改为黑色圆形主按钮；
  空态选框手柄/尺寸标签同步降透明度；地址行/设置标签块/字段/Token 名宽度随 `--font-scale` 缩放。

### 7.3 未完成 / 边界

- 本会话的自动化鼠标左键与键盘注入未能稳定触发 WebView2 内的按钮（右键上下文菜单可触发并已截图），
  因此确认框（同步/删除）、Token 菜单与设置分段切换未取得交互截图；这些交互的 JS/IPC 逻辑与改版前一致，
  仅 CSS 与少量结构变化，已通过 `pnpm run typecheck` 与 Tauri 构建/测试。
- 未做真实 GitHub Token 网络请求，继续使用 fixture 演示数据。
- 已知差异保持：自绘标题栏无法复现 Windows 11 贴靠布局浮出；WebView2 多进程内存成本与文本抗锯齿差异。
