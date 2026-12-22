//! Navigation management

use crate::math::Vec2;

/// Navigation direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavDir {
    None = -1,
    Left = 0,
    Right = 1,
    Up = 2,
    Down = 3,
}

/// Navigation manager
#[derive(Debug, Clone, Default)]
pub struct NavManager {
    pub dir: NavDir,
    pub dir_source: u32,
    pub dir_flags: u32,
    pub dir_move_flags: u32,
    pub dir_move_clip_dir: Vec2,
    pub focus_scope_id: u32,
    pub layer: u32,
    pub highlight_item: u32,
    pub highlight_item_under_nav: bool,
    pub next_focus_item: u32,
    pub move_flags: u32,
    pub move_dir: NavDir,
    pub move_clip_dir: Vec2,
    pub move_result: NavMoveResult,
}

/// Navigation move result
#[derive(Debug, Clone, Default)]
pub struct NavMoveResult {
    pub select: bool,
    pub focus: bool,
    pub r#move: bool,
    pub set_scroll: bool,
    pub activate: bool,
    pub activate_allow_overlap: bool,
    pub activate_clear_hover: bool,
}