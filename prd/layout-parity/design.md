# 设计：布局对齐与框架特性补齐

## 1. 基准来源

以 GPUI 实现（`apps/desktop-gpui`）为唯一基准；共享数值集中在 `crates/gfs-state/src/layout.rs`，GPUI/Tauri 经 `apps/desktop-gpui/src/theme.rs` 与 `crates/gfs-session/src/table.rs` re-export。

`prd/github-fork-sync-desktop` 与各端 `resources/theme.json` 的 `layout` 块是过期值（表头 34、指标 128），不参与对齐。

## 2. 审计结果（2026-12-08）

### 桌面端

| 端 | 已确认偏差 | 处理 |
|---|---|---|
| CPUI | 详情正文无滚动；无 200ms 宽度过渡；头部 `p16`；状态行 h35；`LINE=1.33`；表头文字偏高、hover 仅内容区；选中行被 `details_shown` 门控；状态栏固定 30；无图标/分段动效；页面入场无 6px 位移；分段阈值误为 560 | 全部修复 |
| Dioxus | 详情宽度未 clamp；信息行 56/8/12；描述行高 1.5；设置卡 `16px 12px`；页头 gap 12；分段 30；表格高度魔法数 337；选中行被门控；非 Fork 禁用同步；横向滚动未减 10px；列缘无 cursor；Tooltip/逐帧动画/滚动条拖拽/精确 fit 缺失 | 几何修复 + 缺口补齐 |
| iced | `max_scroll_x` 少算 36+10px；信息行多 20px 缩进；表头汇总/标签基线偏高；表头 hover 内缩；分段 30；状态栏固定 30 | 几何修复 + 单测 |
| Slint | 表头汇总高约 3px；列缘无 `col-resize` cursor | 修复 |
| Tauri | 横向滚动未减 10px；列缘无 cursor | 修复 |
| egui | 设置卡固定 63、令牌添加卡固定 152，110%/125% 会裁切 | 按文本测量动态算高 |
| 共享 | 状态栏高度 30/31/30.8 不一致；940/700 阈值多处复制；列宽规格双份 | 抽到 `gfs-state::layout` + 单测 |

### 移动端

| 端 | 偏差 | 处理 |
|---|---|---|
| Compose | 详情用本地 `detailOpen`；缺列配置/排序 sheet；关闭阈值用原始像素；非 Fork 可勾选；无 IME/横向安全区 | 状态单一真相 + ColumnsSheet + dp 阈值 + 安全区 |
| Flutter | 平板侧滑详情 TODO；移动常量无守卫；无触觉反馈 | 平板右侧详情面板 + 测试 + haptics |
| RN | 无 600/980 断点；无平板 rail/桌面三栏；常量测试不完整；无横向安全区 | 三档布局 + 侧栏 + 测试 |

## 3. 关键决策

- 状态栏高度统一为 `status_bar_height(scale) = 14 + 12 × 1.4 × scale`，替代各端固定 30/31。
- 分段阈值统一为 `SEGMENT_FULL_WIDTH=940`、`SEGMENT_WITHOUT_COUNTS_WIDTH=700`，按字号缩放。
- 选中行高亮桌面端只看 `detail_id`（GPUI 行为）；移动端加 `detailsShown`（Flutter/RN 已有行为）。
- Compose 保留 SaltUI 颜色与圆角；只对齐信息架构、状态语义与触控行为。
- RN expanded 采用 184px 导航 + 列表 + 348px 详情侧栏；不复刻桌面表头与列宽拖拽。

## 4. 实施批次

1. `gfs-state`/`gfs-session` 共享常量与测试；各端替换字面量。
2. CPUI：几何、详情滚动/过渡、表头、选中、状态栏、页面位移。
3. Dioxus：几何、clamp、表高、选中、滚动、cursor。
4. iced/Slint/Tauri/egui：几何与 cursor/动态高度。
5. CPUI/Dioxus 框架能力：图标/分段/导航/详情动画、Tooltip、滚动条拖拽、fit。
6. Compose：状态源、ColumnsSheet、dp 阈值、IME/安全区。
7. Flutter：平板侧栏、haptics、parity 测试。
8. RN：三档 shell、详情侧栏、安全区、测试。
9. 全端验证与 PRD 验收记录。

## 5. 验证

见 `requirements.md` 第 3 节。截图证据写入 `.screenshots/layout-parity/<app>/`，不提交。目标账本写入 `.tmp/goal-loop-ledger.md`。

## 6. 验收记录（2026-12-08）

