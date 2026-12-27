//! Monzo-inspired 皮肤的纯视觉原语与纯计算函数。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Monzo 的商标、Logo 或业务素材。
//! 所有文案与数字来自本应用真实仓库 / Token / 设置数据；Monzo 分支一律不用等宽字体。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, MonzoSkin, Palette};

/// 珊瑚卡信用卡比例 1.586:1 与圆角 20pt（规范 §1、§7.1）。
pub const CORAL_RATIO: f32 = 1.586;
pub const CARD_RADIUS: f32 = 20.;
/// 珊瑚卡高度：与右侧 136 Pots + 16 间距 + 96 汇总卡总高一致。
pub const CARD_HEIGHT: f32 = 248.;
/// 页边距 20pt（规范 §2）。
pub const MARGIN: f32 = 20.;
/// 令牌 / 设置页居中列宽（桌面宽屏适配）。
pub const COLUMN: f32 = 980.;

/// 展示数字与标题：Oldschool Grotesk / SF Pro Heavy 的 Windows 替身（中文回退雅黑）。
pub fn display() -> SharedString {
    theme::display()
}

/// 功能文字：Monzo Sans 替身（Segoe UI Variable Text + 雅黑回退），绝不返回等宽字体。
pub fn sans() -> SharedString {
    theme::sans()
}

/// 今日日期："12月27日 · 周日"。
pub fn today() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let month = match now.month() {
        Month::January => "1月",
        Month::February => "2月",
        Month::March => "3月",
        Month::April => "4月",
        Month::May => "5月",
        Month::June => "6月",
        Month::July => "7月",
        Month::August => "8月",
        Month::September => "9月",
        Month::October => "10月",
        Month::November => "11月",
        Month::December => "12月",
    };
    let weekday = match now.weekday() {
        Weekday::Monday => "周一",
        Weekday::Tuesday => "周二",
        Weekday::Wednesday => "周三",
        Weekday::Thursday => "周四",
        Weekday::Friday => "周五",
        Weekday::Saturday => "周六",
        Weekday::Sunday => "周日",
    };
    format!("{month}{}日 · {weekday}", now.day())
}

/// MoneyText：整数 Heavy/Bold，单位 0.5 倍字号顶部对齐（不用 baselineOffset），非等宽字体。
pub fn money(
    value: impl Into<SharedString>,
    unit: impl Into<SharedString>,
    size: f32,
    color: Hsla,
) -> Div {
    let unit_size = size * 0.5;
    let pad_top = ((size - unit_size) * 0.22).max(0.);
    let unit: SharedString = unit.into();
    div()
        .flex()
        .items_start()
        .gap(px((size * 0.06).max(2.)))
        .font_family(display())
        .text_color(color)
        .child(
            div()
                .text_size(theme::font(size))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.))
                .child(value.into()),
        )
        .when(!unit.is_empty(), |this| {
            this.child(
                div()
                    .pt(px(pad_top))
                    .font_family(sans())
                    .text_size(theme::font(unit_size))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .child(unit),
            )
        })
}

fn seed_slot(seed: &str, len: usize) -> usize {
    let hash = seed.bytes().fold(0usize, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(byte as usize)
    });
    hash % len.max(1)
}

pub fn avatar_tint(palette: &Palette, seed: &str) -> Hsla {
    palette.monzo.map_or(palette.surface2, |monzo| {
        monzo.avatar_bg[seed_slot(seed, 6)]
    })
}

/// 正圆头像：柔和淡彩底 + 1pt hair 发丝圈（规范 §7.3）+ 海军蓝（暗色浅墨）通用图标。
pub fn avatar(palette: &Palette, seed: &str, icon: IconName, size: f32) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .border_color(palette.hairline)
        .bg(avatar_tint(palette, seed))
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(icon)
                .size(px(size * 0.44))
                .text_color(palette.ink),
        )
}

