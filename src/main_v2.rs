mod memory;
mod memory_v2;
mod memory_debug;
mod vm;

use memory_v2::{SecureMemoryPool, MemoryRegion};
use memory_debug::{MemoryInspector, MemoryDump};
use std::io::{self, Write};

fn main() {
    println!("=== ENHANCED AMNESIAC VM DEMO ===");
    println!("Demonstrating improved memory management with segmentation\n");

    // Create memory pool with 64MB limit
    let pool = SecureMemoryPool::new(64 * 1024 * 1024);
    
    // Demo 1: Create process with proper memory segmentation
    demo_memory_segmentation(&pool);
    
    // Demo 2: Stack operations and overflow protection
    demo_stack_operations(&pool);
    
    // Demo 3: Heap allocation
    demo_heap_allocation(&pool);
    
    // Demo 4: Memory debugging tools
    demo_memory_debugging(&pool);
    
    // Demo 5: Memory integrity checks
    demo_memory_integrity(&pool);
    
    // Show final statistics
    let (used, total) = pool.get_stats();
    println!("\n--- Final Memory Statistics ---");
    println!("Total: {} MB", total / (1024 * 1024));
    println!("Used: {} KB", used / 1024);
    
    println!("\nPress Enter to shutdown and clear all memory...");
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    // Secure shutdown
    pool.shutdown();
    println!("\nAll memory has been securely cleared!");
}

fn demo_memory_segmentation(pool: &SecureMemoryPool) {
    println!("--- Demo 1: Memory Segmentation ---");
    
    // Create a process with segmented memory
    let pid = 1;
    match pool.allocate_process(pid, 
                               16 * 1024,  // 16KB stack
                               32 * 1024,  // 32KB heap
                               8 * 1024,   // 8KB code
                               8 * 1024) { // 8KB data
        Ok(_) => {
            println!("✓ Process {} created with segmented memory:", pid);
            println!("  - Stack: 16KB");
            println!("  - Heap: 32KB");
            println!("  - Code: 8KB (read-only)");
            println!("  - Data: 8KB");
        }
        Err(e) => println!("✗ Failed to create process: {}", e),
    }
}

fn demo_stack_operations(pool: &SecureMemoryPool) {
    println!("\n--- Demo 2: Stack Operations ---");
    
    let pid = 2;
    pool.allocate_process(pid, 4096, 4096, 4096, 4096).unwrap();
    
    pool.with_process_memory(pid, |process| {
        // Push some values
        println!("Pushing values onto stack...");
        process.push_stack(42)?;
        process.push_stack(100)?;
        process.push_stack(255)?;
        
        // Check stack health
        let stack_health = MemoryInspector::check_stack_health(process);
        println!("{}", stack_health);
        
        // Pop values
        println!("\nPopping values from stack:");
        println!("  Popped: {}", process.pop_stack()?);
        println!("  Popped: {}", process.pop_stack()?);
        println!("  Popped: {}", process.pop_stack()?);
        
        Ok(())
    }).unwrap();
}

fn demo_heap_allocation(pool: &SecureMemoryPool) {
    println!("\n--- Demo 3: Heap Allocation ---");
    
    let pid = 3;
    pool.allocate_process(pid, 4096, 8192, 4096, 4096).unwrap();
    
    pool.with_process_memory(pid, |process| {
        println!("Allocating memory on heap...");
        
        let addr1 = process.allocate_heap(256)?;
        println!("  Allocated 256 bytes at 0x{:08x}", addr1);
        
        let addr2 = process.allocate_heap(512)?;
        println!("  Allocated 512 bytes at 0x{:08x}", addr2);
        
        // Write some data to heap
        for i in 0..4 {
            process.write_memory(addr1 + i, (i + 65) as u8, MemoryRegion::Heap)?;
        }
        
        // Check heap health
        let heap_health = MemoryInspector::check_heap_health(process);
        println!("\n{}", heap_health);
        
        Ok(())
    }).unwrap();
}

fn demo_memory_debugging(pool: &SecureMemoryPool) {
    println!("\n--- Demo 4: Memory Debugging Tools ---");
    
    let pid = 4;
    pool.allocate_process(pid, 4096, 4096, 4096, 4096).unwrap();
    
    pool.with_process_memory(pid, |process| {
        // Write "Hello World!" to data segment
        let data_base = process.segments[&MemoryRegion::Data].base;
        let message = b"Hello World!";
        
        for (i, &byte) in message.iter().enumerate() {
            process.write_memory(data_base + i, byte, MemoryRegion::Data)?;
        }
        
        // Dump memory
        let dump = MemoryInspector::dump_memory(process, MemoryRegion::Data, 0, 32)?;
        println!("Memory dump of data segment:");
        println!("{}", dump);
        
        // Search for pattern
        let pattern = b"World";
        let matches = MemoryInspector::find_pattern(process, pattern, MemoryRegion::Data);
        println!("Pattern 'World' found at addresses: {:?}", 
                matches.iter().map(|&a| format!("0x{:08x}", a)).collect::<Vec<_>>());
        
        Ok(())
    }).unwrap();
}

fn demo_memory_integrity(pool: &SecureMemoryPool) {
    println!("\n--- Demo 5: Memory Integrity Checks ---");
    
    let pid = 5;
    pool.allocate_process(pid, 4096, 4096, 4096, 4096).unwrap();
    
    pool.with_process_memory(pid, |process| {
        // Check initial integrity
        let issues = MemoryInspector::verify_memory_integrity(process);
        if issues.is_empty() {
            println!("✓ Memory integrity check passed - no issues found");
        } else {
            println!("✗ Memory integrity issues detected:");
            for issue in &issues {
                println!("  - {}", issue);
            }
        }
        
        // Simulate stack overflow protection
        println!("\nTesting stack overflow protection...");
        let mut overflow_count = 0;
        loop {
            match process.push_stack(0xDEADBEEF) {
                Ok(_) => overflow_count += 1,
                Err(e) => {
                    println!("✓ Stack overflow prevented after {} pushes: {}", overflow_count, e);
                    break;
                }
            }
            if overflow_count > 1000 {
                println!("✗ Stack overflow protection might not be working");
                break;
            }
        }
        
        Ok(())
    }).unwrap();
    
    // Free the process
    pool.free_process(pid).unwrap();
    println!("✓ Process {} freed successfully", pid);
}
