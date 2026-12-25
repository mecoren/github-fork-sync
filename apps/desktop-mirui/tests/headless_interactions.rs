use std::sync::atomic::{AtomicU64, Ordering};

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, Settings, SettingsStore, ThemePref};
use gfs_vault::{Vault, VaultStore};
use github_fork_sync_mirui::app::{MiruiApp, app_key};
use github_fork_sync_mirui::{event_capacity, fonts, icons, theme, ui};
use mirui::app::HeadlessFlush;
use mirui::input::event::input::{InputEvent, KEY_ESCAPE, TextCommitted};
use mirui::input::event::sim::{SimCommand, SimulatedInput, sim_input_system};
use mirui::prelude::backend::SwRendererFactory;
use mirui::prelude::*;
use mirui::surface::framebuf::FramebufSurface;
use mirui::surface::{PointerButton, PointerKind};
use mirui::ui::ComputedRect;

type TestApp = App<FramebufSurface<HeadlessFlush>, SwRendererFactory>;

static VAULT_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_vault_store() -> VaultStore {
    let id = VAULT_COUNTER.fetch_add(1, Ordering::Relaxed);
    VaultStore::at(
        std::env::temp_dir().join(format!("gfs-mirui-test-{}-{id}.dat", std::process::id())),
    )
}

fn headless_app(page: Page) -> (TestApp, github_fork_sync_mirui::app::MiruiAppHandle) {
    let surface = FramebufSurface::headless(1180, 760);
    let mut app = App::builder(surface)
        .config(AppConfig::default().event_capacity(event_capacity()))
        .without_clock()
        .build();
    app.set_motion_policy(MotionPolicy::Reduced);
    fonts::install(&mut app);
    theme::install(&mut app);
    theme::apply(&mut app, "default", true);
    let settings = Settings {
        start_page: page,
        ..Default::default()
    };
    let (runtime, rx) = AppRuntime::new().unwrap();
    let model = app
        .add_model(MiruiApp::new(
            SettingsStore::for_tests(settings),
            Vault::default(),
            temp_vault_store(),
            runtime,
            rx,
            page,
            true,
            Some(ThemePref::Dark),
        ))
        .finish();
    app.with_widget(icons::glyph_view());
    app.with_widget(ui::graphics::dot_number_view());
    app.with_widget(ui::graphics::dot_disc_view());
    app.with_widget(ui::graphics::air_backdrop_view());
    let root = app.spawn_root().id();
    app.compose(root, ui::shell::app_view(model.clone()));
    app.on_event(Key::EVENT, app_key::callback(model.clone()));
    app.add_system(sim_input_system::system());
    app.render().unwrap();
    (app, model)
}

fn input(app: &mut TestApp, events: impl IntoIterator<Item = InputEvent>) {
    app.add_resource(SimulatedInput::new(
        events
            .into_iter()
            .map(|event| SimCommand::at(0, event))
            .collect(),
    ));
    app.tick();
    app.render_dirty().unwrap();
}

fn click(app: &mut TestApp, x: i32, y: i32, button: PointerButton) {
    let x = Fixed::from_int(x);
    let y = Fixed::from_int(y);
    input(
        app,
        [
            InputEvent::PointerDown {
                button,
                kind: PointerKind::Mouse,
                id: 0,
                x,
                y,
            },
            InputEvent::PointerUp {
                button,
                kind: PointerKind::Mouse,
                id: 0,
                x,
                y,
            },
        ],
    );
}

fn click_id(app: &mut TestApp, id: &str) {
    let entity = app
        .world
        .find_by_id(id)
        .unwrap_or_else(|| panic!("missing widget id {id}"));
    let rect = app.world.get::<ComputedRect>(entity).unwrap().0;
    let x = (rect.x + rect.w / Fixed::from_int(2)).to_int();
    let y = (rect.y + rect.h / Fixed::from_int(2)).to_int();
    click(app, x, y, PointerButton::Primary);
}

fn key(physical: Option<PhysicalKey>, code: u32, control: bool, shift: bool) -> InputEvent {
    InputEvent::Key {
        physical,
        code,
        pressed: true,
        modifiers: Some(KeyModifiers {
            control,
            shift,
            alt: false,
            meta: false,
        }),
        repeat: None,
    }
}

