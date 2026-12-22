//! Font configuration

use crate::math::Vec2;
use bitflags::bitflags;

/// Font config flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct FontConfigFlags: u32 {
        const NONE = 0;
        const MERGE_MODE = 1 << 0;
        const PIXEL_SNAP_H = 1 << 1;
        const OVERSAMPLE_H = 1 << 2;
        const OVERSAMPLE_V = 1 << 3;
        const RASTERIZER_MULTIPLY = 1 << 4;
    }
}

/// Font config
#[derive(Debug, Clone)]
pub struct FontConfig {
    pub font_data: *mut std::ffi::c_void,
    pub font_data_size: usize,
    pub font_data_owned_by_atlas: bool,
    pub font_no: i32,
    pub size_pixels: f32,
    pub oversample_h: i32,
    pub oversample_v: i32,
    pub pixel_snap_h: bool,
    pub glyph_min_advance_x: f32,
    pub glyph_max_advance_x: f32,
    pub merge_mode: bool,
    pub rasterizer_flags: u32,
    pub rasterizer_multiply: f32,
    pub glyph_offset: Vec2,
    pub glyph_extra_spacing: Vec2,
    pub glyph_range: *const u16,
    pub glyph_range_count: usize,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            font_data: std::ptr::null_mut(),
            font_data_size: 0,
            font_data_owned_by_atlas: true,
            font_no: 0,
            size_pixels: 13.0,
            oversample_h: 3,
            oversample_v: 1,
            pixel_snap_h: false,
            glyph_min_advance_x: 0.0,
            glyph_max_advance_x: 0.0,
            merge_mode: false,
            rasterizer_flags: 0,
            rasterizer_multiply: 1.0,
            glyph_offset: Vec2::zero(),
            glyph_extra_spacing: Vec2::zero(),
            glyph_range: std::ptr::null(),
            glyph_range_count: 0,
        }
    }
}