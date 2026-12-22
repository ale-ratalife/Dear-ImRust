//! ImGui Context - the central state container

use std::cell::RefCell;
use crate::math::{Vec2, Vec4, Rect};
use crate::core::{
    ConfigFlags, BackendFlags, Style, StyleColor, StyleVar,
    WindowClass, DockContext,
    Io, Key, MouseButton, MouseCursor,
    SettingsHandler, Id,
    DockRequest,
    TableFlags, TableColumnFlags,
    TableRowFlags, TableBgTarget,
    SliderFlags, InputTextFlags, TreeNodeFlags,
    TabBarFlags, TabItemFlags,
    ItemFlags, PopupFlags, Condition,
    DockNodeState, DragDropFlags, DragDropSourceFlags, DragDropAcceptFlags,
    SortDirection, DataType, Dir,
};
use crate::core::viewport::Viewport;
use crate::tables::TableColumn;
use crate::font::FontAtlas;
use crate::drawing::{DrawListSharedData, DrawCmd, DrawIdx, DrawVert};
use crate::memory::ImGuiMemAllocInfo;
use crate::core::window::Window;

/// Global context pointer (thread-local)
thread_local! {
    static GLOBAL_CONTEXT: std::cell::RefCell<Option<Context>> = const { std::cell::RefCell::new(None) };
}

/// ImGui Context - central state container
///
/// The context holds all ImGui state. Most applications will only need one context.
/// Multiple contexts can be created for multi-threaded use cases.
#[derive(Debug)]
pub struct Context {
    /// Configuration flags
    pub config_flags: ConfigFlags,
    /// Backend flags
    pub backend_flags: BackendFlags,
    /// Style
    pub style: Style,
    /// I/O state
    pub io: Io,
    /// Font atlas
    pub font_atlas: FontAtlas,
    /// Draw list shared data
    pub draw_list_shared_data: DrawListSharedData,
    /// Current window stack
    pub window_stack: Vec<WindowStackData>,
    /// Current window
    pub current_window: Option<*mut Window>,
    /// Hovered window
    pub hovered_window: Option<*mut Window>,
    /// Hovered window under moving window
    pub hovered_window_under_moving_window: Option<*mut Window>,
    /// Active window
    pub active_window: Option<*mut Window>,
    /// Focused window
    pub focused_window: Option<*mut Window>,
    /// Nav window
    pub nav_window: Option<*mut Window>,
    /// Windows
    pub windows: Vec<Window>,
    /// Windows sorted by Z-order
    pub windows_sort_buffer: Vec<*mut Window>,
    /// Current viewport
    pub current_viewport: Option<*mut Viewport>,
    /// Viewports
    pub viewports: Vec<Viewport>,
    /// Dock context
    pub dock_context: DockContext,
    /// Settings handlers
    pub settings_handlers: Vec<SettingsHandler>,
    /// Settings loaded
    pub settings_loaded: bool,
    /// Time
    pub time: f64,
    /// Frame count
    pub frame_count: u64,
    /// Frame count ended
    pub frame_count_ended: i32,
    /// Frame count rendered
    pub frame_count_rendered: i32,
    /// Frame count platform ended
    pub frame_count_platform_ended: i32,
    /// Delta time
    pub delta_time: f32,
    /// Font
    pub font: Option<*mut crate::font::Font>,
    /// Font size
    pub font_size: f32,
    /// Font base size
    pub font_base_size: f32,
    /// Draw list
    pub draw_list: Option<*mut crate::drawing::DrawList>,
    /// Background draw list
    pub background_draw_list: Option<*mut crate::drawing::DrawList>,
    /// Foreground draw list
    pub foreground_draw_list: Option<*mut crate::drawing::DrawList>,
    /// Debug log
    pub debug_log: DebugLog,
    /// Debug log index
    pub debug_log_index: usize,
    /// Debug hook
    pub debug_hook: Option<Box<dyn Fn(&Context, DebugHookType) + Send + Sync>>,
    /// Memory allocator
    pub mem_alloc: Option<MemAllocFunc>,
    pub mem_free: Option<MemFreeFunc>,
    pub mem_user_data: *mut std::ffi::c_void,
    /// Temp buffer
    pub temp_buffer: Vec<u8>,
    /// Input text state
    pub input_text_state: InputTextState,
    /// Color mods
    pub color_mods: Vec<ColorMod>,
    /// Style mods
    pub style_mods: Vec<StyleMod>,
    /// Font mods
    pub font_mods: Vec<FontMod>,
    /// Item flags stack
    pub item_flags_stack: Vec<ItemFlags>,
    /// Group stack
    pub group_stack: Vec<GroupData>,
    /// Open popup stack
    pub open_popup_stack: Vec<PopupData>,
    /// Begin popup stack
    pub begin_popup_stack: Vec<PopupData>,
    /// Tree node stack
    pub tree_node_stack: Vec<TreeNodeData>,
    /// ID stack
    pub id_stack: Vec<Id>,
    /// Clipper
    pub clipper: ListClipper,
    /// Platform IME data
    pub platform_ime_data: PlatformImeData,
    /// Next window data
    pub next_window_data: NextWindowData,
    /// Next item data
    pub next_item_data: NextItemData,
    /// Last item data
    pub last_item_data: LastItemData,
    /// Nav input source
    pub nav_input_source: NavInputSource,
    /// Nav layer
    pub nav_layer: u8,
    /// Nav ID
    pub nav_id: Id,
    /// Nav focus scope ID
    pub nav_focus_scope_id: Id,
    /// Nav activate ID
    pub nav_activate_id: Id,
    /// Nav activate down ID
    pub nav_activate_down_id: Id,
    /// Nav activate pressed ID
    pub nav_activate_pressed_id: Id,
    /// Nav disable highlight
    pub nav_disable_highlight: bool,
    /// Nav disable mouse hover
    pub nav_disable_mouse_hover: bool,
    /// Nav just moved to ID
    pub nav_just_moved_to_id: Id,
    /// Nav just moved to focus scope ID
    pub nav_just_moved_to_focus_scope_id: Id,
    /// Nav next activate ID
    pub nav_next_activate_id: Id,
    /// Nav cursor visible
    pub nav_cursor_visible: bool,
    /// Nav highlight item under nav
    pub nav_highlight_item_under_nav: bool,
    /// Mouse draw cursor
    pub mouse_draw_cursor: bool,
    /// Mouse cursor
    pub mouse_cursor: MouseCursor,
    /// Drag drop
    pub drag_drop: DragDropState,
    /// Tooltip slow timer
    pub tooltip_slow_timer: f32,
    /// Tooltip override
    pub tooltip_override: Option<String>,
    /// Active ID
    pub active_id: Id,
    /// Active ID is alive
    pub active_id_is_alive: bool,
    /// Active ID timer
    pub active_id_timer: f32,
    /// Active ID is just activated
    pub active_id_is_just_activated: bool,
    /// Active ID allow overlap
    pub active_id_allow_overlap: bool,
    /// Active ID no clear focus
    pub active_id_no_clear_focus: bool,
    /// Active ID has been pressed before
    pub active_id_has_been_pressed_before: bool,
    /// Active ID mouse button
    pub active_id_mouse_button: i32,
    /// Active ID source
    pub active_id_source: InputSource,
    /// Active ID previous frame
    pub active_id_previous_frame: Id,
    /// Active ID is just released
    pub active_id_is_just_released: bool,
    /// Hovered ID
    pub hovered_id: Id,
    /// Hovered ID previous frame
    pub hovered_id_previous_frame: Id,
    /// Hovered ID allow overlap
    pub hovered_id_allow_overlap: bool,
    /// Hovered ID disabled
    pub hovered_id_disabled: bool,
    /// Hovered ID timer
    pub hovered_id_timer: f32,
    /// Hovered ID not active timer
    pub hovered_id_not_active_timer: f32,
    /// Drag drop accept ID current
    pub drag_drop_accept_id_curr: Id,
    /// Drag drop accept ID prev
    pub drag_drop_accept_id_prev: Id,
    /// Drag drop hold just pressed ID
    pub drag_drop_hold_just_pressed_id: Id,
    /// Window focus lost count
    pub window_focus_lost_count: u32,
    /// Context hooks
    pub hooks: Vec<ContextHook>,
    /// Hook ID counter
    pub hook_id_counter: u32,
}

