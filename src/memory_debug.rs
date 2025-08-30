use crate::memory_v2::{ProcessMemory, MemoryRegion, SecureMemoryPool};
use std::fmt;

/// Memory dump representation
pub struct MemoryDump {
    pub address: usize,
    pub data: Vec<u8>,
    pub region: MemoryRegion,
}

impl fmt::Display for MemoryDump {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Memory Dump - Region: {:?}, Address: 0x{:08x}\n", self.region, self.address)?;
        
        // Display in hex format with ASCII representation
        for (i, chunk) in self.data.chunks(16).enumerate() {
            write!(f, "{:08x}: ", self.address + i * 16)?;
            
            // Hex values
            for byte in chunk {
                write!(f, "{:02x} ", byte)?;
            }
            
            // Padding
            for _ in chunk.len()..16 {
                write!(f, "   ")?;
            }
            
            write!(f, " |")?;
            
            // ASCII representation
            for byte in chunk {
                let c = if byte.is_ascii_graphic() || *byte == b' ' {
                    *byte as char
                } else {
                    '.'
                };
                write!(f, "{}", c)?;
            }
            
            writeln!(f, "|")?;
        }
        
        Ok(())
    }
}

/// Memory inspector for debugging
pub struct MemoryInspector;

impl MemoryInspector {
    /// Dump memory region for a process
    pub fn dump_memory(process: &ProcessMemory, region: MemoryRegion, 
                      start_offset: usize, size: usize) -> Result<MemoryDump, &'static str> {
        if let Some(segment) = process.segments.get(&region) {
            if start_offset + size > segment.size {
                return Err("Dump size exceeds segment bounds");
            }
            
            let mut data = Vec::with_capacity(size);
            let base_addr = segment.base + start_offset;
            
            for i in 0..size {
                let byte = segment.read_byte(base_addr + i)?;
                data.push(byte);
            }
            
            Ok(MemoryDump {
                address: base_addr,
                data,
                region,
            })
        } else {
            Err("Memory region not found")
        }
    }
    
    /// Check stack health
    pub fn check_stack_health(process: &ProcessMemory) -> StackHealth {
        if let Some(stack) = process.segments.get(&MemoryRegion::Stack) {
            let stack_size = stack.size;
            let stack_used = (stack.base + stack_size) - process.stack_pointer;
            let stack_free = stack_size - stack_used;
            let usage_percent = (stack_used as f64 / stack_size as f64) * 100.0;
            
            StackHealth {
                total_size: stack_size,
                used: stack_used,
                free: stack_free,
                usage_percent,
                is_healthy: usage_percent < 90.0,
                stack_pointer: process.stack_pointer,
                stack_base: stack.base,
                stack_top: stack.base + stack_size,
            }
        } else {
            StackHealth::default()
        }
    }
    
    /// Check heap fragmentation
    pub fn check_heap_health(process: &ProcessMemory) -> HeapHealth {
        if let Some(heap) = process.segments.get(&MemoryRegion::Heap) {
            let heap_size = heap.size;
            let heap_used = process.heap_pointer - heap.base;
            let heap_free = heap_size - heap_used;
            let usage_percent = (heap_used as f64 / heap_size as f64) * 100.0;
            
            HeapHealth {
                total_size: heap_size,
                used: heap_used,
                free: heap_free,
                usage_percent,
                is_healthy: usage_percent < 90.0,
                heap_pointer: process.heap_pointer,
                heap_base: heap.base,
                heap_end: heap.base + heap_size,
            }
        } else {
            HeapHealth::default()
        }
    }
    
    /// Verify memory integrity
    pub fn verify_memory_integrity(process: &ProcessMemory) -> Vec<MemoryIssue> {
        let mut issues = Vec::new();
        
        // Check stack pointer bounds
        if let Some(stack) = process.segments.get(&MemoryRegion::Stack) {
            if process.stack_pointer < stack.base {
                issues.push(MemoryIssue::StackOverflow);
            }
            if process.stack_pointer > stack.base + stack.size {
                issues.push(MemoryIssue::StackUnderflow);
            }
        }
        
        // Check heap pointer bounds
        if let Some(heap) = process.segments.get(&MemoryRegion::Heap) {
            if process.heap_pointer > heap.base + heap.size {
                issues.push(MemoryIssue::HeapOverflow);
            }
            if process.heap_pointer < heap.base {
                issues.push(MemoryIssue::HeapCorruption);
            }
        }
        
        // Check program counter
        if let Some(code) = process.segments.get(&MemoryRegion::Code) {
            if process.program_counter < code.base || 
               process.program_counter >= code.base + code.size {
                issues.push(MemoryIssue::InvalidProgramCounter);
            }
        }
        
        issues
    }
    
    /// Find pattern in memory
    pub fn find_pattern(process: &ProcessMemory, pattern: &[u8], 
                       region: MemoryRegion) -> Vec<usize> {
        let mut matches = Vec::new();
        
        if let Some(segment) = process.segments.get(&region) {
            if pattern.is_empty() || pattern.len() > segment.size {
                return matches;
            }
            
            for i in 0..=(segment.size - pattern.len()) {
                let mut found = true;
                for (j, &byte) in pattern.iter().enumerate() {
                    if let Ok(mem_byte) = segment.read_byte(segment.base + i + j) {
                        if mem_byte != byte {
                            found = false;
                            break;
                        }
                    } else {
                        found = false;
                        break;
                    }
                }
                
                if found {
                    matches.push(segment.base + i);
                }
            }
        }
        
        matches
    }
}

