//! Table row implementation

use crate::core::config::TableRowFlags;

/// Table row data
#[derive(Debug, Clone, Default)]
pub struct TableRow {
    pub id: u32,
    pub flags: TableRowFlags,
    pub index: i32,
    pub min_y: f32,
    pub max_y: f32,
    pub base_y: f32,
    pub cell_count: i32,
    pub cells: Vec<TableCell>,
}

/// Table cell data
#[derive(Debug, Clone, Default)]
pub struct TableCell {
    pub column: i32,
    pub column_index: i32,
    pub id: u32,
    pub flags: TableCellFlags,
    pub clip_rect: crate::math::Rect,
    pub rect: crate::math::Rect,
    pub text_max_x: f32,
    pub content_max_x: f32,
    pub text_offset: f32,
}

/// Table cell flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TableCellFlags: u32 {
        const NONE = 0;
    }
}