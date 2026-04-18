/// Data lister module
/// 
/// This module provides functionality to list downloaded data,
/// compatible with freqtrade's data listing commands.

use crate::data::formats::DataFormat;
use crate::data::loader::DataLoader;
use crate::errors::{Result, ZuoyouError};
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};
use tracing::{debug, info};

/// Data lister for listing available data
pub struct DataLister {
    /// Data directory
    data_dir: PathBuf,
    /// Data format
    data_format: DataFormat,
}

/// Information about available data for a pair
#[derive(Debug, Clone, serde::Serialize)]
pub struct PairDataInfo {
    /// Trading pair
    pub pair: String,
    /// Exchange name
    pub exchange: String,
    /// Timeframes available
    pub timeframes: Vec<TimeframeInfo>,
    /// Trading mode
    #[serde(skip)]
    pub trading_mode: TradingMode,
}

/// Information about a timeframe
#[derive(Debug, Clone, serde::Serialize)]
pub struct TimeframeInfo {
    /// Timeframe string (e.g., "5m", "1h")
    pub timeframe: String,
    /// Start timestamp
    pub start_date: Option<DateTime<Utc>>,
    /// End timestamp
    pub end_date: Option<DateTime<Utc>>,
    /// Number of candles
    pub candle_count: Option<usize>,
    /// File size in bytes
    pub file_size: Option<u64>,
    /// File path
    #[serde(skip)]
    pub file_path: PathBuf,
}

/// Trading mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradingMode {
    Spot,
    Futures,
    Margin,
}

impl Default for TradingMode {
    fn default() -> Self {
        TradingMode::Spot
    }
}

impl std::fmt::Display for TradingMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TradingMode::Spot => write!(f, "spot"),
            TradingMode::Futures => write!(f, "futures"),
            TradingMode::Margin => write!(f, "margin"),
        }
    }
}

impl std::str::FromStr for TradingMode {
    type Err = ZuoyouError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "spot" => Ok(TradingMode::Spot),
            "futures" => Ok(TradingMode::Futures),
            "margin" => Ok(TradingMode::Margin),
            _ => Err(ZuoyouError::Configuration(format!(
                "Invalid trading mode: {}. Valid modes: spot, futures, margin",
                s
            ))),
        }
    }
}

/// Candle type for data
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandleType {
    Spot,
    Futures,
    Mark,
    Index,
    Premium,
    Funding,
}

impl Default for CandleType {
    fn default() -> Self {
        CandleType::Spot
    }
}

impl std::fmt::Display for CandleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CandleType::Spot => write!(f, "spot"),
            CandleType::Futures => write!(f, "futures"),
            CandleType::Mark => write!(f, "mark"),
            CandleType::Index => write!(f, "index"),
            CandleType::Premium => write!(f, "premium"),
            CandleType::Funding => write!(f, "funding"),
        }
    }
}

/// Configuration for listing data
#[derive(Debug, Clone)]
pub struct ListConfig {
    /// Exchange name
    pub exchange: String,
    /// Data directory
    pub data_dir: PathBuf,
    /// Data format
    pub data_format: DataFormat,
    /// Trading mode
    pub trading_mode: TradingMode,
    /// Show timerange
    pub show_timerange: bool,
    /// Pairs to filter (empty = all)
    pub pairs: Vec<String>,
    /// Candle type
    pub candle_type: CandleType,
}

impl Default for ListConfig {
    fn default() -> Self {
        Self {
            exchange: "binance".to_string(),
            data_dir: PathBuf::from("user_data/data"),
            data_format: DataFormat::Json,
            trading_mode: TradingMode::Spot,
            show_timerange: false,
            pairs: vec![],
            candle_type: CandleType::Spot,
        }
    }
}

/// Summary of data availability
#[derive(Debug, Clone)]
pub struct DataSummary {
    /// Total pairs
    pub total_pairs: usize,
    /// Total timeframes
    pub total_timeframes: usize,
    /// Total candles (if available)
    pub total_candles: Option<usize>,
    /// Date range
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    /// Pairs with missing data
    pub pairs_with_gaps: Vec<String>,
}

