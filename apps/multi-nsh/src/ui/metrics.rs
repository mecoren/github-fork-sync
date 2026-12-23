//! The vitals strip: two dot-matrix widgets (paper + dark) and two quiet
//! mono readouts. Red appears only in the paper widget when repositories exist.

use nsh_core::prelude::*;

use crate::store::Store;
use crate::theme::{self, Palette, WIDGET_GAP};
use crate::ui::widgets::{dot_number, eyebrow, mono_text, red_dot};

pub fn render(store: Store, palette: Palette) -> AnyElement {
    let state = store.state.borrow();
    let counts = Counts::from(&state);
    drop(state);
    if !palette.metrics_are_widgets() {
        return inline_panel(&counts, palette);
    }
    view()
        .flex_shrink_0()
        .mt(px(14.))
        .mb(px(12.))
        .flex()
        .gap(px(WIDGET_GAP))
        .child(paper_widget(&counts, palette, true))
        .child(selected_widget(&counts, palette, true))
        .child(total_widget(&counts, palette))
        .child(forks_widget(&counts, palette))
        .into_element()
}

pub fn render_mobile(store: Store, palette: Palette) -> AnyElement {
    let state = store.state.borrow();
    let counts = Counts::from(&state);
    drop(state);
    if !palette.metrics_are_widgets() {
        return inline_mobile(&counts, palette);
    }
    view()
        .flex_shrink_0()
        .mt(px(12.))
        .flex()
        .flex_col()
        .gap(px(WIDGET_GAP))
        .child(
            view()
                .flex()
                .gap(px(WIDGET_GAP))
                .child(paper_widget(&counts, palette, false))
                .child(selected_widget(&counts, palette, false)),
        )
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(eyebrow("TOTAL", palette))
                .child(mono_text(
                    format!("{:02}", counts.repos),
                    11.,
                    palette.ink,
                    palette,
                ))
                .child(view().w(px(1.)).h(px(10.)).bg(palette.rule))
                .child(eyebrow("FORKS", palette))
                .child(mono_text(
                    format!("{:02}", counts.forks),
                    11.,
                    palette.ink,
                    palette,
                ))
                .child(view().flex_1())
                .child(eyebrow("SYNC BOARD", palette)),
        )
        .into_element()
}

fn inline_panel(counts: &Counts, p: Palette) -> AnyElement {
    view()
        .flex_shrink_0()
        .mt(px(14.))
        .mb(px(12.))
        .h(px(p.shape.metrics_height))
        .flex()
        .overflow_hidden()
        .rounded(px(p.shape.panel_radius))
        .border(px(1.))
        .border_color(p.rule)
        .bg(p.tile)
        .child(inline_metric(
            p,
            "仓库总数",
            counts.repos.to_string(),
            "已加载到本地的仓库",
            p.faint,
        ))
        .child(inline_metric(
            p,
            "Fork 数",
            counts.forks.to_string(),
            "可检查与同步的 Fork",
            p.muted,
        ))
        .child(inline_metric(
            p,
            "落后上游",
            counts.behind.to_string(),
            "默认分支落后于上游",
            p.warning,
        ))
        .child(inline_metric(
            p,
            "已选 Fork",
            counts.selected.to_string(),
            "将参与批量同步",
            p.accent_ink,
        ))
        .into_element()
}

fn inline_mobile(counts: &Counts, p: Palette) -> AnyElement {
    let tile = |label, value, hint, color| {
        view()
            .flex_1()
            .min_w(px(0.))
            .h(px(104.))
            .rounded(px(p.shape.panel_radius))
            .border(px(1.))
            .border_color(p.rule)
            .bg(p.tile)
            .child(inline_metric(p, label, value, hint, color))
    };
    view()
        .flex_shrink_0()
        .mt(px(12.))
        .flex()
        .flex_col()
        .gap(px(WIDGET_GAP))
        .child(
            view()
                .flex()
                .gap(px(WIDGET_GAP))
                .child(tile(
                    "仓库总数",
                    counts.repos.to_string(),
                    "已加载到本地",
                    p.faint,
                ))
                .child(tile(
                    "Fork 数",
                    counts.forks.to_string(),
                    "可检查与同步",
                    p.muted,
                )),
        )
        .child(
            view()
                .flex()
                .gap(px(WIDGET_GAP))
                .child(tile(
                    "落后上游",
                    counts.behind.to_string(),
                    "落后于上游",
                    p.warning,
                ))
                .child(tile(
                    "已选 Fork",
                    counts.selected.to_string(),
                    "将参与批量同步",
                    p.accent_ink,
                )),
        )
        .into_element()
}

