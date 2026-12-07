//! React Native C ABI：把 [`AppHandle`] 暴露为同步的 JSON 调用。
//!
//! 这里只做参数解析与 JSON 包装，所有业务规则仍由 `gfs-state` 决定。
//! 原生侧（Android Kotlin / iOS Objective-C++）负责沙盒路径、安全存储密钥
//! 与启动参数，Rust 侧不感知平台。

use std::{
    ffi::{CStr, CString, c_char},
    sync::Mutex,
};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    AppHandle, create_app,
    dto::{self, AppConfig},
};

/// 一个 React Native 应用实例。原生侧只保存裸指针，不跨进程/跨实例共享。
pub struct GfsRnApp {
    handle: AppHandle,
}

#[derive(Deserialize)]
struct RnConfig {
    settings_path: Option<String>,
    vault_path: Option<String>,
    log_dir: Option<String>,
    #[serde(default)]
    vault_key: Vec<u8>,
    #[serde(default)]
    page: Option<String>,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    fixture: bool,
    #[serde(default = "default_viewport")]
    viewport_width: f64,
}

fn default_viewport() -> f64 {
    390.
}

static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

fn set_last_error(message: impl Into<String>) {
    if let Ok(mut slot) = LAST_ERROR.lock() {
        *slot = Some(message.into());
    }
}

fn last_error() -> String {
    LAST_ERROR
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .unwrap_or_default()
}

fn write_string(value: String) -> *mut c_char {
    match CString::new(value) {
        Ok(text) => text.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn read_string(ptr: *const c_char, label: &str) -> Result<String, String> {
    if ptr.is_null() {
        return Err(format!("{label} 不能为空"));
    }
    // SAFETY: 调用方保证指针来自有效的 NUL 结尾字符串。
    let text = unsafe { CStr::from_ptr(ptr) };
    text.to_str()
        .map(str::to_owned)
        .map_err(|error| format!("{label} 不是合法 UTF-8：{error}"))
}

fn ok(value: impl serde::Serialize) -> String {
    json!({ "ok": true, "data": value }).to_string()
}

fn error(message: impl std::fmt::Display) -> String {
    json!({ "ok": false, "error": message.to_string() }).to_string()
}

fn arg<'a>(args: &'a Value, key: &str) -> Result<&'a Value, String> {
    args.get(key).ok_or_else(|| format!("缺少参数 {key}"))
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    arg(args, key)?
        .as_str()
        .ok_or_else(|| format!("参数 {key} 必须是字符串"))
}

fn bool_arg(args: &Value, key: &str) -> Result<bool, String> {
    arg(args, key)?
        .as_bool()
        .ok_or_else(|| format!("参数 {key} 必须是布尔值"))
}

fn i64_arg(args: &Value, key: &str) -> Result<i64, String> {
    arg(args, key)?
        .as_i64()
        .ok_or_else(|| format!("参数 {key} 必须是整数"))
}

fn u64_arg(args: &Value, key: &str) -> Result<u64, String> {
    let value = i64_arg(args, key)?;
    u64::try_from(value).map_err(|_| format!("参数 {key} 不能为负数"))
}

fn u32_arg(args: &Value, key: &str) -> Result<u32, String> {
    u32::try_from(u64_arg(args, key)?).map_err(|_| format!("参数 {key} 超出范围"))
}

fn f64_arg(args: &Value, key: &str) -> Result<f64, String> {
    arg(args, key)?
        .as_f64()
        .ok_or_else(|| format!("参数 {key} 必须是数字"))
}

