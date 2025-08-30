# Roadmap: Implementing Real VPN in Amnesiac VM

## Overview
Steps to upgrade our proof-of-concept VPN to connect to real VPN servers.

## Phase 1: Network Bridge (1-2 weeks)
Replace our simulated network with real networking:

```rust
// Instead of:
let content = "fake html";

// We need:
use tokio::net::TcpStream;
let mut stream = TcpStream::connect("93.184.216.34:443").await?;
```

### Required Changes:
1. **Add async runtime**: 
   ```toml
   tokio = { version = "1", features = ["full"] }
   ```

2. **Create TAP interface** (requires sudo):
   ```rust
   use tun_tap::{Iface, Mode};
   let iface = Iface::new("amnesiac0", Mode::Tap)?;
   ```

3. **Bridge VM to host network**:
   ```rust
   // Route packets from VM through host
   let packet = vm_network.recv_packet();
   host_socket.send_to(&packet.data, real_destination)?;
   ```

## Phase 2: Real VPN Protocols (2-3 weeks)

### Option A: OpenVPN Protocol
```rust
// Dependencies
openvpn-rs = "0.1"  // Would need to create this

// Implementation
pub struct RealOpenVpnClient {
    control_channel: TlsStream,
    data_channel: AesCipher,
    // ... real protocol implementation
}
```

### Option B: WireGuard Protocol (Simpler)
```rust
// Dependencies
boringtun = "0.5"  // WireGuard userspace implementation

// Implementation
use boringtun::noise::{Tunn, TunnResult};
let wg = Tunn::new(
    private_key,
    peer_public_key,
    preshared_key,
    keep_alive,
    index,
)?;
```

## Phase 3: TLS/Crypto (1 week)
Replace XOR with real encryption:

```rust
// Current (demo):
*byte ^= session_key[i % 32];

// Real implementation:
use ring::aead::{Aes256Gcm, SealingKey};
let key = SealingKey::new(&AES_256_GCM, &key_bytes)?;
key.seal_in_place_append_tag(nonce, aad, &mut data)?;
```

## Phase 4: Configuration Support (1 week)
Parse real VPN config files:

```rust
pub struct VpnConfig {
    server: String,
    port: u16,
    protocol: Protocol,
    ca_cert: Vec<u8>,
    client_cert: Option<Vec<u8>>,
    auth_user: Option<String>,
    auth_pass: Option<String>,
}

impl VpnConfig {
    pub fn from_ovpn_file(path: &str) -> Result<Self> {
        // Parse .ovpn configuration
    }
}
```

## Example: Minimal Real VPN Connection

```rust
// Simple WireGuard connection in VM
pub async fn connect_real_vpn() -> Result<(), Error> {
    // 1. Load configuration
    let config = VpnConfig::from_file("wg0.conf")?;
    
    // 2. Create tunnel interface
    let tunnel = create_tun_interface()?;
    
    // 3. Initialize WireGuard
    let wg = WireGuard::new(
        config.private_key,
        config.endpoint,
        config.public_key,
    )?;
    
    // 4. Start packet processing
    tokio::spawn(async move {
        loop {
            // Receive from tunnel
            let packet = tunnel.recv().await?;
            
            // Encrypt and send
            let encrypted = wg.encrypt(packet)?;
            socket.send_to(&encrypted, config.endpoint).await?;
        }
    });
    
    Ok(())
}
```

## Challenges & Requirements

### 1. **Elevated Privileges**
- Creating TUN/TAP interfaces requires root/admin
- Modifying routing tables needs sudo
- Solution: Use capability-based security or run specific parts with sudo

### 2. **Platform Differences**
- macOS: Use `utun` interfaces
- Linux: Use `/dev/net/tun`
- Windows: Use WinTUN

### 3. **Dependencies**
```toml
[dependencies]
# Networking
tokio = { version = "1", features = ["full"] }
tun = "0.5"  # TUN/TAP support

# Crypto
ring = "0.16"  # Crypto primitives
rustls = "0.21"  # TLS

# VPN Protocols (would need to implement or find crates)
# boringtun = "0.5"  # WireGuard userspace
```

## Quick Start: Test with Real VPN

For testing, you could modify just the network bridge:

```rust
// In host_network_bridge.rs
impl HostNetworkBridge {
    pub async fn forward_to_real_vpn(&mut self) -> Result<()> {
        // Get packet from VM
        let packet = self.vm_network.get_packet()?;
        
        // Send to real VPN server
        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        socket.send_to(&packet.data, "your.vpn.server:1194").await?;
        
        Ok(())
    }
}
```

## Recommended Approach

1. **Start with WireGuard**: It's simpler than OpenVPN
2. **Use existing Rust crates**: `boringtun` for WireGuard protocol
3. **Test locally first**: Set up a local WireGuard server for testing
4. **Add gradually**: Start with UDP packets, then add encryption

## Security Considerations

1. **Key Management**: Store keys in VM secure memory only
2. **DNS Leaks**: Ensure all DNS goes through VPN
3. **Kill Switch**: Must work at VM level, not rely on host OS
4. **Audit**: Real VPN code should be audited before production use

Would you like me to start implementing any of these components?
