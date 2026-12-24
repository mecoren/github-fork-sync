# 内嵌字体

- `misans_ui.mirx`：MiSans UI（小米 MiSans，免费商用许可）的 mirui MIRX 位图字形子集，来源 mirui 0.64.0 gallery 资产 `play_ui.mirx`，用于中文与符号回退。
- `geist.mirx`：Geist Regular（SIL Open Font License 1.1，见 `UI-Geist-OFL.txt`），来源 mirui 0.64.0 gallery 资产 `ui_geist.mirx`，用于拉丁字母与数字。
- 两者由 mirui 的 `Font::from_mirx_with` 加载；`font.rs` 将其注册为默认/标题/等宽角色与全局 fallback。
