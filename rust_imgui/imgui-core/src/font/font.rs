//! Font - Main font structure

use crate::math::{Vec2, Rect};
use crate::font::font_glyph::FontGlyph;
use crate::font::font_atlas::FontAtlas;

/// Font structure (equivalent to ImFont)
#[derive(Debug, Clone)]
pub struct Font {
    /// Font size
    pub font_size: f32,
    /// Scale factor
    pub scale: f32,
    /// Display offset
    pub display_offset: Vec2,
    /// Fallback character
    pub fallback_char: char,
    /// Fallback glyph
    pub fallback_glyph: Option<FontGlyph>,
    /// Glyphs
    pub glyphs: Vec<FontGlyph>,
    /// Glyph map (character -> glyph index)
    pub glyph_map: Vec<u16>,
    /// Kerning pairs
    pub kerning_pairs: Vec<FontKerningPair>,
    /// Index advance X
    pub index_advance_x: Vec<f32>,
    /// Index lookup
    pub index_lookup: Vec<u16>,
    /// Font config
    pub config_data: Vec<FontConfigData>,
    /// Container atlas
    pub container_atlas: Option<*mut FontAtlas>,
    /// Config data count
    pub config_data_count: usize,
    /// Fallback advance X
    pub fallback_advance_x: f32,
    /// Font size for calculation
    pub font_size_for_calc: f32,
    /// Ellipsis character
    pub ellipsis_char: char,
    /// Ellipsis glyph
    pub ellipsis_glyph: Option<FontGlyph>,
    /// Ellipsis width
    pub ellipsis_width: f32,
    /// Ellipsis char step
    pub ellipsis_char_step: f32,
    /// Dirty flag
    pub dirty: bool,
}

/// Font kerning pair
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontKerningPair {
    pub key: u32, // (c1 << 16) | c2
    pub offset: f32,
}

/// Font config data (per font in atlas)
#[derive(Debug, Clone)]
pub struct FontConfigData {
    pub config: FontConfig,
    pub font: *mut Font,
    pub ttf_data: Vec<u8>,
    pub ttf_data_owned: bool,
    pub font_data: *mut std::ffi::c_void,
    pub font_data_size: usize,
    pub font_data_owned: bool,
    pub dst_font: *mut Font,
}

