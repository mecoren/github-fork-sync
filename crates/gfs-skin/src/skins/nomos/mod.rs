//! Nomos 皮肤包：受 NOMOS Glashütte 设计语言的「银白表盘 + 发丝刻度 + 蓝钢指针 + 日历红点」
//! 启发的表盘式界面。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 NOMOS Glashütte 的商标、Logo 或业务素材。

mod palette;
mod tokens;

use crate::tokens::{NOMOS_SKIN_ID, SkinSpec};

pub const SPEC: SkinSpec = SkinSpec {
    id: NOMOS_SKIN_ID,
    name: "Nomos",
    order: 70,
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
    nomos: Some([palette::NOMOS_LIGHT, palette::NOMOS_DARK]),
    remarkable: None,
    playdate: None,
    ikea: None,
    monzo: None,
    playstation: None,
    procreate: None,
    tailscale: None,
};
