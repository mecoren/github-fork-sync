# 需求：GPUI 新增 PlayStation 启发皮肤（深海光场 / 白色焦点框 / 四键几何符号）

> 设计规范来源：受 PlayStation 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/playstation.md`，v2 移动端设计语言 · iter3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/playstation.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 PlayStation 的商标、Logo 或任何原业务素材**；
> △ ○ × □ 一律以几何图形重新绘制，界面图标全部使用 GPUI Kit 内置通用 Lucide 图标，不附带任何商业字体文件。

## 1. 背景

共享 `gfs-skin` 已有 Default / Nothing / Apple / Figma / Framework / Feishu /
Teenage Engineering / Nomos / IKEA / reMarkable / Playdate / Amie / Monzo / Procreate / Tailscale 等皮肤，
其中 `playstation` 皮肤包（`crates/gfs-skin/src/skins/playstation/`）已提供共享色板、形状与令牌。
本轮把规范里「主机待机时深海里的安静」——整块屏幕沉在极深的海军蓝里、一束偏冷蓝光从上方斜照、
唯一的高光是被手柄选中的那一个东西（放大一点、套一圈带间隙的白色焦点框）——完整落地到 GPUI 桌面端：
补齐 PlayStation 专属外壳（标题栏 / 侧栏 / Token 菜单 / 状态栏 / Toast）与详情、令牌、设置三张专属页面，
与仓库页现有的主机首页图标横排、玻璃列表与焦点框连成完整一套；功能、快捷键与信息架构仍以 GPUI 为基准。

## 2. 目标

1. 共享 `gfs-skin` 的 `playstation` 皮肤包（存储 ID `playstation`，显示名 `PlayStation`，排序 120）保持：
   - 暗色严格对齐规范色彩表：深海底 Abyss `#030817`（绝不用纯黑）、顶部冷光束 Beam `#0A3A8C`、
     玻璃面 Glass `#0F1C36 @72%`、字 White `#F4F7FB`、次级 Mist `#8E9BB4`、
     强调 PS Blue `#0070D1`（主按钮 / 进度 / 选中曲线，全屏 ≤ 5%）、亮蓝 Glow `#3C9BFF`；
     符号色 △ `#3FD1A8`、○ `#FF5A6E`、× `#7FA8FF`、□ `#F08BD0`（只在符号本身上出现，透明度 ≤ 90%）；
   - 亮色为「浅海白昼」同构映射：冷调海雾底 `#E9F0F9`、白色玻璃面、深海军蓝字 `#07162E`、墨色焦点框，
     PS Blue 与四键符号保持同一识别色；
   - 形状：玻璃卡片 20 圆角、按钮 / 分段 / chip / 菜单项 / Toast 全胶囊、图标块 12、菜单 18、
     复选框正圆、指标带 256、`flat = true`（玻璃靠半透明与受光细边分层，无卡片投影与渐变）；
   - 图形：`MetricLayout::HomeRow`（图标横排 + 紧凑英雄区）、`PageHeaderStyle::Console`（宽字距眉标 + 32 Light 页名）；
   - 排版：Hero 数字 Thin、页名 30–32 Light、卡片标题 15–17 Regular、正文 12.5–14、标签 10–11 Medium；
     中文与拉丁标题一律 Light / Regular，不用粗体；英文小标签全大写 + 宽字距（用细空格模拟 +1.5）；
   - 新增 `PlaystationTokens`：abyss / beam / glass / glass_rim / glass_strong / white / mist / ps_blue / glow /
     symbol_triangle / symbol_circle / symbol_cross / symbol_square / focus_ring / focus_gap / row_selected /
     needle_dim / bar_track / tile / tile_rim / float_shadow。
