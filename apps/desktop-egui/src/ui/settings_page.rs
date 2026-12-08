use std::time::Instant;

use egui::{Id, Rect, Ui, Vec2};
use gfs_settings::ThemePref;

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    theme::{self, Palette},
    ui::{
        layout, paint, widgets,
        widgets::{SegmentItem, SegmentStyle},
    },
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let page = layout::inset(
        rect,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
    );
    super::tokens_page::page_header(app, ui, page, palette, "设置", "外观、字号、并发与关于信息");
    let viewport = Rect::from_min_max(egui::pos2(page.left(), page.top() + 44.), page.max);
    let gap = 12.;
    let scale = app.scale();
    let heights = [
        card_height(ui, scale, "外观", "跟随系统或固定亮/暗主题", 220.),
        card_height(ui, scale, "字号缩放", "调整整个界面的字号与布局比例", 220.),
        card_height(ui, scale, "并发数", "检查与同步时同时请求的仓库数量", 220.),
        card_height(
            ui,
            scale,
            "关于",
            "Rust + egui · Windows 原生单文件应用",
            400.,
        ),
    ];
    let content_height = heights.iter().sum::<f32>() + 3. * gap + 12.;
    let state = &mut app.ui_state.scroll_settings;
    let max = (content_height - viewport.height()).max(0.);
    state.offset.y = state.offset.y.clamp(0., max);
    state.wheel(ui, viewport, Vec2::new(0., max));
    state.tick(Instant::now(), Vec2::new(0., max));
    if state.active() {
        ui.ctx().request_repaint();
    }
    let scroll = state.offset.y;
    let width = viewport.width() - 10.;
    let old_clip = ui.clip_rect();
    ui.set_clip_rect(Rect::from_min_max(
        viewport.min,
        egui::pos2(viewport.right() - 10., viewport.bottom()),
    ));
    let mut y = viewport.top() - scroll;
    theme_card(app, ui, viewport, width, y, heights[0], palette);
    y += heights[0] + gap;
    scale_card(app, ui, viewport, width, y, heights[1], palette);
    y += heights[1] + gap;
    concurrency_card(app, ui, viewport, width, y, heights[2], palette);
    y += heights[2] + gap;
    about_card(app, ui, viewport, width, y, heights[3], palette);
    ui.set_clip_rect(old_clip);
    let track = Rect::from_min_max(
        egui::pos2(viewport.right() - 10., viewport.top()),
        viewport.max,
    );
    app.ui_state.scroll_settings.vertical_bar(
        ui,
        track,
        viewport.height(),
        content_height.max(viewport.height()),
        palette,
        Id::new("settings-scroll"),
    );
}

fn card_rect(viewport: Rect, width: f32, y: f32, height: f32) -> Rect {
    Rect::from_min_size(egui::pos2(viewport.left(), y), Vec2::new(width, height))
}

/// 设置卡片高度随字号与提示换行增长：24px 上下内边距 + 标题/提示行盒，
/// 最低容纳 32px 的分段控件。
fn card_height(ui: &Ui, scale: f32, title: &str, hint: &str, label_width: f32) -> f32 {
    let title = paint::measure_block(
        ui.painter(),
        title,
        theme::sans_font(scale * 13.),
        label_width,
        1.4,
    )
    .y;
    let hint = paint::measure_block(
        ui.painter(),
        hint,
        theme::sans_font(scale * 12.),
        label_width,
        1.4,
    )
    .y;
    24. + (title + 4. + hint).max(32.)
}

fn card_face(ui: &Ui, rect: Rect, palette: &Palette) {
    paint::fill(ui.painter(), rect, palette.layer, 6.);
    paint::border(ui.painter(), rect, palette.stroke, 6., 1.);
}

fn card_title(
    app: &ForkSyncEguiApp,
    ui: &Ui,
    rect: Rect,
    palette: &Palette,
    title: &str,
    hint: &str,
) -> Rect {
    let x = rect.left() + 16.;
    let width = 220.;
    let scale = app.scale();
    let title_font = theme::sans_font(scale * 13.);
    let hint_font = theme::sans_font(scale * 12.);
    let title_height = title_font.size * 1.4;
    let hint_height = paint::measure_block(ui.painter(), hint, hint_font.clone(), width, 1.4).y;
    let top = rect.center().y - (title_height + 4. + hint_height) / 2.;
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(egui::pos2(x, top), Vec2::new(width, title_height)),
        title,
        title_font,
        palette.ink,
        1.4,
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(x, top + title_height + 4.),
            Vec2::new(width, hint_height),
        ),
        hint,
        hint_font,
        palette.muted,
        1.4,
    );
    Rect::from_min_max(
        egui::pos2(rect.left() + 16. + width + 16., rect.top() + 12.),
        egui::pos2(rect.right() - 16., rect.bottom() - 12.),
    )
}

