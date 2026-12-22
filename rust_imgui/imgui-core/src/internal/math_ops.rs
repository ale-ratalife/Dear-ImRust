//! Internal math operations

use crate::math::{Vec2, Vec4, Rect};

/// Linear interpolation
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Clamp value
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

/// Smooth step
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Vector lerp
pub fn vec2_lerp(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    Vec2::new(lerp(a.x, b.x, t), lerp(a.y, b.y, t))
}

/// Rectangle lerp
pub fn rect_lerp(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::new(
        lerp(a.min.x, b.min.x, t),
        lerp(a.min.y, b.min.y, t),
        lerp(a.max.x, b.max.x, t),
        lerp(a.max.y, b.max.y, t),
    )
}

/// Check if point is in rectangle
pub fn rect_contains(rect: Rect, point: Vec2) -> bool {
    point.x >= rect.min.x && point.x < rect.max.x && point.y >= rect.min.y && point.y < rect.max.y
}

/// Check if rectangles overlap
pub fn rect_overlaps(a: Rect, b: Rect) -> bool {
    a.min.x < b.max.x && a.max.x > b.min.x && a.min.y < b.max.y && a.max.y > b.min.y
}

/// Get rectangle intersection
pub fn rect_intersect(a: Rect, b: Rect) -> Rect {
    Rect::new(
        a.min.x.max(b.min.x),
        a.min.y.max(b.min.y),
        a.max.x.min(b.max.x),
        a.max.y.min(b.max.y),
    )
}

/// Get rectangle union
pub fn rect_union(a: Rect, b: Rect) -> Rect {
    Rect::new(
        a.min.x.min(b.min.x),
        a.min.y.min(b.min.y),
        a.max.x.max(b.max.x),
        a.max.y.max(b.max.y),
    )
}