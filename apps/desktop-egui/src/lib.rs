// egui 0.38 将 `Id::new` 标记为 deprecated，但 `IdSalt` 迁移会牵动大量
// 组件 ID；本应用暂时保留现有写法，避免在大规模 UI 实现期引入额外风险。
#![allow(deprecated)]

pub mod app;
pub mod bench;
pub mod fonts;
pub mod icons;
pub mod platform;
pub mod theme;
pub mod ui;
pub mod ui_state;

pub use gfs_app_core::{icon_name, state, state_table};

use std::sync::Arc;

use eframe::egui;
use gfs_runtime::AppRuntime;
use gfs_settings::{SettingsStore, ThemePref};
use gfs_vault::VaultStore;

use app::ForkSyncEguiApp;

pub fn run() -> anyhow::Result<()> {
    let started = std::time::Instant::now();
    let _ = gfs_settings::logger::init();
    let (settings_store, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let args: Vec<String> = std::env::args().collect();
    let mut theme_preference = settings_store.value.theme;
    if let Some(index) = args.iter().position(|arg| arg == "--theme")
        && let Some(value) = args.get(index + 1)
    {
        theme_preference = match value.as_str() {
            "dark" => ThemePref::Dark,
            "light" => ThemePref::Light,
            _ => theme_preference,
        };
    }
    // gfs-platform 已处理 --opaque-window；与 GPUI 使用同一套判断。
    let mica_requested = gfs_platform::supports_mica();
    // 远程桌面/无独显环境下 wgpu 的软件适配器会占用数百 MB；默认使用
    // OpenGL（glow）渲染器，保留 --wgpu 供对比与问题排查。
    let use_wgpu = args.iter().any(|arg| arg == "--wgpu");
    platform::set_app_user_model_id();

    let saved_bounds = settings_store.value.window;
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180., 760.])
        .with_min_inner_size([980., 640.])
        .with_decorations(false)
        .with_resizable(true)
        // GPUI 的窗口表面在 DWM 合成下呈现为不透明主题底色；这里保持一致的
        // 不透明表面，避免 OpenGL 透明表面退化成系统边框灰。
        .with_transparent(false)
        .with_title("GitHub Fork 同步")
        .with_app_id("github-fork-sync-egui");
    if let Some(saved) = &saved_bounds {
        // 始终先写入窗口化 bounds，再按需最大化；这样从最大化还原时
        // Windows 能回到上次的窗口尺寸与位置，也不会用整屏尺寸创建窗口。
        viewport = viewport
            .with_position([saved.x, saved.y])
            .with_inner_size([saved.width, saved.height]);
        if saved.maximized {
            viewport = viewport.with_maximized(true);
        }
    }
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: if use_wgpu {
            eframe::Renderer::Wgpu
        } else {
            eframe::Renderer::Glow
        },
        centered: saved_bounds.is_none(),
        persist_window: false,
        run_and_return: true,
        ..Default::default()
    };

    let (runtime, rx) = AppRuntime::new()?;
    let font_scale = settings_store.value.font_scale;
    let result = eframe::run_native(
        "GitHub Fork 同步",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ForkSyncEguiApp::new(
                cc,
                settings_store,
                vault,
                VaultStore::new(),
                runtime,
                rx,
                theme_preference,
                mica_requested,
                font_scale,
                settings_warning,
                vault_warning,
                started,
            )))
        }),
    );
    result.map_err(|error| anyhow::anyhow!(error.to_string()))
}

fn window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../resources/app.ico");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Ico).ok()?;
    let image = image.to_rgba8();
    Some(egui::IconData {
        rgba: image.as_raw().clone(),
        width: image.width(),
        height: image.height(),
    })
}