impl DataLister {
    /// Create a new DataLister
    pub fn new(data_dir: impl AsRef<Path>, data_format: DataFormat) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        
        if !data_dir.exists() {
            return Err(ZuoyouError::Configuration(
                format!("Data directory does not exist: {}", data_dir.display())
            ));
        }

        Ok(Self {
            data_dir,
            data_format,
        })
    }

    /// List all available data
    pub fn list_data(&self, config: &ListConfig) -> Result<Vec<PairDataInfo>> {
        let exchange_dir = self.data_dir
            .join(&config.exchange)
            .join(config.trading_mode.to_string());

        if !exchange_dir.exists() {
            info!("No data directory found: {}", exchange_dir.display());
            return Ok(vec![]);
        }

        let mut results = vec![];

        // Iterate through pair directories
        for entry in std::fs::read_dir(&exchange_dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            let pair = path.file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_uppercase())
                .unwrap_or_default();

            // Filter by pairs if specified
            if !config.pairs.is_empty() && !config.pairs.contains(&pair) {
                continue;
            }

            if let Some(info) = self.list_pair_data(&pair, &path, config)? {
                results.push(info);
            }
        }

        // Sort by pair name
        results.sort_by(|a, b| a.pair.cmp(&b.pair));

        Ok(results)
    }

    /// List data for a specific pair
    fn list_pair_data(
        &self,
        pair: &str,
        pair_dir: &Path,
        config: &ListConfig,
    ) -> Result<Option<PairDataInfo>> {
        let mut timeframes = vec![];

        // Iterate through timeframe files
        for entry in std::fs::read_dir(pair_dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            // Parse timeframe from filename
            let filename = path.file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            let parts: Vec<&str> = filename.split('_').collect();
            if parts.len() < 2 {
                continue;
            }

            let timeframe = parts[parts.len() - 1].to_string();

            // Get file metadata
            let metadata = std::fs::metadata(&path)?;
            let file_size = metadata.len();

            // Try to get timerange from file
            let (start_date, end_date, candle_count) = if config.show_timerange {
                self.get_file_timerange(&path, config)?
            } else {
                (None, None, None)
            };

            timeframes.push(TimeframeInfo {
                timeframe,
                start_date,
                end_date,
                candle_count,
                file_size: Some(file_size),
                file_path: path,
            });
        }

        if timeframes.is_empty() {
            return Ok(None);
        }

        // Sort timeframes
        timeframes.sort_by(|a, b| {
            let a_minutes = timeframe_to_minutes(&a.timeframe).unwrap_or(0);
            let b_minutes = timeframe_to_minutes(&b.timeframe).unwrap_or(0);
            a_minutes.cmp(&b_minutes)
        });

        Ok(Some(PairDataInfo {
            pair: pair.to_string(),
            exchange: config.exchange.clone(),
            timeframes,
            trading_mode: config.trading_mode,
        }))
    }

    /// Get timerange from a data file
    fn get_file_timerange(
        &self,
        path: &Path,
        _config: &ListConfig,
    ) -> Result<(Option<DateTime<Utc>>, Option<DateTime<Utc>>, Option<usize>)> {
        // Try to load and analyze the file
        let _loader = DataLoader::new(self.data_dir.clone());
        
        // This is a simplified implementation
        // In practice, you'd load the data and get the actual timerange
        debug!("Getting timerange for: {}", path.display());
        
        // Placeholder - would need to actually load and parse the data
        Ok((None, None, None))
    }

    /// List available pairs
    pub fn list_pairs(&self, config: &ListConfig) -> Result<Vec<String>> {
        let data = self.list_data(config)?;
        Ok(data.into_iter().map(|d| d.pair).collect())
    }

    /// List available timeframes for a pair
    pub fn list_timeframes(&self, pair: &str, config: &ListConfig) -> Result<Vec<String>> {
        let data = self.list_data(config)?;
        
        for pair_data in data {
            if pair_data.pair == pair {
                return Ok(pair_data.timeframes.into_iter()
                    .map(|t| t.timeframe)
                    .collect());
            }
        }
        
        Ok(vec![])
    }

    /// Get data summary
    pub fn get_summary(&self, config: &ListConfig) -> Result<DataSummary> {
        let data = self.list_data(config)?;
        
        let total_pairs = data.len();
        let total_timeframes: usize = data.iter()
            .map(|d| d.timeframes.len())
            .sum();

        // Calculate date range
        let mut min_date: Option<DateTime<Utc>> = None;
        let mut max_date: Option<DateTime<Utc>> = None;

        for pair_data in &data {
            for tf in &pair_data.timeframes {
                if let Some(start) = tf.start_date {
                    if min_date.map_or(true, |d| start < d) {
                        min_date = Some(start);
                    }
                }
                if let Some(end) = tf.end_date {
                    if max_date.map_or(true, |d| end > d) {
                        max_date = Some(end);
                    }
                }
            }
        }

        let date_range = match (min_date, max_date) {
            (Some(min), Some(max)) => Some((min, max)),
            _ => None,
        };

        Ok(DataSummary {
            total_pairs,
            total_timeframes,
            total_candles: None, // Would need to sum from all files
            date_range,
            pairs_with_gaps: vec![], // Would need gap analysis
        })
    }

    /// Check if data exists for a pair/timeframe combination
    pub fn data_exists(
        &self,
        pair: &str,
        timeframe: &str,
        config: &ListConfig,
    ) -> Result<bool> {
        let path = self.get_data_path(pair, timeframe, config);
        Ok(path.exists())
    }

    /// Get the path for a data file
    fn get_data_path(&self, pair: &str, timeframe: &str, config: &ListConfig) -> PathBuf {
        let filename = format!("{}_{}.{}.{}",
            pair.replace('/', "_"),
            timeframe,
            config.candle_type,
            self.data_format.extension()
        );

        self.data_dir
            .join(&config.exchange)
            .join(config.trading_mode.to_string())
            .join(pair.replace('/', ""))
            .join(filename)
    }

    /// Print data listing in a formatted way
    pub fn print_listing(&self, config: &ListConfig) -> Result<()> {
        let data = self.list_data(config)?;

        if data.is_empty() {
            println!("No data found in {}", self.data_dir.display());
            return Ok(());
        }

        println!("Available data for {} ({} mode):",
            config.exchange,
            config.trading_mode
        );
        println!();

        for pair_data in data {
            println!("Pair: {}", pair_data.pair);
            
            for tf in &pair_data.timeframes {
                if config.show_timerange {
                    let range_str = match (tf.start_date, tf.end_date) {
                        (Some(start), Some(end)) => {
                            format!(" [{} to {}]", 
                                start.format("%Y-%m-%d"),
                                end.format("%Y-%m-%d")
                            )
                        }
                        _ => " [timerange unknown]".to_string(),
                    };
                    println!("  {} - {}{}",
                        tf.timeframe,
                        format_file_size(tf.file_size.unwrap_or(0)),
                        range_str
                    );
                } else {
                    println!("  {} - {}",
                        tf.timeframe,
                        format_file_size(tf.file_size.unwrap_or(0))
                    );
                }
            }
            println!();
        }

        let summary = self.get_summary(config)?;
        println!("Summary: {} pairs, {} timeframes total",
            summary.total_pairs,
            summary.total_timeframes
        );

        Ok(())
    }

    /// Print listing in JSON format
    pub fn print_json(&self, config: &ListConfig) -> Result<()> {
        let data = self.list_data(config)?;
        let json = serde_json::to_string_pretty(&data)?;
        println!("{}", json);
        Ok(())
    }

    /// Print listing in CSV format
    pub fn print_csv(&self, config: &ListConfig) -> Result<()> {
        let data = self.list_data(config)?;
        
        // CSV header
        println!("pair,exchange,timeframe,start_date,end_date,file_size");
        
        for pair_data in data {
            for tf in &pair_data.timeframes {
                let start_str = tf.start_date
                    .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_default();
                let end_str = tf.end_date
                    .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_default();
                
                println!("{},{},{},{},{},{}",
                    pair_data.pair,
                    pair_data.exchange,
                    tf.timeframe,
                    start_str,
                    end_str,
                    tf.file_size.unwrap_or(0)
                );
            }
        }
        
        Ok(())
    }

    /// List trades data
    pub fn list_trades_data(&self, config: &ListConfig) -> Result<Vec<PairDataInfo>> {
        // Similar to list_data but for trades instead of OHLCV
        let exchange_dir = self.data_dir
            .join(&config.exchange)
            .join(format!("{}_trades", config.trading_mode));

        if !exchange_dir.exists() {
            info!("No trades data directory found: {}", exchange_dir.display());
            return Ok(vec![]);
        }

        let mut results = vec![];

        for entry in std::fs::read_dir(&exchange_dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            let pair = path.file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_uppercase())
                .unwrap_or_default();

            if !config.pairs.is_empty() && !config.pairs.contains(&pair) {
                continue;
            }

            // Get file info
            let mut total_size = 0u64;
            let mut file_count = 0usize;

            for file_entry in std::fs::read_dir(&path)? {
                let file_entry = file_entry?;
                let file_path = file_entry.path();

                if file_path.is_file() {
                    if let Ok(metadata) = std::fs::metadata(&file_path) {
                        total_size += metadata.len();
                        file_count += 1;
                    }
                }
            }

            if file_count > 0 {
                results.push(PairDataInfo {
                    pair,
                    exchange: config.exchange.clone(),
                    timeframes: vec![TimeframeInfo {
                        timeframe: "trades".to_string(),
                        start_date: None,
                        end_date: None,
                        candle_count: Some(file_count),
                        file_size: Some(total_size),
                        file_path: path,
                    }],
                    trading_mode: config.trading_mode,
                });
            }
        }

        results.sort_by(|a, b| a.pair.cmp(&b.pair));
        Ok(results)
    }
}

