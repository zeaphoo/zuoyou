/// Multi-format data support (JSON, CSV)
/// Mirrors freqtrade's data export/import capabilities
use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use tracing::{info, warn};

/// Supported data formats
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataFormat {
    Json,
    Csv,
}

impl DataFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(DataFormat::Json),
            "csv" => Ok(DataFormat::Csv),
            _ => Err(ZuoyouError::Configuration(
                format!("Unsupported data format: {}. Supported: json, csv", s)
            )),
        }
    }
    
    pub fn extension(&self) -> &str {
        match self {
            DataFormat::Json => "json",
            DataFormat::Csv => "csv",
        }
    }
}

/// Data format handler
pub struct DataFormatHandler;

impl DataFormatHandler {
    /// Save OHLCV data to file in specified format
    pub fn save_data(
        data: &[OHLCV],
        filepath: &Path,
        format: &DataFormat,
    ) -> Result<()> {
        if data.is_empty() {
            warn!("No data to save");
            return Ok(());
        }

        info!("Saving {} candles to {:?} in {:?} format", data.len(), filepath, format);

        match format {
            DataFormat::Json => Self::save_json(data, filepath),
            DataFormat::Csv => Self::save_csv(data, filepath),
        }
    }

    /// Load OHLCV data from file in specified format
    pub fn load_data(
        filepath: &Path,
        format: &DataFormat,
    ) -> Result<Vec<OHLCV>> {
        if !filepath.exists() {
            return Err(ZuoyouError::NotFound(
                format!("File not found: {:?}", filepath)
            ));
        }

        info!("Loading data from {:?} in {:?} format", filepath, format);

        match format {
            DataFormat::Json => Self::load_json(filepath),
            DataFormat::Csv => Self::load_csv(filepath),
        }
    }

    /// Save as JSON (existing format)
    fn save_json(data: &[OHLCV], filepath: &Path) -> Result<()> {
        let file = File::create(filepath)?;
        let writer = BufWriter::new(file);
        
        // Convert to array format for compatibility
        let json_data: Vec<Vec<serde_json::Value>> = data
            .iter()
            .map(|candle| {
                vec![
                    serde_json::json!(candle.timestamp),
                    serde_json::json!(candle.open.to_string()),
                    serde_json::json!(candle.high.to_string()),
                    serde_json::json!(candle.low.to_string()),
                    serde_json::json!(candle.close.to_string()),
                    serde_json::json!(candle.volume.to_string()),
                ]
            })
            .collect();
        
        serde_json::to_writer_pretty(writer, &json_data)?;
        Ok(())
    }

    /// Load from JSON
    fn load_json(filepath: &Path) -> Result<Vec<OHLCV>> {
        let file = File::open(filepath)?;
        let reader = BufReader::new(file);
        
        let raw_data: Vec<serde_json::Value> = serde_json::from_reader(reader)?;
        
        let mut data = Vec::new();
        for (idx, item) in raw_data.iter().enumerate() {
            if let Some(arr) = item.as_array()
                && arr.len() >= 6 {
                    let timestamp = arr[0].as_i64().ok_or_else(|| {
                        ZuoyouError::Configuration(format!("Invalid timestamp at index {}", idx))
                    })?;
                    
                    let open = arr[1].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid open at {}: {}", idx, e))
                        })?;
                    
                    let high = arr[2].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid high at {}: {}", idx, e))
                        })?;
                    
                    let low = arr[3].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid low at {}: {}", idx, e))
                        })?;
                    
                    let close = arr[4].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid close at {}: {}", idx, e))
                        })?;
                    
                    let volume = arr[5].as_str().unwrap_or("0")
                        .parse::<Decimal>().map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid volume at {}: {}", idx, e))
                        })?;
                    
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
        
        Ok(data)
    }

    /// Save as CSV
    fn save_csv(data: &[OHLCV], filepath: &Path) -> Result<()> {
        let mut wtr = csv::Writer::from_path(filepath)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        
        // Write header
        wtr.write_record(&["timestamp", "datetime", "open", "high", "low", "close", "volume"])
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        
        // Write data
        for candle in data {
            wtr.write_record(&[
                candle.timestamp.to_string(),
                candle.datetime.clone(),
                candle.open.to_string(),
                candle.high.to_string(),
                candle.low.to_string(),
                candle.close.to_string(),
                candle.volume.to_string(),
            ]).map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }
        
        wtr.flush()
            .map_err(|e| ZuoyouError::Configuration(format!("CSV flush error: {}", e)))?;
        info!("Saved {} candles to CSV format", data.len());
        Ok(())
    }

    /// Load from CSV
    fn load_csv(filepath: &Path) -> Result<Vec<OHLCV>> {
        let mut rdr = csv::Reader::from_path(filepath)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV read error: {}", e)))?;
        let mut data = Vec::new();
        
        for result in rdr.records() {
            let record = result.map_err(|e| ZuoyouError::Configuration(format!("CSV parse error: {}", e)))?;
            
            let timestamp: i64 = record[0].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timestamp: {}", e)))?;
            let datetime = record[1].to_string();
            let open: Decimal = record[2].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid open: {}", e)))?;
            let high: Decimal = record[3].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid high: {}", e)))?;
            let low: Decimal = record[4].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid low: {}", e)))?;
            let close: Decimal = record[5].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid close: {}", e)))?;
            let volume: Decimal = record[6].parse()
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid volume: {}", e)))?;
            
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
        
        info!("Loaded {} candles from CSV format", data.len());
        Ok(data)
    }
}

/// Get file format from filename
pub fn detect_format(filepath: &Path) -> Result<DataFormat> {
    let extension = filepath
        .extension()
        .and_then(|ext| ext.to_str())
        .ok_or_else(|| ZuoyouError::Configuration("File has no extension".to_string()))?;
    
    DataFormat::from_str(extension)
}
