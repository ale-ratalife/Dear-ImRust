//! ID stack management

use std::collections::HashMap;

/// ID stack for managing nested scopes
#[derive(Debug, Clone, Default)]
pub struct IdStack {
    stack: Vec<u32>,
    hash_map: HashMap<u32, u32>,
}

impl IdStack {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            hash_map: HashMap::new(),
        }
    }

    pub fn push(&mut self, id: u32) {
        self.stack.push(id);
    }

    pub fn pop(&mut self) -> Option<u32> {
        self.stack.pop()
    }

    pub fn current(&self) -> Option<u32> {
        self.stack.last().copied()
    }

    pub fn get_id(&self, str_id: &str) -> u32 {
        let mut hash = 0u32;
        for byte in str_id.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
        }
        hash
    }

    pub fn clear(&mut self) {
        self.stack.clear();
        self.hash_map.clear();
    }

    pub fn len(&self) -> usize {
        self.stack.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }
}

/// Unique ID type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(pub u32);

impl Id {
    pub const INVALID: Id = Id(0);

    pub fn new(value: u32) -> Self {
        Id(value)
    }

    pub fn from_str(s: &str) -> Self {
        let mut hash = 0u32;
        for byte in s.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
        }
        Id(hash)
    }
}

impl Default for Id {
    fn default() -> Self {
        Id::INVALID
    }
}

impl From<u32> for Id {
    fn from(value: u32) -> Self {
        Id(value)
    }
}

impl From<Id> for u32 {
    fn from(id: Id) -> u32 {
        id.0
    }
}