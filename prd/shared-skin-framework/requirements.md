# 需求：共享皮肤框架（gfs-skin）与 GPUI / nsh 接入

## 1. 背景

GPUI 已有可切换皮肤（默认 / Nothing，存储 ID `nothing`），但皮肤定义在
`apps/desktop-gpui/src/skin.rs` 与 `theme.rs` 中，nsh 的 Nothing 设计仍硬编码在
`apps/multi-nsh/src/theme.rs`。后续还会增加多套皮肤，并希望 Rune、Compose 等端复用同一框架。

本轮先把皮肤模型下沉为共享 crate，并完成 **GPUI + nsh** 两个消费者；其他端不改动。后续追加 **Rune + Apple 皮肤**（见 `prd/desktop-rune-apple/`）。

## 2. 目标

1. 新增 `crates/gfs-skin`（纯 Rust，不依赖 GPUI / nsh / 设置 / 平台）：
   - 开放字符串 `SkinPref`（serde 透明字符串，缺省 `default`，未知 ID 不破坏设置）；
   - 皮肤注册表：稳定 ID、显示名、顺序、亮/暗色板、形状、图形、字体与组件令牌；
   - 内置皮肤：`default`（默认，显示名「默认」）与 `nothing`（显示名「Nothing」）；
   - 5×7 点阵字模与 9×9 圆盘掩码等纯图形数据。
2. `gfs-settings` 的 `Settings.skin` 使用开放 `SkinPref`；旧配置缺省为 `default`，
   未知皮肤 ID 原样保留并由渲染端回退默认皮肤。
3. GPUI 迁移到 `gfs-skin`：
   - 删除应用内重复的皮肤常量与色板定义，改为解析共享皮肤并转换为 GPUI `Hsla`；
   - 设置页皮肤选项由注册表生成（使用可扩展的选择控件，而非写死的两项分段）；
   - 默认与 Nothing 两套皮肤视觉保持不变。
4. nsh 迁移到 `gfs-skin`：
   - `Palette` 由共享解析结果构造，形状/图形/字体策略来自共享令牌；
   - 通用组件（按钮、分段、输入框、状态符号、页面头、空态、指标区、导航、Toast、菜单、对话框）
     按当前皮肤绘制；
   - 设置页新增「皮肤」选择项，直接写入共享 `settings.json`，桌面端与 GPUI 使用同一皮肤偏好。
5. 本轮不改 Tauri、CPUI、Compose、Flutter、RN 等其他端；Rune 已在后续任务接入共享皮肤与 Apple 皮肤。

## 3. 视觉与行为要求

- 默认皮肤（`default`）：GPUI 保持 Linear 风格；nsh 使用共享默认色板与形状令牌
  （14px 面板、8px 控件、彩色语义状态、文本数字、图标空态、单行指标面板、普通页头）。
- Nothing 皮肤（`nothing`）：与已落地的 GPUI/nsh Nothing 令牌一致：纯黑/纸白、
  26px 面板、999px 胶囊、发丝线、无阴影、单色状态、5×7 点阵、点阵圆盘、反白主读数、
  每屏一处红色。
- 平台布局不共享：nsh 的桌面/移动端布局、GPUI 的三栏布局与共享布局常量保持不变；
  皮肤只替换视觉令牌与组件形态。
- 桌面端共用 `settings.json`：皮肤选择在 GPUI 与 nsh 桌面端之间同步；移动端在各自沙盒中独立。
- 未知/未来皮肤 ID：设置文件可正常读写并保留原值；渲染回退到 `default`。

## 4. 验收

- `cargo test -p gfs-skin`、`cargo test -p gfs-settings`、`cargo test -p gfs-session`、
  `cargo test -p github-fork-sync-gpui`、`cargo test -p multi-nsh` 通过。
- `cargo check --workspace`、`cargo clippy -p gfs-skin -p gfs-settings -p github-fork-sync-gpui -p multi-nsh --all-targets` 通过。
- `cargo build -p github-fork-sync-gpui` 与 `cargo build -p multi-nsh` 通过。
- GPUI 与 nsh 均可在设置页选择「默认 / Nothing」；重启后保持；GPUI 与 nsh 桌面读取同一 `skin`。
- fixture 截图核对：GPUI 默认/Nothing 暗/亮仓库页；nsh 默认/Nothing 暗/亮仓库页与设置页；
  默认皮肤无回归，Nothing 遵循点阵/反白/单红规则。
- 不修改其他 UI 端；截图与验证日志只写入 `/.screenshots/`、`/.tmp/`。
