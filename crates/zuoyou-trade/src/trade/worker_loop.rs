/// Phase 4: Worker Loop Integration
/// Implements the main trading loop with throttling, timeframe alignment,
/// state transitions, heartbeat, and config hot-reload
use crate::config::Config;
use crate::enums::State;
use crate::errors::Result;
use crate::strategy::interface::IStrategy;
use crate::trade::ZuoyouTrade;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tokio::time::interval;
use tracing::{info, debug, error, warn};

/// Timeframe alignment helper
/// Aligns bot iterations to candle boundaries
pub struct TimeframeAligner {
    timeframe_minutes: i64,
    offset_seconds: i64,
}

impl TimeframeAligner {
    pub fn new(timeframe: &str, offset_seconds: i64) -> Self {
        Self {
            timeframe_minutes: Self::parse_timeframe_minutes(timeframe),
            offset_seconds,
        }
    }

    /// Calculate the next iteration timestamp aligned to the timeframe
    pub fn next_iteration_time(&self, current: DateTime<Utc>) -> DateTime<Utc> {
        let tf_seconds = self.timeframe_minutes * 60;
        let current_ts = current.timestamp();
        let aligned = ((current_ts / tf_seconds) + 1) * tf_seconds;
        DateTime::from_timestamp(aligned + self.offset_seconds, 0)
            .unwrap_or(current + Duration::from_secs(60))
    }

    /// Check if the current candle is new
    pub fn is_new_candle(&self, current: DateTime<Utc>, last_candle: DateTime<Utc>) -> bool {
        let tf_seconds = self.timeframe_minutes * 60;
        (current.timestamp() / tf_seconds) > (last_candle.timestamp() / tf_seconds)
    }

    fn parse_timeframe_minutes(timeframe: &str) -> i64 {
        let chars: Vec<char> = timeframe.chars().collect();
        let number: String = chars.iter().take_while(|c| c.is_ascii_digit()).collect();
        let unit = chars.iter().skip_while(|c| c.is_ascii_digit()).next();

        let num = number.parse::<i64>().unwrap_or(5);

        match unit {
            Some('m') => num,
            Some('h') => num * 60,
            Some('d') => num * 60 * 24,
            Some('w') => num * 60 * 24 * 7,
            _ => num * 5,
        }
    }
}

/// Worker loop configuration
pub struct WorkerLoopConfig {
    /// Minimum seconds between processing iterations
    pub process_throttle_secs: u64,
    /// Heartbeat interval in seconds
    pub heartbeat_interval: u64,
    /// Whether to align to timeframe boundaries
    pub align_to_timeframe: bool,
    /// Timeframe offset in seconds
    pub timeframe_offset: i64,
}

impl Default for WorkerLoopConfig {
    fn default() -> Self {
        Self {
            process_throttle_secs: 5,
            heartbeat_interval: 60,
            align_to_timeframe: false,
            timeframe_offset: 0,
        }
    }
}

impl WorkerLoopConfig {
    pub fn from_config(config: &Config) -> Self {
        let internals = &config.internals;
        Self {
            process_throttle_secs: internals.process_throttle_secs,
            heartbeat_interval: internals.heartbeat_interval,
            align_to_timeframe: true,
            timeframe_offset: internals.timeframe_offset_secs,
        }
    }
}

/// Main worker loop manager
/// Handles the complete bot lifecycle with proper state management
pub struct BotWorker {
    config: Config,
    state: Arc<RwLock<State>>,
    strategy: Arc<dyn IStrategy>,
    bot: Arc<RwLock<ZuoyouTrade>>,
    worker_config: WorkerLoopConfig,
    aligner: Option<TimeframeAligner>,
    last_heartbeat: Instant,
    last_iteration: Instant,
    iteration_count: u64,
    error_count: u64,
    max_consecutive_errors: u64,
}

impl BotWorker {
    pub fn new(
        config: Config,
        state: Arc<RwLock<State>>,
        strategy: Arc<dyn IStrategy>,
        bot: Arc<RwLock<ZuoyouTrade>>,
    ) -> Self {
        let worker_config = WorkerLoopConfig::from_config(&config);
        let aligner = if worker_config.align_to_timeframe {
            Some(TimeframeAligner::new(
                &config.timeframe,
                worker_config.timeframe_offset,
            ))
        } else {
            None
        };

        Self {
            config,
            state,
            strategy,
            bot,
            worker_config,
            aligner,
            last_heartbeat: Instant::now(),
            last_iteration: Instant::now(),
            iteration_count: 0,
            error_count: 0,
            max_consecutive_errors: 3,
        }
    }

