//! Docking internal operations

use crate::core::config::DockNodeFlags;
use crate::core::DockNode;

/// Docking manager
#[derive(Debug, Clone, Default)]
pub struct DockingManager {
    pub nodes: Vec<DockNode>,
    pub next_node_id: u32,
}

impl DockingManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: DockNode) -> u32 {
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.nodes.push(node);
        id
    }

    pub fn find_node(&self, id: u32) -> Option<&DockNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn find_node_mut(&mut self, id: u32) -> Option<&mut DockNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    pub fn remove_node(&mut self, id: u32) -> Option<DockNode> {
        if let Some(idx) = self.nodes.iter().position(|n| n.id == id) {
            Some(self.nodes.remove(idx))
        } else {
            None
        }
    }
}