use std::collections::BTreeSet;
use std::path::Path;

use mirui::render::font::Font;

static MISANS: &[u8] = include_bytes!("../resources/fonts/misans_ui.mirx");

fn collect_sources(dir: &Path, chars: &mut BTreeSet<char>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_sources(&path, chars);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = std::fs::read_to_string(&path).unwrap();
            for ch in source.chars() {
                if (ch as u32) >= 0x80 {
                    chars.insert(ch);
                }
            }
        }
    }
}

#[test]
fn mirx_font_covers_all_non_ascii_source_characters() {
    let mut chars = BTreeSet::new();
    collect_sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut chars,
    );
    let font = Font::from_mirx_with("MiSans UI", 12, MISANS, &mirx::reader::PayloadLimits::HOST)
        .expect("font decodes");
    let missing: Vec<char> = chars
        .into_iter()
        .filter(|ch| font.map_char(*ch).is_none())
        .collect();
    assert!(missing.is_empty(), "missing glyphs: {missing:?}");
}
