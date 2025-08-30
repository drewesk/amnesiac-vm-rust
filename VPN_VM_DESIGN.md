# VPN Client for Amnesiac VM

## Overview
A VPN client that runs entirely within our amnesiac VM's memory space, providing network isolation and encryption without touching the host OS.

## Architecture Within VM

### 1. VM Network Stack

```rust
pub struct VmNetworkStack {
    // Virtual network interface inside VM
    virtual_nic: VirtualNIC,
    
    // TCP/IP implementation in userspace
    tcp_stack: TcpStack,
    udp_stack: UdpStack,
    
    // Routing table (VM internal)
    routing_table: RoutingTable,
    
    // DNS resolver (VM internal)
    dns_resolver: VmDnsResolver,
    
    // Memory from VM pool
    memory_pool: Arc<SecureMemoryPool>,
}

pub struct VirtualNIC {
    // MAC address (randomized)
    mac_address: [u8; 6],
    
    // IP configuration
    ip_address: IpAddr,
    netmask: IpAddr,
    gateway: IpAddr,
    
    // Packet queues in VM memory
    tx_queue: VecDeque<Packet>,
    rx_queue: VecDeque<Packet>,
}
```

### 2. VPN Client in VM Process

```rust
pub struct VmVpnClient {
    // Runs as a process in our VM
    process_id: u32,
    process_memory: ProcessMemory,
    
    // VPN protocol implementation
    protocol: VmVpnProtocol,
    
    // Virtual tunnel interface
    tunnel: VmTunnelInterface,
    
    // Encryption context
    crypto_context: CryptoContext,
}

pub enum VmVpnProtocol {
    SimpleVPN(SimpleVpnImpl),     // Our own simple protocol
    WireGuardLite(WgLiteImpl),    // Simplified WireGuard
}
```

### 3. Simple VPN Protocol Implementation

```rust
/// Simplified VPN protocol that runs entirely in VM memory
pub struct SimpleVpnImpl {
    // Connection state
    state: VpnState,
    
    // Server configuration
    server_endpoint: SocketAddr,
    
    // Keys (stored in secure VM memory)
    client_key: [u8; 32],
    server_key: [u8; 32],
    session_key: Option<[u8; 32]>,
    
    // Packet encryption/decryption
    cipher: AeadCipher,
}

impl SimpleVpnImpl {
    /// Establish VPN connection through VM's network stack
    pub fn connect(&mut self, vm_net: &mut VmNetworkStack) -> Result<(), VpnError> {
        // 1. Create TCP connection through VM network stack
        let socket = vm_net.tcp_stack.connect(self.server_endpoint)?;
        
        // 2. Perform handshake
        self.handshake(&socket)?;
        
        // 3. Establish encrypted tunnel
        self.establish_tunnel(vm_net)?;
        
        Ok(())
    }
    
    /// Process packet through VPN tunnel
    pub fn process_packet(&mut self, packet: &mut Packet) -> Result<(), VpnError> {
        match self.state {
            VpnState::Connected => {
                // Encrypt outgoing packet
                self.encrypt_packet(packet)?;
                Ok(())
            }
            _ => Err(VpnError::NotConnected),
        }
    }
}
```

### 4. VM-Internal Tunnel Interface

```rust
pub struct VmTunnelInterface {
    // Virtual interface within VM
    interface_id: u32,
    
    // Tunnel configuration
    local_ip: IpAddr,
    remote_ip: IpAddr,
    mtu: u16,
    
    // Packet processing
    encap_queue: VecDeque<Packet>,
    decap_queue: VecDeque<Packet>,
}

impl VmTunnelInterface {
    /// Route packet through tunnel
    pub fn send_packet(&mut self, packet: Packet) -> Result<(), VpnError> {
        // Add VPN headers
        let encapsulated = self.encapsulate(packet)?;
        
        // Queue for transmission
        self.encap_queue.push_back(encapsulated);
        
        Ok(())
    }
    
    /// Receive packet from tunnel
    pub fn recv_packet(&mut self) -> Option<Packet> {
        self.decap_queue.pop_front()
    }
}
```

### 5. VM Process Integration

