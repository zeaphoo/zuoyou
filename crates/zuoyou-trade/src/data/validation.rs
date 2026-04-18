/// Data validation and gap filling for OHLCV data
/// Ensures data quality by detecting and fixing issues
use crate::exchange::OHLCV;
use crate::errors::{ZuoyouError, Result};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, debug};

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub issues: Vec<DataIssue>,
    pub total_candles: usize,
    pub valid_candles: usize,
    pub invalid_candles: usize,
}

impl ValidationResult {
    pub fn new() -> Self {
        Self {
            is_valid: true,
            issues: Vec::new(),
            total_candles: 0,
            valid_candles: 0,
            invalid_candles: 0,
        }
    }

    pub fn add_issue(&mut self, issue: DataIssue) {
        self.is_valid = false;
        self.issues.push(issue);
    }
}

impl Default for ValidationResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Data issue found during validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataIssue {
    pub issue_type: IssueType,
    pub timestamp: i64,
    pub description: String,
    pub severity: IssueSeverity,
}

/// Type of data issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueType {
    MissingCandle,
    DuplicateCandle,
    OutOfOrder,
    InvalidPrice,
    InvalidVolume,
    ZeroVolume,
    PriceAnomaly,
    TimeframeMismatch,
}

/// Issue severity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueSeverity {
    Warning,
    Error,
    Critical,
}

/// Gap filling strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FillStrategy {
    /// Forward fill (use previous candle values)
    ForwardFill,
    /// Linear interpolation
    LinearInterpolation,
    /// Remove gaps (delete incomplete periods)
    Remove,
    /// Mark gaps but don't fill
    MarkOnly,
}

/// Data validator and gap filler
pub struct DataValidator;

impl DataValidator {
    /// Validate OHLCV data
    pub fn validate(data: &[OHLCV], expected_timeframe: &str) -> ValidationResult {
        let mut result = ValidationResult::new();
        result.total_candles = data.len();

        if data.is_empty() {
            result.add_issue(DataIssue {
                issue_type: IssueType::MissingCandle,
                timestamp: 0,
                description: "Empty dataset".to_string(),
                severity: IssueSeverity::Critical,
            });
            return result;
        }

        // Parse timeframe
        let timeframe_ms = Self::parse_timeframe_ms(expected_timeframe);

        // Check for duplicates
        let mut seen_timestamps = HashMap::new();
        for (i, candle) in data.iter().enumerate() {
            if let Some(prev_idx) = seen_timestamps.get(&candle.timestamp) {
                result.add_issue(DataIssue {
                    issue_type: IssueType::DuplicateCandle,
                    timestamp: candle.timestamp,
                    description: format!(
                        "Duplicate candle at timestamp {} (indices {} and {})",
                        candle.timestamp, prev_idx, i
                    ),
                    severity: IssueSeverity::Error,
                });
            }
            seen_timestamps.insert(candle.timestamp, i);
        }

        // Check ordering and gaps
        for i in 1..data.len() {
            let prev = &data[i - 1];
            let curr = &data[i];

            // Check ordering
            if curr.timestamp < prev.timestamp {
                result.add_issue(DataIssue {
                    issue_type: IssueType::OutOfOrder,
                    timestamp: curr.timestamp,
                    description: format!(
                        "Candles out of order: {} < {}",
                        curr.timestamp, prev.timestamp
                    ),
                    severity: IssueSeverity::Error,
                });
            }

            // Check for gaps
            if timeframe_ms > 0 {
                let expected_diff = curr.timestamp - prev.timestamp;
                if expected_diff > timeframe_ms as i64 * 2 {
                    let missing_count = (expected_diff / timeframe_ms as i64) - 1;
                    result.add_issue(DataIssue {
                        issue_type: IssueType::MissingCandle,
                        timestamp: prev.timestamp + timeframe_ms as i64,
                        description: format!(
                            "Missing {} candles between {} and {}",
                            missing_count, prev.timestamp, curr.timestamp
                        ),
                        severity: IssueSeverity::Warning,
                    });
                }
            }
        }

        // Validate individual candles
        for candle in data {
            // Check prices
            if candle.open <= Decimal::ZERO
                || candle.high <= Decimal::ZERO
                || candle.low <= Decimal::ZERO
                || candle.close <= Decimal::ZERO
            {
                result.add_issue(DataIssue {
                    issue_type: IssueType::InvalidPrice,
                    timestamp: candle.timestamp,
                    description: format!("Invalid price: O={}\tH={}\tL={}\tC={}", 
                        candle.open, candle.high, candle.low, candle.close),
                    severity: IssueSeverity::Error,
                });
            }

            // Check high/low relationship
            if candle.high < candle.low {
                result.add_issue(DataIssue {
                    issue_type: IssueType::InvalidPrice,
                    timestamp: candle.timestamp,
                    description: format!("High ({}) < Low ({})", candle.high, candle.low),
                    severity: IssueSeverity::Error,
                });
            }

            // Check if OHLC are within high/low range
            if candle.open > candle.high || candle.open < candle.low {
                result.add_issue(DataIssue {
                    issue_type: IssueType::InvalidPrice,
                    timestamp: candle.timestamp,
                    description: "Open price outside high/low range".to_string(),
                    severity: IssueSeverity::Error,
                });
            }

            if candle.close > candle.high || candle.close < candle.low {
                result.add_issue(DataIssue {
                    issue_type: IssueType::InvalidPrice,
                    timestamp: candle.timestamp,
                    description: "Close price outside high/low range".to_string(),
                    severity: IssueSeverity::Error,
                });
            }

            // Check volume
            if candle.volume < Decimal::ZERO {
                result.add_issue(DataIssue {
                    issue_type: IssueType::InvalidVolume,
                    timestamp: candle.timestamp,
                    description: format!("Negative volume: {}", candle.volume),
                    severity: IssueSeverity::Error,
                });
            }

            if candle.volume == Decimal::ZERO {
                result.add_issue(DataIssue {
                    issue_type: IssueType::ZeroVolume,
                    timestamp: candle.timestamp,
                    description: "Zero volume detected".to_string(),
                    severity: IssueSeverity::Warning,
                });
            }
        }

        result.valid_candles = result.total_candles - result.invalid_candles;
        result
    }

