//! Table settings

use crate::core::config::TableFlags;

/// Table settings for persistence
#[derive(Debug, Clone, Default)]
pub struct TableSettings {
    pub id: u32,
    pub flags: TableFlags,
    pub columns_count: i32,
    pub columns: Vec<TableColumnSettings>,
    pub ref_scale: f32,
    pub resized_column: i32,
    pub resized_column_next_width: f32,
    pub last_resized_column: i32,
    pub settings_offset: i32,
}

/// Table column settings
#[derive(Debug, Clone, Default)]
pub struct TableColumnSettings {
    pub width: f32,
    pub stretch_weight: f32,
    pub sort_order: i32,
    pub sort_direction: crate::core::config::SortDirection,
    pub display_order: i32,
    pub is_enabled: bool,
    pub is_visible: bool,
    pub is_sorted: bool,
    pub index: i32,
}