impl Default for FontConfigData {
    fn default() -> Self {
        Self {
            config: FontConfig::default(),
            font: std::ptr::null_mut(),
            ttf_data: Vec::new(),
            ttf_data_owned: false,
            font_data: std::ptr::null_mut(),
            font_data_size: 0,
            font_data_owned: false,
            dst_font: std::ptr::null_mut(),
        }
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

impl Font {
    /// Create a new font
    pub fn new(font_size: f32) -> Self {
        Self {
            font_size,
            scale: 1.0,
            display_offset: Vec2::zero(),
            fallback_char: '?',
            fallback_glyph: None,
            glyphs: Vec::new(),
            glyph_map: vec![0xFFFF; 65536], // BMP only for now
            kerning_pairs: Vec::new(),
            index_advance_x: Vec::new(),
            index_lookup: Vec::new(),
            config_data: Vec::new(),
            container_atlas: None,
            config_data_count: 0,
            fallback_advance_x: 0.0,
            font_size_for_calc: font_size,
            ellipsis_char: '…',
            ellipsis_glyph: None,
            ellipsis_width: 0.0,
            ellipsis_char_step: 0.0,
            dirty: false,
        }
    }

    /// Find glyph for character
    pub fn find_glyph(&self, c: char) -> Option<&FontGlyph> {
        let code = c as u32;
        if code < 0x10000 {
            let idx = self.glyph_map[code as usize];
            if idx != 0xFFFF {
                return self.glyphs.get(idx as usize);
            }
        }
        self.fallback_glyph.as_ref()
    }

    /// Find glyph without fallback
    pub fn find_glyph_no_fallback(&self, c: char) -> Option<&FontGlyph> {
        let code = c as u32;
        if code < 0x10000 {
            let idx = self.glyph_map[code as usize];
            if idx != 0xFFFF {
                return self.glyphs.get(idx as usize);
            }
        }
        None
    }

    /// Get glyph advance
    pub fn get_glyph_advance(&self, c: char) -> f32 {
        if let Some(glyph) = self.find_glyph(c) {
            glyph.advance_x * self.scale
        } else {
            self.fallback_advance_x * self.scale
        }
    }

    /// Get kerning
    pub fn get_kerning(&self, c1: char, c2: char) -> f32 {
        let key = ((c1 as u32) << 16) | (c2 as u32);
        for pair in &self.kerning_pairs {
            if pair.key == key {
                return pair.offset * self.scale;
            }
        }
        0.0
    }

    /// Calculate text size
    pub fn calc_text_size(&self, text: &str, wrap_width: f32) -> Vec2 {
        let mut size = Vec2::zero();
        let mut line_width = 0.0;
        let mut max_width = 0.0;
        let line_height = self.font_size * self.scale;

        for ch in text.chars() {
            if ch == '\n' {
                max_width = max_width.max(line_width);
                line_width = 0.0;
                size.y += line_height;
            } else {
                let advance = self.get_glyph_advance(ch);
                line_width += advance;
                if wrap_width > 0.0 && line_width > wrap_width {
                    max_width = max_width.max(line_width);
                    line_width = advance;
                    size.y += line_height;
                }
            }
        }
        max_width = max_width.max(line_width);
        size.x = max_width;
        if size.y == 0.0 {
            size.y = line_height;
        }
        size
    }

    /// Calculate word wrap position
    pub fn calc_word_wrap_position(&self, text: &str, wrap_width: f32) -> usize {
        let mut line_width = 0.0;
        let mut last_wrap_pos = 0;
        let mut char_index = 0;

        for ch in text.chars() {
            if ch == '\n' {
                line_width = 0.0;
                last_wrap_pos = char_index + 1;
            } else if ch.is_whitespace() {
                last_wrap_pos = char_index + 1;
            }

            let advance = self.get_glyph_advance(ch);
            line_width += advance;

            if line_width > wrap_width {
                return last_wrap_pos;
            }
            char_index += 1;
        }
        text.len()
    }

    /// Render text to draw list
    pub fn render_text(&self, draw_list: &mut crate::drawing::DrawList, pos: Vec2, col: crate::math::Vec4, text: &str, wrap_width: f32) {
        let scale = self.scale;
        let mut x = pos.x;
        let y = pos.y;

        for ch in text.chars() {
            if ch == '\n' {
                x = pos.x;
                continue;
            }
            if let Some(glyph) = self.find_glyph(ch) {
                let x1 = x + glyph.x0 * scale;
                let y1 = y + glyph.y0 * scale;
                let x2 = x + glyph.x1 * scale;
                let y2 = y + glyph.y1 * scale;
                let u1 = glyph.u0;
                let v1 = glyph.v0;
                let u2 = glyph.u1;
                let v2 = glyph.v1;

                draw_list.add_image_quad(
                    0, // texture_id would come from atlas
                    Vec2::new(x1, y1),
                    Vec2::new(x2, y1),
                    Vec2::new(x2, y2),
                    Vec2::new(x1, y2),
                    Vec2::new(u1, v1),
                    Vec2::new(u2, v1),
                    Vec2::new(u2, v2),
                    Vec2::new(u1, v2),
                    col,
                );
                x += glyph.advance_x * scale;
            }
        }
    }

    /// Check if font has glyph
    pub fn has_glyph(&self, c: char) -> bool {
        self.find_glyph_no_fallback(c).is_some()
    }

    /// Get ascent
    pub fn get_ascent(&self) -> f32 {
        self.font_size * self.scale
    }

    /// Get descent
    pub fn get_descent(&self) -> f32 {
        0.0
    }

    /// Get line height
    pub fn get_line_height(&self) -> f32 {
        self.font_size * self.scale
    }
}