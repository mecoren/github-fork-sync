//! Nothing-inspired design tokens for the nsh application.
//!
//! Only the visual language is borrowed: pure void/tile neutrals, a single
//! red accent per screen, dot-matrix numerals, hairline rules and capsule
//! shapes. No brand assets, logos or product names are used.

use nsh_core::prelude::*;

pub use gfs_state::layout::*;

/// nsh 端侧边栏与共享布局基准一致（184），折叠态 48。
pub const RAIL_WIDTH: f32 = NAV_WIDTH;
/// 桌面窗口宽度低于该值时隐藏侧边栏、改用底部导航。
pub const RAIL_BREAKPOINT: f32 = 1080.;

/// Widget 网格外边距。
pub const GUTTER: f32 = 16.;
/// Widget 之间的间隙。
pub const WIDGET_GAP: f32 = 10.;
/// 圆角方块（指标、面板、卡片）。
pub const RADIUS_WIDGET: f32 = 26.;
/// 表格/列表所在的大面板圆角。
pub const RADIUS_PANEL: f32 = 26.;
/// 胶囊按钮、分段控件、输入框。
pub const RADIUS_CAPSULE: f32 = 999.;
/// 小件（复选框/菜单项/浮动层）。
pub const RADIUS_SMALL: f32 = 8.;

#[cfg(target_os = "windows")]
pub const SANS: &str = "Segoe UI Variable Text";
#[cfg(target_os = "windows")]
pub const DISPLAY: &str = "Segoe UI Variable Display";
#[cfg(target_os = "windows")]
pub const MONO: &str = "Cascadia Mono";

#[cfg(target_os = "macos")]
pub const SANS: &str = "PingFang SC";
#[cfg(target_os = "macos")]
pub const DISPLAY: &str = "PingFang SC";
#[cfg(target_os = "macos")]
pub const MONO: &str = "SF Mono";

#[cfg(target_os = "android")]
pub const SANS: &str = "sans-serif";
#[cfg(target_os = "android")]
pub const DISPLAY: &str = "sans-serif";
#[cfg(target_os = "android")]
pub const MONO: &str = "monospace";

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const SANS: &str = "Noto Sans CJK SC";
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const DISPLAY: &str = "Noto Sans CJK SC";
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const MONO: &str = "monospace";

/// 完全透明的颜色占位（避免未选控件绘制底色）。
pub fn clear() -> Hsla {
    Hsla::from(nsh_core::color::rgba(0x00000000))
}

fn hex(value: u32) -> Hsla {
    Hsla::from(nsh_core::color::rgb(value))
}

fn with_alpha(value: u32, alpha: u32) -> Hsla {
    Hsla::from(nsh_core::color::rgba((value << 8) | alpha))
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// 页面底色：深色为 OLED 纯黑，浅色为纸白。
    pub background: Hsla,
    /// Widget 方块。
    pub tile: Hsla,
    /// 方块内的次级面、未选胶囊、输入框。
    pub tile2: Hsla,
    /// 发丝线。
    pub rule: Hsla,
    /// `rule` 的共享别名（表格沿用）。
    pub stroke: Hsla,
    /// 主文字与点阵亮点。
    pub ink: Hsla,
    /// 次要文字（官方 default 灰）。
    pub muted: Hsla,
    /// 注释、单位、编号。
    pub faint: Hsla,
    /// 未点亮的 LED 点。
    pub dot_off: Hsla,
    /// 每屏只出现一次的红。
    pub red: Hsla,
    /// 唯一的反白 widget（深色主题为浅纸，浅色主题为黑块）。
    pub paper: Hsla,
    pub on_paper: Hsla,
    pub paper_dot_off: Hsla,
    pub hover: Hsla,
    pub press: Hsla,
    pub scrim: Hsla,
    pub scroll_thumb: Hsla,
    pub scroll_thumb_hover: Hsla,
    /// 文本链接/选中指示沿用单色语言。
    pub accent: Hsla,
    /// The settings' font scale; layout constants stay at their design size.
    pub scale: f32,
}

impl Palette {
    pub fn new(dark: bool, scale: f32) -> Self {
        if dark {
            let background = hex(0x000000);
            let ink = hex(0xffffff);
            Self {
                dark,
                background,
                tile: hex(0x181818),
                tile2: hex(0x232323),
                rule: hex(0x2c2c2c),
                stroke: hex(0x2c2c2c),
                ink,
                muted: hex(0xb1b3b3),
                faint: hex(0x6f7070),
                dot_off: hex(0x2a2a2a),
                red: hex(0xe5162f),
                paper: hex(0xf4f4f4),
                on_paper: hex(0x000000),
                paper_dot_off: hex(0xd8d9d9),
                hover: hex(0x202020),
                press: hex(0x2f2f2f),
                scrim: with_alpha(0x000000, 0xc4),
                scroll_thumb: hex(0x3c3c3c),
                scroll_thumb_hover: hex(0x6f7070),
                accent: ink,
                scale,
            }
        } else {
            let background = hex(0xf4f4f4);
            let ink = hex(0x0a0a0a);
            Self {
                dark,
                background,
                tile: hex(0xffffff),
                tile2: hex(0xededed),
                rule: hex(0xd8d9d9),
                stroke: hex(0xd8d9d9),
                ink,
                muted: hex(0x595a5a),
                faint: hex(0x6f7070),
                dot_off: hex(0xd8d9d9),
                red: hex(0xc8102e),
                paper: hex(0x181818),
                on_paper: hex(0xf4f4f4),
                paper_dot_off: hex(0x2a2a2a),
                hover: hex(0xededed),
                press: hex(0xdedede),
                scrim: with_alpha(0x000000, 0x6e),
                scroll_thumb: hex(0xb1b3b3),
                scroll_thumb_hover: hex(0x6f7070),
                accent: ink,
                scale,
            }
        }
    }

    pub fn font(&self, size: f32) -> Points {
        nsh_core::geometry::px(size * self.scale)
    }

    /// Status colors stay monochrome: shape and ink weight carry meaning;
    /// red is reserved for the screen's single accent.
    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
        use gfs_model::StatusKind::*;
        match kind {
            Behind | Problem => self.ink,
            Ahead | Checking => self.muted,
            Latest | Synced => self.muted,
            Unknown => self.faint,
        }
    }
}
