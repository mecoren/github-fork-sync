# 需求：Rune 接入共享皮肤系统并新增 Apple 皮肤

> 设计规范来源：受 Apple 设计语言启发的 DESIGN.md（iOS 26 Liquid Glass，
> `https://stringers.io/brands/md/apple.md`）与 4 屏移动端参考图
> `https://stringers.io/brands/refs-zh/apple.jpg`。
> 只借鉴色彩、字体、圆角、排版与材质语言，**不使用 Apple 的商标、Logo、品牌字体或原业务素材**。

## 1. 背景

`apps/desktop-rune` 当前固定使用受 Apple iOS 26 启发的空气感玻璃主题（`theme.rs` +
`resources/theme.json`），未接入 `crates/gfs-skin`。本轮要求：

1. Rune 读取共享 `SkinPref` 与 `gfs-skin` 注册表，设置页可切换皮肤，桌面端与 GPUI/nsh 共用皮肤偏好。
2. 将 Rune 的 Apple 风格固化为共享皮肤包 `crates/gfs-skin/src/skins/apple/`，显示名 `Apple`，存储 ID `apple`。
3. 其他端留待后续迁移；但 Apple 会出现在共享注册表中，GPUI/nsh 读取到 `"apple"` 时按共享令牌回退渲染。

## 2. Apple 皮肤要求（按 DESIGN.md 与参考图）

- **色彩**：浅色空气底 `#F3F4F6`，空气网格点 `air-ice #E4ECF4`、`air-silver #F1EEEA`、
  `air-mint #E3F0EA`；内容卡片白 `@0.90`/`@0.94`，内层 tile `#F4F4F6`；文字 `ink #111114`、
  `titanium #63636A`、`titanium-2 #9C9CA3`；发丝线 `#111114 @0.07`；玉色 `#1A9E6F` 只表示
  正向数据；余烬 `#D9480F` 只用于错误/破坏性操作；不再使用 `#0071E3` 蓝色主操作。
  深色模式按同结构反相：空气底 `#0E0F12`、卡片 `#1B1C20`、文字 `#F2F3F5`、玉色 `#3BCB96`。
- **字体与层级**：系统字体（Rune 现有 Segoe UI Variable / Microsoft YaHei UI / Cascadia Mono）；
  标题 Bold，大数字 Semibold + tabular；不使用 Apple 字体文件。
- **形状**：内容卡片 26pt 连续圆角，内层 tile 12/16pt 同心圆角，胶囊 999pt，
  菜单 20pt、菜单项 12pt、图标块 10pt、复选框 6pt。
- **材质**：内容层不透明/近白 + 受光描边 + 极轻阴影；控制层（标题条、侧栏、按钮、输入、分段、
  弹层）才使用玻璃材质。只有 Apple 皮肤启用空气渐变与背景模糊；Default/Nothing 回退不透明表面。
- **信息架构与桌面布局不变**：Rune 的 60px 标题栏、184/48 侧栏、三栏仓库布局、详情操作条与
  表格行为保持不变；不照搬移动端底部导航。

## 3. 验收

- `cargo test -p gfs-skin`、`cargo test -p github-fork-sync-rune --lib`、
  `cargo test -p github-fork-sync-gpui --lib`、`cargo test -p multi-nsh --lib` 通过。
- `cargo check --workspace`、`cargo clippy`（涉及包）通过；`cargo build -p github-fork-sync-rune` 通过。
- Rune 设置页显示并可选「默认 / Nothing / Apple」；`settings.skin = "apple"` 可启动 Apple 皮肤，
  重启保持；GPUI/nsh 读取 `"apple"` 不崩溃且回退为苹果色板/形状的通用渲染。
- fixture 截图核对：Rune Apple 亮/暗、Rune Default 暗、Rune 设置页；截图仅写入 `/.screenshots/`。
