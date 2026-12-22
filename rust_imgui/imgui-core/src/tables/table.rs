//! Table implementation

use crate::math::{Vec2, Rect};
use crate::core::{Id, TableFlags, TableColumnFlags, SortDirection, TableSortSpecs, TableColumnSortSpecs, Condition};
use crate::drawing::DrawList;

/// Table
#[derive(Debug, Clone)]
pub struct Table {
    pub id: Id,
    pub flags: TableFlags,
    pub columns: Vec<TableColumn>,
    pub current_row: i32,
    pub current_column: i32,
    pub row_cell_data: Vec<TableCellData>,
    pub row_bg_color: u32,
    pub row_bg_target: u32,
    pub freeze_rows_request: i32,
    pub freeze_rows_count: i32,
    pub freeze_cols_request: i32,
    pub freeze_cols_count: i32,
    pub ref_scale: f32,
    pub ang_headers: Vec<TableAngledHeader>,
    pub sort_specs: TableSortSpecs,
    pub sort_specs_dirty: bool,
    pub is_sorting_enabled: bool,
    pub is_context_menu_open: bool,
    pub is_settings_request_load: bool,
    pub is_default_display_order: bool,
    pub is_active: bool,
    pub is_hovered: bool,
    pub held_header_column: i32,
    pub held_header_column_is_ang: bool,
    pub resized_column: i32,
    pub resized_column_next_width: f32,
    pub last_resized_column: i32,
    pub auto_fit_single_column: i32,
    pub hovered_column_body: i32,
    pub instance_interacted: bool,
    pub outer_rect: Rect,
    pub inner_rect: Rect,
    pub work_rect: Rect,
    pub inner_clip_rect: Rect,
    pub outer_clip_rect: Rect,
    pub freeze_rows_clip_rect: Rect,
    pub freeze_cols_clip_rect: Rect,
    pub settings_offset: i32,
}

#[derive(Debug, Clone, Default)]
pub struct TableColumn {
    pub id: Id,
    pub name_offset: i32,
    pub display_order: i32,
    pub sort_order: i32,
    pub sort_direction: SortDirection,
    pub flags: TableColumnFlags,
    pub width_given: f32,
    pub width_auto: f32,
    pub width_request: f32,
    pub width_request_auto: f32,
    pub min_x: f32,
    pub max_x: f32,
    pub start_offset: f32,
    pub offset: f32,
    pub clip_rect: Rect,
    pub ang_header: Option<*mut TableAngledHeader>,
    pub is_enabled: bool,
    pub is_user_enabled: bool,
    pub is_user_enabled_next_frame: bool,
    pub sort_direction_is_user: bool,
    pub prev_sort_direction_is_user: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TableCellData {
    pub column: i32,
    pub clip_rect: Rect,
    pub rect: Rect,
    pub nav_rect: Rect,
    pub column_width: f32,
    pub text_base_offset: f32,
}

#[derive(Debug, Clone, Default)]
pub struct TableAngledHeader {
    pub column: i32,
    pub size: f32,
    pub angle: f32,
    pub text: String,
}

/// Table builder
pub struct TableBuilder<'a> {
    ui: &'a mut crate::core::Ui<'a>,
    id: String,
    flags: TableFlags,
    columns_count: i32,
    outer_size: Vec2,
    inner_width: f32,
}

impl<'a> TableBuilder<'a> {
    pub fn new(ui: &'a mut crate::core::Ui<'a>, id: impl AsRef<str>) -> Self {
        Self {
            ui,
            id: id.as_ref().to_string(),
            flags: TableFlags::NONE,
            columns_count: 0,
            outer_size: Vec2::zero(),
            inner_width: 0.0,
        }
    }

