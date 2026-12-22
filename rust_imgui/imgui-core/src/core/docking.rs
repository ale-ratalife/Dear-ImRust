//! Docking support

use crate::math::{Vec2, Rect};
use crate::core::config::{DockNodeFlags, DockNodeState};

/// Dock context
#[derive(Debug, Clone, Default)]
pub struct DockContext {
    pub nodes: Vec<DockNode>,
    pub node_windows: Vec<u32>,
    pub requests: Vec<DockRequest>,
    pub last_frame_active: i32,
}

/// Dock node
#[derive(Debug, Clone, Default)]
pub struct DockNode {
    pub id: u32,
    pub parent: u32,
    pub children: [u32; 2],
    pub pos: Vec2,
    pub size: Vec2,
    pub size_ref: Vec2,
    pub rect: Rect,
    pub authority_for_pos: Rect,
    pub authority_for_size: Rect,
    pub authority_for_viewport: Rect,
    pub flags: DockNodeFlags,
    pub state: DockNodeState,
    pub tab_bar: u32,
    pub window: u32,
    pub windows: Vec<u32>,
    pub active_window: u32,
    pub visible_window: u32,
    pub central_node: u32,
    pub only_node_with_windows: u32,
    pub last_frame_active: i32,
    pub last_frame_focused: i32,
    pub last_frame_alive: i32,
}

/// Dock request
#[derive(Debug, Clone, Default)]
pub struct DockRequest {
    pub dock_id: u32,
    pub window: u32,
    pub node: u32,
    pub dock_node_flags: DockNodeFlags,
    pub cond: u32,
}