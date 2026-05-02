use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::exchange::{CcxtAdapter, Exchange, OHLCV};
use crate::data::formats::{DataFormat, DataFormatHandler};
use chrono::NaiveDateTime;
use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use std::fs;
use tracing::{info, debug, warn};

/// Data download configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {
    pub exchange: String,
    pub pairs: Vec<String>,
    pub timeframes: Vec<String>,
    pub timerange: Option<String>,
    pub datadir: String,
    pub data_format: String, // json, csv
    pub erase: bool,
    pub trading_mode: String,
    pub candle_types: Vec<String>,
    pub max_concurrent_downloads: Option<usize>, // Number of parallel downloads (default: 5)
    pub prepend: bool, // Prepend data to existing file instead of overwriting
}

/// Data downloader
#[allow(dead_code)]
pub struct DataDownloader {
    config: Config,
    exchange: CcxtAdapter,
    datadir: PathBuf,
}

impl DataDownloader {
    pub fn new(config: Config) -> Result<Self> {
        let exchange_config = config.exchange.clone();
        let exchange = CcxtAdapter::from_name(exchange_config)?;
        
        let datadir = config.datadir.clone()
            .unwrap_or_else(|| "user_data/data".to_string());
        
        Ok(Self {
            config,
            exchange,
            datadir: PathBuf::from(datadir),
        })
    }
    
    /// Download OHLCV data for specified pairs and timeframes
    pub async fn download_data(&self, download_config: &DownloadConfig) -> Result<()> {
        info!("Starting data download...");
        info!("Exchange: {}", download_config.exchange);
        info!("Pairs: {:?}", download_config.pairs);
        info!("Timeframes: {:?}", download_config.timeframes);
        
        // Create data directory if not exists
        fs::create_dir_all(&self.datadir)?;
        
        // Build all download tasks
        let mut tasks = Vec::new();
        for pair in &download_config.pairs {
            for timeframe in &download_config.timeframes {
                tasks.push((pair.clone(), timeframe.clone()));
            }
        }
        
        info!("Total download tasks: {}", tasks.len());
        
        // Download in parallel with concurrency limit
        let concurrency_limit = download_config.max_concurrent_downloads.unwrap_or(5);
        let total_downloaded = self.download_parallel(&tasks, &download_config, concurrency_limit).await?;
        
        info!("Download complete! Total candles: {}", total_downloaded);
        Ok(())
    }
    
    /// Download multiple pair/timeframe combinations in parallel
    async fn download_parallel(
        &self,
        tasks: &[(String, String)],
        config: &DownloadConfig,
        concurrency_limit: usize,
    ) -> Result<usize> {
        use futures::stream::{self, StreamExt};
        
        let total_tasks = tasks.len();
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let total_candles = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        
        // Create a stream of tasks with concurrency limit
        let mut stream = stream::iter(tasks.iter())
            .map(|(pair, timeframe)| {
                let completed = completed.clone();
                let _total_candles = total_candles.clone();
                let config = config.clone();
                let datadir = self.datadir.clone();
                let exchange = self.exchange.clone();
                
                async move {
                    let task_num = completed.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                    info!("[{}/{}] Downloading {} {}...", task_num, total_tasks, pair, timeframe);
                    
                    match Self::download_pair_timeframe_static(
                        &exchange,
                        pair,
                        timeframe,
                        &config.timerange,
                    ).await {
                        Ok(ohlcv) => {
                            let count = ohlcv.len();
                            info!("[{}/{}] Downloaded {} candles for {} {}", 
                                  task_num, total_tasks, count, pair, timeframe);
                            
                            // Save data with prepend support
                            if let Err(e) = Self::save_ohlcv_data_static(
                                &datadir,
                                pair,
                                timeframe,
                                &ohlcv,
                                &config.data_format,
                                config.prepend,
                            ) {
                                warn!("Failed to save data for {} {}: {}", pair, timeframe, e);
                            }
                            
                            Ok(count)
                        }
                        Err(e) => {
                            warn!("[{}/{}] Failed to download {} {}: {}", 
                                  task_num, total_tasks, pair, timeframe, e);
                            Err(e)
                        }
                    }
                }
            })
            .buffer_unordered(concurrency_limit);
        
        // Process results
        let mut total_downloaded = 0;
        let mut failed_tasks = 0;
        
        while let Some(result) = stream.next().await {
            match result {
                Ok(count) => {
                    total_downloaded += count;
                }
                Err(_) => {
                    failed_tasks += 1;
                }
            }
        }
        
        if failed_tasks > 0 {
            warn!("Download completed with {} failed tasks", failed_tasks);
        }
        
        Ok(total_downloaded)
    }
    
