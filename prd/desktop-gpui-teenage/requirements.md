# 需求：GPUI 新增 Teenage Engineering 皮肤（铝壳仪器说明书 / 黑色点阵小屏）

> 设计规范来源：受 Teenage Engineering 设计语言启发的 DESIGN.md
> （`https://stringers.io/brands/md/teenage-engineering.md`，移动端规范 v2 / iter3）
> 与 4 屏移动端参考图（`https://stringers.io/brands/refs-zh/teenage-engineering.jpg`）。
> 只借鉴色彩、字体、圆角与排版语言，**不使用 Teenage Engineering 的商标、Logo 或原业务素材**，
> 产品界面不出现其品牌图形、产品名或业务素材。

## 1. 背景

共享 `gfs-skin` 已有 `default` / `nothing` / `apple` / `figma` / `framework` / `feishu` 六套皮肤；
本轮把受 Teenage Engineering 设计语言启发的「一台铝壳小仪器的说明书和它的屏幕」——白铝壳、
机身灰、发丝线、极细字、黑色点阵小屏与四色编码器——沉淀为共享 `teenage` 皮肤，并在 GPUI 端按
桌面端组件完整落地。

## 2. 目标

1. `crates/gfs-skin` 新增 `teenage` 皮肤包（存储 ID `teenage`，显示名 `Teenage Engineering`，排序 60）：
   - 亮色数值对齐规范色彩表（画布 `#FFFFFF` / 机身 `#F5F5F5` / 发丝线 `#E5E5E5` / 按键下沿
     `#CCCCCC` / 墨 `#0F0E12` / 次字 `#767676` / 标签 `#B2B2B2` / 唯一信号橙 `#F05A24` /
     编码器蓝 `#0071BB` / 绿 `#006837` / 屏内高亮黄 `#FAB413` / 警示红 `#B81D13`）；
     暗色为同结构反相（深色机壳 + 黑色小屏，四色编码器抬亮保证可读）；
   - 形状：tile 12 / 按键 8 / 屏幕 10 / 图标 8 / 发丝线 1px / `flat = true`、无投影；
   - 图形：新增 `MetricLayout::ScreenBoard`（黑色点阵状态屏）、`PageHeaderStyle::Model`
     （型号头 + 巨型细数字）、状态符号语义色、空态用黑屏图标；
   - 排版：页标题 34 Thin、详情名 22 Light、空态标题 22 Light、对话框标题 22 Light，
     不使用 Medium / Semibold / Bold；
   - 新增 `TeenageTokens`：body、rule、key、key_edge、key_white、screen、screen_ink、
     screen_dim、screen_off、orange、orange_ink、blue、green、yellow、red。
2. GPUI `theme.rs` 映射 Teenage 色板与组件令牌，新增 `TeenageSkin` 运行时；表头 36 / 工具栏 44 /
   行高 44；表头为机身灰键盘条，行间发丝线；标题栏与浮层无投影。