/// 卡面 5 格芯片：圆角矩形白 22% 填充，内部 0.75pt 细线分成 5 格（规范 §7.1）。
pub fn chip(monzo: &MonzoSkin) -> AnyElement {
    let line_color = monzo.chip_line;
    div()
        .relative()
        .w(px(34.))
        .h(px(25.))
        .rounded(px(5.))
        .overflow_hidden()
        .bg(monzo.chip_fill)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    if w <= 1. || h <= 1. {
                        return;
                    }
                    let x1 = left + w * 0.34;
                    let x2 = left + w * 0.68;
                    let ym = top + h * 0.5;
                    let mut path = PathBuilder::stroke(px(0.75));
                    path.move_to(point(px(x1), px(top)));
                    path.line_to(point(px(x1), px(top + h)));
                    path.move_to(point(px(x2), px(top)));
                    path.line_to(point(px(x2), px(top + h)));
                    path.move_to(point(px(left), px(ym)));
                    path.line_to(point(px(x1), px(ym)));
                    path.move_to(point(px(x2), px(ym)));
                    path.line_to(point(px(left + w), px(ym)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, line_color);
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

/// CardBars（§8.1）：白 30% 地平线 + 过去日 3pt 小刻度 + 今天 10pt 白圆头柱 + 柱顶白数值。
pub fn card_bars(palette: &Palette, past: &[u32], today_value: u32) -> Div {
    let Some(monzo) = palette.monzo else {
        return div();
    };
    let max_ref = past
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
        .max(today_value)
        .max(1);
    // 今天柱高限定在 26..58，柱顶留 20px 给数值标签。
    let bar_h = 26. + 32. * (today_value as f32 / max_ref as f32).min(1.);
    let mut chart = div()
        .relative()
        .w(px(120.))
        .h(px(78.))
        .flex_shrink_0()
        // 地平线画在最底层。
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(1.))
                .bg(monzo.horizon),
        );
    // 过去 13 天的 3pt 小刻度（宽 3、圆头，位于地平线之上、不与文字重叠）。
    for index in 0..13 {
        let value = past.get(index).copied().unwrap_or(0);
        let tick_h = 4. + 5. * (value as f32 / max_ref as f32).min(1.);
        let x = 2. + index as f32 * (100. / 13.);
        chart = chart.child(
            div()
                .absolute()
                .left(px(x))
                .bottom(px(1.))
                .w(px(3.))
                .h(px(tick_h))
                .rounded(px(1.5))
                .bg(monzo.on_coral.opacity(0.52)),
        );
    }
    chart
        .child(
            div()
                .absolute()
                .right_0()
                .top_0()
                .font_family(display())
                .text_size(theme::font(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.2))
                .text_color(monzo.on_coral)
                .child(today_value.to_string()),
        )
        .child(
            div()
                .absolute()
                .right(px(0.))
                .bottom_0()
                .w(px(10.))
                .h(px(bar_h))
                .rounded(px(5.))
                .bg(monzo.on_coral),
        )
}

/// CoralCard 实物卡的数据：全部由调用方从真实仓库 / 设置数据组装。
pub struct CoralCardData {
    pub eyebrow: SharedString,
    pub value: u32,
    pub unit: SharedString,
    pub name: SharedString,
    /// 卡号式 tabular 数据（例如 `3 → 31`），`→` 两侧留空。
    pub serial: SharedString,
    pub past: Vec<u32>,
}

