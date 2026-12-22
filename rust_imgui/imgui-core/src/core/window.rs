//! Window management

use crate::math::{Vec2, Vec4};
use crate::core::config::{WindowFlags};

/// Window state
#[derive(Debug, Clone)]
pub struct Window {
    pub name: String,
    pub id: u32,
    pub flags: WindowFlags,
    pub pos: Vec2,
    pub size: Vec2,
    pub size_full: Vec2,
    pub content_size: Vec2,
    pub content_size_ideal: Vec2,
    pub content_size_explicit: Vec2,
    pub window_class: WindowClass,
    pub viewport_id: u32,
    pub viewport_pos: Vec2,
    pub viewport_owned: bool,
    pub collapsed: bool,
    pub active: bool,
    pub write_accessed: bool,
    pub begin_count: u32,
    pub begin_order: u32,
    pub focus_order: u32,
    pub last_frame_active: i32,
    pub item_width_default: f32,
    pub state_storage: crate::core::id_stack::IdStack,
    pub dc: WindowTempData,
    pub root_window: *mut Window,
    pub root_window_dock_tree: *mut Window,
    pub parent_window: *mut Window,
    pub parent_window_in_begin_stack: *mut Window,
    pub nav_last_child_nav_window: *mut Window,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            name: String::new(),
            id: 0,
            flags: WindowFlags::empty(),
            pos: Vec2::ZERO,
            size: Vec2::ZERO,
            size_full: Vec2::ZERO,
            content_size: Vec2::ZERO,
            content_size_ideal: Vec2::ZERO,
            content_size_explicit: Vec2::ZERO,
            window_class: WindowClass::default(),
            viewport_id: 0,
            viewport_pos: Vec2::ZERO,
            viewport_owned: false,
            collapsed: false,
            active: false,
            write_accessed: false,
            begin_count: 0,
            begin_order: 0,
            focus_order: 0,
            last_frame_active: -1,
            item_width_default: 0.0,
            state_storage: crate::core::id_stack::IdStack::new(),
            dc: WindowTempData::default(),
            root_window: std::ptr::null_mut(),
            root_window_dock_tree: std::ptr::null_mut(),
            parent_window: std::ptr::null_mut(),
            parent_window_in_begin_stack: std::ptr::null_mut(),
            nav_last_child_nav_window: std::ptr::null_mut(),
        }
    }
}

/// Window class for docking
#[derive(Debug, Clone, Default)]
pub struct WindowClass {
    pub class_id: u32,
    pub parent_viewport_id: u32,
    pub viewport_flags_override_set: crate::core::config::ViewportFlags,
    pub viewport_flags_override_clear: crate::core::config::ViewportFlags,
    pub tab_item_flags_override_set: crate::core::config::TabItemFlags,
    pub dock_node_flags_override_set: crate::core::config::DockNodeFlags,
    pub dock_node_flags_override_clear: crate::core::config::DockNodeFlags,
    pub dock_always_tab_bar: bool,
    pub dock_is_explicitly_requested: bool,
}

/// Window settings for persistence
#[derive(Debug, Clone, Default)]
pub struct WindowSettings {
    pub id: u32,
    pub pos: Vec2,
    pub size: Vec2,
    pub collapsed: bool,
    pub dock_id: u32,
    pub dock_order: i32,
    pub dock_is_visible: bool,
    pub class_id: u32,
    pub viewport_id: u32,
    pub viewport_pos: Vec2,
}

