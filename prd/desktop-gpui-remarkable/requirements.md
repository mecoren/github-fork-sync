# 需求：GPUI 新增 reMarkable 启发皮肤（纸、墨、一支荧光笔）

> 设计规范来源：受 reMarkable 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/remarkable.md`，reMarkable v2 v1.0 iter3 定稿）与 4 屏移动端参考图
> （`https://stringers.io/brands/refs-zh/remarkable.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 reMarkable 的商标、Logo 或原业务素材**；
> 产品界面正文不出现 reMarkable 品牌字样、字标或官方图形，品牌名仅作为设置页皮肤选择器选项名
> （与 Apple / Figma / Nomos 等既有皮肤一致），应用内标题、页码、签名均使用产品自身文案。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` / `framework` / `feishu` /
`teenage` / `nomos` 八套皮肤；本轮把规范与参考图中的「暖灰纸面、近黑的墨、点阵与横线模板、
逐段笔压的手写墨线、偏心手写圈、唯一一道荧光笔涂抹、衬线大读数配 Light 中文标题、
页缩略图行、横线正文、书写页与 Folio 布面封面」沉淀为共享 `remarkable` 皮肤，
并在 GPUI 端按原生组件完整落地，功能、快捷键与信息架构继续以 GPUI 基准为准。

## 2. 目标

1. `crates/gfs-skin` 新增 `remarkable` 皮肤包（存储 ID `remarkable`，显示名 `reMarkable`，排序 80）：
   - 亮色对齐规范色彩表：底 Paper `#EEEDE8`、面 Sheet `#F7F6F2`、字/墨 Ink `#1C1C1A`、
     次级 Graphite `#77756F`、强调 Highlighter `#EED65C`（只做荧光笔涂抹）；
     辅助线：点阵 Ink 16%、横线 Ink 9%、发丝分隔 Ink 10%、纸的接触投影 Ink 6%（y 1、r 0）；
     禁纯白 `#FFFFFF` 大面积、纯黑 `#000000`、渐变背景、毛玻璃、彩色图标。
     暗色规范未定义，按同结构反相为「夜读暗纸」（画布 `#22211F` / 纸页 `#2B2A27` / 墨 `#ECEAE2` /
     石墨 `#A3A099`；荧光笔仍为 `#EED65C`，但暗色下笔刷不透明度降到 0.30–0.42 以保住浅墨字对比度）；
   - 形状：面板 2 / 控件 4 / 分段轨道与胶囊 0 / 标签 2 / 行图标 2 / 菜单 2 / 菜单项 2 /
     表格 0 / Toast 2 / 复选框 1，指标带 196（桌面批注页高度），`flat = true`；
   - 图形：新增 `MetricLayout::AnnotatedPage`（批注页）与 `PageHeaderStyle::Notebook`（笔记本页眉）；
     状态符号 `StatusSymbolStyle::Monochrome`（点 / 环 / 空心方，全灰阶）；
   - 排版：页名 32 Light、详情名 28 Light、空态 20 Light、对话框 20 Light；全界面只用 Light 与
     Normal（Regular），不用 Medium / Semibold / Bold；句子式大小写，不全大写、不加大字距，
     不用等宽字做装饰；
   - 新增 `RemarkableTokens`：paper、sheet、ink、graphite、highlighter、dot、rule、hairline、
     contact、folio、weave。语义色 `accent` / `action` / `urgent` 全部回到墨色（`accent_ink` 也是墨色，
     因为荧光黄绝不能做文字色或链接色）；`urgent` / `red` 不为红色。
2. GPUI `theme.rs` 映射色板与组件令牌，新增 `RemarkableSkin`；表头 40 / 工具栏 44 / 行高 52；
   `Palette::card()` 对 `remarkable` 返回无样式容器（页面本体直接印在 Paper 底上，
   纸页 Sheet 只在批注页、横线参数页、书写页、Folio 标签与浮层中显式出现——模板不铺满底色）；
   根视图行高 1.6（规范正文行高 1.6）。
