//! Primitive drawing utilities

use crate::math::{Vec2, Vec4, Rect};
use crate::drawing::{DrawList, DrawVert, DrawIdx};

/// Primitive rectangle
#[derive(Debug, Clone, Copy)]
pub struct PrimRect {
    pub a: Vec2,
    pub b: Vec2,
    pub col: Vec4,
    pub rounding: f32,
    pub flags: crate::drawing::DrawFlags,
}

impl PrimRect {
    pub fn new(a: Vec2, b: Vec2, col: Vec4) -> Self {
        Self {
            a,
            b,
            col,
            rounding: 0.0,
            flags: crate::drawing::DrawFlags::NONE,
        }
    }
}

/// Primitive quad
#[derive(Debug, Clone, Copy)]
pub struct PrimQuad {
    pub a: Vec2,
    pub b: Vec2,
    pub c: Vec2,
    pub d: Vec2,
    pub col: Vec4,
}

impl PrimQuad {
    pub fn new(a: Vec2, b: Vec2, c: Vec2, d: Vec2, col: Vec4) -> Self {
        Self { a, b, c, d, col }
    }
}

/// Primitive reserve
#[derive(Debug, Clone, Copy)]
pub struct PrimReserve {
    pub vtx_count: usize,
    pub idx_count: usize,
}

impl PrimReserve {
    pub fn new(vtx_count: usize, idx_count: usize) -> Self {
        Self { vtx_count, idx_count }
    }
}

/// Add rectangle to draw list
pub fn add_rect(draw_list: &mut DrawList, rect: PrimRect) {
    draw_list.add_rect(rect.a, rect.b, rect.col, rect.rounding, rect.flags, 1.0);
}

/// Add filled rectangle to draw list
pub fn add_rect_filled(draw_list: &mut DrawList, rect: PrimRect) {
    draw_list.add_rect_filled(rect.a, rect.b, rect.col, rect.rounding, rect.flags);
}

/// Add quad to draw list
pub fn add_quad(draw_list: &mut DrawList, quad: PrimQuad) {
    draw_list.add_polyline(&[quad.a, quad.b, quad.c, quad.d], quad.col, true, 1.0);
}

/// Add filled quad to draw list
pub fn add_quad_filled(draw_list: &mut DrawList, quad: PrimQuad) {
    draw_list.add_convex_poly_filled(&[quad.a, quad.b, quad.c, quad.d], quad.col);
}

/// Reserve space in draw list
pub fn reserve(draw_list: &mut DrawList, reserve: PrimReserve) {
    draw_list.reserve_vertices(reserve.vtx_count);
    draw_list.reserve_indices(reserve.idx_count);
}