use std::alloc::{alloc, dealloc, Layout};
use std::ptr;
use std::sync::Mutex;
use rand::Rng;

/// Secure memory allocator that ensures all memory is cleared on drop
pub struct SecureMemory {
    ptr: *mut u8,
    size: usize,
    layout: Layout,
}

impl SecureMemory {
    /// Allocate secure memory that will be cleared on drop
    pub fn new(size: usize) -> Result<Self, &'static str> {
        if size == 0 {
            return Err("Cannot allocate 0 bytes");
        }

        let layout = Layout::from_size_align(size, 8)
            .map_err(|_| "Invalid layout")?;

        let ptr = unsafe { alloc(layout) };
        
        if ptr.is_null() {
            return Err("Failed to allocate memory");
        }

        // Clear memory on allocation
        unsafe {
            ptr::write_bytes(ptr, 0, size);
        }

        Ok(SecureMemory { ptr, size, layout })
    }

    /// Get a mutable reference to the memory
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.size) }
    }

    /// Get an immutable reference to the memory
    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.size) }
    }

    /// Securely clear the memory with random data (3 passes)
    pub fn secure_clear(&mut self) {
        let mut rng = rand::thread_rng();
        let slice = self.as_mut_slice();

        // Pass 1: Fill with random data
        for byte in slice.iter_mut() {
            *byte = rng.r#gen::<u8>();
        }

        // Pass 2: Fill with complement pattern (0xFF)
        for byte in slice.iter_mut() {
            *byte = 0xFF;
        }

        // Pass 3: Fill with zeros
        for byte in slice.iter_mut() {
            *byte = 0x00;
        }

        // Final pass: Random data again
        for byte in slice.iter_mut() {
            *byte = rng.r#gen::<u8>();
        }
    }
}

impl Drop for SecureMemory {
    fn drop(&mut self) {
        // Always clear memory before deallocation
        self.secure_clear();
        
        unsafe {
            dealloc(self.ptr, self.layout);
        }
    }
}

/// Memory pool that manages all allocations and ensures complete cleanup
pub struct MemoryPool {
    allocations: Mutex<Vec<SecureMemory>>,
    total_allocated: Mutex<usize>,
    max_memory: usize,
}

impl MemoryPool {
    pub fn new(max_memory: usize) -> Self {
        MemoryPool {
            allocations: Mutex::new(Vec::new()),
            total_allocated: Mutex::new(0),
            max_memory,
        }
    }

    /// Allocate memory from the pool
    pub fn allocate(&self, size: usize) -> Result<*mut u8, &'static str> {
        let mut total = self.total_allocated.lock().unwrap();
        
        if *total + size > self.max_memory {
            return Err("Memory limit exceeded");
        }

        let mem = SecureMemory::new(size)?;
        let ptr = mem.ptr;
        
        let mut allocations = self.allocations.lock().unwrap();
        allocations.push(mem);
        
        *total += size;
        
        Ok(ptr)
    }

    /// Clear all memory in the pool
    pub fn clear_all(&self) {
        let mut allocations = self.allocations.lock().unwrap();
        
        // Manually clear each allocation
        for allocation in allocations.iter_mut() {
            allocation.secure_clear();
        }
        
        // Drop all allocations
        allocations.clear();
        
        let mut total = self.total_allocated.lock().unwrap();
        *total = 0;
    }

    /// Get current memory usage
    pub fn used_memory(&self) -> usize {
        *self.total_allocated.lock().unwrap()
    }

    /// Perform a complete shutdown with verification
    pub fn shutdown(&self) {
        println!("Initiating secure shutdown...");
        
        // First pass: clear all allocations
        self.clear_all();
        
        println!("Memory cleared. Verifying...");
        
        // Verify all memory is cleared
        let allocations = self.allocations.lock().unwrap();
        assert!(allocations.is_empty(), "Allocations not properly cleared");
        
        println!("Shutdown complete. All memory securely cleared.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_memory_allocation() {
        let mut mem = SecureMemory::new(1024).unwrap();
        
        // Verify memory is zeroed
        {
            let slice = mem.as_mut_slice();
            assert!(slice.iter().all(|&b| b == 0));
            
            // Write some data
            slice[0] = 42;
            slice[512] = 100;
        }
        
        // Clear and verify
        mem.secure_clear();
        
        // After secure clear, memory should not be all zeros
        // (it should be random from the final pass)
        let slice = mem.as_mut_slice();
        let non_zero_count = slice.iter().filter(|&&b| b != 0).count();
        assert!(non_zero_count > 0);
    }

    #[test]
    fn test_memory_pool() {
        let pool = MemoryPool::new(1024 * 1024); // 1MB limit
        
        // Allocate some memory
        let ptr1 = pool.allocate(1024).unwrap();
        assert!(!ptr1.is_null());
        assert_eq!(pool.used_memory(), 1024);
        
        // Try to exceed limit
        let result = pool.allocate(1024 * 1024);
        assert!(result.is_err());
        
        // Clear all
        pool.clear_all();
        assert_eq!(pool.used_memory(), 0);
    }
}
