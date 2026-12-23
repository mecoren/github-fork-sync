# 设计文档：Blood 桌面端（探索 / 可行性）

> 配套文档：`prd/desktop-blood/requirements.md`。  
> 状态：方案设计 + 本机可行性验证记录，**未实现应用代码**；待用户确认后再进入 PoC / 实现。

## 1. 背景与结论先行

Blood（`anomalyco/blood`）是一门 2026 年出现的系统语言，`v0.0.19` 仍是 pre-alpha，自带：

- 所有权/线性类型、能力（capabilities）与 `needs` 服务注入、显式错误集 `fails`、包级可见性；
- 编译为 LLVM IR（可交叉发射），通过 C 工具链生成原生可执行文件；
- 第一方包：`pkg/ui`（保留式原生 GPU UI）、`pkg/tui`、`pkg/http`、`pkg/tls`、
  `pkg/json`、`pkg/verify`、`pkg/diff` 等；
- CLI：`blood new` / `check` / `test` / `build` / `run` / `pkg` / `fmt`。

经过对源码、文档和本机实测的调研，结论是：

1. **推荐方案 A（Blood UI + `gfs-ffi` C ABI）**：`apps/desktop-blood` 用 Blood + `pkg/ui`
   写界面，业务状态/网络/TLS/Token 加密/后台运行时全部复用 Rust `crates/gfs-*`，经
   `crates/gfs-ffi` 的 C ABI 以 JSON 调用（与 `apps/mobile-rn` 完全同一桥接面）。
2. **否决方案 B（纯 Blood 重写后端）**：`pkg/http`/`pkg/tls` 官方声明未审计、禁止用于生产；
   且与仓库「逻辑统一下沉 `crates/gfs-*`，各端只做展示与交互适配」的强制约定冲突。
3. **Windows 冷启动可复现但很重**：v0.0.19 无 Windows 预编译包。需要 Linux seed 发射
   Windows IR（约 2m38s、峰值内存约 9.5 GB）→ Windows Clang 21 + lld-link 编译 279 个
   shard → 自举出 `blood.exe`。4 GB 默认 WSL 无法完成（本机临时上调 WSL 内存后完成）。
4. **UI 能力足够但并非 GPUI 1:1**：`pkg/ui` 是真正的保留式原生 UI（Win32 + D3D12 +
   DirectWrite + IMM32 + UIA），支持虚拟列表、文本输入、主题、动画、无头渲染与
   `ui.FakeShell` 测试；但 Windows 端使用标准标题栏、无 glass/frost、不投递右键/中键事件，
   且没有现成的数据网格与密码输入框。能实现「功能对等 + Windows 平台化视觉」，不能承诺
   逐像素对齐 GPUI。

## 2. 架构

### 2.1 总体结构