2. `apps/desktop-gpui` 按 GPUI 基准完整落地（桌面布局，不照搬移动端单列）：
   - **视觉原语**（`ui/playstation.rs`）：几何 △ ○ × □ 符号与四键菱形、白色 2pt 焦点框（外扩 5 = 3pt 间隙 + 2pt 框）、
     顶部径向冷光束、玻璃圆盘 / 光晕四键主视觉、× 按键乘号（尺寸 = 字号 × 0.32、线宽随 Thin 数字）、
     蓝色 × 圆键、针状序列（4pt 宽圆头、PS Blue 55%、末根白色）、3pt 对数进度条、玻璃图标块、
     全大写宽字距标签、控制台胶囊按钮、信息卡标题、按键提示栏；
   - **外壳**（`ui/playstation_shell.rs`）：透出光束的 Abyss 标题栏（四键菱形小标 + `FORK SYNC / 页名` + 玻璃胶囊搜索 +
     Token 玻璃胶囊 + 窗口按钮）、悬浮玻璃侧栏（20 圆角、`PAGES` 宽字距眉标、选中项白色胶囊 + Abyss 深字、
     底部 Token 胶囊）、Token 下拉（玻璃 18 圆角 + 当前项白色胶囊）、Abyss 状态栏（Token 圆点 / 仓库计数 / 3pt PS Blue 进度 /
     键帽提示）、玻璃 Toast（△ 成功 / ○ 异常 / × 信息）；
   - **仓库页（boards 的转译，沿用现有 PlayStation 分支）**：宽字距眉标 + 32 Light 页名 + 玻璃计数胶囊 +
     主机首页图标横排（榜首 84pt 持有全屏唯一焦点框、其余 56pt 75% 透明度，按真实落后数排序）+
     紧凑英雄区（眉标、名称、副题、× 按键 62 Thin 大数字、12 根针状序列末根 = 榜首）+
     无轨道文字分段（五个筛选文字标签全部露出，选中白 Medium + 2pt PS Blue 短下划线）+ 玻璃面板内
     58px 主机列表行（36pt 玻璃图标块 + 白字名称 + Mist owner + 18 Light 落后数 + 3pt 对数进度条）+
     选中行 Glow 淡底 + 左侧 3pt PS Blue 短针 + 正圆 PS Blue 勾选；
   - **详情栏（detail / 主机游戏主页结构，新增）**：`DETAIL · 仓库详情` 顶栏 + 收起键 → 空态四键玻璃圆盘 →
     76pt 图标 + 来源 / 可见性眉标 → 32 Light 名称（多行不截断）+ 副题 + 描述 →
     **行动排紧跟标题**（PS Blue 胶囊「× 打开 GitHub」持有本屏唯一焦点框 + 玻璃「△ 检查」「□ 同步」）→
     × 按键 + 50 Thin 落后数 + 针状序列（末根 = 当前仓库）→ 两张玻璃信息卡
     （□ 仓库信息：默认分支 / 语言 / Stars / 可见性 / 最近提交；○ 同步状态：落后与领先、状态详情、
     上游仓库 / 本项目 / 主页链接行）→ 页底按键提示 `× 打开 / ○ 返回 / △ 检查 / □ 同步`（可点击）；
   - **令牌页（ask / 问一问的转译，新增）**：`TOKENS · 日期` 眉标 + 34 Light 多行大标题（绝不截断）→
     中部 120pt 四键菱形 + Beam 光晕（开机画面）→ 三条无底色建议行（左侧符号当按键提示：
     ○ 当前生效 / △ 回到仓库 / □ 外观与皮肤，可点击行带箭头）→
     **输入台持有本屏唯一焦点框**（玻璃控制台：名称 + Token 输入框 + 右侧蓝色 × 圆键，未就绪 40%，
     编辑态带取消编辑）→ 已保存令牌玻璃列表（40pt 图标块 + 当前行 Glow 淡底 + 左侧 3pt PS Blue 短针 + 当前胶囊 +
     使用 / 显示 / 编辑 / 删除全部能力）；
   - **设置页（me / 我的的转译，新增）**：居中资料页（`PROFILE · 日期` 眉标也居中）→ 120pt 玻璃圆盘 + 四键菱形徽记 +
     Beam 光晕 → 30 Light「这台电脑」→ **登录台持有本屏唯一焦点框**（当前令牌 / 未连接说明 + 右侧蓝色 × 圆键）→
     偏好设置玻璃列表（复用皮肤 / 外观 / 字号 / 并发 / 浏览器全部业务选择器 + 关于行）→
     页尾按键提示（× 管理令牌 / ○ 返回仓库 / △ 打开文档 / □ 切换明暗，可点击）+ footer 贴底；
   - **共用控件**：全胶囊按钮（主行动 PS Blue 实心白字、次行动玻璃、选中白胶囊深字、幽灵、危险红，禁用 40%）、
     无轨道文字分段、38px 玻璃胶囊输入框、正圆复选框、玻璃选择器胶囊、玻璃菜单 / 对话框、语义符号色；
   - **铁律**：焦点框一屏只出现一次——仓库页在榜首图标（详情栏打开时让位）、详情栏在主按钮、
     令牌页在输入台、设置页在登录台；符号只出现在 × 按键、按键提示、四键菱形与信息卡标题；
     深海里不放漂浮符号，不用纯黑 `#000`、不用霓虹紫粉渐变、不用满宽方块柱。
3. 同步更新 `README.md`、`AGENTS.md` 与 `prd/desktop-gpui-playstation/` 文档。
4. 验证：`cargo fmt --check`、`cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets`、
   `cargo test -p gfs-skin -p github-fork-sync-gpui --lib`、`cargo build -p github-fork-sync-gpui`；
   GPUI 以 `--fixture` 截取 repos / tokens / settings 亮暗 6 张截图，并补空态截图核对视觉。

## 3. 非目标

- 不改变任何业务数据口径、表结构、CLI 参数、快捷键、设置存储格式与既有元素 id；
- 不引入任何第三方字体文件或新依赖（`Cargo.lock` 不变）；
- 不在界面出现 PlayStation 品牌字样、Logo、手柄照片或游戏素材（皮肤选择器名称除外）；
- Rune / mirui / nsh 仅通过共享注册表自动出现 PlayStation 选项并按共享色板 / 圆角 / 排版通用渲染，
  不为其单独实现 PlayStation 专属页面布局。

## 4. 验收标准

1. 设置页皮肤选择器出现 `PlayStation`，切换后立即应用整套色板、圆角与排版；偏好写入
   `settings.json` 的 `skin: "playstation"`，重启与 Rune / nsh 共享。
2. 亮 / 暗主题下仓库页 / 详情栏 / 令牌页 / 设置页均无 panic、无布局溢出，首屏（1180×760）可见对应锚点：
   仓库页为主机首页图标横排（榜首焦点框）与针状序列，详情栏为「× 打开 GitHub」焦点框与两张玻璃信息卡，
   令牌页为 120pt 四键菱形 + 带焦点框的输入台，设置页为居中 120pt 玻璃圆盘 + 带焦点框的登录台；
   设置页的页尾按键提示与 footer 在首屏贴底栏上方完整可见。
3. 所有交互（筛选 / 排序 / 列宽 / 右键菜单 / 详情拖拽 / 令牌增删改切 / 设置切换 / 外部链接右键浏览器菜单）
   与 GPUI 基准一致。
4. 焦点框一屏恰好一个且只属于该屏主行动；PS Blue 整面只出现在主按钮 / 进度等小面积处（全屏 ≤ 5%）；
   四键符号只出现在 × 按键、按键提示、四键菱形与信息卡标题。
