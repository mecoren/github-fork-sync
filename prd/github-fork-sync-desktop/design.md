# GitHub Fork 批量同步（GPUI 桌面版）设计文档

## 1. 架构概览

```
GPUI UI 线程（ForkSyncApp Entity）
  ├─ 标题栏 / 导航 / 状态栏 / 页面
  ├─ RepoState：Arc<Vec<RepoRow>> + view_indices + statuses + sync_selected
  ├─ VaultState：Token 列表与当前 Token
  └─ 事件接收循环（async-channel）← 后台 Tokio Runtime
                                  ├─ GithubClient（reqwest）
                                  ├─ 并发池（buffer_unordered）
                                  └─ 会话代际（丢弃过期结果）
```

- 单 crate：`src/lib.rs` 提供 `run()`，`src/main.rs` 仅调用。
- 根状态集中在一个 Entity，避免热路径 Entity 间接层。
- 纯逻辑（过滤、排序、计数、格式化）放在 `model.rs` / `format.rs`，可单元测试。
- 网络在后台 Tokio Runtime；UI 只消费事件并批量通知。

## 2. 模块职责

| 模块 | 职责 |
| --- | --- |
| `app.rs` | 根 Entity、页面路由、全局动作、事件应用 |
| `theme.rs` | 令牌解析、`Palette` 缓存、gpui-kit 主题安装 |
| `settings.rs` | 设置与窗口状态持久化 |
| `vault.rs` | DPAPI 加密 Token 保险库 |
| `github.rs` | API 客户端、DTO、错误映射 |
| `runtime.rs` | Tokio Runtime、事件通道、会话代际、并发池 |
| `model.rs` | 仓库行、状态、过滤/排序/计数 |
| `format.rs` | 相对时间、主页标签、Token 掩码 |
| `ui/*` | 标题栏、导航、表格、详情、页面、对话框、Toast |

## 3. 状态模型

```rust
struct ForkSyncApp {
    page: Page,
    nav: NavState,
    vault: VaultState,
    repos: RepoState,
    detail: DetailState,
    dialogs: DialogState,
    toasts: Vec<Toast>,
    settings: Settings,
    session: u64,
}

struct RepoState {
    rows: Arc<Vec<RepoRow>>,
    view: Vec<u32>,                 // 过滤/排序后的索引
    statuses: HashMap<u64, RepoStatus>,
    sync_selected: HashSet<u64>,
    filter: StatusFilter,
    query: String,
    only_forks: bool,
    sort: SortKey,
    loading: bool,
    checking: bool,
    syncing: bool,
    progress: Option<Progress>,
}
```

## 4. API 时序

### 加载

```
UI: 选择 Token → session += 1
Runtime: GET /user/repos?page=1..N → AppEvent::Loaded{session, rows}
UI: 替换 rows，重建 view，清空 status/selection，notify
```

### 检查

```
UI: 取当前筛选 Fork → session += 1
Runtime: 并发 4：
  GET /repos/{full_name}（缺 parent 时）
  GET /repos/{parent}/compare/{base}...{owner}:{branch}
  → AppEvent::Status{session, id, status}
UI: 写入 statuses，批量 notify
```

### 同步

```
UI: 确认框 → session += 1
Runtime: 并发 4：POST /repos/{full_name}/merge-upstream
  → AppEvent::SyncResult{session, id, outcome}
UI: 更新状态，完成后 Toast 汇总
```

## 5. UI 规格

- 窗口 1180×760，最小 980×640；标题栏 48 px；导航 184/48 px；指标带 128 px；表格行 30 px、表头 34 px；详情栏 348 px（280–480 可拖）；状态栏 28 px。
- 主题令牌取自 Argus `resources/theme.json`：accent、ink、window-bg、layer、hover、stroke、danger、success、warning、scroll-thumb、tip。
- 字体：Segoe UI Variable Text → Segoe UI → Microsoft YaHei UI；等宽 Cascadia Mono → Consolas；13 px / 1.4 行高。
- 表格列：选择 36 / 仓库固定最小 240 / 描述弹性最小 220 / 主页 90–160 / 状态 150 / 更新 110。
- 状态色：落后 warning、领先 accent、最新 success、冲突/失败 danger、同步中 accent。
- 对话框：96%→100% 250 ms + 遮罩 167 ms；Toast 右下角 5 s。

## 6. 存储格式

### Token

```
%APPDATA%\github-fork-sync\tokens.dat
DPAPI(JSON(Vault { active_id, tokens: [{id, name, value}] }))
```

解密失败：备份为 `tokens.dat.bak-<timestamp>`，以空保险库启动并提示。

### 设置