```
┌──────────────────────────── apps/desktop-blood（Blood 包） ────────────────────────────┐
│  package.blood（依赖 ui、ui.app；allow_ffi）                                          │
│  src/main.blood        解析 CLI 参数、创建 gfs_app、启动 ui.app.run / 无头模式         │
│  src/bridge.blood       extern service 声明 gfs_app_*，JSON 编解码、效果分发            │
│  src/state.blood        Blood 侧视图模型（快照 DTO → 行/页/菜单/弹层渲染数据）         │
│  src/theme.blood        读取 GPUI theme.json 色彩语义（亮/暗）                          │
│  src/ui/*.blood         shell、repos、tokens、settings、table、dialogs、toasts         │
│  tests/*.blood          ui.FakeShell 无头测试 + bridge 冒烟测试                        │
└───────────────────────────────────────┬────────────────────────────────────────────────┘
                                        │ C ABI（JSON，UTF-8）
┌───────────────────────────────────────▼────────────────────────────────────────────────┐
│  crates/gfs-ffi（cdylib: gfs_ffi.dll）已存在，不改或仅增透传方法                         │
│  gfs_app_create / gfs_app_initial / gfs_app_call / gfs_app_meta / gfs_app_rows / ...    │
│  crates/gfs-state / gfs-model / gfs-settings / gfs-vault / gfs-runtime / gfs-fixture    │
│  crates/gfs-github / gfs-platform（Windows DPAPI、Win32 窗口等）                        │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

### 2.2 为什么不改 Rust 逻辑

- `crates/gfs-ffi/src/c_abi.rs` 已导出完整桌面操作集合：`meta`、`rows`、`table_revision`、
  `pump`、`take_effects`、`take_scroll_target`、`set_page`、`toggle_nav`、`set_theme`、
  `set_font_scale`、`set_concurrency`、`set_viewport_width`、`query_changed`、
  `clear_search`、`set_only_forks`、`set_filter`、`set_sort`、`load_repos`、`check_status`、
  `check_single`、`request_sync`、`sync_single`、`set_sync_selected`、`select_all_visible`、
  `toggle_details`、`begin_details_drag`、`drag_details`、`end_details_drag`、
  `reset_details_width`、`select_detail`、`show_detail`、`move_detail`、
  `select_detail_edge`、`copy_detail`、`toggle_repo_column`、`set_repo_auto_width`、
  `toggle_repo_full_width`、`reset_repo_columns`、`move_column`、`set_column_width`、
  `open_repo_header_menu`、`open_repo_row_menu`、`table_menu_hover`、`menu_click`、
  `close_table_menu`、`menu_back`、Token 全套命令、`confirm_dialog`、`close_dialog`、
  `handle_key`、`window_bounds`、`save_window_bounds`。
- `gfs-ffi` 的 `AppConfig`（JSON）已支持 `settings_path`、`vault_path`、`log_dir`、
  `vault_key`、`page`、`theme`、`fixture`、`viewport_width`；空 `vault_key` 且无
  `vault_path` 时走平台默认（Windows DPAPI），因此 Blood 端不传路径即可与 GPUI 共享
  `%APPDATA%\github-fork-sync\{settings.json,tokens.dat}` 与日志目录。

### 2.3 C ABI 调用约定与 Blood 绑定

`gfs-ffi` 导出为 `cdylib`（`gfs_ffi.dll`，并生成 `gfs_ffi.dll.lib` 导入库）。Blood 侧用
`extern service` 声明这些符号（`docs/guide/ffi.md` 的本地 FFI 约定；以下为 PoC 实测通过的写法）：

```blood
namespace blood_app;

