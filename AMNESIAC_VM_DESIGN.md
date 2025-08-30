# Amnesiac VM Design Document

## Overview
A privacy-focused virtual machine that:
- Leaves no traces after shutdown (amnesiac)
- Runs entirely in RAM
- Supports a minimal browser and VPN client
- Clears all memory on exit

## Core Features

### 1. Amnesiac Properties
- **RAM-Only Operation**: No disk writes
- **Memory Scrubbing**: Overwrite RAM with random data on shutdown
- **No Swap**: Disable swap to prevent disk traces
- **Ephemeral Storage**: All data lost on shutdown

### 2. Memory Architecture
```
Total RAM: 512MB (configurable)
+------------------------+ 0x00000000
|   Kernel Space (32MB)  | VM core, drivers
+------------------------+ 0x02000000
|   Network Stack (64MB) | TCP/IP, VPN
+------------------------+ 0x06000000
|   Browser (256MB)     | Simple web browser
+------------------------+ 0x16000000
|   User Space (128MB)  | Temporary files
+------------------------+ 0x1E000000
|   Free Pool (32MB)    | Dynamic allocation
+------------------------+ 0x20000000
```

### 3. Components

#### Minimal OS Kernel
```rust
struct Kernel {
    memory_manager: MemoryManager,
    process_scheduler: Scheduler,
    network_stack: NetworkStack,
    device_drivers: Drivers,
}
```

#### Network Stack
- Basic TCP/IP implementation
- TUN/TAP interface for VPN
- DNS resolver (DNS-over-HTTPS)
- Firewall with strict rules

#### Simple Browser
- HTML/CSS renderer (basic)
- JavaScript disabled by default
- HTTPS only
- No persistent storage (cookies, cache)
- Tor/proxy support

#### VPN Client
- OpenVPN protocol support
- WireGuard protocol support
- Kill switch on disconnect
- DNS leak protection

### 4. Security Features

#### Memory Protection
```rust
impl MemoryManager {
    fn allocate(&mut self, size: usize) -> Result<*mut u8, Error> {
        // Never allocate to disk
        // Mark pages as no-swap
        // Clear on allocation
    }
    
    fn shutdown(&mut self) {
        // Overwrite all RAM 3 times with random data
        // Verify clearing completed
    }
}
```

#### Network Isolation
- All traffic through VPN by default
- Firewall blocks all non-VPN traffic
- MAC address randomization
- No network cache

### 5. Implementation Plan

#### Phase 1: Core VM
- Basic memory management
- Process isolation
- RAM-only operation
- Secure shutdown

#### Phase 2: Networking
- TCP/IP stack
- VPN client (OpenVPN first)
- Basic firewall

#### Phase 3: Browser
- HTML parser
- Basic CSS support
- HTTPS client
- Simple UI

### 6. Example Usage
```rust
// VM startup
let vm = AmnesiacVM::new(VMConfig {
    ram_size: 512 * 1024 * 1024, // 512MB
    enable_vpn: true,
    vpn_config: "provider.ovpn",
});

// Run browser
vm.launch_browser("https://example.com");

// Shutdown - all traces removed
vm.shutdown_secure(); // Overwrites all RAM
```

### 7. Browser Features
- Minimal UI (address bar, back/forward)
- HTTPS only (no HTTP)
- No JavaScript engine (security)
- No plugins/extensions
- RAM-only cache
- User-agent spoofing

### 8. VPN Features
- Multiple protocol support
- Automatic reconnect
- Traffic obfuscation
- Bridge mode support

### 9. Shutdown Sequence
1. Stop all processes
2. Disconnect VPN
3. Clear network buffers
4. Overwrite all allocated memory (3 passes)
5. Clear CPU caches
6. Final random overwrite of all RAM

## Questions:

1. **Scope**: Should we start with just the core VM and memory management, or include networking from the start?
2. **Browser Complexity**: How minimal? Text-only like Lynx, or basic HTML/CSS?
3. **VPN Priority**: OpenVPN, WireGuard, or custom protocol?
4. **Platform**: Pure Rust, or allow C dependencies for networking?
5. **Testing**: How to verify amnesiac properties?

This is quite ambitious - should we start with a simpler proof-of-concept that demonstrates the amnesiac memory management first?