/// Convert timeframe to minutes for sorting
fn timeframe_to_minutes(timeframe: &str) -> Option<i32> {
    if timeframe.is_empty() {
        return None;
    }

    let value: i32 = timeframe[..timeframe.len()-1]
        .parse()
        .ok()?;

    let unit = &timeframe[timeframe.len()-1..];

    let minutes = match unit {
        "m" => value,
        "h" => value * 60,
        "d" => value * 60 * 24,
        "w" => value * 60 * 24 * 7,
        "M" => value * 60 * 24 * 30, // Approximate
        _ => return None,
    };

    Some(minutes)
}

/// Format file size for display
fn format_file_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    
    if size == 0 {
        return "0 B".to_string();
    }

    let exp = (size as f64).log(1024.0).min(UNITS.len() as f64 - 1.0) as usize;
    let value = size as f64 / 1024f64.powi(exp as i32);

    if exp == 0 {
        format!("{} {}", size, UNITS[exp])
    } else {
        format!("{:.2} {}", value, UNITS[exp])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_timeframe_to_minutes() {
        assert_eq!(timeframe_to_minutes("1m"), Some(1));
        assert_eq!(timeframe_to_minutes("5m"), Some(5));
        assert_eq!(timeframe_to_minutes("1h"), Some(60));
        assert_eq!(timeframe_to_minutes("1d"), Some(1440));
        assert_eq!(timeframe_to_minutes("1w"), Some(10080));
        assert_eq!(timeframe_to_minutes("invalid"), None);
    }

    #[test]
    fn test_format_file_size() {
        assert_eq!(format_file_size(0), "0 B");
        assert_eq!(format_file_size(512), "512 B");
        assert_eq!(format_file_size(1024), "1.00 KB");
        assert_eq!(format_file_size(1536), "1.50 KB");
        assert_eq!(format_file_size(1024 * 1024), "1.00 MB");
    }

    #[test]
    fn test_trading_mode_from_str() {
        assert_eq!(TradingMode::from_str("spot").unwrap(), TradingMode::Spot);
        assert_eq!(TradingMode::from_str("futures").unwrap(), TradingMode::Futures);
        assert_eq!(TradingMode::from_str("margin").unwrap(), TradingMode::Margin);
        assert!(TradingMode::from_str("invalid").is_err());
    }
}
