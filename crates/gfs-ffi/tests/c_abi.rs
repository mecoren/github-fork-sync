//! React Native C ABI 的行为契约测试。
//!
//! 与 `tests/bridge.rs` 共用同一份 fixture 语义，但走 JSON/C 边界，
//! 用来保证原生层拿到的快照与 Dart/Flutter 端完全一致。

use std::{
    ffi::{CStr, CString},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use gfs_ffi::{
    GfsRnApp, gfs_app_call, gfs_app_create, gfs_app_destroy, gfs_app_free_string, gfs_app_initial,
    gfs_app_last_error, gfs_app_meta, gfs_app_rows, gfs_app_scroll_target,
};
use serde_json::{Value, json};

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("gfs-rn-{label}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn config(dir: &Path, fixture: bool) -> String {
    json!({
        "settings_path": dir.join("settings.json").to_string_lossy(),
        "vault_path": dir.join("tokens.dat").to_string_lossy(),
        "log_dir": dir.join("logs").to_string_lossy(),
        "vault_key": vec![7_u8; 32],
        "page": "repos",
        "theme": "dark",
        "fixture": fixture,
        "viewport_width": 390.0,
    })
    .to_string()
}

unsafe fn take_string(ptr: *mut std::ffi::c_char) -> String {
    assert!(!ptr.is_null(), "C ABI 返回了空字符串");
    // SAFETY: 指针来自本模块的 JSON 输出，测试负责释放。
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: 同一指针只释放一次。
    unsafe { gfs_app_free_string(ptr) };
    text
}

fn parse(text: String) -> Value {
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("JSON 解析失败：{error}\n{text}"))
}

fn create(dir: &Path, fixture: bool) -> *mut GfsRnApp {
    let config = CString::new(config(dir, fixture)).unwrap();
    let app = gfs_app_create(config.as_ptr());
    if app.is_null() {
        let error = unsafe { take_string(gfs_app_last_error()) };
        panic!("create 失败：{error}");
    }
    app
}

fn initial(app: *mut GfsRnApp) -> Value {
    // SAFETY: app 来自 create 且未销毁。
    parse(unsafe { take_string(gfs_app_initial(app)) })
}

fn call(app: *mut GfsRnApp, method: &str, args: Value) -> Value {
    let method = CString::new(method).unwrap();
    let args = CString::new(args.to_string()).unwrap();
    // SAFETY: app 来自 create 且未销毁；字符串在调用期间有效。
    parse(unsafe { take_string(gfs_app_call(app, method.as_ptr(), args.as_ptr())) })
}

fn meta(app: *mut GfsRnApp) -> Value {
    // SAFETY: app 来自 create 且未销毁。
    parse(unsafe { take_string(gfs_app_meta(app)) })["data"].clone()
}

fn rows(app: *mut GfsRnApp) -> Value {
    // SAFETY: app 来自 create 且未销毁。
    parse(unsafe { take_string(gfs_app_rows(app)) })["data"].clone()
}

#[test]
fn fixture_snapshot_matches_the_mobile_contract() {
    let dir = temp_dir("fixture");
    let app = create(&dir, true);

    let snapshot = initial(app);
    assert_eq!(snapshot["ok"], true);
    assert_eq!(snapshot["version"], "0.1.0");
    assert_eq!(snapshot["pages"].as_array().unwrap().len(), 3);
    assert_eq!(snapshot["meta"]["fixture"], true);
    assert_eq!(snapshot["meta"]["page"], "repos");
    assert_eq!(snapshot["meta"]["theme"], "dark");
    assert_eq!(snapshot["meta"]["repoCount"], 500);
    assert_eq!(snapshot["meta"]["forkCount"], 416);
    assert_eq!(snapshot["meta"]["viewLen"], 416);
    assert_eq!(snapshot["meta"]["selectedIds"].as_array().unwrap().len(), 3);
    assert_eq!(snapshot["meta"]["activeTokenName"], "演示 Token");
    assert!(snapshot["meta"]["detail"].is_object());
    assert_eq!(snapshot["rows"]["rows"].as_array().unwrap().len(), 416);
    assert_eq!(
        snapshot["rows"]["tableRevision"],
        snapshot["meta"]["tableRevision"]
    );

    let table = rows(app);
    assert_eq!(table["rows"].as_array().unwrap().len(), 416);
    assert!(table["rows"][0]["statusKind"].is_string());

    assert_eq!(unsafe { gfs_app_scroll_target(app) }, -1);
    unsafe { gfs_app_destroy(app) };
}

