//! 桥接层集成测试：用 fixture 模式跑通「加载 → 筛选 → 勾选 → 同步」全链路，
//! 并验证 JNI 使用的 JSON 命令契约。

use std::{
    fs,
    path::{Path, PathBuf},
};

use gfs_bridge::{AppConfig, AppHandle, Command, create_app};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gfs-bridge-{name}-{}-{}",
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
    app.command(Command::SetFilter {
        filter: "behind".to_owned(),
    });
    let behind = app.meta();
    assert!(behind.view_len > 0);
    assert!(behind.view_len < all.view_len);
    assert_eq!(behind.filter, "behind");
    assert_eq!(app.rows().rows.len(), behind.view_len as usize);

    app.command(Command::SetFilter {
        filter: "all".to_owned(),
    });
    app.command(Command::SetOnlyForks { only_forks: false });
    assert_eq!(app.meta().view_len, 500);
    app.command(Command::SetOnlyForks { only_forks: true });

    app.command(Command::SetSort {
        key: "name".to_owned(),
        descending: false,
    });
    let rows = app.rows().rows;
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

    app.command(Command::SelectAllVisible { checked: true });
    let selected = app.meta();
    assert!(selected.all_visible_selected);
    assert_eq!(selected.visible_selected, selected.fork_count);
    app.command(Command::SelectAllVisible { checked: false });
    assert_eq!(app.meta().selected_count, 0);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn fixture_check_and_sync_produce_the_same_toasts_and_summary() {
    let dir = temp_dir("sync");
    let app = fixture_app(&dir);

    app.command(Command::SetFilter {
        filter: "all".to_owned(),
    });
    app.command(Command::SelectAllVisible { checked: true });
    app.command(Command::CheckStatus);
    let checked = app.meta();
    assert!(!checked.checking);
    let toast = checked.toast.expect("check toast");
    assert!(toast.text.contains("检查完成"));
    assert!(toast.text.contains("fixture 模拟"));

    app.command(Command::RequestSync);
    let dialog = app.meta().dialog.expect("sync dialog");
    assert_eq!(dialog.kind, "sync");
    assert_eq!(dialog.count, app.meta().selected_count);

    app.command(Command::ConfirmDialog);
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
    let saved = app.command(Command::SaveToken {
        name: "work".to_owned(),
        value: "ghp_bridge_test_value".to_owned(),
    });
    assert_eq!(saved, serde_json::Value::Bool(true));

    let meta = app.meta();
    assert_eq!(meta.tokens.len(), 2);
    let token = meta
        .tokens
        .iter()
        .find(|token| token.name == "work")
        .expect("saved token");
    assert!(token.masked.contains('•'));
    assert!(token.value.is_none());

    app.command(Command::ToggleRevealToken {
        id: token.id.clone(),
    });
    let revealed = app.meta();
    let token = revealed
        .tokens
        .iter()
        .find(|token| token.name == "work")
        .expect("saved token");
    assert_eq!(token.value.as_deref(), Some("ghp_bridge_test_value"));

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
fn json_commands_match_the_jni_contract() {
    let dir = temp_dir("json");
    let app = fixture_app(&dir);

    let result = app
        .command_json(r#"{"type":"set_filter","filter":"behind"}"#)
        .expect("parse command");
    assert!(result.is_none());
    assert_eq!(app.meta().filter, "behind");

    let result = app
        .command_json(r#"{"type":"save_token","name":"json","value":"ghp_json"}"#)
        .expect("save token");
    assert_eq!(result.as_deref(), Some("true"));

    let config: serde_json::Value =
        serde_json::from_str(&gfs_bridge::api::app_config_json()).expect("config json");
    assert_eq!(config["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(config["pages"].as_array().unwrap().len(), 3);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn startup_theme_is_temporary_and_empty_page_uses_saved_start_page() {
    let dir = temp_dir("startup");
    let settings_path = dir.join("settings.json");
    fs::write(&settings_path, r#"{"start_page":"tokens"}"#).unwrap();
    let app = create_app(AppConfig {
        settings_path: Some(settings_path.display().to_string()),
        vault_path: Some(dir.join("tokens.dat").display().to_string()),
        log_dir: Some(dir.join("logs").display().to_string()),
        vault_key: vec![7u8; 32],
        page: String::new(),
        theme: Some("dark".to_owned()),
        fixture: true,
        viewport_width: 1180.,
    })
    .expect("create app");

    let meta = app.meta();
    assert_eq!(meta.page, "tokens");
    assert_eq!(meta.theme, "dark");
    assert_eq!(meta.name_summary, format!("{} 个仓库", meta.view_len));

    // 保存其他设置时，临时主题不应被写入设置文件。
    app.command(Command::SetPage {
        page: "repos".to_owned(),
    });
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
    assert_eq!(saved["theme"], "system");
    assert_eq!(saved["start_page"], "repos");

    // 显式切换主题结束临时覆盖并落盘。
    app.command(Command::SetTheme {
        theme: "light".to_owned(),
    });
    assert_eq!(app.meta().theme, "light");
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(&settings_path).unwrap()).unwrap();
    assert_eq!(saved["theme"], "light");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn applying_column_widths_clamps_to_supported_range() {
    let dir = temp_dir("widths");
    let app = fixture_app(&dir);
    app.command(Command::ApplyColumnWidths {
        widths: vec![36., f64::NAN, 10., 5000., 50., 80.],
    });
    let meta = app.meta();
    let width = |key: &str| {
        meta.columns
            .iter()
            .find(|column| column.key == key)
            .unwrap()
            .width
    };
    assert_eq!(width("name"), 280.);
    assert_eq!(width("status"), 90.);
    assert_eq!(width("updated"), 240.);
    assert_eq!(width("description"), 120.);
    assert_eq!(width("homepage"), 80.);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn fixture_load_repos_reloads_local_rows_without_network() {
    let dir = temp_dir("fixture-reload");
    let app = fixture_app(&dir);
    app.command(Command::LoadRepos);
    let meta = app.meta();
    assert!(meta.fixture);
    assert!(!meta.loading);
    assert_eq!(meta.repo_count, 500);
    assert_eq!(meta.fork_count, 416);
    assert_eq!(meta.page, "repos");
    assert_eq!(
        meta.toast.as_ref().map(|toast| toast.text.as_str()),
        Some("已加载 500 条模拟仓库（fixture 模式）")
    );
    let _ = fs::remove_dir_all(dir);
}
