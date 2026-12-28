//! Tailscale-inspired 皮肤的纯视觉原语与纯计算函数。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Tailscale 的商标、3×3 点阵 Logo 或业务素材。
//! 视觉签名：暖白纸上的白卡 10 圆角、12pt 点阵拓扑画布、三段节点与等宽链路标签、
//! 近黑结果节点 / 终端块（每屏恰好一处锚点）、14 根对数高度包条与控制台式下划线 Tab。
//! 等宽字体只排 ASCII（仓库地址、数字、日期、分支、命令）；中文一律用无衬线。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Date, Month, OffsetDateTime, Weekday};

use crate::theme::{self, Palette, TailscaleSkin};

/// 页边距 20pt（与规范 20px 页边距一致）。
pub const MARGIN: f32 = 20.;
/// 令牌 / 设置页居中列宽（桌面宽屏适配）。
pub const COLUMN: f32 = 980.;
/// 拓扑画布的节点圆角 8。
pub const NODE_RADIUS: f32 = 8.;
/// 拓扑画布卡片高度。
pub const NODE_HEIGHT: f32 = 52.;

/// 无衬线正文字体：Inter 的 Windows 替身（Segoe UI Variable Text + 雅黑回退）。
pub fn sans() -> SharedString {
    theme::sans()
}

/// 展示字体：Inter Display 的 Windows 替身。
pub fn display() -> SharedString {
    theme::display()
}

/// 机器的声音：等宽字体（Cascadia Mono），只排 ASCII。
pub fn mono() -> SharedString {
    theme::mono()
}

/// 标题与大数字色：ink-0（`#1F1E1E` / 暗色 `#F7F4F2`）。
pub fn ink0(palette: &Palette) -> Hsla {
    palette.tailscale.map_or(palette.ink, |ts| ts.ink0)
}

/// 卡片描边与连线色：edge（`#DAD6D5` / 暗色 `#474442`）。
pub fn edge(palette: &Palette) -> Hsla {
    palette
        .tailscale
        .map_or(palette.hairline_strong, |ts| ts.edge)
}

fn month_number(month: Month) -> u8 {
    match month {
        Month::January => 1,
        Month::February => 2,
        Month::March => 3,
        Month::April => 4,
        Month::May => 5,
        Month::June => 6,
        Month::July => 7,
        Month::August => 8,
        Month::September => 9,
        Month::October => 10,
        Month::November => 11,
        Month::December => 12,
    }
}

/// ASCII 等宽日期：`2026-12-27`。
pub fn iso_date(date: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        month_number(date.month()),
        date.day()
    )
}

/// 今日 ASCII 等宽日期（本地时区）。
pub fn today_iso() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    iso_date(now.date())
}

/// 今日中文说明（无衬线用）：「12月27日 · 周日」。
pub fn today_cn() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let weekday = match now.weekday() {
        Weekday::Monday => "周一",
        Weekday::Tuesday => "周二",
        Weekday::Wednesday => "周三",
        Weekday::Thursday => "周四",
        Weekday::Friday => "周五",
        Weekday::Saturday => "周六",
        Weekday::Sunday => "周日",
    };
    format!("{}月{}日 · {weekday}", month_number(now.month()), now.day())
}

/// 近 14 天最新提交分布（真实数据：各仓库最近的默认分支提交落在哪一天）。
/// 下标 13 为今天，下标 0 为 13 天前；不伪造历史。
pub fn commit_day_window(
    dates: impl Iterator<Item = OffsetDateTime>,
    today: OffsetDateTime,
) -> [u32; 14] {
    let today_date = today.date();
    let mut buckets = [0u32; 14];
    for date in dates {
        let diff = (today_date - date.date()).whole_days();
        if (0..14).contains(&diff) {
            buckets[13 - diff as usize] = buckets[13 - diff as usize].saturating_add(1);
        }
    }
    buckets
}

/// 包条高度：对数刻度（ln(value + 1)，零值保持最短柱），映射到 `[min_h, max_h]`。
pub fn packet_heights(values: &[u32], min_h: f32, max_h: f32) -> Vec<f32> {
    let max_value = values.iter().copied().max().unwrap_or(0);
    if max_value == 0 {
        return vec![min_h; values.len()];
    }
    let denom = ((max_value as f32) + 1.).ln().max(f32::EPSILON);
    values
        .iter()
        .map(|&value| {
            let ratio = if value == 0 {
                0.
            } else {
                ((value as f32) + 1.).ln() / denom
            };
            min_h + (max_h - min_h) * ratio.clamp(0., 1.)
        })
        .collect()
}

