use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tracing::info;

/// Historical data loader
#[derive(Clone)]
pub struct DataLoader {
    datadir: PathBuf,
}

impl DataLoader {
    pub fn new(datadir: PathBuf) -> Self {
        Self { datadir }
    }
    
    /// Load OHLCV data for a pair and timeframe
    pub fn load_pair_data(
        &self,
        pair: &str,
        timeframe: &str,
        timerange: Option<&str>,
    ) -> Result<Vec<OHLCV>> {
        let filepath = self.get_data_path(pair, timeframe);
        
        if !filepath.exists() {
            return Err(ZuoyouError::NotFound(
                format!("Data file not found: {:?}", filepath)
            ));
        }
        
        info!("Loading data from {:?}", filepath);
        let content = fs::read_to_string(&filepath)?;
        
        // Try to parse as JSON array of arrays (CCXT format)
        let raw_data: Vec<serde_json::Value> = serde_json::from_str(&content).map_err(|e| {
            ZuoyouError::Configuration(format!("Failed to parse data file: {}", e))
        })?;
        
        // Convert array format to OHLCV structs
        let mut data = Vec::new();
        for (idx, item) in raw_data.iter().enumerate() {
            if let Some(arr) = item.as_array()
                && arr.len() >= 6 {
                    let timestamp = arr[0].as_i64().ok_or_else(|| {
                        ZuoyouError::Configuration(format!("Invalid timestamp at index {}", idx))
                    })?;
                    
                    let open = arr[1].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid open price at index {}: {}", idx, e))
                        })?;
                    
                    let high = arr[2].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid high price at index {}: {}", idx, e))
                        })?;
                    
                    let low = arr[3].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid low price at index {}: {}", idx, e))
                        })?;
                    
                    let close = arr[4].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid close price at index {}: {}", idx, e))
                        })?;
                    
                    let volume = arr[5].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid volume at index {}: {}", idx, e))
                        })?;
                    
                    // Generate datetime from timestamp
                    let datetime = chrono::DateTime::from_timestamp_millis(timestamp)
                        .map(|dt| dt.to_rfc3339())
                        .unwrap_or_default();
                    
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
        }
        
        info!("Loaded {} candles", data.len());
        
        // Filter by timerange if specified
        let filtered = if let Some(tr) = timerange {
            self.filter_by_timerange(&data, tr)?
        } else {
            data
        };
        
        Ok(filtered)
    }
    
    /// Get data file path
    fn get_data_path(&self, pair: &str, timeframe: &str) -> PathBuf {
        let pair_dir = self.datadir.join(pair.replace('/', "_"));
        pair_dir.join(format!("{}-{}.json", pair.replace('/', "_"), timeframe))
    }
    
    /// Filter data by timerange
    fn filter_by_timerange(&self, data: &[OHLCV], timerange: &str) -> Result<Vec<OHLCV>> {
        let (start_ts, end_ts) = self.parse_timerange(timerange)?;
        
        let filtered = data.iter()
            .filter(|candle| {
                let ts = candle.timestamp;
                let after_start = start_ts.is_none_or(|start| ts >= start);
                let before_end = end_ts.is_none_or(|end| ts <= end);
                after_start && before_end
            })
            .cloned()
            .collect();
        
        Ok(filtered)
    }
    
    /// Parse timerange string
    fn parse_timerange(&self, timerange: &str) -> Result<(Option<i64>, Option<i64>)> {
        let parts: Vec<&str> = timerange.split('-').collect();
        
        if parts.is_empty() {
            return Ok((None, None));
        }
        
        let start = if parts[0].is_empty() {
            None
        } else {
            Some(self.parse_timestamp(parts[0])?)
        };
        
        let end = if parts.len() > 1 && !parts[1].is_empty() {
            Some(self.parse_timestamp(parts[1])?)
        } else {
            None
        };
        
        Ok((start, end))
    }
    
    /// Parse timestamp from YYYYMMDD or YYYYMMDDHHMMSS format
    fn parse_timestamp(&self, ts_str: &str) -> Result<i64> {
        let dt = if ts_str.len() == 8 {
            NaiveDateTime::parse_from_str(&format!("{}000000", ts_str), "%Y%m%d%H%M%S")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timestamp: {}", e)))?
        } else if ts_str.len() == 14 {
            NaiveDateTime::parse_from_str(ts_str, "%Y%m%d%H%M%S")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timestamp: {}", e)))?
        } else {
            return Err(ZuoyouError::Configuration(
                format!("Invalid timestamp format: {}", ts_str)
            ));
        };
        
        Ok(dt.and_utc().timestamp_millis())
    }
    
    /// List all available data files
    pub fn list_available_data(&self) -> Result<Vec<DataFileInfo>> {
        let mut files = Vec::new();
        
        if !self.datadir.exists() {
            return Ok(files);
        }
        
        for entry in fs::read_dir(&self.datadir)? {
            let entry = entry?;
            let pair_dir = entry.path();
            
            if !pair_dir.is_dir() {
                continue;
            }
            
            let pair = pair_dir.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .replace('_', "/");
            
            for file_entry in fs::read_dir(&pair_dir)? {
                let file = file_entry?;
                let path = file.path();
                
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                
                let filename = path.file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                
                // Extract timeframe from filename
                let parts: Vec<&str> = filename.split('-').collect();
                if parts.len() >= 2 {
                    let timeframe = parts.last().unwrap_or(&"").to_string();
                    
                    if let Ok(metadata) = file.metadata() {
                        files.push(DataFileInfo {
                            pair: pair.clone(),
                            timeframe,
                            filepath: path,
                            size: metadata.len(),
                            candle_count: 0, // Will be calculated on demand
                        });
                    }
                }
            }
        }
        
        Ok(files)
    }
    
    /// Get data statistics
    pub fn get_data_stats(&self, pair: &str, timeframe: &str) -> Result<DataStats> {
        let data = self.load_pair_data(pair, timeframe, None)?;
        
        if data.is_empty() {
            return Ok(DataStats {
                pair: pair.to_string(),
                timeframe: timeframe.to_string(),
                candle_count: 0,
                start_date: None,
                end_date: None,
                min_price: Decimal::ZERO,
                max_price: Decimal::ZERO,
                avg_volume: Decimal::ZERO,
            });
        }
        
        let candle_count = data.len();
        let start_date = data.first().map(|c| c.datetime.clone());
        let end_date = data.last().map(|c| c.datetime.clone());
        
        let min_price = data.iter().map(|c| c.low).min().unwrap_or(Decimal::ZERO);
        let max_price = data.iter().map(|c| c.high).max().unwrap_or(Decimal::ZERO);
        let avg_volume = data.iter().map(|c| c.volume).sum::<Decimal>() / Decimal::from(candle_count);
        
        Ok(DataStats {
            pair: pair.to_string(),
            timeframe: timeframe.to_string(),
            candle_count,
            start_date,
            end_date,
            min_price,
            max_price,
            avg_volume,
        })
    }
    
    /// Get available pairs from data directory
    pub async fn get_available_pairs(&self) -> Result<Vec<String>> {
        use tokio::fs;
        use std::collections::HashSet;
        
        let mut pairs = HashSet::new();
        
        if let Ok(mut entries) = fs::read_dir(&self.datadir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let filename = entry.file_name();
                let filename_str = filename.to_string_lossy();
                
                // Extract pair name from filename pattern: PAIR_TIMEFRAME_CANDLETYPE.json
                if filename_str.ends_with(".json") {
                    let parts: Vec<&str> = filename_str.split('_').collect();
                    if parts.len() >= 3 {
                        pairs.insert(parts[0].to_string());
                    }
                }
            }
        }
        
        Ok(pairs.into_iter().collect())
    }
    
    /// Load pair history for a specific timeframe and candle type
    pub async fn load_pair_history(
        &self,
        pair: &str,
        timeframe: &str,
        candle_type: &str,
        _timerange: Option<&str>,
        _startup_candles: Option<usize>,
    ) -> Result<crate::data::dataprovider::DataFrame> {
        use crate::data::dataprovider::{DataFrame, Candle};
        use chrono::DateTime;
        
        // Build filename
        let filename = if candle_type == "spot" {
            format!("{}_{}.json", pair, timeframe)
        } else {
            format!("{}_{}_{}.json", pair, timeframe, candle_type)
        };
        
        let filepath = self.datadir.join(&filename);
        
        if !filepath.exists() {
            return Ok(DataFrame::new());
        }
        
        // Load and parse the data
        let content = tokio::fs::read_to_string(&filepath).await?;
        let raw_data: Vec<serde_json::Value> = serde_json::from_str(&content)?;
        
        let mut df = DataFrame::new();
        
        for item in raw_data {
            if let Some(arr) = item.as_array()
                && arr.len() >= 6 {
                    let timestamp_ms = arr[0].as_i64().unwrap_or(0);
                    let timestamp = DateTime::from_timestamp_millis(timestamp_ms)
                        .unwrap_or_else(|| chrono::Utc::now());
                    
                    let open = arr[1].as_str().unwrap_or("0")
                        .parse::<f64>().unwrap_or(0.0);
                    let high = arr[2].as_str().unwrap_or("0")
                        .parse::<f64>().unwrap_or(0.0);
                    let low = arr[3].as_str().unwrap_or("0")
                        .parse::<f64>().unwrap_or(0.0);
                    let close = arr[4].as_str().unwrap_or("0")
                        .parse::<f64>().unwrap_or(0.0);
                    let volume = arr[5].as_str().unwrap_or("0")
                        .parse::<f64>().unwrap_or(0.0);
                    
                    df.push(Candle {
                        timestamp,
                        open,
                        high,
                        low,
                        close,
                        volume,
                    });
                }
        }
        
        Ok(df)
    }
}

/// Data file information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFileInfo {
    pub pair: String,
    pub timeframe: String,
    pub filepath: PathBuf,
    pub size: u64,
    pub candle_count: usize,
}

/// Data statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataStats {
    pub pair: String,
    pub timeframe: String,
    pub candle_count: usize,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub avg_volume: Decimal,
}
