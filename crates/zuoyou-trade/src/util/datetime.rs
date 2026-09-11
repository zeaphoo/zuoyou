/// DateTime utilities
/// 
/// Extended datetime utilities for trading operations

use chrono::{DateTime, Utc, Duration, NaiveDateTime, NaiveDate, TimeZone};

/// Convert timeframe to duration.
///
/// 委托给 [`timeframe_to_millis`]，保证与权威实现永远一致。
pub fn timeframe_to_duration(timeframe: &str) -> Option<Duration> {
    timeframe_to_millis(timeframe).map(Duration::milliseconds)
}

/// **权威的 timeframe → 毫秒转换（全仓唯一实现）**。
///
/// 单位与 freqtrade 的权威实现完全对齐 —— freqtrade
/// `exchange/exchange_utils_timeframe.py::timeframe_to_seconds` 直接调用
/// `ccxt.Exchange.parse_timeframe`，本函数即其 Rust 等价物：
///
/// | 单位 | 含义 | 秒数 |
/// |---|---|---|
/// | `s` | 秒 | 1 |
/// | `m` | 分 | 60 |
/// | `h` | 小时 | 3 600 |
/// | `d` | 天 | 86 400 |
/// | `w` | 周 | 604 800 |
/// | `M` | 月（30 天） | 2 592 000 |
/// | `y` | 年（365 天） | 31 536 000 |
///
/// 注意：
/// - **大小写敏感**：`m` 是分钟、`M` 是月（与 ccxt 一致）；`1H`/`1D`/`1W`/`1Y` 均非法
/// - **不支持 `t`**：ccxt 会抛 `NotSupported: timeframe unit t is not supported`
/// - 非法输入返回 `None`，**不会 panic**（空串、非数字、未知单位、0 或负数）
///
/// 与 freqtrade 的层次差异：freqtrade 允许 ccxt 解析出 `0m`/`-5m`/`1s`，
/// 再在 `Exchange.validate_timeframes` 层以「< 1m 不支持」拒绝；本函数对
/// 非正数直接在解析层拒绝，**用户可见结果一致**（都是报错），
/// 由 `tests/oracle_timeframe.rs` 记录并核对这一差异。
///
/// 权威参照（本文件所有数值均由其校验）：
/// `crates/zuoyou-trade/tests/fixtures/timeframe_ccxt.json`
/// （由 `scripts/oracle/gen_timeframe_fixture.py` 从 ccxt 生成）。
pub fn timeframe_to_millis(timeframe: &str) -> Option<i64> {
    if timeframe.is_empty() {
        return None;
    }

    let (value_str, unit) = timeframe.split_at(timeframe.len() - 1);
    let value: i64 = value_str.parse().ok()?;
    if value <= 0 {
        return None;
    }

    let seconds = match unit {
        "s" => value,
        "m" => value.checked_mul(60)?,
        "h" => value.checked_mul(3_600)?,
        "d" => value.checked_mul(86_400)?,
        "w" => value.checked_mul(604_800)?,
        "M" => value.checked_mul(2_592_000)?,
        "y" => value.checked_mul(31_536_000)?,
        _ => return None,
    };

    seconds.checked_mul(1_000)
}

