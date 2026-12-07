//! Tauri 壳：窗口/命令/事件循环与前端资源的装配层。
//!
//! 所有业务状态在 `gfs_session::Session` 中；这里只负责把命令转给它、把增量
//! patch 推给 WebView，以及窗口尺寸/主题/Mica 等平台能力。

pub mod commands;
pub mod view;

use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use gfs_runtime::{AppEvent, AppRuntime};
use gfs_session::{Cli, Effect, Session, ToastKind};
use gfs_settings::{SettingsStore, ThemePref};
use gfs_vault::VaultStore;
use serde::Serialize;
use tauri::{
    Emitter, Manager, RunEvent, WindowEvent,
    window::{Color, Effect as WindowEffect, EffectState, EffectsBuilder},
};

pub struct AppState {
    pub session: Mutex<Session>,
    pub runtime: AppRuntime,
    pub cache: Mutex<view::PatchCache>,
    pub mica: bool,
    pub theme_override: Option<ThemePref>,
    pub bounds_generation: AtomicU64,
    /// 恢复窗口时若上次是最大化，等窗口显示后再应用，避免隐藏窗口上 maximize 无效。
    pub restore_maximized: std::sync::atomic::AtomicBool,
}

/// 需要前端配合完成的交互副作用（会由前端转成对应的 DOM 操作）。
#[derive(Clone, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum EffectEvent {
    FocusSearch,
    FitColumn { key: String },
}

pub fn run() {
    let _ = gfs_settings::logger::init();
    let cli = Cli::parse();
    let (settings_store, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let (mut session, mut pending) = Session::new(
        &cli,
        settings_store,
        vault,
        VaultStore::new(),
        vault_warning,
    );
    if let Some(warning) = settings_warning {
        pending.extend(session.push_toast(ToastKind::Error, warning));
    }
    // 与 GPUI 端启动顺序一致：fixture 直接装载示例数据；否则有活动 Token
    // 时自动拉取仓库。
    if cli.fixture {
        pending.extend(session.install_fixture());
    } else if session.active_token().is_some() {
        pending.extend(session.load_repos());
    }
    let (runtime, rx) = AppRuntime::new().expect("github runtime");
    let mica = gfs_platform::supports_mica();
    // --opaque-window 要求彻底关闭透明合成：配置里的 transparent:true 无法在
    // 运行时撤销，改为给 WebView 铺一层与主题一致的不透明底色，避免系统在
    // 首帧前透出桌面（Mica 已同时被 supports_mica 关闭）。
    let opaque = cli.opaque_window;
    let theme_override = cli.theme;

    tauri::Builder::default()
        .manage(AppState {
            session: Mutex::new(session),
            runtime,
            cache: Mutex::new(view::PatchCache::default()),
            mica,
            theme_override,
            bounds_generation: AtomicU64::new(0),
            restore_maximized: std::sync::atomic::AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            dispatch,
            ready,
            set_native_theme
        ])
        .setup(move |app| {
            let window = app.get_webview_window("main").expect("main window");
            if mica {
                let effects = EffectsBuilder::new()
                    .effect(WindowEffect::Mica)
                    .state(EffectState::FollowsWindowActiveState)
                    .build();
                let _ = window.set_effects(effects);
            }
            if opaque {
                let state = app.state::<AppState>();
                let preference = state
                    .session
                    .lock()
                    .map(|session| session.settings.value.theme)
                    .unwrap_or(ThemePref::System);
                let dark = match preference {
                    ThemePref::Dark => true,
                    ThemePref::Light => false,
                    ThemePref::System => matches!(window.theme(), Ok(tauri::Theme::Dark)),
                };
                // 与 tokens.css 的 --window-bg 保持一致（亮 #fafcff / 暗 #0b0d12）。
                let color = if dark {
                    Color(11, 13, 18, 255)
                } else {
                    Color(250, 252, 255, 255)
                };
                let _ = window.set_background_color(Some(color));
            }
            restore_bounds(app, &window);
            attach_window_events(app.handle().clone(), window.clone());
            spawn_event_loop(app.handle().clone(), rx);
            sync_viewport(app.handle(), &window);
            log::info!("tauri setup: mica={mica}, effects applied");
            // 首帧后显示是正常链路；另加 2.5s 兜底，避免前端异常时出现“无窗口”的不可见失败。
            let fallback = window.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(2500)).await;
                let _ = fallback.show();
            });
            for effect in pending.drain(..) {
                execute_effect(app.handle(), effect);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if matches!(event, RunEvent::Exit)
                && let Some(state) = app.try_state::<AppState>()
                && let Ok(session) = state.session.lock()
            {
                session.save_settings();
            }
        });
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, AppState>) -> Result<view::Snapshot, String> {
    let mut session = state
        .session
        .lock()
        .map_err(|_| "session poisoned".to_string())?;
    let mut cache = state
        .cache
        .lock()
        .map_err(|_| "cache poisoned".to_string())?;
    Ok(view::snapshot(
        &mut session,
        &mut cache,
        state.mica,
        state.theme_override,
    ))
}

