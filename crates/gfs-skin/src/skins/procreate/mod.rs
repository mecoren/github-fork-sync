//! Procreate-inspired 皮肤包：受 Procreate 设计语言启发的「炭灰工具层 + 更深画布 + 压感笔触」视觉体系。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材；
//! 应用内界面不出现品牌字样，显示名仅用于设置页皮肤选择器。

mod palette;
mod tokens;

use crate::tokens::{PROCREATE_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: PROCREATE_SKIN_ID,
    name: "Procreate",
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
    playstation: None,
    procreate: Some([palette::PROCREATE_LIGHT, palette::PROCREATE_DARK]),
    tailscale: None,
};
