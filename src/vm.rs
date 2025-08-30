use crate::memory::MemoryPool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Process state in the VM
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
    Terminated,
}

/// A process running in the VM
pub struct Process {
    pub id: u32,
    pub state: ProcessState,
    pub memory_base: usize,
    pub memory_size: usize,
    pub stack_pointer: usize,
    pub program_counter: usize,
}

/// The main VM structure
pub struct AmnesiacVM {
    memory_pool: Arc<MemoryPool>,
    processes: Mutex<HashMap<u32, Process>>,
    next_pid: Mutex<u32>,
    running: Mutex<bool>,
    total_memory: usize,
}

impl AmnesiacVM {
    /// Create a new VM with specified memory size
    pub fn new(memory_size_mb: usize) -> Self {
        let total_memory = memory_size_mb * 1024 * 1024;
        
        AmnesiacVM {
            memory_pool: Arc::new(MemoryPool::new(total_memory)),
            processes: Mutex::new(HashMap::new()),
            next_pid: Mutex::new(1),
            running: Mutex::new(true),
            total_memory,
        }
    }

    /// Create a new process
    pub fn create_process(&self, memory_size: usize) -> Result<u32, &'static str> {
        let mut next_pid = self.next_pid.lock().unwrap();
        let pid = *next_pid;
        *next_pid += 1;

        // Allocate memory for the process
        let memory_base = self.memory_pool.allocate(memory_size)? as usize;

        let process = Process {
            id: pid,
            state: ProcessState::Ready,
            memory_base,
            memory_size,
            stack_pointer: memory_base + memory_size - 8, // Stack grows down
            program_counter: memory_base,
        };

        let mut processes = self.processes.lock().unwrap();
        processes.insert(pid, process);

        println!("Created process {} with {}KB memory", pid, memory_size / 1024);

        Ok(pid)
    }

    /// Terminate a process
    pub fn terminate_process(&self, pid: u32) -> Result<(), &'static str> {
        let mut processes = self.processes.lock().unwrap();
        
        if let Some(mut process) = processes.remove(&pid) {
            process.state = ProcessState::Terminated;
            println!("Terminated process {}", pid);
            Ok(())
        } else {
            Err("Process not found")
        }
    }

    /// Get memory usage statistics
    pub fn memory_stats(&self) -> (usize, usize) {
        let used = self.memory_pool.used_memory();
        (used, self.total_memory)
    }

    /// Check if VM is running
    pub fn is_running(&self) -> bool {
        *self.running.lock().unwrap()
    }

    /// Secure shutdown of the VM
    pub fn shutdown(&self) {
        println!("\n=== AMNESIAC VM SHUTDOWN INITIATED ===");
        
        // Stop accepting new operations
        let mut running = self.running.lock().unwrap();
        *running = false;
        drop(running);

        // Terminate all processes
        let processes = self.processes.lock().unwrap();
        let pids: Vec<u32> = processes.keys().copied().collect();
        drop(processes);

        for pid in pids {
            let _ = self.terminate_process(pid);
        }

        // Clear process table
        let mut processes = self.processes.lock().unwrap();
        processes.clear();
        drop(processes);

        // Perform secure memory cleanup
        self.memory_pool.shutdown();

        println!("=== AMNESIAC VM SHUTDOWN COMPLETE ===");
        println!("All memory has been securely cleared.");
    }
}

/// Ensure VM is properly shutdown even on panic
impl Drop for AmnesiacVM {
    fn drop(&mut self) {
        if self.is_running() {
            self.shutdown();
        }
    }
}
