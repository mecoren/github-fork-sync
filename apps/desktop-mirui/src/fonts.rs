//! 内嵌 MIRX 字体：Geist（拉丁）+ MiSans（中文与符号回退）。

use mirui::prelude::*;
use mirui::render::font::{Font, FontManager, FontToken};

static GEIST: &[u8] = include_bytes!("../resources/fonts/geist.mirx");
static MISANS: &[u8] = include_bytes!("../resources/fonts/misans_ui.mirx");

pub fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) {
    let limits = &mirx::reader::PayloadLimits::HOST;
    let geist = Font::from_mirx_with("Geist", 12, GEIST, limits).expect("Geist 字体解码失败");
    let misans =
        Font::from_mirx_with("MiSans UI", 12, MISANS, limits).expect("MiSans 字体解码失败");
    let Some(manager) = app.world.resource::<FontManager>() else {
        log::warn!("FontManager 资源尚未安装，跳过字体注册");
        return;
    };
    manager.add_static(FontToken::Default, geist.clone());
    manager.add_static(FontToken::Heading, geist.clone());
    manager.add_static(FontToken::Mono, geist);
    manager.add_static(FontToken::FALLBACK, misans);
}
