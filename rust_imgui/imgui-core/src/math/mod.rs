//! Math types and utilities for Dear ImGui Rust
//!
//! Provides Vec2, Vec4, Rect, and other math types compatible with the original
//! ImGui math types (ImVec2, ImVec4, ImRect, etc.)

use core::ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign, Div, DivAssign, Neg, Index, IndexMut};
use glam::{Vec2 as GlamVec2, Vec3 as GlamVec3, Vec4 as GlamVec4, Mat4 as GlamMat4, Quat as GlamQuat};
use bytemuck::{Pod, Zeroable};

/// 2D vector type (equivalent to ImVec2)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

/// Zero vector constant
pub const VEC2_ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
/// One vector constant
pub const VEC2_ONE: Vec2 = Vec2 { x: 1.0, y: 1.0 };
/// Unit X vector constant
pub const VEC2_X: Vec2 = Vec2 { x: 1.0, y: 0.0 };
/// Unit Y vector constant
pub const VEC2_Y: Vec2 = Vec2 { x: 0.0, y: 1.0 };

impl Vec2 {
    /// Create a new Vec2
    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Zero vector
    #[inline]
    pub const fn zero() -> Self {
        VEC2_ZERO
    }

    /// One vector
    #[inline]
    pub const fn one() -> Self {
        VEC2_ONE
    }

    /// Vector with all components set to `value`
    #[inline]
    pub const fn splat(value: f32) -> Self {
        Self { x: value, y: value }
    }

    /// Create from array
    #[inline]
    pub const fn from_array(arr: [f32; 2]) -> Self {
        Self { x: arr[0], y: arr[1] }
    }

    /// Convert to array
    #[inline]
    pub const fn to_array(self) -> [f32; 2] {
        [self.x, self.y]
    }

    /// Dot product
    #[inline]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// Length squared
    #[inline]
    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    /// Length
    #[inline]
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// Normalized vector
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 0.0 {
            self / len
        } else {
            Self::zero()
        }
    }

    /// Distance to another vector
    #[inline]
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    /// Distance squared
    #[inline]
    pub fn distance_squared(self, other: Self) -> f32 {
        (self - other).length_squared()
    }

    /// Linear interpolation
    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    /// Component-wise min
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// Component-wise max
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    /// Clamp components
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(self.x.clamp(min.x, max.x), self.y.clamp(min.y, max.y))
    }

    /// Component-wise floor
    #[inline]
    pub fn floor(self) -> Self {
        Self::new(self.x.floor(), self.y.floor())
    }

    /// Component-wise ceil
    #[inline]
    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil())
    }

    /// Component-wise round
    #[inline]
    pub fn round(self) -> Self {
        Self::new(self.x.round(), self.y.round())
    }

    /// Component-wise abs
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    /// Component-wise sign
    #[inline]
    pub fn signum(self) -> Self {
        Self::new(self.x.signum(), self.y.signum())
    }

    /// Check if any component is NaN
    #[inline]
    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    /// Check if any component is infinite
    #[inline]
    pub fn is_infinite(self) -> bool {
        self.x.is_infinite() || self.y.is_infinite()
    }

    /// Check if all components are finite
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

// From glam
impl From<GlamVec2> for Vec2 {
    #[inline]
    fn from(v: GlamVec2) -> Self {
        Self::new(v.x, v.y)
    }
}

impl From<Vec2> for GlamVec2 {
    #[inline]
    fn from(v: Vec2) -> Self {
        GlamVec2::new(v.x, v.y)
    }
}

// From tuples
impl From<(f32, f32)> for Vec2 {
    #[inline]
    fn from(t: (f32, f32)) -> Self {
        Self::new(t.0, t.1)
    }
}

impl From<Vec2> for (f32, f32) {
    #[inline]
    fn from(v: Vec2) -> Self {
        (v.x, v.y)
    }
}

impl From<[f32; 2]> for Vec2 {
    #[inline]
    fn from(arr: [f32; 2]) -> Self {
        Self::from_array(arr)
    }
}