/// Window stack data
#[derive(Debug, Clone)]
pub struct WindowStackData {
    pub window: *mut Window,
    pub parent_last_item_data_backup: LastItemData,
    pub parent_nav_layer: u8,
    pub parent_dc: WindowDrawData,
    pub root_window: *mut Window,
    pub root_window_for_title_bar_highlight: *mut Window,
    pub root_window_for_nav: *mut Window,
    pub root_window_popup_tree: *mut Window,
    pub root_window_dock_tree: *mut Window,
    pub root_window_dock_stop: *mut Window,
    pub root_window_for_nomove: *mut Window,
}

/// Window draw data
#[derive(Debug, Clone, Default)]
pub struct WindowDrawData {
    pub cursor_pos: Vec2,
    pub cursor_pos_prev_line: Vec2,
    pub cursor_start_pos: Vec2,
    pub cursor_max_pos: Vec2,
    pub current_line_height: f32,
    pub prev_line_height: f32,
    pub current_line_text_base_offset: f32,
    pub prev_line_text_base_offset: f32,
    pub indent: f32,
    pub columns_offset: f32,
    pub group_offset: Vec2,
    pub clip_rect_stack: Vec<Rect>,
    pub item_width: f32,
    pub item_width_stack: Vec<f32>,
    pub text_wrap_pos: f32,
    pub text_wrap_pos_stack: Vec<f32>,
    pub allow_keyboard_focus: bool,
    pub button_repeat: bool,
    pub item_flags: ItemFlags,
    pub disable_depth: u32,
    pub tree_depth: u32,
    pub tree_depth_mask: u32,
    pub log_line_pos_y: f32,
    pub nav_layer_current: u8,
    pub nav_layer_current_mask: u8,
    pub nav_focus_scope_id_current: Id,
    pub nav_focus_scope_id_stack: Vec<Id>,
    pub menu_bar_offset: Vec2,
    pub menu_bar_appending: bool,
    pub menu_columns: MenuColumns,
    pub tab_bar: Option<*mut TabBar>,
    pub current_table: Option<*mut Table>,
    pub current_table_stack: Vec<*mut Table>,
}

/// Menu columns
#[derive(Debug, Clone, Default)]
pub struct MenuColumns {
    pub pos: [f32; 3],
    pub next_width: [f32; 3],
    pub widths: [f32; 3],
}

