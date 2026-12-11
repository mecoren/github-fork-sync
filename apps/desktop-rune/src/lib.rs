//! GitHub Fork Sync 的 Rune 桌面端：与 GPUI 端功能、视觉、交互完全对等。

pub mod app;
pub mod icons;
pub mod theme;
pub mod ui;

use std::{cell::RefCell, rc::Rc};

use app::{Boot, Cli, ForkSyncApp};
use gfs_settings::{Page, ThemePref};
use gfs_state::AppOptions;

/// 任务栏与标题栏图标：Rune 不会自己加载 exe 的图标资源，而 `set_app_icon_resource`
/// 只取 ≤128px 的位图（资源里只有一张 256px PNG，取不到），所以这里把 `app.ico`
/// 里最大的那一张交给 `set_app_icon`，由 Rune 缩放成 32px 与 256px 两个尺寸。
#[cfg(target_os = "windows")]
fn app_icon_bytes() -> Option<&'static [u8]> {
    const ICO: &[u8] = include_bytes!("../resources/app.ico");
    let count = u16::from_le_bytes([*ICO.get(4)?, *ICO.get(5)?]) as usize;
    (0..count)
        .filter_map(|index| {
            let entry = 6 + index * 16;
            let size =
                u32::from_le_bytes(ICO.get(entry + 8..entry + 12)?.try_into().ok()?) as usize;
            let offset =
                u32::from_le_bytes(ICO.get(entry + 12..entry + 16)?.try_into().ok()?) as usize;
            let width = match *ICO.get(entry)? {
                0 => 256,
                width => width as usize,
            };
            Some((width, ICO.get(offset..offset + size)?))
        })
        .max_by_key(|(width, _)| *width)
        .map(|(_, data)| data)
}

pub fn run() -> anyhow::Result<()> {
    let _ = gfs_settings::logger::init();
    let cli = Cli::parse();
    let (settings, settings_warning) = gfs_settings::SettingsStore::load();
    let (vault, vault_warning) = gfs_vault::VaultStore::new().load();
    let (runtime, rx) = gfs_runtime::AppRuntime::new()?;
    // 历史版本可能在窗口隐藏/最小化时把 0 尺寸或屏幕外坐标写进设置；
    // 启动时直接丢弃这类摆放，回到默认尺寸并让系统居中。
    let saved = settings.value.window.filter(app::valid_window_bounds);
    let start_page = cli.page.unwrap_or(settings.value.start_page);
    let mica = gfs_platform::supports_mica() && !cli.opaque_window;
    let theme_override: Option<ThemePref> = cli.theme;

    let window_slot: Rc<RefCell<Option<rune::WindowHandle>>> = Rc::new(RefCell::new(None));
    app::set_boot(Boot {
        settings,
        vault,
        vault_store: gfs_vault::VaultStore::new(),
        runtime,
        rx,
        options: AppOptions {
            page: start_page,
            fixture: cli.fixture,
        },
        theme_override,
        opaque_window: cli.opaque_window,
        mica,
        window_slot: window_slot.clone(),
        warning: settings_warning.or(vault_warning),
    });

    let size = saved
        .as_ref()
        .map(|bounds| (bounds.width.max(980.), bounds.height.max(640.)))
        .unwrap_or((1180., 760.));
    let spec = rune::AppSpec::<ForkSyncApp> {
        min_size: Some((980., 640.)),
        poll: Some(app::poll),
        families: (theme::SANS, theme::MONO),
        ..rune::AppSpec::new("GitHub Fork 同步", size, ForkSyncApp::init, app::view)
    };

    let mut options = rune::WindowOptions::default();
    if mica {
        options = options.transparent(true);
    }
    let scale = rune::primary_display_scale().unwrap_or(1.) as f32;
    if let Some(bounds) = &saved {
        options = options.position((
            (bounds.x * scale).round() as i32,
            (bounds.y * scale).round() as i32,
        ));
    }

    let mut app = rune::App::new(spec)
        .titlebar(rune::Titlebar::new(theme::TITLEBAR_HEIGHT).controls(false))
        // DirectWrite 是 Rune 为 Windows/Chromium 文本栈提供的模式：与 GPUI 一样
        // 由 DirectWrite 栅格化并应用 Skia 的文字 gamma；其余模式实测差异更大。
        .font_smoothing(rune::FontSmoothing::DirectWrite)
        // GPUI 的列表滑行固定为每格 100px、Chromium cubic-bezier(0.42,0,0.58,1)
        // 与 6–12 帧时长；Rune 的 Chromium 曲线使用同一组常量，这里去掉对
        // Windows 系统滚轮行数的依赖，保证两条链路逐帧一致。
        .wheel_line(100.0)
        .wheel_glide(true)
        .wheel_curve(rune::WheelCurve::Chromium)
        .window_options(options)
        .on_key_capture(app::on_key)
        .on_close(app::on_close)
        .on_window(move |handle| {
            // 自绘标题栏的按钮在客户区内，系统默认只给 HTCLIENT；把最大化按钮
            // 映射成 HTMAXBUTTON，Windows 11 才会浮出 Snap Layouts 并接管点击。
            if gfs_platform::supports_snap_layouts() {
                let button = gfs_platform::window::SnapButton {
                    right_inset: ui::titlebar::CAPTION_WIDTH,
                    width: ui::titlebar::CAPTION_WIDTH,
                    top: (theme::TITLEBAR_HEIGHT - ui::titlebar::CAPTION_HEIGHT) / 2.,
                    height: ui::titlebar::CAPTION_HEIGHT,
                };
                let _ = handle.with_raw_handle(|raw| {
                    if let rune::raw_window_handle::RawWindowHandle::Win32(win) = raw.as_raw() {
                        gfs_platform::window::Platform {
                            hwnd: win.hwnd.get(),
                        }
                        .install_snap_layouts(button);
                    }
                });
            }
            *window_slot.borrow_mut() = Some(handle.clone());
        });
    if mica {
        app = app.window_backdrop(rune::WindowBackdrop::Mica);
    }
    if saved.as_ref().is_some_and(|bounds| bounds.maximized) {
        app = app.maximized(true);
    }
    rune::set_app_id("github-fork-sync");
    // 必须在 run() 之前设置：之后打开的窗口才会带上标题栏/任务栏图标。
    #[cfg(target_os = "windows")]
    if let Some(bytes) = app_icon_bytes()
        && let Err(error) = rune::set_app_icon(bytes.to_vec())
    {
        log::warn!("set app icon failed: {error}");
    }
    app.run();
    Ok(())
}

/// 供 `--page` 之外的地方复用的页面标签。
pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    }
}
