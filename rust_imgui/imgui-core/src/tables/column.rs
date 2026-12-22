//! Table column implementation

use crate::math::Vec2;
use crate::core::config::{TableColumnFlags, TableFlags};

/// Table column data
#[derive(Debug, Clone, Default)]
pub struct TableColumn {
    pub id: u32,
    pub flags: TableColumnFlags,
    pub index: i32,
    pub display_order: i32,
    pub sort_order: i32,
    pub width_given: f32,
    pub width_request: f32,
    pub width_auto: f32,
    pub width_or_weight: f32,
    pub stretch_weight: f32,
    pub init_stretch_weight_or_width: f32,
    pub name_offset: i32,
    pub name_buf_len: i32,
    pub user_id: u32,
    pub clip_rect: crate::math::Rect,
    pub work_min_x: f32,
    pub work_max_x: f32,
    pub item_width: f32,
    pub content_max_x_frozen: f32,
    pub content_max_x_unfrozen: f32,
    pub content_max_x_headers_used: f32,
    pub content_max_x_headers_ideal: f32,
    pub last_frame_active: i32,
    pub seen_in_sort: bool,
    pub is_enabled: bool,
    pub is_visible: bool,
    pub is_sorted: bool,
    pub is_hovered: bool,
    pub is_request_output: bool,
    pub is_request_sort: bool,
    pub is_request_sort_desc: bool,
    pub is_request_sort_multi: bool,
}