impl From<Vec2> for [f32; 2] {
    #[inline]
    fn from(v: Vec2) -> Self {
        v.to_array()
    }
}

// Arithmetic operations
impl Add for Vec2 {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for Vec2 {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl SubAssign for Vec2 {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: f32) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    #[inline]
    fn mul(self, vec: Vec2) -> Vec2 {
        vec * self
    }
}

impl MulAssign<f32> for Vec2 {
    #[inline]
    fn mul_assign(&mut self, scalar: f32) {
        self.x *= scalar;
        self.y *= scalar;
    }
}

impl Mul<Vec2> for Vec2 {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y)
    }
}

impl MulAssign<Vec2> for Vec2 {
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        self.x *= other.x;
        self.y *= other.y;
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn div(self, scalar: f32) -> Self {
        Self::new(self.x / scalar, self.y / scalar)
    }
}

impl DivAssign<f32> for Vec2 {
    #[inline]
    fn div_assign(&mut self, scalar: f32) {
        self.x /= scalar;
        self.y /= scalar;
    }
}

impl Div<Vec2> for Vec2 {
    type Output = Self;
    #[inline]
    fn div(self, other: Self) -> Self {
        Self::new(self.x / other.x, self.y / other.y)
    }
}

impl DivAssign<Vec2> for Vec2 {
    #[inline]
    fn div_assign(&mut self, other: Self) {
        self.x /= other.x;
        self.y /= other.y;
    }
}

impl Neg for Vec2 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

// Index access
impl Index<usize> for Vec2 {
    type Output = f32;
    #[inline]
    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("Vec2 index out of bounds: {}", index),
        }
    }
}

impl IndexMut<usize> for Vec2 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => panic!("Vec2 index out of bounds: {}", index),
        }
    }
}

/// 4D vector type (equivalent to ImVec4)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    /// Create a new Vec4
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Zero vector
    #[inline]
    pub const fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }
    }

    /// One vector
    #[inline]
    pub const fn one() -> Self {
        Self { x: 1.0, y: 1.0, z: 1.0, w: 1.0 }
    }

    /// Create from RGBA color (0-255)
    #[inline]
    pub fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::new(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }

    /// Create from RGB color (0-255)
    #[inline]
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgba(r, g, b, 255)
    }

    /// Create from HSV
    #[inline]
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let c = v * s;
        let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r, g, b) = if h < 1.0 / 6.0 {
            (c, x, 0.0)
        } else if h < 2.0 / 6.0 {
            (x, c, 0.0)
        } else if h < 3.0 / 6.0 {
            (0.0, c, x)
        } else if h < 4.0 / 6.0 {
            (0.0, x, c)
        } else if h < 5.0 / 6.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self::new(r + m, g + m, b + m, 1.0)
    }

    /// Convert to RGBA (0-255)
    #[inline]
    pub fn to_rgba(self) -> (u8, u8, u8, u8) {
        (
            (self.x.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.y.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.z.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.w.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }

    /// Convert to RGB (0-255)
    #[inline]
    pub fn to_rgb(self) -> (u8, u8, u8) {
        let (r, g, b, _) = self.to_rgba();
        (r, g, b)
    }

    /// Convert to u32 (RGBA8)
    #[inline]
    pub fn to_u32(self) -> u32 {
        let (r, g, b, a) = self.to_rgba();
        ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
    }

    /// Create from u32 (RGBA8)
    #[inline]
    pub fn from_u32(c: u32) -> Self {
        Self::new(
            ((c >> 0) & 0xFF) as f32 / 255.0,
            ((c >> 8) & 0xFF) as f32 / 255.0,
            ((c >> 16) & 0xFF) as f32 / 255.0,
            ((c >> 24) & 0xFF) as f32 / 255.0,
        )
    }

    /// Dot product
    #[inline]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// Length squared
    #[inline]
    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    /// Length
    #[inline]
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// Normalized vector
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 0.0 {
            self / len
        } else {
            Self::zero()
        }
    }

    /// Linear interpolation
    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    /// Component-wise min
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
            self.w.min(other.w),
        )
    }

    /// Component-wise max
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
            self.w.max(other.w),
        )
    }

    /// Clamp components
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(
            self.x.clamp(min.x, max.x),
            self.y.clamp(min.y, max.y),
            self.z.clamp(min.z, max.z),
            self.w.clamp(min.w, max.w),
        )
    }
}

