# Amnesiac VM

A privacy-focused virtual machine implementation in Rust that runs a secure browser and VPN client entirely in memory, ensuring all data is securely cleared on shutdown, leaving no traces.

## Features

### ✅ Core Components (Phase 1)
1. **RAM-only Memory Allocator**
   - All allocations in RAM only, no disk/swap usage
   - Secure memory pool with size limits
   - Zero-initialization of all memory

2. **Secure Memory Clearing on Shutdown**
   - 4-pass secure erase (random → 0xFF → 0x00 → random)
   - Automatic clearing via Drop trait
   - Verified cleanup with memory integrity checks

3. **Basic Process Isolation**
   - Each process has isolated memory space
   - Segmented memory (stack, heap, code, data)
   - Bounds checking on all memory operations
   - Stack overflow/underflow protection

4. **Proof-of-Concept Demonstrations**
   - Basic VM with process management
   - Enhanced memory system with debugging tools
   - Full browser + VPN running inside VM

### 🌐 Network Stack (VM-Internal)
- **Virtual NIC**: MAC randomization, packet queuing
- **TCP/IP Stack**: Basic implementation in userspace
- **Routing Table**: VM-level packet routing
- **DNS Cache**: Temporary hostname resolution

### 🔒 VPN Client (Runs in VM)
- **Simple VPN Protocol**: Encryption for all traffic
- **Kill Switch**: Blocks all non-VPN traffic at VM level
- **DNS Leak Protection**: Forces VPN DNS servers
- **Secure Key Storage**: All keys in VM memory only

### 🌍 Web Browser (Runs in VM)
- **HTTPS Only**: Enforced secure connections
- **No JavaScript**: Prevents code execution attacks
- **No Cookies/Storage**: True stateless browsing
- **Terminal UI**: Lightweight text-based interface
- **VPN Integration**: All traffic through VPN tunnel

## Security Properties

1. **No Disk Writes**: All operations happen in RAM
2. **Secure Erasure**: Memory is overwritten multiple times before deallocation
3. **Guaranteed Cleanup**: Drop trait ensures cleanup even on panic
4. **Memory Isolation**: Processes have separate memory spaces

## Usage

```bash
# Build the project
cargo build

# Run different demos
cargo run              # Basic VM demo
cargo run -- --enhanced   # Enhanced memory management demo
cargo run -- --poc        # Browser + VPN proof-of-concept

# Run tests
cargo test
```

## Example Output

### Basic Demo (`cargo run`)
```
=== AMNESIAC VM DEMO ===
A privacy-focused VM that leaves no traces

VM initialized with 64MB of secure memory

--- Creating demo processes ---
✓ Browser process created (PID: 1)
✓ VPN client process created (PID: 2)
✓ Network manager process created (PID: 3)

--- Memory Statistics ---
Total memory: 64.00 MB
Used memory:  1.75 MB (2.7%)
Free memory:  62.25 MB
```

### Browser + VPN POC (`cargo run -- --poc`)
```
=== AMNESIAC VM PROOF-OF-CONCEPT ===
Demonstrating Browser + VPN running inside VM

✓ VM initialized with 128MB secure memory
✓ Virtual network stack created
  - Virtual NIC: 10.0.0.2/24
  - Gateway: 10.0.0.1

[VPN] Connecting to 198.51.100.1:1194
[VPN] Handshake complete
[VPN] Connected! Tunnel IP: 10.8.0.2
[VPN] Kill switch enabled - all traffic through VPN

┌─[Amnesiac Browser]─────────────────────────────┐
│ URL: https://example.com                       │
├────────────────────────────────────────────────┤
│                                                │
│ Example Domain                                 │
│                                                │
│ This domain is for use in illustrative        │
│ examples in documents.                         │
│                                                │
├────────────────────────────────────────────────┤
│ [n]avigate [b]ack [r]efresh [q]uit            │
└────────────────────────────────────────────────┘

[Browser] All traffic routed through VPN tunnel
```

## Architecture

```
┌─────────────────────────────────────────┐
│         Host Operating System           │
├─────────────────────────────────────────┤
│         Amnesiac VM (Rust)              │
│  ┌───────────────────────────────────┐  │
│  │    Secure Memory Pool             │  │
│  ├───────────────────────────────────┤  │
│  │  Process 1: VPN Client            │  │
│  │  - Encryption & tunneling         │  │
│  │  - Kill switch enabled            │  │
│  ├───────────────────────────────────┤  │
│  │  Process 2: Web Browser           │  │
│  │  - HTTPS only                     │  │
│  │  - Routes through VPN             │  │
│  ├───────────────────────────────────┤  │
│  │  VM Network Stack                 │  │
│  │  - Virtual NIC (10.0.0.2/24)     │  │
│  │  - TCP/IP in userspace           │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
```

## What's Implemented

- ✅ **Phase 1**: Core memory management with secure clearing
- ✅ **Phase 2**: Enhanced memory with segmentation and debugging
- ✅ **Phase 3**: VM network stack with virtual NIC
- ✅ **Phase 4**: VPN client running in VM
- ✅ **Phase 5**: Web browser running in VM
- ✅ **Phase 6**: Full integration demo

## Future Enhancements

1. **Real Networking**: Full TCP/IP stack, real TLS/SSL
2. **Better Browser**: HTML5 parser, CSS rendering
3. **Real VPN Protocols**: OpenVPN, WireGuard
4. **Performance**: JIT compilation, hardware acceleration
5. **Additional Apps**: Encrypted messaging, Bitcoin wallet

## Testing

The project includes tests for:
- Secure memory allocation and clearing
- Memory pool management
- Process creation and termination

## Notes

- This is a proof-of-concept implementation focusing on the memory management aspect
- Production use would require additional security hardening
- The multi-pass erase pattern provides defense against memory forensics
- All operations are performed in userspace (no kernel modules required)
