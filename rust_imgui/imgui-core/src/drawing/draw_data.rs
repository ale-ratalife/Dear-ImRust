//! Draw data - Final rendered data for backend rendering

use crate::math::{Vec2, Rect};
use crate::drawing::{DrawList, DrawCmd, DrawVert, DrawIdx};

/// Draw data containing all draw lists for a frame
#[derive(Debug, Default)]
pub struct DrawData {
    /// Valid draw data
    pub valid: bool,
    /// Draw lists
    pub draw_lists: Vec<DrawList>,
    /// Total vertex count
    pub total_vtx_count: usize,
    /// Total index count
    pub total_idx_count: usize,
    /// Display size
    pub display_size: Vec2,
    /// Framebuffer scale
    pub framebuffer_scale: Vec2,
    /// Owner viewport
    pub owner_viewport: Option<*mut crate::core::Viewport>,
}

impl DrawData {
    /// Create new draw data
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if valid
    pub fn is_valid(&self) -> bool {
        self.valid && !self.draw_lists.is_empty()
    }

    /// Get draw list count
    pub fn draw_list_count(&self) -> usize {
        self.draw_lists.len()
    }

    /// Get total vertex count
    pub fn total_vtx_count(&self) -> usize {
        self.total_vtx_count
    }

    /// Get total index count
    pub fn total_idx_count(&self) -> usize {
        self.total_idx_count
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.valid = false;
        self.draw_lists.clear();
        self.total_vtx_count = 0;
        self.total_idx_count = 0;
    }

    /// De-index buffers (convert to sequential indices)
    pub fn de_index_all_buffers(&mut self) {
        for draw_list in &mut self.draw_lists {
            draw_list.de_index_buffer();
        }
    }

    /// Scale clip rectangles
    pub fn scale_clip_rects(&mut self, scale: Vec2) {
        for draw_list in &mut self.draw_lists {
            for cmd in &mut draw_list.cmd_buffer {
                cmd.clip_rect.min.x *= scale.x;
                cmd.clip_rect.min.y *= scale.y;
                cmd.clip_rect.max.x *= scale.x;
                cmd.clip_rect.max.y *= scale.y;
            }
        }
    }
}

/// Draw data builder for constructing draw data from windows
#[derive(Debug, Default)]
pub struct DrawDataBuilder {
    pub layers: [Vec<*mut DrawList>; 2],
    pub layer_data: [DrawLayerData; 2],
}

#[derive(Debug, Default, Clone)]
pub struct DrawLayerData {
    pub draw_lists: Vec<*mut DrawList>,
    pub draw_list_count: i32,
    pub index_buffer: Vec<DrawIdx>,
    pub vertex_buffer: Vec<DrawVert>,
}

impl DrawDataBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.layers[0].clear();
        self.layers[1].clear();
        self.layer_data[0] = DrawLayerData::default();
        self.layer_data[1] = DrawLayerData::default();
    }
}

/// Reference to a draw list in draw data
#[derive(Debug, Clone, Copy)]
pub struct DrawListRef {
    pub draw_list: *const DrawList,
    pub cmd_offset: usize,
    pub idx_offset: usize,
    pub vtx_offset: usize,
}

impl DrawListRef {
    pub fn new(draw_list: *const DrawList) -> Self {
        Self {
            draw_list,
            cmd_offset: 0,
            idx_offset: 0,
            vtx_offset: 0,
        }
    }
}