#[test]
fn filtering_sorting_menu_and_tokens_round_trip() {
    let dir = temp_dir("commands");
    let app = create(&dir, true);

    call(app, "set_filter", json!({ "filter": "behind" }));
    let filtered = meta(app);
    assert!(filtered["viewLen"].as_u64().unwrap() > 0);
    assert!(filtered["viewLen"].as_u64().unwrap() < 500);
    assert!(filtered["counts"]["behind"].as_u64().unwrap() > 0);

    call(app, "clear_search", json!({}));
    call(app, "set_filter", json!({ "filter": "all" }));
    call(
        app,
        "set_sort",
        json!({ "key": "name", "descending": false }),
    );
    let sorted = meta(app);
    assert_eq!(sorted["sortKey"], "name");
    assert_eq!(sorted["sortDescending"], false);

    call(
        app,
        "open_repo_row_menu",
        json!({ "row_index": 0, "column": null, "x": 0.0, "y": 0.0 }),
    );
    let menu = meta(app);
    assert!(
        menu["menu"]["heading"]
            .as_str()
            .unwrap()
            .contains("sample-repo")
    );
    assert!(!menu["menu"]["items"].as_array().unwrap().is_empty());
    call(app, "close_table_menu", json!({}));
    assert!(meta(app)["menu"].is_null());

    let saved = call(
        app,
        "save_token",
        json!({ "name": "work", "value": "ghp_1234567890abcdef" }),
    );
    assert_eq!(saved["data"], true);
    let with_token = meta(app);
    assert_eq!(with_token["activeTokenName"], "work");
    let work = with_token["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .find(|token| token["name"] == "work")
        .expect("新 Token 应出现在快照中");
    assert_eq!(work["value"], Value::Null);
    assert_eq!(work["masked"], "ghp_••••cdef");

    let edit = call(
        app,
        "edit_token",
        json!({ "id": work["id"].as_str().unwrap() }),
    );
    assert_eq!(edit["data"]["name"], "work");
    assert_eq!(edit["data"]["value"], "ghp_1234567890abcdef");
    call(app, "cancel_edit_token", json!({}));

    let unknown = call(app, "does_not_exist", json!({}));
    assert_eq!(unknown["ok"], false);
    assert!(unknown["error"].as_str().unwrap().contains("未知"));

    unsafe { gfs_app_destroy(app) };
}

#[test]
fn token_vault_survives_a_new_process_instance() {
    let dir = temp_dir("vault");
    let app = create(&dir, true);
    let saved = call(
        app,
        "save_token",
        json!({ "name": "persisted", "value": "ghp_abcdefghijklmnop" }),
    );
    assert_eq!(saved["data"], true);
    unsafe { gfs_app_destroy(app) };

    let reopened = create(&dir, true);
    let snapshot = initial(reopened);
    let names: Vec<&str> = snapshot["meta"]["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|token| token["name"].as_str())
        .collect();
    assert!(names.contains(&"persisted"), "tokens = {names:?}");
    assert_eq!(snapshot["meta"]["activeTokenName"], "persisted");
    unsafe { gfs_app_destroy(reopened) };
}

#[test]
fn create_reports_configuration_errors_without_panicking() {
    let config = CString::new(
        json!({
            "vault_key": vec![1_u8; 32],
            "page": "repos",
            "fixture": true,
            "viewport_width": 390.0,
        })
        .to_string(),
    )
    .unwrap();
    let app = gfs_app_create(config.as_ptr());
    assert!(app.is_null());
    let error = unsafe { take_string(gfs_app_last_error()) };
    assert!(error.contains("Token 文件路径"), "error = {error}");
}