3. GPUI 各页面与外壳按纸墨语言渲染（仅 `palette.remarkable.is_some()` 分支生效，其他皮肤不变）：
   - 外壳：标题栏 Paper 底 + 下缘发丝线，左侧 3:4 墨框小纸页标记 + 句子式「GitHub Fork 同步」；
     仓库页中间 34px 纸面搜索框（灰阶放大镜、Ctrl F 非等宽键帽）；右侧日期小字、当前 Token 墨点与
     系统 caption（关闭按钮悬停用浅墨层、不用红色填充）；侧栏右缘发丝线，44px 条目为灰阶细线图标 +
     小字，选中项墨色 + 文字下方一道手绘墨线（折叠态图标下短墨线），底部 Token 入口为「凭据」小字 +
     Token 名（无全大写）；页脚上缘发丝线，进度为 1.5pt 墨色细线；
   - 通用组件：
     - 按钮 34px 高、圆角 4：主按钮墨色实心 + 纸色字，次按钮 Sheet 底 + 墨 10% 细框 + 墨字，
       选中纸底深一档 + 墨框，幽灵纯文字，危险墨框墨字（不写红字）；禁用态 40%；
     - 分段控件：无轨道底、无胶囊的一排文字 Tab，选中墨色 + 文字下方逐段笔压墨线下划线（250ms 滑动），
       未选 Graphite，计数 11px Graphite；
     - 输入框：34px 高、Sheet 底、2px 圆角 + 细墨框，聚焦框转纯墨、无焦点光晕；
     - 空态 / 加载态：3:4 横线小纸页 + 纸上墨线小图（加载态墨点沿横线往复运笔）+ 20 Light 标题 +
       13 Graphite 说明；
   - 仓库页：24px 页边距；笔记本页眉（抬头一行小字：左页名小字，右「日期 · 共 N 项」；下方 32 Light
     衬线中文大标题「仓库」+ Graphite 说明，右侧重新加载 / 检查状态纸底墨框按钮与「同步选中」墨色主按钮）；
     文字 Tab 视图与状态分段；**批注页 Annotated Page**（196px 高 Sheet 点阵纸页，点阵 1.2pt / 16pt 只印在
     纸上）：左上写页内读数（仓库数与已选 / 落后关系），左侧 Marked Figure 大衬线数字（真实
     `metrics.behind`）下半身压一道荧光笔（斜切两端、左右出头 ≤3pt、单多边形内 0.58→0.82 连续渐深，
     垫在墨字下方，**全屏唯一一处荧光笔**），右侧画当前视图前若干仓库真实落后数的逐段笔压墨线折线
     （1.4–2.0pt 线宽起伏、直线段连接、不填充色块面积、圆头圆角），终点落 3.5pt 墨点并被一枚 ≥44×32
     的偏心手写椭圆圈住（左上起笔绕 1.1 圈不闭合、圆心相对墨点向右上偏、墨点落在圈左下部，圈左外写
     标注并与墨线留 ≥8pt），纸页右下角写页码 `1 / N`；数据为空时画真实零基线并标注「当前无落后记录」，
     不虚构历史趋势；
   - 仓库表（Page Row 页缩略图行）：40px 表头（12px Graphite 句子式小字、激活列墨色 + 墨色箭头）、
     52px 行、Ink 9% 横线分行；名称列左侧一张 3:4 小纸页（28×38）印淡横线与该仓库真实状态的墨线小图 +
     终点小墨点（**缩略图里不画圈**），右侧第一行仓库名（14px 墨色）、第二行 Graphite `owner · Fork`
     小字；状态列单色符号 + 灰阶文字；复选框 15px 直角方框、选中填墨 + 纸色勾（同参考图「今日三件」）；
     当前详情行不铺蓝底，左侧一道墨竖线 + 浅暖纸底，勾选行淡 Sheet 纸色；主页链接墨色（下划线）；
   - 检查器（detail 蓝图 + 横线正文 Ruled Body）：无卡片；顶行左灰阶小标签「仓库笔记」、右真实页码
     `No. 03 / N`（当前选中序号 / 可见总数，Garamond 衬线）；灰阶图标 + 仓库名做大标题（26 Light 衬线，
     过长截断不硬断中文词）+ `@owner · Fork` 与一句话描述（Graphite）；单色状态行；可选状态详情引用块
     （左墨线）；**横线纸参数页**：Sheet 纸页上画 30px 间距横线，6 行参数（状态 / 默认分支 / 语言 /
     Stars / 最近提交 / 上游仓库）行高严格等于 30px、字坐在线上，左 Graphite 标签、右墨字（数字衬线）；
     链接行为墨色下划线链接（点击打开、右键选浏览器，回调不变）；底部按钮区 Paper 实底 + 上缘发丝线
     （正文不从按钮两侧露出），三枚等宽按钮（打开 / 检查纸底墨框，同步墨色实心）；
   - 令牌页（模板纸页 + 书写页）：24px 页边距、860px 居中列；新增 / 编辑面板是一页**横线书写纸**
     （Sheet + 30px 横线模板）：标题直接写在纸的第一条横线上（右上角 `DPAPI 本机加密` Graphite 小字），
     名称与 Token 输入行无输入框外框、直接坐在后续横线上（聚焦行下方墨线描重），Token 行保留显示/隐藏
     与清除；页右下角放规范 §4.5 的**墨色小圆发送键**（34px 正圆墨色底 + 纸色对勾，保留 `save-token`
     ID 与 `save_token` 回调；编辑态旁有纸底墨框「取消」）；已保存列表为发丝线编号列表：Garamond Italic
     斜体 `01` 编号 + 名称 + 非等宽掩码，当前项用墨色「当前」+ 小墨线标记，非当前 Ghost「设为当前」+
     灰阶显示 / 编辑 / 删除图标；页脚紧跟列表与说明，剩余空白留在底部 Paper 上；
   - 设置页（Folio 封面 + 参数行）：860px 居中列；顶部一张**Folio 布面封面**（暖灰底 + canvas 绘制两向
     经纬细线交织纹理 + 左侧书脊折痕，**全 App 只用这一次编织材质**），封面上贴一张纸标签：App 名
     Light + Garamond Italic 产品英文名 + 发丝线下的凭据行（当前 Token 或「未选择凭据」，点击去令牌页，
     登录/凭据只在标签里出现一次）；下方设置行为 52px 纸面发丝线行（左标题 + 说明，右侧纸底细框选择器
     或文字分段 + 墨线下划线）；「关于」紧跟列表下方，为发丝线分隔的一行说明 + 墨色下划线「GitHub API
     文档」链接；
   - 浮层：对话框 / Toast / 菜单 / Token 下拉均为 Sheet 纸底 + 发丝细框 + 2px 圆角 + 纸接触影（Ink 6% y1 r0），
     无渐变无毛玻璃无大投影；对话框危险操作不画红点、不写红字（用 Graphite 小标签「请确认」与墨色细框
     确认按钮）；Toast 用灰阶墨点 / 实心墨点 / 空心墨方区分 Info / Success / Error；菜单当前项用墨色短竖线，
     悬停为墨 5% 层。
4. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 reMarkable 选项，只按共享色板、
   圆角与排版通用渲染（`accent` / `action` 为墨色所以其他端通用按钮也是墨块，荧光黄不进入通用语义色）；
   本轮不修改其他 UI 端代码。
5. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉；荧光黄 `#EED65C` 每屏 ≤1 处，
   只出现在仓库页批注页的 Marked Figure 下半身，绝不用于文字色、图标色、按钮色或侧栏 / 导航选中色。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets -j 2` 通过（0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui -j 2` 通过（新增
  `remarkable_skin_matches_the_paper_ink_highlighter_baseline`、
  `remarkable_skin_maps_paper_ink_and_highlighter_tokens`、
  `remarkable_buttons_use_paper_and_ink_without_highlighter_text`、
  `ink_pressures_stay_within_spec_and_vary`、
  `highlighter_stays_within_3pt_overhang_and_bottom_40pct`、
  `highlighter_strips_do_not_overlap_and_monotonically_darken`、
  `circle_is_eccentric_and_open_one_point_one_turns`、
  `page_thumb_values_are_normalized_and_circle_free`、
  `plot_points_handles_empty_single_and_zero_series`、
  `annotation_label_stays_outside_circle_and_clear_of_ink_lines`）。
- `cargo check --workspace -j 2` 通过；`cargo build -p github-fork-sync-gpui -j 2` 成功。
- fixture 截图核对（只写入本地已忽略的 `/.screenshots/`）：
  - `gpui-remarkable-repos-light.png` / `gpui-remarkable-repos-dark.png`；
  - `gpui-remarkable-tokens-light.png` / `gpui-remarkable-tokens-dark.png`；
  - `gpui-remarkable-settings-light.png` / `gpui-remarkable-settings-dark.png`；
  - `gpui-remarkable-empty-repos-light.png`（无 Token 空态）。
- 设置页皮肤下拉出现「reMarkable」并可切换持久化到 `settings.json` 的 `skin` 字段。
