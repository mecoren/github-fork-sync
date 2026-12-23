pub mod logger;

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

pub use gfs_skin::SkinPref;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    #[default]
    Repos,
    Tokens,
    Settings,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct SavedWindow {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

/// 仓库列表的全部列，不含固定在最左的选择列。
pub const REPO_COLUMN_KEYS: [&str; 5] = ["name", "status", "updated", "description", "homepage"];

/// 仓库列表的列布局：顺序、手动宽度、隐藏列与名称列填满开关。
/// 名称列恒为 `order` 的第一项且不可隐藏。
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TableLayout {
    /// 可见列的顺序（不含选择列）。
    pub order: Vec<String>,
    /// 手动设置的列宽；未设置的列使用默认宽度。
    pub widths: BTreeMap<String, f32>,
    /// 隐藏的列。
    pub hidden: Vec<String>,
    /// 是否自动分配宽度（关闭后名称列使用固定宽度）。
    #[serde(default = "default_true")]
    pub auto_width: bool,
    /// 自动宽度开启时，名称列是否吸收表格剩余宽度。
    #[serde(default = "default_true")]
    pub full_width: bool,
}

fn default_true() -> bool {
    true
}

impl Default for TableLayout {
    fn default() -> Self {
        Self {
            order: REPO_COLUMN_KEYS
                .iter()
                .map(|key| (*key).to_owned())
                .collect(),
            widths: BTreeMap::new(),
            hidden: Vec::new(),
            auto_width: true,
            full_width: false,
        }
    }
}

impl TableLayout {
    /// 清洗来自磁盘或旧版本的数据：丢弃未知列、去重、补齐缺失列、
    /// 名称列置首，并把列宽限制在可拖动范围内。
    pub fn sanitize(&mut self) {
        let known = |key: &str| REPO_COLUMN_KEYS.contains(&key);
        let mut seen = Vec::new();
        self.order.retain(|key| {
            if !known(key) || seen.iter().any(|seen| seen == key) {
                return false;
            }
            seen.push(key.clone());
            true
        });
        for key in REPO_COLUMN_KEYS {
            if !seen.iter().any(|seen| seen == key) {
                self.order.push(key.to_owned());
            }
        }
        if let Some(position) = self.order.iter().position(|key| key == "name") {
            let name = self.order.remove(position);
            self.order.insert(0, name);
        }

        self.widths
            .retain(|key, width| known(key) && width.is_finite());
        for width in self.widths.values_mut() {
            *width = width.clamp(60., 900.);
        }

        let mut hidden = Vec::new();
        self.hidden.retain(|key| {
            if !known(key) || key == "name" || hidden.iter().any(|hidden| hidden == key) {
                return false;
            }
            hidden.push(key.clone());
            true
        });
    }

    pub fn is_hidden(&self, key: &str) -> bool {
        self.hidden.iter().any(|hidden| hidden == key)
    }

    pub fn width(&self, key: &str) -> Option<f32> {
        self.widths.get(key).copied()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemePref,
    /// 整套视觉皮肤；与明暗外观相互独立。缺失时回退默认皮肤。
    pub skin: SkinPref,
    pub font_scale: f32,
    pub concurrency: usize,
    pub nav_expanded: bool,
    pub details_shown: bool,
    pub details_width: f32,
    pub window: Option<SavedWindow>,
    pub start_page: Page,
    pub repo_table: TableLayout,
    /// 打开外部链接使用的浏览器可执行文件；`None` 表示跟随系统默认浏览器。
    pub open_browser: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePref::System,
            skin: SkinPref::default(),
            font_scale: 1.0,
            concurrency: 4,
            nav_expanded: true,
            details_shown: true,
            details_width: 348.,
            window: None,
            start_page: Page::Repos,
            repo_table: TableLayout::default(),
            open_browser: None,
        }
    }
}

impl Settings {
    pub fn clamp(&mut self) {
        self.font_scale = self.font_scale.clamp(0.8, 1.5);
        self.concurrency = self.concurrency.clamp(2, 8);
        self.details_width = self.details_width.clamp(300., 560.);
        self.repo_table.sanitize();
        if self
            .open_browser
            .as_deref()
            .is_some_and(|exe| exe.trim().is_empty())
        {
            self.open_browser = None;
        }
    }
}

pub struct SettingsStore {
    path: PathBuf,
    pub value: Settings,
}