/// Storage for window state
#[derive(Debug, Clone, Default)]
pub struct Storage {
    pub data: Vec<StoragePair>,
}

#[derive(Debug, Clone, Default)]
pub struct StoragePair {
    pub key: Id,
    pub val_i: i32,
    pub val_f: f32,
    pub val_p: *mut std::ffi::c_void,
}

impl Storage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_int(&self, key: Id) -> i32 {
        self.data.iter().find(|p| p.key == key).map(|p| p.val_i).unwrap_or(0)
    }

    pub fn set_int(&mut self, key: Id, val: i32) {
        if let Some(p) = self.data.iter_mut().find(|p| p.key == key) {
            p.val_i = val;
        } else {
            self.data.push(StoragePair { key, val_i: val, val_f: 0.0, val_p: std::ptr::null_mut() });
        }
    }

    pub fn get_float(&self, key: Id) -> f32 {
        self.data.iter().find(|p| p.key == key).map(|p| p.val_f).unwrap_or(0.0)
    }

    pub fn set_float(&mut self, key: Id, val: f32) {
        if let Some(p) = self.data.iter_mut().find(|p| p.key == key) {
            p.val_f = val;
        } else {
            self.data.push(StoragePair { key, val_i: 0, val_f: val, val_p: std::ptr::null_mut() });
        }
    }

    pub fn get_ptr(&self, key: Id) -> *mut std::ffi::c_void {
        self.data.iter().find(|p| p.key == key).map(|p| p.val_p).unwrap_or(std::ptr::null_mut())
    }

    pub fn set_ptr(&mut self, key: Id, val: *mut std::ffi::c_void) {
        if let Some(p) = self.data.iter_mut().find(|p| p.key == key) {
            p.val_p = val;
        } else {
            self.data.push(StoragePair { key, val_i: 0, val_f: 0.0, val_p: val });
        }
    }
}

/// Columns storage
#[derive(Debug, Clone, Default)]
pub struct ColumnsStorage {
    pub columns: Vec<ColumnData>,
}

#[derive(Debug, Clone, Default)]
pub struct ColumnData {
    pub offset_norm: f32,
    pub offset_norm_before_resize: f32,
    pub flags: ColumnFlags,
    pub clip_rect: Rect,
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct ColumnFlags: u32 {
        const NONE = 0;
        const NO_RESIZE = 1 << 0;
        const NO_REORDER = 1 << 1;
        const NO_HIDE = 1 << 2;
        const NO_CLIP = 1 << 3;
        const NO_SORT = 1 << 4;
        const NO_SORT_ASCENDING = 1 << 5;
        const NO_SORT_DESCENDING = 1 << 6;
        const NO_HEADER_LABEL = 1 << 7;
        const NO_HEADER_WIDTH = 1 << 8;
        const PREFER_SORT_ASCENDING = 1 << 9;
        const PREFER_SORT_DESCENDING = 1 << 10;
        const INDENT_ENABLE = 1 << 11;
        const INDENT_DISABLE = 1 << 12;
        const IS_SUBSECTION = 1 << 13;
        const NO_DIRECT_RESIZE = 1 << 14;
        const ANGLED_HEADER = 1 << 15;
        const IS_HOVERED = 1 << 16;
        const IS_VISIBLE = 1 << 17;
        const IS_SORTED = 1 << 18;
        const IS_SORTED_ASCENDING = 1 << 19;
        const IS_SORTED_DESCENDING = 1 << 20;
    }
}

impl ColumnsStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Tab bar
#[derive(Debug, Clone, Default)]
pub struct TabBar {
    pub id: Id,
    pub flags: TabBarFlags,
    pub tabs: Vec<TabItem>,
    pub curr_frame_visible: i32,
    pub prev_frame_visible: i32,
    pub selected_tab_id: Id,
    pub next_selected_tab_id: Id,
    pub visible_tab_id: Id,
    pub reorder_request_tab_id: Id,
    pub reorder_request_dir: i32,
    pub reorder_request_offset: f32,
    pub want_layout: bool,
    pub visible_tab_count: u32,
    pub tab_bar_bb: Rect,
    pub tabs_bb: Rect,
    pub scrolling_target: f32,
    pub scrolling_speed: f32,
    pub scrolling_rect_min_x: f32,
    pub scrolling_rect_max_x: f32,
    pub separator_min_x: f32,
    pub separator_max_x: f32,
    pub reorder_install: bool,
}


/// Tab item
#[derive(Debug, Clone, Default)]
pub struct TabItem {
    pub id: Id,
    pub flags: TabItemFlags,
    pub window: Option<*mut Window>,
    pub last_frame_visible: i32,
    pub last_frame_selected: i32,
    pub offset: f32,
    pub width: f32,
    pub content_width: f32,
    pub name_offset: i32,
    pub requested_width: f32,
    pub name: String,
}