/// 包条：14 根底对齐细柱（宽 3、间距 1.5、高按对数比例），过去柱 ink-2 35%，最后一根（今天）绿。
/// 用高度编码，不用深浅。
pub fn packet_strip(palette: &Palette, values: &[u32], height: f32) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let min_h = (height * 4. / 18.).max(3.);
    let heights = packet_heights(values, min_h, height.max(min_h));
    let last = values.len().saturating_sub(1);
    div()
        .h(px(height))
        .flex()
        .items_end()
        .gap(px(1.5))
        .flex_shrink_0()
        .children(heights.into_iter().enumerate().map(|(index, bar_h)| {
            let color = if index == last {
                ts.green
            } else {
                ts.bar_track
            };
            div()
                .w(px(3.))
                .h(px(bar_h))
                .flex_shrink_0()
                .rounded(px(0.5))
                .bg(color)
        }))
}

/// 折线图归一化坐标：x ∈ [0,1] 从左到右，y ∈ [0,1] 从最低到最高（真实数值对比）。
pub fn trend_points(values: &[u32]) -> Vec<(f32, f32)> {
    if values.is_empty() {
        return Vec::new();
    }
    let max_value = values.iter().copied().max().unwrap_or(0).max(1) as f32;
    let count = values.len();
    values
        .iter()
        .enumerate()
        .map(|(index, &value)| {
            let x = if count <= 1 {
                0.5
            } else {
                index as f32 / (count - 1) as f32
            };
            let y = (value as f32 / max_value).clamp(0., 1.);
            (x, y)
        })
        .collect()
}

fn push_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    let left = point(center.x - radius, center.y);
    let right = point(center.x + radius, center.y);
    builder.move_to(left);
    builder.arc_to(point(radius, radius), px(0.), false, true, right);
    builder.arc_to(point(radius, radius), px(0.), false, true, left);
    builder.close();
}

/// 12pt 点阵网格：铺在纸色拓扑画布底部（edge 50% 细点）。
fn dot_grid(palette: &Palette) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let color = ts.grid_dot;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 1. || height <= 1. {
                return;
            }
            let mut path = PathBuilder::fill();
            let mut y = 6.0_f32;
            while y < height {
                let mut x = 6.0_f32;
                while x < width {
                    push_circle(
                        &mut path,
                        point(bounds.left() + px(x), bounds.top() + px(y)),
                        px(0.9),
                    );
                    x += 12.0;
                }
                y += 12.0;
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 拓扑画布外壳：白卡内一块暖白纸色、8 圆角、12pt 细点网格的区域。
pub fn topology_canvas(palette: &Palette, child: impl IntoElement) -> Div {
    div()
        .relative()
        .w_full()
        .rounded(px(8.))
        .overflow_hidden()
        .bg(palette.canvas)
        .child(dot_grid(palette))
        .child(div().relative().w_full().child(child))
}

/// 拓扑节点数据（三段：触发源 → 仓库 → 结果）。
pub struct TopologyData {
    pub trigger_label: SharedString,
    pub trigger_title: SharedString,
    pub trigger_sub: SharedString,
    pub app_label: SharedString,
    pub app_title: SharedString,
    pub app_sub: SharedString,
    pub result_label: SharedString,
    pub result_value: SharedString,
    pub result_sub: SharedString,
    /// 触发源到仓库的链路标签（等宽 ASCII，如分支名）与样式。
    pub left_link: SharedString,
    pub left_dashed: bool,
    pub left_active: bool,
    /// 仓库到结果的链路标签（等宽 ASCII，如 `+12`）与是否活跃蓝色。
    pub right_link: SharedString,
    pub right_active: bool,
}

/// 节点上方等宽 10pt 小标签 + 白卡（1px edge、8 圆角）或近黑结果节点。
pub fn node_card(
    palette: &Palette,
    label: impl Into<SharedString>,
    title: impl Into<SharedString>,
    sub: impl Into<SharedString>,
    result: bool,
    width: f32,
    height: f32,
) -> AnyElement {
    let ts = palette
        .tailscale
        .expect("tailscale node_card requires tailscale palette");
    let label: SharedString = label.into();
    let title: SharedString = title.into();
    let sub: SharedString = sub.into();
    let compact = width < 120.;
    div()
        .w(px(width))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .h(px(13.))
                .font_family(mono())
                .text_size(theme::font(10.))
                .line_height(relative(1.2))
                .text_color(palette.ink2)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(label),
        )
        .child(if result {
            div()
                .w_full()
                .h(px(height))
                .rounded(px(NODE_RADIUS))
                .bg(ts.anchor)
                .px(px(if compact { 8. } else { 12. }))
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(1.))
                .child(
                    div()
                        .font_family(mono())
                        .text_size(theme::font(if compact { 20. } else { 24. }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.))
                        .text_color(ts.on_anchor)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(title),
                )
                .when(!sub.is_empty(), |this| {
                    this.child(
                        div()
                            .font_family(sans())
                            .text_size(theme::font(if compact { 9.5 } else { 10.5 }))
                            .line_height(relative(1.2))
                            .text_color(ts.on_anchor.opacity(0.72))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(sub),
                    )
                })
        } else {
            div()
                .w_full()
                .h(px(height))
                .rounded(px(NODE_RADIUS))
                .border_1()
                .border_color(ts.edge)
                .bg(palette.surface1)
                .px(px(if compact { 8. } else { 12. }))
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.))
                .child(
                    div()
                        .font_family(sans())
                        .text_size(theme::font(if compact { 12. } else { 13.5 }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.25))
                        .text_color(ts.ink0)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(title),
                )
                .child(
                    div()
                        .font_family(mono())
                        .text_size(theme::font(if compact { 9. } else { 10.5 }))
                        .line_height(relative(1.2))
                        .text_color(palette.ink2)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(sub),
                )
        })
        .into_any_element()
}

