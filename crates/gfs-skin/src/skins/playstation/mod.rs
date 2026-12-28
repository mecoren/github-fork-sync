//! PlayStation 皮肤包：受 PlayStation 设计语言启发的「深海光场、白色焦点框与四键几何符号」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 PlayStation 的商标、Logo 或业务素材；
//! △ ○ × □ 均以几何图形重新绘制。

mod palette;
mod tokens;

use crate::tokens::{PLAYSTATION_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: PLAYSTATION_SKIN_ID,
    name: "PlayStation",
    order: 120,
    shape: tokens::SHAPE,
    motif: tokens::MOTIF,
    typography: tokens::TYPOGRAPHY,
    palettes: [palette::LIGHT, palette::DARK],
    components: [palette::COMPONENTS_LIGHT, palette::COMPONENTS_DARK],
    materials: None,
    amie: None,
    figma: None,
    framework: None,
    feishu: None,
    teenage: None,
    nomos: None,
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: Some([palette::PLAYSTATION_LIGHT, palette::PLAYSTATION_DARK]),
    procreate: None,
    tailscale: None,
};
