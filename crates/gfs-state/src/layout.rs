//! 状态机计算时用到的布局常量。它们与各端的视觉规格同源（GPUI `theme.rs`），
//! 用来推算表格可用宽度、名称列宽和详情栏宽度上下限。

/// 侧边导航展开时的宽度。
pub const NAV_WIDTH: f32 = 184.;
/// 侧边导航收起成图标栏时的宽度。
pub const NAV_RAIL: f32 = 48.;
/// 页面内容四周的内边距。
pub const PAGE_PADDING: f32 = 12.;
/// 详情栏的默认宽度。
pub const DETAILS_WIDTH: f32 = 348.;
/// 表格最左侧选择列的宽度（固定，不可拖动）。
pub const SELECT_WIDTH: f32 = 36.;
/// 名称列的默认宽度。
pub const DEFAULT_NAME_WIDTH: f32 = 280.;
/// 名称列的最小宽度。
pub const NAME_MIN_WIDTH: f32 = 180.;
/// 名称列的最大宽度。
pub const NAME_MAX_WIDTH: f32 = 900.;
/// 表格单元格左右两侧的内边距。
pub const CELL_PADDING: f32 = 10.;
