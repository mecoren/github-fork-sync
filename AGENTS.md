# AGENTS.md

本文件记录本仓库对 AI 编码代理的约定，代理在本仓库执行任务时必须遵守。

## 仓库结构（强制）

```
crates/   后端逻辑，crate 名必须以 gfs- 为前缀
apps/     前端 UI 应用，每个应用一个独立子目录
prd/      需求与设计文档
```

### 后端（`crates/`）

- 所有后端逻辑代码（领域模型、外部 API 客户端、异步编排、本地存储、平台能力等）一律放在 `crates/` 下。
- crate 命名必须为 `gfs-<职责>`（kebab-case），例如 `gfs-model`、`gfs-github`、`gfs-runtime`。
- 每个 crate 职责单一、可独立复用；**不得依赖 `apps/` 下的任何代码**。
- crate 之间依赖必须无环；共享版本与依赖版本只在根 `Cargo.toml` 的 `[workspace.package]` / `[workspace.dependencies]` 声明一次。
- 平台专属依赖（如 `windows`）按实际使用声明；新增非 Windows 端时再按 target 门控（见「已知边界」）。

### 前端（`apps/`）

- 当前 UI 应用：`apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11，包名 `github-fork-sync-gpui`，产物 `github-fork-sync.exe`）。
- 每个独立的前端应用对应 `apps/` 下的一个独立子目录，例如 `apps/desktop-gpui`。
- 应用目录自带全部专属文件：`Cargo.toml`、`src/`、`resources/`、`build.rs`、`build-support/`、`scripts/`。**不得把应用专属的资源、构建脚本或依赖散落在仓库根目录**。
- 应用只能依赖 `crates/gfs-*` 与自身专属依赖；**禁止应用之间互相依赖**，需要跨端共享的逻辑必须下沉到 `crates/`。
- 新增桌面端或移动端时：新建 `apps/<app-name>/`，复用 `crates/gfs-*`，**不要复制后端代码**；若发现后端逻辑写在了应用里，应先下沉到 `crates/` 再接入。

### 多端功能与 UI 基准（强制）

- **所有功能必须先在 `apps/desktop-gpui`（GPUI）上实现**，并以 GPUI 端为功能基准；其他端不得先于 GPUI 端定义功能行为。
- 桌面端与移动端的功能集合必须一致；功能逻辑（数据、状态、校验、错误口径等）统一下沉到 `crates/gfs-*`，各端只做展示与交互适配，不得重复实现。
- 各端 UI 必须符合所在平台的布局与操作习惯：桌面端按桌面习惯（多列布局、鼠标悬停、快捷键等），移动端按移动习惯（单列/纵向滚动、触控热区、手势、底部导航等）。
- 跨端只共享功能与信息架构，**不照搬具体布局实现**；新增端或迁移功能时，在 README / PRD 中同步说明与 GPUI 基准的功能对应关系及 UI 差异。

### README 必须写清启动、编译、构建（强制）

- 根 `README.md` 是唯一的启动入口文档。**新增、替换或迁移 UI 框架/应用时，必须同步更新 README**，不得只改代码。
- README 至少要包含以下内容：
  1. 应用一览：UI 框架、所在目录、包名、产物名（如 `apps/desktop-gpui` / GPUI / `github-fork-sync-gpui` / `github-fork-sync.exe`）；
  2. 启动命令：仓库根目录方式与应用目录方式都要给出，并注明启动参数；
  3. 编译/检查命令：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、`cargo build`；
  4. 生产构建命令与产物路径（如 `cargo build --release` → `target/release/github-fork-sync.exe`）；
  5. 运行前置条件（工具链、系统依赖等）。
- 命令必须是真实可执行的 PowerShell 写法，并经过实际运行验证；禁止写「见某脚本」或未验证的命令。
- 仓库存在多个 UI 应用时，README 的「应用一览」逐条列出，每个应用都要满足上述 1–5 项，并同步更新「目录结构」。
- 只更换 UI 框架（如 GPUI → 其他框架）而不改目录时，同样必须重写 README 中的框架名称、启动命令与构建说明。

### 命名与注释

- 标识符、文件名、目录名一律使用英文（字母、数字、下划线、短横线），禁止拼音或中文。
- 复杂逻辑（分支嵌套 ≥3 层、递归/并发/非常规算法、超过 15 行的非平凡代码）必须添加中文注释，说明「为什么这样做」。

## 依赖与构建约定

- 单一 Cargo workspace、单一 `Cargo.lock`；`default-members` 指向当前主应用，保证根目录 `cargo run` / `cargo build` / `cargo test` 直接可用。
- 工具链由根 `rust-toolchain.toml` 锁定，`target-dir` 由 `.cargo/config.toml` 统一，不要在子包内另设。
- 可执行文件名、运行时数据路径、CLI 参数属于对外契约，重构时不得变更。

## 敏感数据与本地产物（强制）

- **不得入库**：测试与界面验证截图、录屏、视觉回归比对输出（`png` / `jpg` / `webp` / `gif` / `mp4`），以及构建/测试日志、性能采样、崩溃转储。
- **不得入库**：真实凭据与隐私数据，包括 GitHub Token、Cookie、私钥、证书、口令、DPAPI 密文、Android Keystore 导出物、代理账号，以及真实接口抓包（HAR、网络日志）和真实用户仓库数据的导出文件（`*.json` / `*.db` / `*.sqlite`）。
- 验证产物只写本地已被忽略的目录：`/.screenshots/`、`/.tmp/`、`/target/`；需要保留时放在这些目录内，**不得新建会被跟踪的目录存放截图或日志**。
- 文档、PRD、测试用例、提交信息中涉及凭据一律用占位符（如 `GITHUB_TOKEN`、`ghp_xxxxxxxx`、`<redacted>`），禁止粘贴真实值或新增 `*.env` / `local.properties` 之类的本地配置文件。
- 提交前用 `git status --ignored` 与 `git check-ignore -v <path>` 确认忽略规则生效；**禁止用 `git add -f` 绕过 `.gitignore`**。
- 一旦发现敏感文件已被跟踪：先 `git rm --cached <path>` 并补充 `.gitignore`，同时提示用户轮换已泄露的凭据，不得直接提交。

## 提交前验证

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release   # 或 --profile quick
```

