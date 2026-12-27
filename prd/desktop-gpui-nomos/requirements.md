# 需求：GPUI 新增 Nomos 皮肤（银白表盘上的蓝钢指针）

> 设计规范来源：受 NOMOS Glashütte 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/nomos.md`，NOMOS-v2 iter3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/nomos.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 NOMOS Glashütte 的商标、Logo 或原业务素材**，
> 产品界面不出现 NOMOS / Glashütte 品牌字样或表款图形；表盘铭文使用产品自身的 `FORK SYNC`。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` / `framework` / `feishu` /
`teenage` 七套皮肤；本轮把受 NOMOS Glashütte 设计语言启发的「银白表盘、发丝刻度、回火蓝钢指针、
日历红点、表背铭文——页面就是表盘，没有卡片、阴影与漂浮」设计语言沉淀为共享 `nomos` 皮肤，
并在 GPUI 端按原生组件完整落地。

## 2. 目标

1. `crates/gfs-skin` 新增 `nomos` 皮肤包（存储 ID `nomos`，显示名 `Nomos`，排序 70）：
   - 亮色对齐规范色彩表：镀银表盘 `#F2F1EC`（画布，不用纯白）、磨砂镀层 `#FAF9F6`、
     印刷黑 `#151515`、石墨灰 `#6B6A66`、回火蓝 `#2A4B9B`、日历红 `#D23A2A`、
     发丝线 `#1515152E`（印刷黑 18%）、次级线 `#1515151F`（12%）、表背波纹带 `#15151508`（约 3%）；
     暗色为同结构反相的「黑盘」（画布 `#161615` / 磨砂 `#1D1D1B` / 印刷黑 `#F1EFE8` /
     蓝钢 `#8FA8E0` / 日历红 `#E05B4D`）；
   - 形状：面板 2 / 控件 999 胶囊或圆 / 标签 2 / 行图标 6（22%）/ 菜单 2 / Toast 2 /
     复选框 1 / 指标带 236，`flat = true`（无卡片圆角、无阴影）；
   - 图形：新增 `MetricLayout::DialBand`（增长表盘带）、`PageHeaderStyle::Dial`（铭文页头）；
     状态符号回到单色语言（`StatusSymbolStyle::Monochrome`）；
   - 排版：页名 34 Light、详情名 24 Light、空态 18 Light、对话框 20 Light，
     整页最粗只到 Medium；
   - 新增 `NomosTokens`：silver、frosted、print、graphite、blue、red、rule、rule_soft、stripe。
2. GPUI `theme.rs` 映射 Nomos 色板与组件令牌，新增 `NomosSkin`；表头 40 / 工具栏 48 / 行高 44；
   `Palette::card()` 对 Nomos 不画卡片、描边、圆角与阴影（内容直接印在表盘上）；
   表格横线由 Nomos 自绘；根视图行高 1.45。
3. GPUI 各页面按 Nomos 语言渲染（仅 `nomos` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：标题栏为镀银底 + 下缘发丝线，左侧 20px 发丝表盘标记 + 宽字距品牌铭文，中间 34px
     细框胶囊搜索框，右侧日期窗（细框小方窗 + 窄衬线日期 + 上下各一颗日历红点）、当前 Token
     与系统 caption（关闭按钮不用红色填充）；侧栏 40px 条目、无底色，选中项仅由左侧 2pt 蓝钢
     短针指出，底部 Token 入口为眉题 + 名称；页脚上缘发丝线、2pt 蓝钢细进度线；
   - 仓库页：24px 页边距；品牌铭文 + 页面代号 + 34 Light 页名 + 日期/计数元信息；文字分段
     视图 / 状态标签（每项计数降为 10.5 细体石墨灰），选中项下方 16×2 蓝钢短针滑动；无卡片
     无 Callout；236px 表盘带：左侧 204px 增长表盘（60 格分钟刻度、每 5 格加长、1/10/100/1000
     对数刻度印在 10/12/2/4 点位、时针 = 已选 Fork ≤0.38R、分针 = 落后上游 0.66R 带表盘色
     避让描边、6 点副表盘 = 落后占比、12 点位铭文 `FORK SYNC`），右侧三栏读数与一行说明；
     仓库表 44px 行高、次级发丝线分行、窄衬线编号 `01` + 线性图标 + 仓库名 + 石墨灰 owner、
     单色状态符号、直角复选框、选中行无底色仅 2pt×20 蓝钢短针、蓝钢主页链接；检查器无卡片，
     23 Light 仓库名、单色状态行、细体描述、参数表（状态 / 默认分支 / 语言 / Stars / 最近提交 /
     上游仓库，左列石墨灰标签 + 发丝线分行）、链接行（蓝钢链接）与三枚胶囊按钮（打开 / 检查为
     发丝细框，同步为蓝钢细框主行动）；
   - 令牌页 / 设置页：24px 页边距、880px 居中列；令牌页为薄框登记卡式新增面板（磨砂胶囊输入框
     + 蓝钢细框保存按钮）、窄衬线编号的发丝线列表（当前项左侧蓝钢短针 + 蓝钢「当前」、幽灵操作
     图标）与底部 60 格刻度尺 + 说明；设置页为 52px 参数表式行（发丝细框胶囊选择器、文字分段 +
     蓝钢短针）、薄框「关于」登记卡 + 蓝钢圆箭头、底部 60 格刻度尺与 130px 表背铭文（4pt 明暗
     波纹带微斜 20°、上弧中文「仓库同步」、下弧正向可读拉丁「FORK SYNC」、圆心版本号一次、
     圆心上方的日历红点）；
   - 浮层：对话框 / Toast / 菜单 / Token 下拉均为磨砂镀层面 + 发丝细框、2px 直角、无投影；
     危险确认只用一颗红点提示、按钮为墨色细框（红不写字）；菜单当前项以蓝钢短针标出；
   - 空态 / 加载态：72px 发丝分钟刻度圆（空态静止双针 + 线性图标，加载态为蓝钢秒针转环）+
     18 Light 标题 + 13 说明。
4. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 Nomos 选项，只按共享色板、
   圆角与排版通用渲染；本轮不修改其他 UI 端代码。
5. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉；日历红每屏 ≤3 处
   （仓库 / 令牌页仅日期窗 2 处，设置页日期窗 2 处 + 表背 1 处；状态符号与表格不使用红色）。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui` 通过（新增
  `nomos_skin_matches_the_silver_dial_baseline`、`nomos_skin_maps_silver_dial_and_blue_steel_tokens`、
  `nomos_buttons_are_capsules_with_34px_control_height`、`dial_angle_places_decades_at_clock_positions`、
  `tracked_inserts_spaces_between_glyphs`）。
- `cargo check --workspace -j 2` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`）：
  - `gpui-nomos-repos-light.png` / `gpui-nomos-repos-dark.png`；
  - `gpui-nomos-tokens-light.png` / `gpui-nomos-tokens-dark.png`；
  - `gpui-nomos-settings-light.png` / `gpui-nomos-settings-dark.png`；
  - `gpui-nomos-empty-repos-light.png`（无 Token 空态）。
- 设置页皮肤下拉可选「Nomos」并持久化到共享 `settings.json` 的 `skin` 字段。
