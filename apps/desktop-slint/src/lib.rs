//! Slint 桌面端入口：后端与窗口、字体、主题、状态机桥接与帧统计。
slint::include_modules!();

pub mod bridge;
pub mod fonts;
pub mod icon_motion;
pub mod input;
pub mod measure;
pub mod platform;
pub mod scroll;
pub mod stats;
pub mod table;
pub mod theme;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SettingsStore, ThemePref};
use gfs_state::{AppState, ToastKind};
use gfs_vault::VaultStore;
use slint::ComponentHandle;
use slint::winit_030::{
    WinitWindowAccessor,
    winit::dpi::{LogicalPosition, LogicalSize},
};

pub fn run() -> anyhow::Result<()> {
    let started = Instant::now();
    let _ = gfs_settings::logger::init();
    let (settings, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let args: Vec<String> = std::env::args().collect();
    let theme_override = args
        .iter()
        .position(|arg| arg == "--theme")
        .and_then(|index| args.get(index + 1))
        .and_then(|value| match value.as_str() {
            "dark" => Some(ThemePref::Dark),
            "light" => Some(ThemePref::Light),
            _ => None,
        });
    let theme_preference = theme_override.unwrap_or(settings.value.theme);
    // gfs-platform 已处理 --opaque-window；与 GPUI 使用同一套判断。
    let mica = gfs_platform::supports_mica();
    platform::set_app_user_model_id();
    let font_scale = settings.value.font_scale;
    let saved_bounds = settings.value.window;
    let start_page = settings.value.start_page;

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(move |attributes| {
            // 始终先写入窗口化尺寸，再按需最大化；这样从最大化还原时
            // Windows 能回到上次的窗口尺寸与位置，也不会用整屏尺寸创建窗口。
            let attributes = attributes
                .with_decorations(false)
                .with_title("GitHub Fork 同步")
                .with_inner_size(LogicalSize::new(1180., 760.))
                .with_min_inner_size(LogicalSize::new(980., 640.));
            match saved_bounds {
                Some(bounds) => attributes
                    .with_position(LogicalPosition::new(bounds.x, bounds.y))
                    .with_inner_size(LogicalSize::new(bounds.width, bounds.height))
                    .with_maximized(bounds.maximized),
                None => {
                    let (x, y) = platform::centered_position(1180., 760.);
                    attributes.with_position(LogicalPosition::new(x, y))
                }
            }
        })
        .select()?;
    if let Err(error) = fonts::install() {
        log::warn!("fonts: {error}");
    }

    let ui = AppWindow::new()?;
    let system_dark = platform::system_dark();
    let dark = resolve_dark(theme_preference, system_dark);
    let theme = theme::ThemeState::new(dark, font_scale);
    theme.push(&ui);
    ui.set_mica(mica);

    // 帧统计（软件渲染器不支持渲染通知时跳过，不影响应用启动）。
    let stats = Arc::new(Mutex::new(stats::Stats::new(started)));
    {
        let stats = stats.clone();
        if let Err(error) = ui.window().set_rendering_notifier(move |state, _| {
            if let slint::RenderingState::BeforeRendering = state {
                stats.lock().expect("stats mutex").frame();
            }
        }) {
            log::warn!("stats: {error}");
        }
    }
    // 事件循环启动后第一次拿到窗口句柄时由 input::Filter 补上 DWM 属性。
    if let Some(hwnd) = ui.window().with_winit_window(platform::hwnd).flatten() {
        let applied = platform::configure_window(hwnd, dark, mica);
        log::info!("dwm: dark={dark} mica requested={mica} applied={applied}");
    }

    let (runtime, rx) = AppRuntime::new()?;
    let page = args
        .iter()
        .position(|arg| arg == "--page")
        .and_then(|index| args.get(index + 1))
        .map(|value| match value.as_str() {
            "tokens" => Page::Tokens,
            "settings" => Page::Settings,
            _ => Page::Repos,
        })
        .unwrap_or(start_page);
    let mut state = AppState::new(settings, vault, VaultStore::new(), runtime, rx, page);
    state.set_theme_override(theme_override);
    state.set_viewport_width(ui.window().size().width as f32);
    if let Some(warning) = settings_warning {
        state.push_toast(ToastKind::Error, warning);
    }
    if let Some(warning) = vault_warning {
        state.push_toast(ToastKind::Error, warning);
    }
    if state.fixture && std::env::var_os("GFS_NO_FIXTURE").is_none() {
        state.install_fixture();
    } else if state.active_token().is_some() {
        state.load_repos();
    }

    let reduce_motion = platform::reduce_motion();
    let mut motion = icon_motion::Registry::default();
    motion.set_still(reduce_motion);
    let metrics = layout_metrics(&ui);
    let initial = ui.window().size();
    let shared = Rc::new(RefCell::new(bridge::Shared {
        state,
        ui: Some(ui.as_weak()),
        theme,
        system_dark,
        dark,
        mica,
        reduce_motion,
        window_bounds: saved_bounds,
        save_at: None,
        page,
        enter_started: Instant::now(),
        motion,
        typing: Default::default(),
        animation_scheduled: false,
        toast_armed: None,
        save_armed: false,
        viewport: (initial.width as f32, initial.height as f32),
        pointer: (-1., -1.),
        layout: metrics,
        table: table::TableView::new(metrics),
        columns_view: Vec::new(),
        rows_model: None,
        token_cards_view: Vec::new(),
        card_heights: [0.; 4],
        details_scroll: scroll::ScrollState::default(),
        details_body: table::Rect::default(),
        details_content_height: 0.,
        details_measured: None,
        details_heights_cached: (0., 0.),
        tokens_scroll: scroll::ScrollState::default(),
        tokens_body: table::Rect::default(),
        tokens_content_height: 0.,
        tokens_note_height: 42.,
        tokens_note_cache: None,
        tokens_hover: false,
        token_masked: true,
        settings_heights: None,
        tooltip: None,
    }));

    bridge::bind(&ui, &shared);
    {
        let filter = RefCell::new(input::Filter::new(shared.clone()));
        ui.window()
            .on_winit_window_event(move |window, event| filter.borrow_mut().handle(window, event));
    }
    // Slint 的 winit 后端会用组件的 preferred 尺寸覆盖窗口构造参数；
    // 先显式 set_size，窗口才会按保存的边界（或默认 1180×760）创建。
    {
        let (width, height) = saved_bounds
            .map(|bounds| (bounds.width, bounds.height))
            .unwrap_or((1180., 760.));
        ui.window().set_size(slint::LogicalSize::new(width, height));
    }
    // 首帧之前写好界面快照，并启动事件泵与入场动画。
    {
        let g = ui.global::<Ui>();
        g.set_nav_width(gfs_state::layout::NAV_WIDTH);
        g.set_nav_rail(gfs_state::layout::NAV_RAIL);
    }
    shared.borrow_mut().sync();
    bridge::start_event_pump(shared.clone());
    bridge::ensure_animations(&shared);
    bridge::commit(&shared);

    let result = ui.run();
    // 退出时保存设置（与 GPUI 的 on_app_quit 一致）。
    shared.borrow().state.save_settings();
    result.map_err(|error| anyhow::anyhow!(error.to_string()))
}

/// 从 Theme 读取界面布局常量（逻辑像素），供表格命中测试与几何使用。
fn layout_metrics(ui: &AppWindow) -> table::Metrics {
    let t = ui.global::<Theme>();
    table::Metrics {
        titlebar: t.get_titlebar_height(),
        status: t.get_status_height(),
        page_header: t.get_page_header_height(),
        metrics_band: t.get_metrics_height(),
        row: t.get_row_height(),
        header: t.get_header_height(),
        toolbar: t.get_toolbar_height(),
        padding: gfs_state::layout::PAGE_PADDING,
    }
}

fn resolve_dark(preference: ThemePref, system_dark: bool) -> bool {
    match preference {
        ThemePref::Light => false,
        ThemePref::Dark => true,
        ThemePref::System => system_dark,
    }
}