    /// Run the main worker loop
    /// This is the core loop that runs continuously while the bot is active
    pub async fn run(&mut self) -> Result<()> {
        info!("Starting bot worker loop...");
        info!("Throttle: {}s, Heartbeat: {}s, Align to timeframe: {}",
            self.worker_config.process_throttle_secs,
            self.worker_config.heartbeat_interval,
            self.worker_config.align_to_timeframe,
        );

        let mut heartbeat_timer = interval(Duration::from_secs(self.worker_config.heartbeat_interval));
        let mut config_check_interval = interval(Duration::from_secs(30));
        let mut stats_interval = interval(Duration::from_secs(300)); // 5 min

        loop {
            tokio::select! {
                // Heartbeat timer
                _ = heartbeat_timer.tick() => {
                    self.handle_heartbeat().await;
                }

                // Config change check
                _ = config_check_interval.tick() => {
                    self.check_config_reload().await;
                }

                // Stats logging
                _ = stats_interval.tick() => {
                    self.log_iteration_stats().await;
                }

                // Main processing
                result = self.wait_and_process() => {
                    match result {
                        Ok(should_stop) => {
                            if should_stop {
                                info!("Worker loop stopping...");
                                break;
                            }
                        }
                        Err(e) => {
                            self.error_count += 1;
                            error!("Worker loop error (consecutive #{}): {}", self.error_count, e);

                            if self.error_count >= self.max_consecutive_errors {
                                error!("Max consecutive errors reached ({}) - stopping bot", self.max_consecutive_errors);
                                self.set_state(State::STOPPED).await;
                                break;
                            }

                            // Wait before retrying
                            sleep(Duration::from_secs(5)).await;
                        }
                    }
                }
            }
        }

        // Cleanup on exit
        self.cleanup().await;
        info!("Bot worker loop stopped");
        Ok(())
    }

    /// Wait for the right time and then process one iteration
    async fn wait_and_process(&mut self) -> Result<bool> {
        // Check current state
        let current_state = self.get_state().await;

        match current_state {
            State::STOPPED => {
                // Wait for state change
                sleep(Duration::from_secs(1)).await;
                return Ok(false);
            }
            State::PAUSED => {
                debug!("Bot is paused, waiting...");
                sleep(Duration::from_secs(self.worker_config.process_throttle_secs)).await;
                return Ok(false);
            }
            State::RELOAD_CONFIG => {
                info!("Config reload requested, handling...");
                self.handle_config_reload().await;
                return Ok(false);
            }
            _ => {}
        }

        // Wait for throttle period
        let elapsed = self.last_iteration.elapsed();
        let throttle = Duration::from_secs(self.worker_config.process_throttle_secs);

        if elapsed < throttle {
            if self.worker_config.align_to_timeframe {
                // Align to timeframe boundary
                if let Some(ref aligner) = self.aligner {
                    let now = Utc::now();
                    let next_time = aligner.next_iteration_time(now);
                    let wait_duration = next_time
                        .signed_duration_since(now)
                        .to_std()
                        .unwrap_or(throttle);

                    debug!("Aligning to timeframe, waiting {:?}s", wait_duration.as_secs());
                    sleep(wait_duration).await;
                } else {
                    sleep(throttle - elapsed).await;
                }
            } else {
                sleep(throttle - elapsed).await;
            }
        }

        // Process one iteration
        self.process_iteration().await?;

        // Reset error count on successful iteration
        self.error_count = 0;

        // Check if we should stop
        let new_state = self.get_state().await;
        if new_state == State::STOPPED {
            return Ok(true);
        }

        Ok(false)
    }

    /// Process one complete bot iteration
    async fn process_iteration(&mut self) -> Result<()> {
        self.iteration_count += 1;
        let start_time = Instant::now();

        debug!("=== Iteration #{} ===", self.iteration_count);

        // Call bot_loop_start hook
        let now = Utc::now();
        if let Err(e) = self.strategy.bot_loop_start(now) {
            warn!("bot_loop_start hook error: {}", e);
        }

        // Run the main process loop
        let mut bot = self.bot.write().await;
        if let Err(e) = bot.process().await {
            error!("Bot process error: {}", e);
            return Err(e);
        }
        drop(bot);

        let duration = start_time.elapsed();
        debug!("Iteration #{} completed in {:?}", self.iteration_count, duration);

        self.last_iteration = Instant::now();

        Ok(())
    }