#[test]
fn search_typing_filters_and_escape_clears() {
    let (mut app, model) = headless_app(Page::Repos);
    let search = app
        .world
        .find_by_id("toolbar-search")
        .expect("search input");
    let rect = app.world.get::<ComputedRect>(search).unwrap().0;
    let cx = (rect.x + rect.w / Fixed::from_int(2)).to_int();
    let cy = (rect.y + rect.h / Fixed::from_int(2)).to_int();
    click(&mut app, cx, cy, PointerButton::Primary);
    input(&mut app, [TextCommitted::new("q").into()]);
    assert_eq!(model.query(), "q");
    assert_eq!(model.view_len(), 0);

    // Fast typing: many single-character fragments in one tick must all arrive.
    model.clear_search();
    input(
        &mut app,
        "sample-repo-003"
            .chars()
            .map(|ch| TextCommitted::new(ch.to_string()).into()),
    );
    assert_eq!(model.query(), "sample-repo-003");
    assert_eq!(model.view_len(), 1);

    input(
        &mut app,
        [key(Some(PhysicalKey::Escape), KEY_ESCAPE, false, false)],
    );
    assert_eq!(model.query(), "");
    assert_eq!(model.view_len(), 416);
}

#[test]
fn header_right_click_opens_menu_and_escape_closes() {
    let (mut app, model) = headless_app(Page::Repos);
    click(&mut app, 527, 263, PointerButton::Secondary);
    assert!(model.menu().is_some(), "header menu should open");
    assert_eq!(model.menu_rows(false).len(), 10);
    input(
        &mut app,
        [key(Some(PhysicalKey::Escape), KEY_ESCAPE, false, false)],
    );
    assert!(model.menu().is_none(), "Escape should close the menu");
}

#[test]
fn column_reorder_and_fit_update_layout() {
    let (mut app, _model) = headless_app(Page::Repos);
    let cols = _model.columns();
    let keys: Vec<&str> = cols.iter().map(|col| col.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "select",
            "name",
            "status",
            "updated",
            "description",
            "homepage"
        ]
    );
    let nav = 184;
    let left = nav + 12;
    let boundary_x: f32 = cols.iter().take(4).map(|col| col.width as f32).sum::<f32>();
    _model.begin_col_reorder(2, 0.0, true);
    _model.drag_col_reorder((left as f32 + boundary_x - 2.0).round());
    _model.end_col_reorder();
    app.render_dirty().unwrap();
    let keys: Vec<String> = _model.columns().into_iter().map(|col| col.key).collect();
    assert_eq!(
        keys,
        vec![
            "select",
            "name",
            "updated",
            "status",
            "description",
            "homepage"
        ]
    );
    let before = _model
        .columns()
        .into_iter()
        .find(|col| col.key == "description")
        .unwrap()
        .width;
    _model.fit_column("description");
    let after = _model
        .columns()
        .into_iter()
        .find(|col| col.key == "description")
        .unwrap()
        .width;
    assert!((70..=800).contains(&before));
    assert!((70..=800).contains(&after));
}

#[test]
fn detail_footer_actions_work() {
    let (mut app, model) = headless_app(Page::Repos);
    let before_status = model.detail_status_text();
    click_id(&mut app, "detail-check");
    let status_after = model.detail_status_text();
    assert_ne!(before_status, status_after);

    // Detail row is initially part of the fixture's three selected forks.
    assert!(model.detail_selected());
    let count_before = model.selected_count();
    click_id(&mut app, "detail-toggle-sync");
    assert!(!model.detail_selected());
    assert_eq!(model.selected_count(), count_before - 1);

    click_id(&mut app, "detail-sync");
    assert_eq!(model.dialog_title(), "同步 Fork");
    model.confirm_dialog();
    app.render_dirty().unwrap();
    assert!(model.dialog().is_none());
    assert!(
        model
            .toast()
            .map(|t| t.text.contains("同步完成"))
            .unwrap_or(false)
    );
}

