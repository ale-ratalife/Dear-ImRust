//! Shared data for draw lists

use crate::font::Font;
use crate::math::Vec2;

/// Shared data between draw lists
#[derive(Debug, Clone)]
pub struct DrawListSharedData {
    /// Default font
    pub font: Option<Font>,
    /// Font size
    pub font_size: f32,
    /// Font UV white pixel
    pub tex_uv_white_pixel: Vec2,
    /// Font UV scale
    pub tex_uv_scale: Vec2,
    /// Initial flags
    pub initial_flags: crate::drawing::DrawListFlags,
    /// Arc for thread sharing
    pub arc: std::sync::Arc<()>,
}

impl DrawListSharedData {
    /// Create new shared data
    pub fn new() -> Self {
        Self {
            font: None,
            font_size: 13.0,
            tex_uv_white_pixel: Vec2::zero(),
            tex_uv_scale: Vec2::zero(),
            initial_flags: crate::drawing::DrawListFlags::default(),
            arc: std::sync::Arc::new(()),
        }
    }
}

impl Default for DrawListSharedData {
    fn default() -> Self {
        Self::new()
    }
}