3. GPUI 各页面按 Teenage Engineering 语言渲染（仅 `teenage` 皮肤生效，其他皮肤保持原视觉）：
   - 外壳：型号头 `ST–1` + 小写页名 + 右侧日期；侧栏为机身灰条上的三颗白面方键（当前键左上角
     6pt 橙色 LED）+ 底部 Token 黑色小屏；标题栏左侧机身灰图标框 + `ST–1 fork sync`，仓库页
     中间是嵌入式黑色搜索小屏（等宽字 + `ctrl f`）；页脚机身灰条 + 点阵进度小屏 + 四色编码器点；
   - 仓库页：巨型 Thin 数字 `500` + 小写 `repos` + 中文页名；158px 黑色状态小屏（`((01)) status
     board`、`ST–1`、巨型细数字 + 6 根 3pt 方点点阵柱 + 四色编码器参数条 `forks / latest / pick /
     behind`，橙格 `behind` 对应屏上唯一橙色柱）；页面动作组为机身灰键盘条上的白键「重新加载 /
     检查状态 / 同步选中」+ 橙色方形箭头键；无轨道小写分段标签 + 当前项下 4pt 橙色 LED 点；
   - 仓库表：44px 行高、机身灰表头、小写细字列名；名称列 = 灰底发丝线图标框 + `((01)) owner`
     小字行 + Light 仓库名；状态列 = 6pt 语义色点 + 细字状态 + 24px 旋钮读数（270° 刻度、
     指针按 log(落后提交数) 定位，全榜最大落后数离群行指针为橙）；选中行机身灰底 + 左侧 6pt
     橙色 LED；勾选框为墨色方键；
   - 检查器：型号头 `ST–1 repo / inspector` → 图标框 + `((01)) owner` + 22 Light 仓库全名 +
     状态色点与 `public/private` → 128px 黑色小屏（状态词 Thin + 4 根点阵柱 + 参数条
     `branch / lang / stars / behind`）→ `((n))` 说明 / 规格表 / 链接规格表 → 底部机身灰
     动作条（白键「打开 / 检查」+ 橙色方形箭头键）；
   - 令牌页：20px 页边距、880px 居中列；`((01)) add token` 面板（灰底输入框、灰键取消、
     橙色「保存 Token」键）；`((02)) saved tokens` 54px 行（当前项机身材底 + 6pt 橙色 LED +
     `current`，非当前项灰键「设为当前」）；`((03))` 密文保存说明；
   - 设置页：20px 页边距、880px 居中列；`((1)) preferences` 规格表行（行首四色编码器圆点循环 +
     细体标题与说明 + 右对齐无轨道分段 / 灰键选择器）；`((2)) about` 规格表；页脚四色刻字
     `github fork sync · ST–1 · v0.2.0` + 四色编码器圆点；
   - 空态 / 加载态：黑色小屏（等宽状态字 + 点阵柱）+ Thin 标题 + Light 说明 + 灰键动作；
     浮层（菜单 / Toast / 对话框）：白纸 + 发丝线 + 12/10pt 圆角，无投影，语义只落在一颗 6pt 圆点。
4. 桌面端适配：规范为移动端 4 屏（boards / detail / ask / me）；桌面端以侧栏三颗白键替代底部
   导航、以内联表格替代移动列表、以检查器替代详情页；令牌页承担 ask 页的表单职责但不做 2×2
   打击垫，设置页承担 me 页规格表与刻字职责。
5. 其他端：Rune / mirui / nsh 通过 `gfs_skin::skins()` 自动出现 Teenage Engineering 选项，只按
   共享色板、圆角与排版通用渲染；`apps/multi-nsh/src/theme.rs` 补 `Thin` 字重映射，其余端本轮
   不修改代码。
6. 不新增第三方依赖；不改变窗口几何、共享布局常量与其他皮肤视觉。

## 3. 验收

- `cargo fmt --all -- --check` 通过。
- `cargo clippy -p gfs-skin -p github-fork-sync-gpui --all-targets` 通过（本轮代码 0 warning）。
- `cargo test -p gfs-skin -p github-fork-sync-gpui` 通过（含
  `teenage_skin_matches_the_aluminium_screen_baseline` 与
  `teenage_skin_maps_aluminium_screen_and_encoder_tokens`）。
- `cargo check --workspace -j 2` 通过；`cargo build -p github-fork-sync-gpui` 成功。
- fixture 截图核对（仅写入 `/.screenshots/`，1180×760，隔离配置
  `GFS_CONFIG_DIR=.tmp/teenage-one-<page>-<theme>`，`skin: "teenage"`）：
  - `gpui-teenage-repos-light.png` / `gpui-teenage-repos-dark.png`；
  - `gpui-teenage-tokens-light.png` / `gpui-teenage-tokens-dark.png`；
  - `gpui-teenage-settings-light.png` / `gpui-teenage-settings-dark.png`。
- 设置页皮肤下拉可选「Teenage Engineering」并持久化到共享 `settings.json` 的 `skin` 字段。
