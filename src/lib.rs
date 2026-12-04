use gpui_kit::component::{ThemeMode, TitleBar, table::TableState};
use gpui_kit::*;

pub mod app;
pub mod fixture;
pub mod format;
pub mod github;
pub mod logger;
pub mod model;
pub mod platform;
pub mod runtime;
pub mod settings;
pub mod theme;
pub mod ui;
pub mod vault;

use app::{ForkSyncApp, resolve_theme, table_name_width};
use runtime::AppRuntime;
use settings::SettingsStore;
use ui::repo_table::RepoDelegate;

pub fn run() -> anyhow::Result<()> {
    let _ = logger::init();
    let (settings_store, settings_warning) = SettingsStore::load();
    let mut theme_preference = settings_store.value.theme;
    let args: Vec<String> = std::env::args().collect();
    if let Some(index) = args.iter().position(|arg| arg == "--theme")
        && let Some(value) = args.get(index + 1)
    {
        theme_preference = match value.as_str() {
            "dark" => settings::ThemePref::Dark,
            "light" => settings::ThemePref::Light,
            _ => theme_preference,
        };
    }
    let font_scale = settings_store.value.font_scale;
    let saved_bounds = settings_store.value.window.as_ref().map(|saved| {
        let bounds = Bounds::new(
            point(px(saved.x), px(saved.y)),
            size(px(saved.width), px(saved.height)),
        );
        if saved.maximized {
            WindowBounds::Maximized(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        }
    });
    theme::set_font_scale(font_scale);
    let (app_runtime, event_rx) = AppRuntime::new()?;

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::install_surface(cx);
            let mica = platform::supports_mica();
            let minimum = size(px(980.), px(640.));
            let opts = WindowOptions {
                window_bounds: Some(saved_bounds.unwrap_or_else(|| {
                    WindowBounds::centered(None, size(px(1180.), px(760.)), cx)
                })),
                focus: true,
                show: true,
                app_id: Some("github-fork-sync".into()),
                window_min_size: Some(minimum),
                inactive_frame_interval: None,
                window_background: if mica {
                    WindowBackgroundAppearance::MicaBackdrop
                } else {
                    WindowBackgroundAppearance::Opaque
                },
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(opts, cx, move |window, cx| {
                window.set_window_title("GitHub Fork 同步");
                let mode: ThemeMode = resolve_theme(theme_preference, window);
                theme::apply(mode, window, cx);
                let layout = settings_store.value.repo_table.clone();
                let app = cx
                    .new(|cx| ForkSyncApp::new(window, cx, settings_store, app_runtime, event_rx));
                let weak = app.downgrade();
                let data = app.read(cx).table_data();
                let name_width = {
                    let app_ref = app.read(cx);
                    table_name_width(window, app_ref)
                };
                let table = cx.new(|cx| {
                    TableState::new(
                        RepoDelegate::new(weak, data, layout, name_width),
                        window,
                        cx,
                    )
                    .row_selectable(false)
                    .col_movable(true)
                    .col_resizable(true)
                });
                app.update(cx, |app, cx| {
                    app.attach_table(table, cx);
                    app.refresh_table_layout(window, cx);
                });
                let fixture_mode = std::env::args().any(|arg| arg == "--fixture");
                if fixture_mode {
                    app.update(cx, |app, cx| app.install_fixture(cx));
                } else if app.read(cx).active_token().is_some() {
                    app.update(cx, |app, cx| app.load_repos(cx));
                }
                if let Some(warning) = settings_warning {
                    app.update(cx, |app, cx| {
                        app.push_toast(ui::toasts::ToastKind::Error, warning, cx)
                    });
                }
                app.update(cx, |_, cx| {
                    cx.observe_window_bounds(window, |app, window, cx| {
                        app.save_window_bounds(window, cx);
                    })
                    .detach();
                });
                let quit_app = app.downgrade();
                cx.on_app_quit(move |cx| {
                    let _ = quit_app.update(cx, |app, _| {
                        let _ = app.settings.save();
                    });
                    async {}
                })
                .detach();
                app
            })
            .expect("create native window");
        });
    Ok(())
}
