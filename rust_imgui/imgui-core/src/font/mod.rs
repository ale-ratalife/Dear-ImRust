//! Font system - Font atlas, glyphs, and text rendering

pub mod font;
pub mod font_atlas;
pub mod font_config;
pub mod font_glyph;
pub mod font_builder;

pub use font::{Font, FontConfigData};
pub use font_atlas::{FontAtlas, FontAtlasFlags, FontAtlasCustomRect};
pub use font_config::{FontConfig, FontConfigFlags};
pub use font_glyph::{FontGlyph, FontGlyph as Glyph};
pub use font_builder::FontBuilder;