/// 热珊瑚实物卡：1.586:1、20pt 圆角、平涂珊瑚 + 白 18% 内描边 + 左上哑光高光 +
/// 唯一 coral 25% 柔影；四象限排布保证文字与图表不叠压，珊瑚上只放白字。
pub fn coral_card(palette: &Palette, data: CoralCardData, width: f32, height: f32) -> Div {
    let monzo = palette.monzo.expect("coral_card requires monzo palette");
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .rounded(px(CARD_RADIUS))
        .shadow(monzo.card_shadow())
        .child(
            div()
                .relative()
                .size_full()
                .rounded(px(CARD_RADIUS))
                .overflow_hidden()
                .bg(monzo.coral)
                // 唯一允许的卡面哑光斜向高光：白 10% → 0。
                .child(div().absolute().inset_0().bg(linear_gradient(
                    135.,
                    linear_color_stop(monzo.card_sheen, 0.),
                    linear_color_stop(monzo.card_sheen.opacity(0.), 0.62),
                )))
                // 1pt 白 18% 内描边卡边。
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(CARD_RADIUS))
                        .border_1()
                        .border_color(monzo.card_rim),
                )
                .child(
                    div()
                        .relative()
                        .size_full()
                        .p(px(16.))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .text_color(monzo.on_coral)
                        .child(
                            div()
                                .h(px(25.))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .font_family(sans())
                                        .text_size(theme::font(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .line_height(relative(1.2))
                                        .text_color(monzo.card_eyebrow)
                                        .child(data.eyebrow),
                                )
                                .child(chip(&monzo)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(money(
                                    data.value.to_string(),
                                    data.unit,
                                    60.,
                                    monzo.on_coral,
                                ))
                                .child(
                                    div()
                                        .mt(px(4.))
                                        .max_w(px(225.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .font_family(sans())
                                        .text_size(theme::font(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .line_height(relative(1.25))
                                        .text_color(monzo.on_coral)
                                        .child(data.name),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .justify_between()
                                .child(
                                    div()
                                        .max_w(px(212.))
                                        .pb(px(3.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .font_family(display())
                                        .text_size(theme::font(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .line_height(relative(1.2))
                                        .text_color(monzo.card_eyebrow)
                                        .child(data.serial),
                                )
                                .child(card_bars(palette, &data.past, data.value)),
                        ),
                ),
        )
}

/// TrendBars：14 根圆头柱，非当前柱海军蓝 16%（`bar_track`），当前柱珊瑚色并在柱顶标数值。
pub fn trend_bars(palette: &Palette, values: &[u32], height: f32) -> Div {
    let monzo = palette.monzo.expect("trend_bars requires monzo palette");
    let max_ref = values.iter().copied().max().unwrap_or(0).max(1);
    let plot_h = (height - 26.).max(24.);
    let label = values.last().copied().unwrap_or(0);
    // 非零柱保底 32% 高度，避免柱顶圆弧占满全高变成圆豆；柱顶圆头 + 直柱身。
    let heights: Vec<f32> = values
        .iter()
        .map(|value| {
            let ratio = (*value as f32 / max_ref as f32).min(1.);
            if *value == 0 {
                5.
            } else {
                plot_h * 0.32 + plot_h * 0.68 * ratio
            }
        })
        .collect();
    let track_color = monzo.bar_track;
    let today_color = monzo.coral;
    div()
        .w_full()
        .h(px(height))
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .h(px(18.))
                .flex()
                .items_center()
                .justify_end()
                .pr(px(2.))
                .font_family(display())
                .text_size(theme::font(12.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.2))
                .text_color(monzo.coral_ink)
                .child(label.to_string()),
        )
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let left = f32::from(bounds.left());
                    let bottom = f32::from(bounds.top()) + h;
                    let n = heights.len().max(1) as f32;
                    let gap = 6.0_f32;
                    let bw = ((w - gap * (n - 1.)) / n).max(3.);
                    let last_ix = heights.len().saturating_sub(1);
                    for (index, &bar_h) in heights.iter().enumerate() {
                        let x = left + index as f32 * (bw + gap);
                        let top = bottom - bar_h;
                        let r = (bw * 0.36).min(5.5).min(bar_h * 0.5);
                        let cx_left = x + r;
                        let cx_right = x + bw - r;
                        let cy = top + r;
                        let mut path = PathBuilder::fill();
                        path.move_to(point(px(x), px(bottom)));
                        path.line_to(point(px(x), px(cy)));
                        // 左上四分之一圆弧（θ 从 π 到 π/2）。
                        for step in 1..=8 {
                            let theta = std::f32::consts::PI
                                - std::f32::consts::FRAC_PI_2 * (step as f32 / 8.);
                            let px_x = cx_left + r * theta.cos();
                            let px_y = cy - r * theta.sin();
                            path.line_to(point(px(px_x), px(px_y)));
                        }
                        // 右上四分之一圆弧（θ 从 π/2 到 0）。
                        for step in 1..=8 {
                            let theta = std::f32::consts::FRAC_PI_2 * (1. - step as f32 / 8.);
                            let px_x = cx_right + r * theta.cos();
                            let px_y = cy - r * theta.sin();
                            path.line_to(point(px(px_x), px(px_y)));
                        }
                        path.line_to(point(px(x + bw), px(bottom)));
                        path.close();
                        let color = if index == last_ix {
                            today_color
                        } else {
                            track_color
                        };
                        if let Ok(path) = path.build() {
                            window.paint_path(path, color);
                        }
                    }
                },
            )
            .w_full()
            .h(px(plot_h))
            .flex_shrink_0(),
        )
        .child(
            div()
                .w_full()
                .h(px(1.))
                .mt(px(1.))
                .flex_shrink_0()
                .bg(palette.hairline),
        )
}

/// Pots 淡彩罐：固定高度（上方 136 / 通栏 96），左上 36 白圆图标，右上角 52pt 封面图标
/// 与文字象限错开（规范 §7.7、§8.2、§9）。
pub fn pot(
    palette: &Palette,
    bg: Hsla,
    icon: IconName,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    height: f32,
    wide: bool,
) -> Div {
    let monzo = palette.monzo.expect("pot requires monzo palette");
    let circle = div()
        .size(px(36.))
        .flex_shrink_0()
        .rounded_full()
        .bg(monzo.on_coral)
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).size(px(17.)).text_color(monzo.navy));
    let texts = div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_family(sans())
                .text_size(theme::font(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.25))
                .text_color(monzo.pot_ink)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(title.into()),
        )
        .child(
            div()
                .font_family(sans())
                .text_size(theme::font(12.))
                .line_height(relative(1.3))
                .text_color(monzo.pot_muted)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(subtitle.into()),
        );
    let base = div()
        .relative()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .rounded(px(palette.shape.panel_radius))
        .overflow_hidden()
        .bg(bg)
        .p(px(14.))
        // 右上角 52pt 封面大图标（与左上白圆对侧、与文字象限分离）。
        .child(
            div()
                .absolute()
                .top(px(8.))
                .right(px(10.))
                .size(px(52.))
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(icon).size(px(50.)).text_color(monzo.pot_cover)),
        );
    if wide {
        base.flex()
            .items_center()
            .gap(px(12.))
            .child(circle)
            .child(texts.pr(px(56.)).flex_1())
    } else {
        base.flex()
            .flex_col()
            // 14 + 36 + 10 = 60，刚好落在封面图标下缘（8+52=60）之下。
            .child(circle)
            .child(div().mt(px(10.)).w_full().min_w_0().child(texts))
    }
}

/// StreakCard：左宽体大号「N 天」+ 右 7×4 点阵（白卡，无硬框无投影）。
pub fn streak_card(palette: &Palette, streak: usize, dots: [StreakDot; 28]) -> Div {
    let monzo = palette.monzo.expect("streak_card requires monzo palette");
    let rows = (0..4).map(|row| {
        div()
            .flex()
            .items_center()
            .gap(px(7.))
            .children((0..7).map(|col| {
                let dot = dots[row * 7 + col];
                let color = match dot {
                    StreakDot::Done => monzo.dot_done,
                    StreakDot::Today => monzo.coral,
                    StreakDot::Empty => palette.hairline,
                };
                div().size(px(8.)).rounded_full().bg(color)
            }))
    });
    palette
        .card(
            div()
                .w_full()
                .p(px(16.))
                .flex()
                .items_center()
                .justify_between(),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .font_family(sans())
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.3))
                        .text_color(palette.ink2)
                        .child("近 28 天连续活跃"),
                )
                .child(money(streak.to_string(), "天", 42., palette.ink)),
        )
        .child(div().flex().flex_col().gap(px(7.)).children(rows))
}