/// 链路：1pt edge（或 1.5pt blue 活跃，两端 5pt 实心圆点；或虚线），标签在上方等宽 10pt。
pub fn link_connector(
    palette: &Palette,
    label: impl Into<SharedString>,
    active: bool,
    dashed: bool,
    height: f32,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let label: SharedString = label.into();
    let line_color = if active {
        palette.accent
    } else if dashed {
        palette.hairline_strong
    } else {
        ts.edge
    };
    let line_box_h = height;
    div()
        .flex_1()
        .min_w(px(22.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().h(px(13.)).flex_shrink_0())
        .child(
            div()
                .relative()
                .w_full()
                .h(px(line_box_h))
                .flex()
                .items_center()
                .justify_center()
                .when(!label.is_empty(), |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px(4.))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .px(px(4.))
                                    .rounded(px(3.))
                                    .bg(palette.canvas)
                                    .font_family(mono())
                                    .text_size(theme::font(10.))
                                    .line_height(relative(1.15))
                                    .text_color(if active { ts.blue_ink } else { palette.ink2 })
                                    .whitespace_nowrap()
                                    .child(label),
                            ),
                    )
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let width = f32::from(bounds.size.width);
                            let top = f32::from(bounds.top());
                            let left = f32::from(bounds.left());
                            let mid = top + f32::from(bounds.size.height) / 2.;
                            if dashed {
                                // 虚线：4px 实段 + 3px 空隙，1pt 高。
                                let mut x = 2.0_f32;
                                while x < width - 2. {
                                    let seg_w = (width - 2. - x).min(4.);
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(px(left + x), px(mid - 0.5)),
                                            size(px(seg_w), px(1.)),
                                        ),
                                        line_color,
                                    ));
                                    x += 7.;
                                }
                            } else {
                                let inset = if active { 5.0_f32 } else { 0. };
                                let line_top = if active { mid - 0.75 } else { mid - 0.5 };
                                let line_h = if active { 1.5 } else { 1.0 };
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(px(left + inset), px(line_top)),
                                        size(px((width - inset * 2.).max(0.)), px(line_h)),
                                    ),
                                    line_color,
                                ));
                                if active {
                                    let mut path = PathBuilder::fill();
                                    push_circle(&mut path, point(px(left + 5.), px(mid)), px(2.5));
                                    push_circle(
                                        &mut path,
                                        point(px(left + width - 5.), px(mid)),
                                        px(2.5),
                                    );
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, line_color);
                                    }
                                }
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                ),
        )
        .into_any_element()
}

