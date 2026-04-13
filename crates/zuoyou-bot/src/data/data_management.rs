/// Advanced data management utilities
/// Including: trades to OHLCV conversion, data slicing, timerange handling,
/// gap detection, quality checks, startup period handling
use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::{debug, info};

/// Trade data structure
#[derive(Debug, Clone)]
pub struct TradeData {
    pub timestamp: i64,
    pub price: Decimal,
    pub amount: Decimal,
    pub side: String,  // "buy" or "sell"
}

/// TimeRange - represents a time range for data loading
#[derive(Debug, Clone)]
pub struct TimeRange {
    pub start_date: Option<DateTime<Utc>>,
    pub stop_date: Option<DateTime<Utc>>,
    pub start_ts: Option<i64>,
    pub stop_ts: Option<i64>,
}

impl TimeRange {
    pub fn new() -> Self {
        Self {
            start_date: None,
            stop_date: None,
            start_ts: None,
            stop_ts: None,
        }
    }
    
    pub fn from_range(start: DateTime<Utc>, stop: DateTime<Utc>) -> Self {
        Self {
            start_date: Some(start),
            stop_date: Some(stop),
            start_ts: Some(start.timestamp_millis()),
            stop_ts: Some(stop.timestamp_millis()),
        }
    }
    
    pub fn from_start(start: DateTime<Utc>) -> Self {
        Self {
            start_date: Some(start),
            start_ts: Some(start.timestamp_millis()),
            ..Self::new()
        }
    }
    
    /// Subtract seconds from start time (for startup candles)
    pub fn subtract_start(&mut self, seconds: u64) {
        if let Some(start) = self.start_date {
            let new_start = start - Duration::seconds(seconds as i64);
            self.start_date = Some(new_start);
            self.start_ts = Some(new_start.timestamp_millis());
        } else if let Some(ts) = self.start_ts {
            let new_ts = ts - (seconds as i64 * 1000);
            self.start_ts = Some(new_ts);
        }
    }
    
    /// Check if timestamp is within range
    pub fn contains(&self, timestamp: i64) -> bool {
        if let Some(start) = self.start_ts {
            if timestamp < start {
                return false;
            }
        }
        if let Some(stop) = self.stop_ts {
            if timestamp > stop {
                return false;
            }
        }
        true
    }
}

/// Convert trades to OHLCV candles
/// Mirrors freqtrade's trades_to_ohlcv function
pub struct TradesToOhlcvConverter;

impl TradesToOhlcvConverter {
    /// Convert a list of trades to OHLCV candles
    /// 
    /// # Arguments
    /// * `trades` - List of trades with timestamp, price, amount
    /// * `timeframe` - Timeframe string (e.g., "5m", "1h")
    /// 
    /// # Returns
    /// Vec of OHLCV candles
    pub fn convert(trades: &[TradeData], timeframe: &str) -> Result<Vec<OHLCV>> {
        if trades.is_empty() {
            return Ok(Vec::new());
        }
        
        let timeframe_ms = Self::timeframe_to_ms(timeframe)?;
        
        // Group trades by candle
        let mut candles: HashMap<i64, Vec<&TradeData>> = HashMap::new();
        
        for trade in trades {
            // Calculate candle start time
            let candle_start = (trade.timestamp / timeframe_ms as i64) * timeframe_ms as i64;
            candles.entry(candle_start).or_insert_with(Vec::new).push(trade);
        }
        
        // Convert to OHLCV
        let mut ohlcv_data: Vec<OHLCV> = Vec::new();
        
        let mut candle_starts: Vec<i64> = candles.keys().cloned().collect();
        candle_starts.sort();
        
        for candle_start in candle_starts {
            let trades_in_candle = &candles[&candle_start];
            
            let open = trades_in_candle[0].price;
            let mut high = trades_in_candle[0].price;
            let mut low = trades_in_candle[0].price;
            let close = trades_in_candle[trades_in_candle.len() - 1].price;
            let mut volume = Decimal::ZERO;
            
            for trade in trades_in_candle {
                if trade.price > high {
                    high = trade.price;
                }
                if trade.price < low {
                    low = trade.price;
                }
                volume += trade.amount;
            }
            
            let datetime = DateTime::from_timestamp_millis(candle_start)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default();
            
            ohlcv_data.push(OHLCV {
                timestamp: candle_start,
                datetime,
                open,
                high,
                low,
                close,
                volume,
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            });
        }
        
        info!("Converted {} trades to {} OHLCV candles (timeframe: {})", 
              trades.len(), ohlcv_data.len(), timeframe);
        
        Ok(ohlcv_data)
    }
    