// From glam
impl From<GlamVec4> for Vec4 {
    #[inline]
    fn from(v: GlamVec4) -> Self {
        Self::new(v.x, v.y, v.z, v.w)
    }
}

impl From<Vec4> for GlamVec4 {
    #[inline]
    fn from(v: Vec4) -> Self {
        GlamVec4::new(v.x, v.y, v.z, v.w)
    }
}

// From tuples
impl From<(f32, f32, f32, f32)> for Vec4 {
    #[inline]
    fn from(t: (f32, f32, f32, f32)) -> Self {
        Self::new(t.0, t.1, t.2, t.3)
    }
}

impl From<Vec4> for (f32, f32, f32, f32) {
    #[inline]
    fn from(v: Vec4) -> Self {
        (v.x, v.y, v.z, v.w)
    }
}

impl From<[f32; 4]> for Vec4 {
    #[inline]
    fn from(arr: [f32; 4]) -> Self {
        Self::new(arr[0], arr[1], arr[2], arr[3])
    }
}

impl From<Vec4> for [f32; 4] {
    #[inline]
    fn from(v: Vec4) -> Self {
        [v.x, v.y, v.z, v.w]
    }
}

// Arithmetic operations
impl Add for Vec4 {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }
}

impl AddAssign for Vec4 {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
        self.w += other.w;
    }
}

impl Sub for Vec4 {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }
}

impl SubAssign for Vec4 {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
        self.w -= other.w;
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: f32) -> Self {
        Self::new(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }
}

impl Mul<Vec4> for f32 {
    type Output = Vec4;
    #[inline]
    fn mul(self, vec: Vec4) -> Vec4 {
        vec * self
    }
}

impl MulAssign<f32> for Vec4 {
    #[inline]
    fn mul_assign(&mut self, scalar: f32) {
        self.x *= scalar;
        self.y *= scalar;
        self.z *= scalar;
        self.w *= scalar;
    }
}

impl Mul<Vec4> for Vec4 {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::new(
            self.x * other.x,
            self.y * other.y,
            self.z * other.z,
            self.w * other.w,
        )
    }
}

impl MulAssign<Vec4> for Vec4 {
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        self.x *= other.x;
        self.y *= other.y;
        self.z *= other.z;
        self.w *= other.w;
    }
}

impl Div<f32> for Vec4 {
    type Output = Self;
    #[inline]
    fn div(self, scalar: f32) -> Self {
        Self::new(
            self.x / scalar,
            self.y / scalar,
            self.z / scalar,
            self.w / scalar,
        )
    }
}

impl DivAssign<f32> for Vec4 {
    #[inline]
    fn div_assign(&mut self, scalar: f32) {
        self.x /= scalar;
        self.y /= scalar;
        self.z /= scalar;
        self.w /= scalar;
    }
}

impl Div<Vec4> for Vec4 {
    type Output = Self;
    #[inline]
    fn div(self, other: Self) -> Self {
        Self::new(
            self.x / other.x,
            self.y / other.y,
            self.z / other.z,
            self.w / other.w,
        )
    }
}

impl DivAssign<Vec4> for Vec4 {
    #[inline]
    fn div_assign(&mut self, other: Self) {
        self.x /= other.x;
        self.y /= other.y;
        self.z /= other.z;
        self.w /= other.w;
    }
}

impl Neg for Vec4 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

// Index access
impl Index<usize> for Vec4 {
    type Output = f32;
    #[inline]
    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("Vec4 index out of bounds: {}", index),
        }
    }
}

impl IndexMut<usize> for Vec4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("Vec4 index out of bounds: {}", index),
        }
    }
}

