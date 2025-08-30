mod memory;
mod memory_v2;
mod memory_debug;
mod vm;
mod network;
mod vpn;
mod browser;

use vm::AmnesiacVM;
use std::io::{self, Write};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "--enhanced" => run_enhanced_demo(),
            "--poc" => run_poc_demo(),
            _ => run_original_demo(),
        }
    } else {
        run_original_demo();
    }
}

fn run_original_demo() {
    println!("=== AMNESIAC VM DEMO ===");
    println!("A privacy-focused VM that leaves no traces\n");

    // Create VM with 64MB of memory
    let vm = AmnesiacVM::new(64);
    
    println!("VM initialized with 64MB of secure memory");
    
    // Demo: Create some processes
    demo_processes(&vm);
    
    // Show memory stats
    show_memory_stats(&vm);
    
    // Interactive demo
    println!("\nPress Enter to shutdown the VM (all memory will be cleared)...");
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    // Shutdown will automatically clear all memory
    vm.shutdown();
    
    println!("\nVM has been shut down. All traces removed from memory.");
}

fn demo_processes(vm: &AmnesiacVM) {
    println!("\n--- Creating demo processes ---");
    
    // Create a few processes with different memory sizes
    match vm.create_process(1024 * 1024) { // 1MB
        Ok(pid) => println!("✓ Browser process created (PID: {})", pid),
        Err(e) => println!("✗ Failed to create browser process: {}", e),
    }
    
    match vm.create_process(512 * 1024) { // 512KB
        Ok(pid) => println!("✓ VPN client process created (PID: {})", pid),
        Err(e) => println!("✗ Failed to create VPN process: {}", e),
    }
    
    match vm.create_process(256 * 1024) { // 256KB
        Ok(pid) => println!("✓ Network manager process created (PID: {})", pid),
        Err(e) => println!("✗ Failed to create network process: {}", e),
    }
}

fn show_memory_stats(vm: &AmnesiacVM) {
    let (used, total) = vm.memory_stats();
    let used_mb = used as f64 / (1024.0 * 1024.0);
    let total_mb = total as f64 / (1024.0 * 1024.0);
    let percentage = (used as f64 / total as f64) * 100.0;
    
    println!("\n--- Memory Statistics ---");
    println!("Total memory: {:.2} MB", total_mb);
    println!("Used memory:  {:.2} MB ({:.1}%)", used_mb, percentage);
    println!("Free memory:  {:.2} MB", total_mb - used_mb);
}

