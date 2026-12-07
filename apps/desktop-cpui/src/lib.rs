//! CPUI 桌面端入口：设置/Vault/Runtime/状态机初始化与窗口选项。

use std::time::Instant;

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SavedWindow, SettingsStore, ThemePref};
use gfs_state::AppState;
use gfs_vault::VaultStore;

pub mod app;
pub mod fonts;
pub mod icons;
pub mod platform;
pub mod scroll;
pub mod table;
pub mod table_paint;
pub mod theme;
pub mod ui;

use app::ForkSyncApp;

pub fn run() -> anyhow::Result<()> {
    let _ = gfs_settings::logger::init();
    let (mut settings, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let args: Vec<String> = std::env::args().collect();

    let mut theme_preference = settings.value.theme;
    if let Some(index) = args.iter().position(|arg| arg == "--theme")
        && let Some(value) = args.get(index + 1)
    {
        theme_preference = match value.as_str() {
            "dark" => ThemePref::Dark,
            "light" => ThemePref::Light,
            _ => theme_preference,
        };
    }
    settings.value.theme = theme_preference;

    let page = args
        .iter()
        .position(|arg| arg == "--page")
        .and_then(|index| args.get(index + 1))
        .map(|value| match value.as_str() {
            "tokens" => Page::Tokens,
            "settings" => Page::Settings,
            _ => Page::Repos,
        })
        .unwrap_or(settings.value.start_page);
    let saved = settings.value.window.clone();

    let (runtime, rx) = AppRuntime::new()?;
    let mut state = AppState::new(settings, vault, VaultStore::new(), runtime, rx, page);
    if state.fixture {
        state.install_fixture();
    } else if state.active_token().is_some() {
        state.load_repos();
    }
    if let Some(warning) = settings_warning {
        state.push_toast(gfs_state::ToastKind::Error, warning);
    }
    if let Some(warning) = vault_warning {
        state.push_toast(gfs_state::ToastKind::Error, warning);
    }

    let fonts = fonts::install();
    let font_set = fonts.set.clone();
    let scale = state.settings.value.font_scale;
    let mut options = cpui::Options::new("GitHub Fork 同步")
        .min_size(980, 640)
        .decorations(false)
        .app_id("github-fork-sync-cpui")
        .fonts(font_set)
        .themes(
            theme::cpui_theme(&theme::Palette::build(false), scale),
            theme::cpui_theme(&theme::Palette::build(true), scale),
        );
    match saved {
        Some(SavedWindow {
            x,
            y,
            width,
            height,
            ..
        }) => {
            options = options.position(x, y).size(width, height);
        }
        None => {
            let (width, height) = (1180.0, 760.0);
            let (x, y) = platform::centered_position(width, height);
            options = options.position(x, y).size(width, height);
        }
    }
    let mut app = ForkSyncApp::new(state, fonts);
    if matches!(
        saved,
        Some(SavedWindow {
            maximized: true,
            ..
        })
    ) {
        app.restore_maximized();
    }
    app.stats_start(Instant::now());
    cpui::run(options, app)?;
    Ok(())
}