fn dispatch(app: &GfsRnApp, method: &str, args: &Value) -> Result<Value, String> {
    let handle = &app.handle;
    match method {
        "meta" => serde_json::to_value(handle.meta()).map_err(|e| e.to_string()),
        "rows" => serde_json::to_value(handle.rows()).map_err(|e| e.to_string()),
        "table_revision" => Ok(json!(handle.table_revision())),
        "pump" => Ok(json!(handle.pump())),
        "take_effects" => serde_json::to_value(handle.take_effects()).map_err(|e| e.to_string()),
        "take_scroll_target" => Ok(json!(handle.take_scroll_target())),

        "set_page" => {
            handle.set_page(str_arg(args, "page")?.to_owned());
            Ok(Value::Null)
        }
        "toggle_nav" => {
            handle.toggle_nav();
            Ok(Value::Null)
        }
        "set_theme" => {
            handle.set_theme(str_arg(args, "theme")?.to_owned());
            Ok(Value::Null)
        }
        "set_font_scale" => {
            handle.set_font_scale(f64_arg(args, "scale")?);
            Ok(Value::Null)
        }
        "set_concurrency" => {
            handle.set_concurrency(u32_arg(args, "amount")?);
            Ok(Value::Null)
        }
        "set_viewport_width" => {
            handle.set_viewport_width(f64_arg(args, "width")?);
            Ok(Value::Null)
        }

        "query_changed" => {
            handle.query_changed(str_arg(args, "query")?.to_owned());
            Ok(Value::Null)
        }
        "clear_search" => {
            handle.clear_search();
            Ok(Value::Null)
        }
        "set_only_forks" => {
            handle.set_only_forks(bool_arg(args, "only_forks")?);
            Ok(Value::Null)
        }
        "set_filter" => {
            handle.set_filter(str_arg(args, "filter")?.to_owned());
            Ok(Value::Null)
        }
        "set_sort" => {
            handle.set_sort(
                str_arg(args, "key")?.to_owned(),
                bool_arg(args, "descending")?,
            );
            Ok(Value::Null)
        }
        "load_repos" => {
            handle.load_repos();
            Ok(Value::Null)
        }
        "check_status" => {
            handle.check_status();
            Ok(Value::Null)
        }
        "check_single" => {
            handle.check_single(i64_arg(args, "id")?);
            Ok(Value::Null)
        }
        "request_sync" => {
            handle.request_sync();
            Ok(Value::Null)
        }
        "sync_single" => {
            handle.sync_single(i64_arg(args, "id")?);
            Ok(Value::Null)
        }
        "set_sync_selected" => {
            handle.set_sync_selected(i64_arg(args, "id")?, bool_arg(args, "checked")?);
            Ok(Value::Null)
        }
        "select_all_visible" => {
            handle.select_all_visible(bool_arg(args, "checked")?);
            Ok(Value::Null)
        }

        "toggle_details" => {
            handle.toggle_details();
            Ok(Value::Null)
        }
        "begin_details_drag" => {
            handle.begin_details_drag(f64_arg(args, "x")?);
            Ok(Value::Null)
        }
        "drag_details" => {
            handle.drag_details(f64_arg(args, "x")?);
            Ok(Value::Null)
        }
        "end_details_drag" => {
            handle.end_details_drag();
            Ok(Value::Null)
        }
        "reset_details_width" => {
            handle.reset_details_width();
            Ok(Value::Null)
        }
        "select_detail" => {
            handle.select_detail(i64_arg(args, "id")?);
            Ok(Value::Null)
        }
        "show_detail" => {
            handle.show_detail(i64_arg(args, "id")?);
            Ok(Value::Null)
        }
        "move_detail" => {
            handle.move_detail(i64_arg(args, "delta")? as i32);
            Ok(Value::Null)
        }
        "select_detail_edge" => {
            handle.select_detail_edge(bool_arg(args, "last")?);
            Ok(Value::Null)
        }
        "copy_detail" => {
            handle.copy_detail(bool_arg(args, "details")?);
            Ok(Value::Null)
        }

        "toggle_repo_column" => {
            handle.toggle_repo_column(str_arg(args, "key")?.to_owned());
            Ok(Value::Null)
        }
        "set_repo_auto_width" => {
            handle.set_repo_auto_width(bool_arg(args, "value")?);
            Ok(Value::Null)
        }
        "toggle_repo_full_width" => {
            handle.toggle_repo_full_width();
            Ok(Value::Null)
        }
        "reset_repo_columns" => {
            handle.reset_repo_columns();
            Ok(Value::Null)
        }
        "move_column" => {
            let from = u32_arg(args, "from")?;
            let to = u32_arg(args, "to")?;
            handle.move_column(from, to);
            Ok(Value::Null)
        }
        "set_column_width" => {
            handle.set_column_width(str_arg(args, "key")?.to_owned(), f64_arg(args, "width")?);
            Ok(Value::Null)
        }

        "open_repo_header_menu" => {
            handle.open_repo_header_menu(
                str_arg(args, "key")?.to_owned(),
                f64_arg(args, "x")?,
                f64_arg(args, "y")?,
            );
            Ok(Value::Null)
        }
        "open_repo_row_menu" => {
            let row_index = u32_arg(args, "row_index")?;
            let column = args
                .get("column")
                .and_then(Value::as_str)
                .map(str::to_owned);
            handle.open_repo_row_menu(row_index, column, f64_arg(args, "x")?, f64_arg(args, "y")?);
            Ok(Value::Null)
        }
        "table_menu_hover" => {
            handle.table_menu_hover(u32_arg(args, "index")?, bool_arg(args, "sub")?);
            Ok(Value::Null)
        }
        "menu_click" => {
            handle.menu_click(u32_arg(args, "index")?, bool_arg(args, "sub")?);
            Ok(Value::Null)
        }
        "close_table_menu" => {
            handle.close_table_menu();
            Ok(Value::Null)
        }
        "menu_back" => {
            handle.menu_back();
            Ok(Value::Null)
        }

        "save_token" => Ok(json!(handle.save_token(
            str_arg(args, "name")?.to_owned(),
            str_arg(args, "value")?.to_owned()
        ))),
        "edit_token" => {
            let id = str_arg(args, "id")?.to_owned();
            serde_json::to_value(handle.edit_token(id)).map_err(|e| e.to_string())
        }
        "cancel_edit_token" => {
            handle.cancel_edit_token();
            Ok(Value::Null)
        }
        "toggle_reveal_token" => {
            handle.toggle_reveal_token(str_arg(args, "id")?.to_owned());
            Ok(Value::Null)
        }
        "activate_token" => {
            handle.activate_token(str_arg(args, "id")?.to_owned());
            Ok(Value::Null)
        }
        "toggle_token_menu" => {
            handle.toggle_token_menu();
            Ok(Value::Null)
        }
        "close_token_menu" => {
            handle.close_token_menu();
            Ok(Value::Null)
        }
        "open_delete_token" => {
            handle.open_delete_token(str_arg(args, "id")?.to_owned());
            Ok(Value::Null)
        }
        "delete_token" => {
            handle.delete_token(str_arg(args, "id")?.to_owned());
            Ok(Value::Null)
        }

        "confirm_dialog" => {
            handle.confirm_dialog();
            Ok(Value::Null)
        }
        "close_dialog" => {
            handle.close_dialog();
            Ok(Value::Null)
        }

        "handle_key" => Ok(json!(
            handle.handle_key(
                str_arg(args, "key")?.to_owned(),
                args.get("control")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                args.get("shift").and_then(Value::as_bool).unwrap_or(false),
                args.get("alt").and_then(Value::as_bool).unwrap_or(false),
                args.get("typing").and_then(Value::as_bool).unwrap_or(false),
            )
        )),

        "window_bounds" => serde_json::to_value(handle.window_bounds()).map_err(|e| e.to_string()),
        "save_window_bounds" => {
            handle.save_window_bounds(
                f64_arg(args, "x")?,
                f64_arg(args, "y")?,
                f64_arg(args, "width")?,
                f64_arg(args, "height")?,
                bool_arg(args, "maximized")?,
            );
            Ok(Value::Null)
        }

        other => Err(format!("未知的桥接方法：{other}")),
    }
}