fn theme_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    viewport: Rect,
    width: f32,
    y: f32,
    height: f32,
    palette: &Palette,
) {
    let rect = card_rect(viewport, width, y, height);
    card_face(ui, rect, palette);
    let control = card_title(app, ui, rect, palette, "外观", "跟随系统或固定亮/暗主题");
    let current = app.state.settings.value.theme;
    let items = vec![
        SegmentItem::new("theme-system", "跟随系统", current == ThemePref::System)
            .icon(Icon::Monitor),
        SegmentItem::new("theme-light", "亮", current == ThemePref::Light).icon(Icon::Sun),
        SegmentItem::new("theme-dark", "暗", current == ThemePref::Dark).icon(Icon::Moon),
    ];
    let style = SegmentStyle::Full;
    let seg_width = widgets::segmented_width(ui, &items, style, app.scale());
    let seg = Rect::from_min_size(
        egui::pos2(control.right() - seg_width, control.center().y - 16.),
        Vec2::new(seg_width, 32.),
    );
    if let Some(index) = widgets::segmented(
        ui,
        seg,
        "theme-choice",
        palette,
        app.scale(),
        style,
        &items,
        &mut app.ui_state.segments,
        &mut app.icons,
        &mut app.motion,
    ) {
        let preference = [ThemePref::System, ThemePref::Light, ThemePref::Dark][index];
        app.state.set_theme(preference);
        let dark = match preference {
            ThemePref::System => app.system_dark,
            ThemePref::Light => false,
            ThemePref::Dark => true,
        };
        let ctx = ui.ctx().clone();
        app.apply_theme(&ctx, dark);
    }
}

fn scale_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    viewport: Rect,
    width: f32,
    y: f32,
    height: f32,
    palette: &Palette,
) {
    let rect = card_rect(viewport, width, y, height);
    card_face(ui, rect, palette);
    let control = card_title(
        app,
        ui,
        rect,
        palette,
        "字号缩放",
        "调整整个界面的字号与布局比例",
    );
    let current = app.state.settings.value.font_scale;
    let items: Vec<SegmentItem> = [1.0_f32, 1.1, 1.25]
        .into_iter()
        .map(|scale| {
            SegmentItem::new(
                format!("scale-{scale}"),
                format!("{}%", (scale * 100.).round() as i32),
                (current - scale).abs() < 0.001,
            )
        })
        .collect();
    let style = SegmentStyle::Full;
    let seg_width = widgets::segmented_width(ui, &items, style, app.scale());
    let seg = Rect::from_min_size(
        egui::pos2(control.right() - seg_width, control.center().y - 16.),
        Vec2::new(seg_width, 32.),
    );
    if let Some(index) = widgets::segmented(
        ui,
        seg,
        "font-scale",
        palette,
        app.scale(),
        style,
        &items,
        &mut app.ui_state.segments,
        &mut app.icons,
        &mut app.motion,
    ) {
        let scale = [1.0_f32, 1.1, 1.25][index];
        app.state.set_font_scale(scale);
        let ctx = ui.ctx().clone();
        app.apply_theme(&ctx, app.theme.dark);
    }
}

fn concurrency_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    viewport: Rect,
    width: f32,
    y: f32,
    height: f32,
    palette: &Palette,
) {
    let rect = card_rect(viewport, width, y, height);
    card_face(ui, rect, palette);
    let control = card_title(
        app,
        ui,
        rect,
        palette,
        "并发数",
        "检查与同步时同时请求的仓库数量",
    );
    let current = app.state.settings.value.concurrency;
    let items: Vec<SegmentItem> = [2_usize, 4, 8]
        .into_iter()
        .map(|amount| {
            SegmentItem::new(
                format!("concurrency-{amount}"),
                amount.to_string(),
                current == amount,
            )
        })
        .collect();
    let style = SegmentStyle::Full;
    let seg_width = widgets::segmented_width(ui, &items, style, app.scale());
    let seg = Rect::from_min_size(
        egui::pos2(control.right() - seg_width, control.center().y - 16.),
        Vec2::new(seg_width, 32.),
    );
    if let Some(index) = widgets::segmented(
        ui,
        seg,
        "concurrency",
        palette,
        app.scale(),
        style,
        &items,
        &mut app.ui_state.segments,
        &mut app.icons,
        &mut app.motion,
    ) {
        app.state.set_concurrency([2_usize, 4, 8][index]);
    }
}

fn about_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    viewport: Rect,
    width: f32,
    y: f32,
    height: f32,
    palette: &Palette,
) {
    let rect = card_rect(viewport, width, y, height);
    card_face(ui, rect, palette);
    let x = rect.left() + 16.;
    let icon_rect = Rect::from_min_size(egui::pos2(x, rect.center().y - 10.), Vec2::splat(20.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        Icon::Info,
        icon_rect,
        palette.accent,
        app.motion.pose("about-info", Icon::Info),
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(icon_rect.right() + 12., rect.center().y - 18.),
            Vec2::new(400., 18.),
        ),
        &format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")),
        theme::sans_font(app.scale() * 13.),
        palette.ink,
        1.4,
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(icon_rect.right() + 12., rect.center().y + 2.),
            Vec2::new(400., 16.),
        ),
        "Rust + egui · Windows 原生单文件应用",
        theme::sans_font(app.scale() * 12.),
        palette.muted,
        1.4,
    );
    let label = "GitHub API 文档";
    let width = widgets::button_width(
        ui,
        label,
        app.scale() * 13.,
        Some(Icon::SquareArrowOutUpRight),
    );
    let button_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 16. - width, rect.center().y - 16.),
        Vec2::new(width, 32.),
    );
    let response = widgets::button(
        ui,
        Id::new("open-docs"),
        button_rect,
        palette,
        app.scale(),
        widgets::Tone::Plain,
        Some(Icon::SquareArrowOutUpRight),
        label,
        false,
        false,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(
            "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
        ));
    }
}