```rust
/// VPN process that runs inside our VM
pub fn vpn_process_main(
    process_memory: &mut ProcessMemory,
    vm_network: Arc<RwLock<VmNetworkStack>>,
) -> Result<(), ProcessError> {
    // Allocate VPN client in process memory
    let vpn_client_addr = process_memory.allocate_heap(
        size_of::<VmVpnClient>()
    )?;
    
    // Initialize VPN client
    let vpn_client = unsafe {
        &mut *(vpn_client_addr as *mut VmVpnClient)
    };
    
    // Main VPN loop
    loop {
        // Check for incoming packets
        let packet = vm_network.read().unwrap()
            .virtual_nic.rx_queue.pop_front();
        
        if let Some(mut pkt) = packet {
            // Process through VPN
            vpn_client.process_packet(&mut pkt)?;
            
            // Send encrypted packet
            vm_network.write().unwrap()
                .virtual_nic.tx_queue.push_back(pkt);
        }
        
        // Check for control messages
        if process_memory.has_message() {
            let msg = process_memory.recv_message()?;
            match msg {
                VpnMessage::Connect(config) => {
                    vpn_client.connect(config)?;
                }
                VpnMessage::Disconnect => {
                    vpn_client.disconnect()?;
                }
                VpnMessage::Shutdown => break,
            }
        }
        
        // Yield to other VM processes
        vm_yield();
    }
    
    Ok(())
}
```

### 6. Host Bridge Interface

```rust
/// Bridge between VM network and host network
pub struct HostNetworkBridge {
    // TAP interface on host (optional)
    host_tap: Option<TapInterface>,
    
    // Direct socket on host
    host_socket: UdpSocket,
    
    // VM network reference
    vm_network: Arc<RwLock<VmNetworkStack>>,
}

impl HostNetworkBridge {
    /// Forward packets between VM and host
    pub fn forward_packets(&mut self) -> Result<(), BridgeError> {
        // VM -> Host
        if let Some(packet) = self.get_vm_packet() {
            self.send_to_host(packet)?;
        }
        
        // Host -> VM
        if let Some(packet) = self.receive_from_host()? {
            self.send_to_vm(packet)?;
        }
        
        Ok(())
    }
}
```

### 7. Security Features in VM

```rust
pub struct VmSecurityPolicy {
    // Kill switch (VM internal)
    kill_switch_enabled: bool,
    
    // Allowed destinations (VM routing)
    allowed_routes: Vec<IpNetwork>,
    
    // DNS filtering
    dns_whitelist: HashSet<String>,
}

impl VmSecurityPolicy {
    /// Apply kill switch - block all non-VPN traffic in VM
    pub fn enable_kill_switch(&mut self, vm_net: &mut VmNetworkStack) {
        // Clear all routes except VPN
        vm_net.routing_table.clear();
        vm_net.routing_table.add_route(
            Route::new("0.0.0.0/0", "tun0")
        );
        
        self.kill_switch_enabled = true;
    }
}
```

## Integration with Browser in VM

```rust
/// Browser process that uses VPN
pub fn browser_process_main(
    process_memory: &mut ProcessMemory,
    vm_network: Arc<RwLock<VmNetworkStack>>,
) -> Result<(), ProcessError> {
    let browser = VmBrowser::new(process_memory)?;
    
    // All browser traffic goes through VM network stack
    // which routes through VPN if connected
    browser.set_network_stack(vm_network);
    
    // Browser main loop
    browser.run()?;
    
    Ok(())
}
```

## Memory Layout in VM

```
VM Memory Space:
┌─────────────────────────┐
│  VPN Process Memory     │
├─────────────────────────┤
│  - Code Segment         │
│  - Stack (crypto ops)   │
│  - Heap (packet buffer) │
│  - Data (keys, config)  │
├─────────────────────────┤
│  Network Stack Memory   │
├─────────────────────────┤
│  - Packet Buffers       │
│  - Routing Tables       │
│  - Socket States        │
├─────────────────────────┤
│  Browser Process Memory │
└─────────────────────────┘
```

## Simple VPN Protocol Specification

```
1. Handshake:
   Client -> Server: CLIENT_HELLO + Random Nonce
   Server -> Client: SERVER_HELLO + Random Nonce + DH Public Key
   Client -> Server: DH Public Key + Auth Token
   Server -> Client: SESSION_ESTABLISHED + Session ID

2. Data Transfer:
   Header: [Session ID][Sequence Num][Length]
   Payload: AEAD_Encrypt(Data, Session_Key, Nonce)

3. Keepalive:
   Every 30s: PING packet through tunnel

4. Teardown:
   Client -> Server: DISCONNECT + Session ID
```

## Advantages of VM-Internal VPN

1. **Complete Isolation**: VPN runs inside VM memory
2. **No Host Traces**: No VPN software on host OS
3. **Secure Keys**: All keys in VM secure memory
4. **Clean Shutdown**: Everything wiped with VM
5. **Platform Independent**: Same code for all hosts

## Implementation Plan

### Phase 1: VM Network Stack
- Implement basic TCP/IP in userspace
- Virtual NIC with packet queues
- Simple routing table

### Phase 2: Simple VPN Protocol
- Basic handshake and encryption
- Tunnel interface in VM
- Packet encapsulation

### Phase 3: Integration
- VPN process in VM
- Browser using VPN
- Host bridge for external connectivity

### Phase 4: Security Features
- Kill switch in VM
- DNS leak protection
- Secure key storage
