//! 字体安装：与 GPUI 在 Windows 上的实际渲染面逐项对齐。
//!
//! GPUI 经 DirectWrite 按「族名 + 字重」命中命名实例。实测（见设计文档）：
//! - 正文 `Segoe UI Variable Text` 400 → wght=400，opsz 取字体默认值 10.5；
//! - 展示字 `Segoe UI Variable Display` 330 → 命中 Semilight 实例 wght=350、opsz=36。
//!
//! Slint 的字体栈（fontique + skrifa）只能设置 wght，不能设置 opsz。所以这里在
//! 运行时改写系统 SegUIVar.ttf：把 avar 表改成 opsz 轴恒定映射到最大端（36），
//! 再把族名换成私有名后注册。请求字重 350 时，两个引擎得到同一个设计坐标。

use std::{path::PathBuf, sync::Arc};

use slint::fontique_012::{fontique, shared_collection};

use crate::theme::FAMILY_DISPLAY;

/// avar 的版本头：major=1、minor=0，随后是轴数。
const AVAR_HEADER: [u8; 6] = [0, 1, 0, 0, 0, 2];

pub fn install() -> Result<(), String> {
    let mut collection = shared_collection();
    if std::env::var_os("GFS_NO_FONTS").is_none() {
        let display = display_font()?;
        collection.register_fonts(fontique::Blob::new(Arc::new(display)), None);
    }
    if std::env::var_os("GFS_NO_CJK").is_some() {
        return Ok(());
    }
    // GPUI 的回退链是 Segoe UI → Microsoft YaHei UI → Yu Gothic UI → Meiryo →
    // Segoe UI Symbol；对汉字、假名、谚文实际总是先落到微软雅黑 UI。
    // fontique 的自定义回退优先于系统回退，这里按同一口径固定下来。
    let Some(yahei) = collection.family_id("Microsoft YaHei UI") else {
        return Err("Microsoft YaHei UI is not installed".into());
    };
    for script in [b"Hani", b"Hira", b"Kana", b"Hang", b"Bopo"] {
        collection.set_fallbacks(
            fontique::FallbackKey::new(fontique::Script::from_bytes(*script), None),
            [yahei].into_iter(),
        );
    }
    Ok(())
}

/// 日文字体不在启动时加载；仓库数据里出现假名时再补装，兼顾内存与功能。
pub fn contains_japanese(text: &str) -> bool {
    text.chars()
        .any(|ch| matches!(ch as u32, 0x3040..=0x30ff | 0x31f0..=0x31ff | 0x3400..=0x4dbf))
}

fn fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Windows"))
        .join("Fonts")
}

fn display_font() -> Result<Vec<u8>, String> {
    let path = fonts_dir().join("SegUIVar.ttf");
    let mut data = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    patch_avar(&mut data)?;
    patch_family_name(&mut data)?;
    Ok(data)
}

/// 在 sfnt 表目录里查表，返回 (偏移, 长度)。
fn table(data: &[u8], tag: &[u8; 4]) -> Option<(usize, usize)> {
    let count = u16::from_be_bytes(data.get(4..6)?.try_into().ok()?) as usize;
    (0..count).find_map(|index| {
        let record = data.get(12 + index * 16..28 + index * 16)?;
        if record[0..4] != *tag {
            return None;
        }
        let offset = u32::from_be_bytes(record[8..12].try_into().ok()?) as usize;
        let length = u32::from_be_bytes(record[12..16].try_into().ok()?) as usize;
        Some((offset, length))
    })
}

