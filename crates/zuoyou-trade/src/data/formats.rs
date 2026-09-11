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

/// Decimal → JSON 数值。
///
/// freqtrade 的 JSON 数据文件是 `[[ts_ms, open, high, low, close, volume], ...]`
/// 的**数值**数组；而 `Decimal` 的 serde 默认会序列化成字符串，因此这里显式转 f64。
fn decimal_to_json_number(value: Decimal) -> serde_json::Value {
    match value.to_f64().and_then(serde_json::Number::from_f64) {
        Some(n) => serde_json::Value::Number(n),
        // NaN/Inf 无法表示为 JSON 数值，退化为字符串以免丢数据
        None => serde_json::Value::String(value.to_string()),
    }
}

/// JSON 数值/字符串 → Decimal（两种写法都要能读）。
///
/// - freqtrade 生成的是数值：`42283.58`
/// - zuoyou 历史版本生成的是字符串：`"42283.58"`
///
/// 此前 `load_json` 只做 `as_str()`，导致读取 freqtrade 的数据文件时
/// **所有价格/数量静默变成 0**。
fn json_value_to_decimal(value: &serde_json::Value) -> Option<Decimal> {
    match value {
        serde_json::Value::Number(n) => {
            let raw = n.to_string();
            raw.parse::<Decimal>()
                .ok()
                .or_else(|| Decimal::from_scientific(&raw).ok())
        }
        serde_json::Value::String(s) => s.parse::<Decimal>().ok(),
        _ => None,
    }
}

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

    /// Save as JSON.
    ///
    /// 与 freqtrade `JsonDataHandler.ohlcv_store` 对齐：`orient="values"` 的**数值**数组
    /// `[[ts_ms, open, high, low, close, volume], ...]`，无缩进的紧凑输出。
    fn save_json(data: &[OHLCV], filepath: &Path) -> Result<()> {
        let file = File::create(filepath)?;
        let writer = BufWriter::new(file);

        let json_data: Vec<[serde_json::Value; 6]> = data
            .iter()
            .map(|candle| {
                [
                    serde_json::json!(candle.timestamp),
                    decimal_to_json_number(candle.open),
                    decimal_to_json_number(candle.high),
                    decimal_to_json_number(candle.low),
                    decimal_to_json_number(candle.close),
                    decimal_to_json_number(candle.volume),
                ]
            })
            .collect();

        serde_json::to_writer(writer, &json_data)?;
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
                    // 时间戳容错：freqtrade 写整数毫秒，但也接受字符串写法
                    let timestamp = arr[0]
                        .as_i64()
                        .or_else(|| arr[0].as_str().and_then(|s| s.parse::<i64>().ok()))
                        .ok_or_else(|| {
                            ZuoyouError::Configuration(format!("Invalid timestamp at index {}", idx))
                        })?;

                    let field = |i: usize, name: &str| -> Result<Decimal> {
                        json_value_to_decimal(&arr[i]).ok_or_else(|| {
                            ZuoyouError::Configuration(format!(
                                "Invalid {} at index {}: {}",
                                name, idx, arr[i]
                            ))
                        })
                    };

                    let open = field(1, "open")?;
                    let high = field(2, "high")?;
                    let low = field(3, "low")?;
                    let close = field(4, "close")?;
                    let volume = field(5, "volume")?;
                    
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

#[cfg(test)]
mod json_compat_tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn candle(timestamp: i64, open: Decimal, high: Decimal, low: Decimal, close: Decimal, volume: Decimal) -> OHLCV {
        OHLCV {
            timestamp,
            datetime: String::new(),
            open,
            high,
            low,
            close,
            volume,
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(name)
    }

    /// 读取 freqtrade 生成的**数值**数组 JSON。
    /// 回归点：修复前 `load_json` 只用 `as_str()`，会把所有价格静默读成 0。
    #[test]
    fn loads_freqtrade_numeric_json() {
        let path = temp_path("zuoyou_test_freqtrade_numeric.json");
        std::fs::write(
            &path,
            concat!(
                r"[[1704067200000,42283.58,42554.57,42261.02,42475.23,1271.68108],",
                r"[1704070800000,42475.23,42775.0,42431.65,42613.56,1196.37856]]"
            ),
        )
        .unwrap();

        let data = DataFormatHandler::load_data(&path, &DataFormat::Json).unwrap();
        assert_eq!(data.len(), 2);
        assert_eq!(data[0].timestamp, 1_704_067_200_000);
        assert_eq!(data[0].open, dec!(42283.58), "价格不得为 0");
        assert_eq!(data[0].high, dec!(42554.57));
        assert_eq!(data[0].low, dec!(42261.02));
        assert_eq!(data[0].close, dec!(42475.23));
        assert_ne!(data[0].volume, Decimal::ZERO, "成交量不得为 0");
        assert_eq!(data[1].close, dec!(42613.56));
        // datetime 由毫秒时间戳派生
        assert!(!data[0].datetime.is_empty());

        let _ = std::fs::remove_file(&path);
    }

    /// 写出的文件必须是**数值**数组（与 freqtrade `orient="values"` 对齐），不能带引号。
    #[test]
    fn saves_numeric_json_matching_freqtrade() {
        let path = temp_path("zuoyou_test_save_numeric.json");
        let data = vec![candle(
            1_704_067_200_000,
            dec!(42283.58),
            dec!(42554.57),
            dec!(42261.02),
            dec!(42475.23),
            dec!(1271.68108),
        )];

        DataFormatHandler::save_data(&data, &path, &DataFormat::Json).unwrap();

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(
            !raw.contains('"'),
            "JSON 数据文件必须是数值数组，不应出现字符串引号: {raw}"
        );
        assert!(
            raw.starts_with("[[1704067200000,42283.58,42554.57,42261.02,42475.23,1271.68108]]"),
            "格式与 freqtrade 不一致: {raw}"
        );

        // 往返一致
        let back = DataFormatHandler::load_data(&path, &DataFormat::Json).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].open, data[0].open);
        assert_eq!(back[0].volume, data[0].volume);

        let _ = std::fs::remove_file(&path);
    }

    /// 旧版 zuoyou 写出的**字符串**格式仍要能读（向后兼容）。
    #[test]
    fn loads_legacy_string_json() {
        let path = temp_path("zuoyou_test_legacy_string.json");
        std::fs::write(
            &path,
            r#"[[1704067200000,"42283.58","42554.57","42261.02","42475.23","1271.68108"]]"#,
        )
        .unwrap();

        let data = DataFormatHandler::load_data(&path, &DataFormat::Json).unwrap();
        assert_eq!(data.len(), 1);
        assert_eq!(data[0].open, dec!(42283.58));
        assert_eq!(data[0].volume, dec!(1271.68108));

        let _ = std::fs::remove_file(&path);
    }

    /// 端到端：直接读仓库里那个 freqtrade 生成的真实数据文件。
    /// 修复前这个文件里的价格会被全部读成 0。
    #[test]
    fn loads_repo_sample_data_file() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/binance/BTC_USDT-1h.json");
        if !path.exists() {
            eprintln!("跳过：样本数据文件不存在 ({})", path.display());
            return;
        }

        let data = DataFormatHandler::load_data(&path, &DataFormat::Json).unwrap();
        assert!(!data.is_empty(), "样本文件不应为空");

        // 首根蜡烛：[[1704067200000,42283.58,...]]
        assert_eq!(data[0].timestamp, 1_704_067_200_000);
        assert_eq!(data[0].open, dec!(42283.58));
        assert_ne!(data[0].open, Decimal::ZERO, "价格被读成 0 说明格式兼容性回归");
        assert!(data.iter().all(|c| c.open > Decimal::ZERO), "所有开盘价都应大于 0");
        assert!(data.iter().all(|c| c.volume > Decimal::ZERO), "所有成交量都应大于 0");
    }
}
