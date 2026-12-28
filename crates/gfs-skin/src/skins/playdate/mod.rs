//! Playdate 启发皮肤包：受 Playdate 设计语言启发的「明黄线稿机身 + 1-bit 反射屏」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Playdate 的商标、Logo 或业务素材；
//! 应用内界面不出现品牌字样，显示名仅用于设置页皮肤选择器（与 Apple / Figma / Nomos 一致）。

mod palette;
mod tokens;

use crate::tokens::{PLAYDATE_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: PLAYDATE_SKIN_ID,
    name: "Playdate",
    order: 90,
    amie: None,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    figma: None,
    framework: None,
    feishu: None,
    teenage: None,
    nomos: None,
    remarkable: None,
    playdate: Some([palette::PLAYDATE_LIGHT, palette::PLAYDATE_DARK]),
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