/// Rectangle type (equivalent to ImRect)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    /// Create a new rectangle
    #[inline]
    pub const fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    /// Create from position and size
    #[inline]
    pub fn from_pos_size(pos: Vec2, size: Vec2) -> Self {
        Self::new(pos, pos + size)
    }

    /// Create from center and half-size
    #[inline]
    pub fn from_center_half_size(center: Vec2, half_size: Vec2) -> Self {
        Self::new(center - half_size, center + half_size)
    }

    /// Create from four coordinates
    #[inline]
    pub const fn from_coords(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self::new(Vec2::new(x1, y1), Vec2::new(x2, y2))
    }

    /// Empty rectangle (inverted)
    #[inline]
    pub const fn empty() -> Self {
        Self::new(
            Vec2::new(f32::MAX, f32::MAX),
            Vec2::new(-f32::MAX, -f32::MAX),
        )
    }

    /// Full rectangle
    #[inline]
    pub const fn full() -> Self {
        Self::new(
            Vec2::new(-f32::MAX, -f32::MAX),
            Vec2::new(f32::MAX, f32::MAX),
        )
    }

    /// Get width
    #[inline]
    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }

    /// Get height
    #[inline]
    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }

    /// Get size
    #[inline]
    pub fn size(self) -> Vec2 {
        Vec2::new(self.width(), self.height())
    }

    /// Get center
    #[inline]
    pub fn center(self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    /// Get area
    #[inline]
    pub fn area(self) -> f32 {
        self.width() * self.height()
    }

    /// Check if empty (inverted or zero size)
    #[inline]
    pub fn is_empty(self) -> bool {
        self.min.x >= self.max.x || self.min.y >= self.max.y
    }

    /// Check if contains point
    #[inline]
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.min.x && point.x < self.max.x &&
        point.y >= self.min.y && point.y < self.max.y
    }

    /// Check if contains rectangle
    #[inline]
    pub fn contains_rect(self, other: Self) -> bool {
        self.min.x <= other.min.x && self.max.x >= other.max.x &&
        self.min.y <= other.min.y && self.max.y >= other.max.y
    }

    /// Check if overlaps with another rectangle
    #[inline]
    pub fn overlaps(self, other: Self) -> bool {
        self.min.x < other.max.x && self.max.x > other.min.x &&
        self.min.y < other.max.y && self.max.y > other.min.y
    }

    /// Expand to include point
    #[inline]
    pub fn expand_to(self, point: Vec2) -> Self {
        Self::new(self.min.min(point), self.max.max(point))
    }

    /// Expand to include rectangle
    #[inline]
    pub fn expand_to_rect(self, other: Self) -> Self {
        Self::new(self.min.min(other.min), self.max.max(other.max))
    }

    /// Expand by amount on all sides
    #[inline]
    pub fn expand(self, amount: f32) -> Self {
        Self::new(self.min - Vec2::splat(amount), self.max + Vec2::splat(amount))
    }

    /// Expand by different amounts on each side
    #[inline]
    pub fn expand_asymmetric(self, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self::new(
            Vec2::new(self.min.x - left, self.min.y - top),
            Vec2::new(self.max.x + right, self.max.y + bottom),
        )
    }

    /// Translate rectangle
    #[inline]
    pub fn translate(self, offset: Vec2) -> Self {
        Self::new(self.min + offset, self.max + offset)
    }

    /// Scale rectangle around center
    #[inline]
    pub fn scale(self, factor: f32) -> Self {
        let center = self.center();
        let half_size = self.size() * 0.5 * factor;
        Self::from_center_half_size(center, half_size)
    }

    /// Scale rectangle around a point
    #[inline]
    pub fn scale_around(self, factor: f32, pivot: Vec2) -> Self {
        Self::new(
            pivot + (self.min - pivot) * factor,
            pivot + (self.max - pivot) * factor,
        )
    }

    /// Floor coordinates
    #[inline]
    pub fn floor(self) -> Self {
        Self::new(self.min.floor(), self.max.floor())
    }

    /// Ceil coordinates
    #[inline]
    pub fn ceil(self) -> Self {
        Self::new(self.min.ceil(), self.max.ceil())
    }

    /// Round coordinates
    #[inline]
    pub fn round(self) -> Self {
        Self::new(self.min.round(), self.max.round())
    }

    /// Clamp rectangle to another
    #[inline]
    pub fn clamp(self, bounds: Self) -> Self {
        Self::new(
            self.min.max(bounds.min).min(bounds.max),
            self.max.max(bounds.min).min(bounds.max),
        )
    }

    /// Intersection with another rectangle
    #[inline]
    pub fn intersect(self, other: Self) -> Self {
        Self::new(
            self.min.max(other.min),
            self.max.min(other.max),
        )
    }

    /// Union with another rectangle
    #[inline]
    pub fn union(self, other: Self) -> Self {
        Self::new(
            self.min.min(other.min),
            self.max.max(other.max),
        )
    }

    /// Split horizontally at x coordinate
    #[inline]
    pub fn split_left(self, x: f32) -> (Self, Self) {
        let left = Self::new(self.min, Vec2::new(x, self.max.y));
        let right = Self::new(Vec2::new(x, self.min.y), self.max);
        (left, right)
    }

    /// Split vertically at y coordinate
    #[inline]
    pub fn split_top(self, y: f32) -> (Self, Self) {
        let top = Self::new(self.min, Vec2::new(self.max.x, y));
        let bottom = Self::new(Vec2::new(self.min.x, y), self.max);
        (top, bottom)
    }

    /// Get as array of 4 floats [x1, y1, x2, y2]
    #[inline]
    pub fn to_array(self) -> [f32; 4] {
        [self.min.x, self.min.y, self.max.x, self.max.y]
    }
}