/// Table
#[derive(Debug, Clone, Default)]
pub struct Table {
    pub id: Id,
    pub flags: TableFlags,
    pub columns: Vec<TableColumn>,
    pub columns_names: Vec<String>,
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
    pub host_backup_outer_rect: Rect,
    pub host_backup_inner_rect: Rect,
    pub host_backup_inner_clip_rect: Rect,
    pub host_backup_work_rect: Rect,
    pub host_backup_freeze_rows_clip_rect: Rect,
    pub host_backup_freeze_cols_clip_rect: Rect,
    pub host_clip_rect: Rect,
    pub host_work_rect: Rect,
    pub host_freeze_rows_clip_rect: Rect,
    pub host_freeze_cols_clip_rect: Rect,
    pub draw_splitter: bool,
    pub draw_splitter_next_frame: bool,
    pub context_popup_column: i32,
    pub instance_current: i32,
    pub instance_data: Vec<TableInstanceData>,
    pub settings_offset: i32,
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

#[derive(Debug, Clone, Default)]
pub struct TableSortSpecs {
    pub specs: Vec<TableColumnSortSpecs>,
    pub specs_dirty: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TableColumnSortSpecs {
    pub column_user_id: Id,
    pub column_index: i32,
    pub sort_direction: SortDirection,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Default)]
pub struct TableInstanceData {
    pub table_id: Id,
    pub instance_no: i32,
    pub columns_count: i32,
    pub is_active: bool,
    pub is_hovered: bool,
    pub last_frame_active: i32,
    pub sort_specs: TableSortSpecs,
    pub settings_offset: i32,
    pub draw_channels: Vec<DrawChannel>,
}

#[derive(Debug, Clone, Default)]
pub struct DrawChannel {
    pub cmd_buffer: Vec<DrawCmd>,
    pub idx_buffer: Vec<DrawIdx>,
}


/// Draw data builder
#[derive(Debug, Clone, Default)]
pub struct DrawDataBuilder {
    pub layers: [Vec<*mut crate::drawing::DrawList>; 2],
    pub layer_data: [DrawLayerData; 2],
}

#[derive(Debug, Clone, Default)]
pub struct DrawLayerData {
    pub draw_lists: Vec<*mut crate::drawing::DrawList>,
    pub draw_list_count: i32,
    pub index_buffer: Vec<DrawIdx>,
    pub vertex_buffer: Vec<DrawVert>,
}

/// Debug log
#[derive(Debug, Clone, Default)]
pub struct DebugLog {
    pub buf: Vec<String>,
    pub line_offsets: Vec<usize>,
    pub line_count: usize,
}

/// Debug hook type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DebugHookType {
    NewFrame = 0,
    EndFrame = 1,
    Render = 2,
    Shutdown = 3,
    Log = 4,
}

/// Input text state
#[derive(Debug, Clone, Default)]
pub struct InputTextState {
    pub id: Id,
    pub cur_len_w: i32,
    pub cur_len_a: i32,
    pub buf: String,
    pub buf_capacity: i32,
    pub scroll_x: f32,
    pub cursor_anim: f32,
    pub cursor_follow: bool,
    pub selected_all_mouse_lock: bool,
    pub edited: bool,
    pub flags: InputTextFlags,
    pub callback: Option<fn(&mut InputTextCallbackData) -> i32>,
    pub callback_user_data: *mut std::ffi::c_void,
    pub undo: InputTextUndoState,
}

/// Input text callback data
#[derive(Debug, Clone, Default)]
pub struct InputTextCallbackData {
    pub event_flag: InputTextFlags,
    pub flags: InputTextFlags,
    pub user_data: *mut std::ffi::c_void,
    pub event_char: char,
    pub event_key: Key,
    pub buf: String,
    pub buf_text_len: i32,
    pub buf_size: i32,
    pub buf_dirty: bool,
    pub cursor_pos: i32,
    pub selection_start: i32,
    pub selection_end: i32,
}

/// Input text undo state
#[derive(Debug, Clone, Default)]
pub struct InputTextUndoState {
    pub undo_buffer: Vec<InputTextUndoRecord>,
    pub undo_index: i32,
    pub undo_point: i32,
}

#[derive(Debug, Clone, Default)]
pub struct InputTextUndoRecord {
    pub where_: i32,
    pub insert_length: i32,
    pub delete_length: i32,
    pub char_data: String,
}

/// Color mod
#[derive(Debug, Clone, Default)]
pub struct ColorMod {
    pub idx: StyleColor,
    pub backup_value: Vec4,
    pub current_value: Vec4,
}

/// Style mod
#[derive(Debug, Clone, Default)]
pub struct StyleMod {
    pub idx: StyleVar,
    pub backup_value: [f32; 2],
    pub current_value: [f32; 2],
}

/// Font mod
#[derive(Debug, Clone, Default)]
pub struct FontMod {
    pub font: *mut crate::font::Font,
    pub font_size: f32,
    pub font_scale: f32,
}


/// Group data
#[derive(Debug, Clone, Default)]
pub struct GroupData {
    pub window: *mut Window,
    pub backup_cursor_pos: Vec2,
    pub backup_cursor_max_pos: Vec2,
    pub backup_indent: f32,
    pub backup_group_offset: Vec2,
    pub backup_curr_line_height: f32,
    pub backup_curr_line_text_base_offset: f32,
    pub backup_active_id_is_alive: bool,
    pub backup_active_id_previous_frame: Id,
    pub backup_hovered_id: Id,
    pub backup_hovered_id_previous_frame: Id,
    pub backup_hovered_id_disabled: bool,
    pub backup_is_same_line: bool,
    pub backup_item_flags: ItemFlags,
    pub backup_begin_menu_count: u32,
}

