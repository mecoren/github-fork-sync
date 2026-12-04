# GPUI 桌面版 GitHub Fork 批量同步 — 实施计划

- 日期：2026-12-03
- 目标仓库：`C:\Develop\project\00_AI\github-fork-sync`
- 参考项目：`C:\Develop\project\00_AI\Argus`
- 产物：Windows x64 便携单文件 `github-fork-sync.exe`（无 WebView2、无安装器、无外部资源目录）

---

## 1. 摘要

把现有单文件网页工具 [github-fork-sync.html](file:///C:/Develop/project/00_AI/github-fork-sync/github-fork-sync.html) 重写为 Rust + GPUI Kit 原生桌面应用，功能保持等价，界面与应用壳按 Argus 的任务管理器完整复刻：

- 自定义标题栏（48 px）+ 侧边导航（184 px / 48 px 折叠）+ 页面指标带（128 px）+ 虚拟表格卡片 + 右侧详情栏（348 px）+ 状态栏。
- 页面按本工具的功能重排为「仓库 / 令牌 / 设置」，不照搬进程、性能等无关页面。
- 列表使用 GPUI Kit `DataTable` + 虚拟行，复刻 Argus 的 30 px 行高、34 px 表头、4 px 行内缩、10 px 单元格内边距、无斑马纹、自定义滚动条与悬停/选中效果。
- 性能按 Argus 的做法落地：行数据只构建一次并共享、过滤/排序只生成索引、状态用 HashMap 查找、后台事件批量合并后只通知一次、可视区虚拟化、主题调色板缓存。
- 单 exe：静态链接 VC 运行库、资源与图标全部嵌入、GPUI 自带 Windows manifest；仅依赖 Windows 自带的系统 DLL。

---

## 2. 当前状态分析

### 2.1 现有网页应用

| 能力 | 实现位置 | 桌面端处理 |
| --- | --- | --- |
| 亮/暗主题令牌 | HTML 20–90 行 | 迁移为 `resources/theme.json` + `src/theme.rs` |
| 三栏布局 | HTML 211–228 行 | 改为 Argus 应用壳，功能信息放入表格与详情栏 |
| 多 Token 保险库（增/改/删/切换） | HTML 247–408、1024–1316 行 | 新增「令牌」页面，DPAPI 加密落盘 |
| 仓库加载与分页 | HTML 1666–1704 行 | `GET /user/repos?affiliation=owner&sort=updated&per_page=100` 直到不足 100 |
| 搜索、只看 Fork、状态筛选计数 | HTML 1464–1512 行 | 纯逻辑模块 + 工具栏/筛选 Chip |
| Fork 状态检查 | HTML 1716–1772 行 | `compare` API，4 并发，逐行状态 |
| 批量同步 | HTML 1774–1836 行 | `merge-upstream`，4 并发，确认框 + 进度 + 结果分类 |
| 选中/全选 | HTML 1513–1533 行 | 表格复选框 + Ctrl+A；与「详情选中行」分离 |
| 错误详情 | HTML 975–981、1409–1434 行 | 状态单元格点击弹出锚定 Popover |
| 主题切换与持久化 | HTML 1994–2028 行 | 设置页（跟随系统/亮/暗）+ `settings.json` |
| 外部链接 | HTML 744–755、895–929 行 | `cx.open_url()` 打开系统浏览器 |

现有文件仅一个 HTML，无 Git 仓库、无构建配置。本机工具链已验证为 `rustc 1.100.0`、`stable-x86_64-pc-windows-msvc`，与 Argus 的 `rust-version = 1.100.0` 一致。

### 2.2 Argus 参考基线

| 参考点 | 位置 | 本计划采用方式 |
| --- | --- | --- |
| 应用启动/窗口 | `src-gpui/src/frontend.rs` 795–836 行 | `gpui_kit::application().run` + `TitleBar::window_options()` + Mica/不透明回退 |
| 标题栏与窗口按钮 | `src-gpui/src/frontend/caption.rs` 13–89 行 | 48 px 标题栏；46×32 原生 caption 区域；拖动区 |
| 侧边导航尺寸 | `src-gpui/src/frontend/layout.rs` 11–17、85–91 行 | 184 px 展开 / 48 px 折叠 / 选中 3×16 px 指示条 |
| 表格几何 | `src-gpui/src/frontend/tables.rs` 61–80 行 | 行高 30、行内缩 4、单元格内边距 10 |
| 表格组件配置 | `src-gpui/src/frontend/tables/view.rs` 94–106 行 | `.small()`、表头 34 px + 字号增长、无边框/无斑马纹/隐藏默认滚动条 |
| 虚拟行 | `src-gpui/src/frontend/tables/body.rs` 83–102 行 | `uniform_list` 思路；本应用直接使用 `DataTable` 的虚拟列表 |
| 主题令牌 | `resources/theme.json` 1–149 行 | 复用亮/暗色值、字体族、字号与行高 |
| 视觉规范文档 | `docs/design/window.md` 25–61 行、`docs/architecture/frontend.md` | 标题栏、页面栏、状态栏、对话框、字体与 DPI 规则 |
| 单 exe/静态运行库 | `docs/development/build.md` 9–35 行、`build-support/windows-runtime.rs` 12–38 行 | 复制静态 VC 运行库做法；UCRT 保持系统动态 |
| 图标资产 | `src-gpui/src/frontend/assets.rs` 11–26 行 | `gpui_kit::assets::icon_assets!` + Lucide 图标子集 |

明确不复制的内容：Argus 的 vendored `gpui-pre` 补丁、进程行自绘（`tables/body.rs` 的完整实现）、区域重放缓存、任务栏/托盘/更新器、多语言、进程图标缓存。本应用只有几百到上千行仓库，使用 GPUI Kit 0.11 的虚拟表格即可达到同等流畅度。

---

## 3. 技术选型（已决策）

| 项 | 版本/选择 | 理由 |
| --- | --- | --- |
| GPUI 套件 | `gpui-kit = "=0.11.0"`（2026-11-23 发布，当前最新） | 一站式引入 gpui / gpui-base / gpui-component / 默认资产 |
| GPUI 内核 | `gpui-pre = 0.3.14`（由 gpui-kit 传递锁定） | 与 gpui-kit 0.11.0 配套；不 vendor、不打补丁 |
| Rust | 1.100.0 stable MSVC，edition 2024 | 与 Argus 一致；本机已安装 |
| HTTP | `reqwest 0.13`（`native-tls`、`system-proxy`、`stream`、`json`） | 使用 Windows SChannel，无 OpenSSL DLL |
| 异步 | `tokio 1`（rt-multi-thread、sync、time）+ `async-channel 2` | 专用后台线程运行网络请求，事件回传 UI |
| 序列化 | `serde` + `serde_json` | 设置、Token 保险库、GitHub 响应 |
| 时间 | `time 0.3`（formatting、parsing、local-offset） | 相对时间与更新时间格式化 |
| Windows | `windows 0.62`（`Win32_Security_Cryptography`、`Win32_System_Memory`、`Win32_System_SystemInformation`） | DPAPI 加解密与系统版本判断 |
| 资源/图标 | `embed-resource 3` + `resources/app.ico` | 单 exe 内嵌图标、版本信息；GPUI 提供 manifest |
| 错误 | `anyhow` + 自定义 `ApiError` | 顶层错误与可展示错误分离 |
| 日志 | 自定义轻量文件日志（`log` + 简单 `Log` 实现） | 写入 `%LOCALAPPDATA%\github-fork-sync\logs\app.log`，便于定位 API/DPAPI 问题 |

决策：**不降级到 Argus 的 0.10.0，也不复制 vendored GPUI**。如果 0.11.0 某 API 与 Argus 源码不一致，以 docs.rs/gpui-kit 0.11 与本地 `cargo doc` 为准做适配。

---

## 4. 目标工程结构

```
Cargo.toml
rust-toolchain.toml
build.rs
build-support/
  windows-runtime.rs          # 静态链接 VC 运行库（改编自 Argus，保留来源注释）
resources/
  theme.json                  # 亮/暗令牌、字体、布局常量
  app.ico                     # 多尺寸应用图标
  logo.svg                    # 标题栏/关于页使用的 fork 标志
  fixtures/repos.json         # 500 条模拟仓库，用于无网络 UI/性能验证
src/
  main.rs                     # windows_subsystem + lib::run()
  lib.rs                      # gpui_kit::application().with_assets(...).run(...)
  app.rs                      # 根 Entity：壳状态、页面路由、全局动作
  assets.rs                   # AssetSource + Lucide 图标子集
  theme.rs                    # Palette、令牌解析、gpui-kit 主题安装
  settings.rs                 # %APPDATA% 设置读写、窗口位置恢复
  vault.rs                    # DPAPI Token 保险库
  github.rs                   # GitHub API 客户端与 DTO
  runtime.rs                  # Tokio Runtime、事件通道、会话代际
  model.rs                    # RepoRow / RepoStatus / 过滤 / 排序 / 计数
  format.rs                   # 相对时间、主页标签、Token 掩码
  logger.rs                   # 轻量文件日志
  ui/
    mod.rs
    titlebar.rs               # 48 px 标题栏、搜索框、caption 按钮
    nav.rs                    # 184/48 px 侧边导航与指示条
    statusbar.rs              # 28 px 状态栏与进度
    metrics.rs                # 128 px 指标带（4 张卡）
    repo_page.rs              # 仓库页组合
    repo_table.rs             # TableDelegate + 列定义 + 行渲染
    details.rs                # 348 px 详情栏
    tokens_page.rs            # Token 保险库页面
    settings_page.rs          # 设置页面
    dialogs.rs                # 确认框、遮罩、动画
    toasts.rs                 # 右下角通知栈
    widgets.rs                # 按钮 Tone、输入框包装、空态、加载态
scripts/
  capture-window.ps1          # 按进程名 PrintWindow 截图（不抢焦点）
prd/                          # 按用户规则生成，见阶段 0
```

---

## 5. UI 规格（按 Argus 复刻）

### 5.1 窗口与标题栏

- 默认窗口 1180×760；最小 980×640；居中显示；恢复上次窗口位置/最大化状态。
- Windows 11 22H2（build ≥ 22621）使用 `WindowBackgroundAppearance::MicaBackdrop`；其他系统使用 `Opaque`。判断用 `RtlGetVersion`，失败按不支持处理。
- 标题栏高 **48 px**：
  - 左侧：16 px 内边距，24 px fork 标志 + 「GitHub Fork 同步」+ 当前 Token 名称（次要色）。
  - 中部：搜索框占窗口宽度 30%，最大 480 px，仅仓库页显示；占位「搜索仓库…」，右侧 `Ctrl+F` 键帽提示。
  - 右侧：主题切换按钮 + 最小化/最大化(还原)/关闭三个 **46×32 px** 原生 caption 区域（`WindowControlArea::Min/Max/Close`），距离右上角 0；按钮下方余量注册拖动区。
- 标题栏其余空白注册 `WindowControlArea::Drag`，双击最大化。
- 不使用 Argus 的「置顶显示」按钮、托盘、任务栏监控。

### 5.2 布局常量（与 Argus 对齐）

| 常量 | 值 |
| --- | --- |
| 标题栏 | 48 px |
| 侧边导航展开/折叠 | 184 px / 48 px |
| 导航内缩 | 4 px；选中指示条 3×16 px |
| 页面内边距 | 16 px；卡片圆角 8 px |
| 指标带 | 128 px；大数字 34 px；指标 20 px；页面标题 26 px |
| 表格行高 | 30 px；行内缩 4 px；单元格内边距 10 px |
| 表头 | 34 px + 字号增长；上方 4 px |
| 详情栏 | 348 px（可拖 280–480 px，双击复位） |
| 状态栏 | 28 px |
| 正文 | 13 px，行高 1.4；数字启用 `tnum` |

### 5.3 侧边导航

- 页面：**仓库**（GitFork 图标）、**令牌**（KeyRound）、**设置**（Settings）。
- 展开时图标 + 文案；折叠时仅图标，悬停 Tooltip 显示名称。
- 选中项：左侧 3×16 px accent 指示条 + `hover-strong` 底色；指示条用 250 ms 缓动移动到新项。
- `Ctrl+B` 折叠/展开，宽度状态写入设置。
- 底部显示当前 Token 名称与状态点（未选 Token 时显示「未选择 Token」）。

### 5.4 仓库页

从上到下：

1. **页面栏**：标题「仓库」+ 26 px；副标题「批量同步 Fork 到上游默认分支」；右侧按钮「检查状态」「同步选中 (N)」（主按钮）。
2. **指标带**（128 px，4 张卡）：
   - 仓库总数 / Fork 数 / 落后上游 / 已选 Fork。
   - 大数字 34 px；标签 12 px 次要色；落后数字使用 warning 色，已选使用 accent。
3. **表格卡片**（8 px 圆角、`layer` 半透明底、1 px `stroke` 边框）：
   - 工具栏（44 px）：搜索框（页内同步标题栏搜索）、「只看 Fork」复选框、筛选 Chip（全部/落后/领先/最新/异常，带计数）、右侧「重新加载」图标按钮。
   - 表头 + 虚拟行 + 自定义滚动条。
   - 空态：无 Token → 「添加令牌」按钮跳转令牌页；无仓库 → 「加载仓库」；筛选无结果 → 「没有匹配的仓库」。
4. **右侧详情栏**（348 px，可拖拽/折叠）：选中仓库的名称、Fork 徽章、可见性、描述、主页、默认分支、上游仓库、最近更新、状态详情、按钮「打开 GitHub」「检查状态」「同步」。
5. **状态栏**（28 px）：当前 Token、仓库/Fork 计数、检查或同步进度条、并发数。

### 5.5 表格列

| 列 | 宽度策略 | 内容 |
| --- | --- | --- |
| 选择 | 固定 36 px | 复选框；表头全选当前筛选结果 |
| 仓库 | 固定左侧，最小 240 px，可伸缩 | 16 px fork/book 图标 + `owner/name`（owner 次要色） |
| 描述 | 弹性，最小 220 px | 单行省略；无描述显示「—」 |
| 主页 | Fit 90–160 px | 只显示域名或 `owner/repo`；点击打开浏览器 |
| 状态 | 固定 150 px | 状态胶囊：落后 N / 领先 N / 已是最新 / 同步中 / 冲突 / 失败 |
| 更新 | 固定 110 px | 相对时间（如「3 小时前」），悬停显示绝对时间 |

- 行高 30 px，行内缩 4 px；悬停 `hover` 底色、选中 `accent 12%` 底色，左侧 2 px accent 标记表示详情选中行。
- 排序：仓库名、状态、更新时间可点击表头排序；默认更新时间倒序（与 API 返回一致）。
- 键盘：`Ctrl+F` / `/` 聚焦搜索；`Ctrl+A` 全选当前筛选结果；`Esc` 清空搜索/关闭浮层；上下键移动详情选中行；空格切换同步勾选。
- 状态单元格有 `detail` 时可点击，弹出 360 px 锚定 Popover，显示完整错误文本与「复制」按钮。

### 5.6 主题令牌

以 Argus `resources/theme.json` 为基础，保留本应用需要的子集：

| 令牌 | 亮色 | 暗色 |
| --- | --- | --- |
| accent | `#0067c0` | `#4cc2ff` |
| ink | `#1b1c22` | `#f1f2f6` |
| window-bg | `#f3f3f3` | `#202020` |
| ink-2 / ink-3 | `#5b5f6d` / `#8e92a0` | `#a9adbb` / `#6f7384` |
| layer / layer-strong | `rgb(255 255 255 / .5)` / `.78` | `rgb(255 255 255 / .035)` / `.06` |
| hover / hover-strong | `rgb(0 0 0 / .04)` / `.06` | `rgb(255 255 255 / .045)` / `.08` |
| stroke / stroke-strong | `rgb(0 0 0 / .075)` / `.14` | `rgb(255 255 255 / .07)` / `.12` |
| danger | `#c42b1c` | `#ff6a5c` |
| success（取 Argus net） | `#1f9d55` | `#4fd18b` |
| warning（取 Argus io） | `#c27a00` | `#f4b446` |
| info（取 accent） | `#0067c0` | `#4cc2ff` |
| scroll-thumb / hover | `rgb(0 0 0 / .22)` / `.38` | `rgb(255 255 255 / .2)` / `.34` |
| tip | `rgb(252 252 253 / .96)` | `rgb(44 45 52 / .96)` |

- Mica 可用时窗口背景透明，卡片用 `layer`；不可用时窗口背景为 `window-bg` 实色。
- `Palette::current(cx)` 按主题缓存，禁止每帧解析颜色字符串。
- 字体：`Segoe UI Variable Text` → `Segoe UI` → `Microsoft YaHei UI`；等宽 `Cascadia Mono` → `Consolas`；提示框 `Segoe UI` → `Microsoft YaHei UI`。
- 主题跟随系统：读取 `WindowAppearance`，用户手动选择后以设置为准。

### 5.7 交互与动画

- 导航指示条 250 ms；页面切换 250 ms 淡入（不做 Argus 的整页滑动重放）。
- 对话框：96% → 100% 缩放 250 ms，`cubic-bezier(0,0,0,1)`；遮罩 167 ms 淡入/淡出。
- Toast：右下角堆叠，5 s 自动消失；悬停暂停；167 ms 淡出。
- Tooltip：500 ms 延迟；滚动、按键、点击时隐藏。
- 所有动画在「减少动态效果」系统设置下直接切换（读取 `WindowAppearance`/系统动画设置；若不可读则按开启处理）。

---

## 6. 数据与状态设计

### 6.1 核心类型

```rust
struct RepoRow {
    id: u64,
    full_name: Arc<str>,
    owner: Arc<str>,
    name: Arc<str>,
    fork: bool,
    description: Arc<str>,
    homepage: Option<Arc<str>>,
    default_branch: Arc<str>,
    parent_full_name: Option<Arc<str>>,
    parent_default_branch: Option<Arc<str>>,
    html_url: Arc<str>,
    private: bool,
    archived: bool,
    stars: u32,
    language: Option<Arc<str>>,
    updated_at: OffsetDateTime,
}

enum StatusKind { Unknown, Checking, Behind, Ahead, Latest, Synced, Problem }

struct RepoStatus {
    kind: StatusKind,
    behind: u32,
    ahead: u32,
    text: Arc<str>,
    detail: Option<Arc<str>>,
    checked_at: Option<OffsetDateTime>,
}

enum StatusFilter { All, Behind, Ahead, Latest, Problem }
```

根状态集中在 `app.rs` 的 `ForkSyncApp` 内联子结构中（不增加热路径 Entity 间接层）：

```rust
struct ForkSyncApp {
    page: Page,
    nav: NavState,
    vault: VaultState,
    repos: RepoState,     // Arc<Vec<RepoRow>> + view_indices + statuses + sync_selected
    detail: DetailState,  // selected_repo_id
    dialogs: DialogState,
    toasts: Vec<Toast>,
    settings: Settings,
    session: u64,
}
```

### 6.2 GitHub API

- 基础地址 `https://api.github.com`；请求头：
  - `Accept: application/vnd.github+json`
  - `X-GitHub-Api-Version: 2022-11-28`
  - `Authorization: Bearer <token>`
  - `User-Agent: github-fork-sync/1.0`
- 加载：`GET /user/repos?affiliation=owner&sort=updated&per_page=100&page=N`，直到返回不足 100。
- 父仓库：优先使用行内 `parent`；缺失时 `GET /repos/{full_name}` 并缓存。
- 检查：`GET /repos/{parent.full_name}/compare/{parent.default_branch}...{owner}:{default_branch}`；`behind_by > 0` 为落后，否则 `ahead_by > 0` 为领先，否则最新。
- 同步：`POST /repos/{full_name}/merge-upstream`，body `{"branch": "<default_branch>"}`；200 按 `merge_type` 区分 `none`（已是最新）/`merge`/快进；409 为冲突；其他状态取 `message`。
- 错误统一为 `ApiError { status, message, detail }`；403 且提示 rate limit 时，detail 追加剩余额度与重置时间（若响应头存在）。
- 请求超时：连接 10 s、总 30 s；系统代理开启。

### 6.3 并发、会话与刷新

- 专用 Tokio Runtime 在后台线程创建；UI 线程只收发事件。
- `runtime.rs` 暴露 `load_repos(token)`、`check_status(repos)`、`sync(repos)`，内部使用 `buffer_unordered(concurrency)`（默认 4）。
- 每次加载/检查/同步递增 `session`；所有事件携带 `session`，UI 丢弃旧会话事件。Token 切换、重新加载、页面退出都会递增会话。
- 事件批量合并：接收循环一次 `try_recv` 清空队列，应用全部事件后最多每 16–33 ms `cx.notify()` 一次；500 条状态更新不得触发 500 次重绘。
- 进度事件每完成一行发送一次；UI 只更新状态栏文本与进度，不重建整张表。
- 检查/同步期间禁用对应按钮；允许滚动、搜索、查看详情。
- 同步前必须弹确认框，说明「只更新默认分支；有本地改动可能产生合并提交或冲突」。
- 结果分类计数：已更新 / 本来最新 / 冲突 / 失败；完成后 Toast + 状态栏汇总。

### 6.4 Token 保险库（DPAPI）

- 路径：`%APPDATA%\github-fork-sync\tokens.dat`。
- 数据：`Vault { active_id: Option<String>, tokens: Vec<TokenEntry { id, name, value }> }` → JSON → `CryptProtectData` → 文件。
- 读取：`CryptUnprotectData` → JSON；失败时把原文件重命名为 `tokens.dat.bak-<时间戳>`，以空保险库启动，并 Toast 说明原因；不得静默覆盖原文件。
- UI：名称（最多 40 字）+ Token 值（密码框）；保存/编辑/删除（删除需确认）；点击条目设为当前 Token；掩码显示前 4 + `••••` + 后 4；提供「显示/隐藏」按钮，不持久化显示状态。
- 切换 Token：清空仓库、状态、勾选与详情，自动重新加载仓库（若仓库页可见）；加载失败显示 Toast。
- 安全提示文案：「Token 使用当前 Windows 用户的 DPAPI 加密保存在本机，不会上传到其他服务；所有请求仅发往 api.github.com。」

### 6.5 设置

`%APPDATA%\github-fork-sync\settings.json`，原子写入（临时文件 + rename），默认值：

```json
{
  "theme": "system",
  "font_scale": 1.0,
  "concurrency": 4,
  "nav_expanded": true,
  "details_shown": true,
  "details_width": 348.0,
  "window": null,
  "start_page": "repos"
}
```

- 窗口位置/大小/最大化在移动、缩放、关闭时更新（500 ms 防抖）。
- 主题、字号缩放、并发数修改立即生效；并发数范围 2–8。
- 不保存搜索词、筛选、勾选等临时状态。

### 6.6 性能规则（与 Argus 对照）

1. `repos: Arc<Vec<RepoRow>>` 只构建一次；过滤/排序只生成 `Vec<u32>` 索引，不克隆行。
2. 行的显示字符串（`owner/name`、相对时间、状态文本）在数据落地时预计算。
3. 状态、父仓库缓存使用 `HashMap<u64/String, _>`，单元格内 O(1) 查找。
4. 主题 `Palette` 按主题缓存，不在渲染路径解析颜色。
5. 表格虚拟化：只构建可视行；表头与行分离，滚动不重建工具栏/指标带/详情栏。
6. 悬停只改底色，不触发整表重建；Tooltip 延迟显示。
7. 后台事件批量应用，单次 `cx.notify()`；进度更新只改状态栏。
8. 图标使用已嵌入的 Lucide SVG；不使用远程头像，避免图片解码与网络抖动。
9. 列宽使用固定/弹性轨道，不对全部行做文本测量；描述单行省略。
10. 发布构建开启 `lto = "fat"`、`codegen-units = 1`、`strip`、`panic = "abort"`；开发构建依赖 `opt-level = 2`。

---

## 7. 实施步骤

### 阶段 0：PRD 与设计文档（用户规则要求）

- 新建 `prd/github-fork-sync-desktop/requirements.md`：
  - 背景、目标、用户故事；功能需求 F1–F10（Token、加载、搜索、筛选、检查、同步、详情、主题、持久化、快捷键）及验收标准；非功能需求（性能、DPI、安全、单 exe、Windows 10/11）；不在范围内事项。
- 新建 `prd/github-fork-sync-desktop/design.md`：
  - 本计划的架构、模块职责、状态图、API 时序、UI 规格、存储格式、错误处理、构建与验证方案。
- 生成后向用户汇报并等待确认，再进入编码（用户规则要求「设计文档确认后再写代码」）。

### 阶段 1：工程骨架与可运行窗口

- 创建 `Cargo.toml`、`rust-toolchain.toml`（1.100.0）、`build.rs`、`build-support/windows-runtime.rs`、`.gitignore`（`target/`、`*.local/`）。
- `build.rs`：静态 VC 运行库配置 + `embed-resource` 嵌入图标/版本信息；GPUI 的 `windows-manifest` 特性提供 manifest。
- `src/main.rs` / `src/lib.rs`：`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`；`gpui_kit::application().with_assets(assets::Assets).run`；`gpui_kit::init`；打开 1180×760 窗口。
- `resources/theme.json`、`resources/logo.svg`、`resources/app.ico`；`src/assets.rs` 使用 `gpui_kit::assets::icon_assets!` 注册所需 Lucide 图标（GitFork、Book、KeyRound、Settings、Search、ExternalLink、RefreshCw、Check、TriangleAlert、CircleX、Trash、Eye、EyeOff、Plus、ChevronDown、PanelRight 等）。
- 验收：`cargo run` 出现带标题栏的空白窗口；`cargo build --release` 产出单个 exe；`dumpbin /dependents` 无 VC 运行库 DLL。

### 阶段 2：应用壳（标题栏 / 导航 / 状态栏）

- `src/app.rs`：根 Entity、`Page` 枚举、页面路由、全局快捷键。
- `src/ui/titlebar.rs`：48 px 标题栏、搜索框（仅仓库页）、主题按钮、46×32 caption 区域、拖动区。
- `src/ui/nav.rs`：184/48 px 导航、3 个页面、选中指示条 250 ms 动画、`Ctrl+B`、底部 Token 状态。
- `src/ui/statusbar.rs`：28 px 状态栏、进度条与并发数。
- `src/settings.rs`：设置加载/保存、窗口状态恢复。
- `src/theme.rs`：Palette、`ThemeMode`、Mica 判断、字号缩放。
- 验收：亮/暗/跟随系统切换即时生效；窗口缩放时导航/标题栏不跳动；中文 IME 在搜索框可用；重启恢复窗口位置与主题。

### 阶段 3：数据层与 GitHub 客户端

- `src/model.rs`：`RepoRow`、`RepoStatus`、过滤/排序/计数纯函数，附带单元测试。
- `src/github.rs`：DTO、`GithubClient`、分页、compare、merge-upstream、错误映射。
- `src/runtime.rs`：Tokio Runtime、事件枚举、会话代际、并发池、批量事件。
- `src/format.rs`：相对时间、主页标签、Token 掩码，附带单元测试。
- `src/logger.rs`：文件日志。
- `src/vault.rs`：DPAPI 读写与损坏文件处理，附带 roundtrip 测试。
- `resources/fixtures/repos.json`：500 条模拟仓库；`--fixture` 模式跳过网络。
- 验收：`cargo test` 通过；fixture 模式能加载 500 行；真实 Token 能分页加载仓库；错误显示为可读 Toast。

### 阶段 4：仓库页与虚拟表格

- `src/ui/metrics.rs`：4 张指标卡，数值随状态/勾选更新。
- `src/ui/repo_page.rs`：页面栏、工具栏、筛选 Chip、表格卡片、空态、详情栏组合。
- `src/ui/repo_table.rs`：
  - `TableDelegate` 实现：列定义、行数、行渲染、排序、选择、全选。
  - `DataTable::new(state).small().header_row_height(...).bordered(false).stripe(false).scrollbar_visible(false, false)`，复刻 Argus 表格配置。
  - 行：30 px、4 px 内缩、10 px 单元格内边距；名称列固定左侧；状态胶囊；错误详情点击。
  - 自定义滚动条（Argus `scrollbar.rs` 的简化版：滑块 6 px、圆角、悬停加深、拖动定位）。
- `src/ui/details.rs`：348 px 详情栏、拖拽 280–480 px、双击复位、折叠按钮。
- 验收：搜索/筛选/排序/全选/选中详情行为正确；滚动 500 行无卡顿；窄窗口自动折叠详情栏与导航。

### 阶段 5：状态检查与批量同步

- 工具栏「检查状态」：4 并发检查当前筛选后的 Fork；逐行更新状态；进度显示「检查 12/86」。
- 「同步选中」：确认框（数量、只更新默认分支、冲突风险）；执行后逐行更新；结果 Toast 汇总；冲突行显示「冲突，需手动处理」与错误详情。
- 会话代际：切换 Token、重新加载、离开页面时旧事件丢弃。
- 验收：fixture 模式可模拟落后/领先/最新/冲突/失败；真实环境用测试 Fork 验证 `merge-upstream`；同步期间 UI 可滚动与搜索。

### 阶段 6：令牌页与设置页

- `src/ui/tokens_page.rs`：Argus 设置页样式的卡片列表 + 添加表单 + 激活/编辑/删除 + 安全提示；删除确认框；DPAPI 读写。
- `src/ui/settings_page.rs`：主题（跟随系统/亮/暗）、字号缩放（100/110/125%）、并发数（2/4/8）、关于（版本、GitHub 链接）。
- `src/ui/dialogs.rs`：确认框与遮罩动画；`src/ui/toasts.rs`：右下角通知栈。
- 验收：Token 增删改查、切换后自动重新加载、重启后自动恢复；设置即时生效并持久化。

### 阶段 7：细节打磨

- 空态/加载态/错误态；按钮禁用与忙碌态；键盘快捷键；无障碍标签（`role`、`aria_label`）。
- 标题栏搜索与页内搜索同步；`Esc` 清空；`/` 聚焦。
- 中文字体回退、`tnum` 数字、DPI 100/125/150% 布局检查。
- 应用图标、版本资源、窗口标题、关于页。
- `scripts/capture-window.ps1`：按进程名查找 HWND，用 `PrintWindow` 保存 PNG，不激活窗口。

### 阶段 8：验证与打包

- 运行完整验证（见第 9 节）；修复所有 clippy 警告与测试失败。
- 生成发布构建，确认单 exe、体积、依赖 DLL、启动速度。
- 用 fixture 模式做 500 行滚动与空闲性能检查。
- 更新 `prd/` 文档中的最终验收结果与已知限制。

---

## 8. 假设与决策

1. **Windows only**：目标 Windows 10/11 x64；DPAPI、Mica、caption 区域均为 Windows 实现；不支持 macOS/Linux。
2. **保留现有 HTML**：`github-fork-sync.html` 原样保留，作为网页版与视觉参考，不删除、不改写。
3. **中文单语**：界面文案直接以中文常量维护，不引入 i18n 框架；代码标识符全英文。
4. **不复制 Argus 的 vendored GPUI 补丁**：使用 gpui-kit 0.11.0 原版；Argus 的表格自绘与区域重放属于其 165 Hz 任务管理器场景，本应用不需要。
5. **不复刻 Argus 的进程页/性能页/托盘/更新器/任务栏监控/置顶按钮**：只复刻应用壳、主题、表格、详情栏、对话框、状态栏与动效。
6. **不显示远程头像**：使用 Lucide 仓库/分支图标，避免额外网络与解码开销。
7. **Token 安全**：DPAPI 加密文件；不提供明文导出；损坏文件备份而非覆盖。
8. **单 exe**：无安装器、无自动更新、无外部资源目录；设置与 Token 位于 `%APPDATA%`。
9. **不签名**：发布 exe 未签名，Windows SmartScreen 可能提示；签名不在本次范围。
10. **gpui-kit 版本锁定**：`=0.11.0`；如遇编译/API 问题，做最小适配，不降级、不 vendor。

---

## 9. 验证步骤

### 9.1 自动检查

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### 9.2 功能验证（fixture，无网络）

```powershell
cargo run -- --fixture
```

核对：
- 500 行仓库加载；搜索、只看 Fork、4 个状态筛选 Chip 计数正确。
- 全选/取消全选、行勾选、详情选中、排序、错误 Popover。
- 模拟检查：落后/领先/最新/异常逐行出现，进度正确。
- 模拟同步：更新/最新/冲突/失败分类与 Toast 汇总。
- 亮/暗/跟随系统、字号 100/110/125%、窗口最小尺寸、导航折叠、详情栏拖拽。

### 9.3 真实 API 验证

- 添加真实 Token（`repo`、`workflow` 权限）；加载仓库；检查若干 Fork；只对一个**测试 Fork**执行同步。
- 验证 401（无效 Token）、403（权限/限流）、409（冲突）、网络断开四类错误展示。
- 切换 Token 后确认旧请求结果不会覆盖新列表。
- 微软拼音：搜索框、Token 名称输入、候选框位置、组合态下划线。

### 9.4 单 exe 与依赖检查

```powershell
cargo build --release
dumpbin /dependents target\release\github-fork-sync.exe
Get-Item target\release\github-fork-sync.exe | Select-Object Length
```

通过标准：
- 只有一个 exe；无 `vcruntime140.dll`、`msvcp140.dll`、WebView2、OpenSSL 等非系统依赖。
- 体积目标 20–40 MB（含 gpui-kit 与资源；不含中文字体）。
- 从任意目录启动，设置/Token 写入 `%APPDATA%\github-fork-sync`。
- 在未安装 VC++ 运行库的干净 Windows 10/11 环境可启动（至少在本机用 `dumpbin` + 临时目录验证；有条件时用 VM）。

### 9.5 性能验证

- fixture 500 行：连续滚动 10 s，观察无可感知卡顿；`gpui-kit` 的 `profiler` 特性输出帧时间。
- 空闲（无请求、无动画）CPU 接近 0；检查/同步时 UI 仍可交互。
- 500 条状态更新期间重绘次数受批量合并限制（目标 ≤ 30 次/秒）。
- 启动到首帧 < 1 s（release，SSD）。

### 9.6 视觉验证

- 用 `scripts/capture-window.ps1` 捕获窗口（不抢焦点），检查：
  - 标题栏 48 px、caption 按钮 46×32、拖动区正确。
  - 导航 184/48 px、指示条位置与动画。
  - 表格行高 30 px、表头 34 px、选中/悬停/状态色。
  - 详情栏 348 px、对话框 96%→100%、Toast 右下角堆叠。
  - DPI 125%/150% 下无模糊、无 1 px 错位。

---

## 10. 风险与回退

| 风险 | 影响 | 回退/对策 |
| --- | --- | --- |
| gpui-kit 0.11 与 Argus 0.10 API 不一致 | 编译失败或组件行为差异 | 以 docs.rs 0.11 与本地源码为准做最小适配；锁定 `=0.11.0`；不降级 |
| GPUI 中文 IME 在 Windows 上的候选框/组合态问题 | 搜索与 Token 输入不可用 | 阶段 2 尽早验证微软拼音；必要时改用组件库 `InputState` 的 IME 路径并记录已知限制 |
| Mica 透明背景与半透明卡片叠加异常 | 视觉发灰/穿透 | `RtlGetVersion` 仅 22621+ 启用；异常时回退 `Opaque` 实色 |
| 静态 VC 运行库与 embed-resource 链接失败 | 无法产出单 exe | 按 Argus `windows-runtime.rs` 原样适配；先用最小空窗口验证再接入业务 |
| DPAPI 在换用户/换机器后解密失败 | Token 丢失 | 备份损坏文件并提示重新输入；不自动覆盖；文档说明 Token 仅本机本用户可用 |
| DataTable 固定列 + 横向滚动布局问题 | 表格错位 | 优先使用 Argus 相同配置；若 0.11 行为变化，退回「无固定列 + 全表横向滚动」，视觉不变 |
| GitHub API 限流/网络错误 | 状态检查失败 | 403 限流提示剩余额度；逐行错误详情；不清空已有状态 |
| 同步操作有副作用 | 用户仓库被合并 | 二次确认；只同步勾选项；fixture 覆盖冲突/失败；真实测试只用测试 Fork |
| 单 exe 体积超预期 | 分发不便 | 保持 `strip` + fat LTO；移除未用 feature；不使用 UPX（避免杀软误报） |

---

## 11. 参考来源

- [gpui-kit 0.11.0（crates.io，2026-11-23）](https://crates.io/crates/gpui-kit)
- [gpui-component（crates.io）](https://crates.io/crates/gpui-component)
- [GPUI README（Windows：Win32 + DirectWrite）](https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/README.md)
- [Zed on Windows（DirectX 11 后端）](https://zed.dev/windows)
- [GPUI Kit 打包指南](https://gpui-kit.com/docs/packaging/)
- [GPUI Kit 体积实测](https://gpui-kit.com/shell/engine/)
- [GPUI README 中的 Assets/AssetSource 说明](https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/README.md)
- Argus 本地参考：`docs/architecture/frontend.md`、`docs/design/window.md`、`docs/development/build.md`、`resources/theme.json`、`src-gpui/src/frontend/{caption,layout,tables}.rs`