/// Quaternion type (equivalent to ImQuat)
pub type Quat = GlamQuat;

/// 4x4 Matrix type (equivalent to ImMatrix44)
pub type Mat4 = GlamMat4;

// Note: Methods like IDENTITY, from_euler(), orthographic_rh(), perspective_rh(),
// look_at_rh(), from_translation(), from_quat(), from_scale() are available
// directly from glam's Quat and Mat4 types. Use them as:
// - Quat::IDENTITY, Mat4::IDENTITY
// - Quat::from_euler(glam::EulerRot::XYZ, x, y, z)
// - Mat4::orthographic_rh(left, right, bottom, top, near, far)
// - Mat4::perspective_rh(fovy, aspect, near, far)
// - Mat4::look_at_rh(eye, target, up)
// - Mat4::from_translation(translation)
// - Mat4::from_quat(quat)
// - Mat4::from_scale(scale)

/// 3D vector type (for internal 3D math)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }

    #[inline]
    pub const fn one() -> Self {
        Self { x: 1.0, y: 1.0, z: 1.0 }
    }

    #[inline]
    pub const fn splat(value: f32) -> Self {
        Self { x: value, y: value, z: value }
    }
}

impl From<GlamVec3> for Vec3 {
    #[inline]
    fn from(v: GlamVec3) -> Self {
        Self::new(v.x, v.y, v.z)
    }
}

impl From<Vec3> for GlamVec3 {
    #[inline]
    fn from(v: Vec3) -> Self {
        GlamVec3::new(v.x, v.y, v.z)
    }
}

impl From<(f32, f32, f32)> for Vec3 {
    #[inline]
    fn from(t: (f32, f32, f32)) -> Self {
        Self::new(t.0, t.1, t.2)
    }
}

impl From<[f32; 3]> for Vec3 {
    #[inline]
    fn from(arr: [f32; 3]) -> Self {
        Self::new(arr[0], arr[1], arr[2])
    }
}

// Re-export glam types for convenience (already imported at top)
// pub use glam::{Affine3A, Affine2, Mat2, Mat3, Vec2 as GlamVec2, Vec3 as GlamVec3, Vec4 as GlamVec4, Quat as GlamQuat, Mat4 as GlamMat4};

/// Linear interpolation for f32
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Clamp value
#[inline]
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

/// Smooth step
#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smoother step
#[inline]
pub fn smootherstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}