    /// Static version of download_pair_timeframe for use in async tasks
    async fn download_pair_timeframe_static(
        exchange: &CcxtAdapter,
        pair: &str,
        timeframe: &str,
        timerange: &Option<String>,
    ) -> Result<Vec<OHLCV>> {
        let (since, limit) = if let Some(tr) = timerange {
            Self::parse_timerange_static(tr)?
        } else {
            (None, 1000)
        };
        
        let mut all_ohlcv = Vec::new();
        let mut current_since = since;
        
        loop {
            debug!("Fetching OHLCV for {} {} since {:?}", pair, timeframe, current_since);
            
            let batch = exchange.fetch_ohlcv(
                pair,
                timeframe,
                current_since,
                Some(limit),
            ).await?;
            
            if batch.is_empty() {
                break;
            }
            
            let last_timestamp = batch.last().map(|c| c.timestamp).unwrap_or(0);
            all_ohlcv.extend(batch);
            
            // Check if we've reached the end
            if let Some(end_since) = current_since {
                if last_timestamp >= end_since {
                    break;
                }
            }
            
            current_since = Some(last_timestamp + 1);
        }
        
        Ok(all_ohlcv)
    }
    
    /// Static version of save_ohlcv_data for use in async tasks
    fn save_ohlcv_data_static(
        datadir: &std::path::PathBuf,
        pair: &str,
        timeframe: &str,
        data: &[OHLCV],
        format: &str,
        prepend: bool,
    ) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }
        
        // Create pair directory
        let pair_dir = datadir.join(pair.replace('/', "_"));
        fs::create_dir_all(&pair_dir)?;
        
        let filename = format!("{}-{}.{}", 
            pair.replace('/', "_"),
            timeframe,
            format
        );
        
        let filepath = pair_dir.join(&filename);
        
        // If prepend is true, load existing data and merge
        let data_to_save = if prepend && filepath.exists() {
            debug!("Prepending data to existing file: {:?}", filepath);
            let existing_data = Self::load_ohlcv_data_static(&filepath, format)?;
            // Merge and remove duplicates based on timestamp
            let mut merged = data.to_vec();
            merged.extend(existing_data);
            // Sort by timestamp
            merged.sort_by_key(|c| c.timestamp);
            // Remove duplicates (keep first occurrence)
            merged.dedup_by(|a, b| a.timestamp == b.timestamp);
            merged
        } else {
            data.to_vec()
        };
        
        // Parse format and use handler
        let data_format = DataFormat::from_str(format)?;
        DataFormatHandler::save_data(&data_to_save, &filepath, &data_format)?;
        
        Ok(())
    }
    
    /// Static version of load_ohlcv_data for use in async tasks
    fn load_ohlcv_data_static(
        filepath: &std::path::PathBuf,
        format: &str,
    ) -> Result<Vec<OHLCV>> {
        if !filepath.exists() {
            return Ok(vec![]);
        }
        
        let data_format = DataFormat::from_str(format)?;
        DataFormatHandler::load_data(filepath, &data_format)
    }
    
    /// Static version of parse_timerange
    fn parse_timerange_static(timerange: &str) -> Result<(Option<i64>, usize)> {
        if timerange.is_empty() {
            return Ok((None, 1000));
        }
        
        // Format: "20200101-" or "20200101-20201231" or "-20201231"
        let parts: Vec<&str> = timerange.split('-').collect();
        
        let start = if parts[0].is_empty() {
            None
        } else {
            let dt = chrono::NaiveDate::parse_from_str(parts[0], "%Y%m%d")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid start date: {}", e)))?
                .and_hms_opt(0, 0, 0)
                .unwrap();
            Some(dt.and_utc().timestamp_millis())
        };
        
        let limit = if parts.len() > 1 && !parts[1].is_empty() {
            let end_dt = chrono::NaiveDate::parse_from_str(parts[1], "%Y%m%d")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid end date: {}", e)))?
                .and_hms_opt(0, 0, 0)
                .unwrap();
            
            if let Some(start_ts) = start {
                let end_ts = end_dt.and_utc().timestamp_millis();
                let duration_ms = end_ts - start_ts;
                // Estimate limit based on duration (assume 5m timeframe as default)
                let five_min_ms = 5 * 60 * 1000;
                (duration_ms / five_min_ms) as usize + 100
            } else {
                1000
            }
        } else {
            1000
        };
        
        Ok((start, limit))
    }
    
    /// Download data for a specific pair and timeframe
    #[allow(dead_code)]
    async fn download_pair_timeframe(
        &self,
        pair: &str,
        timeframe: &str,
        timerange: &Option<String>,
    ) -> Result<Vec<OHLCV>> {
        let (since, limit) = if let Some(tr) = timerange {
            self.parse_timerange(tr)?
        } else {
            (None, 1000)
        };
        
        let mut all_ohlcv = Vec::new();
        let mut current_since = since;
        
        loop {
            debug!("Fetching OHLCV for {} {} since {:?}", pair, timeframe, current_since);
            
            let batch = self.exchange.fetch_ohlcv(
                pair,
                timeframe,
                current_since,
                Some(limit),
            ).await?;
            
            if batch.is_empty() {
                break;
            }
            
            all_ohlcv.extend(batch.clone());
            
            // Check if we've reached the end
            if batch.len() < limit {
                break;
            }
            
            // Update since to fetch next batch
            if let Some(last) = batch.last() {
                current_since = Some(last.timestamp + 1);
            } else {
                break;
            }
            
            // Rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
        
        Ok(all_ohlcv)
    }
    
    /// Parse timerange string (format: "20210101-" or "20210101-20211231")
    #[allow(dead_code)]
    fn parse_timerange(&self, timerange: &str) -> Result<(Option<i64>, usize)> {
        let parts: Vec<&str> = timerange.split('-').collect();
        
        let since = if parts.is_empty() || parts[0].is_empty() {
            None
        } else {
            let dt = NaiveDateTime::parse_from_str(&format!("{}000000", parts[0]), "%Y%m%d%H%M%S")
                .map_err(|e| ZuoyouError::Configuration(format!("Invalid timerange: {}", e)))?;
            Some(dt.and_utc().timestamp_millis())
        };
        
        let limit = 1000; // Default limit per request
        
        Ok((since, limit))
    }
    
    /// Save OHLCV data to file
    #[allow(dead_code)]
    fn save_ohlcv_data(
        &self,
        pair: &str,
        timeframe: &str,
        data: &[OHLCV],
        format: &str,
    ) -> Result<()> {
        if data.is_empty() {
            warn!("No data to save for {} {}", pair, timeframe);
            return Ok(());
        }
        
        // Create pair directory
        let pair_dir = self.datadir.join(pair.replace('/', "_"));
        fs::create_dir_all(&pair_dir)?;
        
        let filename = format!("{}-{}.{}", 
            pair.replace('/', "_"),
            timeframe,
            format
        );
        
        let filepath = pair_dir.join(&filename);
        
        // Parse format and use handler
        let data_format = DataFormat::from_str(format)?;
        DataFormatHandler::save_data(data, &filepath, &data_format)?;
        
        debug!("Saved {} candles to {:?}", data.len(), filepath);
        Ok(())
    }
    
    /// List available data files
    pub fn list_data(&self) -> Result<Vec<DataFile>> {
        let mut files = Vec::new();
        
        if !self.datadir.exists() {
            return Ok(files);
        }
        
        for entry in fs::read_dir(&self.datadir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let pair_dir = entry.path();
                for file_entry in fs::read_dir(&pair_dir)? {
                    let file = file_entry?;
                    let path = file.path();
                    if matches!(
                        path.extension().and_then(|s| s.to_str()),
                        Some("json") | Some("csv") | Some("feather") | Some("parquet")
                    ) && let Ok(metadata) = file.metadata() {
                            files.push(DataFile {
                                pair: pair_dir.file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("")
                                    .replace('_', "/"),
                                timeframe: String::new(), // Extract from filename
                                filepath: path,
                                size: metadata.len(),
                            });
                        }
                }
            }
        }
        
        Ok(files)
    }
}