/// 把 avar 改成「wght 恒等映射，opsz 恒映射到 +1.0」。
/// 系统字体原有的映射在 wght ±0.5 范围内是恒等的，所以这里不改 wght 的结果。
fn patch_avar(data: &mut [u8]) -> Result<(), String> {
    let (offset, length) = table(data, b"avar").ok_or("SegUIVar.ttf has no avar table")?;
    let mut avar = AVAR_HEADER.to_vec();
    push_segment_map(&mut avar, &[(-1., -1.), (0., 0.), (1., 1.)]);
    push_segment_map(&mut avar, &[(-1., 1.), (1., 1.)]);
    if avar.len() > length {
        return Err("avar table is too small to patch".into());
    }
    data[offset..offset + avar.len()].copy_from_slice(&avar);
    // 表尾清零，避免旧映射的残余字节被当成多余内容。
    data[offset + avar.len()..offset + length].fill(0);
    Ok(())
}

/// 追加一条轴映射：uint16 对数，随后每对是两个 F2Dot14（from, to）。
fn push_segment_map(avar: &mut Vec<u8>, pairs: &[(f32, f32)]) {
    avar.extend_from_slice(&(pairs.len() as u16).to_be_bytes());
    for (from, to) in pairs {
        for value in [*from, *to] {
            let fixed = (value.clamp(-2., 2.) * 16384.).round() as i16;
            avar.extend_from_slice(&fixed.to_be_bytes());
        }
    }
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes(bytes[at..at + 2].try_into().expect("aligned u16"))
}

/// 把族名记录（nameID 1 / 4 / 16 / 21 / 22）改成私有族名，避免注册的字体
/// 遮蔽系统的「Segoe UI Variable」。新旧名称等长，可以原位覆盖。
fn patch_family_name(data: &mut [u8]) -> Result<(), String> {
    const SYSTEM_FAMILY: &str = "Segoe UI Variable";
    if SYSTEM_FAMILY.encode_utf16().count() != FAMILY_DISPLAY.encode_utf16().count() {
        return Err("private family name must be as long as the system one".into());
    }
    let (offset, length) = table(data, b"name").ok_or("SegUIVar.ttf has no name table")?;
    let name = &mut data[offset..offset + length];
    let count = u16_at(name, 2) as usize;
    let strings = u16_at(name, 4) as usize;
    for index in 0..count {
        let record = 6 + index * 12;
        let platform = u16_at(name, record);
        let name_id = u16_at(name, record + 6);
        let start = strings + u16_at(name, record + 10) as usize;
        if !matches!(name_id, 1 | 4 | 16 | 21 | 22) {
            continue;
        }
        let Some(text) = name.get_mut(start..start + u16_at(name, record + 8) as usize) else {
            continue;
        };
        // Mac 记录用单字节 Roman，Windows 记录用 UTF-16BE。
        let encoded = |family: &str| match platform {
            3 => family.encode_utf16().flat_map(u16::to_be_bytes).collect(),
            _ => family.as_bytes().to_vec(),
        };
        if *text == encoded(SYSTEM_FAMILY) {
            text.copy_from_slice(&encoded(FAMILY_DISPLAY));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_map_is_written_as_pairs() {
        let mut avar = AVAR_HEADER.to_vec();
        push_segment_map(&mut avar, &[(-1., 1.), (1., 1.)]);
        assert_eq!(
            avar,
            [0, 1, 0, 0, 0, 2, 0, 2, 0xC0, 0, 0x40, 0, 0x40, 0, 0x40, 0]
        );
    }

    #[test]
    fn table_directory_is_parsed() {
        // 1 张表：标签 avar，偏移 28，长度 44。
        let mut data = vec![0u8; 28];
        data[4..6].copy_from_slice(&1u16.to_be_bytes());
        data[12..16].copy_from_slice(b"avar");
        data[20..24].copy_from_slice(&28u32.to_be_bytes());
        data[24..28].copy_from_slice(&44u32.to_be_bytes());
        assert_eq!(table(&data, b"avar"), Some((28, 44)));
        assert_eq!(table(&data, b"name"), None);
    }

    #[test]
    fn detects_japanese() {
        assert!(contains_japanese("リポジトリ"));
        assert!(!contains_japanese("仓库 repo"));
    }
}
