# 内嵌字体

- `misans_ui.mirx`：MiSans UI（小米 MiSans Regular，免费商用许可）完整常用字集的 mirui MIRX 字形，覆盖 GB2312 常用汉字与符号（7,551 个映射字符），包含 10px / 12px 8-bit 灰度图集与 24px SDF（15–48ppem）三档表示，用于中文、符号与拉丁回退。
- `geist.mirx`：Geist Regular（SIL Open Font License 1.1，见 `UI-Geist-OFL.txt`），来源 mirui 0.64.0 gallery 资产 `ui_geist.mirx`，用于拉丁字母与数字。
- 两者由 mirui 的 `Font::from_mirx_with` 加载；`fonts.rs` 将其注册为默认/标题/等宽角色与全局 fallback。