impl SettingsStore {
    /// 测试用：不读写用户的设置文件，只持有给定值。
    #[doc(hidden)]
    pub fn for_tests(value: Settings) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "github-fork-sync-test-settings-{}-{}.json",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        Self { path, value }
    }

    pub fn load() -> (Self, Option<String>) {
        Self::load_from(config_dir().join("settings.json"))
    }

    /// 从指定文件加载；移动端由 FFI 传入应用沙盒内的路径。
    pub fn load_from(path: PathBuf) -> (Self, Option<String>) {
        let mut warning = None;
        let value = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
                Ok(mut settings) => {
                    settings.clamp();
                    settings
                }
                Err(error) => {
                    let backup = backup_path(&path);
                    let _ = fs::rename(&path, &backup);
                    warning = Some(format!(
                        "设置文件无法读取，已备份为 {}：{error}",
                        backup.display()
                    ));
                    Settings::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(error) => {
                warning = Some(format!("设置文件读取失败：{error}"));
                Settings::default()
            }
        };
        (Self { path, value }, warning)
    }

    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&self.value)?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(&temp, &self.path)?;
        Ok(())
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let stamp = time::OffsetDateTime::now_utc().unix_timestamp();
    path.with_extension(format!("json.bak-{stamp}"))
}

/// 设置目录。桌面端仍是 `%APPDATA%\github-fork-sync`；
/// `GFS_CONFIG_DIR` 供测试与移动端在无 APPDATA 的环境里覆盖。
pub fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("GFS_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("github-fork-sync")
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join("github-fork-sync")
    }
}

/// 日志目录。桌面端仍是 `%LOCALAPPDATA%\github-fork-sync\logs`。
pub fn log_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("GFS_LOG_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("github-fork-sync")
            .join("logs")
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join("github-fork-sync").join("logs")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let settings = Settings::default();
        assert_eq!(settings.concurrency, 4);
        assert_eq!(settings.theme, ThemePref::System);
        assert!(settings.skin.is_default());
        assert_eq!(settings.start_page, Page::Repos);
    }

    #[test]
    fn clamps_user_values() {
        let mut settings = Settings {
            concurrency: 99,
            font_scale: 9.,
            details_width: 10.,
            ..Settings::default()
        };
        settings.clamp();
        assert_eq!(settings.concurrency, 8);
        assert_eq!(settings.font_scale, 1.5);
        assert_eq!(settings.details_width, 300.);
    }

    #[test]
    fn blank_browser_falls_back_to_system_default() {
        let mut settings = Settings {
            open_browser: Some("  ".into()),
            ..Settings::default()
        };
        settings.clamp();
        assert!(settings.open_browser.is_none());
    }

    #[test]
    fn older_settings_without_skin_fall_back_to_default() {
        let parsed: Settings = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
        assert_eq!(parsed.skin, SkinPref::default());
        assert_eq!(parsed.theme, ThemePref::Dark);
    }

    #[test]
    fn unknown_skin_ids_are_preserved() {
        let parsed: Settings = serde_json::from_str(r#"{"skin":"future-skin"}"#).unwrap();
        assert_eq!(parsed.skin.as_str(), "future-skin");
        let json = serde_json::to_string(&parsed).unwrap();
        assert!(json.contains(r#""skin":"future-skin""#));
    }

    #[test]
    fn round_trips_settings_json() {
        let settings = Settings {
            theme: ThemePref::Dark,
            skin: SkinPref::nothing(),
            concurrency: 8,
            ..Settings::default()
        };
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains(r#""skin":"nothing""#));
        let parsed: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.theme, ThemePref::Dark);
        assert_eq!(parsed.skin, SkinPref::nothing());
        assert_eq!(parsed.concurrency, 8);
        assert!(!parsed.repo_table.full_width);
    }

    #[test]
    fn table_layout_cleans_unknown_and_duplicate_keys() {
        let mut layout = TableLayout {
            order: vec![
                "status".into(),
                "status".into(),
                "bogus".into(),
                "name".into(),
            ],
            widths: BTreeMap::from([("status".into(), 5.), ("bogus".into(), 300.)]),
            hidden: vec!["name".into(), "description".into(), "description".into()],
            auto_width: true,
            full_width: true,
        };
        layout.sanitize();
        assert_eq!(layout.order.first().map(String::as_str), Some("name"));
        assert_eq!(layout.order.len(), REPO_COLUMN_KEYS.len());
        assert!(layout.order.iter().any(|key| key == "homepage"));
        assert!(!layout.widths.contains_key("bogus"));
        assert_eq!(layout.width("status"), Some(60.));
        assert_eq!(layout.hidden, vec!["description"]);
    }

    #[test]
    fn older_layouts_default_auto_width_on() {
        let layout: TableLayout =
            serde_json::from_str(r#"{"order":["name"],"widths":{},"hidden":[],"full_width":true}"#)
                .unwrap();
        assert!(layout.auto_width);
        assert!(layout.full_width);
        assert!(!TableLayout::default().full_width);
    }

    #[test]
    fn table_layout_keeps_the_name_column_visible() {
        let mut layout = TableLayout {
            hidden: vec!["name".into()],
            ..TableLayout::default()
        };
        layout.sanitize();
        assert!(!layout.is_hidden("name"));
    }
}
