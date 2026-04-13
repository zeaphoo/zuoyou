/// DateTime utilities
/// 
/// Extended datetime utilities for trading operations

use chrono::{DateTime, Utc, Duration, NaiveDateTime, NaiveDate, TimeZone};

/// Convert timeframe to duration
pub fn timeframe_to_duration(timeframe: &str) -> Option<Duration> {
    let (value, unit) = timeframe.split_at(timeframe.len().saturating_sub(1));
    let value: i64 = value.parse().ok()?;
    
    match unit {
        "m" => Some(Duration::minutes(value)),
        "h" => Some(Duration::hours(value)),
        "d" => Some(Duration::days(value)),
        "w" => Some(Duration::weeks(value)),
        _ => None,
    }
}

/// Get timeframe in milliseconds
pub fn timeframe_to_millis(timeframe: &str) -> Option<i64> {
    timeframe_to_duration(timeframe).map(|d| d.num_milliseconds())
}

/// Round timestamp down to timeframe
pub fn round_timestamp(timestamp: i64, timeframe: &str) -> Option<i64> {
    let millis = timeframe_to_millis(timeframe)?;
    Some((timestamp / millis) * millis)
}

/// Get date range for backtesting
pub fn get_date_range(days: i64) -> (DateTime<Utc>, DateTime<Utc>) {
    let end = Utc::now();
    let start = end - Duration::days(days);
    (start, end)
}

/// Parse date string
pub fn parse_date(date_str: &str) -> Option<DateTime<Utc>> {
    // Try date-only format first
    if let Ok(date) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        if let Some(dt) = date.and_hms_opt(0, 0, 0) {
            return Some(Utc.from_utc_datetime(&dt));
        }
    }
    
    // Try datetime formats
    let formats = vec![
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M:%SZ",
    ];
    
    for format in formats {
        if let Ok(naive) = NaiveDateTime::parse_from_str(date_str, format) {
            return Some(Utc.from_utc_datetime(&naive));
        }
    }
    
    // Try parsing as timestamp
    if let Ok(timestamp) = date_str.parse::<i64>() {
        return DateTime::from_timestamp_millis(timestamp);
    }
    
    None
}

/// Format date for display
pub fn format_date(dt: DateTime<Utc>) -> String {
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Get trading hours for a market (24/7 for crypto)
pub fn is_trading_hours(_pair: &str, _dt: DateTime<Utc>) -> bool {
    // Crypto markets are 24/7
    true
}

/// Get next candle time
pub fn next_candle_time(current: DateTime<Utc>, timeframe: &str) -> Option<DateTime<Utc>> {
    let duration = timeframe_to_duration(timeframe)?;
    Some(current + duration)
}

/// Get previous candle time
pub fn prev_candle_time(current: DateTime<Utc>, timeframe: &str) -> Option<DateTime<Utc>> {
    let duration = timeframe_to_duration(timeframe)?;
    Some(current - duration)
}

/// Calculate number of candles in range
pub fn candles_in_range(start: DateTime<Utc>, end: DateTime<Utc>, timeframe: &str) -> Option<i64> {
    let duration = timeframe_to_duration(timeframe)?;
    let diff = end - start;
    Some(diff.num_milliseconds() / duration.num_milliseconds())
}

/// Trading calendar
pub struct TradingCalendar;

impl TradingCalendar {
    /// Check if date is a trading day
    pub fn is_trading_day(&self, _date: DateTime<Utc>) -> bool {
        // Crypto trades every day
        true
    }
    
    /// Get trading days in range
    pub fn trading_days(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<DateTime<Utc>> {
        let mut days = Vec::new();
        let mut current = start.date_naive();
        let end_date = end.date_naive();
        
        while current <= end_date {
            if let Some(dt) = current.and_hms_opt(0, 0, 0) {
                days.push(Utc.from_utc_datetime(&dt));
            }
            current = current.succ_opt().unwrap_or(current);
        }
        
        days
    }
}

impl Default for TradingCalendar {
    fn default() -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeframe_to_duration() {
        assert_eq!(timeframe_to_duration("5m"), Some(Duration::minutes(5)));
        assert_eq!(timeframe_to_duration("1h"), Some(Duration::hours(1)));
        assert_eq!(timeframe_to_duration("1d"), Some(Duration::days(1)));
    }

    #[test]
    fn test_parse_date() {
        assert!(parse_date("2024-01-01").is_some());
        assert!(parse_date("2024-01-01 12:00:00").is_some());
    }

    #[test]
    fn test_format_date() {
        let dt = Utc::now();
        let formatted = format_date(dt);
        assert!(formatted.contains("-"));
        assert!(formatted.contains(":"));
    }
}
