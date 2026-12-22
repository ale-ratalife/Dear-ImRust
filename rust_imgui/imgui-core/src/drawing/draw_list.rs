//! Draw list - Command buffer for rendering primitives

use std::sync::Arc;
use crate::math::{Vec2, Vec4, Rect};
use crate::drawing::{DrawVert, DrawIdx, DrawCmd, DrawCmdHeader, DrawFlags, DrawListFlags, DrawListSharedData};
use crate::font::Font;

/// Draw list for recording rendering commands
pub struct DrawList {
    /// Shared data (font, texture, etc.)
    shared_data: Arc<DrawListSharedData>,
    /// Vertex buffer
    pub vtx_buffer: Vec<DrawVert>,
    /// Index buffer
    pub idx_buffer: Vec<DrawIdx>,
    /// Command buffer
    pub cmd_buffer: Vec<DrawCmd>,
    /// Flags
    pub flags: DrawListFlags,
    /// Current clip rectangle
    clip_rect_stack: Vec<Rect>,
    /// Current texture ID
    texture_id_stack: Vec<usize>,
    /// Current draw flags
    draw_flags_stack: Vec<DrawFlags>,
    /// Vertex write pointer
    vtx_write_ptr: usize,
    /// Index write pointer
    idx_write_ptr: usize,
    /// Command write pointer
    cmd_write_ptr: usize,
    /// Current line height
    current_line_height: f32,
    /// Splitter for channels
    splitter: DrawListSplitter,
}

impl DrawList {
    /// Create a new draw list
    pub fn new(shared_data: Arc<DrawListSharedData>) -> Self {
        Self {
            shared_data,
            vtx_buffer: Vec::with_capacity(4096),
            idx_buffer: Vec::with_capacity(4096),
            cmd_buffer: Vec::with_capacity(128),
            flags: DrawListFlags::default(),
            clip_rect_stack: Vec::new(),
            texture_id_stack: Vec::new(),
            draw_flags_stack: Vec::new(),
            vtx_write_ptr: 0,
            idx_write_ptr: 0,
            cmd_write_ptr: 0,
            current_line_height: 0.0,
            splitter: DrawListSplitter::new(),
        }
    }

    /// Create a new draw list with shared data reference
    pub fn new_ref(shared_data: &DrawListSharedData) -> Self {
        Self::new(Arc::new(shared_data.clone()))
    }

    // ========================================================================
    // Buffer Management
    // ========================================================================

    /// Clear all buffers
    pub fn clear(&mut self) {
        self.vtx_buffer.clear();
        self.idx_buffer.clear();
        self.cmd_buffer.clear();
        self.vtx_write_ptr = 0;
        self.idx_write_ptr = 0;
        self.cmd_write_ptr = 0;
        self.clip_rect_stack.clear();
        self.texture_id_stack.clear();
        self.draw_flags_stack.clear();
        self.splitter.clear();
    }

    /// Reset for new frame
    pub fn reset(&mut self) {
        self.clear();
        self.push_clip_rect_fullscreen();
        self.push_texture_id(0);
    }

    /// Reserve space in vertex buffer
    pub fn reserve_vertices(&mut self, count: usize) {
        if self.vtx_buffer.len() + count > self.vtx_buffer.capacity() {
            self.vtx_buffer.reserve(count);
        }
    }

    /// Reserve space in index buffer
    pub fn reserve_indices(&mut self, count: usize) {
        if self.idx_buffer.len() + count > self.idx_buffer.capacity() {
            self.idx_buffer.reserve(count);
        }
    }

    // ========================================================================
    // State Management
    // ========================================================================

    /// Push clip rectangle
    pub fn push_clip_rect(&mut self, clip_rect: Rect) {
        self.clip_rect_stack.push(clip_rect);
        self.add_draw_cmd_if_needed();
    }

    /// Push clip rectangle (full screen)
    pub fn push_clip_rect_fullscreen(&mut self) {
        self.push_clip_rect(Rect::full());
    }

    /// Pop clip rectangle
    pub fn pop_clip_rect(&mut self) {
        self.clip_rect_stack.pop();
        self.add_draw_cmd_if_needed();
    }

    /// Get current clip rectangle
    pub fn get_clip_rect(&self) -> Rect {
        self.clip_rect_stack.last().copied().unwrap_or(Rect::full())
    }