    pub fn flags(mut self, flags: TableFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn columns_count(mut self, count: i32) -> Self {
        self.columns_count = count;
        self
    }

    pub fn outer_size(mut self, size: Vec2) -> Self {
        self.outer_size = size;
        self
    }

    pub fn inner_width(mut self, width: f32) -> Self {
        self.inner_width = width;
        self
    }

    pub fn build<F: FnOnce(&mut Table)>(self, f: F) -> bool {
        // Would call BeginTable
        let mut table = Table::default();
        f(&mut table);
        // Would call EndTable
        true
    }
}

/// Begin table
pub fn begin_table<'a>(ui: &'a mut crate::core::Ui<'a>, id: impl AsRef<str>, columns_count: i32) -> TableBuilder<'a> {
    TableBuilder::new(ui, id).columns_count(columns_count)
}

/// End table
pub fn end_table<'a>(ui: &'a mut crate::core::Ui<'a>) {
    // Would call EndTable
}

/// Table next row
pub fn table_next_row<'a>(ui: &'a mut crate::core::Ui<'a>, flags: TableRowFlags, min_row_height: f32) {
    // Would call TableNextRow
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TableRowFlags: u32 {
        const NONE = 0;
        const HEADERS = 1 << 0;
    }
}

/// Table next column
pub fn table_next_column<'a>(ui: &'a mut crate::core::Ui<'a>) -> bool {
    // Would call TableNextColumn
    false
}

/// Table set column index
pub fn table_set_column_index<'a>(ui: &'a mut crate::core::Ui<'a>, column_index: i32) -> bool {
    // Would call TableSetColumnIndex
    false
}

/// Table setup column
pub fn table_setup_column<'a>(
    ui: &'a mut crate::core::Ui<'a>,
    label: impl AsRef<str>,
    flags: TableColumnFlags,
    init_width_or_weight: f32,
    user_id: Id,
) {
    // Would call TableSetupColumn
}

/// Table setup scroll freeze
pub fn table_setup_scroll_freeze<'a>(ui: &'a mut crate::core::Ui<'a>, cols: i32, rows: i32) {
    // Would call TableSetupScrollFreeze
}

/// Table headers row
pub fn table_headers_row<'a>(ui: &'a mut crate::core::Ui<'a>) {
    // Would call TableHeadersRow
}

/// Table header
pub fn table_header<'a>(ui: &'a mut crate::core::Ui<'a>, label: impl AsRef<str>) {
    // Would call TableHeader
}

/// Table get sort specs
pub fn table_get_sort_specs<'a>(ui: &'a mut crate::core::Ui<'a>) -> Option<&'a TableSortSpecs> {
    // Would return sort specs
    None
}

/// Table get column count
pub fn table_get_column_count<'a>(ui: &'a mut crate::core::Ui<'a>) -> i32 {
    // Would return column count
    0
}

/// Table get column index
pub fn table_get_column_index<'a>(ui: &'a mut crate::core::Ui<'a>) -> i32 {
    // Would return column index
    0
}

/// Table get row index
pub fn table_get_row_index(ui: &mut crate::core::Ui) -> i32 {
    // Would return row index
    0
}

/// Table get column name
pub fn table_get_column_name(ui: &mut crate::core::Ui, column_index: i32) -> Option<String> {
    // Would return column name
    None
}

/// Table get column flags
pub fn table_get_column_flags(ui: &mut crate::core::Ui, column_index: i32) -> TableColumnFlags {
    // Would return column flags
    TableColumnFlags::NONE
}

/// Table set column enabled
pub fn table_set_column_enabled(ui: &mut crate::core::Ui, column_index: i32, enabled: bool) {
    // Would set column enabled
}

/// Table set column width
pub fn table_set_column_width(ui: &mut crate::core::Ui, column_index: i32, width: f32) {
    // Would set column width
}

/// Table get column width
pub fn table_get_column_width(ui: &mut crate::core::Ui, column_index: i32) -> f32 {
    // Would return column width
    0.0
}

/// Table get column offset
pub fn table_get_column_offset(ui: &mut crate::core::Ui, column_index: i32) -> f32 {
    // Would return column offset
    0.0
}

/// Table get column sum width
pub fn table_get_column_sum_width(ui: &mut crate::core::Ui, column_index: i32) -> f32 {
    // Would return column sum width
    0.0
}