    /// Fill gaps in OHLCV data
    pub fn fill_gaps(data: &[OHLCV], timeframe: &str, strategy: &FillStrategy) -> Result<Vec<OHLCV>> {
        if data.is_empty() {
            return Ok(Vec::new());
        }

        let timeframe_ms = Self::parse_timeframe_ms(timeframe);
        if timeframe_ms == 0 {
            return Err(ZuoyouError::Configuration(format!(
                "Invalid timeframe: {}",
                timeframe
            )));
        }

        match strategy {
            FillStrategy::ForwardFill => Self::forward_fill(data, timeframe_ms),
            FillStrategy::LinearInterpolation => Self::linear_interpolation(data, timeframe_ms),
            FillStrategy::Remove => Ok(data.to_vec()),
            FillStrategy::MarkOnly => Ok(data.to_vec()),
        }
    }

    /// Forward fill: use previous candle values
    fn forward_fill(data: &[OHLCV], timeframe_ms: usize) -> Result<Vec<OHLCV>> {
        let mut result = Vec::new();
        let mut prev_candle: Option<&OHLCV> = None;

        for i in 0..data.len() {
            let curr = &data[i];

            // Add previous candle if exists
            if let Some(prev) = prev_candle {
                result.push(prev.clone());
            }

            // Fill gaps
            if let Some(prev) = prev_candle {
                let gap_ms = curr.timestamp - prev.timestamp;
                let expected_ms = timeframe_ms as i64;

                if gap_ms > expected_ms * 2 {
                    let missing_count = (gap_ms / expected_ms) - 1;
                    debug!(
                        "Forward filling {} missing candles between {} and {}",
                        missing_count, prev.timestamp, curr.timestamp
                    );

                    for j in 1..=missing_count {
                        let fill_timestamp = prev.timestamp + expected_ms * j;
                        let fill_candle = OHLCV {
                            timestamp: fill_timestamp,
                            datetime: DateTime::<Utc>::from_timestamp(
                                fill_timestamp / 1000, 0
                            ).map(|dt| dt.to_rfc3339()).unwrap_or_default(),
                            open: prev.close,
                            high: prev.close,
                            low: prev.close,
                            close: prev.close,
                            volume: Decimal::ZERO,
                            enter_signal: 0,
                            exit_signal: 0,
                            enter_tag: None,
                            exit_tag: None,
                        };
                        result.push(fill_candle);
                    }
                }
            }

            prev_candle = Some(curr);
        }

        // Add last candle
        if let Some(last) = prev_candle {
            result.push(last.clone());
        }

        Ok(result)
    }