    /// Push texture ID
    pub fn push_texture_id(&mut self, texture_id: usize) {
        self.texture_id_stack.push(texture_id);
        self.add_draw_cmd_if_needed();
    }

    /// Pop texture ID
    pub fn pop_texture_id(&mut self) {
        self.texture_id_stack.pop();
        self.add_draw_cmd_if_needed();
    }

    /// Get current texture ID
    pub fn get_texture_id(&self) -> usize {
        self.texture_id_stack.last().copied().unwrap_or(0)
    }

    /// Push draw flags
    pub fn push_draw_flags(&mut self, flags: DrawFlags) {
        self.draw_flags_stack.push(flags);
    }

    /// Pop draw flags
    pub fn pop_draw_flags(&mut self) {
        self.draw_flags_stack.pop();
    }

    /// Get current draw flags
    pub fn get_draw_flags(&self) -> DrawFlags {
        self.draw_flags_stack.last().copied().unwrap_or(DrawFlags::NONE)
    }

    // ========================================================================
    // Primitive Drawing
    // ========================================================================

    /// Add a vertex
    pub fn add_vertex(&mut self, vtx: DrawVert) -> usize {
        let idx = self.vtx_buffer.len();
        self.vtx_buffer.push(vtx);
        self.vtx_write_ptr += 1;
        idx
    }

    /// Add a triangle
    pub fn add_triangle(&mut self, a: Vec2, b: Vec2, c: Vec2, col: Vec4) {
        self.add_triangle_uv(a, b, c, Vec2::zero(), Vec2::zero(), Vec2::zero(), col);
    }