fn initial_snapshot(app: &GfsRnApp) -> Result<String, String> {
    let meta = app.handle.meta();
    let rows = app.handle.rows();
    let effects = app.handle.take_effects();
    let value = json!({
        "ok": true,
        "version": dto::app_version(),
        "pages": dto::nav_pages(),
        "meta": meta,
        "rows": rows,
        "effects": effects,
    });
    serde_json::to_string(&value).map_err(|error| error.to_string())
}

/// 创建应用实例；失败返回 null，错误文本用 [`gfs_app_last_error`] 读取。
#[unsafe(no_mangle)]
pub extern "C" fn gfs_app_create(config_json: *const c_char) -> *mut GfsRnApp {
    set_last_error("");
    let raw = match read_string(config_json, "config") {
        Ok(raw) => raw,
        Err(message) => {
            set_last_error(message);
            return std::ptr::null_mut();
        }
    };
    let config: RnConfig = match serde_json::from_str(&raw) {
        Ok(config) => config,
        Err(error) => {
            set_last_error(format!("启动配置无法解析：{error}"));
            return std::ptr::null_mut();
        }
    };
    let app_config = AppConfig {
        settings_path: config.settings_path,
        vault_path: config.vault_path,
        log_dir: config.log_dir,
        vault_key: config.vault_key,
        page: config.page.unwrap_or_else(|| "repos".to_owned()),
        theme: config.theme,
        fixture: config.fixture,
        viewport_width: config.viewport_width,
    };
    match create_app(app_config) {
        Ok(handle) => Box::into_raw(Box::new(GfsRnApp { handle })),
        Err(error) => {
            set_last_error(format!("{error:#}"));
            std::ptr::null_mut()
        }
    }
}

/// 返回最近一次创建失败的原因；调用方负责用 [`gfs_app_free_string`] 释放。
#[unsafe(no_mangle)]
pub extern "C" fn gfs_app_last_error() -> *mut c_char {
    write_string(last_error())
}

/// 销毁实例；调用后指针不可再用。
///
/// # Safety
/// 指针必须来自 [`gfs_app_create`]，且只能销毁一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_destroy(app: *mut GfsRnApp) {
    if !app.is_null() {
        // SAFETY: 由 create 的 Box::into_raw 产生，且只在这里回收。
        drop(unsafe { Box::from_raw(app) });
    }
}

