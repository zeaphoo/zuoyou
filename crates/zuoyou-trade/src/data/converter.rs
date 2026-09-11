use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use rust_decimal::Decimal;
use std::str::FromStr;
use serde::{Serialize, Deserialize};
use std::fs;
use tracing::{info, debug};

/// Data converter for different formats
pub struct DataConverter;

impl DataConverter {
    /// Convert CCXT array format to OHLCV objects
    pub fn from_ccxt_array(data: &[serde_json::Value]) -> Result<Vec<OHLCV>> {
        let mut ohlcv_data = Vec::new();
        
        for item in data {
            if let Some(arr) = item.as_array() {
                if arr.len() < 6 {
                    continue;
                }
                
                let timestamp = arr[0].as_i64().ok_or_else(|| {
                    ZuoyouError::DataParse("Invalid timestamp".to_string())
                })?;
                
                let open = Self::parse_decimal(&arr[1])?;
                let high = Self::parse_decimal(&arr[2])?;
                let low = Self::parse_decimal(&arr[3])?;
                let close = Self::parse_decimal(&arr[4])?;
                let volume = Self::parse_decimal(&arr[5])?;
                
                let datetime = chrono::DateTime::from_timestamp_millis(timestamp)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default();
                
                ohlcv_data.push(OHLCV {
                    timestamp,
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
        }
        
        info!("Converted {} candles from CCXT array format", ohlcv_data.len());
        Ok(ohlcv_data)
    }
    
    /// Convert OHLCV to CSV format
    pub fn to_csv(data: &[OHLCV]) -> Result<String> {
        let mut csv = String::from("timestamp,datetime,open,high,low,close,volume\n");
        
        for candle in data {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                candle.timestamp,
                candle.datetime,
                candle.open,
                candle.high,
                candle.low,
                candle.close,
                candle.volume
            ));
        }
        
        Ok(csv)
    }
    
    /// Convert CSV to OHLCV
    pub fn from_csv(csv_content: &str) -> Result<Vec<OHLCV>> {
        let mut data = Vec::new();
        let mut lines = csv_content.lines();
        
        // Skip header
        if let Some(_header) = lines.next() {
            debug!("Skipping CSV header");
        }
        
        for line in lines {
            let parts: Vec<&str> = line.split(',').collect();
            if parts.len() < 7 {
                continue;
            }
            
            let timestamp: i64 = parts[0].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid timestamp: {}", e))
            })?;
            
            let datetime = parts[1].to_string();
            let open = parts[2].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid open: {}", e))
            })?;
            let high = parts[3].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid high: {}", e))
            })?;
            let low = parts[4].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid low: {}", e))
            })?;
            let close = parts[5].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid close: {}", e))
            })?;
            let volume = parts[6].parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid volume: {}", e))
            })?;
            
            data.push(OHLCV {
                timestamp,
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
        
        info!("Converted {} candles from CSV", data.len());
        Ok(data)
    }
    
    /// Save OHLCV data to JSON file
    pub fn save_to_json(data: &[OHLCV], filepath: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(data)?;
        fs::write(filepath, json)?;
        info!("Saved {} candles to {}", data.len(), filepath);
        Ok(())
    }
    
    /// Load OHLCV data from JSON file
    pub fn load_from_json(filepath: &str) -> Result<Vec<OHLCV>> {
        let content = fs::read_to_string(filepath)?;
        let data: Vec<OHLCV> = serde_json::from_str(&content)?;
        info!("Loaded {} candles from {}", data.len(), filepath);
        Ok(data)
    }
    
    /// Save OHLCV data to CSV file
    pub fn save_to_csv(data: &[OHLCV], filepath: &str) -> Result<()> {
        let csv = Self::to_csv(data)?;
        fs::write(filepath, csv)?;
        info!("Saved {} candles to CSV: {}", data.len(), filepath);
        Ok(())
    }
    
    /// Load OHLCV data from CSV file
    pub fn load_from_csv(filepath: &str) -> Result<Vec<OHLCV>> {
        let content = fs::read_to_string(filepath)?;
        Self::from_csv(&content)
    }
    
    /// Resample data to higher timeframe
    pub fn resample(data: &[OHLCV], target_timeframe_minutes: u64) -> Result<Vec<OHLCV>> {
        if data.is_empty() {
            return Ok(Vec::new());
        }
        
        let mut resampled = Vec::new();
        let mut current_group: Vec<&OHLCV> = Vec::new();
        let mut group_start_time = data[0].timestamp;
        
        let timeframe_ms = target_timeframe_minutes * 60 * 1000;
        
        for candle in data {
            if candle.timestamp - group_start_time >= timeframe_ms as i64 {
                // Process current group
                if !current_group.is_empty()
                    && let Some(combined) = Self::combine_candles(&current_group) {
                        resampled.push(combined);
                    }
                
                // Start new group
                current_group.clear();
                group_start_time = candle.timestamp;
            }
            
            current_group.push(candle);
        }
        
        // Process last group
        if !current_group.is_empty()
            && let Some(combined) = Self::combine_candles(&current_group) {
                resampled.push(combined);
            }
        
        info!("Resampled {} candles to {} timeframe ({} candles)",
            data.len(), target_timeframe_minutes, resampled.len());
        
        Ok(resampled)
    }
    
    /// Combine multiple candles into one
    fn combine_candles(candles: &[&OHLCV]) -> Option<OHLCV> {
        if candles.is_empty() {
            return None;
        }
        
        let first = candles[0];
        let last = candles[candles.len() - 1];
        
        let open = first.open;
        let high = candles.iter().map(|c| c.high).fold(Decimal::ZERO, |a, b| a.max(b));
        let low = candles.iter()
            .map(|c| c.low)
            .filter(|c| *c > Decimal::ZERO)
            .fold(Decimal::from_str("999999999999").unwrap_or(Decimal::MAX), |a, b| a.min(b));
        let close = last.close;
        let volume = candles.iter().map(|c| c.volume).fold(Decimal::ZERO, |a, b| a + b);
        
        let datetime = chrono::DateTime::from_timestamp_millis(first.timestamp)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default();
        
        Some(OHLCV {
            timestamp: first.timestamp,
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
        })
    }
    
    /// Parse decimal from JSON value.
    ///
    /// **数值优先按文本解析**（`serde_json::Number::to_string()` 给出原始写法，
    /// 如 `42283.58` → `Decimal` 精确值），只有在文本无法解析（例如指数写法
    /// `1e-7`）时才回落到 `as_f64()`——后者会带入 f64 的表示误差。
    ///
    /// 这样与 `data::formats::json_value_to_decimal` 的口径一致：
    /// 两条 JSON 解析路径都给出精确结果。
    fn parse_decimal(value: &serde_json::Value) -> Result<Decimal> {
        match value {
            serde_json::Value::Number(num) => {
                let raw = num.to_string();
                raw.parse::<Decimal>()
                    .ok()
                    .or_else(|| Decimal::from_scientific(&raw).ok())
                    .or_else(|| Decimal::from_f64_retain(num.as_f64()?))
                    .ok_or_else(|| {
                        ZuoyouError::DataParse(format!("Cannot convert to Decimal: {}", raw))
                    })
            }
            serde_json::Value::String(s) => s.parse().map_err(|e| {
                ZuoyouError::DataParse(format!("Invalid decimal: {}", e))
            }),
            _ => Err(ZuoyouError::DataParse("Invalid numeric value".to_string())),
        }
    }
    
    /// Filter data by time range
    pub fn filter_by_timerange(data: &[OHLCV], timerange: &str) -> Result<Vec<OHLCV>> {
        let (start, end) = Self::parse_timerange(timerange)?;
        
        let filtered: Vec<OHLCV> = data.iter()
            .filter(|c| {
                let after_start = start.is_none_or(|s| c.timestamp >= s);
                let before_end = end.is_none_or(|e| c.timestamp <= e);
                after_start && before_end
            })
            .cloned()
            .collect();
        
        info!("Filtered data by timerange: {} -> {} candles", 
            data.len(), filtered.len());
        
        Ok(filtered)
    }
    
    /// Parse timerange string (format: 20240101-20240105 or 20240101-)
    fn parse_timerange(timerange: &str) -> Result<(Option<i64>, Option<i64>)> {
        let parts: Vec<&str> = timerange.split('-').collect();
        
        let start = if !parts[0].is_empty() {
            let dt = chrono::NaiveDate::parse_from_str(parts[0], "%Y%m%d")
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid start date: {}", e)))?;
            Some(dt.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
        } else {
            None
        };
        
        let end = if parts.len() > 1 && !parts[1].is_empty() {
            let dt = chrono::NaiveDate::parse_from_str(parts[1], "%Y%m%d")
                .map_err(|e| ZuoyouError::DataParse(format!("Invalid end date: {}", e)))?;
            Some(dt.and_hms_opt(23, 59, 59).unwrap().and_utc().timestamp_millis())
        } else {
            None
        };
        
        Ok((start, end))
    }
}

/// Data statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataStats {
    pub total_candles: usize,
    pub start_time: i64,
    pub end_time: i64,
    pub duration_hours: f64,
    pub avg_volume: Decimal,
    pub max_price: Decimal,
    pub min_price: Decimal,
    pub price_change_pct: f64,
}

