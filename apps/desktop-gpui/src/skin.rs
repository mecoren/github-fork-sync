//! GPUI 端皮肤适配：共享 `gfs-skin` 令牌到 GPUI 颜色/字重的转换。
//!
//! 皮肤数据、注册表与图形策略统一放在 `crates/gfs-skin`；本文件只保留类型重导出
//! 与 GPUI 类型映射，页面继续通过 `crate::skin::*` 使用同一组语义类型。

pub use gfs_skin::{
    AmieTokens, ColorScheme, EmptyStateStyle, FeishuTokens, FigmaTokens, FontWeightToken,
    FrameworkTokens, IkeaTokens, InvertedSurfaceStyle, MetricLayout, MonzoTokens, MotifTokens,
    NomosTokens, NumberStyle, PageHeaderStyle, PlaydateTokens, PlaystationTokens, ProcreateTokens,
    RemarkableTokens, ResolvedSkin, Rgba, ShapeTokens, SkinPref, StatusSymbolStyle,
    TailscaleTokens, TeenageTokens, TypographyTokens,
};

use gpui_kit::*;

pub fn color(color: Rgba) -> Hsla {
    Hsla::from(gpui_kit::gpui::Rgba {
        r: color.r as f32 / 255.,
        g: color.g as f32 / 255.,
        b: color.b as f32 / 255.,
        a: color.a as f32 / 255.,
    })
}

pub fn weight(weight: FontWeightToken) -> FontWeight {
    match weight {
        FontWeightToken::Thin => FontWeight::THIN,
        FontWeightToken::Light => FontWeight::LIGHT,
        FontWeightToken::Normal => FontWeight::NORMAL,
        FontWeightToken::Medium => FontWeight::MEDIUM,
        FontWeightToken::Semibold => FontWeight::SEMIBOLD,
        FontWeightToken::Bold => FontWeight::BOLD,
    }
}
