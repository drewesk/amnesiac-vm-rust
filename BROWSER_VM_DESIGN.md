# Browser Component for Amnesiac VM

## Overview
A minimal web browser that runs as a process inside our amnesiac VM, using the VM's network stack and memory management.

## Architecture Within VM

### 1. Browser Process Structure

```rust
pub struct VmBrowser {
    // Process context in VM
    process_id: u32,
    process_memory: ProcessMemory,
    
    // Browser components
    http_client: VmHttpClient,
    html_parser: VmHtmlParser,
    renderer: VmRenderer,
    
    // Navigation state
    current_url: Option<String>,
    history: VecDeque<String>, // RAM only, limited size
    
    // Network stack reference
    vm_network: Arc<RwLock<VmNetworkStack>>,
}
```

### 2. VM HTTP Client

```rust
pub struct VmHttpClient {
    // Uses VM's TCP stack
    tcp_stack: Arc<RwLock<TcpStack>>,
    
    // TLS implementation in VM
    tls_engine: VmTlsEngine,
    
    // Connection pool (in VM memory)
    connections: HashMap<String, VmTcpConnection>,
    
    // Request builder
    request_builder: HttpRequestBuilder,
}

impl VmHttpClient {
    /// Make HTTP request through VM network stack
    pub async fn get(&mut self, url: &str) -> Result<HttpResponse, BrowserError> {
        // Parse URL
        let parsed = parse_url(url)?;
        
        // DNS lookup through VM resolver
        let ip = self.resolve_host(&parsed.host).await?;
        
        // Create connection through VM TCP stack
        let conn = self.tcp_stack.write().unwrap()
            .connect(SocketAddr::new(ip, parsed.port))?;
        
        // TLS handshake if HTTPS
        if parsed.scheme == "https" {
            self.tls_engine.handshake(&mut conn)?;
        }
        
        // Send HTTP request
        let request = self.request_builder
            .get(&parsed.path)
            .host(&parsed.host)
            .build()?;
            
        conn.send(request.as_bytes())?;
        
        // Read response
        let response = self.read_response(&mut conn)?;
        
        Ok(response)
    }
}
```

### 3. HTML Parser in VM

```rust
pub struct VmHtmlParser {
    // Allocate parser data in VM heap
    heap_allocator: HeapAllocator,
    
    // Simplified DOM structure
    dom_nodes: Vec<DomNode>,
    
    // Security restrictions
    allowed_tags: &'static [&'static str],
}

pub struct DomNode {
    tag: CompactString, // Memory efficient string
    attrs: SmallVec<[(CompactString, CompactString); 4]>,
    children: Vec<NodeId>,
    text: Option<CompactString>,
}

impl VmHtmlParser {
    /// Parse HTML in VM memory
    pub fn parse(&mut self, html: &str) -> Result<DocumentId, ParseError> {
        // Allocate working buffer in VM heap
        let buffer = self.heap_allocator.alloc(html.len())?;
        
        // Copy HTML to VM memory
        unsafe {
            ptr::copy_nonoverlapping(
                html.as_ptr(),
                buffer,
                html.len()
            );
        }
        
        // Parse with security restrictions
        let doc = self.parse_restricted(buffer, html.len())?;
        
        Ok(doc)
    }
}
```

### 4. Terminal Renderer in VM

```rust
pub struct VmRenderer {
    // Output buffer in VM memory
    output_buffer: Vec<char>,
    
    // Rendering context
    viewport_width: u16,
    viewport_height: u16,
    
    // Style engine (minimal)
    styles: SimpleStyleEngine,
}

impl VmRenderer {
    /// Render DOM to terminal output
    pub fn render(&mut self, dom: &Document) -> String {
        self.output_buffer.clear();
        
        // Walk DOM tree
        self.render_node(dom.root(), 0, 0);
        
        // Convert to string
        self.output_buffer.iter().collect()
    }
    
    fn render_node(&mut self, node: NodeId, x: u16, y: u16) {
        match node.tag() {
            "h1" => self.render_heading(node, 1),
            "p" => self.render_paragraph(node),
            "a" => self.render_link(node),
            _ => self.render_text(node),
        }
    }
}
```

### 5. Browser Process Main Loop

```rust
/// Browser process entry point in VM
pub fn browser_process_main(
    process_memory: &mut ProcessMemory,
    vm_network: Arc<RwLock<VmNetworkStack>>,
    vm_display: Arc<RwLock<VmDisplay>>,
) -> Result<(), ProcessError> {
    // Initialize browser in process memory
    let browser = VmBrowser::new(process_memory, vm_network.clone())?;
    
    // Main browser loop
    loop {
        // Check for user input
        if let Some(cmd) = process_memory.recv_command()? {
            match cmd {
                BrowserCommand::Navigate(url) => {
                    browser.navigate(&url).await?;
                }
                BrowserCommand::Back => {
                    browser.go_back()?;
                }
                BrowserCommand::Refresh => {
                    browser.refresh().await?;
                }
                BrowserCommand::Quit => break,
            }
        }
        
        // Render current page
        if browser.needs_render() {
            let output = browser.render()?;
            vm_display.write().unwrap().update(output);
        }
        
        // Yield CPU
        vm_yield();
    }
    
    // Clean shutdown
    browser.shutdown();
    Ok(())
}
```