/// 三节点拓扑画布（Hero / 详情 / 令牌页共用）：触发源 ⋯虚线⋯ 仓库 ——蓝线—— 近黑结果节点。
pub fn topology(palette: &Palette, data: &TopologyData, node_width: f32, max_inner: f32) -> Div {
    let inner = div()
        .w_full()
        .max_w(px(max_inner))
        .mx_auto()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_start()
        .child(node_card(
            palette,
            data.trigger_label.clone(),
            data.trigger_title.clone(),
            data.trigger_sub.clone(),
            false,
            node_width,
            NODE_HEIGHT,
        ))
        .child(link_connector(
            palette,
            data.left_link.clone(),
            data.left_active,
            data.left_dashed,
            NODE_HEIGHT,
        ))
        .child(node_card(
            palette,
            data.app_label.clone(),
            data.app_title.clone(),
            data.app_sub.clone(),
            false,
            node_width,
            NODE_HEIGHT,
        ))
        .child(link_connector(
            palette,
            data.right_link.clone(),
            data.right_active,
            false,
            NODE_HEIGHT,
        ))
        .child(node_card(
            palette,
            data.result_label.clone(),
            data.result_value.clone(),
            data.result_sub.clone(),
            true,
            node_width,
            NODE_HEIGHT,
        ));
    topology_canvas(palette, inner)
}

/// 两节点登录拓扑（设置页）：这台电脑 ⋯虚线 offline⋯ GitHub，在线时链路变蓝并标 active。
#[allow(clippy::too_many_arguments)]
pub fn login_topology(
    palette: &Palette,
    online: bool,
    device_title: impl Into<SharedString>,
    device_sub: impl Into<SharedString>,
    service_title: impl Into<SharedString>,
    service_sub: impl Into<SharedString>,
    node_width: f32,
    max_inner: f32,
) -> Div {
    let inner = div()
        .w_full()
        .max_w(px(max_inner))
        .mx_auto()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_start()
        .child(node_card(
            palette,
            "this device",
            device_title,
            device_sub,
            false,
            node_width,
            NODE_HEIGHT,
        ))
        .child(link_connector(
            palette,
            if online { "active" } else { "offline" },
            online,
            !online,
            NODE_HEIGHT,
        ))
        .child(node_card(
            palette,
            "service",
            service_title,
            service_sub,
            false,
            node_width,
            NODE_HEIGHT,
        ));
    topology_canvas(palette, inner)
}

/// 走势：细线 + 每个数据点 3pt 实心小节点，最后一点 7pt 绿色带光环；没有面积渐变。
pub fn trend_line(palette: &Palette, values: &[u32], height: f32) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let points = trend_points(values);
    let line_color = ts.edge;
    let dot_color = palette.ink2;
    let green = ts.green;
    let hairline = palette.hairline;
    div().w_full().h(px(height)).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                if width <= 1. || height <= 1. || points.is_empty() {
                    return;
                }
                let left = f32::from(bounds.left());
                let top = f32::from(bounds.top());
                let pad_x = 8.0_f32;
                let pad_top = 12.0_f32;
                let pad_bottom = 10.0_f32;
                let plot_w = (width - pad_x * 2.).max(1.);
                let plot_h = (height - pad_top - pad_bottom).max(1.);
                let to_point = |(x, y): (f32, f32)| {
                    (left + pad_x + x * plot_w, top + pad_top + (1. - y) * plot_h)
                };
                // 底部基线与绘图区不变的极淡水平线（细线，不做面积填充）。
                window.paint_quad(fill(
                    Bounds::new(
                        point(px(left + pad_x), px(top + height - pad_bottom)),
                        size(px(plot_w), px(1.)),
                    ),
                    hairline,
                ));
                let last = points.len() - 1;
                let last_pt = to_point(points[last]);
                // 连线。
                if points.len() > 1 {
                    let mut line = PathBuilder::stroke(px(1.25));
                    for (index, point_norm) in points.iter().enumerate() {
                        let (px_x, px_y) = to_point(*point_norm);
                        if index == 0 {
                            line.move_to(point(px(px_x), px(px_y)));
                        } else {
                            line.line_to(point(px(px_x), px(px_y)));
                        }
                    }
                    if let Ok(line) = line.build() {
                        window.paint_path(line, line_color);
                    }
                }
                // 过去的数据点：实心 3pt 小节点。
                let mut dots = PathBuilder::fill();
                for (index, point_norm) in points.iter().enumerate() {
                    if index == last {
                        continue;
                    }
                    let (px_x, px_y) = to_point(*point_norm);
                    push_circle(&mut dots, point(px(px_x), px(px_y)), px(1.5));
                }
                if let Ok(dots) = dots.build() {
                    window.paint_path(dots, dot_color);
                }
                // 最后一点：7pt 绿色 + 光环。
                let mut halo = PathBuilder::fill();
                push_circle(&mut halo, point(px(last_pt.0), px(last_pt.1)), px(5.5));
                if let Ok(halo) = halo.build() {
                    window.paint_path(halo, green.opacity(0.18));
                }
                let mut head = PathBuilder::fill();
                push_circle(&mut head, point(px(last_pt.0), px(last_pt.1)), px(3.5));
                if let Ok(head) = head.build() {
                    window.paint_path(head, green);
                }
            },
        )
        .size_full(),
    )
}

