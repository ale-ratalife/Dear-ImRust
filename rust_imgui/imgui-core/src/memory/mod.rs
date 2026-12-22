//! Memory allocation utilities

use std::alloc::{Layout, alloc, dealloc};
use std::ptr::NonNull;

/// Memory allocation function type
pub type MemAllocFunc = fn(size: usize, user_data: *mut std::ffi::c_void) -> *mut std::ffi::c_void;

/// Memory free function type
pub type MemFreeFunc = fn(ptr: *mut std::ffi::c_void, size: usize, user_data: *mut std::ffi::c_void);

/// Memory allocation info
#[derive(Debug, Clone, Copy, Default)]
pub struct ImGuiMemAllocInfo {
    pub total_allocated: usize,
    pub total_freed: usize,
    pub current_allocated: usize,
    pub allocation_count: usize,
}

/// Default allocator
pub fn default_alloc(size: usize, _user_data: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = Layout::from_size_align(size, 16).unwrap();
    unsafe { alloc(layout) as *mut std::ffi::c_void }
}

/// Default free
pub fn default_free(ptr: *mut std::ffi::c_void, size: usize, _user_data: *mut std::ffi::c_void) {
    if ptr.is_null() || size == 0 {
        return;
    }
    let layout = Layout::from_size_align(size, 16).unwrap();
    unsafe { dealloc(ptr as *mut u8, layout) }
}

/// Aligned allocation
pub fn mem_alloc_aligned(size: usize, alignment: usize) -> *mut std::ffi::c_void {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { alloc(layout) as *mut std::ffi::c_void }
}

/// Aligned free
pub fn mem_free_aligned(ptr: *mut std::ffi::c_void, size: usize, alignment: usize) {
    if ptr.is_null() || size == 0 {
        return;
    }
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { dealloc(ptr as *mut u8, layout) }
}

/// Grow buffer capacity
pub fn grow_capacity<T>(current_cap: usize, needed: usize) -> usize {
    let mut new_cap = current_cap.max(1);
    while new_cap < needed {
        new_cap = if new_cap < 4096 { new_cap * 2 } else { new_cap + new_cap / 2 };
    }
    new_cap
}

/// Grow buffer capacity with exact size
pub fn grow_capacity_exact<T>(current_cap: usize, needed: usize) -> usize {
    if needed <= current_cap {
        return current_cap;
    }
    needed
}

/// Memory arena for fast allocations
pub struct MemArena {
    pub base: *mut u8,
    pub size: usize,
    pub used: usize,
    pub commit: usize,
    pub page_size: usize,
}

impl MemArena {
    pub fn new(page_size: usize) -> Self {
        Self {
            base: std::ptr::null_mut(),
            size: 0,
            used: 0,
            commit: 0,
            page_size,
        }
    }

    pub fn alloc(&mut self, size: usize, alignment: usize) -> *mut u8 {
        let align_mask = alignment - 1;
        let aligned_used = (self.used + align_mask) & !align_mask;
        if aligned_used + size > self.size {
            return std::ptr::null_mut();
        }
        let ptr = unsafe { self.base.add(aligned_used) };
        self.used = aligned_used + size;
        ptr
    }

    pub fn reset(&mut self) {
        self.used = 0;
    }

    pub fn get_used(&self) -> usize {
        self.used
    }

    pub fn get_remaining(&self) -> usize {
        self.size - self.used
    }
}

/// Pool allocator for fixed-size objects
pub struct PoolAllocator<T> {
    blocks: Vec<*mut T>,
    free_list: Vec<*mut T>,
    block_size: usize,
    object_size: usize,
}

impl<T> PoolAllocator<T> {
    pub fn new(block_size: usize) -> Self {
        let object_size = std::mem::size_of::<T>();
        Self {
            blocks: Vec::new(),
            free_list: Vec::new(),
            block_size,
            object_size,
        }
    }

    pub fn alloc(&mut self) -> *mut T {
        if let Some(ptr) = self.free_list.pop() {
            return ptr;
        }

        // Allocate new block
        let layout = Layout::from_size_align(self.block_size * self.object_size, std::mem::align_of::<T>()).unwrap();
        let block = unsafe { alloc(layout) as *mut T };
        self.blocks.push(block);

        // Add to free list (skip first for return)
        for i in 1..self.block_size {
            let ptr = unsafe { block.add(i) };
            self.free_list.push(ptr);
        }

        block
    }

    pub fn free(&mut self, ptr: *mut T) {
        self.free_list.push(ptr);
    }

    pub fn clear(&mut self) {
        for block in &self.blocks {
            let layout = Layout::from_size_align(self.block_size * self.object_size, std::mem::align_of::<T>()).unwrap();
            unsafe { dealloc(*block as *mut u8, layout) };
        }
        self.blocks.clear();
        self.free_list.clear();
    }
}

impl<T> Drop for PoolAllocator<T> {
    fn drop(&mut self) {
        self.clear();
    }
}