### 6. VM Display System

```rust
/// Virtual display for VM processes
pub struct VmDisplay {
    // Display buffer
    buffer: Vec<Vec<char>>,
    width: u16,
    height: u16,
    
    // Cursor position
    cursor_x: u16,
    cursor_y: u16,
    
    // Update flag
    needs_refresh: bool,
}

impl VmDisplay {
    /// Update display with browser output
    pub fn update(&mut self, content: String) {
        self.clear();
        
        // Parse ANSI codes for formatting
        for line in content.lines() {
            self.write_line(line);
        }
        
        self.needs_refresh = true;
    }
    
    /// Get display buffer for host rendering
    pub fn get_buffer(&self) -> &[Vec<char>] {
        &self.buffer
    }
}
```

### 7. Security Features in VM Browser

```rust
pub struct BrowserSecurityPolicy {
    // No JavaScript - enforced at parse time
    allow_scripts: bool, // Always false
    
    // No external resources
    allow_external_resources: bool,
    
    // HTTPS only mode
    https_only: bool,
    
    // Content Security Policy
    csp: ContentSecurityPolicy,
}

impl BrowserSecurityPolicy {
    /// Apply security policy to request
    pub fn filter_request(&self, url: &str) -> Result<(), SecurityError> {
        // Check HTTPS only
        if self.https_only && !url.starts_with("https://") {
            return Err(SecurityError::HttpsRequired);
        }
        
        // Check domain whitelist
        if !self.is_domain_allowed(url) {
            return Err(SecurityError::DomainBlocked);
        }
        
        Ok(())
    }
}
```

## Integration with VPN

```rust
impl VmBrowser {
    /// Configure browser to use VPN
    pub fn use_vpn(&mut self, vpn_available: bool) {
        if vpn_available {
            // Route all traffic through VPN tunnel
            self.http_client.set_route("tun0");
        } else {
            // Direct connection (if allowed by policy)
            self.http_client.set_route("eth0");
        }
    }
}
```

## Memory Usage in VM

```
Browser Process Memory Layout:
┌─────────────────────────┐
│  Code Segment (64KB)    │ - Browser logic
├─────────────────────────┤
│  Stack (256KB)          │ - Function calls
├─────────────────────────┤
│  Heap (2MB)             │ - DOM, cache
├─────────────────────────┤
│  Data Segment (128KB)   │ - Static data
└─────────────────────────┘

Heap Usage:
- DOM Tree: ~500KB max
- HTTP Cache: ~1MB max
- TLS Buffers: ~256KB
- Render Buffer: ~256KB
```

## Example Terminal Output

```
┌─[Amnesiac Browser - VM Process #2]─────────────┐
│ URL: https://example.com                       │
├────────────────────────────────────────────────┤
│                                                │
│  Example Domain                                │
│  ==============                                │
│                                                │
│  This domain is for use in illustrative       │
│  examples in documents.                        │
│                                                │
│  > More information...                         │
│                                                │
├────────────────────────────────────────────────┤
│ [b]ack [f]orward [r]efresh [q]uit | VPN: ON   │
└────────────────────────────────────────────────┘
```

## Host Interface

```rust
/// Bridge to display VM browser on host terminal
pub struct BrowserHostBridge {
    // VM reference
    vm: Arc<AmnesiacVM>,
    
    // Terminal on host
    terminal: Terminal,
}

impl BrowserHostBridge {
    /// Run browser interface on host
    pub fn run(&mut self) -> Result<(), Error> {
        loop {
            // Get display buffer from VM
            let display = self.vm.get_display_buffer()?;
            
            // Render to host terminal
            self.terminal.clear()?;
            self.terminal.draw(display)?;
            
            // Get user input
            if let Some(input) = self.terminal.read_input()? {
                // Send command to VM browser process
                self.vm.send_browser_command(input)?;
            }
            
            // Check if VM is still running
            if !self.vm.is_running() {
                break;
            }
        }
        
        Ok(())
    }
}
```

## Advantages

1. **Complete Isolation**: Browser runs in VM memory
2. **No Host Browser**: No Chrome/Firefox needed
3. **Controlled Network**: All traffic through VM stack
4. **Memory Safety**: Browser crashes don't affect host
5. **True Amnesia**: Everything cleared with VM

## Implementation Priority

1. Basic HTTP client in VM
2. Simple HTML parser
3. Terminal renderer
4. VPN integration
5. Security policies
