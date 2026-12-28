# 需求：GPUI 新增 Tailscale 启发皮肤（暖白纸 / 拓扑画布 / 近黑结果节点）

> 设计规范来源：受 Tailscale 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/tailscale.md`，tailscale-v2 · iter3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/tailscale.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Tailscale 的商标、3×3 点阵 Logo 图形或任何原业务素材**；
> 界面图标全部使用 GPUI Kit 内置通用 Lucide 图标，不附带任何商业字体文件。

## 1. 背景

共享 `gfs-skin` 已有 Default / Nothing / Apple / Figma / Framework / Feishu /
Teenage Engineering / Nomos / IKEA / reMarkable / Playdate / Amie / Monzo / Procreate 等皮肤。
本轮把「暖白纸上一张画得极清楚的私网拓扑」的控制台气质——每个仓库是一台挂着名字、等宽地址与
状态点的设备，它为什么落后就是连到它身上的那条线——沉淀为共享 `tailscale` 皮肤，并在 GPUI 端
按桌面习惯完整落地（暖白纸标题栏 + 左侧 PAGES 导航 + 主画布 + 右侧详情检查器 + 底部等宽状态栏），
功能、快捷键与信息架构仍以 GPUI 为基准。

## 2. 目标

1. `crates/gfs-skin` 新增 `tailscale` 皮肤包（存储 ID `tailscale`，显示名 `Tailscale`，排序 130，
   追加在皮肤注册表末尾不改变既有皮肤下标）：
   - 浅色严格对齐规范色彩表：纸底 `#F9F7F6`（带一点红灰的暖白，不是冷白）、卡片 `#FFFFFF`、
     发丝线 `#EEEBEA`、描边与连线 `#DAD6D5`、三级字 / 未连线 `#AFACAB`、
     次级字 `#706E6D`、正文 `#2E2D2D`、标题 / 大数字 `#1F1E1E`、
     动作蓝 `#4B70CC`（主按钮 / 活跃链路 / 选中下划线 Tab）、blue-50 `#F0F5FF`（选中行 / 菜单当前项）、
     在线绿 `#1EA672`；错误红 `#C4453A` 仅用于异常 / 危险；
   - 暗色按「暖夜纸」同构映射：底 `#1B1A19`、卡 `#242322`、发丝线 `#302E2D`、描边 `#474442`、
     文字 `#E5E1DD` / `#A8A4A1` / `#6F6B69`、蓝 `#7C99E0`（动作 `#5B7ED6`）、绿 `#38BC8A`、
     近黑锚点 `#0F0E0E`；灰阶保持偏红暖调，绝不滑向冷蓝灰；
   - 形状：卡片 / 菜单 / 表格 / Toast 圆角 10，按钮 / 输入框 / 行图标 8，标签胶囊 4，复选框 4，
     下划线 Tab 无轨道无胶囊（`segment_track_radius = 0`、`segment_pill_radius = 0`），
     指标带 224，`flat = true`，卡片唯一投影 `0 1 2 rgba(31,30,30,.05)`；
   - 图形：新增 `MetricLayout::TopologyBand`（暖白纸点阵拓扑画布 + why 原句 + 包条）、
     `PageHeaderStyle::Breadcrumb`（等宽面包屑 + 30 Semibold 页名 + 日期与在线计数）；
   - 排版：页标题 30 Semibold、详情名 22 Semibold、空态 / 对话框 17 Semibold；
     等宽（Cascadia Mono）只排 ASCII 的地址、日期、数字、命令，中文一律无衬线；
   - 新增 `TailscaleTokens`：ink0 / edge / blue_wash / blue_ink / green / anchor / on_anchor /
     grid_dot / bar_track / card_shadow / float_shadow；
   - 注册表测试：浅 / 暗色板、形状、排版与令牌断言；其余皮肤 `tailscale` 令牌为 `None`；
     `SkinPref` 识别 `Tailscale` / 大小写与空白变体。