- 界面验证产物（截图等）只放本地已被忽略的目录（`/.screenshots/`），具体口径见「敏感数据与本地产物（强制）」。
- 未经用户明确要求，不执行 `git commit` / `git push`。

## 文档约定

- 需求与设计文档放 `prd/<topic>/`（`requirements.md` + `design.md`）；复杂改造先出文档并等用户确认，再写代码。
- 历史 `prd/github-fork-sync-desktop/` 为冻结档案，不回改。

## 已知边界

- `gfs-vault` / `gfs-platform` 直接依赖 Windows API，新增非 Windows 端时需按 target 门控或抽出平台接口。
- `gfs-fixture` 仅提供演示数据（`--fixture`），生产链路不得依赖它。
- `gfs-session` 是 GPUI / Tauri 两个桌面端共用的状态机与视图数据；只做桌面单端时复用它。含移动端/新端的应用复用 `gfs-state`（egui / Dioxus / iced / Slint / CPUI / Rune / nsh / Flutter / Compose / React Native）。两者都封装筛选/排序/菜单/表格布局逻辑，UI 端不得重写。
- `apps/desktop-tauri` 依赖系统 WebView2 运行时与 Node.js/pnpm 构建前端；生产构建前必须先执行 `pnpm build`。当前锁定最新稳定版 Tauri 2.13.1 / tauri-build 2.8.1 / `@tauri-apps/cli` 2.13.1；界面采用受 Figma 设计语言启发的「画布 + 检查器」视觉体系（只借鉴色彩、字体、圆角与排版语言，不使用 Figma 商标、Logo 或业务素材，产品界面不出现「Fig」字样），暗色为同结构反相，视觉不再与 GPUI 逐像素对齐，但功能、快捷键与信息架构仍以 GPUI 为基准。升级 Tauri 时先 `cargo update -p tauri -p tauri-build` 并同步 `@tauri-apps/cli`，再重跑 `pnpm run typecheck` / `pnpm run build` 与 fixture 截图核对。
- `apps/multi-compose` 通过 `crates/gfs-bridge` + `crates/gfs-jni` 复用 `gfs-state`；视觉基准为 Salt Player（Windows/Android）界面语言，组件库 SaltUI 3.1.0（用户确认覆盖 GPUI 1:1），桌面端必须 JDK 25。Windows 与 GPUI 共用设置/DPAPI Token，Android 使用 Android Keystore 包裹的 32 字节 AES 密钥。iOS 目标本轮未完成运行验证。
- Compose 桌面端使用 Win32/DWM 实现 Mica、圆角与暗色外观；Windows 11 Snap Layouts 浮出尚未复现，属已知差异。
- GPUI 端使用原生窗口命中测试（含 Windows 11 贴靠布局）；Tauri / CPUI 等自绘标题栏无法复现该浮出，属已知差异。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `figma` 皮肤（显示名 Figma，参考 Tauri 端「画布 + 检查器」设计语言）：GPUI 完整实现点阵画布带、蓝色选框与尺寸标签、紫色协作者光标、产品图标块、UI3 分段、字段式按钮（与设置页皮肤选择器同款：`board` 填充、字段圆角 5、无描边，禁用态 40% 不透明度）、画框式令牌/设置页与 Figma 检查器；色板、`FigmaTokens`、形状/图形/排版令牌位于 `crates/gfs-skin/src/skins/figma/`。Rune / mirui / nsh 通过注册表自动出现 Figma 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Figma 商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `framework` 皮肤（显示名 Framework，受 Framework 设计语言启发）：GPUI 完整实现工程纸 + 墨线 + 每屏唯一工业橙的装配槽位界面（四槽位装配图纸带与斜线空槽、规格表式 40px 表格与选中行列橙线/橙模块、Framework 检查器、槽位代号与图签、与设置页皮肤选择器同款的槽位式按钮（圆角 6、sheet 底 + line 描边，主按钮 ink 填充，禁用态 40%）、斜线空槽空态、仅接触线阴影）；色板、`FrameworkTokens`、形状/图形/排版令牌位于 `crates/gfs-skin/src/skins/framework/`。Rune / mirui / nsh 通过注册表自动出现 Framework 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Framework 商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `feishu` 皮肤（显示名 Feishu，受 飞书 Lark 设计语言启发）：GPUI 完整实现清透青蓝协同文档界面（近白画布上的蓝/青/淡紫晨雾光晕、白纸卡片与轻影、主蓝 `#3370FF` / 青 `#00D6B9` / 深靛 `#133C9A` 三色品牌与 24×3 三段色条签名、文档头面包屑 + 36px 图标 + 26 Semibold 标题、高亮块 Callout、四张 24pt 仪表盘指标卡、44px 多维表式列表与浅底深字状态标签 / 彩色图标块 / @提及胶囊 / 选中行 B50 + 2pt 主蓝竖线、2pt 蓝下划线视图标签、封面压边检查器与引用块 / 字段网格、wathet 卡片头消息卡片令牌页、彩色图标块设置页、圆角 8 蓝描边次按钮与实心主按钮禁用态 40%）；色板、`FeishuTokens`、形状/图形/排版令牌位于 `crates/gfs-skin/src/skins/feishu/`。Rune / mirui / nsh 通过注册表自动出现 Feishu 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 飞书 Lark 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `nomos` 皮肤（显示名 Nomos，受 NOMOS Glashütte 设计语言启发）：GPUI 完整实现银白表盘界面（镀银底 `#F2F1EC` / 磨砂 `#FAF9F6`、无卡片无阴影无渐变、发丝线、0–2pt 控件圆角 / 999 胶囊、34 Light 页名；标题栏 20px 表盘标记 + 34px 细框胶囊搜索 + 日期窗上下红点；侧栏 40px 条目 + 2pt 蓝钢短针；204px 增长表盘带（60 格分钟刻度、1/10/100/1000 对数刻度印在 10/12/2/4 点位、时针 = 已选 Fork ≤0.38R、分针 = 落后上游 0.66R 带表盘色避让、6 点副表盘 = 落后占比、`FORK SYNC` 铭文）+ 文字分段与 16×2 蓝钢短针 + 44px 发丝线编号表格 + 无卡片参数表检查器；令牌页薄框登记卡与编号列表；设置页 52px 参数表行 + 薄框关于卡 + 蓝钢圆箭头 + 60 格刻度尺与 130px 表背铭文（波纹带 20°、上弧中文、下弧正向拉丁、圆心版本号一次、红点）；浮层磨砂薄框无投影、危险确认红点 + 墨框、蓝针当前项；红只做点（每屏 ≤3 处）、蓝只给指针 / 链接 / 主按钮描边）；色板、`NomosTokens`、形状 / 图形 / 排版令牌位于 `crates/gfs-skin/src/skins/nomos/`。Rune / mirui / nsh 通过注册表自动出现 Nomos 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 NOMOS Glashütte 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `remarkable` 皮肤（显示名 reMarkable，受 reMarkable 设计语言启发，inspired by reMarkable）：GPUI 完整实现「纸、墨、一支荧光笔」界面（底 Paper `#EEEDE8` / 面 Sheet `#F7F6F2`、墨 Ink `#1C1C1A`、石墨 Graphite `#77756F`、荧光笔 `#EED65C` 每屏 ≤1 处且只涂在批注页衬线大读数下 40% 下半身（斜切两端、出头 ≤3pt、单多边形 0.58→0.82 一笔渐变垫在墨字下，暗色降到 0.30→0.42），语义 accent/action/链接/状态全回墨与石墨灰阶；纸直角或 2pt 圆角、按钮 4pt、纸影 `0 1 0` Ink 6%，点阵（1.2pt/16pt）与横线（30pt）模板只出现在纸页；标题栏小纸页墨标 + 纸面搜索框 + 日期小字；侧栏 44px 墨水 Tab 选中项文字下手绘墨线；分类文字 Tab 选中下手绘墨线滑动；196px 点阵批注页（真实落后提交数逐段笔压 1.4–2.0pt 墨线 + 3.5pt 终点墨点 + 1.1 圈偏心手写椭圆、墨点偏左下、圈左外标注净距 ≥8pt、右下页码 `1 / N`）；52px Page Row 页缩略图表格（3:4 小纸页墨线小图不画圈、单色状态、方框墨勾、选中行 Sheet 纸色 + 墨竖线）；无卡片检查器含 `No. xx / N` 页码、30pt 横线正文参数纸页（字坐线上）与墨色下划线链接；令牌页横线书写纸（标题坐第一条线、无外框输入行聚焦描重、右下 34px 墨色小圆发送键）与 Garamond Italic 编号列表；设置页 Folio 布面经纬编织封面（全 App 唯一编织材质）+ 纸标签凭据行（登录只出现一次）+ 52px 参数行与紧跟页脚；全界面无 Medium 及以上字重、无全大写宽字距、无等宽装饰字、纸底薄框浮层无红字红点）；色板、`RemarkableTokens`、形状/图形/排版令牌位于 `crates/gfs-skin/src/skins/remarkable/`。Rune / mirui / nsh 通过注册表自动出现 reMarkable 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 reMarkable 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `teenage` 皮肤（显示名 Teenage Engineering，受 Teenage Engineering 设计语言启发）：GPUI 完整实现铝壳仪器说明书 / 黑色点阵小屏界面（白铝壳 + 机身灰条 + 发丝线、`ST–1` 型号头与巨型 Thin 数字、`((01))` 双括号编号、全 App 无 Medium/Semibold/Bold、8pt 圆角方键 + 1.5pt 下沿且白键只上机身灰条、页面主动作橙色方键、10pt 圆角黑色小屏与 3pt 方点点阵柱 / 四色编码器参数条 / 24pt log 旋钮读数（全榜最大落后数指针橙）、无轨道小写分段 + 4pt 橙点、机身灰底发丝线图标框、黑色搜索小屏与 Token 小屏、白纸 + 发丝线无投影浮层、20px 边距 880px 居中列令牌 / 设置页与底部四色刻字）；色板、`TeenageTokens`、形状/图形/排版令牌位于 `crates/gfs-skin/src/skins/teenage/`，`apps/multi-nsh/src/theme.rs` 补 `Thin` 字重映射。Rune / mirui / nsh 通过注册表自动出现 Teenage Engineering 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Teenage Engineering 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `ikea` 皮肤（显示名 IKEA，受 IKEA 设计语言启发）：GPUI 完整实现纸面物件界面（纸白 `#FFFFFF`、印刷黑 `#111111` 与 1.5pt 墨框、货架浅灰 `#F5F5F5`、动作蓝 `#0058A3`、每屏唯一满宽黄价签 `#FFDB00`（1.5pt 墨框、巨号落后数 + 0.34 倍单位顶部对齐大写高度、禁止 baselineOffset）、大写粗体品名 + 描述两段式、「新品」红 `#CC0008` 只写小字；直角物件与胶囊按钮 / 分类 chip / 输入框，无投影渐变；吊牌详情（顶部穿绳孔、货号框、两格自提框、共用灰线参数表）、吊牌行 56px 表格、说明书式令牌面板、购物清单便签（56px 行距浅蓝横线背景 + 小圆点 + 纯几何小铅笔）、清单式设置页、纸卷尺页脚条、暗色「仓库自提区」深灰货架）；`IkeaTokens`、`MetricLayout::PriceTag`、`PageHeaderStyle::Headline` 与形状 / 排版令牌位于 `crates/gfs-skin/src/skins/ikea/`。Rune / mirui / nsh 通过注册表自动出现 IKEA 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 IKEA 的商标、Logo 或原业务素材。
- `apps/desktop-cpui` 使用 CPUI 0.1.4 CPU 渲染；`vendor/cpui` 仅公开 `TextInput::bare`（自绘输入框外壳），升级 CPUI 时必须重新应用补丁并重跑视觉矩阵。自绘标题栏无法提供 Snap Layouts/系统标题栏菜单，Mica 以不透明 `window-bg` 近似，`tnum` 特性不可用。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `playdate` 皮肤（显示名 Playdate，受 Playdate 设计语言启发，inspired by Playdate）：GPUI 完整实现「明黄线稿机身 + 1-bit 反射屏」界面（机身黄 `#FFC72C` / 反射屏 `#B1AEA7` / 丝印黑 `#1D1C18` / 极小面积暗部 `#E2A700` / 像素黑 `#312F28`，屏内只准两色、无灰字无透明无渐变；暗色为「关机态」：机身 `#322A16` 变暗、反射屏与像素黑不变；8pt 屏圆角 / 4pt 反白条 / 2pt 丝印线稿 / 5pt 偏移 50% 棋盘格硬投影、5×7 像素字（→ ← 6 列宽、0 无斜杠、整数倍放大）、键帽导航（选中按下去墨黑黄字）、A/B 键、摇柄（转轴骑屏右边框 + 胶囊握把 + 抖动投影）、弹性像素柱图（过去 50% 抖动 + 2pt 实顶、今天实心）、Bayer 壁纸（设置页锁区唯一一处）、像素挂锁与状态符号；仓库页 = 一块反射屏（反白状态条 + 最大落后数像素大字与真实状态柱图 + 系统菜单式表格）、检查器 = 反射屏 + 屏下键帽动作组、令牌 / 设置页 = 880px 居中列单块反射屏与屏下 Ⓐ/Ⓑ 提示 / 像素刻字；`PlaydateTokens`、`MetricLayout::PixelBoard`、`PageHeaderStyle::Handheld`、`NumberStyle::Pixel` 与形状/排版令牌位于 `crates/gfs-skin/src/skins/playdate/`）。Rune / mirui / nsh 通过注册表自动出现 Playdate 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Playdate 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `amie` 皮肤（显示名 Amie，受 Amie 设计语言启发，inspired by Amie）：GPUI 完整实现「暖白日历纸上的粉彩时间块」界面（纸 bg `#FBFAF7` / 浮面 `#FFFFFF` / 墨 `#1E1D1B` / 灰 muted `#8F8C86` / faint `#C4C1BA` / 发丝线 `#EDEBE6`、珊瑚 `#FF5F57` 只给今天圆点与现在线（圆点坐左槽边线 x=44、线止于块右缘且不贴块）与极小点缀；六组粉彩按樱/橘/柠/薄荷/天/丁香顺序循环（fill/ink_on_fill/edge 三件套，第 5 项 index 4 为天蓝），块内文字用同色深墨或 68% 同色墨，块外不铺粉彩；卡片 16 圆角 + `black 6% y4 r16` + `black 4% y1 r2` 柔影、事件块 10 圆角 + 3pt 左饱和竖边（圆角跟随块）、按钮/分段/输入框全 999 胶囊、圆形勾选框（`checkbox_radius = 999`，圆勾选框与箭头不同时出现，分类/建议标记用 3pt 彩竖条不用描边小方块）；时间网格最重要——每行顶端发丝线贯穿全宽、左槽 44pt 写 `01`… 序号、块缩进 `left:44 right:16`、右侧 16pt 溢出槽露网格线，每屏最多一个「拎起的块」（优先当前详情选中行、否则 N°1：外扩模拟 scale 1.015、同色饱和边 1pt 40% 描边不用白内描边、`black 12% y12 r22` 影、底部 22×4 把手），`44+18·log10` 时长公式纯函数与 `<72` 两行 / `≥72` 三行分档在 `ui/amie.rs`（DataTable 统一行槽 72px、块净高 58（top:8/bottom:6）走 `<72` 两行且每块有贴底数据行，保证首屏 6 块全部完整露出）；日历本切换与侧栏未选无彩点、选中墨色胶囊 + 白字 + 白 5px 圆点；标题栏日历纸通用小标 + 胶囊搜索（`Ctrl F` 键帽）+ 圆形窗口按钮；`MetricLayout::AgendaBand` 周条（一…日、真实本地日期、今天珊瑚圆白字、周末 faint）+ 全天真实摘要横带；检查器粉彩头卡（颜色跟随列表序号）+ 只写值详情行 ×3（44pt 灰图标槽，上游仓库用底部圆钮打开）+ 14 天真实日期迷你月历（格高 30、今天珊瑚描边写数值）+ 备注 + 底部 28pt 纸白渐隐与胶囊钮；令牌页含全 App 唯一一次「撕页日历纸」（168×150 物理白纸（暗色下纸本体也为白色）、顶部 10pt 白边内装订孔绝不压字、32pt 珊瑚条、大号日号、-4° 旋转、6 枚粉彩贴纸白边 3pt 各自小角度，canvas 矢量图形 + 多层单色内联 SVG 文字层同圆心 -4° 旋转对齐）与自绘 return 键帽（SVG 路径不用 `↩` 字符）+ 3pt 彩竖建议行；设置页 6 段粉彩色环头像 + 28pt 灰底圆角图标设置分组；一屏最多一团墨实心大按钮（分段/侧栏选中墨胶囊不计），暗色为「暖夜书桌纸」同构映射、粉彩换深彩底同色系亮墨；色板、`AmieTokens`、`MetricLayout::AgendaBand`、`PageHeaderStyle::Agenda` 位于 `crates/gfs-skin/src/skins/amie/`，GPUI 纯函数与视觉基元在 `ui/amie.rs`、整页布局与表格行单元格绘制在 `ui/amie_pages.rs`。Rune / mirui / nsh 通过注册表自动出现 Amie 选项，仅按共享色板/圆角/排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Amie 的商标、Logo 或业务素材；界面不出现 Amie 品牌字样（皮肤选择器名称除外）与吉祥物/排行榜人物素材）。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `monzo` 皮肤（显示名 Monzo，受 Monzo 设计语言启发，inspired by Monzo）：GPUI 完整实现「热珊瑚实物卡 + 白色圆角账本」界面（带蓝调米白底 `#EEF1F5`、白卡 22pt 圆角无硬框无阴影靠底色差分层、深海军蓝 `#091723` 代替纯黑、slate `#6B7585`、发丝线 `#E3E7EE`、热珊瑚 `#FF4F40` 整块每屏最多一块只做 CoralCard 实物卡、别处只做珊瑚点 / 今日柱 / 发送圆键 / 详情主按钮胶囊，珊瑚上只放白字；MoneyText 整数 Bold + 0.5 倍单位顶部对齐、tabular 数字、禁用等宽字体；正圆头像带 1pt `#E3E7EE` 发丝圈、分段内层 32px / 14 Medium 选中深海军蓝实心白字未选白底、按钮全胶囊禁用 40%）；CoralCard 严格 1.586:1、20pt 圆角、白 18% 内描边、左上白 10%→0 哑光斜向高光、coral 25% / blur 24 / y 12 唯一卡片柔影、5 格芯片（白 22% + 0.75pt 细线）、右下 CardBars（白 30% 地平线 + 3pt 小刻度 + 10pt 今日白柱与数值），桌面指标带右侧配定高 136 三淡彩 Pots（桃 `#FFD9C7` / 薄荷 `#CDEEE9` / 淡紫 `#E4DDFB`、左上 36 白圆图标、右上 52pt 6% 封面图标与文字象限分离）与定高 96 汇总白卡；仓库表为 LedgerRow（44 圆头像、名称与说明、右侧 MoneyText + `a → b`，分隔线从文字起不贯穿头像，行高 64）与「今天」事实组头；详情合并为画布身份区 + 趋势白卡 + 四段合并账本白卡与渐隐托底珊瑚同步胶囊（保留检查 / 打开与拖拽把手）；令牌页末行珊瑚大标题 + 三 Pots + 令牌账本组 + 底部渐隐托底的输入胶囊与珊瑚圆发送键；设置页会员卡 CoralCard + 三个 56pt 白圆 RoundActions（仓库 / 令牌 / 切明暗）+ StreakCard 7×4 点阵（连续已过天 `dot_done`、今天一颗珊瑚点、其余 hair，连续天数由真实最近提交日期计算）+ 复用全部业务选择器的设置账本组；侧栏与菜单当前项用海军蓝 8% 淡胶囊（Liquid Glass 桌面适配），暗色为参考图夜航深海军蓝映射且珊瑚不变；色板、`MonzoTokens`、`MetricLayout::CoralLedger`、`PageHeaderStyle::Ledger` 位于 `crates/gfs-skin/src/skins/monzo/`，GPUI 视觉原语与纯函数在 `apps/desktop-gpui/src/ui/monzo.rs`。Rune / mirui / nsh 通过注册表自动出现 Monzo 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Monzo 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `procreate` 皮肤（显示名 Procreate，受 Procreate 设计语言启发，inspired by Procreate）：GPUI 完整实现「炭灰工具层 + 更深黑画布 + 压感笔触」界面（`#050506` 画布 / `#0E0E10` 底 / `#1C1C1E` 工具层 / `#2A2A2D` 浮出面板、白 8% 发丝线、`#F2F2F2` / `#9A9A9F` / `#5A5A5F` 三档字与唯一选中蓝 `#2F7BF5`；亮色抬升底 / 工具层 / 面板但画布恒为 `#050506`，绝不出现白纸画布；画布比工具层更深、蓝 = 选中 = 当前颜色 = 选中笔触，禁用等宽系统字）；笔触引擎 y 轴 √ 尺度（笔压下限 25% 最大直径）、Catmull-Rom 采样、间距 = 直径 × 0.12（≥0.6pt）、起笔 8% 渐出与收笔 6% 收尖到 20%、每印透明度 0.10–0.42 / 直径 ±12% / 法线 ±18% 抖动与固定种子，结尾不加圆点 / 箭头 / 坐标轴；`MetricLayout::BrushBoard` 绘图板（左 40pt 与画布等高的侧栏刻度 + 170px 黑画布 ×N 蓝笔触 + 下方 why，右侧 338px 3 行笔刷库与当前行整行蓝底）、`PageHeaderStyle::Gallery`、56px 图库行（34px 8 圆角深色图标块 + 20 Semibold 落后数 + 4 圆角复选框，选中行整行蓝底）、详情（刻度 + 192px 黑画布 → 28 Bold 名称 + ×N → 4 行 44×34 黑缩略图图层行 → 四段检查器 → 底部动作组）、令牌页（黑画布 + 1pt 蓝框四角白芯变换框标题文字层 + 画布底文字层输入与灰 `ink3` 未激活发送键 + 令牌图层面板）、设置页（24pt 参考线空画布 + 唯一蓝色实心按钮 + 取中标题浮出面板式偏好设置 + 紧贴页脚）、13pt 浮出面板 / 6pt 画布圆角 / 8pt 控件圆角与 40% 禁用态；色板、`ProcreateTokens`、`MetricLayout::BrushBoard`、`PageHeaderStyle::Gallery` 位于 `crates/gfs-skin/src/skins/procreate/`，GPUI 视觉原语与笔触引擎在 `apps/desktop-gpui/src/ui/procreate.rs`、整页在 `ui/procreate_pages.rs` / `ui/procreate_pages/*`、外壳在 `ui/procreate_shell.rs`。Rune / mirui / nsh 通过注册表自动出现 Procreate 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `playstation` 皮肤（显示名 PlayStation，受 PlayStation 设计语言启发，inspired by PlayStation）：GPUI 完整实现「深海光场 + 白色焦点框 + 四键几何符号」界面（深海底 Abyss `#030817` 绝不用纯黑、顶部冷光束 Beam `#0A3A8C` 50% 渐隐、玻璃面 `#0F1C36 @72%` 20 圆角 + 受光细边、字 White `#F4F7FB` / 次级 Mist `#8E9BB4`、强调 PS Blue `#0070D1` 全屏 ≤ 5% 只给主按钮 / 进度 / 选中短针、亮蓝 Glow `#3C9BFF` 给深底蓝色数字；符号色 △ `#3FD1A8` ○ `#FF5A6E` × `#7FA8FF` □ `#F08BD0` 只出现在 × 按键 / 按键提示 / 四键菱形 / 信息卡标题且 ≤ 90% 透明度；亮色为浅海白昼同构映射：海雾底 `#E9F0F9`、白玻璃面、深海军蓝字、墨色焦点框；无卡片投影与渐变、不用满宽方块柱、不放漂浮符号、不用纯黑 `#000`）；白色 2pt 焦点框（外扩 5 = 3pt 间隙 + 2pt 框）一屏只出现一次（仓库页在榜首图标、详情栏在主按钮、令牌页在输入台、设置页在登录台）；`MetricLayout::HomeRow`（按真实落后数排序的图标横排：榜首 84pt 持焦点框、其余 56pt 75% 透明度，紧凑英雄区 × 按键 62 Thin 大数字 + 12 根 4pt 针状序列末根白）、`PageHeaderStyle::Console`（宽字距眉标 + 32 Light 页名 + 玻璃计数胶囊）；仓库页 58px 主机列表行（36pt 玻璃图标块 + 18 Light 落后数 + 3pt 对数进度条 + 正圆勾选 + 选中行 Glow 淡底与 3pt PS Blue 短针）与无轨道文字分段（五个筛选标签全露，选中白 Medium + 2pt PS Blue 短下划线）；详情栏按主机游戏主页结构（76pt 图标 → 32 Light 多行不截断名称 → 行动排紧跟标题：焦点框 + PS Blue 胶囊「× 打开 GitHub」+ 玻璃「△ 检查」「□ 同步」→ × 按键落后数 + 针状序列 → □ 仓库信息 / ○ 同步状态两张玻璃信息卡 → 页底按键提示）；令牌页为问一问结构（34 Light 多行大标题、120pt 四键菱形 + Beam 光晕、无底色建议行、焦点框输入台 + 蓝色 × 圆键、玻璃令牌列表）；设置页为居中资料页（120pt 玻璃圆盘四键徽记、焦点框登录台 + 蓝色 × 圆键、偏好设置玻璃列表、页尾按键提示 + footer 贴底）；色板、`PlaystationTokens`、`MetricLayout::HomeRow`、`PageHeaderStyle::Console` 位于 `crates/gfs-skin/src/skins/playstation/`，视觉原语在 `apps/desktop-gpui/src/ui/playstation.rs`、外壳在 `ui/playstation_shell.rs`、整页在 `ui/playstation_pages.rs` / `ui/playstation_pages/{details,tokens,settings}.rs`。Rune / mirui / nsh 通过注册表自动出现 PlayStation 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 PlayStation 的商标、Logo 或业务素材。
- `apps/desktop-gpui` 接入共享 `gfs-skin` 的 `tailscale` 皮肤（显示名 Tailscale，受 Tailscale 设计语言启发，inspired by Tailscale）：GPUI 完整实现「暖白纸 + 点阵拓扑画布 + 近黑结果节点」界面（暖白底 `#F9F7F6` 不是冷白 / 白卡 10 圆角 + 1px `#DAD6D5` edge 描边 + 唯一 `0 1 2` 5% 轻影 / 发丝线 `#EEEBEA` / 暖灰 `#AFACAB` `#706E6D` `#2E2D2D` / 近黑 `#1F1E1E`；蓝 `#4B70CC` 只给主按钮、活跃链路与下划线 Tab，绿 `#1EA672` 只给在线 / 已最新状态点，无渐变无玻璃无大投影；暗色「暖夜纸」底 `#1B1A19` 卡 `#242322` 蓝 `#7C99E0` 绿 `#38BC8A` 锚点 `#0F0E0E`，灰阶偏红暖调）；等宽只排 ASCII（`owner/name` 地址、`YYYY-MM-DD` 日期、`from → to` 数字、`$ fork-sync status` 终端命令），中文用无衬线；`MetricLayout::TopologyBand`、`PageHeaderStyle::Breadcrumb`、`TailscaleTokens` 位于 `crates/gfs-skin/src/skins/tailscale/`，视觉原语（12pt 细点网格拓扑画布、三段节点与 1pt/1.5pt 链路 + 5pt 实心圆点、虚线、等宽链路标签、近黑结果节点 / 终端块、14 根对数高度包条 `packet_heights`/`packet_strip`、走势 `trend_line`、标签胶囊、空态）与纯函数在 `apps/desktop-gpui/src/ui/tailscale.rs`，外壳在 `ui/tailscale_shell.rs`（暖白纸标题栏 + 节点连线小标 + 等宽面包屑、PAGES 侧栏与 blue-50 选中、TOKENS 下拉、等宽状态栏与键帽提示、白卡 Toast），整页在 `ui/tailscale_pages.rs` / `ui/tailscale_pages/{details,tokens,settings}.rs`（仓库页 Hero 拓扑卡 + why 原句 + 14 天提交包条、56px 设备行、下划线 Tab；详情最小 420 宽含设备头 / 拓扑 why / 同屏 14 仓库走势卡 / 等宽键值块 / 底部实心栏；令牌页「令牌流向」三节点拓扑 + `›` 提示符输入 + 蓝色发送键；设置页登录拓扑 + 单行偏好设置白卡 + 唯一近黑 `$ fork-sync status` 终端块收底）；Rune / mirui / nsh 通过注册表自动出现 Tailscale 选项，仅按共享色板 / 圆角 / 排版通用渲染。只借鉴色彩、字体、圆角与排版语言，不使用 Tailscale 的商标、3×3 点阵 Logo 图形或业务素材。
- `apps/desktop-rune` 使用 Rune pre-release，固定到 `dev` 提交 `62eb91342221d03f30280ffb2249132fde6822d1`（2026-12-22）。该版本已退役旧的 `winit`/`wgpu-hal`/`naga`/`parley_engine`/`accesskit_*`/`sctk-adwaita` `[patch.crates-io]` 条目，升级时只需同步根 `Cargo.toml` 的 `rune` rev 并重跑 `cargo check --workspace`。应用关闭了 Rune 默认特性，必须显式保留 `virtual-list`（否则 `virtual_rows` 编译为空桩、仓库表格不挂载行）；验证用 `--features rune-tooling` 开启 `--snap`/`--tree`/`--script`。已接入共享 `gfs-skin`（默认 / Nothing / Apple / Figma / Framework / Feishu / Teenage Engineering / Nomos / reMarkable），Apple 为受 Apple iOS 26 启发的「空气感玻璃」皮肤（仅借鉴色彩、字体、圆角与排版，不使用 Apple 的商标、Logo 或业务素材），Figma 按共享色板/圆角/排版通用渲染；Default / Nothing 使用不透明材质回退。功能与信息架构仍以 GPUI 为基准。`vendor/gpu-allocator` 仍把 `windows` 收紧到 0.62。
- Rune 端自绘标题栏使用 `Titlebar::new(60).controls(false)`：透明标题栏、悬浮玻璃侧栏、26pt 内容卡片；保留系统缩放边缘、Aero Snap、Alt+Space 与右键系统菜单；`gfs-platform::window::Platform::install_snap_layouts` 通过 Win32 子类化把最大化按钮映射为 `HTMAXBUTTON` 并接管点击（右侧 inset 54、尺寸 36×36、顶部 12），Windows 11 Snap Layouts 可用。滚轮显式配置 `wheel_line(100.0)` + `WheelCurve::Chromium` 对齐 GPUI（175% DPI 下单格约少 1 帧，属量化差异）；滚动条轨道空白单击翻页，列换位有插入线。文本 `FontSmoothing::DirectWrite`，系统字体栈为 Segoe UI Variable / Microsoft YaHei UI。
- `apps/multi-nsh` 使用 nsh 0.10.1（纯 Rust root + `nsh-base` 行为组件），不依赖
  `nsh-miuix`；视觉采用应用自有的 Nothing-inspired 设计系统（只借鉴色彩、字体、圆角与
  排版语言，不使用 Nothing 商标、Logo 或业务素材）：纯黑底/冷灰阶、每屏最多一处红色点缀、
  代码绘制 5×7 点阵数字与「全暗点阵圆盘 + 中心红点」空态、中文 Light 标题、26px widget
  圆角、999px 胶囊控件与发丝线。
  桌面端为 48px 标题条 + 184/48px 侧栏 + 表格/详情工作区；窗口 <1080px 时侧栏切换为底部
  导航；移动端为安全区头部 + 单列列表 + 底部胶囊导航 + 全屏详情。侧栏宽度与 `gfs-state`
  基准一致（184/48），Store 不再做宽度补偿。
  仓库表格是业务数据网格，用 nsh `list`、发丝线、自绘复选框与 `nsh_base::Menu`/`dialog`
  组合实现；全窗口覆盖层宿主必须 `pointer_events(BoxNone)`，否则会吞掉外壳点击。
  Android/iOS 打包需 nsh CLI ≥ 0.10.1（与 `nsh-core`/`nsh-base`/`nsh-platform-windows`
  版本一致）；nsh CLI 会拒绝非 checkout 的 `nsh-core` 路径补丁，执行 CLI 前需临时移除
  根 `[patch.crates-io] nsh-core` 并恢复 `Cargo.lock`。本轮已在 Windows 1180×760、980×640、
  1600×900 与强制移动端 420×860 上通过 fixture 截图核对明暗主题；Android/iOS 真机打包与
  本轮键盘交互未重新验证。
- `apps/mobile-rn` 通过 `crates/gfs-ffi` 的新 C ABI（camelCase JSON）复用 `gfs-state`；构建需要 JDK 17、Android SDK/NDK 27.1、CMake 3.22.1 与 Android Rust targets，iOS 需 macOS/Xcode/CocoaPods。RN 端不恢复桌面 `start_page`，使用独立应用沙盒与 Keystore/Keychain 密钥。
- `vendor/nsh-core` 是 nsh-core 0.10.1 的定向副本：仅为 `FlexWrap` 匹配补通配兜底。
  taffy 0.16.1 的 `flexbox_balance` 特性（blitz/stylo_taffy 在同一 workspace 构建时
  开启）会新增 `Balance`/`BalanceReverse`，而 nsh 只使用 NoWrap/Wrap/WrapReverse；
  升级 nsh 时必须重新应用此补丁并重跑 `cargo check --workspace`。