#[tauri::command]
fn dispatch(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    cmd: commands::Command,
) -> Result<Vec<view::StatePatch>, String> {
    let (effects, patches) = {
        let mut session = state
            .session
            .lock()
            .map_err(|_| "session poisoned".to_string())?;
        let effects = cmd.apply(&mut session).map_err(|error| {
            log::warn!("command failed: {error}");
            error
        })?;
        let mut cache = state
            .cache
            .lock()
            .map_err(|_| "cache poisoned".to_string())?;
        let patches = view::patches(&mut session, &mut cache);
        (effects, patches)
    };
    for effect in effects {
        execute_effect(&app, effect);
    }
    Ok(patches)
}

/// 让 DWM/Mica 跟随应用主题，而不是系统主题。深色应用配浅色 Mica 会让
/// 半透明面板与文字失去对比度（暗色模式的背景由 DWM backdrop 决定）。
#[tauri::command]
fn set_native_theme(window: tauri::WebviewWindow, theme: String) {
    let native = if theme == "dark" {
        tauri::Theme::Dark
    } else {
        tauri::Theme::Light
    };
    let _ = window.set_theme(Some(native));
}

/// 首帧渲染完成后由前端调用：显示窗口并聚焦，避免白色闪屏。
#[tauri::command]
fn ready(app: tauri::AppHandle) {
    log::info!("frontend ready");
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        if let Some(state) = app.try_state::<AppState>()
            && state
                .restore_maximized
                .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            let _ = window.maximize();
        }
    }
}

fn execute_effect(app: &tauri::AppHandle, effect: Effect) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    match effect {
        Effect::StartLoad {
            session,
            token,
            concurrency,
        } => state.runtime.load_repos(session, token, concurrency),
        Effect::StartCheck {
            session,
            token,
            rows,
            concurrency,
        } => state
            .runtime
            .check_status(session, token, rows, concurrency),
        Effect::StartSync {
            session,
            token,
            rows,
            concurrency,
        } => state.runtime.sync(session, token, rows, concurrency),
        Effect::CopyText(text) => {
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                let _ = clipboard.set_text(text);
            }
        }
        Effect::OpenUrl(url) => {
            let _ = open::that(url);
        }
        Effect::FocusSearch => {
            let _ = app.emit("state://effect", EffectEvent::FocusSearch);
        }
        Effect::ToastShown(id) => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let mut patches = Vec::new();
                if let Some(state) = app.try_state::<AppState>()
                    && let Ok(mut session) = state.session.lock()
                {
                    session.clear_toast(id);
                    if let Ok(mut cache) = state.cache.lock() {
                        patches = view::patches(&mut session, &mut cache);
                    }
                }
                if !patches.is_empty() {
                    let _ = app.emit("state://patch", patches);
                }
            });
        }
        Effect::FitColumn(key) => {
            let _ = app.emit("state://effect", EffectEvent::FitColumn { key });
        }
    }
}

