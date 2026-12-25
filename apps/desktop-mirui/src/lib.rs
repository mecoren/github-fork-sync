//! mirui 桌面端入口：窗口、字体、主题、状态模型与事件装配。

#![allow(unused_braces)]

pub mod app;
pub mod fonts;
pub mod icons;
pub mod platform;
pub mod theme;
pub mod ui;

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SettingsStore, ThemePref};
use gfs_state::ToastKind;
use gfs_vault::VaultStore;
use mirui::prelude::*;
use mirui::surface::wgpu_surface::WgpuSurface;
use mirui::surface::{VsyncSurfaceBuilder, WindowSurfaceBuilder};

use app::{MiruiApp, app_key, app_sync_system, app_tick};
use platform::WindowTracker;

struct Cli {
    page: Page,
    fixture: bool,
    theme: Option<ThemePref>,
}

fn parse_cli(default_page: Page) -> Cli {
    let args: Vec<String> = std::env::args().collect();
    let mut cli = Cli {
        page: default_page,
        fixture: false,
        theme: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--fixture" => cli.fixture = true,
            "--opaque-window" => {}
            "--theme" => {
                if let Some(value) = args.get(index + 1) {
                    cli.theme = match value.as_str() {
                        "dark" => Some(ThemePref::Dark),
                        "light" => Some(ThemePref::Light),
                        _ => cli.theme,
                    };
                    index += 1;
                }
            }
            "--page" => {
                if let Some(value) = args.get(index + 1) {
                    cli.page = match value.as_str() {
                        "tokens" => Page::Tokens,
                        "settings" => Page::Settings,
                        "repos" => Page::Repos,
                        _ => cli.page,
                    };
                    index += 1;
                }
            }
            _ => {}
        }
        index += 1;
    }
    cli
}

pub fn run() -> anyhow::Result<()> {
    let _ = gfs_settings::logger::init();
    let (settings, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let cli = parse_cli(settings.value.start_page);
    let saved = settings.value.window;
    let width = saved
        .map(|bounds| bounds.width.round().clamp(980.0, 16000.0) as u16)
        .unwrap_or(1180);
    let height = saved
        .map(|bounds| bounds.height.round().clamp(640.0, 16000.0) as u16)
        .unwrap_or(760);
    let (runtime, rx) = AppRuntime::new()?;
    let surface = WgpuSurface::builder()
        .title("GitHub Fork 同步")
        .size(width, height)
        .min_size(980, 640)
        .vsync(true)
        .build()?;
    let window = surface.state().map(|state| state.window.clone());
    if let (Some(saved), Some(window)) = (saved, window.as_ref()) {
        platform::restore_window(window, &saved);
    }
    let mut app = App::new(surface);
    fonts::install(&mut app);
    theme::install(&mut app);
    let system_dark = platform::system_dark();
    let dark = match cli.theme.unwrap_or(settings.value.theme) {
        ThemePref::Dark => true,
        ThemePref::Light => false,
        ThemePref::System => system_dark,
    };
    let skin_id = settings.value.skin.as_str().to_owned();
    theme::apply(&mut app, &skin_id, dark);
    app.world
        .insert_resource(WindowTracker::new(window.clone(), system_dark));
    let model = app
        .add_model(MiruiApp::new(
            settings,
            vault,
            VaultStore::new(),
            runtime,
            rx,
            cli.page,
            cli.fixture,
            cli.theme,
        ))
        .finish();
    if let Some(warning) = settings_warning {
        model.toast_error(warning);
    }
    if let Some(warning) = vault_warning {
        model.toast_error(warning);
    }
    app.with_widget(icons::glyph_view());
    let root = app.spawn_root().id();
    app.compose(root, ui::shell::app_view(model.clone()));
    app.on_event(Key::EVENT, app_key::callback(model.clone()));
    app.add_system(app_sync_system::system(model.clone()));
    app.add_timer(app_tick::timer(model.clone()));
    if cli.fixture {
        // fixture 在模型构造时已加载，首帧后把详情行滚动到可见位置。
        model.request_scroll_to_detail();
    }
    app.run();
    let _ = &app;
    Ok(())
}

/// 供测试与集成代码复用的图标映射冒烟检查。
pub fn icon_count() -> usize {
    gfs_state::Icon::ALL.len()
}

const _: fn(ToastKind) = |_| {};