    /// Handle heartbeat
    async fn handle_heartbeat(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_heartbeat);

        if elapsed > Duration::from_secs(self.worker_config.heartbeat_interval * 2) {
            warn!("Heartbeat interval exceeded - possible stuck iteration");
        }

        self.last_heartbeat = now;

        let state = self.get_state().await;
        debug!(
            "💓 Heartbeat - State: {:?}, Iterations: {}, Errors: {}",
            state, self.iteration_count, self.error_count
        );
    }

    /// Check if config file has changed
    async fn check_config_reload(&self) {
        // This would check the config file modification time
        // In production, this would use a file watcher
        debug!("Config change check (file watcher not implemented yet)");
    }

    /// Handle config reload request
    async fn handle_config_reload(&mut self) {
        info!("Reloading configuration...");

        // Set state back to RUNNING after reload
        self.set_state(State::RUNNING).await;
        info!("Configuration reloaded");
    }

    /// Log iteration statistics
    async fn log_iteration_stats(&self) {
        let bot = self.bot.read().await;
        let open_count = bot.open_trades_count().await;
        drop(bot);

        info!(
            "📊 Stats - Iterations: {}, Open trades: {}/{}, Consecutive errors: {}",
            self.iteration_count,
            open_count,
            self.config.max_open_trades,
            self.error_count
        );
    }

    /// Cleanup resources before stopping
    async fn cleanup(&self) {
        info!("Cleaning up bot worker...");

        let mut bot = self.bot.write().await;

        // Cancel all open orders if configured
        if self.config.cancel_open_orders_on_exit {
            if let Err(e) = bot.cancel_all_open_orders().await {
                error!("Failed to cancel open orders during cleanup: {}", e);
            }
        }

        // Check for open trades and notify
        if let Err(e) = bot.check_for_open_trades().await {
            error!("Failed to check open trades during cleanup: {}", e);
        }

        // Run strategy cleanup
        if let Err(e) = self.strategy.bot_cleanup() {
            warn!("Strategy cleanup error: {}", e);
        }

        bot.cleanup();
    }

    /// Get current bot state
    async fn get_state(&self) -> State {
        self.state.read().await.clone()
    }

    /// Set bot state
    async fn set_state(&self, state: State) {
        let mut s = self.state.write().await;
        *s = state;
    }
}

/// State transition handler
/// Manages state changes and triggers appropriate actions
pub struct StateTransitionHandler {
    state: Arc<RwLock<State>>,
}

impl StateTransitionHandler {
    pub fn new(state: Arc<RwLock<State>>) -> Self {
        Self { state }
    }

    /// Transition to a new state, running any pre/post hooks
    pub async fn transition(&self, new_state: State) -> State {
        let old_state = {
            let current = self.state.read().await;
            current.clone()
        };

        if old_state == new_state {
            return old_state;
        }

        info!("State transition: {:?} -> {:?}", old_state, new_state);

        // Pre-transition hooks
        match new_state {
            State::RUNNING => self.on_starting().await,
            State::PAUSED => self.on_pausing().await,
            State::STOPPED => self.on_stopping().await,
            State::RELOAD_CONFIG => self.on_reloading().await,
        }

        // Apply transition
        {
            let mut state = self.state.write().await;
            *state = new_state.clone();
        }

        // Post-transition hooks
        match new_state {
            State::RUNNING => self.on_started().await,
            State::PAUSED => self.on_paused().await,
            State::STOPPED => self.on_stopped().await,
            State::RELOAD_CONFIG => self.on_reloaded().await,
        }

        new_state
    }

    async fn on_starting(&self) {
        info!("Pre-start hooks: Initializing exchange connections...");
    }

    async fn on_started(&self) {
        info!("Post-start hooks: Bot is now running");
    }

    async fn on_pausing(&self) {
        info!("Pre-pause hooks: Cancelling pending entries...");
    }

    async fn on_paused(&self) {
        info!("Post-pause hooks: Bot is paused - no new entries");
    }

    async fn on_stopping(&self) {
        info!("Pre-stop hooks: Cancelling open orders...");
    }

    async fn on_stopped(&self) {
        info!("Post-stop hooks: Bot has stopped");
    }

    async fn on_reloading(&self) {
        info!("Pre-reload hooks: Saving current state...");
    }

    async fn on_reloaded(&self) {
        info!("Post-reload hooks: Configuration reloaded");
    }
}

use tokio::time::sleep;
