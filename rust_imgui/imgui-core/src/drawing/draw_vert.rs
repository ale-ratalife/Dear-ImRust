//! Draw vertex and index types

use crate::math::{Vec2, Vec4};
use bytemuck::{Pod, Zeroable};

/// Draw vertex (equivalent to ImDrawVert)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct DrawVert {
    /// Position
    pub pos: Vec2,
    /// UV coordinates
    pub uv: Vec2,
    /// Color (RGBA, premultiplied alpha)
    pub col: Vec4,
}

impl DrawVert {
    /// Create a new vertex
    #[inline]
    pub const fn new(pos: Vec2, uv: Vec2, col: Vec4) -> Self {
        Self { pos, uv, col }
    }

    /// Create from position and color (UV = 0,0)
    #[inline]
    pub fn new_pos_col(pos: Vec2, col: Vec4) -> Self {
        Self { pos, uv: Vec2::zero(), col }
    }

    /// Create from position, UV, and color
    #[inline]
    pub fn new_pos_uv_col(pos: Vec2, uv: Vec2, col: Vec4) -> Self {
        Self { pos, uv, col }
    }
}

/// Draw index type (equivalent to ImDrawIdx)
pub type DrawIdx = u16;

/// Maximum number of vertices in a single draw list (16-bit indices)
pub const MAX_VERTICES: usize = 65535;

/// Size of DrawVert in bytes
pub const VERT_SIZE: usize = std::mem::size_of::<DrawVert>();