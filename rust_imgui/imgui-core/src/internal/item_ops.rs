//! Item operations

use crate::math::Rect;
use crate::core::config::ItemFlags;

/// Item data
#[derive(Debug, Clone, Default)]
pub struct ItemData {
    pub id: u32,
    pub flags: ItemFlags,
    pub rect: Rect,
    pub nav_rect: Rect,
    pub display_rect: Rect,
    pub status_flags: ItemFlags,
}

/// Item manager
#[derive(Debug, Clone, Default)]
pub struct ItemManager {
    pub last_item_data: ItemData,
    pub next_item_flags: ItemFlags,
    pub next_item_open: Option<bool>,
    pub next_item_width: f32,
    pub next_item_data: Option<ItemData>,
}

impl ItemManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_last_item_data(&mut self, data: ItemData) {
        self.last_item_data = data;
    }

    pub fn get_last_item_data(&self) -> &ItemData {
        &self.last_item_data
    }
}