    /// Convert timeframe string to milliseconds
    fn timeframe_to_ms(timeframe: &str) -> Result<u64> {
        let tf = timeframe.to_lowercase();
        if tf.ends_with('m') {
            let minutes: u64 = tf.trim_end_matches('m')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(minutes * 60 * 1000)
        } else if tf.ends_with('h') {
            let hours: u64 = tf.trim_end_matches('h')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(hours * 60 * 60 * 1000)
        } else if tf.ends_with('d') {
            let days: u64 = tf.trim_end_matches('d')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(days * 24 * 60 * 60 * 1000)
        } else {
            Err(ZuoyouError::DataParse(format!("Unsupported timeframe format: {}", timeframe)))
        }
    }
}

/// Data slicer - slice OHLCV data by time range or count
pub struct DataSlicer;

impl DataSlicer {
    /// Slice data by time range
    pub fn slice_by_timerange(data: &[OHLCV], timerange: &TimeRange) -> Vec<OHLCV> {
        data.iter()
            .filter(|candle| timerange.contains(candle.timestamp))
            .cloned()
            .collect()
    }
    
    /// Slice data by index range
    pub fn slice_by_index(data: &[OHLCV], start: usize, end: Option<usize>) -> Vec<OHLCV> {
        let end_idx = end.unwrap_or(data.len());
        let end_idx = end_idx.min(data.len());
        
        if start >= end_idx {
            return Vec::new();
        }
        
        data[start..end_idx].to_vec()
    }
    
    /// Get last N candles
    pub fn last_n(data: &[OHLCV], n: usize) -> Vec<OHLCV> {
        if n >= data.len() {
            return data.to_vec();
        }
        data[data.len() - n..].to_vec()
    }
    
    /// Get first N candles
    pub fn first_n(data: &[OHLCV], n: usize) -> Vec<OHLCV> {
        if n >= data.len() {
            return data.to_vec();
        }
        data[..n].to_vec()
    }
}

/// Data gap detector - find gaps in OHLCV data
pub struct GapDetector;

impl GapDetector {
    /// Detect gaps in OHLCV data
    /// 
    /// # Arguments
    /// * `data` - OHLCV data
    /// * `timeframe` - Expected timeframe
    /// * `threshold` - Gap threshold multiplier (default: 1.5x timeframe)
    /// 
    /// # Returns
    /// Vec of (gap_start_timestamp, gap_end_timestamp, gap_duration_ms)
    pub fn detect_gaps(data: &[OHLCV], timeframe: &str, threshold: Option<f64>) -> Vec<(i64, i64, i64)> {
        if data.len() < 2 {
            return Vec::new();
        }
        
        let timeframe_ms = Self::timeframe_to_ms(timeframe).unwrap_or(300_000); // default 5m
        let threshold_ms = (threshold.unwrap_or(1.5) * timeframe_ms as f64) as i64;
        
        let mut gaps = Vec::new();
        
        for i in 1..data.len() {
            let prev_timestamp = data[i - 1].timestamp;
            let curr_timestamp = data[i].timestamp;
            let gap = curr_timestamp - prev_timestamp;
            
            if gap > timeframe_ms as i64 + threshold_ms {
                debug!("Gap detected: {} ms between {} and {}", 
                       gap, prev_timestamp, curr_timestamp);
                gaps.push((prev_timestamp, curr_timestamp, gap));
            }
        }
        
        if !gaps.is_empty() {
            info!("Detected {} gaps in {} candles", gaps.len(), data.len());
        }
        
        gaps
    }
    
    /// Calculate gap statistics
    pub fn gap_statistics(data: &[OHLCV], timeframe: &str) -> GapStatistics {
        let gaps = Self::detect_gaps(data, timeframe, None);
        
        let total_gaps = gaps.len();
        let total_gap_duration: i64 = gaps.iter().map(|(_, _, duration)| *duration).sum();
        let max_gap = gaps.iter().map(|(_, _, duration)| duration).max().copied().unwrap_or(0);
        let avg_gap = if total_gaps > 0 {
            total_gap_duration / total_gaps as i64
        } else {
            0
        };
        
        GapStatistics {
            total_gaps,
            total_gap_duration,
            max_gap,
            avg_gap,
            gap_percentage: if !data.is_empty() {
                (total_gaps as f64 / data.len() as f64) * 100.0
            } else {
                0.0
            },
        }
    }
    