impl DataStats {
    /// Calculate statistics from OHLCV data
    pub fn calculate(data: &[OHLCV]) -> Option<Self> {
        if data.is_empty() {
            return None;
        }
        
        let total_candles = data.len();
        let start_time = data.first()?.timestamp;
        let end_time = data.last()?.timestamp;
        let duration_hours = (end_time - start_time) as f64 / (1000.0 * 3600.0);
        
        let avg_volume = data.iter().map(|c| c.volume).sum::<Decimal>() / Decimal::from(total_candles);
        let max_price = data.iter().map(|c| c.high).fold(Decimal::ZERO, |a, b| a.max(b));
        let min_price = data.iter()
            .map(|c| c.low)
            .filter(|c| *c > Decimal::ZERO)
            .fold(Decimal::from_str("999999999999").unwrap_or(Decimal::MAX), |a, b| a.min(b));
        
        let first_price = data.first()?.close;
        let last_price = data.last()?.close;
        let price_change_pct = if first_price > Decimal::ZERO {
            ((last_price - first_price) / first_price).to_string().parse().unwrap_or(0.0)
        } else {
            0.0
        };
        
        Some(Self {
            total_candles,
            start_time,
            end_time,
            duration_hours,
            avg_volume,
            max_price,
            min_price,
            price_change_pct,
        })
    }
    
    /// Print statistics
    pub fn print(&self) {
        println!("\n=== Data Statistics ===");
        println!("Total Candles:    {}", self.total_candles);
        println!("Duration:         {:.2} hours", self.duration_hours);
        println!("Start Time:       {}", self.start_time);
        println!("End Time:         {}", self.end_time);
        println!("Price Range:      {} - {}", self.min_price, self.max_price);
        println!("Avg Volume:       {}", self.avg_volume);
        println!("Price Change:     {:.2}%", self.price_change_pct * 100.0);
        println!("======================\n");
    }
}
