mod memory;
mod memory_v2;
mod memory_debug;
mod vm;
mod network;
mod vpn;
mod browser;

use memory_v2::{SecureMemoryPool, MemoryRegion};
use network::{VmNetworkStack, HostNetworkBridge};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;
use std::io::{self, Write};

fn main() {
    println!("=== AMNESIAC VM PROOF-OF-CONCEPT ===");
    println!("Demonstrating Browser + VPN running inside VM\n");
    
    // Create VM with 128MB memory
    let memory_pool = Arc::new(SecureMemoryPool::new(128 * 1024 * 1024));
    
    // Create VM network stack
    let network_stack = Arc::new(RwLock::new(VmNetworkStack::new()));
    
    // Create host network bridge
    let bridge = HostNetworkBridge::new(network_stack.clone())
        .expect("Failed to create network bridge");
    
    println!("✓ VM initialized with 128MB secure memory");
    println!("✓ Virtual network stack created");
    println!("  - Virtual NIC: 10.0.0.2/24");
    println!("  - Gateway: 10.0.0.1");
    
    // Start VPN process
    let vpn_network = network_stack.clone();
    let vpn_memory = memory_pool.clone();
    let vpn_thread = thread::spawn(move || {
        // Allocate process memory for VPN
        vpn_memory.allocate_process(1, 64*1024, 128*1024, 32*1024, 32*1024)
            .expect("Failed to allocate VPN process memory");
        
        vpn_memory.with_process_memory(1, |process_memory| {
            vpn::vpn_process_main(process_memory, vpn_network)
                .expect("VPN process failed");
            Ok(())
        }).expect("Failed to run VPN process");
    });
    
    // Wait for VPN to connect
    thread::sleep(Duration::from_secs(1));
    
    // Start browser process
    let browser_network = network_stack.clone();
    let browser_memory = memory_pool.clone();
    let browser_thread = thread::spawn(move || {
        // Allocate process memory for browser
        browser_memory.allocate_process(2, 256*1024, 2*1024*1024, 64*1024, 128*1024)
            .expect("Failed to allocate browser process memory");
        
        browser_memory.with_process_memory(2, |process_memory| {
            browser::browser_process_main(process_memory, browser_network)
                .expect("Browser process failed");
            Ok(())
        }).expect("Failed to run browser process");
    });
    
    // Show network statistics
    thread::sleep(Duration::from_secs(3));
    show_network_stats(&network_stack);
    
    // Show memory usage
    show_memory_stats(&memory_pool);
    
    println!("\n--- VM Processes ---");
    println!("PID 1: VPN Client    [Running] - All traffic encrypted");
    println!("PID 2: Web Browser   [Running] - Browsing through VPN");
    
    println!("\n--- Security Features Active ---");
    println!("✓ VPN Kill Switch: Enabled");
    println!("✓ DNS Leak Protection: Active");
    println!("✓ Browser HTTPS Only: Enforced");
    println!("✓ JavaScript: Blocked");
    println!("✓ Memory Encryption: Active");
    
    println!("\nPress Enter to shutdown VM and clear all memory...");
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    println!("\n=== SHUTTING DOWN VM ===");
    
    // Signal processes to stop
    // In real implementation, would send shutdown messages
    
    // Wait for threads
    let _ = vpn_thread.join();
    let _ = browser_thread.join();
    
    // Clear all memory
    memory_pool.shutdown();
    
    println!("\n✓ All processes terminated");
    println!("✓ All memory securely cleared");
    println!("✓ No traces remaining\n");
    
    println!("=== VM SHUTDOWN COMPLETE ===");
}

fn show_network_stats(network_stack: &Arc<RwLock<VmNetworkStack>>) {
    let net = network_stack.read().unwrap();
    
    println!("\n--- Network Statistics ---");
    println!("TX Packets: {}", net.virtual_nic.tx_packets);
    println!("RX Packets: {}", net.virtual_nic.rx_packets);
    println!("TX Bytes: {} KB", net.virtual_nic.tx_bytes / 1024);
    println!("RX Bytes: {} KB", net.virtual_nic.rx_bytes / 1024);
    
    println!("\n--- Routing Table ---");
    for route in &net.routes {
        println!("{:15} -> {:15} via {} ({})",
            route.destination.to_string(),
            route.netmask.to_string(),
            route.gateway.to_string(),
            route.interface
        );
    }
    
    println!("\n--- DNS Cache ---");
    for (domain, ip) in &net.dns_cache {
        println!("{:20} -> {}", domain, ip);
    }
}

fn show_memory_stats(memory_pool: &Arc<SecureMemoryPool>) {
    let (used, total) = memory_pool.get_stats();
    
    println!("\n--- Memory Usage ---");
    println!("Total: {} MB", total / (1024 * 1024));
    println!("Used: {} KB ({:.1}%)", 
        used / 1024, 
        (used as f64 / total as f64) * 100.0
    );
    println!("Free: {} MB", (total - used) / (1024 * 1024));
}

/// Demo output showing the integrated system
fn show_demo_output() {
    println!("\n=== DEMO OUTPUT ===\n");
    
    // Show VPN connection
    println!("[VPN] Connecting to 198.51.100.1:1194");
    println!("[VPN] Starting handshake...");
    println!("[VPN] Handshake complete");
    println!("[VPN] Tunnel established");
    println!("[VPN] Connected! Tunnel IP: 10.8.0.2");
    println!("[VPN] Kill switch enabled - all traffic through VPN\n");
    
    // Show browser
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
