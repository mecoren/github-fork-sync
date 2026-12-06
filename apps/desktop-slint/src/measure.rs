//! 文本测量：与 Slint 渲染共用同一套 parley/fontique 字体栈（含 fonts.rs
//! 注册的展示族与 CJK 回退），用于表格列宽自适应、详情栏换行高度等
//! 界面外的度量。只测量、不渲染。

use std::cell::RefCell;

use parley::style::{FontFamily, FontFamilyName, FontWeight, LineHeight, StyleProperty};
use parley::{FontContext, LayoutContext};

type Brush = [u8; 4];

thread_local! {
    static CONTEXT: RefCell<Option<(FontContext, LayoutContext<Brush>)>> = const { RefCell::new(None) };
}

/// 在一个配置好的布局里测量；`max_width` 为 None 时单行不换行。
fn measure<R>(
    text: &str,
    family: &str,
    size: f32,
    weight: f32,
    line_height: f32,
    max_width: Option<f32>,
    read: impl FnOnce(&parley::Layout<Brush>) -> R,
) -> R {
    CONTEXT.with(|cell| {
        let mut guard = cell.borrow_mut();
        if guard.is_none() {
            let mut fonts = FontContext::new();
            // 复用 Slint 的字体集合：注册过的展示族与 CJK 回退都可见。
            fonts.collection = slint::fontique_012::shared_collection().clone();
            *guard = Some((fonts, LayoutContext::new()));
        }
        let (fonts, layouts) = guard.as_mut().expect("text context");
        let mut builder = layouts.ranged_builder(fonts, text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::Single(
            FontFamilyName::named(family),
        )));
        builder.push_default(StyleProperty::FontSize(size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
            line_height,
        )));
        let mut layout = builder.build(text);
        layout.break_all_lines(max_width);
        layout.align(parley::Alignment::Start, Default::default());
        read(&layout)
    })
}

/// 单行文字的宽度（向上取整，与 GPUI 的测量一致）。
pub fn text_width(text: &str, family: &str, size: f32, weight: f32) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    measure(text, family, size, weight, 1.4, None, |layout| {
        layout.width().ceil()
    })
}

/// 一段文字按给定宽度换行后的高度（向上取整，行高 1.4）。
pub fn block_height(text: &str, family: &str, size: f32, weight: f32, width: f32) -> f32 {
    block_height_with(text, family, size, weight, 1.4, width)
}

/// 与 [`block_height`] 相同，可指定行高倍数（对话框 1.6、Toast 1.45 等）。
pub fn block_height_with(
    text: &str,
    family: &str,
    size: f32,
    weight: f32,
    line_height: f32,
    width: f32,
) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    measure(
        text,
        family,
        size,
        weight,
        line_height,
        Some(width.max(1.)),
        |layout| layout.height().ceil(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_grows_with_text_and_height_wraps() {
        let empty = text_width("", "Segoe UI Variable Text", 13., 400.);
        assert_eq!(empty, 0.);
        let short = text_width("abc", "Segoe UI Variable Text", 13., 400.);
        let long = text_width("abcabcabc", "Segoe UI Variable Text", 13., 400.);
        assert!(short > 0. && long > short);
        // 换行高度随可用宽度变小而增大。
        let wide = block_height(
            "一段很长的中文描述文本，用来验证换行后的高度",
            "Segoe UI Variable Text",
            12.,
            400.,
            400.,
        );
        let narrow = block_height(
            "一段很长的中文描述文本，用来验证换行后的高度",
            "Segoe UI Variable Text",
            12.,
            400.,
            120.,
        );
        assert!(narrow >= wide);
        assert!(wide > 0.);
    }
}
