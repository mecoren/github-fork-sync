//! 与 Blitz 0.3 同一 parley 版本的文本测量。
//!
//! 列宽自适应与分段胶囊定位都需要和真实渲染一致的字宽；`Dioxus Native`
//! 没有向组件暴露 DOM 的文本布局结果，这里复用 Blitz 依赖的 parley 0.13
//! 字体栈做一次性测量，避免继续使用 ASCII/全角字符的启发式估算。

use std::borrow::Cow;
use std::cell::RefCell;

use parley_013::{FontContext, FontFamily, FontWeight, LayoutContext, StyleProperty};

thread_local! {
    /// 字体集合只加载一次；parley 的上下文不可跨线程共享。
    static MEASURE: RefCell<Option<(FontContext, LayoutContext)>> = const { RefCell::new(None) };
}

/// 与 `theme.rs` 的 SANS 字体栈保持一致。
const FONT_STACK: &str =
    "Segoe UI Variable Text, Segoe UI, Microsoft YaHei UI, Yu Gothic UI, Meiryo, Segoe UI Symbol";

/// 单行文本的逻辑宽度；字体加载失败时返回 `None`，调用方退回启发式估算。
pub fn text_width(text: &str, size: f32) -> Option<f32> {
    if text.is_empty() {
        return Some(0.0);
    }
    MEASURE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some((FontContext::new(), LayoutContext::new()));
        }
        let (font_cx, layout_cx) = slot.as_mut()?;
        let mut builder = layout_cx.ranged_builder(font_cx, text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::Source(
            Cow::Borrowed(FONT_STACK),
        )));
        builder.push_default(StyleProperty::FontSize(size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::NORMAL));
        let mut layout = builder.build(text);
        layout.break_all_lines(None);
        Some(layout.width())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_non_empty_text_and_handles_empty() {
        assert_eq!(text_width("", 13.0), Some(0.0));
        let width = text_width("GitHub Fork 同步", 13.0).expect("system font stack");
        assert!(width > 0.0);
    }
}
