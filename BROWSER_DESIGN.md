# Amnesiac Browser Component Design

## Overview
A minimal, secure web browser that runs entirely in RAM with no persistent storage, designed for privacy-critical applications.

## Core Architecture

### 1. Browser Engine Components

```rust
pub struct AmnesiacBrowser {
    // Core components
    network_client: SecureHttpClient,
    html_parser: HtmlParser,
    css_parser: CssParser,
    render_engine: RenderEngine,
    
    // Security components
    content_filter: ContentFilter,
    script_blocker: ScriptBlocker,
    
    // Memory management
    memory_pool: Arc<SecureMemoryPool>,
    cache: RamOnlyCache,
}
```

### 2. Network Layer

#### Secure HTTP Client
```rust
pub struct SecureHttpClient {
    // TLS 1.3 only
    tls_config: TlsConfig,
    
    // DNS over HTTPS
    dns_resolver: DoHResolver,
    
    // Connection pooling (RAM only)
    connection_pool: HashMap<String, SecureConnection>,
    
    // Request filtering
    request_filter: RequestFilter,
}

impl SecureHttpClient {
    pub async fn get(&self, url: &str) -> Result<Response, BrowserError> {
        // Validate URL
        self.validate_url(url)?;
        
        // Check against blocklist
        self.request_filter.check(url)?;
        
        // Resolve DNS over HTTPS
        let ip = self.dns_resolver.resolve(url).await?;
        
        // Establish TLS connection
        let conn = self.establish_tls(ip).await?;
        
        // Send request with privacy headers
        self.send_request(conn, url).await
    }
}
```

### 3. HTML/CSS Parsing

#### Minimal HTML Parser
```rust
pub struct HtmlParser {
    // Parse only safe subset of HTML
    allowed_tags: HashSet<&'static str>,
    
    // No JavaScript parsing
    script_enabled: bool, // Always false
    
    // Memory-efficient DOM
    dom_builder: DomBuilder,
}

pub struct DomNode {
    tag: String,
    attributes: HashMap<String, String>,
    children: Vec<DomNode>,
    text: Option<String>,
}
```

#### CSS Parser (Basic)
```rust
pub struct CssParser {
    // Support only basic CSS
    supported_properties: HashSet<&'static str>,
    
    // No external stylesheets
    inline_only: bool,
}
```

### 4. Rendering Engine

```rust
pub struct RenderEngine {
    // Terminal-based rendering
    terminal_renderer: TerminalRenderer,
    
    // Or simple GUI
    gui_renderer: Option<SimpleGuiRenderer>,
    
    // Layout engine
    layout_engine: SimpleLayoutEngine,
}

impl RenderEngine {
    pub fn render_to_terminal(&self, dom: &DomNode) -> String {
        // Convert DOM to terminal-friendly output
        // Support basic formatting (bold, links, etc.)
    }
}
```

### 5. Security Features

#### Content Security Policy
```rust
pub struct ContentFilter {
    // Block all scripts
    block_scripts: bool, // Always true
    
    // Block external resources
    block_external: bool, // Configurable
    
    // Allowed domains whitelist
    allowed_domains: HashSet<String>,
    
    // Content type filtering
    allowed_content_types: HashSet<&'static str>,
}
```

#### Privacy Headers
```rust
const PRIVACY_HEADERS: &[(&str, &str)] = &[
    ("User-Agent", "Mozilla/5.0 (X11; Linux x86_64)"),
    ("Accept-Language", "en-US,en;q=0.9"),
    ("DNT", "1"),
    ("Sec-GPC", "1"),
];
```

### 6. RAM-Only Cache

```rust
pub struct RamOnlyCache {
    // Fixed-size cache
    max_size: usize,
    
    // LRU eviction
    entries: LinkedHashMap<String, CacheEntry>,
    
    // No disk writes
    persistent: bool, // Always false
}

impl Drop for RamOnlyCache {
    fn drop(&mut self) {
        // Secure clear all cached data
        for (_, entry) in self.entries.iter_mut() {
            entry.secure_clear();
        }
    }
}
```

## User Interface Options

### 1. Terminal UI (Primary)
```
┌─────────────────────────────────────────────────┐
│ [https://example.com]                    [Go]   │
├─────────────────────────────────────────────────┤
│                                                 │
│  Example Domain                                 │
│  ═════════════                                  │
│                                                 │
│  This domain is for use in illustrative        │
│  examples in documents.                         │
│                                                 │
│  [More information...]                          │
│                                                 │
├─────────────────────────────────────────────────┤
│ [←] [→] [↻] [X] | Secure | No Scripts          │
└─────────────────────────────────────────────────┘
```

### 2. Minimal GUI (Optional)
- GTK or similar lightweight toolkit
- No browser chrome beyond essentials
- No bookmarks, history, or downloads

## API Design

```rust
// Simple browser API
impl AmnesiacBrowser {
    pub fn new(memory_pool: Arc<SecureMemoryPool>) -> Self;
    
    pub async fn navigate(&mut self, url: &str) -> Result<(), BrowserError>;
    
    pub fn render(&self) -> String;
    
    pub fn back(&mut self) -> Result<(), BrowserError>;
    
    pub fn forward(&mut self) -> Result<(), BrowserError>;
    
    pub fn refresh(&mut self) -> Result<(), BrowserError>;
    
    pub fn shutdown(&mut self);
}
```

## Security Constraints

1. **No JavaScript**: Prevents most web-based attacks
2. **No Cookies**: No tracking between sessions
3. **No Local Storage**: Everything in RAM
4. **No Downloads**: Prevents data exfiltration
5. **No Plugins**: Reduces attack surface
6. **HTTPS Only**: Encrypted connections required
7. **No WebRTC**: Prevents IP leaks

## Memory Management

- All browser data stored in secure memory pool
- Automatic cleanup on navigation
- Full memory wipe on shutdown
- No swap file usage

## Performance Considerations

- Lightweight HTML/CSS parsing
- No complex layouts (flexbox, grid)
- Limited image support (optional)
- Text-focused browsing
- Fast page loads due to no JS

## Implementation Phases

### Phase 1: Core HTTP Client
- TLS 1.3 support
- DNS over HTTPS
- Basic request/response handling

### Phase 2: HTML Parser
- Safe subset of HTML
- DOM construction
- Text extraction

### Phase 3: Terminal Renderer
- Convert DOM to terminal output
- Basic formatting
- Link navigation

### Phase 4: Security Features
- Content filtering
- Domain whitelist
- Privacy headers

## Dependencies

```toml
[dependencies]
# Networking
reqwest = { version = "0.11", features = ["rustls-tls"] }
rustls = "0.21"

# HTML/CSS Parsing
html5ever = "0.26"
selectors = "0.24"

# Terminal UI
crossterm = "0.26"
tui = "0.19"

# Async runtime
tokio = { version = "1", features = ["full"] }
```

## Example Usage

```rust
// Create browser with VPN tunnel
let browser = AmnesiacBrowser::new(memory_pool.clone());

// Set VPN as proxy
browser.set_proxy(vpn_tunnel.proxy_url());

// Navigate to site
browser.navigate("https://example.com").await?;

// Display in terminal
println!("{}", browser.render());

// Clean shutdown
browser.shutdown();
```