    fn timeframe_to_ms(timeframe: &str) -> Result<u64> {
        let tf = timeframe.to_lowercase();
        if tf.ends_with('m') {
            let minutes: u64 = tf.trim_end_matches('m')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(minutes * 60 * 1000)
        } else if tf.ends_with('h') {
            let hours: u64 = tf.trim_end_matches('h')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(hours * 60 * 60 * 1000)
        } else if tf.ends_with('d') {
            let days: u64 = tf.trim_end_matches('d')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(days * 24 * 60 * 60 * 1000)
        } else {
            Err(ZuoyouError::DataParse(format!("Unsupported timeframe format: {}", timeframe)))
        }
    }
}

#[derive(Debug, Clone)]
pub struct GapStatistics {
    pub total_gaps: usize,
    pub total_gap_duration: i64,
    pub max_gap: i64,
    pub avg_gap: i64,
    pub gap_percentage: f64,
}

/// Data quality checker
pub struct DataQualityChecker;

impl DataQualityChecker {
    /// Check data quality and return report
    pub fn check_quality(data: &[OHLCV], timeframe: &str) -> DataQualityReport {
        let mut report = DataQualityReport::new();
        report.total_candles = data.len();
        
        if data.is_empty() {
            return report;
        }
        
        // Check for zero values
        for (i, candle) in data.iter().enumerate() {
            if candle.open == Decimal::ZERO || candle.close == Decimal::ZERO {
                report.zero_price_candles += 1;
                report.zero_price_indices.push(i);
            }
            
            if candle.volume == Decimal::ZERO {
                report.zero_volume_candles += 1;
                report.zero_volume_indices.push(i);
            }
            
            // Check high >= low
            if candle.high < candle.low {
                report.invalid_hl_candles += 1;
                report.invalid_hl_indices.push(i);
            }
            
            // Check OHLC range validity
            if candle.open > candle.high || candle.open < candle.low 
                || candle.close > candle.high || candle.close < candle.low {
                report.invalid_ohlc_candles += 1;
                report.invalid_ohlc_indices.push(i);
            }
        }
        
        // Check for duplicates
        let mut timestamps = std::collections::HashSet::new();
        for (i, candle) in data.iter().enumerate() {
            if !timestamps.insert(candle.timestamp) {
                report.duplicate_candles += 1;
                report.duplicate_indices.push(i);
            }
        }
        
        // Check gaps
        let gaps = GapDetector::detect_gaps(data, timeframe, None);
        report.gaps = gaps.len();
        report.gap_details = gaps;
        
        // Calculate statistics
        report.data_span_ms = if data.len() > 1 {
            data.last().unwrap().timestamp - data.first().unwrap().timestamp
        } else {
            0
        };
        
        // Calculate quality score
        let total_issues = report.zero_price_candles 
            + report.zero_volume_candles 
            + report.invalid_hl_candles 
            + report.invalid_ohlc_candles 
            + report.duplicate_candles 
            + report.gaps;
        
        report.quality_score = if data.is_empty() {
            0.0
        } else {
            let max_score = data.len() as f64 * 5.0; // 5 checks per candle
            let actual_score = max_score - total_issues as f64;
            (actual_score / max_score * 100.0).max(0.0)
        };
        
        report
    }
    
    /// Validate data continuity
    pub fn validate_continuity(data: &[OHLCV], timeframe: &str) -> Result<Vec<String>> {
        let mut issues = Vec::new();
        
        if data.len() < 2 {
            return Ok(issues);
        }
        
        let timeframe_ms = Self::timeframe_to_ms(timeframe)?;
        
        for i in 1..data.len() {
            let expected_ts = data[i - 1].timestamp + timeframe_ms as i64;
            let actual_ts = data[i].timestamp;
            
            if (actual_ts - expected_ts).abs() > timeframe_ms as i64 / 2 {
                issues.push(format!(
                    "Gap at index {}: expected {}, got {}",
                    i, expected_ts, actual_ts
                ));
            }
        }
        
        Ok(issues)
    }
    