    /// Add a triangle with UV
    pub fn add_triangle_uv(&mut self, a: Vec2, b: Vec2, c: Vec2, uv_a: Vec2, uv_b: Vec2, uv_c: Vec2, col: Vec4) {
        self.reserve_vertices(3);
        self.reserve_indices(3);
        let idx = self.vtx_buffer.len() as DrawIdx;
        self.vtx_buffer.push(DrawVert::new(a, uv_a, col));
        self.vtx_buffer.push(DrawVert::new(b, uv_b, col));
        self.vtx_buffer.push(DrawVert::new(c, uv_c, col));
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 1);
        self.idx_buffer.push(idx + 2);
        self.vtx_write_ptr += 3;
        self.idx_write_ptr += 3;
    }

    /// Add a filled triangle
    pub fn add_triangle_filled(&mut self, a: Vec2, b: Vec2, c: Vec2, col: Vec4) {
        self.add_triangle(a, b, c, col);
    }

    /// Add a rectangle
    pub fn add_rect(&mut self, a: Vec2, b: Vec2, col: Vec4, rounding: f32, flags: DrawFlags, thickness: f32) {
        if rounding <= 0.0 || flags.contains(DrawFlags::ROUND_CORNERS_NONE) {
            self.add_rect_filled(a, b, col, rounding, flags);
        } else {
            self.add_rect_filled_rounded(a, b, col, rounding, flags);
        }
    }

    /// Add a filled rectangle
    pub fn add_rect_filled(&mut self, a: Vec2, b: Vec2, col: Vec4, rounding: f32, flags: DrawFlags) {
        let min = a.min(b);
        let max = a.max(b);
        if min.x >= max.x || min.y >= max.y {
            return;
        }

        if rounding <= 0.0 || flags == DrawFlags::NONE {
            // Simple rectangle
            self.reserve_vertices(4);
            self.reserve_indices(6);
            let idx = self.vtx_buffer.len() as DrawIdx;
            let uv = self.shared_data.tex_uv_white_pixel;
            self.vtx_buffer.push(DrawVert::new(Vec2::new(min.x, min.y), uv, col));
            self.vtx_buffer.push(DrawVert::new(Vec2::new(max.x, min.y), uv, col));
            self.vtx_buffer.push(DrawVert::new(Vec2::new(max.x, max.y), uv, col));
            self.vtx_buffer.push(DrawVert::new(Vec2::new(min.x, max.y), uv, col));
            self.idx_buffer.push(idx);
            self.idx_buffer.push(idx + 1);
            self.idx_buffer.push(idx + 2);
            self.idx_buffer.push(idx);
            self.idx_buffer.push(idx + 2);
            self.idx_buffer.push(idx + 3);
            self.vtx_write_ptr += 4;
            self.idx_write_ptr += 6;
        } else {
            self.add_rect_filled_rounded(min, max, col, rounding, flags);
        }
    }

    /// Add a filled rounded rectangle
    fn add_rect_filled_rounded(&mut self, min: Vec2, max: Vec2, col: Vec4, rounding: f32, flags: DrawFlags) {
        let r = rounding.min((max.x - min.x) * 0.5).min((max.y - min.y) * 0.5);
        let corners_tl = flags.contains(DrawFlags::ROUND_CORNERS_TOP_LEFT) || flags.contains(DrawFlags::ROUND_CORNERS_ALL);
        let corners_tr = flags.contains(DrawFlags::ROUND_CORNERS_TOP_RIGHT) || flags.contains(DrawFlags::ROUND_CORNERS_ALL);
        let corners_bl = flags.contains(DrawFlags::ROUND_CORNERS_BOTTOM_LEFT) || flags.contains(DrawFlags::ROUND_CORNERS_ALL);
        let corners_br = flags.contains(DrawFlags::ROUND_CORNERS_BOTTOM_RIGHT) || flags.contains(DrawFlags::ROUND_CORNERS_ALL);

        // Simplified: just draw as regular rect for now
        self.add_rect_filled(min, max, col, 0.0, DrawFlags::NONE);
    }

    /// Add a line
    pub fn add_line(&mut self, a: Vec2, b: Vec2, col: Vec4, thickness: f32) {
        if thickness <= 1.0 {
            self.add_line_simple(a, b, col);
        } else {
            self.add_line_thick(a, b, col, thickness);
        }
    }

    /// Add a simple line (1px)
    fn add_line_simple(&mut self, a: Vec2, b: Vec2, col: Vec4) {
        self.reserve_vertices(2);
        self.reserve_indices(2);
        let idx = self.vtx_buffer.len() as DrawIdx;
        let uv = self.shared_data.tex_uv_white_pixel;
        self.vtx_buffer.push(DrawVert::new(a, uv, col));
        self.vtx_buffer.push(DrawVert::new(b, uv, col));
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 1);
        self.vtx_write_ptr += 2;
        self.idx_write_ptr += 2;
    }

    /// Add a thick line
    fn add_line_thick(&mut self, a: Vec2, b: Vec2, col: Vec4, thickness: f32) {
        // Simplified: draw as thin line
        self.add_line_simple(a, b, col);
    }

    /// Add a circle
    pub fn add_circle(&mut self, center: Vec2, radius: f32, col: Vec4, num_segments: u32, thickness: f32) {
        if num_segments == 0 {
            return;
        }
        self.reserve_vertices(num_segments as usize);
        self.reserve_indices(num_segments as usize);
        let idx = self.vtx_buffer.len() as DrawIdx;
        let uv = self.shared_data.tex_uv_white_pixel;
        for i in 0..num_segments {
            let angle = (i as f32 / num_segments as f32) * 2.0 * std::f32::consts::PI;
            let pos = center + Vec2::new(angle.cos(), angle.sin()) * radius;
            self.vtx_buffer.push(DrawVert::new(pos, uv, col));
            self.idx_buffer.push(idx + i as DrawIdx);
        }
        self.vtx_write_ptr += num_segments as usize;
        self.idx_write_ptr += num_segments as usize;
    }

    /// Add a filled circle
    pub fn add_circle_filled(&mut self, center: Vec2, radius: f32, col: Vec4, num_segments: u32) {
        if num_segments == 0 {
            return;
        }
        self.reserve_vertices((num_segments + 2) as usize);
        self.reserve_indices((num_segments * 3) as usize);
        let idx = self.vtx_buffer.len() as DrawIdx;
        let uv = self.shared_data.tex_uv_white_pixel;
        // Center vertex
        self.vtx_buffer.push(DrawVert::new(center, uv, col));
        // Perimeter vertices
        for i in 0..num_segments {
            let angle = (i as f32 / num_segments as f32) * 2.0 * std::f32::consts::PI;
            let pos = center + Vec2::new(angle.cos(), angle.sin()) * radius;
            self.vtx_buffer.push(DrawVert::new(pos, uv, col));
        }
        // Indices (triangle fan)
        for i in 0..num_segments {
            self.idx_buffer.push(idx);
            self.idx_buffer.push(idx + 1 + (i % num_segments) as DrawIdx);
            self.idx_buffer.push(idx + 1 + ((i + 1) % num_segments) as DrawIdx);
        }
        self.vtx_write_ptr += (num_segments + 1) as usize;
        self.idx_write_ptr += (num_segments * 3) as usize;
    }

    /// Add a N-gon
    pub fn add_ngon(&mut self, center: Vec2, radius: f32, num_segments: u32, col: Vec4, thickness: f32) {
        self.add_circle(center, radius, col, num_segments, thickness);
    }

    /// Add a filled N-gon
    pub fn add_ngon_filled(&mut self, center: Vec2, radius: f32, num_segments: u32, col: Vec4) {
        self.add_circle_filled(center, radius, col, num_segments);
    }

    /// Add an ellipse
    pub fn add_ellipse(&mut self, center: Vec2, radius: Vec2, col: Vec4, rot: f32, num_segments: u32, thickness: f32) {
        // Simplified: draw as circle
        self.add_circle(center, radius.x.max(radius.y), col, num_segments, thickness);
    }

    /// Add a filled ellipse
    pub fn add_ellipse_filled(&mut self, center: Vec2, radius: Vec2, col: Vec4, rot: f32, num_segments: u32) {
        self.add_circle_filled(center, radius.x.max(radius.y), col, num_segments);
    }

    /// Add a bezier curve
    pub fn add_bezier_curve(&mut self, p1: Vec2, p2: Vec2, p3: Vec2, p4: Vec2, col: Vec4, thickness: f32, num_segments: u32) {
        // Simplified: draw as line
        self.add_line(p1, p4, col, thickness);
    }

    /// Add a quadratic bezier curve
    pub fn add_quadratic_bezier_curve(&mut self, p1: Vec2, p2: Vec2, p3: Vec2, col: Vec4, thickness: f32, num_segments: u32) {
        self.add_line(p1, p3, col, thickness);
    }

    // ========================================================================
    // Text Drawing
    // ========================================================================

    /// Add text
    pub fn add_text(&mut self, pos: Vec2, col: Vec4, text: &str) {
        if let Some(font) = self.shared_data.font {
            self.add_text_font(font, pos, col, text, self.shared_data.font_size);
        }
    }

    /// Add text with font
    pub fn add_text_font(&mut self, font: &Font, pos: Vec2, col: Vec4, text: &str, font_size: f32) {
        let scale = font_size / font.font_size;
        let mut x = pos.x;
        let y = pos.y;

        for ch in text.chars() {
            if let Some(glyph) = font.find_glyph(ch) {
                let x1 = x + glyph.x0 * scale;
                let y1 = y + glyph.y0 * scale;
                let x2 = x + glyph.x1 * scale;
                let y2 = y + glyph.y1 * scale;
                let u1 = glyph.u0;
                let v1 = glyph.v0;
                let u2 = glyph.u1;
                let v2 = glyph.v1;

                self.reserve_vertices(4);
                self.reserve_indices(6);
                let idx = self.vtx_buffer.len() as DrawIdx;
                self.vtx_buffer.push(DrawVert::new(Vec2::new(x1, y1), Vec2::new(u1, v1), col));
                self.vtx_buffer.push(DrawVert::new(Vec2::new(x2, y1), Vec2::new(u2, v1), col));
                self.vtx_buffer.push(DrawVert::new(Vec2::new(x2, y2), Vec2::new(u2, v2), col));
                self.vtx_buffer.push(DrawVert::new(Vec2::new(x1, y2), Vec2::new(u1, v2), col));
                self.idx_buffer.push(idx);
                self.idx_buffer.push(idx + 1);
                self.idx_buffer.push(idx + 2);
                self.idx_buffer.push(idx);
                self.idx_buffer.push(idx + 2);
                self.idx_buffer.push(idx + 3);
                self.vtx_write_ptr += 4;
                self.idx_write_ptr += 6;

                x += glyph.advance_x * scale;
            }
        }
    }

    /// Add text with wrap
    pub fn add_text_wrapped(&mut self, pos: Vec2, col: Vec4, text: &str, wrap_width: f32) {
        // Simplified: just add text
        self.add_text(pos, col, text);
    }

    // ========================================================================
    // Image Drawing
    // ========================================================================

    /// Add image
    pub fn add_image(&mut self, texture_id: usize, a: Vec2, b: Vec2, uv0: Vec2, uv1: Vec2, col: Vec4) {
        self.reserve_vertices(4);
        self.reserve_indices(6);
        let idx = self.vtx_buffer.len() as DrawIdx;
        self.vtx_buffer.push(DrawVert::new(a, uv0, col));
        self.vtx_buffer.push(DrawVert::new(Vec2::new(b.x, a.y), Vec2::new(uv1.x, uv0.y), col));
        self.vtx_buffer.push(DrawVert::new(b, uv1, col));
        self.vtx_buffer.push(DrawVert::new(Vec2::new(a.x, b.y), Vec2::new(uv0.x, uv1.y), col));
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 1);
        self.idx_buffer.push(idx + 2);
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 2);
        self.idx_buffer.push(idx + 3);
        self.vtx_write_ptr += 4;
        self.idx_write_ptr += 6;
    }

    /// Add image quad
    pub fn add_image_quad(&mut self, texture_id: usize, a: Vec2, b: Vec2, c: Vec2, d: Vec2, uv0: Vec2, uv1: Vec2, uv2: Vec2, uv3: Vec2, col: Vec4) {
        self.reserve_vertices(4);
        self.reserve_indices(6);
        let idx = self.vtx_buffer.len() as DrawIdx;
        self.vtx_buffer.push(DrawVert::new(a, uv0, col));
        self.vtx_buffer.push(DrawVert::new(b, uv1, col));
        self.vtx_buffer.push(DrawVert::new(c, uv2, col));
        self.vtx_buffer.push(DrawVert::new(d, uv3, col));
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 1);
        self.idx_buffer.push(idx + 2);
        self.idx_buffer.push(idx);
        self.idx_buffer.push(idx + 2);
        self.idx_buffer.push(idx + 3);
        self.vtx_write_ptr += 4;
        self.idx_write_ptr += 6;
    }

    // ========================================================================
    // Polyline/Polygon
    // ========================================================================

    /// Add polyline
    pub fn add_polyline(&mut self, points: &[Vec2], col: Vec4, closed: bool, thickness: f32) {
        if points.len() < 2 {
            return;
        }
        for i in 0..points.len() - 1 {
            self.add_line(points[i], points[i + 1], col, thickness);
        }
        if closed {
            self.add_line(points[points.len() - 1], points[0], col, thickness);
        }
    }

    /// Add convex polygon filled
    pub fn add_convex_poly_filled(&mut self, points: &[Vec2], col: Vec4) {
        if points.len() < 3 {
            return;
        }
        self.reserve_vertices(points.len());
        self.reserve_indices((points.len() - 2) * 3);
        let idx = self.vtx_buffer.len() as DrawIdx;
        let uv = self.shared_data.tex_uv_white_pixel;
        for p in points {
            self.vtx_buffer.push(DrawVert::new(*p, uv, col));
        }
        for i in 1..points.len() - 1 {
            self.idx_buffer.push(idx);
            self.idx_buffer.push(idx + i as DrawIdx);
            self.idx_buffer.push(idx + i as DrawIdx + 1);
        }
        self.vtx_write_ptr += points.len();
        self.idx_write_ptr += (points.len() - 2) * 3;
    }

    // ========================================================================
    // Draw Command Management
    // ========================================================================

    /// Add a draw command if needed
    fn add_draw_cmd_if_needed(&mut self) {
        if self.vtx_write_ptr > 0 && (self.cmd_buffer.is_empty() || !self.cmd_buffer.last().unwrap().elem_count == 0) {
            let clip_rect = self.get_clip_rect();
            let texture_id = self.get_texture_id();
            self.cmd_buffer.push(DrawCmd::new(0, clip_rect, texture_id));
        }
    }

    /// Add draw command
    pub fn add_draw_cmd(&mut self, elem_count: u32, clip_rect: Rect, texture_id: usize) {
        self.cmd_buffer.push(DrawCmd::new(elem_count, clip_rect, texture_id));
    }

    /// Get current draw command
    pub fn get_current_cmd(&mut self) -> Option<&mut DrawCmd> {
        self.cmd_buffer.last_mut()
    }

    /// Merge draw commands if possible
    pub fn merge_draw_cmds(&mut self) {
        if self.cmd_buffer.len() < 2 {
            return;
        }
        let mut i = 1;
        while i < self.cmd_buffer.len() {
            let prev = &self.cmd_buffer[i - 1];
            let curr = &self.cmd_buffer[i];
            if prev.clip_rect == curr.clip_rect
                && prev.texture_id == curr.texture_id
                && prev.draw_flags == curr.draw_flags
                && prev.user_callback.is_none()
                && curr.user_callback.is_none()
            {
                // Merge
                self.cmd_buffer[i - 1].elem_count += curr.elem_count;
                self.cmd_buffer.remove(i);
            } else {
                i += 1;
            }
        }
    }

    // ========================================================================
    // Channels/Splitter
    // ========================================================================

    /// Split into channels
    pub fn channels_split(&mut self, count: usize) {
        self.splitter.split(self, count);
    }

    /// Set current channel
    pub fn channels_set_current(&mut self, channel: usize) {
        self.splitter.set_current(self, channel);
    }

    /// Merge channels
    pub fn channels_merge(&mut self) {
        self.splitter.merge(self);
    }

    // ========================================================================
    // Callback
    // ========================================================================

    /// Add callback
    pub fn add_callback(&mut self, callback: fn(&DrawList, &DrawCmd), data: *mut std::ffi::c_void) {
        self.add_draw_cmd_if_needed();
        if let Some(cmd) = self.cmd_buffer.last_mut() {
            cmd.user_callback = Some(callback);
            cmd.user_callback_data = data;
        }
    }

    // ========================================================================
    // Query
    // ========================================================================

    /// Get vertex buffer
    pub fn vtx_buffer(&self) -> &[DrawVert] {
        &self.vtx_buffer
    }

    /// Get index buffer
    pub fn idx_buffer(&self) -> &[DrawIdx] {
        &self.idx_buffer
    }

    /// Get command buffer
    pub fn cmd_buffer(&self) -> &[DrawCmd] {
        &self.cmd_buffer
    }

    /// Get vertex count
    pub fn vtx_count(&self) -> usize {
        self.vtx_buffer.len()
    }

    /// Get index count
    pub fn idx_count(&self) -> usize {
        self.idx_buffer.len()
    }

    /// Get command count
    pub fn cmd_count(&self) -> usize {
        self.cmd_buffer.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.vtx_buffer.is_empty() && self.idx_buffer.is_empty()
    }
}

