use tracing::{info, debug, error, warn};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::time::{interval, Duration};

/// Worker lifecycle manager
pub struct WorkerManager {
    state: WorkerState,
    last_heartbeat: u64,
    heartbeat_interval: u64,
    reload_pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerState {
    Starting,
    Running,
    Stopping,
    Stopped,
    Error(String),
}

impl WorkerManager {
    pub fn new(heartbeat_interval: u64) -> Self {
        Self {
            state: WorkerState::Starting,
            last_heartbeat: 0,
            heartbeat_interval,
            reload_pending: false,
        }
    }
    
    /// Start worker
    pub fn start(&mut self) {
        info!("Worker starting...");
        self.state = WorkerState::Running;
        self.update_heartbeat();
        info!("Worker started successfully");
    }
    
    /// Stop worker
    pub fn stop(&mut self) {
        info!("Worker stopping...");
        self.state = WorkerState::Stopping;
        // Perform cleanup
        self.state = WorkerState::Stopped;
        info!("Worker stopped");
    }
    
    /// Restart worker
    pub fn restart(&mut self) {
        info!("Worker restarting...");
        self.stop();
        self.start();
        info!("Worker restarted");
    }
    
    /// Update heartbeat
    pub fn update_heartbeat(&mut self) {
        self.last_heartbeat = Self::current_timestamp();
    }
    
    /// Check heartbeat
    pub fn check_heartbeat(&self) -> bool {
        let current_time = Self::current_timestamp();
        (current_time - self.last_heartbeat) < self.heartbeat_interval * 2
    }
    
    /// Get worker state
    pub fn get_state(&self) -> &WorkerState {
        &self.state
    }
    
    /// Set error state
    pub fn set_error(&mut self, error: String) {
        error!("Worker error: {}", error);
        self.state = WorkerState::Error(error);
    }
    
    /// Clear error
    pub fn clear_error(&mut self) {
        if let WorkerState::Error(_) = self.state {
            self.state = WorkerState::Running;
            info!("Worker error cleared");
        }
    }
    
    /// Request reload
    pub fn request_reload(&mut self) {
        info!("Reload requested");
        self.reload_pending = true;
    }
    
    /// Check if reload is pending
    pub fn is_reload_pending(&self) -> bool {
        self.reload_pending
    }
    
    /// Clear reload flag
    pub fn clear_reload(&mut self) {
        self.reload_pending = false;
    }
    
    /// Check if worker is running
    pub fn is_running(&self) -> bool {
        self.state == WorkerState::Running
    }
    
    /// Get current timestamp
    fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
    
    /// Run worker main loop
    pub async fn run<F, Fut>(&mut self, mut process_fn: F) -> Result<(), String>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<(), String>>,
    {
        self.start();
        
        let mut heartbeat_timer = interval(Duration::from_secs(self.heartbeat_interval));
        
        loop {
            tokio::select! {
                _ = heartbeat_timer.tick() => {
                    self.update_heartbeat();
                    debug!("Worker heartbeat");
                    
                    if !self.check_heartbeat() {
                        warn!("Worker heartbeat missed");
                    }
                }
                
                result = process_fn() => {
                    if let Err(e) = result {
                        error!("Worker process error: {}", e);
                        self.set_error(e.clone());
                        return Err(e);
                    }
                }
            }
            
            // Check for reload request
            if self.reload_pending {
                info!("Handling reload request...");
                self.reload_pending = false;
                // Reload would happen here
                info!("Reload completed");
            }
            
            // Check for stop
            if self.state == WorkerState::Stopping || self.state == WorkerState::Stopped {
                break;
            }
        }
        
        Ok(())
    }
}

/// Configuration reloader
pub struct ConfigReloader {
    config_path: String,
    last_modified: u64,
}

impl ConfigReloader {
    pub fn new(config_path: String) -> Self {
        Self {
            config_path,
            last_modified: 0,
        }
    }
    
    /// Check if config file has changed
    pub fn check_config_changed(&mut self) -> bool {
        if let Ok(metadata) = std::fs::metadata(&self.config_path) {
            if let Ok(modified) = metadata.modified() {
                let timestamp = modified.duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                
                if timestamp > self.last_modified {
                    self.last_modified = timestamp;
                    return true;
                }
            }
        }
        false
    }
    
    /// Reload configuration
    pub fn reload_config(&self) -> Result<String, String> {
        debug!("Reloading config from {}", self.config_path);
        std::fs::read_to_string(&self.config_path)
            .map_err(|e| format!("Failed to read config: {}", e))
    }
}

/// Strategy reloader
pub struct StrategyReloader {
    strategy_path: String,
    last_modified: u64,
}

impl StrategyReloader {
    pub fn new(strategy_path: String) -> Self {
        Self {
            strategy_path,
            last_modified: 0,
        }
    }
    
    /// Check if strategy file has changed
    pub fn check_strategy_changed(&mut self) -> bool {
        if let Ok(metadata) = std::fs::metadata(&self.strategy_path) {
            if let Ok(modified) = metadata.modified() {
                let timestamp = modified.duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                
                if timestamp > self.last_modified {
                    self.last_modified = timestamp;
                    return true;
                }
            }
        }
        false
    }
}
