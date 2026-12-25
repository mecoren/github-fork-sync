//! 生成视觉核对截图（默认忽略）。运行：
//! `cargo test -p github-fork-sync-mirui --test visual_snapshots -- --ignored --nocapture`
//! 输出写入仓库本地忽略目录 `.tmp/mirui-shots/`。

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, Settings, SettingsStore, SkinPref, ThemePref};
use gfs_vault::{Vault, VaultStore};
use github_fork_sync_mirui::app::MiruiApp;
use github_fork_sync_mirui::{event_capacity, fonts, icons, theme, ui};
use mirui::app::HeadlessFlush;
use mirui::prelude::backend::SwRendererFactory;
use mirui::prelude::*;
use mirui::surface::framebuf::FramebufSurface;

type TestApp = App<FramebufSurface<HeadlessFlush>, SwRendererFactory>;
type Model = github_fork_sync_mirui::app::MiruiAppHandle;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn out_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.tmp/mirui-shots");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(app: &mut TestApp, name: &str) {
    let snap = app.snapshot().expect("render").expect("texture");
    let pixels = snap.read_pixels().expect("readback");
    let (w, h) = (pixels.width() as usize, pixels.height() as usize);
    let bytes = pixels.bytes();
    let path = out_dir().join(format!("{name}.ppm"));
    let mut file = std::fs::File::create(&path).unwrap();
    writeln!(file, "P6").unwrap();
    writeln!(file, "{w} {h}").unwrap();
    writeln!(file, "255").unwrap();
    let mut rgb = Vec::with_capacity(w * h * 3);
    for px in bytes.as_chunks::<4>().0 {
        rgb.extend_from_slice(&px[..3]);
    }
    file.write_all(&rgb).unwrap();
}

fn build(page: Page, skin: &str, dark: bool) -> (TestApp, Model) {
    build_sized(1180, 760, page, skin, dark, 1.0, true)
}

#[allow(clippy::too_many_arguments)]
fn build_sized(
    width: u16,
    height: u16,
    page: Page,
    skin: &str,
    dark: bool,
    scale: f32,
    nav_expanded: bool,
) -> (TestApp, Model) {
    let surface = FramebufSurface::headless(width, height);
    let mut app = App::builder(surface)
        .config(AppConfig::default().event_capacity(event_capacity()))
        .without_clock()
        .build();
    app.set_motion_policy(MotionPolicy::Reduced);
    fonts::install(&mut app);
    theme::install(&mut app);
    theme::apply(&mut app, skin, dark);
    let settings = Settings {
        start_page: page,
        skin: SkinPref::new(skin),
        theme: if dark {
            ThemePref::Dark
        } else {
            ThemePref::Light
        },
        font_scale: scale,
        nav_expanded,
        ..Default::default()
    };
    let (runtime, rx) = AppRuntime::new().unwrap();
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let vault = VaultStore::at(
        std::env::temp_dir().join(format!("gfs-mirui-shot-{}-{id}.dat", std::process::id())),
    );
    let model = app
        .add_model(MiruiApp::new(
            SettingsStore::for_tests(settings),
            Vault::default(),
            vault,
            runtime,
            rx,
            page,
            true,
            Some(if dark {
                ThemePref::Dark
            } else {
                ThemePref::Light
            }),
        ))
        .finish();
    app.with_widget(icons::glyph_view());
    app.with_widget(ui::graphics::dot_number_view());
    app.with_widget(ui::graphics::dot_disc_view());
    app.with_widget(ui::graphics::air_backdrop_view());
    let root = app.spawn_root().id();
    app.compose(root, ui::shell::app_view(model.clone()));
    app.render().unwrap();
    model.dismiss_toast();
    app.render_dirty().unwrap();
    (app, model)
}