/// Data file information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFile {
    pub pair: String,
    pub timeframe: String,
    pub filepath: PathBuf,
    pub size: u64,
}

/// OHLCV data converter
pub struct DataConverter;

impl DataConverter {
    /// Convert OHLCV data between formats
    pub fn convert_format(
        input_path: &PathBuf,
        output_format: &str,
        erase: bool,
    ) -> Result<()> {
        // Read input
        let content = fs::read_to_string(input_path)?;
        let data: Vec<OHLCV> = serde_json::from_str(&content)?;
        
        // Convert to output format
        let output_path = input_path.with_extension(output_format);
        
        if erase && output_path.exists() {
            fs::remove_file(&output_path)?;
        }
        
        match output_format {
            "json" => {
                let json = serde_json::to_string_pretty(&data)?;
                fs::write(&output_path, json)?;
            }
            _ => {
                return Err(ZuoyouError::Configuration(
                    format!("Unsupported output format: {}", output_format)
                ));
            }
        }
        
        info!("Converted {:?} to {:?}", input_path, output_path);
        Ok(())
    }
    
    /// Convert trade data to OHLCV
    pub fn trades_to_ohlcv(
        _trades: &[crate::exchange::Trade],
        _timeframe: &str,
    ) -> Result<Vec<OHLCV>> {
        if _trades.is_empty() {
            return Ok(vec![]);
        }
        // Trades to OHLCV conversion would aggregate trades into candles
        debug!("Converting {} trades to {} OHLCV candles", _trades.len(), _timeframe);
        Ok(vec![])
    }
}