2. `apps/desktop-gpui` 按 GPUI 基准完整落地（桌面布局，不照搬移动端单列）：
   - 外壳：暖白纸标题栏（节点—连线小标 + `FORK SYNC / 页名` + 白卡搜索 + Token 胶囊 + 窗口按钮）、
     PAGES 侧栏（blue-50 选中 / 蓝色图标文字 + Token 页脚）、TOKENS 下拉（白卡 + 轻影 + 当前项浅蓝底蓝字）、
     等宽状态栏（绿点 Token + `repos / forks / selected` + 进度线 + 键帽提示）、白卡 Toast；
   - 仓库页：等宽面包屑页头 + 状态行 `● N 已最新 · M 落后` + 动作按钮 → Hero 拓扑卡
     （上游 ⋯ 虚线 `tracks` ⋯ 仓库 —— 蓝线 `-N` —— 近黑结果节点「大数字 + 本地领先」+ why 原句 +
     14 根对数高度包条 `x/14`）→ 控制台下划线 Tab 工具栏 + LIST 组头 + 56px 设备表
     （36pt 圆角 8 图标块 + 名称 + 等宽 `owner/name` + 包条 + 落后数 / `ahead → behind` + 等宽日期）；
     保留全部列宽拖拽 / 排序 / 右键菜单 / 复选框 / 详情开关 / 加载与空态；
   - 详情栏（最小有效宽度 420，可拖动 / 双击复位，实心顶栏 + 底部实心动作栏）：设备头（图标、22 Semibold 名称、
     等宽地址、状态点与 `fork` / `public` / `stars` 胶囊）→ what 一段 → 点阵拓扑画布讲 why →
     同屏 14 仓库落后数走势卡（细线 + 3pt 节点、末点 7pt 绿带光环、无面积渐变）→ 等宽键值块 → 打开 / 检查 / 同步；
   - 令牌页：令牌流向三节点拓扑（你的令牌 ⋯ `encrypt` ⋯ DPAPI 加密 —— `online` / `offline` —— 近黑 GitHub 节点）+
     控制台输入（等宽 `›` 提示符、白卡输入框、蓝色方形发送键禁用 40%）+ 已保存令牌列表
     （当前项浅蓝底 + `active` 胶囊 + 使用 / 显示 / 编辑 / 删除全部能力）；
   - 设置页：登录拓扑画布（这台电脑 ⋯ 虚线 offline / 活跃蓝线 active ⋯ GitHub）+ 蓝色管理按钮 →
     单行密度偏好设置白卡（复用皮肤 / 外观 / 字号 / 并发 / 浏览器全部业务选择器 + 关于行）→
     唯一近黑终端块 `$ fork-sync status`（`repos` / `behind` / `auth` 三行等宽状态）→ 页脚；
   - 共用控件：8 圆角按钮（主按钮蓝底白字、次按钮白底 edge 描边、禁用 40%）、下划线 Tab、白卡输入框、
     4 圆角复选框、白卡菜单 / 对话框、语义色点。
3. 同步更新 `README.md`、`AGENTS.md` 与 `prd/desktop-gpui-tailscale/` 文档。
4. 验证：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、
   `cargo build --release`；GPUI 以 `--fixture` 截取 repos / tokens / settings 亮暗 6 张截图核对视觉。

## 3. 非目标

- 不改变任何业务数据口径、表结构、CLI 参数、快捷键、设置存储格式与元素 id；
- 不引入任何第三方字体文件或新依赖（`Cargo.lock` 不变）；
- 不在界面出现 Tailscale 品牌字样、3×3 点阵 Logo 或任何原业务素材（皮肤选择器名称除外）；
- Rune / mirui / nsh 仅通过共享注册表自动出现 Tailscale 选项并按共享色板 / 圆角 / 排版通用渲染，
  不为其单独实现 Tailscale 专属页面布局。

## 4. 验收标准

1. 设置页皮肤选择器出现 `Tailscale`，切换后立即应用整套色板、圆角与排版；偏好写入
   `settings.json` 的 `skin: "tailscale"`，重启与 Rune / nsh 共享。
2. 亮 / 暗主题下仓库页 / 令牌页 / 设置页均无 panic、无布局溢出，首屏（1180×760）可见对应锚点：
   仓库页与详情为近黑结果节点、令牌页为近黑 GitHub 节点、设置页为近黑终端块。
3. 所有交互（筛选 / 排序 / 列宽 / 右键菜单 / 详情拖拽 / 令牌增删改切 / 设置切换）与 GPUI 基准一致。
4. 等宽字体不承载中文；蓝只用于可点 / 活跃链路 / 主按钮 / 选中下划线，绿只用于在线 / 已最新状态点。