/// Popup data
#[derive(Debug, Clone, Default)]
pub struct PopupData {
    pub id: Id,
    pub window: *mut Window,
    pub parent_nav_layer: u8,
    pub open_frame_count: i32,
    pub open_parent_id: Id,
    pub open_popup_pos: Vec2,
    pub open_mouse_pos: Vec2,
}

/// Tree node data
#[derive(Debug, Clone, Default)]
pub struct TreeNodeData {
    pub id: Id,
    pub flags: TreeNodeFlags,
    pub tree_depth: u32,
    pub tree_depth_mask: u32,
    pub last_frame_active: i32,
    pub nav_layer: u8,
}


/// List clipper
#[derive(Debug, Clone, Default)]
pub struct ListClipper {
    pub display_start: i32,
    pub display_end: i32,
    pub items_count: i32,
    pub items_height: f32,
    pub start_pos_y: f32,
    pub step_no: i32,
    pub step_ended: bool,
    pub temp_data: Vec<u8>,
}

/// Platform IME data
#[derive(Debug, Clone, Default)]
pub struct PlatformImeData {
    pub want_visible: bool,
    pub input_pos: Vec2,
    pub input_line_height: f32,
}

/// Next window data
#[derive(Debug, Clone, Default)]
pub struct NextWindowData {
    pub has_pos: bool,
    pub has_size: bool,
    pub has_content_size: bool,
    pub has_collapsed: bool,
    pub has_size_constraint: bool,
    pub has_focus: bool,
    pub has_bg_alpha: bool,
    pub has_viewport: bool,
    pub has_dock: bool,
    pub has_window_class: bool,
    pub pos_val: Vec2,
    pub pos_pivot: Vec2,
    pub pos_cond: Condition,
    pub size_val: Vec2,
    pub size_cond: Condition,
    pub content_size_val: Vec2,
    pub content_size_cond: Condition,
    pub collapsed_val: bool,
    pub collapsed_cond: Condition,
    pub size_constraint_rect: Rect,
    pub size_constraint_rect_cond: Condition,
    pub size_callback: Option<fn(*mut SizeCallbackData)>,
    pub size_callback_user_data: *mut std::ffi::c_void,
    pub focus_cond: Condition,
    pub bg_alpha_val: f32,
    pub bg_alpha_cond: Condition,
    pub viewport_id: Id,
    pub viewport_cond: Condition,
    pub dock_id: Id,
    pub dock_cond: Condition,
    pub window_class: WindowClass,
    pub window_class_cond: Condition,
}

/// Size callback data
#[derive(Debug, Clone, Default)]
pub struct SizeCallbackData {
    pub user_data: *mut std::ffi::c_void,
    pub pos: Vec2,
    pub current_size: Vec2,
    pub desired_size: Vec2,
}

/// Next item data
#[derive(Debug, Clone, Default)]
pub struct NextItemData {
    pub has_width: bool,
    pub has_open: bool,
    pub has_shortcut: bool,
    pub has_key_owner: bool,
    pub has_focus: bool,
    pub width: f32,
    pub open_cond: Condition,
    pub open_val: bool,
    pub shortcut: KeyChord,
    pub key_owner: KeyOwnerData,
    pub focus_cond: Condition,
}

/// Key chord
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct KeyChord(pub u32);

/// Key owner data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct KeyOwnerData {
    pub owner_id: Id,
    pub lock_this_frame: bool,
    pub lock_until_release: bool,
}

/// Last item data
#[derive(Debug, Clone, Default)]
pub struct LastItemData {
    pub id: Id,
    pub in_flags: ItemFlags,
    pub status_flags: ItemStatusFlags,
    pub rect: Rect,
    pub nav_rect: Rect,
    pub display_rect: Rect,
    pub shortcut: KeyChord,
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct ItemStatusFlags: u32 {
        const NONE = 0;
        const HOVERED_RECT = 1 << 0;
        const HOVERED_WINDOW = 1 << 1;
        const EDITED = 1 << 2;
        const TOGGLED_OPEN = 1 << 3;
        const TOGGLED_SELECTION = 1 << 4;
        const DEACTIVATED = 1 << 5;
        const VISIBLE = 1 << 6;
        const HAS_SHORTCUT = 1 << 7;
    }
}

/// Nav input source
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum NavInputSource {
    Keyboard = 0,
    Gamepad = 1,
    Mouse = 2,
    Nav = 3,
}

/// Input source
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InputSource {
    None = 0,
    Mouse = 1,
    Nav = 2,
    NavKeyboard = 3,
    NavGamepad = 4,
}

/// Drag drop state
#[derive(Debug, Clone, Default)]
pub struct DragDropState {
    pub source_id: Id,
    pub payload: DragDropPayload,
    pub target_id: Id,
    pub target_window: Option<*mut Window>,
    pub accept_id: Id,
    pub accept_window: Option<*mut Window>,
    pub drop_accepted: bool,
    pub drop_preview: bool,
    pub source_window: Option<*mut Window>,
    pub source_rect: Rect,
    pub target_rect: Rect,
    pub drag_start_pos: Vec2,
    pub drag_current_pos: Vec2,
    pub drag_threshold: f32,
    pub is_active: bool,
    pub is_delivery: bool,
    pub is_hovered: bool,
    pub source_extern: bool,
    pub source_flags: DragDropFlags,
    pub accept_flags: DragDropFlags,
}

