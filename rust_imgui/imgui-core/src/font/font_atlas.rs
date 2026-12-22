//! Font atlas - Texture atlas for font glyphs

use std::collections::HashMap;
use crate::math::{Vec2, Vec4, Rect};
use crate::font::{Font, FontConfig, FontConfigData, font_glyph::{FontGlyph, FontGlyphRangesBuilder, get_glyph_ranges_default}};
use crate::drawing::DrawListSharedData;

/// Font atlas flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct FontAtlasFlags: u32 {
        const NONE = 0;
        const NO_POWER_OF_TWO_HEIGHT = 1 << 0;
        const NO_MOUSE_CURSOR_CHANGE = 1 << 1;
        const NO_BAKED_FONT = 1 << 2;
    }
}

/// Custom rectangle for atlas
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontAtlasCustomRect {
    pub id: u32,
    pub width: u16,
    pub height: u16,
    pub x: u16,
    pub y: u16,
    pub glyph_id: u32,
    pub glyph_advance_x: f32,
    pub glyph_offset: Vec2,
    pub font: *mut Font,
}

impl FontAtlasCustomRect {
    pub fn new() -> Self {
        Self {
            id: 0,
            width: 0,
            height: 0,
            x: 0,
            y: 0,
            glyph_id: 0,
            glyph_advance_x: 0.0,
            glyph_offset: Vec2::zero(),
            font: std::ptr::null_mut(),
        }
    }

    pub fn is_packed(&self) -> bool {
        self.x != 0xFFFF && self.y != 0xFFFF
    }
}

impl Default for FontAtlasCustomRect {
    fn default() -> Self {
        Self::new()
    }
}

/// Font atlas
#[derive(Debug, Clone)]
pub struct FontAtlas {
    /// Flags
    pub flags: FontAtlasFlags,
    /// Locked
    pub locked: bool,
    /// Tex ID
    pub tex_id: usize,
    /// Tex desired width
    pub tex_desired_width: i32,
    /// Tex glyph padding
    pub tex_glyph_padding: i32,
    /// Tex uv scale
    pub tex_uv_scale: Vec2,
    /// Tex uv white pixel
    pub tex_uv_white_pixel: Vec2,
    /// Tex pixels RGBA32
    pub tex_pixels_rgba32: Option<Vec<u32>>,
    /// Tex pixels alpha8
    pub tex_pixels_alpha8: Option<Vec<u8>>,
    /// Tex width
    pub tex_width: i32,
    /// Tex height
    pub tex_height: i32,
    /// Fonts
    pub fonts: Vec<Font>,
    /// Custom rects
    pub custom_rects: Vec<FontAtlasCustomRect>,
    /// Config data
    pub config_data: Vec<FontConfigData>,
    /// Font config count
    pub font_config_count: usize,
    /// Packed ID
    pub packed_id: u32,
    /// Packed rects (using local Rect type)
    pub packed_rects: Vec<Rect>,
    /// Glyph ranges
    pub glyph_ranges: Vec<u16>,
    /// Mouse cursors
    pub mouse_cursors: [Option<FontAtlasCustomRect>; 9], // MouseCursor::Count
}

impl FontAtlas {
    /// Create a new font atlas
    pub fn new() -> Self {
        let mut atlas = Self {
            flags: FontAtlasFlags::NONE,
            locked: false,
            tex_id: 0,
            tex_desired_width: 0,
            tex_glyph_padding: 1,
            tex_uv_scale: Vec2::zero(),
            tex_uv_white_pixel: Vec2::zero(),
            tex_pixels_rgba32: None,
            tex_pixels_alpha8: None,
            tex_width: 0,
            tex_height: 0,
            fonts: Vec::new(),
            custom_rects: Vec::new(),
            config_data: Vec::new(),
            font_config_count: 0,
            packed_id: 0,
            packed_rects: Vec::new(),
            glyph_ranges: get_glyph_ranges_default().to_vec(),
            mouse_cursors: [None; 9],
        };
        atlas
    }

    /// Add default font
    pub fn add_font_default(&mut self) -> &mut Font {
        let mut config = FontConfig::default();
        config.size_pixels = 13.0;
        config.oversample_h = 3;
        config.oversample_v = 1;
        config.pixel_snap_h = true;
        config.glyph_range = get_glyph_ranges_default().as_ptr();
        config.glyph_range_count = get_glyph_ranges_default().len();

        // Use a minimal built-in font data (1x1 pixel placeholder)
        // In a real implementation, this would be actual TTF font data
        static DEFAULT_FONT_DATA: &[u8] = &[];

        self.add_font_from_memory_ttf(
            DEFAULT_FONT_DATA,
            config.size_pixels,
            &config,
            config.glyph_range,
        )
    }