pub extern service GfsFfi {
    fn gfs_app_version() -> std.ffi.CStr = "gfs_app_version";
    fn gfs_app_create(config_json: std.ffi.CStr) -> std.ffi.Ptr<u8> = "gfs_app_create";
    fn gfs_app_initial(app: std.ffi.Ptr<u8>) -> std.ffi.CStr = "gfs_app_initial";
    fn gfs_app_call(app: std.ffi.Ptr<u8>, method: std.ffi.CStr, args_json: std.ffi.CStr) -> std.ffi.CStr = "gfs_app_call";
    fn gfs_app_free_string(text: std.ffi.CStr) = "gfs_app_free_string";
    fn gfs_app_destroy(app: std.ffi.Ptr<u8>) = "gfs_app_destroy";
}
```

调用方必须 `provide { GfsFfi } { ... }`，C 字符串字面量用 `c"..."`，`std.ffi.CStr.to_str()`
拷贝为 Blood `str` 后再 `gfs_app_free_string` 释放；`std.json.Cursor`（零分配）用于解析返回
JSON。

清单侧 PoC 实测配置：

```blood
Package {
    name: "gfstest"
    ffi: Ffi {
        symbols: ["gfs_app_*"]
        windows: Link {
            libs: ["gfs_ffi"]
            lib_dirs: ["lib"]
        }
    }
}
```

- `lib_dirs` 必须是包内相对路径（绝对路径会被清单校验拒绝）；把
  `target/release/gfs_ffi.dll.lib` 复制/重命名为包内 `lib/gfs_ffi.lib` 即可被
  `libs: ["gfs_ffi"]` 找到，运行时把 `gfs_ffi.dll` 放到 exe 同目录。
- `gfs_app_initial` 返回 `{ok, version, pages, effects, meta, rows}` 顶层对象；
  `gfs_app_call` / `gfs_app_meta` / `gfs_app_rows` 返回 `{ok, data}`（失败为
  `{ok:false, error}`）。命令参数是 JSON 对象（如 `set_only_forks` 的
  `{"only_forks":false}`、`set_page` 的 `{"page":"settings"}`）。
- 每个输入事件：更新 Blood 本地 UI 模型 → 对需要的命令调用 `gfs_app_call` → 读取
  `take_effects` / `pump`（或按 tick 节流）→ 刷新快照与行缓存。

### 2.4 与 GPUI 的状态映射

| Blood 侧 | 来源 | 说明 |
|---|---|---|
| 快照 DTO | `gfs_app_initial` / `gfs_app_call("pump")` 返回 JSON | 与 RN 端同一套 camelCase DTO |
| 表格行 | `gfs_app_rows`（分页/窗口） | 虚拟列表只渲染可见行附近 |
| 效果队列 | `take_effects` → `open_url` / `copy_text` / Toast 等 | Blood 侧执行系统集成 |
| 交互命令 | `gfs_app_call(name, args)` | 不复制状态机分支，不在 Blood 写业务规则 |
| 窗口偏好 | `window_bounds` / `save_window_bounds` | 保存宽高；位置/最大化受 `pkg/ui` API 限制 |
| 演示模式 | `fixture: true` | 由 `gfs-fixture` 提供 500 行，Blood 不造数据 |

### 2.5 CLI 与启动参数

与 GPUI 对齐：`--theme <dark|light>`、`--fixture`、`--page <repos|tokens|settings>`、
`--opaque-window`（接受并忽略，Blood 端本就是系统窗口）。其余参数解析在 `main.blood`
完成并映射到 `AppConfig` JSON；额外提供 `--headless --frames N --out <png>` 走
`pkg/ui` 的 `ui.smoke`/无头抓帧路径用于自动化视觉核对（截图只写入 `.screenshots/`）。

## 3. UI 设计

### 3.1 窗口与壳层

- `ui.app.run("GitHub Fork Sync", 1180, 760, Model {}, draw, on)`，标准
  `WS_OVERLAPPEDWINDOW`；Windows 11 宿主启用 DWM Mica + 暗色标题栏；最小尺寸 980×640
  在 `Runner` 初始化后调用 `set_min_size` 或通过 `WindowSpec` 设置。
- 内容区：顶栏（标题/搜索/主题切换/窗口内操作）→ 侧栏（184px / 48px 折叠）→ 页面主体；
  不再绘制 GPUI 的 60px 透明自绘标题栏，搜索框与导航入口放入内容顶栏。
- 顶栏视觉使用 `theme.json` 的 `window-bg`/`surface`/`border`/`text` 语义色，去掉
  `glass`/`frost` 依赖，改为不透明表面 + 1px 描边 + 阴影。

### 3.2 仓库页

- **布局**：页头/指标带/工具栏固定，表格与详情栏左右分栏（详情栏 348px，可拖拽 260–560，
  双击恢复）；侧栏折叠不改变表格基准宽度，只把 `viewport_width` 同步给 `gfs-ffi`。
- **表格实现**：
  - 用 `v.list`（`virtual-list`）实现 500 行虚拟滚动；固定列（复选框/图标/名称）与可横滚
    列分开渲染，行高固定 52px 左右，选中行绘制 3px 左条 + 选中底色。
  - 表头为自绘行：列宽来自快照，拖拽分隔条调用 `set_column_width`，双击调用
    `set_repo_auto_width`；列换位用插入线反馈并调用 `move_column`；表头/行更多按钮打开
    菜单（`open_repo_header_menu`/`open_repo_row_menu`），菜单渲染用 `ui.kit` 或自绘浮层。
  - 横向滚动由 `scroll` 视图或 `on_input` 指针事件驱动；列宽/顺序/可见性全部由
    `gfs-state` 决定，Blood 端不保存独立副本。
- **交互**：行点击选中并 `select_detail`，双击/按钮 `show_detail`；工具栏按钮对应
  `set_only_forks`/`set_filter`/`check_status`/`request_sync`/`toggle_details`；
  全选 `select_all_visible`；排序点击 `set_sort`；搜索输入 `query_changed`/`clear_search`。
- **忙碌/空态**：由快照字段驱动禁用态与骨架/空态；检查/同步进度经 `pump` 轮询与
  `take_effects` Toast 展示。

### 3.3 令牌页

- 表单（名称 + 令牌值 + 显示切换 + 保存/取消）用 `ui.TextField`；`FieldSpec` 无密码模式时，
  用受控显示：`show_token` 为 false 时渲染 `•` 占位文本并拦截真实输入，内部仍保留真实值
  （PoC 以最小示例验证焦点/IME/选择行为；若体验不可接受，再评估给 `pkg/ui` 增加
  `FieldSpec.masked` 最小补丁）。
- 列表/当前标记/设为当前/编辑/删除确认对应 `activate_token`、`toggle_reveal_token`、
  `edit_token`、`open_delete_token`、`delete_token` 等命令；删除确认复用统一确认对话框。

### 3.4 设置页

- 外观（系统/亮/暗）、字号（100/110/125）、并发（2/4/8）三段式分段控件，调用
  `set_theme`/`set_font_scale`/`set_concurrency`；关于区显示 `gfs_app_version()`、
  `Rust + Blood` 与 GitHub API 文档链接（`OpenUrl` 效果）。

### 3.5 弹层、菜单与 Toast

- 菜单/对话框/Toast 用同一覆盖层宿主；覆盖层根 `pointer_events(BoxNone)` 避免吞掉外壳
  点击，内容卡片再启用指针事件（借鉴 `apps/multi-nsh` 的覆盖层经验）。
- 关闭顺序与 GPUI 一致：Token 菜单 → 表菜单 → 对话框 → 清空搜索。`Escape` 与
  `Shift+F10`/菜单键由统一输入分发处理。

### 3.6 主题与动效

- 从 `apps/desktop-gpui/resources/theme.json` 派生的亮/暗语义表直接放进 Blood
  `src/theme.blood`（避免 Blood 运行时读 JSON 解析主题；Blood 标准库已有 `std.json`
  （`@derive(std.Json)` 与 `Cursor`），后续可改为读取同一文件避免双份漂移）。
- 入选/悬停/按下/展开/Toast 使用 `ui` 的 `spring`/过渡；系统减少动态效果时降级为即时变化。

## 4. Windows 工具链设计

### 4.1 为什么需要冷启动

`v0.0.19` 发布页只有 Linux x86_64 / Linux arm64 / macOS arm64 三个预编译包，无 Windows
包；`.github/workflows/windows.yml` 的 B0/B1 流程在没有已发布 seed 时跳过，只能 cold
bootstrap。官方路径：

1. 在 Linux（本机 WSL2 Ubuntu 24.04）用官方 Linux seed 对源码 workspace 执行
   `blood --db ... build --emit-ir --target x86_64-pc-windows-msvc blood.drive.main -o <dir>`，
   得到 279 个 `.ll` shard + `MANIFEST.txt` + `bootstrap.ps1`；
2. 把 IR 目录拷到 Windows，在 VS 2022 x64 环境下用 Clang 21（本机使用 Android NDK 29
   自带 clang.exe）+ `lld-link.exe` 按 `MANIFEST.txt` 的 `cflags` 编译每个 `.ll`，
   链接 `kernel32 synchronization bcrypt ws2_32 legacy_stdio_definitions msvcrt ucrt vcruntime`；
3. 得到 `blood0.exe`（首版 Windows 编译器），再用它构建 Windows 标准库 store 与自身，
   得到可用的 `blood.exe`。

### 4.2 本机实测记录（2026-12-23）

| 步骤 | 命令/环境 | 结果 |
|---|---|---|
| Linux seed 验证 | `blood-0.0.19-linux-x86_64.tar.gz`（SHA256 与官方 `SHA256SUMS.txt` 一致） | `blood 0.0.19 (#5e13f0cd, store vintage #c0ae8ad1)`；`blood new hello` → test/build/run 通过 |
| IR 发射 | WSL Ubuntu 24.04，8 vCPU / 10 GB RAM（临时上调，原 2 vCPU / 4 GB 在峰值 ~3.5–4 GB 时被 OOM/卡住） | 2m38s，279 shards，输出 912 MB，WSL 内 RSS 峰值约 9.5 GB |
| 首版编译器 `blood0.exe` | VS 2022 Community MSVC 14.44 + SDK 10.0.26100；Android NDK 29 clang 21.0.0 + `lld-link.exe` 21.0.0；`-fms-runtime-lib=dll`；按 `MANIFEST.txt` cflags 编译 279 个 `.ll` | 编译 135.1s + 链接 1.2s → `blood0.exe`（44,419,072 字节，`blood 0.0.19 (#e96ba0f8)`） |
| 自举 stage1 | 最小 bootstrap workspace（`std`、`compiler`、`pkg/{binfmt,core,diff,verify}`）中 `blood0 build blood.drive.main --target x86_64-pc-windows-msvc`（`BLOOD_STD_STORE=0 BLOOD_OBJ_CACHE=0`） | 826.1s（约 13.8 分钟）→ `stage1/blood.exe`（46,448,128 字节，`blood 0.0.19 (#ae5c645f)`） |
| 密封 std-store | `stage1 blood build --std-store <dir>` | 17.9s；363 个 std 源文件封入 K2 sysroot；28 文件 / 152.9 MB；含 `sysroot.k2`、无 `.pdb` |
| 布局与 hello | `blood-dist/{bin/blood.exe, share/blood/std-store}`（不设 `BLOOD_STD_STORE`） | `blood new hello` → `blood test`（1 passed）→ `blood build hello.main -o hello.exe` → 运行输出 `hello from hello` |
| Blood ↔ `gfs-ffi` C ABI | `gfstest` 包：`extern service` + `lib/gfs_ffi.lib`；`gfs_ffi.dll` 放 exe 同目录；fixture 隔离路径 | `blood check` / `blood build` 通过；运行：`version=0.2.0`，`repoCount=500`，默认仅 Fork 视图 416 行，`set_only_forks(false)` 后 500 行，`set_page("settings")` 后 `meta.page=settings`，释放/销毁正常；单次约 0.18–0.29s |
| `pkg/ui` 原生 C 宿主 | 用 NDK clang + `stdatomic.h` shim + `lld-link` 编译 `pkg/ui/win/{d3d12_win,text_win,smoke_win}.c`，运行 `--headless-render --both --frames 60` | WARP 与 HW 全部通过（6 PSO、DirectWrite 中文字体、奇数宽 257×193 回读、设备移除恢复、句柄零泄漏）；文本测试帧均耗 743µs (WARP) / 596µs (HW)；生成 PNG 49 KB |
| Blood `pkg/ui` 窗口 | 临时 `apps/bloodprobe`（`ui` + `ui.app`）：`blood check` → `blood build bloodprobe.main` → 启动 | check 143.2s（冷 store）、build 127.7s；真实窗口打开，标题 `Blood UI probe`、响应正常、工作集 83.9 MB，关闭退出码 0 |
| Blood `pkg/ui` 无头渲染 | `blood build ui.smoke.main`；`ui-smoke.exe --headless-render out.png --frames 20`；`ui-smoke.exe --frames 20`（真实窗口） | build 101.3s；无头渲染退出 0，1.19s，PNG 106,518 字节（640×400@2x，19 paint / 3 rebuild，GPU 提交 p50 70µs、p99/max 443µs）；真实窗口 20 帧退出 0（743ms） |
| `ui.FakeShell` 无头测试 | `blood test pkg/ui/on_click_tests.blood`；`apps/bloodprobe` 的 500 行 `VList` 回归测试 | `on_click_tests`：1 passed（225.9s，含冷编译）；500 行 `VList`：1 passed（286.9s，含测试重新编译），首屏及跳转至第 250 行后都只实例化 ≤20 行、总声明节点 ≤32 |

环境要求补充：

- WSL 冷启动需要 ≥ 10 GB 内存（`.wslconfig` 临时调整，完成后恢复用户原配置）；
- Windows 侧需要 VS 2022 C++ 工具链 + Windows SDK、Clang ≥ 16（`-fms-runtime-lib=dll`）
  与 `lld-link.exe`；不要求 `LLVM-C.dll`（Clang 子进程路径可用）；
- 本机用 Android NDK 29 自带 Clang 21 作替代，因其 Windows 宿主自带的 `stdatomic.h`
  在 MSVC target 下会 `#include <sys/cdefs.h>`（NDK 未提供），故 PoC 用一个最小
  `stdatomic.h` shim（`-isystem` 注入）与包装脚本绕过；这不是 Blood 本身的要求，正式
  LLVM 21.1.8 Windows 发行包自带完整头文件时无需该 shim。脚本应优先探测 `clang.exe` 与
  `lld-link.exe`，缺失时给出明确提示；
- 仓库脚本 `scripts/bootstrap-blood.ps1`（实现阶段新增）负责：检查/校验源码与 IR、
  临时设置环境、编译 shard、链接、自举、输出 `blood.exe` 到本地忽略目录；不清除用户
  WSL 配置，检测到内存不足时提示而非静默改配置。

### 4.2.1 PoC 验收汇总（需求 §7.1）

| 验收项 | 结论 | 证据 / 备注 |
|---|---|---|
| 1. Windows 冷启动出 `blood.exe`（0.0.19），`blood new/check/test/build` 可运行 | **通过** | 见上表；`blood.exe --version` 输出 0.0.19；hello 测试/构建/运行通过。剩余：未跑官方 B2/B3 固定点校验（需再自举 2 轮，每轮约 14 分钟），未验证干净机器一键脚本 |
| 2. Blood 调 `gfs_app_version`/`create`/`initial`，释放字符串、销毁实例，fixture 读数 | **通过** | `version=0.2.0`；`repoCount=500`；默认视图 416 行，关闭 onlyForks 后 500 行；`set_page` 后 `meta.page=settings`；全部返回串均经 `gfs_app_free_string` |
| 3. 最小 `pkg/ui` 程序在 Windows 编译、打开窗口/无头渲染 | **通过** | `bloodprobe.exe` 真实窗口打开/关闭退出 0；`ui-smoke.exe --headless-render` 生成 PNG，GPU 帧提交 p50 70µs；`--frames 20` 真实窗口通过 |
| 4. `ui.FakeShell` 无头测试通过；记录耗时/峰值内存 | **通过** | `on_click_tests.blood` 1 passed（225.9s）；500 行 `VList` FakeShell 测试 1 passed（286.9s），验证只实例化可见行窗口；IR 发射 WSL RSS 峰值约 9.5 GB；各阶段耗时见上表 |

PoC 结论：**需求 §7.1 的四项门槛全部通过，可以进入 M0 收尾 / M1 实现**（仍需用户确认
§11 决策）。仍未验证、留待 M0/M1 的项：真实 GPU 下 500 行表格滚动帧时间与列拖拽手感、
`TextField` 中文 IME 与遮蔽输入、Win32 FFI 剪贴板/打开浏览器、默认路径 DPAPI 与 GPUI
共享数据（PoC 用隔离路径避免触碰真实用户数据）、独立项目 `.Path` 依赖 `pkg fetch`
（PoC 在源码 workspace 内解析 `ui`/`ui.app`）。

### 4.3 构建与产物

- 应用目录 `apps/desktop-blood/`：`package.blood`、`src/`、`resources/`（主题表/图标）、
  `scripts/build.ps1`、`scripts/run.ps1`、`tests/`。
- 构建输出放 `apps/desktop-blood/target/` 或仓库 `/.tmp/`（不跟踪二进制）；发布构建输出
  `github-fork-sync-blood.exe` + `gfs_ffi.dll` + 必要资源。
- 根 `README.md` 更新：应用一览增加一行（Blood / `apps/desktop-blood` /
  `github-fork-sync-blood` / `github-fork-sync-blood.exe`），框架一览增加 Blood；补充
  Blood 工具链前置与启动/检查/构建命令，并注明「需先构建 `gfs-ffi` DLL，Windows 无官方
  预编译 Blood，首次构建需按脚本冷启动」。

## 5. `pkg/ui` 映射与能力缺口

| GPUI 能力 | `pkg/ui` 对应 | 缺口/处理 |
|---|---|---|
| `gpui::Application` / 窗口事件循环 | `ui.app.run` / `Runner` + `WindowSpec` | 标准标题栏；无位置/最大化读取 API |
| 自绘 60px 标题栏 + Snap Layouts | 原生标题栏 | 差异，内容顶栏替代；Snap Layouts 由系统提供 |
| `div`/flex/Grid/绝对定位 | `v` 视图树、`Style`、`Box`、`scroll` | 需按 `pkg/ui` 模型重写布局，不照搬 GPUI |
| Mica/透明/模糊 | DWM Mica；`Style.glass`/`frost` 仅 macOS | Windows 上用不透明表面 + Mica |
| `uniform_list`/`List` | `v.list`（`virtual-list`） | `v.list` 忽略 `Box.gap`，需内边距/间隔自处理 |
| 表格自定义列/拖拽 | 自绘表头 + `on_input` 指针事件 + `scroll` | 无现成 Grid；工作量最大 |
| 文本输入/IME | `ui.TextField` / `field` + IMM32 | 无密码模式、无右键菜单 |
| 按钮/开关/复选框/下拉/菜单/对话框/Toast | `ui.kit` 组件 + 自绘弹层 | 右键不投递，菜单需显式触发 |
| 快捷键 | `on` 快捷键表（修饰键精确匹配；Windows Ctrl→`cmd`，Win→`ctrl`） | 与 GPUI 键位语义需映射测试 |
| 剪贴板写入 | 宿主 `host_clipboard_write` 未直接暴露 | 通过 Win32 FFI（`OpenClipboard`/`SetClipboardData`）或上游 API |
| 打开 URL | `ui.desktop`（Windows 能力有限） | 用 Win32 `ShellExecuteW` FFI 兜底 |
| 动画/弹簧 | `spring`、视图动画 | 基本对齐 |
| 自定义绘制 | `ui.canvas`（256 strokes/128 tris 上限，超出用 `v.tris`） | 图表/指示条可用 |
| 截图/无头测试 | `ui.FakeShell`、`ui.smoke --headless-render out.png --frames N` | 已实测通过：无头 D3D12 回读 PNG、WARP/HW 冒烟、FakeShell 测试均正常 |
| 辅助功能 | UIA 已接入宿主 | 需按控件用 `ui` 的 a11y 属性标注 |
| 右键/中键 | Win32 宿主只投递左键 | 显式「更多」按钮 + 键盘菜单键；宿主测试确认右/中键不激活按钮 |

## 6. 备选方案

| 方案 | 说明 | 结论 |
|---|---|---|
| **A. Blood UI + `gfs-ffi` C ABI（推荐）** | `apps/desktop-blood` 只做 UI 与系统集成，状态/网络/加密全复用 Rust | 推荐；与 RN 端同构，风险集中在 `pkg/ui` 与工具链 |
| B. 纯 Blood 重写后端 | 用 `pkg/http`/`pkg/tls` 重新实现 GitHub 客户端、状态机、Vault | 否决：TLS/加密未审计禁止生产、与 AGENTS.md 冲突、重复实现 |
| C. Blood TUI/CLI | 用 `pkg/tui` 做终端界面，仍走 `gfs-ffi` | 可作为低成本演示/降级，但不是桌面端对等，不满足目标 |
| D. 只做探索报告不写应用 | 记录可行性与门槛 | 若用户仅想了解，可选；见待确认决策 |

## 7. 里程碑（待确认后执行）

| 阶段 | 内容 | 出口条件 |
|---|---|---|
| M0 PoC | 冷启动脚本 + `hello`/`blood test`；最小 Blood 调 `gfs_ffi.dll` 取 `version`/`initial`/500 行 fixture；最小 `pkg/ui` 窗口/无头渲染；剪贴板/遮蔽输入/DLL 链接方式验证 | 需求 §7.1 全部通过；否则停止并提交探索报告 |
| M1 壳层与主题 | `apps/desktop-blood` 骨架、桥接层（命令/效果/快照）、主题、标准标题栏布局、侧栏/三页路由、CLI 参数 | `blood check`/`blood test` 通过；`--fixture` 可启动 |
| M2 仓库页 | 虚拟表格、筛选/排序/选择、列宽/列换位/显隐、详情栏、检查/同步/Toast/确认 | 功能对等清单通过；无 Blood 侧业务规则 |
| M3 令牌与设置 | Token CRUD/掩码/确认/与 GPUI 共享存储；设置页全部项目 | 与 GPUI 交替启动验证 settings/tokens 共享 |
| M4 键盘/菜单/收尾 | 全快捷键、菜单键/Shift+F10、剪贴板、打开 URL、窗口尺寸持久化、a11y | 视觉/交互差异清单归档；`/.screenshots/` 截图核对 |
| M5 文档与验收 | README 更新、脚本、已知差异、回归测试 | 按 AGENTS.md 提交前验证；`cargo fmt/clippy/test/build` 不受影响 |

## 8. 测试与验证策略

- **Blood 侧单元/无头测试**：`blood test` + `ui.FakeShell` 驱动快照渲染、点击事件、菜单/
  对话框状态、桥接 JSON 编解码；不依赖 GPU。
- **桥接契约测试**：用同一组 JSON 请求分别对 Rust 单测与 Blood 测试断言；新增桥接方法
  必须双端覆盖。
- **界面验证**：`--fixture` 下 `ui.smoke --headless-render` 截图输出到 `/.screenshots/`，
  覆盖亮/暗主题、1180×760 与 980×640、仓库页/令牌页/设置页/详情栏/菜单/对话框。
- **与 GPUI 对照**：同机同 DPI 启动两侧，核对快照字段、操作效果、共享配置；记录视觉差异。
- **性能**：记录冷启动、窗口首帧、500 行滚动帧时间、CPU/内存；作为是否继续投入的门槛。
- **仓库回归**：不改变 Cargo workspace 与默认成员，提交前跑 `cargo fmt --check`、
  `cargo clippy --workspace --all-targets`、`cargo test --workspace`、`cargo build --release`。

## 9. 风险与缓解

- **Blood pre-alpha**：固定 `v0.0.19` tag 与校验和，依赖集中在 `bridge.blood`/`theme.blood`；
  升级需重跑 PoC 与视觉矩阵。
- **Windows 宿主实验性**：`pkg/ui` Windows 路径近期未随 store 重写重测；PoC 第一步即验证
  编译/运行/无头渲染；若不可用且补丁成本高，按停止条件退出。
- **表格自绘工作量大**：先用 `v.list` + 固定列 + 指针事件做最小可滚动/可选中的原型，
  验证虚拟滚动性能与拖拽列宽体验后再扩展列换位/菜单。
- **C ABI DLL 打包**：`gfs_ffi.dll` 置于 exe 同目录；脚本统一构建 Rust DLL（
  `cargo build --release -p gfs-ffi`）并复制；需确认默认特性下 `gfs-ffi` 的 Windows 导出
  与导入库名称，以及 Blood 清单的链接配置方式。
- **工具链门槛**：冷启动依赖 WSL/Linux 与较大内存；文档须诚实标注，不在 CI/普通用户处
  假装一键可用；脚本只做检测与明确报错。
- **右键/标题栏差异**：在 README 与应用内提示；如果用户要求严格对齐，需要修改
  `pkg/ui/win/shell_win.c`（投递右键、自绘标题栏）或推动上游，成本另评估。

## 10. 待验证清单（PoC 要回答的问题）

1. Windows `blood0.exe` 自举后能否正常执行 `blood new/check/test/build` 与 `pkg fetch`
   （`.Blood` 依赖 `ui`/`ui.app` 如何解析、是否需要离线 vendor 或 `BLOOD_PKG_OFFICIAL_REPO`）。
   **已答一半**：`new/check/test/build` 与 std-store 通过；`ui`/`ui.app` 在 Blood 源码
   workspace 内经 workspace 成员解析并通过 `blood check/build/test`。独立项目（不在
   Blood 源码 workspace 内）的 `ui` 依赖与 `pkg fetch` 尚未验证，M0 需实测并记录离线
   vendor / `package.lock` 方案。
2. Blood 如何链接本地 C 静态/动态库（`gfs_ffi.lib`）与调用 `extern service`；字符串指针
   与 UTF-8 编解码细节；回调/线程模型是否与 `pkg/ui` 事件循环兼容。**已答前半**：清单
   `ffi.symbols` + `windows.Link { libs, lib_dirs(包内相对) }`，`extern service` 用
   `std.ffi.CStr`/`Ptr<u8>`，`gs_app_*` 调用/释放/销毁及 `std.json.Cursor` 解析均通过。
   **待验**：`gfs-ffi` 后台 runtime 的线程/回调（`gfs_app_pump`、`take_effects` 定时轮询）
   在 `ui.app` 事件循环内的整合。
3. `pkg/ui` 最小应用在 Windows 上能否编译、打开标准窗口、响应输入、无头渲染一帧；
   `ui.FakeShell` 测试是否可在 Windows 通过。**已答**：均可（见 §4.2）；自动化鼠标/键盘
   输入与真实 500 行 GPU 帧时间待在 M1/M2 实测。
4. `v.list` 500 行滚动性能、`on_input` 指针拖动列宽、`TextField` 中文 IME 与遮蔽方案。
   **部分已答**：FakeShell 500 行 `VList` 正确性/节点有界性测试通过（首屏与跳转第 250 行均
   只实例化 ≤20 行，见 §4.2.1）；真实 D3D12 下 500 行滚动帧时间（参考 smoke 场景 GPU 提交
   p50 70µs）、列宽拖拽手感、IME/遮蔽仍需在 M0/M1 原型中测量。
5. Win32 FFI 写剪贴板/打开浏览器的可行方式（Blood 本地 FFI 声明 Win32 符号或调用
   `ui.desktop` 已有能力）。**未测**：同清单 `ffi` 机制应可调用
   `OpenClipboard`/`SetClipboardData`/`ShellExecuteW`，M0 做最小验证。
6. `gfs_ffi.dll` 与 Blood exe 的分离部署、与 GPUI 的 DPAPI/settings 共享验证。**已答一半**：
   分离部署（exe 同目录 `gfs_ffi.dll`）通过；与 GPUI 共享默认路径/DPAPI 未在 PoC 触碰
   （使用隔离路径避免污染用户数据），M1 验收时用临时 `APPDATA`/`LOCALAPPDATA` 或专用
   测试目录验证。

## 11. 待确认决策（同 requirements §9）

1. 是否按方案 A 立项 `apps/desktop-blood`？
2. 先 PoC 验收再全量，还是一次性推进？
3. 接受标准 Windows 标题栏 + 不透明卡片 + DWM Mica 的平台化视觉，还是要求自绘无边框/
   逐像素 GPUI？
4. 是否允许新增 Blood 冷启动/构建脚本与 README 环境要求？
