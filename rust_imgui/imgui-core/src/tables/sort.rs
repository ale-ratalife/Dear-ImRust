//! Table sorting implementation

use crate::core::config::SortDirection;

/// Table sort specs
#[derive(Debug, Clone, Default)]
pub struct TableSortSpecs {
    pub specs: Vec<TableColumnSortSpecs>,
    pub specs_dirty: bool,
    pub specs_count: i32,
}

/// Table column sort specs
#[derive(Debug, Clone, Default)]
pub struct TableColumnSortSpecs {
    pub column_index: i32,
    pub sort_direction: SortDirection,
    pub sort_order: i32,
}