/// 底部主按钮 / 输入胶囊的 canvas 渐隐托底（规范 §6、§7.8 允许的唯一界面层渐变）。
pub fn bottom_fade(palette: &Palette, child: impl IntoElement) -> Div {
    div()
        .relative()
        .w_full()
        .flex_shrink_0()
        .pt(px(24.))
        .pb(px(14.))
        .px(px(16.))
        .child(div().absolute().inset_0().bg(linear_gradient(
            180.,
            linear_color_stop(palette.canvas.opacity(0.), 0.),
            linear_color_stop(palette.canvas, 0.5),
        )))
        .child(div().relative().w_full().child(child))
}

/// 页头：日期与事实眉题 + 温暖粗体大标题 + 海军蓝 8% 计数胶囊 + 右侧胶囊动作组。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let monzo = palette
        .monzo
        .expect("monzo page_header requires monzo palette");
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .pb(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .font_family(sans())
                .text_size(theme::font(12.5))
                .line_height(relative(1.3))
                .text_color(palette.ink2)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(today()))
                .child(div().text_color(palette.ink3).child("·"))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(if meta.is_empty() {
                            SharedString::from(eyebrow.to_owned())
                        } else {
                            meta
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(
                    div()
                        .min_w_0()
                        .flex_shrink_1()
                        .whitespace_nowrap()
                        .font_family(display())
                        .text_size(theme::font(palette.typography.page_title_size))
                        .font_weight(palette.weight(palette.typography.page_title_weight))
                        .line_height(relative(1.12))
                        .text_color(palette.ink)
                        .child(title),
                )
                .when_some(count, |this, count| {
                    this.child(
                        div()
                            .mb(px(4.))
                            .h(px(24.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(999.))
                            .bg(monzo.glass_pill)
                            .font_family(sans())
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.components.nav_selected_fg)
                            .child(count.to_string()),
                    )
                })
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// 空态 / 加载态：柔和正圆图标块 + 粗体标题 + slate 说明 + 胶囊动作。
pub fn state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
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
            loading_spinner(palette, "monzo-loading")
        } else {
            div()
                .size(px(68.))
                .rounded_full()
                .bg(avatar_tint(palette, &title))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(leading.unwrap_or(IconName::Inbox))
                        .size(px(28.))
                        .text_color(palette.ink),
                )
                .into_any_element()
        })
        .child(
            div()
                .font_family(sans())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.25))
                .text_color(palette.ink)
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

