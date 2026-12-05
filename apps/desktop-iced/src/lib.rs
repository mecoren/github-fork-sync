use std::sync::Mutex;

use iced::window;

pub mod app;
pub mod icons;
pub mod platform;
pub mod table_model;
pub mod theme;
pub mod ui;

use app::App;
use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SettingsStore, ThemePref};

struct BootData {
    settings: SettingsStore,
    vault: gfs_vault::Vault,
    vault_warning: Option<String>,
    settings_warning: Option<String>,
    runtime: AppRuntime,
    receiver: async_channel::Receiver<gfs_runtime::AppEvent>,
    fixture: bool,
    page: Page,
    system_dark: bool,
    theme_override: Option<ThemePref>,
    window_size: iced::Size,
    window_position: Option<iced::Point>,
    window_maximized: bool,
    reduce_motion: bool,
}

pub fn run() -> anyhow::Result<()> {
    let _ = gfs_settings::logger::init();
    let (settings_store, settings_warning) = SettingsStore::load();
    let args: Vec<String> = std::env::args().collect();
    let theme_override = arg_value(&args, "--theme").and_then(|value| match value {
        "dark" => Some(ThemePref::Dark),
        "light" => Some(ThemePref::Light),
        _ => None,
    });
    let font_scale = settings_store.value.font_scale;
    theme::set_font_scale(font_scale);

    let page = arg_value(&args, "--page")
        .map(|value| match value {
            "tokens" => Page::Tokens,
            "settings" => Page::Settings,
            _ => Page::Repos,
        })
        .unwrap_or(settings_store.value.start_page);
    let fixture = args.iter().any(|arg| arg == "--fixture");

    let saved = settings_store.value.window;
    let window_size = saved
        .as_ref()
        .map(|saved| iced::Size::new(saved.width.max(980.), saved.height.max(640.)))
        .unwrap_or(iced::Size::new(1180., 760.));
    let window_position = saved
        .as_ref()
        .map(|saved| iced::Point::new(saved.x, saved.y));
    let window_maximized = saved.as_ref().is_some_and(|saved| saved.maximized);

    let system_dark = platform::system_dark_mode();
    let reduce_motion = platform::reduce_motion();
    let (vault, vault_warning) = gfs_vault::VaultStore::new().load();
    let (runtime, receiver) = AppRuntime::new()?;

    let boot_data = Mutex::new(Some(BootData {
        settings: settings_store,
        vault,
        vault_warning,
        settings_warning,
        runtime,
        receiver,
        fixture,
        page,
        system_dark,
        theme_override,
        window_size,
        window_position,
        window_maximized,
        reduce_motion,
    }));

    let boot = move || {
        let data = boot_data
            .lock()
            .expect("boot mutex")
            .take()
            .expect("application booted once");
        App::new(
            data.settings,
            data.vault,
            data.vault_warning,
            data.settings_warning,
            data.runtime,
            data.receiver,
            data.fixture,
            data.page,
            data.system_dark,
            data.theme_override,
            data.window_size,
            data.window_position,
            data.window_maximized,
            data.reduce_motion,
        )
    };

    let window_settings = window::Settings {
        size: window_size,
        position: window_position
            .map(window::Position::Specific)
            .unwrap_or(window::Position::Centered),
        min_size: Some(iced::Size::new(980., 640.)),
        max_size: None,
        visible: true,
        resizable: true,
        decorations: false,
        transparent: false,
        maximized: window_maximized,
        closeable: true,
        minimizable: true,
        icon: None,
        platform_specific: window::settings::PlatformSpecific {
            undecorated_shadow: true,
            ..Default::default()
        },
        exit_on_close_request: false,
        ..Default::default()
    };

    iced::application(boot, App::update, App::view)
        .title("GitHub Fork 同步")
        .default_font(theme::sans())
        .window(window_settings)
        .theme(|app: &App| app.iced_theme())
        .style(|app: &App, _theme: &iced::Theme| iced::theme::Style {
            background_color: app.palette().background,
            text_color: app.palette().ink,
        })
        .subscription(App::subscription)
        .antialiasing(true)
        .run()
        .map_err(|error| anyhow::anyhow!(error))
}

fn arg_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let index = args.iter().position(|arg| arg == name)?;
    args.get(index + 1).map(String::as_str)
}