/// freqtrade 的 timeframe 校验规则：**低于 1 分钟不支持**。
///
/// 对齐 freqtrade `exchange/exchange.py:796-801`：
///
/// > `timeframe_to_minutes(timeframe) < 1` →
/// > `ConfigurationError("Timeframes < 1m are currently not supported by Freqtrade.")`
///
/// 因此 `1s`/`30s` 虽然能被 ccxt 解析，但**不能作为 freqtrade 的 timeframe 使用**；
/// 这是解析层与校验层的区别，`tests/oracle_timeframe.rs` 会逐条核对夹具中的
/// `freqtrade_validate_ok` 字段。
pub fn is_supported_timeframe(timeframe: &str) -> bool {
    match timeframe_to_millis(timeframe) {
        Some(ms) => ms >= 60_000,
        None => false,
    }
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

    /// 权威实现的单位覆盖（与 ccxt / freqtrade `parse_timeframe` 对齐）
    #[test]
    fn test_timeframe_to_millis_all_units() {
        assert_eq!(timeframe_to_millis("1s"), Some(1_000));
        assert_eq!(timeframe_to_millis("30s"), Some(30_000));
        assert_eq!(timeframe_to_millis("1m"), Some(60_000));
        assert_eq!(timeframe_to_millis("5m"), Some(300_000));
        assert_eq!(timeframe_to_millis("15m"), Some(900_000));
        assert_eq!(timeframe_to_millis("1h"), Some(3_600_000));
        assert_eq!(timeframe_to_millis("4h"), Some(14_400_000));
        assert_eq!(timeframe_to_millis("1d"), Some(86_400_000));
        assert_eq!(timeframe_to_millis("1w"), Some(604_800_000));
        assert_eq!(timeframe_to_millis("1M"), Some(2_592_000_000)); // 月 = 30 天
        assert_eq!(timeframe_to_millis("1y"), Some(31_536_000_000)); // 年 = 365 天
    }

    /// 大小写敏感：`m` = 分钟、`M` = 月（与 ccxt 一致）。
    /// 这是修复点之一：历史上 downloader 版本会 `to_lowercase()`，把 `1M` 当成 1 分钟。
    #[test]
    fn test_timeframe_is_case_sensitive() {
        assert_eq!(timeframe_to_millis("1m"), Some(60_000));
        assert_eq!(timeframe_to_millis("1M"), Some(2_592_000_000));
        assert_ne!(timeframe_to_millis("1m"), timeframe_to_millis("1M"));
    }

    /// 非法输入必须返回 None 且**不 panic**。
    /// 历史上 `exchange::utils` 的同类函数用 `len() - 1`，空串会整数下溢 panic。
    #[test]
    fn test_timeframe_rejects_invalid_without_panicking() {
        assert_eq!(timeframe_to_millis(""), None);
        assert_eq!(timeframe_to_millis("m"), None);
        assert_eq!(timeframe_to_millis("abc"), None);
        assert_eq!(timeframe_to_millis("0m"), None);
        assert_eq!(timeframe_to_millis("-5m"), None);
        assert_eq!(timeframe_to_millis("5x"), None);
        assert_eq!(timeframe_to_millis("5"), None);
        assert_eq!(timeframe_to_millis("1H"), None); // 大写 H 非法
        assert_eq!(timeframe_to_millis("1D"), None);
    }

    /// duration 与 millis 两个入口必须永远一致（duration 已改为委托）
    #[test]
    fn test_duration_consistent_with_millis() {
        for tf in ["1s", "5m", "1h", "1d", "1w", "1M", "1y"] {
            let ms = timeframe_to_millis(tf).unwrap();
            assert_eq!(
                timeframe_to_duration(tf).unwrap().num_milliseconds(),
                ms,
                "{tf} 的 duration 与 millis 不一致"
            );
        }
        assert!(timeframe_to_duration("bogus").is_none());
        assert!(timeframe_to_duration("").is_none());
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

    /// `t` 不是合法单位（ccxt 抛 `NotSupported: timeframe unit t is not supported`）。
    /// 回归点：本项目曾把它当作「分的别名」接受。
    #[test]
    fn test_t_unit_is_rejected() {
        assert_eq!(timeframe_to_millis("1t"), None);
        assert!(!is_supported_timeframe("1t"));
    }

    /// freqtrade 的校验规则：**低于 1 分钟不支持**
    /// （`exchange/exchange.py:796-801`）。
    /// `1s`/`30s` 能被 ccxt 解析，但作为 freqtrade 的 timeframe 是非法的。
    #[test]
    fn test_supported_timeframe_requires_at_least_one_minute() {
        assert!(!is_supported_timeframe("1s"), "ccxt 可解析但 freqtrade 校验拒绝");
        assert!(!is_supported_timeframe("30s"));
        assert!(is_supported_timeframe("1m"));
        assert!(is_supported_timeframe("5m"));
        assert!(is_supported_timeframe("1h"));
        assert!(is_supported_timeframe("1M"));
        assert!(!is_supported_timeframe("0m"));
        assert!(!is_supported_timeframe("-5m"));
        assert!(!is_supported_timeframe("bogus"));
        assert!(!is_supported_timeframe(""));
    }
}
