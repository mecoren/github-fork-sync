//! Dioxus 端视觉布局常量。
//!
//! 状态机计算所需的子集来自 `gfs-state::layout`；这里保留完整集合，
//! 供标题栏、导航、表格、详情栏等渲染代码直接使用。数值与 GPUI 基准一致。

pub const TITLEBAR_HEIGHT: f32 = 48.;
pub const NAV_WIDTH: f32 = 184.;
pub const NAV_RAIL: f32 = 48.;
pub const DETAILS_WIDTH: f32 = 348.;
pub const STATUS_HEIGHT: f32 = 30.;
pub const PAGE_PADDING: f32 = 12.;
pub const CARD_RADIUS: f32 = 8.;
pub const ROW_HEIGHT: f32 = 30.;
pub const HEADER_HEIGHT: f32 = 52.;
pub const METRICS_HEIGHT: f32 = 78.;
pub const BASE_FONT: f32 = 13.;
pub const TOOLBAR_HEIGHT: f32 = 48.;
pub const CAPTION_WIDTH: f32 = 46.;
pub const CAPTION_HEIGHT: f32 = 32.;
pub const NAV_ITEM_HEIGHT: f32 = 36.;
pub const NAV_ITEM_GAP: f32 = 4.;
pub const CELL_PADDING: f32 = 10.;
pub const SELECT_WIDTH: f32 = 36.;
pub const DEFAULT_NAME_WIDTH: f32 = 280.;
pub const NAME_MIN_WIDTH: f32 = 180.;
pub const NAME_MAX_WIDTH: f32 = 900.;
