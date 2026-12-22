//! Font glyph structure

use crate::math::Vec2;

/// Font glyph (equivalent to ImFontGlyph)
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FontGlyph {
    /// Unicode code point
    pub codepoint: u32,
    /// Advance X
    pub advance_x: f32,
    /// X0 (left)
    pub x0: f32,
    /// Y0 (top)
    pub y0: f32,
    /// X1 (right)
    pub x1: f32,
    /// Y1 (bottom)
    pub y1: f32,
    /// U0
    pub u0: f32,
    /// V0
    pub v0: f32,
    /// U1
    pub u1: f32,
    /// V1
    pub v1: f32,
    /// Visible
    pub visible: bool,
    /// Colored
    pub colored: bool,
}

impl FontGlyph {
    /// Create a new glyph
    pub fn new(codepoint: u32) -> Self {
        Self {
            codepoint,
            ..Default::default()
        }
    }

    /// Get width
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    /// Get height
    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    /// Get UV rect
    pub fn uv_rect(&self) -> (Vec2, Vec2) {
        (Vec2::new(self.u0, self.v0), Vec2::new(self.u1, self.v1))
    }

    /// Get screen rect
    pub fn screen_rect(&self) -> (Vec2, Vec2) {
        (Vec2::new(self.x0, self.y0), Vec2::new(self.x1, self.y1))
    }
}

/// Font glyph ranges builder
pub struct FontGlyphRangesBuilder {
    ranges: Vec<u32>,
}

impl FontGlyphRangesBuilder {
    pub fn new() -> Self {
        Self { ranges: Vec::new() }
    }

    pub fn add_range(&mut self, begin: u32, end: u32) {
        self.ranges.push(begin);
        self.ranges.push(end);
    }

    pub fn add_text(&mut self, text: &str) {
        for ch in text.chars() {
            let code = ch as u32;
            if code < 0x10000 {
                self.ranges.push(code);
                self.ranges.push(code);
            }
        }
    }

    pub fn build(&self) -> Vec<u16> {
        // Simplified: just return basic ranges
        vec![0x0020, 0x00FF, 0]
    }
}

impl Default for FontGlyphRangesBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Default glyph ranges
pub fn get_glyph_ranges_default() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0,
    ];
    RANGES
}

/// Korean glyph ranges
pub fn get_glyph_ranges_korean() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x3131, 0x3163, // Korean Jamo
        0xAC00, 0xD7A3, // Korean Syllables
        0,
    ];
    RANGES
}

/// Chinese Simplified glyph ranges
pub fn get_glyph_ranges_chinese_simplified() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x3000, 0x30FF, // CJK Symbols and Punctuation, Hiragana, Katakana
        0x4E00, 0x9FFF, // CJK Unified Ideographs
        0,
    ];
    RANGES
}

/// Chinese Full glyph ranges
pub fn get_glyph_ranges_chinese_full() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x3000, 0x30FF, // CJK Symbols and Punctuation, Hiragana, Katakana
        0x4E00, 0x9FFF, // CJK Unified Ideographs
        0xF900, 0xFAFF, // CJK Compatibility Ideographs
        0x20000, 0x2A6DF, // CJK Unified Ideographs Extension B
        0,
    ];
    RANGES
}

/// Japanese glyph ranges
pub fn get_glyph_ranges_japanese() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x3000, 0x30FF, // CJK Symbols and Punctuation, Hiragana, Katakana
        0x4E00, 0x9FFF, // CJK Unified Ideographs
        0xF900, 0xFAFF, // CJK Compatibility Ideographs
        0,
    ];
    RANGES
}

/// Cyrillic glyph ranges
pub fn get_glyph_ranges_cyrillic() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x0400, 0x052F, // Cyrillic + Cyrillic Supplement
        0x2DE0, 0x2DFF, // Cyrillic Extended-A
        0xA640, 0xA69F, // Cyrillic Extended-B
        0,
    ];
    RANGES
}

/// Thai glyph ranges
pub fn get_glyph_ranges_thai() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x0E00, 0x0E7F, // Thai
        0,
    ];
    RANGES
}

/// Vietnamese glyph ranges
pub fn get_glyph_ranges_vietnamese() -> &'static [u16] {
    static RANGES: &[u16] = &[
        0x0020, 0x00FF, // Basic Latin + Latin Supplement
        0x0100, 0x017F, // Latin Extended-A
        0x0180, 0x024F, // Latin Extended-B
        0x1EA0, 0x1EFF, // Latin Extended Additional
        0,
    ];
    RANGES
}