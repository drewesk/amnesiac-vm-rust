use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use rand::Rng;

/// Memory region types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemoryRegion {
    Stack,
    Heap,
    Code,
    Data,
}

/// Memory segment with bounds checking
pub struct MemorySegment {
    pub base: usize,
    pub size: usize,
    region_type: MemoryRegion,
    allocated: bool,
    data: Vec<u8>,
}

impl MemorySegment {
    pub fn new(base: usize, size: usize, region_type: MemoryRegion) -> Self {
        MemorySegment {
            base,
            size,
            region_type,
            allocated: false,
            data: vec![0u8; size],
        }
    }

    /// Check if an address is within this segment
    pub fn contains(&self, addr: usize) -> bool {
        addr >= self.base && addr < self.base + self.size
    }

    /// Read a byte with bounds checking
    pub fn read_byte(&self, addr: usize) -> Result<u8, &'static str> {
        if !self.contains(addr) {
            return Err("Memory access out of bounds");
        }
        let offset = addr - self.base;
        Ok(self.data[offset])
    }

    /// Write a byte with bounds checking
    pub fn write_byte(&mut self, addr: usize, value: u8) -> Result<(), &'static str> {
        if !self.contains(addr) {
            return Err("Memory access out of bounds");
        }
        let offset = addr - self.base;
        self.data[offset] = value;
        Ok(())
    }

    /// Secure clear the segment
    pub fn secure_clear(&mut self) {
        let mut rng = rand::thread_rng();
        
        // Multiple pass clearing
        for _ in 0..3 {
            for byte in self.data.iter_mut() {
                *byte = rng.r#gen::<u8>();
            }
        }
        
        // Final zero pass
        self.data.fill(0);
    }
}

/// Process memory space with proper segmentation
pub struct ProcessMemory {
    pub pid: u32,
    pub total_size: usize,
    pub segments: HashMap<MemoryRegion, MemorySegment>,
    pub stack_pointer: usize,
    pub heap_pointer: usize,
    pub program_counter: usize,
}

impl ProcessMemory {
    pub fn new(pid: u32, stack_size: usize, heap_size: usize, code_size: usize, data_size: usize) -> Self {
        let mut segments = HashMap::new();
        let mut current_addr = 0x1000; // Start at 4KB to avoid null pointer issues
        
        // Stack segment (grows down)
        segments.insert(MemoryRegion::Stack, MemorySegment::new(current_addr, stack_size, MemoryRegion::Stack));
        let stack_top = current_addr + stack_size;
        current_addr += stack_size;
        
        // Heap segment (grows up)
        segments.insert(MemoryRegion::Heap, MemorySegment::new(current_addr, heap_size, MemoryRegion::Heap));
        let heap_base = current_addr;
        current_addr += heap_size;
        
        // Code segment
        segments.insert(MemoryRegion::Code, MemorySegment::new(current_addr, code_size, MemoryRegion::Code));
        let code_base = current_addr;
        current_addr += code_size;
        
        // Data segment
        segments.insert(MemoryRegion::Data, MemorySegment::new(current_addr, data_size, MemoryRegion::Data));
        
        ProcessMemory {
            pid,
            total_size: stack_size + heap_size + code_size + data_size,
            segments,
            stack_pointer: stack_top - 8, // Stack grows down
            heap_pointer: heap_base,      // Heap grows up
            program_counter: code_base,
        }
    }
    
    /// Push a value onto the stack
    pub fn push_stack(&mut self, value: u64) -> Result<(), &'static str> {
        if let Some(stack) = self.segments.get_mut(&MemoryRegion::Stack) {
            // Check for stack overflow
            if self.stack_pointer < stack.base + 8 {
                return Err("Stack overflow");
            }
            
            // Write 8 bytes (u64) to stack
            self.stack_pointer -= 8;
            let bytes = value.to_le_bytes();
            for (i, &byte) in bytes.iter().enumerate() {
                stack.write_byte(self.stack_pointer + i, byte)?;
            }
            
            Ok(())
        } else {
            Err("Stack segment not found")
        }
    }
    
    /// Pop a value from the stack
    pub fn pop_stack(&mut self) -> Result<u64, &'static str> {
        if let Some(stack) = self.segments.get(&MemoryRegion::Stack) {
            // Check for stack underflow
            if self.stack_pointer + 8 > stack.base + stack.size {
                return Err("Stack underflow");
            }
            
            // Read 8 bytes from stack
            let mut bytes = [0u8; 8];
            for (i, byte) in bytes.iter_mut().enumerate() {
                *byte = stack.read_byte(self.stack_pointer + i)?;
            }
            
            self.stack_pointer += 8;
            Ok(u64::from_le_bytes(bytes))
        } else {
            Err("Stack segment not found")
        }
    }
    
    /// Allocate memory on the heap
    pub fn allocate_heap(&mut self, size: usize) -> Result<usize, &'static str> {
        if let Some(heap) = self.segments.get(&MemoryRegion::Heap) {
            // Check if we have enough space
            if self.heap_pointer + size > heap.base + heap.size {
                return Err("Heap exhausted");
            }
            
            let addr = self.heap_pointer;
            self.heap_pointer += size;
            
            // Align to 8 bytes
            self.heap_pointer = (self.heap_pointer + 7) & !7;
            
            Ok(addr)
        } else {
            Err("Heap segment not found")
        }
    }
    
    /// Read memory with bounds and permission checking
    pub fn read_memory(&self, addr: usize, region: MemoryRegion) -> Result<u8, &'static str> {
        if let Some(segment) = self.segments.get(&region) {
            segment.read_byte(addr)
        } else {
            Err("Invalid memory region")
        }
    }
    
    /// Write memory with bounds and permission checking
    pub fn write_memory(&mut self, addr: usize, value: u8, region: MemoryRegion) -> Result<(), &'static str> {
        // Prevent writing to code segment
        if region == MemoryRegion::Code {
            return Err("Cannot write to code segment");
        }
        
        if let Some(segment) = self.segments.get_mut(&region) {
            segment.write_byte(addr, value)
        } else {
            Err("Invalid memory region")
        }
    }
    
    /// Secure clear all memory
    pub fn secure_clear(&mut self) {
        for (_, segment) in self.segments.iter_mut() {
            segment.secure_clear();
        }
    }
}

