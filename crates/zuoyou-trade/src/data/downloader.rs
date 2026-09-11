/// Data downloader module
///
/// Provides data download functionality compatible with Freqtrade's
/// download-data command, including incremental resume, prepend,
/// erase, and parallel downloads.
use crate::config::Config;
use crate::data::formats::{DataFormat, DataFormatHandler};
use crate::data::validation::DataValidator;
use crate::exchange::{CcxtAdapter, Exchange, OHLCV, Trade};
use crate::errors::{ZuoyouError, Result};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tracing::{info, debug, warn, error};

/// Data file information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFile {
    pub pair: String,
    pub timeframe: String,
    pub filepath: PathBuf,
    pub size: u64,
}

/// Data download configuration (mirrors Freqtrade CLI args)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {
    pub exchange: String,
    pub pairs: Vec<String>,
    pub timeframes: Vec<String>,
    pub timerange: Option<String>,
    pub datadir: String,
    pub data_format: String,
    pub erase: bool,
    pub trading_mode: String,
    pub candle_types: Vec<String>,
    pub max_concurrent_downloads: Option<usize>,
    pub prepend: bool,
    pub new_pairs_days: Option<u32>,
    pub download_trades: bool,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            exchange: "binance".to_string(),
            pairs: vec![],
            timeframes: vec!["5m".to_string()],
            timerange: None,
            datadir: "user_data/data".to_string(),
            data_format: "json".to_string(),
            erase: false,
            trading_mode: "spot".to_string(),
            candle_types: vec!["spot".to_string()],
            max_concurrent_downloads: Some(5),
            prepend: false,
            new_pairs_days: Some(30),
            download_trades: false,
        }
    }
}