fn inline_metric(
    p: Palette,
    label: &'static str,
    value: String,
    hint: &'static str,
    color: Hsla,
) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .px(px(16.))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    view()
                        .w(px(6.))
                        .h(px(6.))
                        .rounded_full()
                        .flex_shrink_0()
                        .bg(color),
                )
                .child(
                    text(label)
                        .font_family(theme::SANS)
                        .font_weight(FontWeight::NORMAL)
                        .text_size(p.font(12.))
                        .text_color(p.muted),
                ),
        )
        .child(
            text(value)
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(24.))
                .line_height(px(p.font(24.).0 * 1.1))
                .text_color(p.ink)
                .whitespace_nowrap(),
        )
        .child(
            text(hint)
                .font_family(theme::SANS)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(11.5))
                .text_color(p.faint)
                .whitespace_nowrap(),
        )
}

#[derive(Clone, Copy)]
struct Counts {
    repos: usize,
    visible: usize,
    forks: usize,
    behind: usize,
    selected: usize,
}

impl Counts {
    fn from(state: &gfs_state::AppState) -> Self {
        Self {
            repos: state.repos.len(),
            visible: state.table.len(),
            forks: state.repos.iter().filter(|row| row.fork).count(),
            behind: state.counts.behind,
            selected: state.sync_selected.len(),
        }
    }
}

fn paper_widget(counts: &Counts, p: Palette, desktop: bool) -> impl IntoElement {
    let live = counts.repos > 0 && counts.visible > 0;
    let dot = if desktop { 5. } else { 4. };
    let gap = if desktop { 2. } else { 1.8 };
    let mut top = view().flex().items_center().gap(px(7.)).child(
        text("落后上游")
            .font_family(theme::SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(p.font(12.5))
            .text_color(p.on_paper.opacity(0.78)),
    );
    if live {
        top = top.child(red_dot(p, 6.));
    }
    view()
        .relative()
        .flex_1()
        .min_w(px(0.))
        .h(px(if desktop { 146. } else { 152. }))
        .rounded(px(p.shape.panel_radius))
        .bg(p.paper)
        .p(px(18.))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            view()
                .flex()
                .items_center()
                .justify_between()
                .child(top)
                .child(
                    text("BEHIND")
                        .font_family(theme::MONO)
                        .text_size(p.font(9.))
                        .letter_spacing(px(1.4))
                        .text_color(p.on_paper.opacity(0.5)),
                ),
        )
        .child(dot_number(
            &counts.behind.min(999).to_string(),
            dot,
            gap,
            p.on_paper,
            p.paper_dot_off,
        ))
        .child(
            text("默认分支落后于上游")
                .font_family(theme::SANS)
                .text_size(p.font(11.))
                .text_color(p.on_paper.opacity(0.62)),
        )
}

fn selected_widget(counts: &Counts, p: Palette, desktop: bool) -> impl IntoElement {
    let dot = if desktop { 5. } else { 4. };
    let gap = if desktop { 2. } else { 1.8 };
    view()
        .flex_1()
        .min_w(px(0.))
        .h(px(if desktop { 146. } else { 152. }))
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .p(px(18.))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            view()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    text("已选 Fork")
                        .font_family(theme::SANS)
                        .text_size(p.font(12.5))
                        .text_color(p.muted),
                )
                .child(eyebrow("SELECTED", p)),
        )
        .child(dot_number(
            &counts.selected.min(999).to_string(),
            dot,
            gap,
            p.ink,
            p.dot_off,
        ))
        .child(
            text("将参与批量同步")
                .font_family(theme::SANS)
                .text_size(p.font(11.))
                .text_color(p.faint),
        )
}

fn total_widget(counts: &Counts, p: Palette) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.))
        .h(px(146.))
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .p(px(18.))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            view()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    text("仓库总数")
                        .font_family(theme::SANS)
                        .text_size(p.font(12.5))
                        .text_color(p.muted),
                )
                .child(eyebrow("TOTAL", p)),
        )
        .child(dot_number(
            &counts.repos.min(999).to_string(),
            5.,
            2.,
            p.ink,
            p.dot_off,
        ))
        .child(
            text("已加载到本地")
                .font_family(theme::SANS)
                .text_size(p.font(11.))
                .text_color(p.faint),
        )
}

fn forks_widget(counts: &Counts, p: Palette) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.))
        .h(px(146.))
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .p(px(18.))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            view()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    text("Fork 数")
                        .font_family(theme::SANS)
                        .text_size(p.font(12.5))
                        .text_color(p.muted),
                )
                .child(eyebrow("FORKS", p)),
        )
        .child(dot_number(
            &counts.forks.min(999).to_string(),
            5.,
            2.,
            p.ink,
            p.dot_off,
        ))
        .child(
            text("可检查与同步的 Fork")
                .font_family(theme::SANS)
                .text_size(p.font(11.))
                .text_color(p.faint),
        )
}
