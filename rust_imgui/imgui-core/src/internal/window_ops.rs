//! Window operations

use crate::core::config::WindowFlags;

/// Window operation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowOp {
    None = 0,
    Focus = 1,
    Move = 2,
    Resize = 3,
    Close = 4,
    Collapse = 5,
}

/// Window manager
#[derive(Debug, Clone, Default)]
pub struct WindowManager {
    pub windows: Vec<super::super::core::Window>,
    pub focused_window: Option<u32>,
    pub hovered_window: Option<u32>,
    pub moving_window: Option<u32>,
    pub resizing_window: Option<u32>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find_window_by_name(&self, name: &str) -> Option<&super::super::core::Window> {
        self.windows.iter().find(|w| w.name == name)
    }

    pub fn find_window_by_id(&self, id: u32) -> Option<&super::super::core::Window> {
        self.windows.iter().find(|w| w.id == id)
    }
}