    /// Add font from TTF file
    pub fn add_font_from_file_ttf(&mut self, filename: &str, size_pixels: f32, config: &FontConfig, glyph_ranges: &[u16]) -> &mut Font {
        // Would load from file
        self.add_font_default()
    }

    /// Add font from memory TTF
    pub fn add_font_from_memory_ttf(&mut self, ttf_data: &[u8], size_pixels: f32, config: &FontConfig, glyph_ranges: &[u16]) -> &mut Font {
        // For now, create a basic font with minimal glyphs
        let mut font = Font::new(size_pixels);
        font.container_atlas = Some(self as *mut FontAtlas);
        font.config_data.push(FontConfigData {
            config: config.clone(),
            font: &mut font as *mut Font,
            ttf_data: ttf_data.to_vec(),
            ttf_data_owned: false,
            font_data: std::ptr::null_mut(),
            font_data_size: 0,
            font_data_owned: false,
            dst_font: &mut font as *mut Font,
        });
        font.config_data_count = 1;

        // Build basic ASCII glyphs
        self.build_font(&mut font, glyph_ranges);

        self.fonts.push(font);
        self.fonts.last_mut().unwrap()
    }

    /// Add font from memory compressed
    pub fn add_font_from_memory_compressed_ttf(&mut self, compressed_data: &[u8], size_pixels: f32, config: &FontConfig, glyph_ranges: &[u16]) -> &mut Font {
        // Would decompress first
        self.add_font_default()
    }

    /// Add font from memory compressed base85
    pub fn add_font_from_memory_compressed_base85_ttf(&mut self, compressed_base85: &str, size_pixels: f32, config: &FontConfig, glyph_ranges: &[u16]) -> &mut Font {
        // Would decode base85 then decompress
        self.add_font_default()
    }

    /// Build font glyphs
    fn build_font(&self, font: &mut Font, glyph_ranges: &[u16]) {
        // Build basic ASCII glyphs for now
        for code in 0x20..0x7F {
            let ch = char::from_u32(code).unwrap_or('?');
            let glyph = FontGlyph {
                codepoint: code,
                advance_x: font.font_size * 0.5,
                x0: 0.0,
                y0: 0.0,
                x1: font.font_size * 0.5,
                y1: font.font_size,
                u0: 0.0,
                v0: 0.0,
                u1: 1.0,
                v1: 1.0,
                visible: true,
                colored: false,
            };
            let idx = font.glyphs.len() as u16;
            font.glyphs.push(glyph);
            if code < 0x10000 {
                font.glyph_map[code as usize] = idx;
            }
        }

        // Space
        let space_glyph = FontGlyph {
            codepoint: 0x20,
            advance_x: font.font_size * 0.3,
            x0: 0.0,
            y0: 0.0,
            x1: 0.0,
            y1: 0.0,
            u0: 0.0,
            v0: 0.0,
            u1: 0.0,
            v1: 0.0,
            visible: false,
            colored: false,
        };
        let space_idx = font.glyphs.len() as u16;
        font.glyphs.push(space_glyph);
        font.glyph_map[0x20] = space_idx;

        font.fallback_glyph = font.glyphs.first().cloned();
        font.fallback_advance_x = font.font_size * 0.5;
        font.ellipsis_glyph = font.glyphs.get(1).cloned(); // Use second glyph as ellipsis
        font.ellipsis_width = font.font_size * 1.5;
        font.ellipsis_char_step = font.font_size * 0.5;
    }