/// Data downloader - Freqtrade-compatible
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

    // =========================================================================
    // Public API: download_data
    // =========================================================================

    /// Download OHLCV data for specified pairs and timeframes.
    /// Mirrors Freqtrade's `refresh_backtest_ohlcv_data`.
    pub async fn download_data(&self, dl_cfg: &DownloadConfig) -> Result<()> {
        info!("Starting data download...");
        info!("  Exchange:    {}", dl_cfg.exchange);
        info!("  Pairs:       {:?}", dl_cfg.pairs);
        info!("  Timeframes:  {:?}", dl_cfg.timeframes);
        info!("  Timerange:   {:?}", dl_cfg.timerange);
        info!("  Data dir:    {}", self.datadir.display());
        info!("  Format:      {}", dl_cfg.data_format);
        info!("  Erase:       {}", dl_cfg.erase);
        info!("  Prepend:     {}", dl_cfg.prepend);
        info!("  Candle types: {:?}", dl_cfg.candle_types);

        if dl_cfg.pairs.is_empty() {
            return Err(ZuoyouError::Configuration(
                "No pairs specified for download. Use --pairs to specify trading pairs.".into(),
            ));
        }

        fs::create_dir_all(&self.datadir)?;

        let mut total_downloaded = 0;

        // Download OHLCV data (spot/futures candles)
        let has_ohlcv_types = dl_cfg.candle_types.iter().any(|ct| {
            matches!(ct.to_lowercase().as_str(), "spot" | "futures" | "mark" | "index" | "premium")
        });

        if has_ohlcv_types {
            let mut tasks: Vec<(String, String)> = Vec::new();
            for pair in &dl_cfg.pairs {
                for tf in &dl_cfg.timeframes {
                    tasks.push((pair.clone(), tf.clone()));
                }
            }
            let concurrency = dl_cfg.max_concurrent_downloads.unwrap_or(5);
            total_downloaded += self.download_parallel(&tasks, dl_cfg, concurrency).await?;
        }

        // Download funding rate history
        if dl_cfg.candle_types.iter().any(|ct| ct.to_lowercase() == "funding") {
            total_downloaded += self.download_funding_rates(dl_cfg).await?;
        }

        info!("Download complete! Total records downloaded: {}", total_downloaded);
        Ok(())
    }

    /// Download trades data and optionally convert to OHLCV.
    /// Mirrors Freqtrade's `refresh_backtest_trades_data`.
    pub async fn download_trades(&self, dl_cfg: &DownloadConfig) -> Result<()> {
        info!("Starting trades data download...");

        if dl_cfg.pairs.is_empty() {
            return Err(ZuoyouError::Configuration("No pairs specified".into()));
        }

        let trades_dir = self.datadir.join("trades");
        fs::create_dir_all(&trades_dir)?;

        for pair in &dl_cfg.pairs {
            info!("Downloading trades for {}...", pair);
            let (since_ms, until_ms) = Self::parse_timerange_opt(&dl_cfg.timerange)?;

            let all_trades = self
                .fetch_trades_paginated(pair, since_ms, until_ms)
                .await?;

            info!("  Downloaded {} trades for {}", all_trades.len(), pair);

            // Save trades as JSON
            let filename = format!("{}-trades.json", pair.replace('/', "_"));
            let filepath = trades_dir.join(&filename);

            // If prepend, load existing and merge
            let trades_to_save = if dl_cfg.prepend && filepath.exists() {
                let mut existing = self.load_trades_from_file(&filepath)?;
                let new_count = all_trades.len();
                existing.extend(all_trades);
                // Deduplicate by trade id
                existing.sort_by_key(|t| t.timestamp);
                existing.dedup_by(|a, b| a.id == b.id);
                info!("  Merged {} new + {} existing = {} total trades", new_count, existing.len() - new_count, existing.len());
                existing
            } else if dl_cfg.erase {
                all_trades
            } else {
                let existing = self.load_trades_from_file(&filepath).unwrap_or_default();
                let new_count = all_trades.len();
                let existing_count = existing.len();
                let mut merged = existing;
                merged.extend(all_trades);
                merged.sort_by_key(|t| t.timestamp);
                merged.dedup_by(|a, b| a.id == b.id);
                info!("  Merged {} new + {} existing = {} total trades", new_count, existing_count, merged.len());
                merged
            };

            let json = serde_json::to_string_pretty(&trades_to_save)?;
            fs::write(&filepath, json)?;
            info!("  Saved {} trades to {:?}", trades_to_save.len(), filepath);

            // Optional: convert trades to OHLCV
            if !dl_cfg.download_trades {
                for tf in &dl_cfg.timeframes {
                    let ohlcv = self.trades_to_ohlcv(&trades_to_save, tf)?;
                    if !ohlcv.is_empty() {
                        let ohlcv_count = ohlcv.len();
                        Self::save_ohlcv_data_static(
                            &self.datadir,
                            pair,
                            tf,
                            &ohlcv,
                            &dl_cfg.data_format,
                            dl_cfg.prepend,
                        )?;
                        info!(
                            "  Converted {} trades to {} OHLCV candles ({})",
                            trades_to_save.len(),
                            ohlcv_count,
                            tf
                        );
                    }
                }
            }
        }

        Ok(())
    }

    // =========================================================================
    // Funding rate download
    // =========================================================================

    /// Download funding rate history for specified pairs.
    /// Mirrors Freqtrade's funding rate download functionality.
    pub async fn download_funding_rates(&self, dl_cfg: &DownloadConfig) -> Result<usize> {
        use crate::exchange::exchanges::{BinanceExchange, BybitExchange, OKXExchange, ExchangeFactory};
        use crate::exchange::interface::FundingRateHistory;

        info!("Downloading funding rate history...");

        let (since_ms, until_ms) = Self::parse_timerange_opt(&dl_cfg.timerange)?;

        let funding_dir = self.datadir.join("funding_rates");
        fs::create_dir_all(&funding_dir)?;

        let mut total_count = 0;
        let exchange_name = &dl_cfg.exchange;

        for pair in &dl_cfg.pairs {
            info!("  Downloading funding rates for {}...", pair);

            // Create exchange-specific instance based on exchange name
            let history: Vec<FundingRateHistory> = match exchange_name.to_lowercase().as_str() {
                "binance" => {
                    let config = self.config.exchange.clone();
                    let ex = BinanceExchange::new(config)?;
                    ex.fetch_funding_rate_history(pair, since_ms, None)
                        .await?
                }
                "bybit" => {
                    let config = self.config.exchange.clone();
                    let ex = BybitExchange::new(config)?;
                    ex.fetch_funding_rate_history(pair, since_ms, None)
                        .await?
                }
                "okx" | "okex" => {
                    let config = self.config.exchange.clone();
                    let ex = OKXExchange::new(config)?;
                    ex.fetch_funding_rate_history(pair, since_ms, None)
                        .await?
                }
                other => {
                    warn!("Funding rate download not supported for exchange: {}", other);
                    continue;
                }
            };

            if history.is_empty() {
                info!("    No funding rate data for {}", pair);
                continue;
            }

            // Filter by timerange if specified
            let filtered: Vec<_> = history.into_iter()
                .filter(|h| {
                    let ts = h.timestamp;
                    if let Some(since) = since_ms {
                        if ts < since { return false; }
                    }
                    if let Some(until) = until_ms {
                        if ts > until { return false; }
                    }
                    true
                })
                .collect();

            // Save to JSON file
            let filename = format!("{}-funding.json", pair.replace('/', "_"));
            let filepath = funding_dir.join(&filename);

            // Handle prepend/erase modes
            let to_save = if dl_cfg.prepend && filepath.exists() {
                let mut existing = self.load_funding_rates_from_file(&filepath)?;
                let new_count = filtered.len();
                existing.extend(filtered);
                existing.sort_by_key(|h| h.timestamp);
                existing.dedup_by(|a, b| a.timestamp == b.timestamp);
                info!("    Merged {} new + {} existing = {} total", new_count, existing.len() - new_count, existing.len());
                existing
            } else if dl_cfg.erase {
                filtered
            } else {
                let existing = self.load_funding_rates_from_file(&filepath).unwrap_or_default();
                let new_count = filtered.len();
                let existing_count = existing.len();
                let mut merged = existing;
                merged.extend(filtered);
                merged.sort_by_key(|h| h.timestamp);
                merged.dedup_by(|a, b| a.timestamp == b.timestamp);
                info!("    Merged {} new + {} existing = {} total", new_count, existing_count, merged.len());
                merged
            };

            let json = serde_json::to_string_pretty(&to_save)?;
            fs::write(&filepath, json)?;
            let saved = to_save.len();
            info!("    Saved {} funding rates to {:?}", saved, filepath);
            total_count += saved;
        }

        info!("Funding rate download complete: {} total records", total_count);
        Ok(total_count)
    }

    /// Load funding rates from a JSON file.
    fn load_funding_rates_from_file(&self, filepath: &PathBuf) -> Result<Vec<crate::exchange::interface::FundingRateHistory>> {
        let content = fs::read_to_string(filepath)?;
        let rates: Vec<crate::exchange::interface::FundingRateHistory> = serde_json::from_str(&content)?;
        Ok(rates)
    }

    // =========================================================================
    // Parallel download engine
    // =========================================================================

    async fn download_parallel(
        &self,
        tasks: &[(String, String)],
        dl_cfg: &DownloadConfig,
        concurrency_limit: usize,
    ) -> Result<usize> {
        use futures::stream::{self, StreamExt};

        let total_tasks = tasks.len();
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let mut stream = stream::iter(tasks.iter())
            .map(|(pair, timeframe)| {
                let completed = completed.clone();
                let dl_cfg = dl_cfg.clone();
                let datadir = self.datadir.clone();
                let exchange = self.exchange.clone();

                async move {
                    let task_num =
                        completed.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                    info!(
                        "[{}/{}] Downloading {} {}...",
                        task_num, total_tasks, pair, timeframe
                    );

                    let ohlcv = match Self::download_pair_timeframe_with_resume(
                        &exchange,
                        &datadir,
                        pair,
                        timeframe,
                        &dl_cfg,
                    )
                    .await
                    {
                        Ok(data) => data,
                        Err(e) => {
                            warn!(
                                "[{}/{}] Failed to download {} {}: {}",
                                task_num, total_tasks, pair, timeframe, e
                            );
                            return Ok::<usize, ZuoyouError>(0);
                        }
                    };

                    let count = ohlcv.len();
                    info!(
                        "[{}/{}] Downloaded {} candles for {} {}",
                        task_num, total_tasks, count, pair, timeframe
                    );

                    if let Err(e) = Self::save_ohlcv_data_static(
                        &datadir,
                        pair,
                        timeframe,
                        &ohlcv,
                        &dl_cfg.data_format,
                        dl_cfg.prepend,
                    ) {
                        warn!("Failed to save {} {}: {}", pair, timeframe, e);
                    }

                    Ok(count)
                }
            })
            .buffer_unordered(concurrency_limit);

        let mut total_downloaded = 0;
        let mut failed_tasks = 0;

        while let Some(result) = stream.next().await {
            match result {
                Ok(count) => total_downloaded += count,
                Err(e) => {
                    warn!("Download task error: {}", e);
                    failed_tasks += 1;
                }
            }
        }

        if failed_tasks > 0 {
            warn!("Download completed with {} failed tasks", failed_tasks);
        }

        Ok(total_downloaded)
    }

    // =========================================================================
    // Core download logic with incremental resume (Freqtrade-compatible)
    // =========================================================================

    /// Download a single pair/timeframe with intelligent resume logic.
    ///
    /// Freqtrade behavior:
    /// 1. If `erase` is true → download full range, overwrite everything
    /// 2. If `prepend` is true → download data *before* existing data
    /// 3. Otherwise → download data *after* existing data (incremental)
    /// 4. If no existing data and no timerange → download `new_pairs_days` worth
    async fn download_pair_timeframe_with_resume(
        exchange: &CcxtAdapter,
        datadir: &PathBuf,
        pair: &str,
        timeframe: &str,
        dl_cfg: &DownloadConfig,
    ) -> Result<Vec<OHLCV>> {
        let fmt = DataFormat::from_str(&dl_cfg.data_format)?;
        let filepath = Self::get_ohlcv_filepath(datadir, pair, timeframe, &fmt);

        // Step 1: Determine download boundaries
        let (req_since, req_until) = Self::parse_timerange_opt(&dl_cfg.timerange)?;

        let existing_data = if filepath.exists() && !dl_cfg.erase {
            match DataFormatHandler::load_data(&filepath, &fmt) {
                Ok(d) => d,
                Err(e) => {
                    warn!(
                        "Could not load existing data for {} {}: {}",
                        pair, timeframe, e
                    );
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };

        // Step 2: Calculate since/until based on existing data + config
        let existing_count = existing_data.len();
        let (download_since, download_until) =
            Self::calculate_download_range(&existing_data, req_since, req_until, dl_cfg)?;

        info!(
            "  {} {} download range: {:?} -> {:?} (existing: {} candles)",
            pair,
            timeframe,
            download_since.map(|t| format_ts(t)),
            download_until.map(|t| format_ts(t)),
            existing_count
        );

        // Step 3: Fetch from exchange with pagination
        let new_data = Self::fetch_ohlcv_paginated(
            exchange,
            pair,
            timeframe,
            download_since,
            download_until,
        )
        .await?;

        if new_data.is_empty() {
            info!("  {} {} no new data to download", pair, timeframe);
            return Ok(existing_data);
        }

        // Step 4: Merge with existing data
        let new_count = new_data.len();
        let merged = if existing_data.is_empty() {
            new_data
        } else {
            merge_ohlcv_data(existing_data, new_data)
        };

        // Step 5: Validate and clean
        let cleaned = DataValidator::remove_duplicates(&merged);
        let mut sorted = cleaned;
        DataValidator::sort_candles(&mut sorted);
        let valid = DataValidator::remove_invalid(&sorted);

        info!(
            "  {} {} final: {} candles (downloaded {}, merged {})",
            pair,
            timeframe,
            valid.len(),
            new_count,
            existing_count
        );

        Ok(valid)
    }

    // =========================================================================
    // Fetch OHLCV with pagination
    // =========================================================================

    async fn fetch_ohlcv_paginated(
        exchange: &CcxtAdapter,
        pair: &str,
        timeframe: &str,
        since_ms: Option<i64>,
        until_ms: Option<i64>,
    ) -> Result<Vec<OHLCV>> {
        let mut all_ohlcv = Vec::new();
        let mut current_since = since_ms;
        let default_limit = 1000;

        loop {
            debug!(
                "Fetching {} {} since {:?}",
                pair, timeframe, current_since
            );

            let batch = exchange
                .fetch_ohlcv(pair, timeframe, current_since, Some(default_limit))
                .await?;

            let batch_len = batch.len();
            if batch_len == 0 {
                break;
            }

            let last_ts = batch.last().map(|c| c.timestamp).unwrap_or(0);

            // Filter by until_ms if specified
            let filtered: Vec<OHLCV> = if let Some(until) = until_ms {
                batch.into_iter().filter(|c| c.timestamp <= until).collect()
            } else {
                batch
            };

            all_ohlcv.extend(filtered);

            // Check termination
            if let Some(until) = until_ms {
                if last_ts >= until {
                    break;
                }
            }

            // If we got fewer candles than limit, we've reached the end
            if batch_len < default_limit {
                break;
            }

            current_since = Some(last_ts + 1);

            // Rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        // Sort and deduplicate
        all_ohlcv.sort_by_key(|c| c.timestamp);
        all_ohlcv.dedup_by(|a, b| a.timestamp == b.timestamp);

        Ok(all_ohlcv)
    }

    // =========================================================================
    // Fetch Trades with pagination
    // =========================================================================

    async fn fetch_trades_paginated(
        &self,
        pair: &str,
        since_ms: Option<i64>,
        until_ms: Option<i64>,
    ) -> Result<Vec<Trade>> {
        let mut all_trades = Vec::new();
        let mut current_since = since_ms.unwrap_or_else(|| {
            // Default: 30 days ago
            let now = chrono::Utc::now();
            let thirty_days = chrono::Duration::days(30);
            (now - thirty_days).timestamp_millis()
        });
        let default_limit = 1000;

        loop {
            debug!("Fetching trades for {} since {}", pair, current_since);

            let batch = self
                .exchange
                .fetch_trades(pair, Some(current_since), Some(default_limit))
                .await?;

            let batch_len = batch.len();
            if batch_len == 0 {
                break;
            }

            let last_ts = batch.last().map(|t| t.timestamp).unwrap_or(0);

            let filtered: Vec<Trade> = if let Some(until) = until_ms {
                batch.into_iter().filter(|t| t.timestamp <= until).collect()
            } else {
                batch
            };

            all_trades.extend(filtered);

            if let Some(until) = until_ms {
                if last_ts >= until {
                    break;
                }
            }

            if batch_len < default_limit {
                break;
            }

            current_since = last_ts + 1;
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        all_trades.sort_by_key(|t| t.timestamp);
        all_trades.dedup_by(|a, b| a.id == b.id);

        Ok(all_trades)
    }

    // =========================================================================
    // Trades → OHLCV conversion (complete implementation)
    // =========================================================================

    /// Convert trades to OHLCV candles.
    /// Mirrors Freqtrade's `convert_trades_to_ohlcv`.
    fn trades_to_ohlcv(&self, trades: &[Trade], timeframe: &str) -> Result<Vec<OHLCV>> {
        if trades.is_empty() {
            return Ok(Vec::new());
        }

        let tf_ms = timeframe_to_ms(timeframe)?;

        // Group trades by candle timestamp
        let mut candle_map: std::collections::BTreeMap<i64, Vec<&Trade>> =
            std::collections::BTreeMap::new();

        for trade in trades {
            let candle_ts = (trade.timestamp / tf_ms as i64) * tf_ms as i64;
            candle_map.entry(candle_ts).or_default().push(trade);
        }

        let mut ohlcv = Vec::new();

        for (candle_ts, candle_trades) in &candle_map {
            if candle_trades.is_empty() {
                continue;
            }

            let first_trade = candle_trades[0];
            let last_trade = candle_trades[candle_trades.len() - 1];

            let open = first_trade.price;
            let close = last_trade.price;
            let high = candle_trades
                .iter()
                .map(|t| t.price)
                .fold(rust_decimal::Decimal::ZERO, |a, b| a.max(b));
            let low = candle_trades
                .iter()
                .map(|t| t.price)
                .fold(rust_decimal::Decimal::MAX, |a, b| a.min(b));
            let volume = candle_trades
                .iter()
                .map(|t| t.amount)
                .fold(rust_decimal::Decimal::ZERO, |a, b| a + b);

            let datetime = chrono::DateTime::from_timestamp_millis(*candle_ts)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default();

            ohlcv.push(OHLCV {
                timestamp: *candle_ts,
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

        Ok(ohlcv)
    }

    fn load_trades_from_file(&self, filepath: &PathBuf) -> Result<Vec<Trade>> {
        if !filepath.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(filepath)?;
        serde_json::from_str(&content).map_err(|e| {
            ZuoyouError::Configuration(format!("Failed to parse trades file: {}", e))
        })
    }

    // =========================================================================
    // Helpers: timerange, filepath, download range
    // =========================================================================

    /// Parse optional timerange string into (since_ms, until_ms).
    fn parse_timerange_opt(timerange: &Option<String>) -> Result<(Option<i64>, Option<i64>)> {
        match timerange {
            Some(tr) => {
                if tr.is_empty() {
                    return Ok((None, None));
                }
                let parts: Vec<&str> = tr.split('-').collect();
                let start = if parts.is_empty() || parts[0].is_empty() {
                    None
                } else {
                    let dt = chrono::NaiveDate::parse_from_str(parts[0], "%Y%m%d").map_err(
                        |e| ZuoyouError::Configuration(format!("Invalid start date: {}", e)),
                    )?;
                    Some(dt.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
                };
                let end = if parts.len() > 1 && !parts[1].is_empty() {
                    let dt =
                        chrono::NaiveDate::parse_from_str(parts[1], "%Y%m%d").map_err(|e| {
                            ZuoyouError::Configuration(format!("Invalid end date: {}", e))
                        })?;
                    Some(
                        dt.and_hms_opt(23, 59, 59)
                            .unwrap()
                            .and_utc()
                            .timestamp_millis(),
                    )
                } else {
                    None
                };
                Ok((start, end))
            }
            None => Ok((None, None)),
        }
    }

    /// Calculate the actual download range based on existing data and config.
    ///
    /// This is the key function that implements Freqtrade's smart resume logic:
    /// - erase=true → use timerange only, ignore existing data
    /// - prepend=true → download from timerange start to existing data start
    /// - normal → download from existing data end to timerange end (or now)
    fn calculate_download_range(
        existing: &[OHLCV],
        req_since: Option<i64>,
        req_until: Option<i64>,
        dl_cfg: &DownloadConfig,
    ) -> Result<(Option<i64>, Option<i64>)> {
        if dl_cfg.erase {
            // Erase mode: use requested range directly
            return Ok((req_since, req_until));
        }

        if existing.is_empty() {
            // No existing data: use requested range or default to new_pairs_days
            if req_since.is_some() {
                return Ok((req_since, req_until));
            }
            let days = dl_cfg.new_pairs_days.unwrap_or(30);
            let now = chrono::Utc::now().timestamp_millis();
            let since = now - (days as i64 * 24 * 60 * 60 * 1000);
            return Ok((Some(since), req_until));
        }

        let existing_start = existing.first().unwrap().timestamp;
        let existing_end = existing.last().unwrap().timestamp;

        if dl_cfg.prepend {
            // Prepend mode: download data *before* existing data
            let download_until = Some(existing_start - 1);
            let download_since = match req_since {
                Some(s) if s < existing_start => Some(s),
                _ => {
                    // Default: 30 days before existing start
                    let days = dl_cfg.new_pairs_days.unwrap_or(30);
                    Some(existing_start - (days as i64 * 24 * 60 * 60 * 1000))
                }
            };
            Ok((download_since, download_until))
        } else {
            // Normal (append) mode: download data *after* existing data
            let download_since = Some(existing_end + 1);
            let download_until = req_until;
            Ok((download_since, download_until))
        }
    }

    /// Build the file path for OHLCV data.
    ///
    /// **当前实现与 freqtrade 不一致（已在 oracle 测试中登记）**，对照
    /// `IDataHandler._pair_data_filename`（`.links/freqtrade/.../idatahandler.py:294-311`）：
    ///
    /// | 维度 | freqtrade | 当前实现 |
    /// |---|---|---|
    /// | 目录 | 扁平 `{datadir}/{PAIR}-{tf}.{ext}` | 每对一个子目录 `{datadir}/{PAIR}/{PAIR}-{tf}.{ext}` |
    /// | 月线 | `1M` → `1Mo` | 保持 `1M` |
    /// | candle_type | 非现货 → `futures/` 子目录 + `-{ct}` 后缀 | 无 candle_type 参数，所有类型写同一文件 |
    /// | 交易对字符 | `/ 空格 . @ $ + :` 全部替换为 `_` | 只替换 `/` |
    ///
    /// 见 `tests/oracle_data_files.rs`。
    pub fn get_ohlcv_filepath(
        datadir: &PathBuf,
        pair: &str,
        timeframe: &str,
        fmt: &DataFormat,
    ) -> PathBuf {
        let pair_dir = datadir.join(pair.replace('/', "_"));
        pair_dir.join(format!(
            "{}-{}.{}",
            pair.replace('/', "_"),
            timeframe,
            fmt.extension()
        ))
    }

    /// Save OHLCV data (static helper for parallel tasks)
    fn save_ohlcv_data_static(
        datadir: &PathBuf,
        pair: &str,
        timeframe: &str,
        data: &[OHLCV],
        format: &str,
        prepend: bool,
    ) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let fmt = DataFormat::from_str(format)?;
        let filepath = Self::get_ohlcv_filepath(datadir, pair, timeframe, &fmt);

        let pair_dir = filepath.parent().unwrap();
        fs::create_dir_all(pair_dir)?;

        if prepend && filepath.exists() {
            debug!("Prepending data to existing file: {:?}", filepath);
            let existing = DataFormatHandler::load_data(&filepath, &fmt)?;
            let merged = merge_ohlcv_data(existing, data.to_vec());
            DataFormatHandler::save_data(&merged, &filepath, &fmt)?;
        } else {
            DataFormatHandler::save_data(data, &filepath, &fmt)?;
        }

        debug!("Saved {} candles to {:?}", data.len(), filepath);
        Ok(())
    }

    // =========================================================================
    // List data
    // =========================================================================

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
                    if let Ok(metadata) = file.metadata() {
                        if is_data_file(&path) {
                            let (pair, tf) = parse_filename(&file.file_name());
                            files.push(DataFile {
                                pair,
                                timeframe: tf,
                                filepath: path,
                                size: metadata.len(),
                            });
                        }
                    }
                }
            }
        }

        Ok(files)
    }
}

// =========================================================================
// Helper functions
// =========================================================================

fn is_data_file(path: &PathBuf) -> bool {
    matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("json") | Some("csv") | Some("feather") | Some("parquet")
    )
}

fn parse_filename(name: &std::ffi::OsStr) -> (String, String) {
    let stem = name.to_string_lossy();
    let stem = stem
        .trim_end_matches(".json")
        .trim_end_matches(".csv")
        .trim_end_matches(".feather")
        .trim_end_matches(".parquet");
    let parts: Vec<&str> = stem.split('-').collect();
    if parts.len() >= 2 {
        let tf = parts.last().unwrap_or(&"").to_string();
        let pair = parts[..parts.len() - 1].join("-").replace('_', "/");
        (pair, tf)
    } else {
        (stem.replace('_', "/"), String::new())
    }
}

fn format_ts(ts: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ts)
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| ts.to_string())
}