#[derive(Debug, Clone, Default)]
pub struct DragDropPayload {
    pub data: Vec<u8>,
    pub data_type: String,
    pub data_frame_count: i32,
    pub preview: bool,
    pub delivery: bool,
}

/// Context hook
#[derive(Debug, Clone)]
pub struct ContextHook {
    pub hook_id: u32,
    pub hook_type: ContextHookType,
    pub owner: *mut std::ffi::c_void,
    pub callback: fn(&Context, ContextHookType),
    pub user_data: *mut std::ffi::c_void,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ContextHookType {
    NewFramePre = 0,
    NewFramePost = 1,
    EndFramePre = 2,
    EndFramePost = 3,
    RenderPre = 4,
    RenderPost = 5,
    Shutdown = 6,
    Log = 7,
    DpiChanged = 8,
}

impl Context {
    /// Create a new ImGui context
    pub fn create() -> Self {
        let mut ctx = Self {
            config_flags: ConfigFlags::default(),
            backend_flags: BackendFlags::default(),
            style: Style::dark(),
            io: Io::new(),
            font_atlas: FontAtlas::new(),
            draw_list_shared_data: DrawListSharedData::new(),
            window_stack: Vec::new(),
            current_window: None,
            hovered_window: None,
            hovered_window_under_moving_window: None,
            active_window: None,
            focused_window: None,
            nav_window: None,
            windows: Vec::new(),
            windows_sort_buffer: Vec::new(),
            current_viewport: None,
            viewports: Vec::new(),
            dock_context: DockContext::default(),
            settings_handlers: Vec::new(),
            settings_loaded: false,
            time: 0.0,
            frame_count: 0,
            frame_count_ended: -1,
            frame_count_rendered: -1,
            frame_count_platform_ended: -1,
            delta_time: 1.0 / 60.0,
            font: None,
            font_size: 13.0,
            font_base_size: 13.0,
            draw_list: None,
            background_draw_list: None,
            foreground_draw_list: None,
            debug_log: DebugLog::default(),
            debug_log_index: 0,
            debug_hook: None,
            mem_alloc: None,
            mem_free: None,
            mem_user_data: std::ptr::null_mut(),
            temp_buffer: Vec::new(),
            input_text_state: InputTextState::default(),
            color_mods: Vec::new(),
            style_mods: Vec::new(),
            font_mods: Vec::new(),
            item_flags_stack: Vec::new(),
            group_stack: Vec::new(),
            open_popup_stack: Vec::new(),
            begin_popup_stack: Vec::new(),
            tree_node_stack: Vec::new(),
            id_stack: Vec::new(),
            clipper: ListClipper::default(),
            platform_ime_data: PlatformImeData::default(),
            next_window_data: NextWindowData::default(),
            next_item_data: NextItemData::default(),
            last_item_data: LastItemData::default(),
            nav_input_source: NavInputSource::Keyboard,
            nav_layer: 0,
            nav_id: Id::INVALID,
            nav_focus_scope_id: Id::INVALID,
            nav_activate_id: Id::INVALID,
            nav_activate_down_id: Id::INVALID,
            nav_activate_pressed_id: Id::INVALID,
            nav_disable_highlight: false,
            nav_disable_mouse_hover: false,
            nav_just_moved_to_id: Id::INVALID,
            nav_just_moved_to_focus_scope_id: Id::INVALID,
            nav_next_activate_id: Id::INVALID,
            nav_cursor_visible: false,
            nav_highlight_item_under_nav: false,
            mouse_draw_cursor: false,
            mouse_cursor: MouseCursor::Arrow,
            drag_drop: DragDropState::default(),
            tooltip_slow_timer: 0.0,
            tooltip_override: None,
            active_id: Id::INVALID,
            active_id_is_alive: false,
            active_id_timer: 0.0,
            active_id_is_just_activated: false,
            active_id_allow_overlap: false,
            active_id_no_clear_focus: false,
            active_id_has_been_pressed_before: false,
            active_id_mouse_button: -1,
            active_id_source: InputSource::None,
            active_id_previous_frame: Id::INVALID,
            active_id_is_just_released: false,
            hovered_id: Id::INVALID,
            hovered_id_previous_frame: Id::INVALID,
            hovered_id_allow_overlap: false,
            hovered_id_disabled: false,
            hovered_id_timer: 0.0,
            hovered_id_not_active_timer: 0.0,
            drag_drop_accept_id_curr: Id::INVALID,
            drag_drop_accept_id_prev: Id::INVALID,
            drag_drop_hold_just_pressed_id: Id::INVALID,
            window_focus_lost_count: 0,
            hooks: Vec::new(),
            hook_id_counter: 0,
        };

        // Initialize default font
        ctx.font_atlas.add_font_default();

        // Set as current context
        ctx.set_as_current();

        ctx
    }

    /// Set this context as the current global context
    pub fn set_as_current(&mut self) {
        GLOBAL_CONTEXT.with(|global| {
            *global.borrow_mut() = Some(self.clone());
        });
    }

    /// Get the current global context
    pub fn get_current() -> Option<Context> {
        GLOBAL_CONTEXT.with(|global| global.borrow().clone())
    }

    /// Create a new frame
    pub fn new_frame(&mut self) {
        self.frame_count += 1;
        self.time += self.delta_time as f64;
        self.io.delta_time = self.delta_time;
        self.io.frame_count = self.frame_count;
    }