#[test]
fn token_input_mask_clear_and_save() {
    let (mut app, model) = headless_app(Page::Tokens);
    click_id(&mut app, "token-save");
    assert!(
        model
            .toast()
            .map(|t| t.text.contains("不能为空"))
            .unwrap_or(false)
    );
    assert_eq!(model.token_count(), 1);

    let _ = model.token_name().set_text("工作 Token");
    let _ = model.token_value().set_text("ghp_secret_1234567890");
    model.sync_token_fields();
    app.render_dirty().unwrap();
    assert!(model.token_value_masked());
    assert_eq!(model.token_mask_text().chars().count(), 21);
    model.toggle_token_input_reveal();
    assert!(!model.token_value_masked());
    model.toggle_token_input_reveal();
    assert!(model.token_value_masked());

    click_id(&mut app, "token-save");
    assert_eq!(model.token_count(), 2);
    assert_eq!(model.token_name_len(), 0);
    assert_eq!(model.token_value_len(), 0);
    assert!(
        model
            .toast()
            .map(|t| t.text.contains("Token 已保存"))
            .unwrap_or(false)
    );

    let new_id = model
        .tokens()
        .into_iter()
        .find(|token| token.name == "工作 Token")
        .expect("saved token")
        .id;
    model.activate_token(&new_id);
    assert_eq!(model.active_token_name(), "工作 Token");
    model.edit_token(&new_id);
    assert!(model.token_name_len() > 0);
    assert!(model.token_value_masked());
    click_id(&mut app, "token-clear-value");
    assert_eq!(model.token_value_len(), 0);
    model.cancel_edit_token();
    assert_eq!(model.token_name_len(), 0);

    model.open_delete_token(&new_id);
    assert_eq!(model.dialog_title(), "删除 Token");
    model.confirm_dialog();
    assert_eq!(model.token_count(), 1);
}

#[test]
fn settings_skin_theme_and_menu_checks() {
    let (mut app, model) = headless_app(Page::Settings);
    assert_eq!(model.settings_view().skin_id, "default");
    model.open_skin_menu(500, 200);
    let items = model.link_items();
    assert!(items[0].checked);
    let nothing_index = items
        .iter()
        .position(|item| item.label.contains("Nothing"))
        .expect("nothing skin");
    model.link_menu_click(nothing_index);
    assert_eq!(model.settings_view().skin_id, "nothing");
    let theme_id = model.pending_theme().expect("theme queued");
    assert_eq!(theme_id, "gfs-nothing-dark");
    let _ = app.set_theme(theme_id);
    model.clear_pending_theme();

    model.set_theme_pref(ThemePref::Light);
    let theme_id = model.pending_theme().expect("theme queued");
    assert_eq!(theme_id, "gfs-nothing-light");
    let _ = app.set_theme(theme_id);
    model.clear_pending_theme();
    assert!(!model.dark());

    model.set_font_scale(1.1);
    assert_eq!(model.font_scale(), 110);
    model.set_concurrency(8);
    assert_eq!(model.concurrency(), 8);

    model.open_browser_menu(500, 200, None);
    let items = model.link_items();
    assert!(items[0].checked);
    model.link_menu_click(0);
    assert!(model.link_menu().is_none());
}

#[test]
fn keyboard_shortcuts_toggle_nav_pages_and_selection() {
    let (mut app, model) = headless_app(Page::Repos);
    let nav_before = model.nav_expanded();
    input(&mut app, [key(Some(PhysicalKey::KeyB), 0, true, false)]);
    assert_ne!(model.nav_expanded(), nav_before);
    input(&mut app, [key(Some(PhysicalKey::Digit2), 0, true, false)]);
    assert_eq!(model.page(), Page::Tokens);
    input(&mut app, [key(Some(PhysicalKey::Digit1), 0, true, false)]);
    assert_eq!(model.page(), Page::Repos);
    assert_eq!(model.selected_count(), 3);
    input(&mut app, [key(Some(PhysicalKey::KeyA), 0, true, false)]);
    assert_eq!(model.selected_count(), 416);
    let detail_before = model.detail_id();
    input(
        &mut app,
        [key(Some(PhysicalKey::ArrowDown), 0, false, false)],
    );
    assert_ne!(model.detail_id(), detail_before);
    let selected = model.detail_selected();
    input(&mut app, [key(Some(PhysicalKey::Space), 0, false, false)]);
    assert_ne!(model.detail_selected(), selected);
}

