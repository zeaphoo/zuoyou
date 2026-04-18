/// Multi-format data support (JSON, CSV, Feather)
/// Mirrors freqtrade's data export/import capabilities
use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use std::sync::Arc;
use tracing::{info, warn};

use arrow::array::{Array, Float64Array, Int64Array, TimestampMillisecondArray, TimestampNanosecondArray};
use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use arrow::ipc::reader::FileReader;
use arrow::ipc::writer::{FileWriter, IpcWriteOptions};
use arrow::record_batch::RecordBatch;
use num_traits::{FromPrimitive, ToPrimitive};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;

/// Supported data formats
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataFormat {
    Json,
    Csv,
    Feather,
    Parquet,
}

impl DataFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(DataFormat::Json),
            "csv" => Ok(DataFormat::Csv),
            "feather" => Ok(DataFormat::Feather),
            "parquet" => Ok(DataFormat::Parquet),
            _ => Err(ZuoyouError::Configuration(
                format!("Unsupported data format: {}. Supported: json, csv, feather, parquet", s)
            )),
        }
    }
    
    pub fn extension(&self) -> &str {
        match self {
            DataFormat::Json => "json",
            DataFormat::Csv => "csv",
            DataFormat::Feather => "feather",
            DataFormat::Parquet => "parquet",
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
            DataFormat::Feather => Self::save_feather(data, filepath),
            DataFormat::Parquet => Self::save_parquet(data, filepath),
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
            DataFormat::Feather => Self::load_feather(filepath),
            DataFormat::Parquet => Self::load_parquet(filepath),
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

impl DataFormatHandler {
    /// Freqtrade-compatible OHLCV feather schema.
    ///
    /// Column order MUST match freqtrade's `DEFAULT_DATAFRAME_COLUMNS`:
    /// `["date", "open", "high", "low", "close", "volume"]`.
    /// `date` is stored as `Timestamp(Nanosecond, UTC)` and OHLCV as `Float64`,
    /// matching what `pandas.DataFrame.to_feather` produces.
    fn feather_ohlcv_schema() -> Arc<Schema> {
        Arc::new(Schema::new(vec![
            Field::new(
                "date",
                DataType::Timestamp(TimeUnit::Nanosecond, Some("UTC".into())),
                false,
            ),
            Field::new("open", DataType::Float64, false),
            Field::new("high", DataType::Float64, false),
            Field::new("low", DataType::Float64, false),
            Field::new("close", DataType::Float64, false),
            Field::new("volume", DataType::Float64, false),
        ]))
    }

    fn decimal_to_f64(d: &Decimal) -> f64 {
        d.to_f64().unwrap_or(0.0)
    }

    /// Save OHLCV data as Feather (Arrow IPC File) with LZ4 compression.
    /// File layout is compatible with freqtrade's FeatherDataHandler.
    fn save_feather(data: &[OHLCV], filepath: &Path) -> Result<()> {
        let (schema, batch) = Self::build_ohlcv_batch(data)?;

        let file = File::create(filepath)?;
        let writer = BufWriter::new(file);
        let options = IpcWriteOptions::default()
            .try_with_compression(Some(arrow::ipc::CompressionType::LZ4_FRAME))
            .map_err(|e| ZuoyouError::Configuration(format!("Feather compression error: {}", e)))?;

        let mut file_writer = FileWriter::try_new_with_options(writer, &schema, options)
            .map_err(|e| ZuoyouError::Configuration(format!("Feather writer error: {}", e)))?;
        file_writer
            .write(&batch)
            .map_err(|e| ZuoyouError::Configuration(format!("Feather write error: {}", e)))?;
        file_writer
            .finish()
            .map_err(|e| ZuoyouError::Configuration(format!("Feather finish error: {}", e)))?;

        info!("Saved {} candles to Feather format", data.len());
        Ok(())
    }

    /// Load OHLCV data from Feather.
    ///
    /// Accepts the `date` column as any of:
    /// - `Timestamp(Nanosecond, UTC)` (freqtrade default, what pandas writes),
    /// - `Timestamp(Millisecond, UTC)`,
    /// - raw `Int64` milliseconds.
    ///
    /// OHLCV columns must be `Float64` in the order
    /// `[open, high, low, close, volume]`.
    fn load_feather(filepath: &Path) -> Result<Vec<OHLCV>> {
        let file = File::open(filepath)?;
        let reader = BufReader::new(file);
        let file_reader = FileReader::try_new(reader, None)
            .map_err(|e| ZuoyouError::Configuration(format!("Feather reader error: {}", e)))?;

        let mut out = Vec::new();
        for batch_result in file_reader {
            let batch = batch_result.map_err(|e| {
                ZuoyouError::Configuration(format!("Feather batch read error: {}", e))
            })?;
            Self::extract_batch(&batch, &mut out)?;
        }
        info!("Loaded {} candles from Feather format", out.len());
        Ok(out)
    }

    fn extract_batch(batch: &RecordBatch, out: &mut Vec<OHLCV>) -> Result<()> {
        let schema = batch.schema();
        let get_col = |name: &str| -> Result<usize> {
            schema.index_of(name).map_err(|_| {
                ZuoyouError::Configuration(format!(
                    "Feather file missing required column: {}",
                    name
                ))
            })
        };

        let date_idx = get_col("date")?;
        let open_idx = get_col("open")?;
        let high_idx = get_col("high")?;
        let low_idx = get_col("low")?;
        let close_idx = get_col("close")?;
        let volume_idx = get_col("volume")?;

        // Extract date column, normalising to millisecond timestamps.
        let date_col = batch.column(date_idx);
        let dates_ms: Vec<i64> = match date_col.data_type() {
            DataType::Timestamp(TimeUnit::Nanosecond, _) => {
                let arr = date_col
                    .as_any()
                    .downcast_ref::<TimestampNanosecondArray>()
                    .ok_or_else(|| {
                        ZuoyouError::Configuration("date column downcast failed".into())
                    })?;
                (0..arr.len()).map(|i| arr.value(i) / 1_000_000).collect()
            }
            DataType::Timestamp(TimeUnit::Millisecond, _) => {
                let arr = date_col
                    .as_any()
                    .downcast_ref::<TimestampMillisecondArray>()
                    .ok_or_else(|| {
                        ZuoyouError::Configuration("date column downcast failed".into())
                    })?;
                (0..arr.len()).map(|i| arr.value(i)).collect()
            }
            DataType::Int64 => {
                let arr = date_col
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or_else(|| {
                        ZuoyouError::Configuration("date column downcast failed".into())
                    })?;
                (0..arr.len()).map(|i| arr.value(i)).collect()
            }
            other => {
                return Err(ZuoyouError::Configuration(format!(
                    "Unsupported date column type in feather file: {:?}",
                    other
                )));
            }
        };

        let ohlcv_arr = |idx: usize, name: &str| -> Result<&Float64Array> {
            batch
                .column(idx)
                .as_any()
                .downcast_ref::<Float64Array>()
                .ok_or_else(|| {
                    ZuoyouError::Configuration(format!(
                        "feather column '{}' must be Float64",
                        name
                    ))
                })
        };

        let open = ohlcv_arr(open_idx, "open")?;
        let high = ohlcv_arr(high_idx, "high")?;
        let low = ohlcv_arr(low_idx, "low")?;
        let close = ohlcv_arr(close_idx, "close")?;
        let volume = ohlcv_arr(volume_idx, "volume")?;

        out.reserve(batch.num_rows());
        for i in 0..batch.num_rows() {
            let ts = dates_ms[i];
            let datetime = chrono::DateTime::from_timestamp_millis(ts)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default();
            out.push(OHLCV {
                timestamp: ts,
                datetime,
                open: Decimal::from_f64(open.value(i)).unwrap_or_default(),
                high: Decimal::from_f64(high.value(i)).unwrap_or_default(),
                low: Decimal::from_f64(low.value(i)).unwrap_or_default(),
                close: Decimal::from_f64(close.value(i)).unwrap_or_default(),
                volume: Decimal::from_f64(volume.value(i)).unwrap_or_default(),
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            });
        }
        Ok(())
    }

    /// Build an Arrow `RecordBatch` matching freqtrade's OHLCV schema.
    /// Shared by feather and parquet writers.
    fn build_ohlcv_batch(data: &[OHLCV]) -> Result<(Arc<Schema>, RecordBatch)> {
        let schema = Self::feather_ohlcv_schema();

        let date: TimestampNanosecondArray = data
            .iter()
            .map(|c| Some(c.timestamp.saturating_mul(1_000_000)))
            .collect::<TimestampNanosecondArray>()
            .with_timezone("UTC");

        let open: Float64Array =
            data.iter().map(|c| Self::decimal_to_f64(&c.open)).collect();
        let high: Float64Array =
            data.iter().map(|c| Self::decimal_to_f64(&c.high)).collect();
        let low: Float64Array =
            data.iter().map(|c| Self::decimal_to_f64(&c.low)).collect();
        let close: Float64Array =
            data.iter().map(|c| Self::decimal_to_f64(&c.close)).collect();
        let volume: Float64Array =
            data.iter().map(|c| Self::decimal_to_f64(&c.volume)).collect();

        let batch = RecordBatch::try_new(
            schema.clone(),
            vec![
                Arc::new(date),
                Arc::new(open),
                Arc::new(high),
                Arc::new(low),
                Arc::new(close),
                Arc::new(volume),
            ],
        )
        .map_err(|e| ZuoyouError::Configuration(format!("Arrow batch error: {}", e)))?;

        Ok((schema, batch))
    }

    /// Save OHLCV data as Parquet with SNAPPY compression.
    ///
    /// Matches the layout produced by freqtrade's `ParquetDataHandler`,
    /// which relies on pandas' default `to_parquet` — SNAPPY compression
    /// and the `DEFAULT_DATAFRAME_COLUMNS` schema.
    fn save_parquet(data: &[OHLCV], filepath: &Path) -> Result<()> {
        let (schema, batch) = Self::build_ohlcv_batch(data)?;

        let file = File::create(filepath)?;
        let writer = BufWriter::new(file);
        let props = WriterProperties::builder()
            .set_compression(Compression::SNAPPY)
            .build();
        let mut arrow_writer = ArrowWriter::try_new(writer, schema, Some(props))
            .map_err(|e| ZuoyouError::Configuration(format!("Parquet writer error: {}", e)))?;
        arrow_writer
            .write(&batch)
            .map_err(|e| ZuoyouError::Configuration(format!("Parquet write error: {}", e)))?;
        arrow_writer
            .close()
            .map_err(|e| ZuoyouError::Configuration(format!("Parquet close error: {}", e)))?;

        info!("Saved {} candles to Parquet format", data.len());
        Ok(())
    }

    /// Load OHLCV data from Parquet. Accepts the same date-column
    /// variants as `load_feather` (see `extract_batch`).
    fn load_parquet(filepath: &Path) -> Result<Vec<OHLCV>> {
        let file = File::open(filepath)?;
        let builder = ParquetRecordBatchReaderBuilder::try_new(file)
            .map_err(|e| ZuoyouError::Configuration(format!("Parquet reader error: {}", e)))?;
        let reader = builder
            .build()
            .map_err(|e| ZuoyouError::Configuration(format!("Parquet build error: {}", e)))?;

        let mut out = Vec::new();
        for batch_result in reader {
            let batch = batch_result.map_err(|e| {
                ZuoyouError::Configuration(format!("Parquet batch read error: {}", e))
            })?;
            Self::extract_batch(&batch, &mut out)?;
        }
        info!("Loaded {} candles from Parquet format", out.len());
        Ok(out)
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
