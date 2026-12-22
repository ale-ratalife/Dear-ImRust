//! Hash utilities

/// Simple hash function for strings
pub fn hash_str(s: &str) -> u32 {
    let mut hash = 0u32;
    for byte in s.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    hash
}

/// Hash function for bytes
pub fn hash_bytes(data: &[u8]) -> u32 {
    let mut hash = 0u32;
    for &byte in data {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    hash
}

/// Combine two hashes
pub fn hash_combine(a: u32, b: u32) -> u32 {
    a.wrapping_mul(31).wrapping_add(b)
}

/// Hash a pointer
pub fn hash_ptr<T>(ptr: *const T) -> u32 {
    ptr as usize as u32
}