/// Stack health information
#[derive(Debug, Default)]
pub struct StackHealth {
    pub total_size: usize,
    pub used: usize,
    pub free: usize,
    pub usage_percent: f64,
    pub is_healthy: bool,
    pub stack_pointer: usize,
    pub stack_base: usize,
    pub stack_top: usize,
}

impl fmt::Display for StackHealth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Stack Health Report:")?;
        writeln!(f, "  Total Size: {} bytes", self.total_size)?;
        writeln!(f, "  Used: {} bytes ({:.1}%)", self.used, self.usage_percent)?;
        writeln!(f, "  Free: {} bytes", self.free)?;
        writeln!(f, "  Stack Pointer: 0x{:08x}", self.stack_pointer)?;
        writeln!(f, "  Stack Range: 0x{:08x} - 0x{:08x}", self.stack_base, self.stack_top)?;
        writeln!(f, "  Status: {}", if self.is_healthy { "Healthy" } else { "WARNING: High usage!" })?;
        Ok(())
    }
}

/// Heap health information
#[derive(Debug, Default)]
pub struct HeapHealth {
    pub total_size: usize,
    pub used: usize,
    pub free: usize,
    pub usage_percent: f64,
    pub is_healthy: bool,
    pub heap_pointer: usize,
    pub heap_base: usize,
    pub heap_end: usize,
}

impl fmt::Display for HeapHealth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Heap Health Report:")?;
        writeln!(f, "  Total Size: {} bytes", self.total_size)?;
        writeln!(f, "  Used: {} bytes ({:.1}%)", self.used, self.usage_percent)?;
        writeln!(f, "  Free: {} bytes", self.free)?;
        writeln!(f, "  Heap Pointer: 0x{:08x}", self.heap_pointer)?;
        writeln!(f, "  Heap Range: 0x{:08x} - 0x{:08x}", self.heap_base, self.heap_end)?;
        writeln!(f, "  Status: {}", if self.is_healthy { "Healthy" } else { "WARNING: High usage!" })?;
        Ok(())
    }
}

/// Memory issues detected
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryIssue {
    StackOverflow,
    StackUnderflow,
    HeapOverflow,
    HeapCorruption,
    InvalidProgramCounter,
}

impl fmt::Display for MemoryIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MemoryIssue::StackOverflow => write!(f, "Stack Overflow Detected"),
            MemoryIssue::StackUnderflow => write!(f, "Stack Underflow Detected"),
            MemoryIssue::HeapOverflow => write!(f, "Heap Overflow Detected"),
            MemoryIssue::HeapCorruption => write!(f, "Heap Corruption Detected"),
            MemoryIssue::InvalidProgramCounter => write!(f, "Invalid Program Counter"),
        }
    }
}

/// Memory watchpoint for debugging
pub struct MemoryWatchpoint {
    pub address: usize,
    pub size: usize,
    pub region: MemoryRegion,
    pub break_on_read: bool,
    pub break_on_write: bool,
}

impl MemoryWatchpoint {
    pub fn new(address: usize, size: usize, region: MemoryRegion) -> Self {
        MemoryWatchpoint {
            address,
            size,
            region,
            break_on_read: false,
            break_on_write: true,
        }
    }
    
    pub fn contains(&self, addr: usize) -> bool {
        addr >= self.address && addr < self.address + self.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_dump_display() {
        let dump = MemoryDump {
            address: 0x1000,
            data: vec![0x48, 0x65, 0x6c, 0x6c, 0x6f, 0x20, 0x57, 0x6f, 
                       0x72, 0x6c, 0x64, 0x21, 0x00, 0x00, 0x00, 0x00],
            region: MemoryRegion::Data,
        };
        
        let output = format!("{}", dump);
        assert!(output.contains("Hello World!"));
        assert!(output.contains("48 65 6c 6c"));
    }
    
    #[test]
    fn test_pattern_search() {
        let mut process = ProcessMemory::new(1, 4096, 4096, 4096, 4096);
        
        // Write pattern to heap
        let heap_base = process.segments[&MemoryRegion::Heap].base;
        let pattern = vec![0xDE, 0xAD, 0xBE, 0xEF];
        
        for (i, &byte) in pattern.iter().enumerate() {
            process.write_memory(heap_base + 100 + i, byte, MemoryRegion::Heap).unwrap();
        }
        
        // Search for pattern
        let matches = MemoryInspector::find_pattern(&process, &pattern, MemoryRegion::Heap);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], heap_base + 100);
    }
}
