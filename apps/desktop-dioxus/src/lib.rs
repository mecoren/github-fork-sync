mod app;
mod icons;
mod layout;
mod platform;
mod stats;
mod text_measure;
mod theme;
mod ui;

use dioxus_native::{
    Config, LogicalSize, WindowAttributes, launch_cfg, winit::dpi::LogicalPosition,
};
use gfs_settings::SettingsStore;

pub use app::App;

pub fn run() -> anyhow::Result<()> {
    stats::init();
    let (settings, _) = SettingsStore::load();
    let saved = settings.value.window;
    let mut attributes = WindowAttributes::default()
        .with_title("GitHub Fork 同步")
        .with_surface_size(LogicalSize::new(1180.0, 760.0))
        .with_min_surface_size(LogicalSize::new(980.0, 640.0))
        .with_decorations(false)
        .with_transparent(false)
        .with_resizable(true);
    if let Some(saved) = saved {
        attributes = attributes
            .with_position(LogicalPosition::new(saved.x, saved.y))
            .with_surface_size(LogicalSize::new(saved.width, saved.height))
            .with_maximized(saved.maximized);
    }
    let config = Config::new().with_window_attributes(attributes);
    launch_cfg(app::App, Vec::new(), vec![Box::new(config)]);
    Ok(())
}