/// Draw list splitter for multi-channel rendering
#[derive(Debug, Default)]
pub struct DrawListSplitter {
    current: usize,
    count: usize,
    channels: Vec<DrawChannel>,
}

#[derive(Debug, Default, Clone)]
pub struct DrawChannel {
    vtx_buffer: Vec<DrawVert>,
    idx_buffer: Vec<DrawIdx>,
    cmd_buffer: Vec<DrawCmd>,
}

impl DrawListSplitter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn split(&mut self, draw_list: &mut DrawList, count: usize) {
        self.current = 0;
        self.count = count;
        self.channels.clear();
        self.channels.resize_with(count, Default::default);

        // Backup current buffers
        if count > 1 {
            self.channels[0].vtx_buffer = draw_list.vtx_buffer.drain(..).collect();
            self.channels[0].idx_buffer = draw_list.idx_buffer.drain(..).collect();
            self.channels[0].cmd_buffer = draw_list.cmd_buffer.drain(..).collect();
        }
    }

    pub fn set_current(&mut self, draw_list: &mut DrawList, channel: usize) {
        if channel >= self.count {
            return;
        }
        if self.current < self.channels.len() {
            self.channels[self.current].vtx_buffer = draw_list.vtx_buffer.drain(..).collect();
            self.channels[self.current].idx_buffer = draw_list.idx_buffer.drain(..).collect();
            self.channels[self.current].cmd_buffer = draw_list.cmd_buffer.drain(..).collect();
        }
        self.current = channel;
        draw_list.vtx_buffer = self.channels[channel].vtx_buffer.drain(..).collect();
        draw_list.idx_buffer = self.channels[channel].idx_buffer.drain(..).collect();
        draw_list.cmd_buffer = self.channels[channel].cmd_buffer.drain(..).collect();
    }

    pub fn merge(&mut self, draw_list: &mut DrawList) {
        if self.count <= 1 {
            return;
        }
        for channel in &mut self.channels {
            draw_list.vtx_buffer.append(&mut channel.vtx_buffer);
            draw_list.idx_buffer.append(&mut channel.idx_buffer);
            draw_list.cmd_buffer.append(&mut channel.cmd_buffer);
        }
        self.clear();
    }

    pub fn clear(&mut self) {
        self.current = 0;
        self.count = 0;
        self.channels.clear();
    }
}