/// 终端块的一行：等宽 key + value（ASCII）。
pub struct TerminalLine {
    pub key: SharedString,
    pub value: SharedString,
    pub green: bool,
}

/// 近黑终端块（每屏唯一锚点）：`$ fork-sync status` + 等宽设备状态行。
pub fn terminal_block(
    palette: &Palette,
    command: impl Into<SharedString>,
    lines: Vec<TerminalLine>,
) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let command: SharedString = command.into();
    div()
        .w_full()
        .rounded(px(8.))
        .bg(ts.anchor)
        .px(px(14.))
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .font_family(mono())
        .text_size(theme::font(11.))
        .line_height(relative(1.45))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().text_color(ts.on_anchor.opacity(0.5)).child("$"))
                .child(div().text_color(ts.on_anchor).child(command)),
        )
        .children(lines.into_iter().map(|line| {
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(76.))
                        .flex_shrink_0()
                        .text_color(ts.on_anchor.opacity(0.5))
                        .child(line.key),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_color(if line.green { ts.green } else { ts.on_anchor })
                        .child(line.value),
                )
        }))
}

/// 标签胶囊：等宽 11、ink-2、1px edge、4 圆角、内距 6×2（只放 ASCII）。
pub fn tag_capsule(palette: &Palette, text: impl Into<SharedString>, blue: bool) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let text: SharedString = text.into();
    div()
        .h(px(22.))
        .px(px(6.))
        .py(px(2.))
        .flex()
        .items_center()
        .flex_shrink_0()
        .rounded(px(4.))
        .border_1()
        .border_color(if blue {
            palette.accent.opacity(0.45)
        } else {
            ts.edge
        })
        .bg(if blue { ts.blue_wash } else { palette.surface1 })
        .font_family(mono())
        .text_size(theme::font(11.))
        .line_height(relative(1.))
        .text_color(if blue { ts.blue_ink } else { palette.ink2 })
        .whitespace_nowrap()
        .child(text)
}

/// 页头：等宽面包屑（`REPOS / 2026-12-27`）+ 30 Semibold 页名 + 计数胶囊 + 说明 + 动作。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let ts = palette
        .tailscale
        .expect("tailscale page_header requires tailscale palette");
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .pb(px(10.))
        .child(
            div()
                .font_family(mono())
                .text_size(theme::font(11.))
                .line_height(relative(1.3))
                .text_color(palette.ink2)
                .whitespace_nowrap()
                .child(format!("{eyebrow} / {}", today_iso()).to_uppercase()),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_family(display())
                        .text_size(theme::font(palette.typography.page_title_size))
                        .font_weight(palette.weight(palette.typography.page_title_weight))
                        .line_height(relative(1.1))
                        .text_color(ts.ink0)
                        .child(title),
                )
                .when_some(count, |this, count| {
                    this.child(div().mb(px(4.)).child(tag_capsule(
                        palette,
                        format!("{count} repos"),
                        false,
                    )))
                })
                .when(!meta.is_empty(), |this| {
                    this.child(
                        div()
                            .mb(px(4.))
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(sans())
                            .text_size(theme::font(13.))
                            .line_height(relative(1.35))
                            .text_color(palette.ink2)
                            .child(meta),
                    )
                })
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// 空态 / 加载态：白卡圆角 8 图标 + 17 Semibold 标题 + 暖灰说明。
pub fn state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let ts = palette
        .tailscale
        .expect("tailscale state requires tailscale palette");
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .text_center()
        .child(if loading {
            crate::ui::widgets::loading_spinner("tailscale-loading", 26., palette.ink2)
        } else {
            div()
                .size(px(44.))
                .rounded(px(NODE_RADIUS))
                .border_1()
                .border_color(ts.edge)
                .bg(palette.surface1)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(leading.unwrap_or(IconName::Inbox))
                        .size(px(20.))
                        .text_color(palette.ink2),
                )
                .into_any_element()
        })
        .child(
            div()
                .font_family(sans())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.25))
                .text_color(ts.ink0)
                .child(title),
        )
        .child(
            div()
                .max_w(px(360.))
                .font_family(sans())
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(6.)).child(action))
        })
        .into_any_element()
}

