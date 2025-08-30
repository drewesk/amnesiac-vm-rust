use crate::network::{VmNetworkStack, Packet, Protocol};
use crate::memory_v2::{ProcessMemory, MemoryRegion};
use std::sync::{Arc, RwLock};
use std::net::{IpAddr, SocketAddr};
use std::collections::VecDeque;

/// Simple browser for VM
pub struct VmBrowser {
    // Process info
    process_id: u32,
    
    // Current page
    current_url: Option<String>,
    current_content: Option<String>,
    
    // Navigation history (limited)
    history: VecDeque<String>,
    
    // Network stack reference
    network_stack: Arc<RwLock<VmNetworkStack>>,
    
    // Security settings
    https_only: bool,
    block_scripts: bool,
}

impl VmBrowser {
    pub fn new(process_id: u32, network_stack: Arc<RwLock<VmNetworkStack>>) -> Self {
        VmBrowser {
            process_id,
            current_url: None,
            current_content: None,
            history: VecDeque::with_capacity(10),
            network_stack,
            https_only: true,
            block_scripts: true,
        }
    }
    
    /// Navigate to URL
    pub fn navigate(&mut self, url: &str) -> Result<(), BrowserError> {
        println!("[Browser] Navigating to: {}", url);
        
        // Security check
        if self.https_only && !url.starts_with("https://") {
            return Err(BrowserError::HttpsRequired);
        }
        
        // Parse URL
        let (host, path) = self.parse_url(url)?;
        
        // DNS lookup
        let ip = {
            let mut net = self.network_stack.write().unwrap();
            net.dns_lookup(&host)?
        };
        
        println!("[Browser] Resolved {} to {}", host, ip);
        
        // Fetch content
        let content = self.fetch_page(&host, &path, ip)?;
        
        // Update state
        self.current_url = Some(url.to_string());
        self.current_content = Some(content);
        
        // Add to history
        if self.history.len() >= 10 {
            self.history.pop_front();
        }
        self.history.push_back(url.to_string());
        
        Ok(())
    }
    
    /// Render current page to terminal
    pub fn render(&self) -> String {
        let mut output = String::new();
        
        // Header
        output.push_str("┌─[Amnesiac Browser]────────────────────────────┐\n");
        
        // URL bar
        if let Some(url) = &self.current_url {
            output.push_str(&format!("│ URL: {:<41} │\n", url));
        } else {
            output.push_str("│ URL: about:blank                              │\n");
        }
        
        output.push_str("├────────────────────────────────────────────────┤\n");
        
        // Content
        if let Some(content) = &self.current_content {
            // Simple HTML parsing for demo
            let lines = self.parse_html(content);
            for line in lines.iter().take(15) {
                output.push_str(&format!("│ {:<46} │\n", line));
            }
        } else {
            output.push_str("│                                                │\n");
            output.push_str("│          Welcome to Amnesiac Browser           │\n");
            output.push_str("│                                                │\n");
            output.push_str("│  A secure, private browser running in VM       │\n");
            output.push_str("│  - No JavaScript                               │\n");
            output.push_str("│  - No cookies                                  │\n");
            output.push_str("│  - HTTPS only                                  │\n");
            output.push_str("│  - All data cleared on shutdown                │\n");
            output.push_str("│                                                │\n");
        }
        
        // Fill remaining space
        let lines_used = output.lines().count();
        for _ in lines_used..20 {
            output.push_str("│                                                │\n");
        }
        
        // Footer
        output.push_str("├────────────────────────────────────────────────┤\n");
        output.push_str("│ [n]avigate [b]ack [r]efresh [q]uit            │\n");
        output.push_str("└────────────────────────────────────────────────┘\n");
        
        output
    }
    
    fn parse_url(&self, url: &str) -> Result<(String, String), BrowserError> {
        // Simple URL parsing
        let url = url.trim_start_matches("https://");
        let parts: Vec<&str> = url.splitn(2, '/').collect();
        
        let host = parts[0].to_string();
        let path = if parts.len() > 1 {
            format!("/{}", parts[1])
        } else {
            "/".to_string()
        };
        
        Ok((host, path))
    }
    
    fn fetch_page(&self, host: &str, path: &str, ip: IpAddr) -> Result<String, BrowserError> {
        // Simplified HTTP request
        let request = format!(
            "GET {} HTTP/1.1\r\n\
             Host: {}\r\n\
             User-Agent: AmnesiacBrowser/1.0\r\n\
             Accept: text/html\r\n\
             Connection: close\r\n\
             \r\n",
            path, host
        );
        
        // In real implementation, would send through network stack
        // For demo, return mock content
        let content = match host {
            "example.com" => {
                "<html>\
                 <h1>Example Domain</h1>\
                 <p>This domain is for use in illustrative examples in documents.</p>\
                 <p>You may use this domain in literature without prior coordination.</p>\
                 </html>"
            }
            _ => {
                "<html>\
                 <h1>Page Not Found</h1>\
                 <p>The requested page could not be loaded.</p>\
                 </html>"
            }
        };
        
        Ok(content.to_string())
    }
    
    fn parse_html(&self, html: &str) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current_line = String::new();
        let mut in_tag = false;
        
        for ch in html.chars() {
            match ch {
                '<' => {
                    if !current_line.trim().is_empty() {
                        lines.push(current_line.clone());
                        current_line.clear();
                    }
                    in_tag = true;
                }
                '>' => {
                    in_tag = false;
                    // Handle special tags
                    if current_line.starts_with("h1") {
                        current_line.clear();
                        current_line.push_str("\n");
                    }
                }
                _ if !in_tag => {
                    current_line.push(ch);
                    if current_line.len() > 45 {
                        lines.push(current_line.clone());
                        current_line.clear();
                    }
                }
                _ => {}
            }
        }
        
        if !current_line.trim().is_empty() {
            lines.push(current_line);
        }
        
        lines
    }
}

/// Browser process main function
pub fn browser_process_main(
    process_memory: &mut ProcessMemory,
    network_stack: Arc<RwLock<VmNetworkStack>>,
) -> Result<(), ProcessError> {
    println!("[Browser Process] Starting...");
    
    // Create browser
    let mut browser = VmBrowser::new(2, network_stack);
    
    // Navigate to default page
    if let Err(e) = browser.navigate("https://example.com") {
        println!("[Browser Process] Navigation failed: {:?}", e);
    }
    
    // Display browser
    println!("{}", browser.render());
    
    println!("[Browser Process] Ready");
    
    // Main loop would handle user input
    // For demo, just wait a bit
    std::thread::sleep(std::time::Duration::from_secs(2));
    
    println!("[Browser Process] Stopped");
    Ok(())
}

#[derive(Debug)]
pub enum BrowserError {
    HttpsRequired,
    InvalidUrl,
    NetworkError(crate::network::NetworkError),
    ConnectionFailed,
}

impl From<crate::network::NetworkError> for BrowserError {
    fn from(e: crate::network::NetworkError) -> Self {
        BrowserError::NetworkError(e)
    }
}

use crate::vpn::ProcessError;