| 检查 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p gfs-state -p gfs-session --lib` | 35 项通过 |
| 六桌面端 `cargo clippy --all-targets` | 无 error（Dioxus 既有 warning 保留） |
| 六桌面端 `cargo build --profile quick` | 通过，产物在 `target/quick`（本机实际 `C:\wt\quick`） |
| Tauri `pnpm run typecheck`、`cargo check --features custom-protocol` | 通过；`vite build` 因本机 rolldown 原生 binding 缺失未执行 |
| Compose `:composeApp:compileKotlinDesktop` | 通过 |
| RN `npm run typecheck` / `npm test` | 16 项通过 |
| Flutter | 本机 Flutter 3.47.6（要求 3.50.2）无法解析依赖；仅 `dart format` |
| 截图 | GPUI + egui/iced/cpui/slint/dioxus，1180×760、fixture、亮色；GPUI 裁 8/4 DWM 边框 |
| 差异 | 令牌/设置 5.4–5.5%；仓库页 13.0–15.5%，热力图集中在字形边缘，卡片/表头/行列/详情边界重合 |

环境限制：Tauri Vite 构建缺少 `@rolldown/binding-win32-x64-msvc` 的本机二进制；Flutter SDK 低于仓库要求。两者均需在对应工具链环境复跑，不记为布局缺口。

## 7. 第二轮审计（2026-12-08 晚）

首轮验收后逐文件复核全部端，发现并关闭以下新增偏差：

| 端 | 第二轮发现 | 处理 |
|---|---|---|
| CPUI | 仅图标分段项宽 26px，GPUI 为 30px（5 项累计偏窄 20px）；未选中项 hover 文字不变 `ink`；Full 层级仍显示 tooltip；250ms 滑动胶囊缺失 | 新增组级 `segment_group`：统一 GPUI 的 padding/icon/gap/计数几何，子项命中、hover、tooltip 层级；250ms `ease_move` 胶囊；单测覆盖宽度与插值 |
| Dioxus | 分段计数用 11px + 选中 `accent`，GPUI 为 13px + `faint`（宽表才显形）；窄表层无 tooltip；详情/分段/图标无动画；列宽 fit 为 ASCII/全角启发式 | 计数 13/faint；窄表 tooltip；详情 200ms、分段 250ms、图标 `Pose` 逐帧动效；新增 `parley 0.13`（Blitz 同版本）精确测量；设置页复用同一分段组件 |
| iced | 名称列把 owner 预留到单元格右缘，owner 不紧跟名称（100% 即存在） | 改为名称 + 6px + owner；名称放不下时先压缩名称，owner 不贴右缘 |
| Slint | 125% 详情描述按 12px 测高、实际 15px 渲染，第二行被裁 | 测高乘 `font_scale`，并把 scale 纳入测量缓存键 |
| Compose | 状态栏固定 30.8，不随 fontScale；分段阈值本地字面量 | 增加 `statusBarHeight(scale)`；940/700 改用 `GfsMetrics` |
| Flutter | 桌面阈值 940/700/980 为字面量；`TabletShell` 注释过期 | 改用 `GfsDesktop` 常量；注释更新为已实现 rail + 右侧详情 |
| Tauri / egui / RN | 复核无新增几何偏差 | 仅验证 |

保留既有口径：Compose SaltUI 的 24/36/56/112 视觉例外、RN expanded 移动列表、Snap Layouts / 真实 Mica / `tnum` / 字形栅格差异；移动端继续按平台适配。

### 验证记录（第二轮）

| 检查 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test --workspace` | 退出码 0 |
| 改动端 clippy / 单测 | CPUI 16、Dioxus 8、iced 16、Slint 13 项通过；无新增 error |
| `cargo build --profile quick` | CPUI / Dioxus / iced / Slint 通过 |
| Compose `compileKotlinDesktop desktopTest` | 通过（本机 JDK 21） |
| RN `typecheck` / `npm test` | 16 项通过 |
| Tauri `tsc --noEmit` | 通过；`vite build` 仍缺 rolldown 原生 binding |
| Flutter | 本机 3.47.6 < 3.50.2，依赖解析失败，未执行 analyze/test |
| 截图 | A/B/C、暗色、110%/125%：GPUI + CPUI/Dioxus/iced/egui/Slint；B 场景 diff 14.9%（CPUI）/15.2%（Dioxus），125% 16.2–18.3%，热力图集中在字形边缘，卡片/表头/行/详情边界重合 |
| 动画 | CPUI 点击后胶囊落到目标项的最终帧已验证；中间帧因 `PrintWindow` 启动耗时未能稳定截取，插值由单测覆盖。Dioxus 当前会话无前台窗口（`GetForegroundWindow()=0`），鼠标/键盘注入未生效，交互动画仅经编译与单测验证 |

### 第二轮遗留

- 125% 下 egui / iced / Slint 的详情地址标签仍按单行裁剪，GPUI 会换行；属固定 56px 标签宽度与字体度量差异，未在本次改动范围内统一。
- Dioxus 的交互自动化需在有前台桌面会话的环境复跑；本机只验证了静态布局与单测。
- `apps/multi-nsh` 在本轮进行中由并行任务加入工作区，未纳入本轮 GPUI 对齐审计。