#[test]
fn mouse_header_checkbox_row_select_checkbox_and_wheel_scroll() {
    let (mut app, model) = headless_app(Page::Repos);
    // Header select-all checkbox (partial -> all -> none).
    click(&mut app, 214, 268, PointerButton::Primary);
    assert!(model.all_visible_selected());
    assert_eq!(model.selected_count(), 416);
    click(&mut app, 214, 268, PointerButton::Primary);
    assert_eq!(model.selected_count(), 0);

    // Row checkbox and row click.
    let rows = model.table_rows();
    let second_id = rows[1].id;
    let before_selected = rows[1].selected;
    click(&mut app, 212, 336, PointerButton::Primary);
    let rows = model.table_rows();
    assert_eq!(rows[1].selected, !before_selected);
    click(&mut app, 330, 336, PointerButton::Primary);
    assert_eq!(model.detail_id(), second_id);

    // Wheel scroll changes the virtual window and updates rows.
    let before_scroll = model.scroll_y();
    let before_first = model.table_rows()[0].id;
    input(
        &mut app,
        [InputEvent::Wheel {
            x: Fixed::from_int(500),
            y: Fixed::from_int(500),
            dx: Fixed::ZERO,
            dy: Fixed::from_int(-240),
        }],
    );
    assert!(
        model.scroll_y() > before_scroll,
        "wheel should scroll table"
    );
    assert_ne!(model.table_rows()[0].id, before_first);
}

#[test]
fn row_menu_submenu_and_detail_link_menu() {
    let (mut app, model) = headless_app(Page::Repos);
    click(&mut app, 330, 336, PointerButton::Secondary);
    assert!(model.menu().is_some(), "row menu should open");
    assert!(model.menu_heading_text().contains("sample-repo-"));
    model.close_menu();
    app.render_dirty().unwrap();

    // Header submenu hover opens and toggles a column.
    click(&mut app, 527, 260, PointerButton::Secondary);
    let rows = model.menu_rows(false);
    let group_index = rows
        .iter()
        .find(|row| row.item.has_children)
        .map(|row| row.index)
        .expect("column submenu");
    model.set_menu_hover(group_index, false);
    app.render_dirty().unwrap();
    assert!(model.menu_has_sub());
    assert_eq!(model.menu_rows(true).len(), 5);
    model.menu_click(1, true);
    app.render_dirty().unwrap();
    let keys: Vec<String> = model.columns().into_iter().map(|col| col.key).collect();
    assert!(!keys.contains(&"status".to_owned()));

    // Detail "open with" browser menu.
    model.detail_open_menu(400, 300);
    assert!(model.link_menu().is_some());
    let items = model.link_items();
    assert_eq!(items[0].label, "系统默认浏览器");
    assert!(items[0].checked);
    model.close_link_menu();
    assert!(model.link_menu().is_none());
}

#[test]
fn column_width_and_details_width_drag_persist_in_model() {
    let (mut app, model) = headless_app(Page::Repos);
    let before = model
        .columns()
        .into_iter()
        .find(|col| col.key == "status")
        .unwrap()
        .width;
    model.begin_column_drag("status".into(), 2, 500.0, before);
    model.drag_column_to(540.0);
    model.end_column_drag();
    app.render_dirty().unwrap();
    let after = model
        .columns()
        .into_iter()
        .find(|col| col.key == "status")
        .unwrap()
        .width;
    assert_eq!(after, before + 40);

    let width_before = model.details_width();
    model.begin_details_drag(800.0);
    model.drag_details(760.0);
    model.end_details_drag();
    assert!(model.details_width() >= width_before);
    assert!((300..=560).contains(&model.details_width()));
    model.reset_details_width();
    assert_eq!(model.details_width(), 348);
}

#[test]
fn escape_priority_token_menu_then_search() {
    let (mut app, model) = headless_app(Page::Repos);
    let _ = model.search().set_text("sample");
    model.sync_query_from_search();
    assert_eq!(model.query(), "sample");
    model.toggle_token_menu();
    assert!(model.token_menu_open());
    input(
        &mut app,
        [key(Some(PhysicalKey::Escape), KEY_ESCAPE, false, false)],
    );
    assert!(!model.token_menu_open());
    assert_eq!(model.query(), "sample");
    input(
        &mut app,
        [key(Some(PhysicalKey::Escape), KEY_ESCAPE, false, false)],
    );
    assert_eq!(model.query(), "");
}

fn snapshot_bytes(app: &mut TestApp) -> Vec<u8> {
    let snap = app.snapshot().expect("render").expect("texture");
    snap.read_pixels().expect("pixels").bytes().to_vec()
}