```
%APPDATA%\github-fork-sync\settings.json
{
  theme, font_scale, concurrency, nav_expanded, details_shown,
  details_width, window, start_page
}
```

原子写入：同目录临时文件 + rename。

## 7. 性能策略

1. `Arc<Vec<RepoRow>>` 共享行数据；过滤/排序只生成 `Vec<u32>`。
2. 显示字符串预计算；状态用 HashMap。
3. 表格虚拟化，只构建可视行。
4. 主题调色板缓存，不在渲染路径解析颜色。
5. 后台事件批量应用，每 16–33 ms 最多一次 `notify`。
6. 悬停只改底色；Tooltip 延迟显示。
7. 图标全部嵌入，不拉取远程图片。
8. release：fat LTO、单 codegen unit、strip、panic abort。

## 8. 单 exe 构建

- `build.rs` 配置静态 VC 运行库（改编自 Argus `build-support/windows-runtime.rs`），UCRT 使用系统版本。
- `embed-resource` 嵌入 `resources/app.ico` 与版本信息；GPUI `windows-manifest` 特性提供 manifest。
- 资源通过 `AssetSource` + `include_bytes!` 嵌入。
- release profile：`lto = "fat"`、`codegen-units = 1`、`opt-level = 3`、`panic = "abort"`、`strip = true`。
- 产物：`target/release/github-fork-sync.exe`。

## 9. 错误处理

| 场景 | 行为 |
| --- | --- |
| 401 | Toast「Token 无效或已过期」；保留已加载数据 |
| 403 限流 | Toast + 详情显示剩余额度/重置时间 |
| 409 冲突 | 行状态「冲突，需手动处理」+ 详情 |
| 网络错误 | 行状态「检查失败」/「同步失败」+ 详情 |
| DPAPI 失败 | 备份文件 + Toast |
| 设置损坏 | 使用默认值并备份原文件 |
| 旧会话事件 | 静默丢弃 |

## 10. 验证

- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`。
- `cargo run -- --fixture`：500 行 UI 全流程，无网络。
- 真实 Token：加载、检查、测试 Fork 同步、错误路径。
- `cargo build --release` + `dumpbin /dependents` + 体积检查。
- 亮/暗、DPI 100/125/150、最小窗口、导航折叠、详情栏拖拽。
- 微软拼音输入。

## 11. 追加设计：分段控件与图标动效

### 11.1 分段控件（`src/ui/widgets.rs`）

- 统一入口 `segmented(control, Vec<Segment>) -> AnyElement`，删除 `segmented_track` / `segmented_option` 与设置页的重复实现。
- `Segment` 字段：`id`、`label`、`icon: Option<IconName>`、`count: Option<usize>`、`selected`、`on_click`。
- 结构（照抄 Argus `.segmented`）：
  - 轨道 `relative / flex / gap 2 / p 2 / border 1 stroke / rounded 6 / bg layer`；
  - 选中胶囊为绝对定位子元素，放在选项之前（绘制在文字底下）：`top 1 / bottom 1 / left x-1 / w width+2 / rounded 5 / border 1 stroke`，内部 4 px 圆角 `control_checked` 面；`control_checked` 不透明时加 `0 1px 2px rgba(0,0,0,0.08)` 阴影；
  - 选项 26 px 高、`px 10`、圆角 4；选中 `ink`、未选中 `muted`；未选中悬停 `hover + ink`。
- 测量与滑动：
  - 轨道与每个选项通过 `gpui_base::ElementExt::on_prepaint` 记录窗口坐标，存线程局部 `HashMap`（键 `seg:{control}` / `seg:{control}:{i}`）。
  - 选择变化时记录旧几何 `from`、新几何 `to` 与代号 `generation`；胶囊初值取 `from`，用 `with_animation`（250 ms、`ease_move`）直接把 `left` / `width` 插值到 `to`。
  - 首次布局没有几何时，选中项自身先画 `control_checked` 底色；`on_prepaint` 发现几何变化后 `window.defer` 通知一次视图，下一帧胶囊就位，避免自激重绘。
  - 页面重新进入且选择未变时不重播；`cx.reduce_motion()` 时直接定位。

### 11.2 图标动效（`src/ui/icon_motion.rs`）

- 照抄 Argus `icon_motion.rs` 的 `Motion` / `Pose` / `there_and_back` / `Play` 模型，改为线程局部注册表 `IconMotions`（单窗口应用足够）。
- `moving_icon(control, IconName, color, size) -> AnyElement`：
  - 无播放时返回静止 `Icon`；
  - 播放中按 `Motion::pose(t)` 给 `Icon` 套 `Transformation::scale/with_rotation/with_translation`，用 `with_animation`（播放代次作为 id）驱动帧；
  - 动效结束精确回到静止姿态。
- `icon_probe(control) -> Stateful<Div>`：绝对覆盖层，`on_hover(true)` 时递增播放计数、记录起始时刻，并 `cx.notify(current_view)` 触发一次重渲染；`reduce_motion` 时不启动。
- 图标名到动效的映射在本项目内维护（`RefreshCw` 旋转、`Settings` 旋转、`Contrast` 摆动、`Eye/EyeOff` 眨眼、箭头轻推、其余弹跳）。
- 接入点：分段 tab 选项（仅未选中项挂 probe，与 Argus 相同）、导航项与折叠按钮、标题栏主题按钮、工具栏 `tool_button`、带图标普通按钮（用 `Button::child` 放置动效图标并在外层套 probe）。
- 窗口最小化 / 最大化 / 关闭保持静态图标。

### 11.3 验证

- `cargo check` / `cargo clippy --all-targets -- -D warnings`。
- `cargo run -- --fixture`：仓库页切换五个筛选、设置页切换主题与字号，确认胶囊滑动与图标动效；亮暗各截图一张对照 Argus。
- 最小窗口 980×640：分段控件不换行，胶囊不越界。

## 12. 追加设计：列表交互全面对齐 Argus

### 12.1 列布局模型

`Settings` 新增 `repo_table: TableLayout`，随 `settings.json` 持久化：

```rust
struct TableLayout {
    order: Vec<String>,          // 不含固定的选择列；名称列恒为首
    widths: BTreeMap<String, f32>,
    hidden: Vec<String>,         // 名称列不可隐藏
    auto_width: bool,            // 自动分配宽度，默认 true
    full_width: bool,            // 名称列吸收剩余宽度，默认 false
}
```

- 列键：`name`、`status`、`updated`、`description`、`homepage`；选择列固定在最左，宽 36 px，不可拖动、不可缩放。
- 名称列固定左侧、不可移动、可缩放；其余列可拖动换位、可缩放。
- 载入时清洗：丢弃未知列、去重、补齐缺失列、名称列置首、列宽限制在 60–900 px。
- 表格宽度变化、详情栏开合时，仅重算名称列的“填满”宽度；用户手动拖过名称列后保留其宽度。

### 12.2 拖动

| 交互 | 行为 |
| --- | --- |
| 拖动列头 | 列换位；顺序写入 `order`。选择列、名称列不参与 |
| 拖动列右缘 | 实时改宽；松开后写入 `widths` |
| 双击列右缘 | 按当前可见行内容测量列宽（含表头汇总与排序箭头），并写入 `widths` |

- 表头提示：`拖动调整宽度，双击自动调整；拖动列头可调整顺序`。
- 列宽测量使用 `window.text_system().layout_line`，字号与单元格一致（名称 13 px、其余 12 px、汇总 15 px）。
- 缩放或双击后，若名称列未被手动改宽且 `full_width` 为真，名称列自动吸收或让出宽度。

### 12.3 右键菜单

**表头**（名称列及可排序列）：

- 升序 / 降序（当前排序方向打勾）；
- 隐藏当前列（名称列禁用）；
- 列宽自适应；
- 选择列子菜单：五个列键的显隐勾选（名称列恒选且禁用）；
- 自动宽度（勾选）；全宽（勾选，自动宽度关闭时禁用）；
- 恢复默认列；
- 菜单外观与 Argus 一致：250 px 宽、4 px 面板内边距、1 px `stroke-strong` 描边、8 px 圆角、不透明 `flyout` 面、无阴影、30 px 行高、10 px 左右内边距与图标间距、16 px 图标、13 px 文字、4 px 圆角行悬停。

**行**：

- 查看详情（当前详情行打勾）、在浏览器中打开；
- 复制分组：仓库名称、完整名称、仓库地址、描述、主页、当前列、全部分项信息；
- 检查状态、加入/移出同步选择、同步此仓库；
- 全选当前结果、清除同步选择。
- 右键同时把该行设为详情行；菜单项在检查/同步进行中按现有状态禁用。

### 12.4 键盘与复制

- `↑` / `↓`：在过滤结果内移动详情行并滚动到可见；`Home` / `End` 首末行；`PageUp` / `PageDown` 每次 10 行。
- `Ctrl+C` 复制当前详情仓库的完整名称；`Ctrl+Shift+C` 复制分项详情。
- 复制统一写入系统剪贴板并给出 Toast。

### 12.5 验证

- 拖动列头后重启，列顺序保留；拖动列宽、双击自适应后重启，列宽保留。
- 表头与行右键菜单在亮/暗主题下可读，禁用态正确。
- 详情栏开合、导航折叠、窗口缩放时名称列填满行为正确，窄窗口出现水平滚动条。
- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 通过。