fn spawn_event_loop(app: tauri::AppHandle, rx: async_channel::Receiver<AppEvent>) {
    tauri::async_runtime::spawn(async move {
        loop {
            let Ok(first) = rx.recv().await else {
                break;
            };
            let mut batch = vec![first];
            while let Ok(next) = rx.try_recv() {
                batch.push(next);
            }
            let mut effects = Vec::new();
            let mut patches = Vec::new();
            if let Some(state) = app.try_state::<AppState>()
                && let Ok(mut session) = state.session.lock()
            {
                effects = session.apply_events(batch);
                if let Ok(mut cache) = state.cache.lock() {
                    patches = view::patches(&mut session, &mut cache);
                }
            }
            for effect in effects {
                execute_effect(&app, effect);
            }
            if !patches.is_empty() {
                let _ = app.emit("state://patch", patches);
            }
            tokio::time::sleep(Duration::from_millis(16)).await;
        }
    });
}

fn sync_viewport(app: &tauri::AppHandle, window: &tauri::WebviewWindow) {
    let Ok(size) = window.inner_size() else {
        return;
    };
    // 最大化时窗口的 scale_factor 可能退回 1.0；统一用显示器缩放换算逻辑尺寸。
    let scale = monitor_scale(window);
    let logical = size.to_logical::<f64>(scale);
    if let Some(state) = app.try_state::<AppState>()
        && let Ok(mut session) = state.session.lock()
    {
        session.set_viewport_width(logical.width as f32);
    }
}

fn monitor_scale(window: &tauri::WebviewWindow) -> f64 {
    window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
        .map(|monitor| monitor.scale_factor())
        .unwrap_or_else(|| window.scale_factor().unwrap_or(1.0))
}

fn restore_bounds(app: &tauri::App, window: &tauri::WebviewWindow) {
    let state = app.state::<AppState>();
    let Ok(session) = state.session.lock() else {
        return;
    };
    let saved = session.settings.value.window;
    drop(session);
    let Some(saved) = saved else {
        return;
    };
    let scale = monitor_scale(window);
    let width = saved.width.clamp(980., 4096.);
    let height = saved.height.clamp(640., 4096.);
    let _ = window.set_size(tauri::PhysicalSize::new(
        (width as f64 * scale).round() as u32,
        (height as f64 * scale).round() as u32,
    ));
    let _ = window.set_position(tauri::PhysicalPosition::new(
        (saved.x as f64 * scale).round() as i32,
        (saved.y as f64 * scale).round() as i32,
    ));
    if saved.maximized {
        state
            .restore_maximized
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

fn attach_window_events(app: tauri::AppHandle, window: tauri::WebviewWindow) {
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
            schedule_bounds_save(&handle);
        }
        WindowEvent::CloseRequested { .. } => {
            save_bounds_now(&handle);
        }
        _ => {}
    });
}

fn schedule_bounds_save(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let generation = state.bounds_generation.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        if let Some(state) = app.try_state::<AppState>()
            && state.bounds_generation.load(Ordering::Relaxed) == generation
        {
            save_bounds_now(&app);
        }
    });
}

fn save_bounds_now(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // 最小化时窗口坐标是 -32000 附近的占位值，不能写回设置。
    if window.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = window.is_maximized().unwrap_or(false);
    let scale = monitor_scale(&window);
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(mut session) = state.session.lock() else {
        return;
    };
    let mut saved = session
        .settings
        .value
        .window
        .unwrap_or(gfs_settings::SavedWindow {
            x: 20.,
            y: 20.,
            width: 1180.,
            height: 760.,
            maximized: false,
        });
    // 最大化时 inner_size 是屏幕尺寸，不能覆盖窗口化尺寸；只记录 maximized 标志。
    if !maximized && let Ok(size) = window.inner_size() {
        let logical = size.to_logical::<f64>(scale);
        saved.width = (logical.width as f32).clamp(980., 4096.);
        saved.height = (logical.height as f32).clamp(640., 4096.);
        if let Ok(position) = window.outer_position() {
            let logical = position.to_logical::<f64>(scale);
            saved.x = logical.x as f32;
            saved.y = logical.y as f32;
        }
    }
    saved.maximized = maximized;
    session.set_window_bounds(saved);
    session.save_settings();
}