    /// End the current frame
    pub fn end_frame(&mut self) {
        self.frame_count_ended = self.frame_count as i32;
    }

    /// Render and get draw data
    pub fn render(&mut self) -> *mut crate::drawing::DrawData {
        self.frame_count_rendered = self.frame_count as i32;
        std::ptr::null_mut()
    }

    /// Get IO reference
    pub fn io(&self) -> &Io {
        &self.io
    }

    /// Get IO mutable reference
    pub fn io_mut(&mut self) -> &mut Io {
        &mut self.io
    }

    /// Get style reference
    pub fn style(&self) -> &Style {
        &self.style
    }

    /// Get style mutable reference
    pub fn style_mut(&mut self) -> &mut Style {
        &mut self.style
    }

    /// Get font atlas reference
    pub fn font_atlas(&self) -> &FontAtlas {
        &self.font_atlas
    }

    /// Get font atlas mutable reference
    pub fn font_atlas_mut(&mut self) -> &mut FontAtlas {
        &mut self.font_atlas
    }

    /// Push a style color
    pub fn push_style_color(&mut self, idx: StyleColor, color: Vec4) {
        self.color_mods.push(ColorMod {
            idx,
            backup_value: self.style.get_color(idx),
            current_value: color,
        });
        self.style.set_color(idx, color);
    }

    /// Pop a style color
    pub fn pop_style_color(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(mod_) = self.color_mods.pop() {
                self.style.set_color(mod_.idx, mod_.backup_value);
            }
        }
    }

    /// Push a style var (float)
    pub fn push_style_var_float(&mut self, idx: StyleVar, val: f32) {
        self.style_mods.push(StyleMod {
            idx,
            backup_value: [self.style.get_float(idx), 0.0],
            current_value: [val, 0.0],
        });
        self.style.set_float(idx, val);
    }

    /// Push a style var (Vec2)
    pub fn push_style_var_vec2(&mut self, idx: StyleVar, val: Vec2) {
        self.style_mods.push(StyleMod {
            idx,
            backup_value: [self.style.get_vec2(idx).x, self.style.get_vec2(idx).y],
            current_value: [val.x, val.y],
        });
        self.style.set_vec2(idx, val);
    }

    /// Pop style vars
    pub fn pop_style_var(&mut self, count: usize) {
        for _ in 0..count {
            if let Some(mod_) = self.style_mods.pop() {
                if mod_.idx.is_vec2() {
                    self.style.set_vec2(mod_.idx, Vec2::new(mod_.backup_value[0], mod_.backup_value[1]));
                } else {
                    self.style.set_float(mod_.idx, mod_.backup_value[0]);
                }
            }
        }
    }

    /// Push font
    pub fn push_font(&mut self, font: *mut crate::font::Font, size: f32) {
        self.font_mods.push(FontMod {
            font: self.font.unwrap_or(std::ptr::null_mut()),
            font_size: self.font_size,
            font_scale: 1.0,
        });
        self.font = Some(font);
        self.font_size = size;
    }

    /// Pop font
    pub fn pop_font(&mut self) {
        if let Some(mod_) = self.font_mods.pop() {
            self.font = if mod_.font.is_null() { None } else { Some(mod_.font) };
            self.font_size = mod_.font_size;
        }
    }

    /// Get current font
    pub fn get_font(&self) -> Option<*mut crate::font::Font> {
        self.font
    }

    /// Get current font size
    pub fn get_font_size(&self) -> f32 {
        self.font_size
    }

    /// Get draw list shared data
    pub fn get_draw_list_shared_data(&self) -> &DrawListSharedData {
        &self.draw_list_shared_data
    }

    /// Add a context hook
    pub fn add_hook(&mut self, hook_type: ContextHookType, callback: fn(&Context, ContextHookType), user_data: *mut std::ffi::c_void) -> u32 {
        let hook_id = self.hook_id_counter;
        self.hook_id_counter += 1;
        self.hooks.push(ContextHook {
            hook_id,
            hook_type,
            owner: std::ptr::null_mut(),
            callback,
            user_data,
        });
        hook_id
    }

    /// Remove a context hook
    pub fn remove_hook(&mut self, hook_id: u32) {
        self.hooks.retain(|h| h.hook_id != hook_id);
    }

    /// Call hooks of a specific type
    pub fn call_hooks(&self, hook_type: ContextHookType) {
        for hook in &self.hooks {
            if hook.hook_type == hook_type {
                (hook.callback)(self, hook_type);
            }
        }
    }

    /// Set memory allocator
    pub fn set_allocator(&mut self, alloc: MemAllocFunc, free: MemFreeFunc, user_data: *mut std::ffi::c_void) {
        self.mem_alloc = Some(alloc);
        self.mem_free = Some(free);
        self.mem_user_data = user_data;
    }

    /// Allocate memory
    pub fn mem_alloc(&self, size: usize) -> *mut std::ffi::c_void {
        if let Some(alloc) = self.mem_alloc {
            alloc(size, self.mem_user_data)
        } else {
            std::alloc::alloc(std::alloc::Layout::from_size_align(size, 8).unwrap()) as *mut std::ffi::c_void
        }
    }

    /// Free memory
    pub fn mem_free(&self, ptr: *mut std::ffi::c_void, size: usize) {
        if let Some(free) = self.mem_free {
            free(ptr, size, self.mem_user_data)
        } else {
            unsafe { std::alloc::dealloc(ptr as *mut u8, std::alloc::Layout::from_size_align(size, 8).unwrap()) }
        }
    }