/// Merge two sorted OHLCV datasets, removing duplicates.
fn merge_ohlcv_data(mut existing: Vec<OHLCV>, mut new: Vec<OHLCV>) -> Vec<OHLCV> {
    existing.append(&mut new);
    existing.sort_by_key(|c| c.timestamp);
    existing.dedup_by(|a, b| a.timestamp == b.timestamp);
    existing
}

/// Parse timeframe string to **milliseconds**.
///
/// **权威实现在 [`crate::util::datetime::timeframe_to_millis`]**；本函数只是把
/// `Option` 转成 `Result` 以兼容既有调用点，不再自行实现转换逻辑。
///
/// 历史 bug（本次修复）：本函数名叫 `timeframe_to_ms`，实现却返回**秒**
/// （`num * 60`），污染了两个调用点：
/// - `trades_to_ohlcv` 分桶：5m 的桶变成 5s，几乎每笔成交都会生成一根蜡烛
/// - `add_startup_candles`：startup 窗口缩小 1000 倍，指标前置数据不足
///
/// 注意：**大小写敏感**（与 ccxt / freqtrade 一致）：`m` 是分钟、`M` 是月。
pub fn timeframe_to_ms(timeframe: &str) -> Result<u64> {
    crate::util::datetime::timeframe_to_millis(timeframe)
        .and_then(|ms| u64::try_from(ms).ok())
        .ok_or_else(|| {
            ZuoyouError::Configuration(format!(
                "Invalid timeframe '{}' (expected e.g. 1m/5m/1h/1d/1w/1M; case-sensitive)",
                timeframe
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_timerange_opt() {
        let tr = Some("20240101-20240131".to_string());
        let (since, until) = DataDownloader::parse_timerange_opt(&tr).unwrap();
        assert!(since.is_some());
        assert!(until.is_some());
        assert!(until.unwrap() > since.unwrap());
    }

    #[test]
    fn test_parse_timerange_open_end() {
        let tr = Some("20240101-".to_string());
        let (since, until) = DataDownloader::parse_timerange_opt(&tr).unwrap();
        assert!(since.is_some());
        assert!(until.is_none());
    }

    #[test]
    fn test_merge_ohlcv_no_overlap() {
        let existing = vec![OHLCV {
            timestamp: 1000,
            datetime: "".into(),
            open: 1.into(),
            high: 2.into(),
            low: 1.into(),
            close: 2.into(),
            volume: 10.into(),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }];
        let new = vec![OHLCV {
            timestamp: 2000,
            datetime: "".into(),
            open: 2.into(),
            high: 3.into(),
            low: 2.into(),
            close: 3.into(),
            volume: 20.into(),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }];
        let merged = merge_ohlcv_data(existing, new);
        assert_eq!(merged.len(), 2);
    }

    #[test]
    fn test_merge_ohlcv_with_overlap() {
        let c1 = OHLCV {
            timestamp: 1000,
            datetime: "".into(),
            open: 1.into(),
            high: 2.into(),
            low: 1.into(),
            close: 2.into(),
            volume: 10.into(),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        };
        let c2 = OHLCV {
            timestamp: 2000,
            datetime: "".into(),
            open: 2.into(),
            high: 3.into(),
            low: 2.into(),
            close: 3.into(),
            volume: 20.into(),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        };
        let existing = vec![c1.clone(), c2.clone()];
        let new = vec![c2.clone()]; // duplicate
        let merged = merge_ohlcv_data(existing, new);
        assert_eq!(merged.len(), 2);
    }

    #[test]
    fn test_download_range_erase() {
        let existing = vec![];
        let dl_cfg = DownloadConfig {
            erase: true,
            new_pairs_days: Some(30),
            prepend: false,
            ..Default::default()
        };
        let (since, until) =
            DataDownloader::calculate_download_range(&existing, Some(100), Some(200), &dl_cfg)
                .unwrap();
        assert_eq!(since, Some(100));
        assert_eq!(until, Some(200));
    }

    #[test]
    fn test_download_range_append_no_existing() {
        let existing: Vec<OHLCV> = vec![];
        let dl_cfg = DownloadConfig {
            erase: false,
            new_pairs_days: Some(30),
            prepend: false,
            ..Default::default()
        };
        let (since, _until) =
            DataDownloader::calculate_download_range(&existing, None, None, &dl_cfg).unwrap();
        assert!(since.is_some());
    }

    #[test]
    fn test_download_range_prepend() {
        let existing = vec![OHLCV {
            timestamp: 5000,
            datetime: "".into(),
            open: 1.into(),
            high: 2.into(),
            low: 1.into(),
            close: 2.into(),
            volume: 10.into(),
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }];
        let dl_cfg = DownloadConfig {
            erase: false,
            prepend: true,
            new_pairs_days: Some(30),
            ..Default::default()
        };
        let (since, until) =
            DataDownloader::calculate_download_range(&existing, None, None, &dl_cfg).unwrap();
        assert!(until.is_some());
        assert!(until.unwrap() < 5000);
        assert!(since.is_some());
        assert!(since.unwrap() < until.unwrap());
    }

    /// 回归测试：`timeframe_to_ms` 必须返回**毫秒**。
    ///
    /// 修复前该函数返回**秒**，污染了两个调用点：
    /// - `trades_to_ohlcv` 分桶（5m 桶变成 5s）
    /// - `add_startup_candles`（窗口缩小 1000 倍）
    #[test]
    fn test_timeframe_to_ms_returns_milliseconds() {
        assert_eq!(timeframe_to_ms("1s").unwrap(), 1_000);
        assert_eq!(timeframe_to_ms("1m").unwrap(), 60_000);
        assert_eq!(timeframe_to_ms("5m").unwrap(), 300_000);
        assert_eq!(timeframe_to_ms("1h").unwrap(), 3_600_000);
        assert_eq!(timeframe_to_ms("4h").unwrap(), 14_400_000);
        assert_eq!(timeframe_to_ms("1d").unwrap(), 86_400_000);
        assert_eq!(timeframe_to_ms("1w").unwrap(), 604_800_000);
        assert_eq!(timeframe_to_ms("1M").unwrap(), 2_592_000_000);

        // 大小写敏感：m 是分钟、M 是月（与 ccxt / freqtrade 一致）
        assert_ne!(timeframe_to_ms("1m").unwrap(), timeframe_to_ms("1M").unwrap());

        // 非法输入返回 Err（历史实现会在空串上整数下溢 panic）
        for bad in ["", "m", "abc", "0m", "5x", "5", "1H"] {
            assert!(timeframe_to_ms(bad).is_err(), "'{bad}' 应当被视为非法 timeframe");
        }
    }

    /// 回归测试：trades→OHLCV 的分桶必须按毫秒周期切分。
    #[test]
    fn test_trades_bucketing_uses_millisecond_period() {
        let tf_ms = timeframe_to_ms("5m").unwrap() as i64;
        assert_eq!(tf_ms, 300_000, "5m 的周期必须是 300000ms");

        let ts_a = 1_704_067_200_000_i64; // 2024-01-01 00:00:00 UTC
        let ts_b = ts_a + 60_000; // 同一根蜡烛内（+1 分钟）
        let ts_c = ts_a + 300_000; // 下一根蜡烛

        let bucket = |ts: i64| (ts / tf_ms) * tf_ms;
        assert_eq!(bucket(ts_a), bucket(ts_b), "同根蜡烛内的成交必须落在同一个桶");
        assert_ne!(bucket(ts_a), bucket(ts_c), "跨根蜡烛必须落在不同的桶");

        // 对照：若按「秒」误算（历史 bug），周期只有 300，+60s 就会跨桶
        let buggy_tf_ms = 300_i64;
        assert_ne!(
            (ts_a / buggy_tf_ms) * buggy_tf_ms,
            (ts_b / buggy_tf_ms) * buggy_tf_ms,
            "该断言证明历史 bug 会把同一根 5m 蜡烛拆成多根"
        );

        // startup 窗口：100 根 5m = 8h20m，而不是 30 秒
        assert_eq!(100 * tf_ms, 30_000_000);
    }
}
