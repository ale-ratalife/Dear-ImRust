//! Draw commands and flags

use crate::math::{Rect, Vec4};
use crate::drawing::DrawList;
use bitflags::bitflags;

/// Draw flags (equivalent to ImDrawFlags)
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DrawFlags: u32 {
        /// None
        const NONE = 0;
        /// Closed polygon
        const CLOSED = 1 << 0;
        /// Anti-aliased
        const ANTI_ALIASED = 1 << 1;
        /// Rounded corners
        const ROUND_CORNERS = 1 << 2;
        /// Rounded corners top-left
        const ROUND_CORNERS_TOP_LEFT = 1 << 3;
        /// Rounded corners top-right
        const ROUND_CORNERS_TOP_RIGHT = 1 << 4;
        /// Rounded corners bottom-left
        const ROUND_CORNERS_BOTTOM_LEFT = 1 << 5;
        /// Rounded corners bottom-right
        const ROUND_CORNERS_BOTTOM_RIGHT = 1 << 6;
        /// Rounded corners all
        const ROUND_CORNERS_ALL = DrawFlags::ROUND_CORNERS_TOP_LEFT.bits() | DrawFlags::ROUND_CORNERS_TOP_RIGHT.bits() | DrawFlags::ROUND_CORNERS_BOTTOM_LEFT.bits() | DrawFlags::ROUND_CORNERS_BOTTOM_RIGHT.bits();
        /// Rounded corners default
        const ROUND_CORNERS_DEFAULT = DrawFlags::ROUND_CORNERS_ALL.bits();
    }
}

impl Default for DrawFlags {
    fn default() -> Self {
        DrawFlags::NONE
    }
}

/// Draw list flags (equivalent to ImDrawListFlags)
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DrawListFlags: u32 {
        /// None
        const NONE = 0;
        /// Anti-aliased lines
        const ANTI_ALIASED_LINES = 1 << 0;
        /// Anti-aliased lines use texture
        const ANTI_ALIASED_LINES_USE_TEX = 1 << 1;
        /// Anti-aliased fill
        const ANTI_ALIASED_FILL = 1 << 2;
        /// Allow Vtx offset
        const ALLOW_VTX_OFFSET = 1 << 3;
    }
}

impl Default for DrawListFlags {
    fn default() -> Self {
        DrawListFlags::ANTI_ALIASED_LINES | DrawListFlags::ANTI_ALIASED_FILL
    }
}

/// Draw command (equivalent to ImDrawCmd)
#[derive(Debug, Clone)]
pub struct DrawCmd {
    /// Number of elements (indices)
    pub elem_count: u32,
    /// Clip rectangle
    pub clip_rect: Rect,
    /// Texture ID
    pub texture_id: usize,
    /// User callback
    pub user_callback: Option<fn(&DrawList, &DrawCmd)>,
    /// User callback data
    pub user_callback_data: *mut std::ffi::c_void,
    /// Draw flags
    pub draw_flags: DrawFlags,
}

impl Default for DrawCmd {
    fn default() -> Self {
        Self {
            elem_count: 0,
            clip_rect: Rect::full(),
            texture_id: 0,
            user_callback: None,
            user_callback_data: std::ptr::null_mut(),
            draw_flags: DrawFlags::NONE,
        }
    }
}

impl DrawCmd {
    /// Create a new draw command
    pub fn new(elem_count: u32, clip_rect: Rect, texture_id: usize) -> Self {
        Self {
            elem_count,
            clip_rect,
            texture_id,
            user_callback: None,
            user_callback_data: std::ptr::null_mut(),
            draw_flags: DrawFlags::NONE,
        }
    }

    /// Check if command has user callback
    pub fn has_user_callback(&self) -> bool {
        self.user_callback.is_some()
    }

    /// Get texture ID
    pub fn get_texture_id(&self) -> usize {
        self.texture_id
    }

    /// Set texture ID
    pub fn set_texture_id(&mut self, id: usize) {
        self.texture_id = id;
    }
}

/// Draw command header for sorting/batching
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DrawCmdHeader {
    pub clip_rect: Rect,
    pub texture_id: usize,
    pub draw_flags: DrawFlags,
}

impl DrawCmdHeader {
    pub fn new(clip_rect: Rect, texture_id: usize, draw_flags: DrawFlags) -> Self {
        Self { clip_rect, texture_id, draw_flags }
    }

    /// Check if two headers are compatible for merging
    pub fn matches(&self, other: &Self) -> bool {
        self.clip_rect == other.clip_rect
            && self.texture_id == other.texture_id
            && self.draw_flags == other.draw_flags
    }
}