# 需求：GPUI 新增 Playdate 启发皮肤（明黄线稿机身 / 1-bit 反射屏）

> 设计规范来源：受 Playdate 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/playdate.md`，Playdate v2 · 移动端设计规范 v3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/playdate.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Playdate 的商标、Logo 或原业务素材**；
> 应用内界面不出现品牌字样，显示名仅作为设置页皮肤选择器选项名（与 Apple / Figma / Nomos / reMarkable 一致）。

## 1. 背景

共享 `gfs-skin` 已有既有全部皮肤；本轮把「一块明黄的线稿机身、中间嵌一块不发光的 1-bit 反射屏」
——明黄机身 × 灰银屏（屏内只准两色）、2pt 丝印墨线稿、5×7 像素字、抖动硬投影、键帽 Tab、
A/B 键、摇柄、弹性像素柱图与锁屏 Bayer 壁纸——沉淀为共享 `playdate` 皮肤，
并在 GPUI 端按原生桌面组件完整落地，功能、快捷键与信息架构继续以 GPUI 基准为准。

## 2. 目标

1. `crates/gfs-skin` 新增 `playdate` 皮肤包（存储 ID `playdate`，显示名 `Playdate`，排序 90）：
   - 亮色数值对齐规范色彩表：底/机身黄 `#FFC72C`、反射屏 `#B1AEA7`、丝印黑 `#1D1C18`、
     机身暗部 `#E2A700`（只做极小面积按键侧壁）、像素黑 `#312F28`；
     屏内只用 `#B1AEA7` / `#312F28` 两色，无灰色文字、无透明度、无渐变、无模糊；
     机身上只用丝印黑与暗部黄，不出现第三种色相（语义色全部回到墨，靠反白与像素图形区分）；
   - 暗色按规范「关机态」：机身变暗为 `#322A16`（丝印 `#F5E7BE`、暗部 `#211A0C`），
     **反射屏 `#B1AEA7` 与像素黑 `#312F28` 亮暗完全一致**（反射屏本来就不发光）；
   - 形状：屏圆角 8、反白选中 / 菜单行 4、键帽 8、芯片 4、表格 8、Toast 8、复选框 2、
     指标带 188、`flat = true`；
   - 图形：新增 `MetricLayout::PixelBoard`（掌机反射屏数据屏）、`PageHeaderStyle::Handheld`
     （机身页头）、`NumberStyle::Pixel`（5×7 像素字）、状态符号 `StatusSymbolStyle::Monochrome`；
   - 排版：中文只用 Semibold / Regular（屏内不出现 Light / Thin），页名 30 Semibold、
     详情名 24 Semibold、空态 22 Semibold、对话框 22 Semibold；
   - 新增 `PlaydateTokens`：body、screen、ink、shade、pixel。
2. GPUI `theme.rs` 映射色板与组件令牌，新增 `PlaydateSkin`；`row_height` 44；
   `Palette::card()` 对 `playdate` 返回「反射屏」样式（银灰底 + 2pt 丝印墨描边 + 8pt 圆角）；
   表头与选中行不铺第三色；控件高度 34。
3. GPUI 新增 `ui/playdate.rs` 视觉原语：5×7 像素字（含 6 列宽箭头 →/←、0 不带斜杠）、
   50% 棋盘格 / 25% 点阵 / 4×4 Bayer 抖动画布、5pt 偏移抖动硬投影、反射屏面板、
   反白选中条（圆角 4）、键帽（黄面 + 2pt 描边 + 底部 4pt 墨黑厚度；选中 = 按下去的整颗墨黑黄字）、
   A/B 键（像素黑圆 + 银灰像素字母，字高 = 直径 × 0.5）、摇柄（转轴圆 r10 骑屏右边框 + 12pt 柄臂 +
   22×40 胶囊握把 + 横纹 + 4pt 抖动硬投影）、像素柱图（过去 50% 抖动 + 2pt 实顶，今天实心 +
   像素数值）、Bayer 壁纸（3px 格，底部密→顶部疏，只用于设置页锁区一次）、
   像素挂锁（9×11，锁孔 3 宽 2 行圆孔 + 1 宽 2 行竖槽）与状态像素符号（↓ ↑ · ! ?）。