/// Enhanced memory pool with process isolation
pub struct SecureMemoryPool {
    processes: Arc<RwLock<HashMap<u32, ProcessMemory>>>,
    total_memory_limit: usize,
    used_memory: Arc<RwLock<usize>>,
}

impl SecureMemoryPool {
    pub fn new(total_memory_limit: usize) -> Self {
        SecureMemoryPool {
            processes: Arc::new(RwLock::new(HashMap::new())),
            total_memory_limit,
            used_memory: Arc::new(RwLock::new(0)),
        }
    }
    
    /// Allocate memory for a new process
    pub fn allocate_process(&self, pid: u32, stack_size: usize, heap_size: usize, 
                           code_size: usize, data_size: usize) -> Result<(), &'static str> {
        let total_size = stack_size + heap_size + code_size + data_size;
        
        // Check memory limit
        {
            let mut used = self.used_memory.write().unwrap();
            if *used + total_size > self.total_memory_limit {
                return Err("Memory limit exceeded");
            }
            *used += total_size;
        }
        
        // Create process memory
        let process_memory = ProcessMemory::new(pid, stack_size, heap_size, code_size, data_size);
        
        // Add to process map
        let mut processes = self.processes.write().unwrap();
        processes.insert(pid, process_memory);
        
        Ok(())
    }
    
    /// Free process memory
    pub fn free_process(&self, pid: u32) -> Result<(), &'static str> {
        let mut processes = self.processes.write().unwrap();
        
        if let Some(mut process_memory) = processes.remove(&pid) {
            // Secure clear before removal
            process_memory.secure_clear();
            
            // Update used memory
            let mut used = self.used_memory.write().unwrap();
            *used -= process_memory.total_size;
            
            Ok(())
        } else {
            Err("Process not found")
        }
    }
    
    /// Access process memory for operations
    pub fn with_process_memory<F, R>(&self, pid: u32, f: F) -> Result<R, &'static str>
    where
        F: FnOnce(&mut ProcessMemory) -> Result<R, &'static str>,
    {
        let mut processes = self.processes.write().unwrap();
        
        if let Some(process_memory) = processes.get_mut(&pid) {
            f(process_memory)
        } else {
            Err("Process not found")
        }
    }
    
    /// Get memory statistics
    pub fn get_stats(&self) -> (usize, usize) {
        let used = *self.used_memory.read().unwrap();
        (used, self.total_memory_limit)
    }
    
    /// Secure shutdown - clear all memory
    pub fn shutdown(&self) {
        println!("Secure memory pool shutdown initiated...");
        
        let mut processes = self.processes.write().unwrap();
        
        // Clear all process memory
        for (_, process_memory) in processes.iter_mut() {
            process_memory.secure_clear();
        }
        
        // Remove all processes
        processes.clear();
        
        // Reset used memory
        let mut used = self.used_memory.write().unwrap();
        *used = 0;
        
        println!("All memory securely cleared");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_stack_operations() {
        let mut process_memory = ProcessMemory::new(1, 4096, 4096, 4096, 4096);
        
        // Test push
        assert!(process_memory.push_stack(42).is_ok());
        assert!(process_memory.push_stack(100).is_ok());
        
        // Test pop
        assert_eq!(process_memory.pop_stack().unwrap(), 100);
        assert_eq!(process_memory.pop_stack().unwrap(), 42);
        
        // Test underflow
        assert!(process_memory.pop_stack().is_err());
    }
    
    #[test]
    fn test_heap_allocation() {
        let mut process_memory = ProcessMemory::new(1, 4096, 4096, 4096, 4096);
        
        // Test allocation
        let addr1 = process_memory.allocate_heap(64).unwrap();
        let addr2 = process_memory.allocate_heap(128).unwrap();
        
        assert!(addr2 > addr1);
        assert_eq!(addr2 - addr1, 64); // Should be contiguous
    }
    
    #[test]
    fn test_memory_bounds() {
        let mut process_memory = ProcessMemory::new(1, 4096, 4096, 4096, 4096);
        
        // Test valid write
        let heap_base = process_memory.segments[&MemoryRegion::Heap].base;
        assert!(process_memory.write_memory(heap_base, 42, MemoryRegion::Heap).is_ok());
        
        // Test invalid write (out of bounds)
        assert!(process_memory.write_memory(0, 42, MemoryRegion::Heap).is_err());
        
        // Test code segment protection
        let code_base = process_memory.segments[&MemoryRegion::Code].base;
        assert!(process_memory.write_memory(code_base, 42, MemoryRegion::Code).is_err());
    }
}