    /// Linear interpolation between candles
    fn linear_interpolation(data: &[OHLCV], timeframe_ms: usize) -> Result<Vec<OHLCV>> {
        let mut result = Vec::new();
        let mut prev_candle: Option<&OHLCV> = None;

        for i in 0..data.len() {
            let curr = &data[i];

            if let Some(prev) = prev_candle {
                result.push(prev.clone());

                let gap_ms = curr.timestamp - prev.timestamp;
                let expected_ms = timeframe_ms as i64;

                if gap_ms > expected_ms * 2 {
                    let missing_count = (gap_ms / expected_ms) - 1;
                    debug!(
                        "Interpolating {} missing candles",
                        missing_count
                    );

                    for j in 1..=missing_count {
                        let t = j as f64 / (missing_count + 1) as f64;
                        let fill_timestamp = prev.timestamp + expected_ms * j;

                        // Interpolate OHLCV
                        let prev_close_f: f64 = prev.close.try_into().unwrap_or(0.0);
                        let curr_open_f: f64 = curr.open.try_into().unwrap_or(0.0);
                        let fill_price = prev_close_f + t * (curr_open_f - prev_close_f);

                        let fill_decimal = Decimal::try_from(fill_price.abs())
                            .unwrap_or(Decimal::ZERO);

                        let fill_candle = OHLCV {
                            timestamp: fill_timestamp,
                            datetime: DateTime::<Utc>::from_timestamp(
                                fill_timestamp / 1000, 0
                            ).map(|dt| dt.to_rfc3339()).unwrap_or_default(),
                            open: fill_decimal,
                            high: fill_decimal,
                            low: fill_decimal,
                            close: fill_decimal,
                            volume: Decimal::ZERO,
                            enter_signal: 0,
                            exit_signal: 0,
                            enter_tag: None,
                            exit_tag: None,
                        };
                        result.push(fill_candle);
                    }
                }
            }

            prev_candle = Some(curr);
        }

        if let Some(last) = prev_candle {
            result.push(last.clone());
        }

        Ok(result)
    }

    /// Remove invalid candles
    pub fn remove_invalid(data: &[OHLCV]) -> Vec<OHLCV> {
        data.iter()
            .filter(|candle| {
                // Valid prices
                candle.open > Decimal::ZERO
                    && candle.high > Decimal::ZERO
                    && candle.low > Decimal::ZERO
                    && candle.close > Decimal::ZERO
                    // Valid high/low relationship
                    && candle.high >= candle.low
                    // OHLC within range
                    && candle.open <= candle.high
                    && candle.open >= candle.low
                    && candle.close <= candle.high
                    && candle.close >= candle.low
                    // Non-negative volume
                    && candle.volume >= Decimal::ZERO
            })
            .cloned()
            .collect()
    }

    /// Sort candles by timestamp
    pub fn sort_candles(data: &mut [OHLCV]) {
        data.sort_by_key(|candle| candle.timestamp);
    }

    /// Remove duplicate candles (keep first occurrence)
    pub fn remove_duplicates(data: &[OHLCV]) -> Vec<OHLCV> {
        let mut seen = HashMap::new();
        let mut result = Vec::new();

        for candle in data {
            if !seen.contains_key(&candle.timestamp) {
                seen.insert(candle.timestamp, true);
                result.push(candle.clone());
            }
        }

        result
    }

    /// Parse timeframe to milliseconds
    fn parse_timeframe_ms(timeframe: &str) -> usize {
        let tf = timeframe.to_lowercase();
        
        if tf.ends_with('s') {
            tf.trim_end_matches('s')
                .parse::<usize>()
                .map(|v| v * 1000)
                .unwrap_or(0)
        } else if tf.ends_with("m") || tf.ends_with("t") {
            tf.trim_end_matches(|c| c == 'm' || c == 't')
                .parse::<usize>()
                .map(|v| v * 60 * 1000)
                .unwrap_or(0)
        } else if tf.ends_with('h') {
            tf.trim_end_matches('h')
                .parse::<usize>()
                .map(|v| v * 60 * 60 * 1000)
                .unwrap_or(0)
        } else if tf.ends_with('d') {
            tf.trim_end_matches('d')
                .parse::<usize>()
                .map(|v| v * 24 * 60 * 60 * 1000)
                .unwrap_or(0)
        } else if tf.ends_with('w') {
            tf.trim_end_matches('w')
                .parse::<usize>()
                .map(|v| v * 7 * 24 * 60 * 60 * 1000)
                .unwrap_or(0)
        } else {
            0
        }
    }

    /// Full data cleaning pipeline
    pub fn clean_data(
        data: &[OHLCV],
        timeframe: &str,
        fill_gaps: bool,
        fill_strategy: &FillStrategy,
    ) -> Result<Vec<OHLCV>> {
        info!("Cleaning data: {} candles", data.len());

        // Step 1: Remove duplicates
        let deduped = Self::remove_duplicates(data);
        if deduped.len() < data.len() {
            info!(
                "Removed {} duplicate candles",
                data.len() - deduped.len()
            );
        }

        // Step 2: Sort by timestamp
        let mut sorted = deduped;
        Self::sort_candles(&mut sorted);

        // Step 3: Remove invalid candles
        let valid = Self::remove_invalid(&sorted);
        if valid.len() < sorted.len() {
            info!(
                "Removed {} invalid candles",
                sorted.len() - valid.len()
            );
        }

        // Step 4: Fill gaps if requested
        if fill_gaps {
            let filled = Self::fill_gaps(&valid, timeframe, fill_strategy)?;
            if filled.len() > valid.len() {
                info!(
                    "Filled {} missing candles",
                    filled.len() - valid.len()
                );
            }
            Ok(filled)
        } else {
            Ok(valid)
        }
    }
}
