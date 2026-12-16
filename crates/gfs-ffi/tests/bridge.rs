//! 桥接层集成测试：用 fixture 模式跑通「加载 → 筛选 → 勾选 → 同步」全链路，
//! 确保 Flutter 端拿到的快照与 GPUI 端状态机行为一致。

use std::{
    fs,
    path::{Path, PathBuf},
};

use gfs_ffi::dto::AppConfig;
use gfs_ffi::{AppHandle, create_app};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gfs-ffi-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn fixture_app(dir: &Path) -> AppHandle {
    create_app(AppConfig {
        settings_path: Some(dir.join("settings.json").display().to_string()),
        vault_path: Some(dir.join("tokens.dat").display().to_string()),
        log_dir: Some(dir.join("logs").display().to_string()),
        vault_key: vec![7u8; 32],
        page: "repos".to_owned(),
        theme: None,
        fixture: true,
        viewport_width: 390.,
    })
    .expect("create app")
}

#[test]
fn fixture_snapshot_matches_the_desktop_contract() {
    let dir = temp_dir("snapshot");
    let app = fixture_app(&dir);

    let meta = app.meta();
    assert_eq!(meta.repo_count, 500);
    assert_eq!(meta.fork_count, 416);
    assert_eq!(meta.selected_count, 3);
    assert_eq!(meta.page, "repos");
    assert!(meta.fixture);
    // fixture 注入演示 Token。
    assert_eq!(meta.tokens.len(), 1);
    assert_eq!(meta.active_token_name.as_deref(), Some("演示 Token"));

    let rows = app.rows();
    assert_eq!(rows.rows.len() as u32, meta.view_len);
    assert_eq!(rows.table_revision, meta.table_revision);
    assert!(rows.rows.iter().any(|row| row.status_kind == "behind"));
    assert!(rows.rows.iter().any(|row| row.status_kind == "problem"));

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn filtering_sorting_and_selection_stay_in_sync() {
    let dir = temp_dir("flow");
    let app = fixture_app(&dir);

    let all = app.meta();
    app.set_filter("behind".to_owned());
    let behind = app.meta();
    assert!(behind.view_len > 0);
    assert!(behind.view_len < all.view_len);
    assert_eq!(behind.filter, "behind");
    assert_eq!(app.rows().rows.len(), behind.view_len as usize);

    app.set_filter("all".to_owned());
    app.set_only_forks(false);
    assert_eq!(app.meta().view_len, 500);
    app.set_only_forks(true);

    app.set_sort("name".to_owned(), false);
    let rows = app.rows().rows;
    // 名称列按 `owner/name`（full_name）不区分大小写排序，与 GPUI 一致。
    let order: Vec<_> = rows
        .iter()
        .map(|row| format!("{}/{}", row.owner, row.name).to_lowercase())
        .collect();
    let sorted = {
        let mut clone = order.clone();
        clone.sort();
        clone
    };
    assert_eq!(order, sorted);

    app.select_all_visible(true);
    let selected = app.meta();
    assert!(selected.all_visible_selected);
    assert_eq!(selected.visible_selected, selected.fork_count);
    app.select_all_visible(false);
    assert_eq!(app.meta().selected_count, 0);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn fixture_check_and_sync_produce_the_same_toasts_and_summary() {
    let dir = temp_dir("sync");
    let app = fixture_app(&dir);

    app.set_filter("all".to_owned());
    app.select_all_visible(true);
    app.check_status();
    let checked = app.meta();
    assert!(!checked.checking);
    let toast = checked.toast.expect("check toast");
    assert!(toast.text.contains("检查完成"));
    assert!(toast.text.contains("fixture 模拟"));

    app.request_sync();
    let dialog = app.meta().dialog.expect("sync dialog");
    assert_eq!(dialog.kind, "sync");
    assert_eq!(dialog.count, app.meta().selected_count);

    app.confirm_dialog();
    let meta = app.meta();
    let summary = meta.sync_summary;
    assert_eq!(
        summary.updated + summary.latest + summary.conflict + summary.failed,
        meta.selected_count
    );
    assert!(meta.toast.expect("sync toast").text.contains("同步完成"));

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn token_vault_round_trips_with_the_injected_key() {
    let dir = temp_dir("vault");
    let app = fixture_app(&dir);
    let saved = app.save_token("work".to_owned(), "ghp_bridge_test_value".to_owned());
    assert!(saved);

    let meta = app.meta();
    assert_eq!(meta.tokens.len(), 2);
    let token = meta
        .tokens
        .iter()
        .find(|token| token.name == "work")
        .expect("saved token");
    assert!(token.masked.contains('•'));
    assert!(token.value.is_none());

    app.toggle_reveal_token(token.id.clone());
    let revealed = app.meta();
    let token = revealed
        .tokens
        .iter()
        .find(|token| token.name == "work")
        .expect("saved token");
    assert_eq!(token.value.as_deref(), Some("ghp_bridge_test_value"));

    // 重新创建实例，验证 AES 密钥可以解开同一份 tokens.dat。
    drop(app);
    let reopened = fixture_app(&dir);
    assert!(
        reopened
            .meta()
            .tokens
            .iter()
            .any(|token| token.name == "work")
    );

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn startup_theme_is_temporary_and_empty_page_uses_saved_start_page() {
    let dir = temp_dir("startup");
    let settings_path = dir.join("settings.json");
    fs::write(&settings_path, r#"{"start_page":"settings"}"#).unwrap();
    let app = create_app(AppConfig {
        settings_path: Some(settings_path.display().to_string()),
        vault_path: Some(dir.join("tokens.dat").display().to_string()),
        log_dir: Some(dir.join("logs").display().to_string()),
        vault_key: vec![7u8; 32],
        page: String::new(),
        theme: Some("dark".to_owned()),
        fixture: true,
        viewport_width: 390.,
    })
    .expect("create app");

    let meta = app.meta();
    assert_eq!(meta.page, "settings");
    assert_eq!(meta.theme, "dark");
    assert_eq!(meta.name_summary, format!("{} 个仓库", meta.view_len));
    assert_eq!(meta.behind_summary, format!("{} 落后", meta.counts.behind));
    assert!(!meta.updated_summary.is_empty());

    app.set_page("repos".to_owned());
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
    assert_eq!(saved["theme"], "system");

    app.set_theme("light".to_owned());
    assert_eq!(app.meta().theme, "light");
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
    assert_eq!(saved["theme"], "light");
    let _ = fs::remove_dir_all(dir);
}