/// 详情 / 列表的「同屏对比」序列：优先取当前列表里真实 `behind > 0` 的其他仓库，
/// 末项固定为当前选中仓库；不伪造历史。
pub fn same_screen_series(
    data: &gfs_session::table::TableData,
    selected_id: u64,
    slots: usize,
) -> Vec<u32> {
    let others_n = slots.saturating_sub(1);
    let behind_of = |id: u64| data.statuses.get(&id).map_or(0, |status| status.behind);
    let mut others: Vec<u32> = data
        .cells
        .iter()
        .filter(|cell| cell.id != selected_id && behind_of(cell.id) > 0)
        .take(others_n)
        .map(|cell| behind_of(cell.id))
        .collect();
    if others.len() < others_n {
        for cell in data.cells.iter().filter(|cell| cell.id != selected_id) {
            if others.len() >= others_n {
                break;
            }
            others.push(behind_of(cell.id));
        }
    }
    others.resize(others_n, 0);
    others.push(behind_of(selected_id));
    others
}

/// 解析后的 Tailscale 扩展色板（避免调用方重复解包）。
pub fn tokens(palette: &Palette) -> Option<TailscaleSkin> {
    palette.tailscale
}

#[cfg(test)]
mod tests {
    use super::{commit_day_window, iso_date, packet_heights, trend_points};
    use time::{Date, Duration, Month, OffsetDateTime};

    fn utc(year: i32, month: Month, day: u8, hour: u8) -> OffsetDateTime {
        Date::from_calendar_date(year, month, day)
            .unwrap()
            .midnight()
            .assume_utc()
            + Duration::hours(hour as i64)
    }

    #[test]
    fn iso_date_is_ascii_and_zero_padded() {
        let date = Date::from_calendar_date(2026, Month::December, 27).unwrap();
        assert_eq!(iso_date(date), "2026-12-27");
        let early = Date::from_calendar_date(2026, Month::January, 5).unwrap();
        assert_eq!(iso_date(early), "2026-01-05");
    }

    #[test]
    fn commit_day_window_maps_local_days_to_fourteen_slots() {
        let today = utc(2026, Month::December, 27, 15);
        let yesterday_late = utc(2026, Month::December, 26, 23);
        let old = today - Duration::days(20);
        let buckets = commit_day_window([today, yesterday_late, old].into_iter(), today);
        assert_eq!(buckets[13], 1, "今天有最新提交");
        assert_eq!(buckets[12], 1, "昨天 23 点仍算昨天");
        assert_eq!(buckets.iter().sum::<u32>(), 2, "超过 14 天的不计入");
        assert_eq!(buckets[0], 0);
    }

    #[test]
    fn packet_heights_use_log_scale_and_keep_zero_bar_visible() {
        let heights = packet_heights(&[0, 1, 9, 99], 4., 14.);
        assert_eq!(heights.len(), 4);
        assert!((heights[0] - 4.).abs() < 0.01);
        assert!((heights[3] - 14.).abs() < 0.01);
        assert!(heights[0] < heights[1] && heights[1] < heights[2] && heights[2] < heights[3]);
        // 对数刻度：数值 9 只落在约一半高度（ln10 / ln100），9→99 的增量大于 0→1。
        assert!(heights[2] - heights[1] < heights[3] - heights[2]);
        assert!(((heights[2] - 4.) / 10. - 0.5).abs() < 0.05);
        let flat = packet_heights(&[0, 0, 0], 4., 14.);
        assert!(flat.iter().all(|h| (*h - 4.).abs() < 0.01));
    }

    #[test]
    fn trend_points_normalize_x_and_y() {
        assert!(trend_points(&[]).is_empty());
        let points = trend_points(&[0, 5, 10]);
        assert_eq!(points.len(), 3);
        assert!((points[0].0 - 0.).abs() < 0.001);
        assert!((points[2].0 - 1.).abs() < 0.001);
        assert!((points[0].1 - 0.).abs() < 0.001);
        assert!((points[1].1 - 0.5).abs() < 0.001);
        assert!((points[2].1 - 1.).abs() < 0.001);
        // 单点居中；全零不除零。
        assert_eq!(trend_points(&[0]), vec![(0.5, 0.0)]);
        assert_eq!(trend_points(&[7, 7]), vec![(0.0, 1.0), (1.0, 1.0)]);
    }
}
