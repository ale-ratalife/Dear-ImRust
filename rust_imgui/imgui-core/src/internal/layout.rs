//! Layout operations

use crate::math::{Vec2, Rect};

/// Layout item
#[derive(Debug, Clone, Default)]
pub struct LayoutItem {
    pub rect: Rect,
    pub size: Vec2,
    pub flags: u32,
}

/// Layout manager
#[derive(Debug, Clone, Default)]
pub struct LayoutManager {
    pub items: Vec<LayoutItem>,
    pub current_pos: Vec2,
    pub line_height: f32,
    pub indent: f32,
}

impl LayoutManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_item(&mut self, size: Vec2) -> Rect {
        let rect = Rect::new(
            self.current_pos.x + self.indent,
            self.current_pos.y,
            self.current_pos.x + self.indent + size.x,
            self.current_pos.y + size.y,
        );
        self.current_pos.y += size.y;
        self.line_height = self.line_height.max(size.y);
        self.items.push(LayoutItem { rect, size, flags: 0 });
        rect
    }

    pub fn same_line(&mut self, offset_from_start_x: f32, spacing: f32) {
        self.current_pos.x = self.indent + offset_from_start_x;
        self.current_pos.y -= self.line_height + spacing;
        self.line_height = 0.0;
    }

    pub fn new_line(&mut self) {
        self.current_pos.x = self.indent;
        self.current_pos.y += self.line_height;
        self.line_height = 0.0;
    }

    pub fn indent(&mut self, width: f32) {
        self.indent += width;
    }

    pub fn unindent(&mut self, width: f32) {
        self.indent = (self.indent - width).max(0.0);
    }
}