#[test]
#[ignore = "visual snapshot generation"]
fn capture_all_pages_and_states() {
    // Default dark: pages and overlays.
    let (mut app, model) = build(Page::Repos, "default", true);
    save(&mut app, "default-dark-repos");
    model.open_header_menu("status", 500.0, 250.0);
    let rows = model.menu_rows(false);
    let group = rows
        .iter()
        .find(|row| row.item.has_children)
        .map(|row| row.index)
        .unwrap();
    model.set_menu_hover(group, false);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-header-submenu");
    model.close_menu();
    app.render_dirty().unwrap();

    model.open_row_menu(1, Some("name".into()), 420.0, 320.0);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-row-menu");
    model.close_menu();
    app.render_dirty().unwrap();

    model.detail_open_menu(480, 420);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-link-menu");
    model.close_link_menu();
    app.render_dirty().unwrap();

    model.toggle_token_menu();
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-token-menu");
    model.close_token_menu();
    app.render_dirty().unwrap();

    model.request_sync();
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-sync-dialog");
    model.close_dialog();
    app.render_dirty().unwrap();

    model.set_page(Page::Tokens);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-tokens");
    let _ = model.token_name().set_text("工作 Token");
    let _ = model.token_value().set_text("ghp_secret_1234567890");
    model.sync_token_fields();
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-tokens-filled");
    model.toggle_token_input_reveal();
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-tokens-revealed");

    model.set_page(Page::Settings);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-settings");
    model.open_skin_menu(500, 200);
    app.render_dirty().unwrap();
    save(&mut app, "default-dark-skin-menu");

    // Default light pages.
    for page in [Page::Repos, Page::Tokens, Page::Settings] {
        let (mut app, _model) = build(page, "default", false);
        let name = match page {
            Page::Repos => "repos",
            Page::Tokens => "tokens",
            Page::Settings => "settings",
        };
        save(&mut app, &format!("default-light-{name}"));
    }

    // Nothing / Apple skins × dark / light × three pages.
    for skin in ["nothing", "apple"] {
        for dark in [true, false] {
            let scheme = if dark { "dark" } else { "light" };
            for page in [Page::Repos, Page::Tokens, Page::Settings] {
                let (mut app, _model) = build(page, skin, dark);
                let name = match page {
                    Page::Repos => "repos",
                    Page::Tokens => "tokens",
                    Page::Settings => "settings",
                };
                save(&mut app, &format!("{skin}-{scheme}-{name}"));
            }
        }
    }

    // 空态：搜索无结果（默认/Nothing/Apple）与无 Token（Nothing/Apple）。
    for (skin, dark, tag) in [
        ("default", true, "default-dark"),
        ("nothing", true, "nothing-dark"),
        ("apple", false, "apple-light"),
        ("apple", true, "apple-dark"),
    ] {
        let (mut app, model) = build(Page::Repos, skin, dark);
        let _ = model.search().set_text("no-such-repo");
        model.sync_query_from_search();
        app.render_dirty().unwrap();
        save(&mut app, &format!("{tag}-empty"));
    }
    for (skin, dark, tag) in [
        ("nothing", false, "nothing-light"),
        ("apple", false, "apple-light"),
        ("apple", true, "apple-dark"),
    ] {
        let (mut app, model) = build(Page::Tokens, skin, dark);
        model.open_delete_token("fixture-token");
        model.confirm_dialog();
        app.render_dirty().unwrap();
        save(&mut app, &format!("{tag}-tokens-empty"));
    }

    // 尺寸 / 字号缩放 / 收起导航布局巡检。
    let (mut app, _model) = build_sized(980, 640, Page::Repos, "default", true, 1.0, true);
    save(&mut app, "layout-980x640-repos");
    let (mut app, _model) = build_sized(980, 640, Page::Repos, "default", true, 1.0, false);
    save(&mut app, "layout-980x640-rail");
    let (mut app, _model) = build_sized(1600, 900, Page::Repos, "default", true, 1.0, true);
    save(&mut app, "layout-1600x900-repos");
    let (mut app, _model) = build_sized(1180, 760, Page::Repos, "default", false, 1.25, true);
    save(&mut app, "layout-scale125-default-repos");
    let (mut app, _model) = build_sized(1180, 760, Page::Tokens, "apple", false, 1.25, true);
    save(&mut app, "layout-scale125-apple-tokens");
    let (mut app, _model) = build_sized(1180, 760, Page::Repos, "nothing", true, 1.25, true);
    save(&mut app, "layout-scale125-nothing-repos");
}