    fn timeframe_to_ms(timeframe: &str) -> Result<u64> {
        let tf = timeframe.to_lowercase();
        if tf.ends_with('m') {
            let minutes: u64 = tf.trim_end_matches('m')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(minutes * 60 * 1000)
        } else if tf.ends_with('h') {
            let hours: u64 = tf.trim_end_matches('h')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(hours * 60 * 60 * 1000)
        } else if tf.ends_with('d') {
            let days: u64 = tf.trim_end_matches('d')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(days * 24 * 60 * 60 * 1000)
        } else {
            Err(ZuoyouError::DataParse(format!("Unsupported timeframe format: {}", timeframe)))
        }
    }
}

#[derive(Debug, Clone)]
pub struct DataQualityReport {
    pub total_candles: usize,
    pub zero_price_candles: usize,
    pub zero_volume_candles: usize,
    pub invalid_hl_candles: usize,
    pub invalid_ohlc_candles: usize,
    pub duplicate_candles: usize,
    pub gaps: usize,
    pub data_span_ms: i64,
    pub quality_score: f64,  // 0-100
    pub zero_price_indices: Vec<usize>,
    pub zero_volume_indices: Vec<usize>,
    pub invalid_hl_indices: Vec<usize>,
    pub invalid_ohlc_indices: Vec<usize>,
    pub duplicate_indices: Vec<usize>,
    pub gap_details: Vec<(i64, i64, i64)>,
}

impl DataQualityReport {
    fn new() -> Self {
        Self {
            total_candles: 0,
            zero_price_candles: 0,
            zero_volume_candles: 0,
            invalid_hl_candles: 0,
            invalid_ohlc_candles: 0,
            duplicate_candles: 0,
            gaps: 0,
            data_span_ms: 0,
            quality_score: 100.0,
            zero_price_indices: Vec::new(),
            zero_volume_indices: Vec::new(),
            invalid_hl_indices: Vec::new(),
            invalid_ohlc_indices: Vec::new(),
            duplicate_indices: Vec::new(),
            gap_details: Vec::new(),
        }
    }
}

/// Startup period handler - manages startup candles for indicators
pub struct StartupPeriodHandler;

impl StartupPeriodHandler {
    /// Calculate required startup candles
    /// 
    /// # Arguments
    /// * `startup_candles` - Number of startup candles required
    /// * `timeframe` - Timeframe string
    /// 
    /// # Returns
    /// Duration in seconds to extend the start time
    pub fn calculate_startup_duration(startup_candles: u64, timeframe: &str) -> Result<u64> {
        let timeframe_seconds = Self::timeframe_to_seconds(timeframe)?;
        Ok(startup_candles * timeframe_seconds)
    }
    
    /// Extend timerange to include startup period
    pub fn extend_timerange_for_startup(
        timerange: &TimeRange,
        startup_candles: u64,
        timeframe: &str,
    ) -> Result<TimeRange> {
        let mut new_timerange = timerange.clone();
        let startup_duration = Self::calculate_startup_duration(startup_candles, timeframe)?;
        new_timerange.subtract_start(startup_duration);
        Ok(new_timerange)
    }
    
    /// Trim startup candles from result
    /// After loading data with startup period, trim the extra candles
    pub fn trim_startup_candles(data: &[OHLCV], startup_candles: usize) -> Vec<OHLCV> {
        if startup_candles >= data.len() {
            return data.to_vec();
        }
        data[startup_candles..].to_vec()
    }
    
    fn timeframe_to_seconds(timeframe: &str) -> Result<u64> {
        let tf = timeframe.to_lowercase();
        if tf.ends_with('m') {
            let minutes: u64 = tf.trim_end_matches('m')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(minutes * 60)
        } else if tf.ends_with('h') {
            let hours: u64 = tf.trim_end_matches('h')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(hours * 60 * 60)
        } else if tf.ends_with('d') {
            let days: u64 = tf.trim_end_matches('d')
                .parse()
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid timeframe: {}", e)))?;
            Ok(days * 24 * 60 * 60)
        } else {
            Err(ZuoyouError::DataParse(format!("Unsupported timeframe format: {}", timeframe)))
        }
    }
}
