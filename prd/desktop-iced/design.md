# iced 桌面端设计

## 应用形态

- 包名：`github-fork-sync-iced`
- 目录：`apps/desktop-iced`
- 产物：`target/{debug,release,quick}/github-fork-sync-iced.exe`
- 复用：`gfs-model`、`gfs-runtime`、`gfs-settings`、`gfs-vault`、`gfs-platform`、`gfs-fixture`、`gfs-state`
- 与 GPUI 端共享 `%APPDATA%\github-fork-sync\settings.json` 与 DPAPI `tokens.dat`。

## 技术栈

- iced 0.14（wgpu/DX12 渲染、tokio 执行器、SVG 图标）
- 自绘无边框窗口标题栏与边缘缩放（`window::drag` / `window::drag_resize`）
- DWM：圆角、暗色标题栏、去除系统边框
- 窗口背景始终不透明：wgpu 的 Win32 HWND surface 只支持 `Opaque` alpha 模式，无法透出 Mica；由 `theme.json` 的 `window-bg` 与半透明 `layer` 令牌叠出与 GPUI 一致的亮/暗背景
- 字体：Segoe UI Variable Text / Display、Segoe UI Light（指标数字）、Cascadia Mono（缺失时由 cosmic-text 的回退链兜底）
- `apps/desktop-iced/vendor/iced_graphics`：仅修改字体系统初始化，避免 fontdb 全量读取 Windows Fonts 目录；其余逻辑与 iced_graphics 0.14.0 一致，通过根 `[patch.crates-io]` 接入。

## 模块

```
src/
  app.rs          iced 外壳状态、Message、窗口/焦点/动画；业务状态委托 `gfs-state::AppState`
  theme.rs        theme.json 令牌、字体、缓动、滚动条样式
  icons.rs        Lucide 图标（与 gpui-kit-assets 同一套 SVG）
  table_model.rs  `gfs-state` 列布局的 iced 视图映射、文本测量与省略
  platform.rs     Mica/DWM、系统主题/动效设置、外链、剪贴板
  ui/
    table.rs      自绘虚拟表格（滚动/列宽/列序/右键/提示）
    widgets.rs    按钮、输入框面、分段控件、图标动效、加载指示器
    menu.rs       表头/行菜单与 Token 快速切换菜单
    ...           标题栏、导航、状态栏、指标带、详情栏、页面与浮层
```

## 数据流

- `AppRuntime` 通过 `async_channel` 推送 `AppEvent`；启动时用 `Task::run` 读取，按 16ms 批处理为 `RuntimeBatch`，交给 `gfs-state` 的 `apply_events`。
- 视图由 `App` 直接构建；筛选、排序、表格行缓存与检查/同步流程由 `gfs-state` 维护，滚动帧不重建。
- 表格的滚动偏移、滚轮滑行、悬停、列宽拖拽、列排序预览保存在 widget 的 Tree state；只有需要持久化或跨视图的交互才回到 `App`。
- 窗口大小/位置通过 `window::events()` 更新，400ms 防抖后写回设置；关闭前同步保存。

## 关键取舍

- 表格与分段控件自绘：iced 内置表格不具备固定列、列宽拖拽、列重排与虚拟化，自绘可同时保证性能与 1:1 尺寸。
- 图标动效用自定义 widget 实现：悬浮时由自身请求重绘，不触发应用视图重建。
- 页面入场用调色板向窗口背景混合近似整层不透明度；避免引入渲染到纹理的额外开销。
- 窗口边缘缩放使用透明命中条 + `window::drag_resize`，与系统命中区域行为一致。
- 不启用 Mica：GPUI 通过自有的 DirectComposition 合成透明窗口，而 iced/wgpu 的 HWND surface 仅有 `Opaque` alpha 模式，透明根容器会被合成到黑色（浅色模式下整窗发黑、卡片发灰）。因此 iced 端始终绘制不透明 `window-bg`，半透明 `layer` 令牌在其上叠加，实测与 GPUI Mica 背景的像素颜色一致。
- 系统主题通过注册表同步读取初值，`iced::system::theme_changes()` 跟随后续变化。