/// 释放 Rust 返回的字符串。
///
/// # Safety
/// 指针必须来自本模块的 `write_string`，且只能释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_free_string(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: 由 CString::into_raw 产生，且只在这里回收。
        drop(unsafe { CString::from_raw(text) });
    }
}

/// 首次快照：{ meta, rows, version, pages, effects }。
///
/// # Safety
/// `app` 必须是 [`gfs_app_create`] 返回的有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_initial(app: *const GfsRnApp) -> *mut c_char {
    if app.is_null() {
        return write_string(error("应用尚未初始化"));
    }
    // SAFETY: 调用方保证指针有效且未销毁。
    let app = unsafe { &*app };
    match initial_snapshot(app) {
        Ok(json) => write_string(json),
        Err(message) => write_string(error(message)),
    }
}

/// 通用命令入口，返回 { ok, data } 或 { ok: false, error }。
///
/// # Safety
/// `app` 必须是有效指针；`method`/`args_json` 必须是有效 C 字符串。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_call(
    app: *const GfsRnApp,
    method: *const c_char,
    args_json: *const c_char,
) -> *mut c_char {
    if app.is_null() {
        return write_string(error("应用尚未初始化"));
    }
    // SAFETY: 调用方保证指针有效。
    let app = unsafe { &*app };
    let method = match read_string(method, "method") {
        Ok(method) => method,
        Err(message) => return write_string(error(message)),
    };
    let args = match read_string(args_json, "args") {
        Ok(raw) if !raw.trim().is_empty() => match serde_json::from_str::<Value>(&raw) {
            Ok(args) => args,
            Err(parse_error) => {
                return write_string(error(format!("参数无法解析：{parse_error}")));
            }
        },
        Ok(_) => Value::Object(Default::default()),
        Err(message) => return write_string(error(message)),
    };
    match dispatch(app, &method, &args) {
        Ok(value) => write_string(ok(value)),
        Err(message) => write_string(error(message)),
    }
}

/// 只取元数据快照。
///
/// # Safety
/// `app` 必须是有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_meta(app: *const GfsRnApp) -> *mut c_char {
    if app.is_null() {
        return write_string(error("应用尚未初始化"));
    }
    // SAFETY: 调用方保证指针有效。
    let app = unsafe { &*app };
    match serde_json::to_value(app.handle.meta()) {
        Ok(value) => write_string(ok(value)),
        Err(message) => write_string(error(message)),
    }
}

/// 只取表格行快照。
///
/// # Safety
/// `app` 必须是有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_rows(app: *const GfsRnApp) -> *mut c_char {
    if app.is_null() {
        return write_string(error("应用尚未初始化"));
    }
    // SAFETY: 调用方保证指针有效。
    let app = unsafe { &*app };
    match serde_json::to_value(app.handle.rows()) {
        Ok(value) => write_string(ok(value)),
        Err(message) => write_string(error(message)),
    }
}

/// 驱动事件泵；有变化返回 true。
///
/// # Safety
/// `app` 必须是有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_pump(app: *const GfsRnApp) -> bool {
    if app.is_null() {
        return false;
    }
    // SAFETY: 调用方保证指针有效。
    unsafe { &*app }.handle.pump()
}

/// 取出并清空待执行副作用。
///
/// # Safety
/// `app` 必须是有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_effects(app: *const GfsRnApp) -> *mut c_char {
    if app.is_null() {
        return write_string(error("应用尚未初始化"));
    }
    // SAFETY: 调用方保证指针有效。
    let app = unsafe { &*app };
    match serde_json::to_value(app.handle.take_effects()) {
        Ok(value) => write_string(ok(value)),
        Err(message) => write_string(error(message)),
    }
}

/// 取出滚动定位目标；没有时返回 -1。
///
/// # Safety
/// `app` 必须是有效指针。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gfs_app_scroll_target(app: *const GfsRnApp) -> i64 {
    if app.is_null() {
        return -1;
    }
    // SAFETY: 调用方保证指针有效。
    unsafe { &*app }.handle.take_scroll_target().unwrap_or(-1)
}

/// 应用版本号；调用方负责释放字符串。
#[unsafe(no_mangle)]
pub extern "C" fn gfs_app_version() -> *mut c_char {
    write_string(dto::app_version())
}

/// 导航页描述；调用方负责释放字符串。
#[unsafe(no_mangle)]
pub extern "C" fn gfs_app_nav_pages() -> *mut c_char {
    write_string(ok(dto::nav_pages()))
}