4. GPUI 各页面按 Playdate 语言渲染（仅 `playdate` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：标题栏明黄机身 + 下缘 2pt 丝印墨线，左侧小反射屏标记（像素 FS）+ 产品名，仓库页中间
     嵌入式反射屏搜索框，右侧像素日期 `MM.DD` 与系统 caption；侧栏（184/48）明黄机身 + 右缘
     2pt 墨线，三颗键帽导航（选中按下去墨黑底黄字，未选黄面 + 底部 4pt 厚度）+ 底部 Token 小屏
     （TOKEN 标签 + 当前令牌名）与线稿浮层 Token 下拉；页脚明黄机身 + 上缘 2pt 墨线、
     像素计数（仓库 / FORK / 已选 / 并发）与方块像素进度条；
   - 仓库页：机身页头（30 Semibold 页名 + 像素 `×N` + 像素日期 + 键帽动作组）、机身上的反白分段
     工具栏（Fork / 全部、全部 / 落后 / 领先 / 最新 / 异常，选中 = 墨黑反白条 + 黄字，始终保留文字）
     + 详情开关键帽；**一块反射屏**：24pt 反白状态条（fork sync · 仓库 / 共 N 个）→ 数据带
     （真实最大落后数像素大字 `scale 5` + 第 1 名 owner/name + 已选数 + 真实状态分布像素柱图：
     落后实心、领先/最新/异常 50% 抖动 + 2pt 实顶，起点与最大柱顶标像素数值）→ 抖动分隔 →
     系统菜单式仓库表（44px 行高、像素黑 Semibold 表头 + 2px 实线、像素名次 01 + 2pt 框像素小图标 +
     Semibold 仓库名 / owner 小字、状态像素符号 + 状态字 + `×N` 落后像素字、像素勾选框、
     选中行整条反白像素黑底 + 银灰字、同步勾选行 25% 点阵底、行间 25% 点阵 2pt 分隔）；
     屏右侧让出 26pt 并骑一根摇柄（悬在列表旁，不压内容）；空态 / 加载态画在屏内；
   - 检查器：第二块反射屏（反白状态条 public/private → 38px 2pt 框像素图标 + owner · FORK/SOURCE +
     20 Semibold 全名 + 状态像素符号与状态字 → 大号落后像素数 `scale 5` + 说明 + 星数 →
     真实落后 / 领先柱图（有数据时）→ 抖动的「这是什么 / 为什么 / 参数（默认分支 / 语言 / Stars /
     最近提交 / 上游仓库）/ 链接」→ 屏下方机身键帽动作组 打开 / 检查 / 同步）；
   - 令牌页：机身页头 → 880px 居中列的一块反射屏（反白状态条 `01 · 添加/编辑令牌` / `DPAPI` →
     屏内小屏输入框（名称 + Token）与提示文字 + 线框取消键 / 反白保存键 `save-token` →
     抖动分隔 → `02 · 已保存令牌` 计数 + 系统菜单列表（当前项整条反白 + `当前`，非当前项
     `设为当前` 反白小键 + 显示 / 隐藏 / 编辑 / 删除屏内小键）或屏内空态 → 密文保存说明）→
     屏下 Ⓐ 保存 / Ⓑ 取消键位提示；
   - 设置页：机身页头 → 880px 居中列的一块反射屏（反白状态条 `设置 · github fork sync` / 像素版本号 →
     锁区：像素挂锁 `scale 4` + 本机凭据名 + DPAPI 说明 + `令牌页` 反白小键 → **Bayer 壁纸**
     地平线 56px，全 App 唯一一处 → 抖动分隔 → 偏好菜单行：皮肤（线框选择器，下拉可选
     Playdate 并持久化）、外观 / 字号缩放 / 并发数（屏内反白分段）、外部链接（线框选择器）→
     抖动分隔 → 关于行（像素框图标 + 版本 + `GitHub API 文档` 反白小键）→ 屏下像素刻字 `FORK SYNC · v…`；
   - 浮层：对话框 = 明黄线稿卡 + 2pt 丝印墨描边 + 8pt 圆角、无模糊投影（键帽按钮）；Toast = 黄机身
     线稿小卡 + 键位字母圆键（I / A / !）+ 抖动硬投影；Token 下拉 = 明黄线稿浮层 + 2pt 描边 +
     抖动硬投影、当前项墨黑反白条黄字；表格 / 链接 / 皮肤菜单 = 明黄线稿菜单 + 2pt 描边、悬停暗部黄。
5. 桌面端适配：规范为移动端 4 屏（boards / detail / ask / me）；桌面端以左侧键帽导航替代底部
   键帽 Tab、以内联表格替代移动列表、以右侧反射屏检查器替代详情页；
   Bayer 壁纸只在设置页锁区出现一次，符合「每 App 最多一处」。
6. 其他端：Rune / mirui / nsh 等通过 `gfs_skin::skins()` 自动出现 Playdate 选项，只按共享色板、
   圆角与排版通用渲染；本轮不修改其他 UI 端代码。
7. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（本轮代码 0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui` 通过（含
  `playdate_skin_matches_the_yellow_body_and_reflective_screen_baseline`、
  `pixel_font_covers_numbers_and_six_column_arrows`、
  `padlock_keyhole_is_three_wide_hole_then_one_wide_slot` 与 GPUI 端 `playdate_skin_maps_*`）。
- `cargo check --workspace` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`，1180×760，隔离配置
  `GFS_CONFIG_DIR=.tmp/playdate-one-<page>-<theme>`，`skin: "playdate"`）：
  - `gpui-playdate-repos-light.png` / `gpui-playdate-repos-dark.png`；
  - `gpui-playdate-tokens-light.png` / `gpui-playdate-tokens-dark.png`；
  - `gpui-playdate-settings-light.png` / `gpui-playdate-settings-dark.png`；
  - `gpui-playdate-empty-repos-light.png`（无 Token 空态）。
- 设置页皮肤下拉出现「Playdate」并持久化到共享 `settings.json` 的 `skin` 字段。