#[test]
fn nothing_dot_matrix_metrics_react_to_selection() {
    let (mut app, model) = headless_app(Page::Repos);
    model.set_skin("nothing");
    let theme_id = model.pending_theme().expect("theme queued");
    let _ = app.set_theme(theme_id);
    model.clear_pending_theme();
    app.render_dirty().unwrap();
    assert!(model.dot_matrix());
    let before = snapshot_bytes(&mut app);
    model.select_all_visible(true);
    app.render_dirty().unwrap();
    let after = snapshot_bytes(&mut app);
    // "已选 Fork" 指标（最右侧）的点阵数字必须随选择数量变化。
    let mut changed = 0;
    for y in 120..200usize {
        for x in 900..1160usize {
            let i = (y * 1180 + x) * 4;
            if before[i..i + 3] != after[i..i + 3] {
                changed += 1;
            }
        }
    }
    assert!(
        changed > 20,
        "selected metric should repaint, changed={changed}"
    );
}

#[test]
fn switching_to_apple_skin_repaints_backdrop_and_sidebar() {
    let (mut app, model) = headless_app(Page::Repos);
    let before = snapshot_bytes(&mut app);
    model.set_skin("apple");
    let theme_id = model.pending_theme().expect("theme queued");
    let _ = app.set_theme(theme_id);
    model.clear_pending_theme();
    app.render_dirty().unwrap();
    assert!(model.glass());
    let after = snapshot_bytes(&mut app);
    // 左上角空气底与侧栏玻璃面板都应发生变化。
    let corner = (4usize * 1180 + 4) * 4;
    assert_ne!(before[corner..corner + 3], after[corner..corner + 3]);
    let sidebar = (300usize * 1180 + 20) * 4;
    assert_ne!(before[sidebar..sidebar + 3], after[sidebar..sidebar + 3]);
}

#[test]
fn table_virtualizes_visible_rows_during_scroll() {
    let (mut app, model) = headless_app(Page::Repos);
    assert_eq!(model.view_len(), 416);
    let initial = model.table_rows();
    assert!(initial.len() <= 24, "only visible rows: {}", initial.len());
    for _ in 0..8 {
        input(
            &mut app,
            [InputEvent::Wheel {
                x: Fixed::from_int(500),
                y: Fixed::from_int(500),
                dx: Fixed::ZERO,
                dy: Fixed::from_int(-240),
            }],
        );
        assert!(model.table_rows().len() <= 24);
    }
    assert!(model.scroll_y() > 0);
    assert!(model.vertical_scroll_thumb().1 >= 24);
}

#[test]
fn home_end_page_keys_and_focus_shortcuts() {
    let (mut app, model) = headless_app(Page::Repos);
    let ctrl = KeyModifiers {
        control: true,
        shift: false,
        alt: false,
        meta: false,
    };
    model.handle_key(Some(PhysicalKey::KeyF), ctrl, true, None);
    assert!(
        model.wants_focus_search(),
        "Ctrl+F should request search focus"
    );
    model.clear_focus_search();
    model.handle_key(
        Some(PhysicalKey::Slash),
        KeyModifiers::default(),
        true,
        None,
    );
    assert!(model.wants_focus_search(), "/ should request search focus");
    model.clear_focus_search();

    input(&mut app, [key(Some(PhysicalKey::Home), 0, false, false)]);
    let first = model.detail_id();
    assert_ne!(first, 0, "Home should select the first row");
    input(&mut app, [key(Some(PhysicalKey::End), 0, false, false)]);
    let last = model.detail_id();
    assert_ne!(last, first, "End should select the last row");
    input(&mut app, [key(Some(PhysicalKey::PageUp), 0, false, false)]);
    assert_ne!(model.detail_id(), last, "PageUp should move up by a page");
    input(&mut app, [key(Some(PhysicalKey::Home), 0, false, false)]);
    assert_eq!(model.detail_id(), first);
}

#[test]
fn dialog_backdrop_and_token_menu_outside_click_dismiss() {
    let (mut app, model) = headless_app(Page::Tokens);
    model.open_delete_token("fixture-token");
    app.render_dirty().unwrap();
    assert!(model.dialog().is_some(), "delete dialog should open");
    click(&mut app, 600, 620, PointerButton::Primary);
    assert!(
        model.dialog().is_none(),
        "backdrop click should close dialog"
    );

    model.toggle_token_menu();
    app.render_dirty().unwrap();
    assert!(model.token_menu_open());
    click(&mut app, 500, 420, PointerButton::Primary);
    assert!(
        !model.token_menu_open(),
        "outside click should close token menu"
    );
}
