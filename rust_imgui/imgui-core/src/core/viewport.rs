//! Viewport management

use crate::math::{Vec2, Rect};
use crate::core::config::{ViewportFlags};

/// Viewport
#[derive(Debug, Clone, Default)]
pub struct Viewport {
    pub id: u32,
    pub flags: ViewportFlags,
    pub pos: Vec2,
    pub size: Vec2,
    pub work_pos: Vec2,
    pub work_size: Vec2,
    pub dpi_scale: f32,
    pub parent_viewport_id: u32,
    pub platform_handle: *mut std::ffi::c_void,
    pub platform_user_data: *mut std::ffi::c_void,
    pub platform_window_created: bool,
    pub platform_request_move: bool,
    pub platform_request_resize: bool,
    pub platform_request_close: bool,
    pub renderer_user_data: *mut std::ffi::c_void,
    pub draw_data: *mut crate::drawing::DrawData,
    pub draw_data_last_frame: *mut crate::drawing::DrawData,
    pub draw_data_first_frame: bool,
    pub last_frame_active: i32,
    pub last_frame_focused: i32,
    pub last_platform_event_frame: i32,
    pub last_focused_timestamp: f64,
    pub alpha: f32,
    pub last_alpha: f32,
    pub focus_by_tabbing: bool,
}

/// Platform viewport data
#[derive(Debug, Clone, Default)]
pub struct ViewportP {
    pub viewport: Viewport,
    pub platform_monitor: ViewportPlatformMonitor,
    pub platform_window: *mut std::ffi::c_void,
    pub platform_request_move: bool,
    pub platform_request_resize: bool,
    pub platform_request_close: bool,
    pub platform_request_minimize: bool,
    pub platform_request_maximize: bool,
    pub platform_request_restore: bool,
    pub platform_request_focus: bool,
    pub platform_request_no_title_bar: bool,
    pub platform_request_no_resize: bool,
    pub platform_request_no_move: bool,
    pub platform_request_no_minimize: bool,
    pub platform_request_no_maximize: bool,
    pub platform_request_no_close: bool,
    pub platform_request_no_collapse: bool,
    pub platform_request_no_nav_focus: bool,
    pub platform_request_no_inputs: bool,
    pub platform_request_no_renderer_clear: bool,
    pub platform_request_no_task_bar_icon: bool,
    pub platform_request_no_decoration: bool,
    pub platform_request_no_background: bool,
    pub platform_request_no_shadow: bool,
    pub platform_request_no_focus_on_appearing: bool,
    pub platform_request_no_saved_settings: bool,
    pub platform_request_top_most: bool,
    pub platform_request_min_size: Vec2,
    pub platform_request_max_size: Vec2,
}

/// Platform monitor info
#[derive(Debug, Clone, Default)]
pub struct ViewportPlatformMonitor {
    pub main_pos: Vec2,
    pub main_size: Vec2,
    pub work_pos: Vec2,
    pub work_size: Vec2,
    pub dpi_scale: f32,
}