use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use egui::{FontData, FontDefinitions, FontFamily, FontId};

use crate::theme::{FAMILY_DISPLAY, FAMILY_MONO, FAMILY_SANS};

#[derive(Clone, Debug, Default)]
pub struct FontReport {
    pub sans: Option<String>,
    pub chinese: Option<String>,
    pub japanese: Option<String>,
    pub mono: Option<String>,
}

struct LoadedFont {
    key: String,
    bytes: Vec<u8>,
    index: u32,
}

fn fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Windows"))
        .join("Fonts")
}

fn read_font(names: &[&str]) -> Option<(String, Vec<u8>)> {
    let dir = fonts_dir();
    for name in names {
        let path = dir.join(name);
        if let Ok(bytes) = std::fs::read(&path) {
            return Some((name.to_string(), bytes));
        }
    }
    None
}

/// 在 TTC 集合中按家族名精确选择 face；找不到时返回 0。
fn face_index(data: &[u8], families: &[&str]) -> u32 {
    let count = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    for index in 0..count {
        let Ok(face) = ttf_parser::Face::parse(data, index) else {
            continue;
        };
        for name in face.names() {
            if name.name_id != ttf_parser::name_id::FAMILY
                && name.name_id != ttf_parser::name_id::TYPOGRAPHIC_FAMILY
            {
                continue;
            }
            let Some(value) = name.to_string() else {
                continue;
            };
            if families
                .iter()
                .any(|family| value.eq_ignore_ascii_case(family))
            {
                return index;
            }
        }
    }
    0
}

fn load_font(key: &str, names: &[&str], collection_families: &[&str]) -> Option<LoadedFont> {
    let (_, bytes) = read_font(names)?;
    let index = if ttf_parser::fonts_in_collection(&bytes).is_some() {
        face_index(&bytes, collection_families)
    } else {
        0
    };
    Some(LoadedFont {
        key: key.to_owned(),
        bytes,
        index,
    })
}

fn insert_font(defs: &mut FontDefinitions, font: &LoadedFont) {
    let mut data = FontData::from_owned(font.bytes.clone());
    data.index = font.index;
    defs.font_data.insert(font.key.clone(), Arc::new(data));
}

fn family(name: &str) -> FontFamily {
    FontFamily::Name(Arc::from(name))
}

pub fn install(ctx: &egui::Context) -> FontReport {
    install_with_japanese(ctx, false)
}

/// 日文字体（Yu Gothic UI / Meiryo）体积较大。启动时先不加载，
/// 只有当仓库数据中真的出现日文假名时才按需重新安装字体，兼顾内存与功能。
pub fn install_with_japanese(ctx: &egui::Context, include_japanese: bool) -> FontReport {
    // 保留 egui 内置字体作为最终兜底，避免任何系统字体缺失时文本系统为空。
    let mut defs = FontDefinitions::default();
    if std::env::var_os("GFS_NO_FONTS").is_some() {
        // 仅用于性能排查：跳过系统字体加载，验证字体文件对内存的影响。
        ctx.set_fonts(defs);
        return FontReport::default();
    }
    let builtin_chain = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let no_cjk = std::env::var_os("GFS_NO_CJK").is_some();
    let sans = load_font("segui", &["SegUIVar.ttf", "segoeui.ttf"], &[]);
    let chinese = if no_cjk {
        None
    } else {
        load_font(
            "yahei",
            &["msyh.ttc", "Deng.ttf", "simhei.ttf"],
            &[
                "Microsoft YaHei UI",
                "Microsoft YaHei",
                "DengXian",
                "SimHei",
            ],
        )
    };
    let japanese = if no_cjk || !include_japanese {
        None
    } else {
        load_font(
            "japanese",
            &["YuGothR.ttc", "meiryo.ttc"],
            &["Yu Gothic UI", "Yu Gothic", "Meiryo"],
        )
    };
    let symbol = load_font("symbol", &["seguisym.ttf"], &[]);
    let mono = load_font(
        "mono",
        &["CascadiaMono.ttf", "CascadiaCode.ttf", "consola.ttf"],
        &["Cascadia Mono", "Cascadia Code", "Consolas"],
    );

    let mut report = FontReport::default();
    let mut chain = Vec::new();
    for font in [&sans, &chinese, &japanese, &symbol].into_iter().flatten() {
        insert_font(&mut defs, font);
        chain.push(font.key.clone());
    }
    chain.extend(builtin_chain.iter().cloned());
    if chain.is_empty() {
        chain.push("fallback".into());
    }
    defs.families.insert(family(FAMILY_SANS), chain.clone());
    defs.families.insert(family(FAMILY_DISPLAY), chain.clone());
    if let Some(font) = &mono {
        insert_font(&mut defs, font);
        defs.families
            .insert(family(FAMILY_MONO), vec![font.key.clone()]);
        report.mono = Some(font.key.clone());
    } else {
        defs.families.insert(family(FAMILY_MONO), chain.clone());
    }
    ctx.set_fonts(defs);

    report.sans = sans.map(|font| format!("{}#{}", font.key, font.index));
    report.chinese = chinese.map(|font| format!("{}#{}", font.key, font.index));
    report.japanese = japanese.map(|font| format!("{}#{}", font.key, font.index));
    if let Some(font) = mono {
        report.mono = Some(format!("{}#{}", font.key, font.index));
    }
    log::info!(
        "fonts: sans={:?} chinese={:?} japanese={:?} mono={:?}",
        report.sans,
        report.chinese,
        report.japanese,
        report.mono
    );
    report
}

pub fn contains_japanese(text: &str) -> bool {
    text.chars()
        .any(|ch| matches!(ch as u32, 0x3040..=0x30ff | 0x31f0..=0x31ff | 0x3400..=0x4dbf))
}

pub fn text_width(ctx: &egui::Context, text: &str, font: FontId) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    ctx.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
            .size()
            .x
    })
    .ceil()
}

#[allow(dead_code)]
pub fn font_file_exists(name: &str) -> bool {
    let path: &Path = &fonts_dir().join(name);
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_prefers_system_fonts() {
        // 该测试只验证候选路径解析不会 panic；CI 无字体时应容忍缺失。
        let _ = read_font(&["segoeui.ttf", "SegUIVar.ttf"]);
    }

    #[test]
    fn ttc_face_lookup_returns_a_valid_index() {
        if let Some((_, bytes)) = read_font(&["msyh.ttc"]) {
            let index = face_index(&bytes, &["Microsoft YaHei UI"]);
            assert!(ttf_parser::Face::parse(&bytes, index).is_ok());
        }
    }

    #[test]
    fn family_names_are_stable() {
        assert_eq!(FAMILY_SANS, "gfs-sans");
        assert_eq!(FAMILY_DISPLAY, "gfs-display");
        assert_eq!(FAMILY_MONO, "gfs-mono");
    }
}