/// Temporary window data per frame
#[derive(Debug, Clone, Default)]
pub struct WindowTempData {
    pub cursor_pos: Vec2,
    pub cursor_pos_prev: Vec2,
    pub cursor_start_pos: Vec2,
    pub cursor_max_pos: Vec2,
    pub curr_line_size: Vec2,
    pub prev_line_size: Vec2,
    pub curr_line_text_base_offset: f32,
    pub prev_line_text_base_offset: f32,
    pub indent: crate::core::id_stack::IdStack,
    pub group_stack: Vec<GroupData>,
    pub current_item_flags: crate::core::config::ItemFlags,
    pub current_window: *mut Window,
    pub last_item_id: u32,
    pub last_item_status_flags: crate::core::config::ItemFlags,
    pub last_item_rect: crate::math::Rect,
    pub last_item_data: LastItemData,
    pub nav_focus_scope_id: u32,
    pub nav_layer: u32,
    pub nav_layer_active_mask: u32,
    pub nav_layer_active_mask_next: u32,
    pub nav_focus_scope_id_stack: Vec<u32>,
    pub disabled_stack_size: u32,
    pub shortcut_routing: Vec<u32>,
    pub text_wrap_pos: f32,
    pub columns_offset: f32,
    pub columns_set: *mut ColumnsSet,
    pub tree_depth: i32,
    pub tree_depth_stack: Vec<i32>,
    pub log_enabled: bool,
    pub log_line_pos_y: f32,
    pub log_line_first_item: bool,
    pub log_depth_ref: i32,
    pub log_depth_to_expand: i32,
    pub log_depth_to_expand_default: i32,
}

#[derive(Debug, Clone, Default)]
pub struct GroupData {
    pub backup_cursor_pos: Vec2,
    pub backup_cursor_max_pos: Vec2,
    pub backup_curr_line_size: Vec2,
    pub backup_curr_line_text_base_offset: f32,
    pub backup_prev_line_size: Vec2,
    pub backup_prev_line_text_base_offset: f32,
    pub backup_indent: crate::core::id_stack::IdStack,
    pub backup_current_item_flags: crate::core::config::ItemFlags,
    pub backup_item_width: f32,
    pub backup_text_wrap_pos: f32,
    pub backup_columns_offset: f32,
    pub backup_tree_depth: i32,
    pub backup_log_enabled: bool,
    pub backup_log_line_pos_y: f32,
    pub backup_log_line_first_item: bool,
    pub backup_log_depth_ref: i32,
    pub backup_log_depth_to_expand: i32,
    pub backup_log_depth_to_expand_default: i32,
    pub backup_active_id: u32,
    pub backup_active_id_is_alive: bool,
    pub backup_active_id_source: u32,
    pub backup_hovered_id: u32,
    pub backup_hovered_id_previous_frame: u32,
}

#[derive(Debug, Clone, Default)]
pub struct LastItemData {
    pub id: u32,
    pub in_flags: crate::core::config::ItemFlags,
    pub status_flags: crate::core::config::ItemFlags,
    pub rect: crate::math::Rect,
    pub nav_rect: crate::math::Rect,
    pub display_rect: crate::math::Rect,
}

#[derive(Debug, Clone, Default)]
pub struct ColumnsSet {
    pub id: u32,
    pub current: i32,
    pub count: i32,
    pub flags: crate::core::config::TableFlags,
    pub is_first_frame: bool,
    pub is_being_resized: bool,
    pub columns: Vec<ColumnData>,
    pub outer_rect: crate::math::Rect,
    pub inner_rect: crate::math::Rect,
    pub min_x: f32,
    pub max_x: f32,
    pub line_min_y: f32,
    pub line_max_y: f32,
    pub host_initial_line_max_y: f32,
    pub host_backup_line_max_y: f32,
    pub host_backup_columns_offset: f32,
    pub host_backup_curr_line_text_base_offset: f32,
    pub host_backup_prev_line_text_base_offset: f32,
    pub host_backup_curr_line_size: Vec2,
    pub host_backup_prev_line_size: Vec2,
    pub host_backup_column_width: f32,
    pub host_clip_rect: crate::math::Rect,
}

#[derive(Debug, Clone, Default)]
pub struct ColumnData {
    pub offset_norm: f32,
    pub offset_norm_before_resize: f32,
    pub flags: crate::core::config::TableColumnFlags,
    pub clip_rect: crate::math::Rect,
}