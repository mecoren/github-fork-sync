//! mirui 桌面端入口：窗口、字体、主题、状态模型与事件装配。

#![allow(unused_braces)]

pub mod app;
pub mod fonts;
pub mod icons;
pub mod platform;
pub mod theme;
pub mod ui;

use std::num::NonZeroU32;

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SettingsStore, ThemePref};
use gfs_state::ToastKind;
use gfs_vault::VaultStore;
use mirui::prelude::*;
use mirui::surface::wgpu_surface::WgpuSurface;
use mirui::surface::{VsyncSurfaceBuilder, WindowSurfaceBuilder};

use app::{MiruiApp, app_key, app_quit, app_sync_system, app_tick};
use platform::WindowTracker;

struct Cli {
    page: Page,
    fixture: bool,
    theme: Option<ThemePref>,
}

fn parse_cli_args(args: &[String], default_page: Page) -> Cli {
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

fn parse_cli(default_page: Page) -> Cli {
    let args: Vec<String> = std::env::args().collect();
    parse_cli_args(&args, default_page)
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
    let mut app = App::builder(surface)
        .config(AppConfig::desktop().event_capacity(event_capacity()))
        // WGPU 桌面事件循环固定 ControlFlow::Poll：不设上限时空闲 tick 空转占满单核，
        // 启用 mirui 帧率节拍后由内置休眠把空闲循环限制到 60Hz 以内。
        .max_fps(NonZeroU32::new(60).expect("60 is non-zero"))
        .build();
    if !platform::animations_enabled() {
        app.set_motion_policy(MotionPolicy::Reduced);
    }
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
    app.with_widget(ui::graphics::dot_number_view());
    app.with_widget(ui::graphics::dot_disc_view());
    app.with_widget(ui::graphics::air_backdrop_view());
    let root = app.spawn_root().id();
    app.compose(root, ui::shell::app_view(model.clone()));
    app.on_event(Key::EVENT, app_key::callback(model.clone()));
    app.on_event(Quit::EVENT, app_quit::callback(model.clone()));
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

/// 事件容量：提高文本输入的变更通知上限，避免快速键入/粘贴时丢失 `Changed`。
pub fn event_capacity() -> EventCapacity {
    EventCapacity::new()
        .notifications::<mirui::ui::clipboard::ClipboardFinished>(8)
        .notifications::<mirui::ui::widgets::text_editing::Changed>(64)
        .commands(
            CommandCapacity::new()
                .set_theme(1)
                .set::<mirui::ui::property::prop::Transform>(1)
                .insert::<mirui::ui::widgets::TextEditing>(1)
                .insert::<mirui::ui::widgets::TextInput>(1)
                .text_input(1),
        )
        .flush_limit(64)
}

/// 供测试与集成代码复用的图标映射冒烟检查。
pub fn icon_count() -> usize {
    gfs_state::Icon::ALL.len()
}

const _: fn(ToastKind) = |_| {};

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn cli_parses_page_theme_and_fixture() {
        let cli = parse_cli_args(
            &args(&["app", "--fixture", "--theme", "light", "--page", "tokens"]),
            Page::Settings,
        );
        assert!(cli.fixture);
        assert!(cli.theme == Some(ThemePref::Light));
        assert!(cli.page == Page::Tokens);
    }

    #[test]
    fn cli_keeps_defaults_for_unknown_or_missing_values() {
        let cli = parse_cli_args(
            &args(&[
                "app",
                "--theme",
                "sepia",
                "--page",
                "missing",
                "--opaque-window",
            ]),
            Page::Settings,
        );
        assert!(!cli.fixture);
        assert!(cli.theme.is_none());
        assert!(cli.page == Page::Settings);

        let cli = parse_cli_args(&args(&["app", "--page"]), Page::Repos);
        assert!(cli.page == Page::Repos);
    }
}
