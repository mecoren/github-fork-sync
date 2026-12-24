pub mod icons;
use icons::Glyph;
use mirui::prelude::*;
use mirui::surface::WindowSurfaceBuilder;
use mirui::surface::wgpu_surface::WgpuSurface;

#[compose]
fn hello() {
    ui! {
        Column (padding: 20, gap: 10) {
            Text ("GitHub Fork 同步", font_size: 20)
            Row (frame: (20, 20)) {
                Glyph (icon: icons::ICON_SEARCH, color: ColorToken::OnSurface)
            }
        }
    };
}

pub fn run() -> anyhow::Result<()> {
    let surface = WgpuSurface::builder()
        .title("GitHub Fork 同步")
        .size(1180, 760)
        .min_size(980, 640)
        .build()?;
    let mut app = App::new(surface);
    let root = app.spawn_root().id();
    app.compose(root, hello());
    app.run();
    Ok(())
}
