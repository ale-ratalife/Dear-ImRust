//! Font builder for easy font loading

use crate::font::{FontAtlas, FontConfig, font_glyph::{
    get_glyph_ranges_default,
    get_glyph_ranges_korean,
    get_glyph_ranges_chinese_simplified,
    get_glyph_ranges_chinese_full,
    get_glyph_ranges_japanese,
    get_glyph_ranges_cyrillic,
    get_glyph_ranges_thai,
    get_glyph_ranges_vietnamese,
}};
use crate::math::Vec2;

/// Font builder for configuring font loading
pub struct FontBuilder<'a> {
    atlas: &'a mut FontAtlas,
    config: FontConfig,
    data: Vec<u8>,
    data_owned: bool,
}

impl<'a> FontBuilder<'a> {
    /// Create a new font builder
    pub fn new(atlas: &'a mut FontAtlas) -> Self {
        Self {
            atlas,
            config: FontConfig::default(),
            data: Vec::new(),
            data_owned: false,
        }
    }

    /// Set font data from bytes
    pub fn data(mut self, data: &[u8]) -> Self {
        self.data = data.to_vec();
        self.data_owned = false;
        self
    }

    /// Set font data (takes ownership)
    pub fn data_owned(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self.data_owned = true;
        self
    }

    /// Set font size in pixels
    pub fn size_pixels(mut self, size: f32) -> Self {
        self.config.size_pixels = size;
        self
    }

    /// Set font index (for TTC files)
    pub fn font_no(mut self, index: i32) -> Self {
        self.config.font_no = index;
        self
    }

    /// Set oversampling horizontal
    pub fn oversample_h(mut self, value: i32) -> Self {
        self.config.oversample_h = value;
        self
    }

    /// Set oversampling vertical
    pub fn oversample_v(mut self, value: i32) -> Self {
        self.config.oversample_v = value;
        self
    }

    /// Enable pixel snap horizontal
    pub fn pixel_snap_h(mut self, enabled: bool) -> Self {
        self.config.pixel_snap_h = enabled;
        self
    }

    /// Set glyph offset
    pub fn glyph_offset(mut self, offset: Vec2) -> Self {
        self.config.glyph_offset = offset;
        self
    }

    /// Set glyph extra spacing
    pub fn glyph_extra_spacing(mut self, spacing: Vec2) -> Self {
        self.config.glyph_extra_spacing = spacing;
        self
    }

    /// Set glyph min advance X
    pub fn glyph_min_advance_x(mut self, value: f32) -> Self {
        self.config.glyph_min_advance_x = value;
        self
    }

    /// Set glyph max advance X
    pub fn glyph_max_advance_x(mut self, value: f32) -> Self {
        self.config.glyph_max_advance_x = value;
        self
    }

    /// Set merge mode
    pub fn merge_mode(mut self, enabled: bool) -> Self {
        self.config.merge_mode = enabled;
        self
    }

    /// Set glyph range
    pub fn glyph_range(mut self, range: &'a [u16]) -> Self {
        self.config.glyph_range = range.as_ptr();
        self.config.glyph_range_count = range.len();
        self
    }

    /// Set default glyph range (Basic Latin)
    pub fn glyph_range_default(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_default())
    }

    /// Set Korean glyph range
    pub fn glyph_range_korean(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_korean())
    }

    /// Set Chinese Simplified glyph range
    pub fn glyph_range_chinese_simplified(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_chinese_simplified())
    }

    /// Set Chinese Full glyph range
    pub fn glyph_range_chinese_full(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_chinese_full())
    }

    /// Set Japanese glyph range
    pub fn glyph_range_japanese(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_japanese())
    }

    /// Set Cyrillic glyph range
    pub fn glyph_range_cyrillic(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_cyrillic())
    }

    /// Set Thai glyph range
    pub fn glyph_range_thai(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_thai())
    }

    /// Set Vietnamese glyph range
    pub fn glyph_range_vietnamese(mut self) -> Self {
        self.glyph_range(get_glyph_ranges_vietnamese())
    }

    /// Build and add font to atlas
    pub fn build(self) -> &'a mut crate::font::Font {
        if self.data.is_empty() {
            return self.atlas.add_font_default();
        }

        let config = self.config.clone();
        self.atlas.add_font_from_memory_ttf(&self.data, config.size_pixels, &config, unsafe {
            std::slice::from_raw_parts(config.glyph_range, config.glyph_range_count)
        })
    }
}