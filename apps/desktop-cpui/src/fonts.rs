//! 字体安装：与 GPUI 在 Windows 上的实际渲染面逐项对齐。
//!
//! GPUI 经 DirectWrite 按「族名 + 字重」命中命名实例。实测：
//! - 正文 `Segoe UI Variable Text` 400 → wght=400，opsz 取字体默认值 10.5；
//! - 展示字 `Segoe UI Variable Display` 330 → 命中 Semilight 实例 wght≈350、opsz=36。
//!
//! CPUI 的字体栈（HarfRust + Skrifa）只能设置 wght，不能设置 opsz。因此这里在
//! 运行时改写系统 SegUIVar.ttf：把 avar 表改成 opsz 轴恒定映射到最大端（36），
//! 再换私有族名后注册为两个栈（Display 400 / Metric 350）。
//!
//! 相关做法沿用仓库 Slint 端已验证的 `fonts.rs`；字体始终从系统读取，不打包分发。

use std::path::PathBuf;

use cpui::{FontKind, FontSet, FontSpec, FontStack, FontWeight};

pub const DISPLAY_FAMILY: &str = "GFS Variable Disp";
const SYSTEM_FAMILY: &str = "Segoe UI Variable";

/// avar 的版本头：major=1、minor=0，随后是轴数。
const AVAR_HEADER: [u8; 6] = [0, 1, 0, 0, 0, 2];

pub struct Fonts {
    pub set: FontSet,
    /// 展示族（opsz=36），常规权重。
    pub display: FontKind,
    /// 展示族，指标数字使用的 350 权重。
    pub metric: FontKind,
    /// 是否成功安装私有展示族；失败时两个 kind 都回退到 Ui。
    pub display_installed: bool,
}

pub fn install() -> Fonts {
    let mut set = FontSet::default();
    set.ui = vec![
        // 「Segoe UI Variable Text」不是可查族名，直接使用系统变量字体文件。
        FontSpec::Path(PathBuf::from(sans_path())),
        FontSpec::Name(SYSTEM_FAMILY.into()),
        FontSpec::Name("Microsoft YaHei UI".into()),
        FontSpec::Name("Segoe UI".into()),
        FontSpec::Name("Segoe UI Symbol".into()),
    ];
    set.mono = vec![
        FontSpec::Name("Cascadia Mono".into()),
        FontSpec::Name("Consolas".into()),
    ];
    set.cjk_language = Some("zh-cn".into());

    match display_font() {
        Ok(bytes) => {
            let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
            let display = set.add(FontStack::proportional(vec![FontSpec::Bytes(bytes)]));
            let metric = set
                .add(FontStack::proportional(vec![FontSpec::Bytes(bytes)]).weight(FontWeight(350)));
            Fonts {
                set,
                display,
                metric,
                display_installed: true,
            }
        }
        Err(error) => {
            log::warn!("display font: {error}");
            Fonts {
                set,
                display: FontKind::Ui,
                metric: FontKind::Ui,
                display_installed: false,
            }
        }
    }
}

fn sans_path() -> String {
    fonts_dir().join("SegUIVar.ttf").display().to_string()
}

fn fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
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
fn patch_avar(data: &mut [u8]) -> Result<(), String> {
    let (offset, length) = table(data, b"avar").ok_or("SegUIVar.ttf has no avar table")?;
    let mut avar = AVAR_HEADER.to_vec();
    push_segment_map(&mut avar, &[(-1., -1.), (0., 0.), (1., 1.)]);
    push_segment_map(&mut avar, &[(-1., 1.), (1., 1.)]);
    if avar.len() > length {
        return Err("avar table is too small to patch".into());
    }
    data[offset..offset + avar.len()].copy_from_slice(&avar);
    data[offset + avar.len()..offset + length].fill(0);
    Ok(())
}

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
    if SYSTEM_FAMILY.encode_utf16().count() != DISPLAY_FAMILY.encode_utf16().count() {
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
            text.copy_from_slice(&encoded(DISPLAY_FAMILY));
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
        let mut data = vec![0u8; 28];
        data[4..6].copy_from_slice(&1u16.to_be_bytes());
        data[12..16].copy_from_slice(b"avar");
        data[20..24].copy_from_slice(&28u32.to_be_bytes());
        data[24..28].copy_from_slice(&44u32.to_be_bytes());
        assert_eq!(table(&data, b"avar"), Some((28, 44)));
        assert_eq!(table(&data, b"name"), None);
    }

    #[test]
    fn family_names_are_the_same_length() {
        assert_eq!(
            SYSTEM_FAMILY.encode_utf16().count(),
            DISPLAY_FAMILY.encode_utf16().count()
        );
    }

    #[test]
    fn system_variable_font_can_be_patched() {
        if !fonts_dir().join("SegUIVar.ttf").is_file() {
            return;
        }
        let patched = display_font().expect("patch display font");
        assert_eq!(&patched[0..4], b"\0\x01\0\0");
        assert!(patched.len() > 100_000);
    }

    #[test]
    fn font_set_installs_display_and_cjk_fallback() {
        let fonts = install();
        assert!(fonts.set.ui.iter().any(|spec| matches!(
            spec,
            FontSpec::Path(path) if path.ends_with("SegUIVar.ttf")
        )));
        if fonts.display_installed {
            assert_ne!(fonts.display, FontKind::Ui);
            assert_ne!(fonts.metric, FontKind::Ui);
        }
    }
}