    /// Build atlas texture
    pub fn build(&mut self) -> bool {
        if self.locked {
            return false;
        }
        self.locked = true;

        // Calculate total size needed
        let mut total_width = 0;
        let mut total_height = 0;
        let mut max_height = 0;

        for font in &self.fonts {
            for glyph in &font.glyphs {
                if glyph.visible {
                    let w = (glyph.x1 - glyph.x0).ceil() as i32 + self.tex_glyph_padding * 2;
                    let h = (glyph.y1 - glyph.y0).ceil() as i32 + self.tex_glyph_padding * 2;
                    total_width += w;
                    max_height = max_height.max(h);
                }
            }
        }

        // Simple layout: single row
        self.tex_width = total_width.max(512);
        self.tex_height = max_height.max(512);

        // Make power of two if needed
        if !self.flags.contains(FontAtlasFlags::NO_POWER_OF_TWO_HEIGHT) {
            self.tex_width = self.tex_width.next_power_of_two();
            self.tex_height = self.tex_height.next_power_of_two();
        }

        // Allocate texture
        self.tex_pixels_rgba32 = Some(vec![0; (self.tex_width * self.tex_height) as usize]);
        self.tex_pixels_alpha8 = Some(vec![0; (self.tex_width * self.tex_height) as usize]);

        // Pack glyphs
        let mut x = 0;
        let mut y = 0;
        for font in &mut self.fonts {
            for glyph in &mut font.glyphs {
                if glyph.visible {
                    let w = (glyph.x1 - glyph.x0).ceil() as i32;
                    let h = (glyph.y1 - glyph.y0).ceil() as i32;

                    if x + w + self.tex_glyph_padding * 2 > self.tex_width {
                        x = 0;
                        y += max_height;
                        max_height = 0;
                    }

                    glyph.u0 = (x + self.tex_glyph_padding) as f32 / self.tex_width as f32;
                    glyph.v0 = (y + self.tex_glyph_padding) as f32 / self.tex_height as f32;
                    glyph.u1 = (x + self.tex_glyph_padding + w) as f32 / self.tex_width as f32;
                    glyph.v1 = (y + self.tex_glyph_padding + h) as f32 / self.tex_height as f32;

                    x += w + self.tex_glyph_padding * 2;
                    max_height = max_height.max(h + self.tex_glyph_padding * 2);
                }
            }
        }

        // White pixel
        self.tex_uv_white_pixel = Vec2::new(
            (self.tex_width - 1) as f32 / self.tex_width as f32,
            (self.tex_height - 1) as f32 / self.tex_height as f32,
        );
        self.tex_uv_scale = Vec2::new(1.0 / self.tex_width as f32, 1.0 / self.tex_height as f32);

        // Fill white pixel
        if let Some(pixels) = &mut self.tex_pixels_rgba32 {
            let idx = ((self.tex_height - 1) * self.tex_width + (self.tex_width - 1)) as usize;
            pixels[idx] = 0xFFFFFFFF;
        }
        if let Some(pixels) = &mut self.tex_pixels_alpha8 {
            let idx = ((self.tex_height - 1) * self.tex_width + (self.tex_width - 1)) as usize;
            pixels[idx] = 255;
        }

        true
    }

    /// Get texture data as RGBA32
    pub fn get_tex_data_as_rgba32(&self) -> Option<(&[u32], i32, i32)> {
        self.tex_pixels_rgba32.as_deref().map(|p| (p, self.tex_width, self.tex_height))
    }

    /// Get texture data as Alpha8
    pub fn get_tex_data_as_alpha8(&self) -> Option<(&[u8], i32, i32)> {
        self.tex_pixels_alpha8.as_deref().map(|p| (p, self.tex_width, self.tex_height))
    }

    /// Set tex ID
    pub fn set_tex_id(&mut self, id: usize) {
        self.tex_id = id;
    }

    /// Get tex ID
    pub fn get_tex_id(&self) -> usize {
        self.tex_id
    }

    /// Clear atlas
    pub fn clear(&mut self) {
        self.fonts.clear();
        self.custom_rects.clear();
        self.config_data.clear();
        self.tex_pixels_rgba32 = None;
        self.tex_pixels_alpha8 = None;
        self.tex_width = 0;
        self.tex_height = 0;
        self.locked = false;
    }

    /// Clear input data
    pub fn clear_input_data(&mut self) {
        for font in &mut self.fonts {
            font.config_data.clear();
        }
        self.config_data.clear();
    }

    /// Clear tex data
    pub fn clear_tex_data(&mut self) {
        self.tex_pixels_rgba32 = None;
        self.tex_pixels_alpha8 = None;
    }

    /// Get font count
    pub fn font_count(&self) -> usize {
        self.fonts.len()
    }

    /// Get font by index
    pub fn get_font(&self, index: usize) -> Option<&Font> {
        self.fonts.get(index)
    }

    /// Get font by index mutably
    pub fn get_font_mut(&mut self, index: usize) -> Option<&mut Font> {
        self.fonts.get_mut(index)
    }

    /// Add custom rect
    pub fn add_custom_rect(&mut self, width: u16, height: u16) -> u32 {
        let id = self.packed_id;
        self.packed_id += 1;
        self.custom_rects.push(FontAtlasCustomRect {
            id,
            width,
            height,
            x: 0xFFFF,
            y: 0xFFFF,
            glyph_id: 0,
            glyph_advance_x: 0.0,
            glyph_offset: Vec2::zero(),
            font: std::ptr::null_mut(),
        });
        id
    }

    /// Get custom rect by index
    pub fn get_custom_rect_by_index(&self, index: usize) -> Option<&FontAtlasCustomRect> {
        self.custom_rects.get(index)
    }

    /// Get custom rect by index mutably
    pub fn get_custom_rect_by_index_mut(&mut self, index: usize) -> Option<&mut FontAtlasCustomRect> {
        self.custom_rects.get_mut(index)
    }

    /// Get glyph ranges
    pub fn get_glyph_ranges(&self) -> &[u16] {
        &self.glyph_ranges
    }

    /// Set glyph ranges
    pub fn set_glyph_ranges(&mut self, ranges: &[u16]) {
        self.glyph_ranges = ranges.to_vec();
    }
}

impl Default for FontAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FontAtlas {
    fn drop(&mut self) {
        self.clear();
    }
}