    /// Get memory alloc info
    pub fn get_mem_alloc_info(&self) -> ImGuiMemAllocInfo {
        ImGuiMemAllocInfo {
            total_allocated: 0,
            total_freed: 0,
            current_allocated: 0,
            allocation_count: 0,
        }
    }
}

impl Clone for Context {
    fn clone(&self) -> Self {
        // Shallow clone for context switching
        Self {
            config_flags: self.config_flags,
            backend_flags: self.backend_flags,
            style: self.style.clone(),
            io: self.io.clone(),
            font_atlas: self.font_atlas.clone(),
            draw_list_shared_data: self.draw_list_shared_data.clone(),
            window_stack: Vec::new(),
            current_window: None,
            hovered_window: None,
            hovered_window_under_moving_window: None,
            active_window: None,
            focused_window: None,
            nav_window: None,
            windows: Vec::new(),
            windows_sort_buffer: Vec::new(),
            current_viewport: None,
            viewports: Vec::new(),
            dock_context: self.dock_context.clone(),
            settings_handlers: Vec::new(),
            settings_loaded: false,
            time: self.time,
            frame_count: self.frame_count,
            frame_count_ended: self.frame_count_ended,
            frame_count_rendered: self.frame_count_rendered,
            frame_count_platform_ended: self.frame_count_platform_ended,
            delta_time: self.delta_time,
            font: self.font,
            font_size: self.font_size,
            font_base_size: self.font_base_size,
            draw_list: None,
            background_draw_list: None,
            foreground_draw_list: None,
            debug_log: self.debug_log.clone(),
            debug_log_index: self.debug_log_index,
            debug_hook: None,
            mem_alloc: self.mem_alloc,
            mem_free: self.mem_free,
            mem_user_data: self.mem_user_data,
            temp_buffer: Vec::new(),
            input_text_state: self.input_text_state.clone(),
            color_mods: Vec::new(),
            style_mods: Vec::new(),
            font_mods: Vec::new(),
            item_flags_stack: Vec::new(),
            group_stack: Vec::new(),
            open_popup_stack: Vec::new(),
            begin_popup_stack: Vec::new(),
            tree_node_stack: Vec::new(),
            id_stack: Vec::new(),
            clipper: self.clipper.clone(),
            platform_ime_data: self.platform_ime_data.clone(),
            next_window_data: self.next_window_data.clone(),
            next_item_data: self.next_item_data.clone(),
            last_item_data: self.last_item_data.clone(),
            nav_input_source: self.nav_input_source,
            nav_layer: self.nav_layer,
            nav_id: self.nav_id,
            nav_focus_scope_id: self.nav_focus_scope_id,
            nav_activate_id: self.nav_activate_id,
            nav_activate_down_id: self.nav_activate_down_id,
            nav_activate_pressed_id: self.nav_activate_pressed_id,
            nav_disable_highlight: self.nav_disable_highlight,
            nav_disable_mouse_hover: self.nav_disable_mouse_hover,
            nav_just_moved_to_id: self.nav_just_moved_to_id,
            nav_just_moved_to_focus_scope_id: self.nav_just_moved_to_focus_scope_id,
            nav_next_activate_id: self.nav_next_activate_id,
            nav_cursor_visible: self.nav_cursor_visible,
            nav_highlight_item_under_nav: self.nav_highlight_item_under_nav,
            mouse_draw_cursor: self.mouse_draw_cursor,
            mouse_cursor: self.mouse_cursor,
            drag_drop: self.drag_drop.clone(),
            tooltip_slow_timer: self.tooltip_slow_timer,
            tooltip_override: self.tooltip_override.clone(),
            active_id: self.active_id,
            active_id_is_alive: self.active_id_is_alive,
            active_id_timer: self.active_id_timer,
            active_id_is_just_activated: self.active_id_is_just_activated,
            active_id_allow_overlap: self.active_id_allow_overlap,
            active_id_no_clear_focus: self.active_id_no_clear_focus,
            active_id_has_been_pressed_before: self.active_id_has_been_pressed_before,
            active_id_mouse_button: self.active_id_mouse_button,
            active_id_source: self.active_id_source,
            active_id_previous_frame: self.active_id_previous_frame,
            active_id_is_just_released: self.active_id_is_just_released,
            hovered_id: self.hovered_id,
            hovered_id_previous_frame: self.hovered_id_previous_frame,
            hovered_id_allow_overlap: self.hovered_id_allow_overlap,
            hovered_id_disabled: self.hovered_id_disabled,
            hovered_id_timer: self.hovered_id_timer,
            hovered_id_not_active_timer: self.hovered_id_not_active_timer,
            drag_drop_accept_id_curr: self.drag_drop_accept_id_curr,
            drag_drop_accept_id_prev: self.drag_drop_accept_id_prev,
            drag_drop_hold_just_pressed_id: self.drag_drop_hold_just_pressed_id,
            window_focus_lost_count: self.window_focus_lost_count,
            hooks: Vec::new(),
            hook_id_counter: 0,
        }
    }
}

/// Type aliases for function pointers
pub type MemAllocFunc = fn(size: usize, user_data: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
pub type MemFreeFunc = fn(ptr: *mut std::ffi::c_void, size: usize, user_data: *mut std::ffi::c_void);