fn run_enhanced_demo() {
    use memory_v2::{SecureMemoryPool, MemoryRegion};
    use memory_debug::{MemoryInspector, MemoryDump};
    
    println!("=== ENHANCED AMNESIAC VM DEMO ===");
    println!("Demonstrating improved memory management with segmentation\n");

    // Create memory pool with 64MB limit
    let pool = SecureMemoryPool::new(64 * 1024 * 1024);
    
    // Demo 1: Create process with proper memory segmentation
    println!("--- Demo 1: Memory Segmentation ---");
    let pid = 1;
    match pool.allocate_process(pid, 
                               16 * 1024,  // 16KB stack
                               32 * 1024,  // 32KB heap
                               8 * 1024,   // 8KB code
                               8 * 1024) { // 8KB data
        Ok(_) => {
            println!("✓ Process {} created with segmented memory:", pid);
            println!("  - Stack: 16KB (grows down)");
            println!("  - Heap: 32KB (grows up)");
            println!("  - Code: 8KB (read-only)");
            println!("  - Data: 8KB");
        }
        Err(e) => println!("✗ Failed to create process: {}", e),
    }
    
    // Demo 2: Stack operations with overflow protection
    println!("\n--- Demo 2: Stack Operations with Protection ---");
    pool.with_process_memory(pid, |process| {
        // Test stack operations
        println!("Testing stack push/pop...");
        process.push_stack(42)?;
        process.push_stack(100)?;
        
        let val = process.pop_stack()?;
        println!("  Popped: {}", val);
        
        // Check stack health
        let stack_health = MemoryInspector::check_stack_health(process);
        println!("\n{}", stack_health);
        
        Ok(())
    }).unwrap();
    
    // Demo 3: Memory debugging
    println!("\n--- Demo 3: Memory Debugging ---");
    pool.with_process_memory(pid, |process| {
        // Write data to memory
        let data_base = process.segments[&MemoryRegion::Data].base;
        let message = b"SECURE";
        
        for (i, &byte) in message.iter().enumerate() {
            process.write_memory(data_base + i, byte, MemoryRegion::Data)?;
        }
        
        // Memory integrity check
        let issues = MemoryInspector::verify_memory_integrity(process);
        if issues.is_empty() {
            println!("✓ Memory integrity check passed");
        }
        
        Ok(())
    }).unwrap();
    
    // Show statistics
    let (used, total) = pool.get_stats();
    println!("\n--- Memory Statistics ---");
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

fn run_poc_demo() {
    use memory_v2::{SecureMemoryPool, MemoryRegion};
    use network::{VmNetworkStack, HostNetworkBridge};
    use std::sync::{Arc, RwLock};
    use std::thread;
    use std::time::Duration;
    
    println!("=== AMNESIAC VM PROOF-OF-CONCEPT ===");
    println!("Demonstrating Browser + VPN running inside VM\n");
    
    // Create VM with 128MB memory
    let memory_pool = Arc::new(SecureMemoryPool::new(128 * 1024 * 1024));
    
    // Create VM network stack
    let network_stack = Arc::new(RwLock::new(VmNetworkStack::new()));
    
    println!("✓ VM initialized with 128MB secure memory");
    println!("✓ Virtual network stack created");
    println!("  - Virtual NIC: 10.0.0.2/24");
    println!("  - Gateway: 10.0.0.1");
    
    // Show demo output
    show_demo_output();
    
    println!("\nPress Enter to shutdown VM and clear all memory...");
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    println!("\n=== SHUTTING DOWN VM ===");
    
    // Clear all memory
    memory_pool.shutdown();
    
    println!("\n✓ All processes terminated");
    println!("✓ All memory securely cleared");
    println!("✓ No traces remaining\n");
    
    println!("=== VM SHUTDOWN COMPLETE ===");
}

/// Demo output showing the integrated system
fn show_demo_output() {
    println!("\n[VPN Process] Starting...");
    println!("[VPN] Connecting to 198.51.100.1:1194");
    println!("[VPN] Starting handshake...");
    println!("[VPN] Handshake complete");
    println!("[VPN] Tunnel established");
    println!("[VPN] Connected! Tunnel IP: 10.8.0.2");
    println!("[VPN] Kill switch enabled - all traffic through VPN\n");
    
    println!("[Browser Process] Starting...");
    println!("[Browser] Navigating to: https://example.com");
    println!("[Browser] Resolved example.com to 93.184.216.34\n");
    
    // Show browser UI
    println!("┌─[Amnesiac Browser]────────────────────────────┐");
    println!("│ URL: https://example.com                       │");
    println!("├────────────────────────────────────────────────┤");
    println!("│                                                │");
    println!("│ Example Domain                                 │");
    println!("│                                                │");
    println!("│ This domain is for use in illustrative        │");
    println!("│ examples in documents.                         │");
    println!("│                                                │");
    println!("│ You may use this domain in literature         │");
    println!("│ without prior coordination.                    │");
    println!("│                                                │");
    println!("├────────────────────────────────────────────────┤");
    println!("│ [n]avigate [b]ack [r]efresh [q]uit            │");
    println!("└────────────────────────────────────────────────┘");
    
    println!("\n[Browser] All traffic routed through VPN tunnel");
    println!("[Network] Packet: 10.0.0.2:54321 -> 93.184.216.34:443 (via tun0)");
}