fn loading_spinner(palette: &Palette, id: &'static str) -> AnyElement {
    crate::ui::widgets::loading_spinner(id, 28., palette.ink2)
}

/// 7×4 连续活跃点阵的单格状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreakDot {
    Done,
    Today,
    Empty,
}

/// 连续活跃天数（含今天若有提交，否则截至昨天的连续提交天数）；输入 28 天，下标 27 为今天。
/// 截至昨天（下标 26）往回连续活跃的天数。
fn yesterday_run(active: &[bool; 28]) -> usize {
    active[..27].iter().rev().take_while(|&&day| day).count()
}

pub fn consecutive_streak(active: &[bool; 28]) -> usize {
    let past = yesterday_run(active);
    past + usize::from(active[27])
}

/// 7×4 点阵状态：今天恒为珊瑚点，截至昨天连续活跃的日子为 Done，其余为 Empty。
pub fn streak_dots(active: &[bool; 28]) -> [StreakDot; 28] {
    let past = yesterday_run(active);
    let mut dots = [StreakDot::Empty; 28];
    dots[27 - past..27].fill(StreakDot::Done);
    dots[27] = StreakDot::Today;
    dots
}

/// 从 `app.repos` 最近提交日期计算近 28 天活跃标记（下标 27 = 今天，本地日期）。
pub fn activity_window(
    dates: impl Iterator<Item = OffsetDateTime>,
    today: OffsetDateTime,
) -> [bool; 28] {
    let today_date = today.date();
    let mut flags = [false; 28];
    for date in dates {
        let day = date.date();
        let diff = (today_date - day).whole_days();
        if (0..28).contains(&diff) {
            flags[27 - diff as usize] = true;
        }
    }
    flags
}

#[cfg(test)]
mod tests {
    use super::{StreakDot, activity_window, consecutive_streak, streak_dots};
    use time::{Date, Month};

    #[test]
    fn consecutive_streak_counts_run_ending_today_or_yesterday() {
        assert_eq!(consecutive_streak(&[false; 28]), 0);

        let mut only_today = [false; 28];
        only_today[27] = true;
        assert_eq!(consecutive_streak(&only_today), 1);

        let mut five_including_today = [false; 28];
        five_including_today[23..=27].fill(true);
        assert_eq!(consecutive_streak(&five_including_today), 5);

        // 今天还没提交但昨天为止连续 5 天：连续记录不提前断在今天。
        let mut five_ending_yesterday = [false; 28];
        five_ending_yesterday[22..=26].fill(true);
        assert_eq!(consecutive_streak(&five_ending_yesterday), 5);

        // 更早的孤立活跃日不打断当前连续段。
        let mut with_gap = five_ending_yesterday;
        with_gap[10] = true;
        with_gap[15] = true;
        assert_eq!(consecutive_streak(&with_gap), 5);

        assert_eq!(consecutive_streak(&[true; 28]), 28);
    }

    #[test]
    fn streak_dots_marks_today_coral_and_past_run_done() {
        let empty = streak_dots(&[false; 28]);
        assert_eq!(empty[27], StreakDot::Today);
        assert!(empty[..27].iter().all(|dot| *dot == StreakDot::Empty));

        let mut active = [false; 28];
        active[25..=27].fill(true); // 昨天、前天 + 今天共 3 天连续
        active[20] = true; // 更早孤立一天不点亮
        let dots = streak_dots(&active);
        assert_eq!(dots[27], StreakDot::Today);
        assert_eq!(dots[26], StreakDot::Done);
        assert_eq!(dots[25], StreakDot::Done);
        assert_eq!(dots[24], StreakDot::Empty);
        assert_eq!(dots[20], StreakDot::Empty);
        let lit = dots.iter().filter(|d| **d != StreakDot::Empty).count();
        assert_eq!(lit, consecutive_streak(&active));
    }

    #[test]
    fn activity_window_maps_local_calendar_days_to_28_slots() {
        let today = Date::from_calendar_date(2026, Month::December, 27)
            .unwrap()
            .midnight()
            .assume_utc();
        let d26 = Date::from_calendar_date(2026, Month::December, 26)
            .unwrap()
            .midnight()
            .assume_utc()
            + time::Duration::hours(23);
        let old = today - time::Duration::days(30);
        let flags = activity_window([d26, old, today].into_iter(), today);
        assert!(flags[27], "今天有提交");
        assert!(flags[26], "昨天有提交（含 23 点）");
        assert!(!flags[25]);
        assert_eq!(consecutive_streak(&flags), 2);
    }
}
