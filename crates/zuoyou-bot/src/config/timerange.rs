use crate::errors::{ZuoyouError, Result};
use crate::constants::DATETIME_PRINT_FORMAT;
use chrono::{DateTime, Utc, TimeZone};
use regex::Regex;
use std::fmt;

/// TimeRange object defining timerange inputs.
/// [start/stop]type defines if [start/stop]ts shall be used.
/// if *type is None, don't use corresponding startvalue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeRange {
    pub starttype: Option<String>,
    pub stoptype: Option<String>,
    pub startts: i64,
    pub stopts: i64,
}

impl TimeRange {
    /// Create a new TimeRange
    pub fn new(
        starttype: Option<String>,
        stoptype: Option<String>,
        startts: i64,
        stopts: i64,
    ) -> Self {
        Self {
            starttype,
            stoptype,
            startts,
            stopts,
        }
    }

    /// Get start datetime
    pub fn startdt(&self) -> Option<DateTime<Utc>> {
        if self.startts > 0 {
            Some(Utc.timestamp_opt(self.startts, 0).unwrap())
        } else {
            None
        }
    }

    /// Get stop datetime
    pub fn stopdt(&self) -> Option<DateTime<Utc>> {
        if self.stopts > 0 {
            Some(Utc.timestamp_opt(self.stopts, 0).unwrap())
        } else {
            None
        }
    }

    /// Get timerange string representation
    /// Follows the format yyyymmdd-yyyymmdd - leaving out the parts that are not set.
    pub fn timerange_str(&self) -> String {
        let start = self.startdt()
            .map(|dt| dt.format("%Y%m%d").to_string())
            .unwrap_or_default();
        let stop = self.stopdt()
            .map(|dt| dt.format("%Y%m%d").to_string())
            .unwrap_or_default();
        format!("{}-{}", start, stop)
    }

    /// Get formatted start date
    pub fn start_fmt(&self) -> String {
        self.startdt()
            .map(|dt| dt.format(DATETIME_PRINT_FORMAT).to_string())
            .unwrap_or_else(|| "unbounded".to_string())
    }

    /// Get formatted stop date
    pub fn stop_fmt(&self) -> String {
        self.stopdt()
            .map(|dt| dt.format(DATETIME_PRINT_FORMAT).to_string())
            .unwrap_or_else(|| "unbounded".to_string())
    }

    /// Subtract seconds from startts if startts is set
    pub fn subtract_start(&mut self, seconds: i64) {
        if self.startts > 0 {
            self.startts -= seconds;
        }
    }

    /// Adjust startts by startup_candles candles
    pub fn adjust_start_if_necessary(
        &mut self,
        timeframe_secs: i64,
        startup_candles: i64,
        min_date: DateTime<Utc>,
    ) {
        if self.starttype.is_none() || (startup_candles > 0 && min_date.timestamp() >= self.startts) {
            log::warn!(
                "Moving start-date by {} candles to account for startup time.",
                startup_candles
            );
            self.startts = min_date.timestamp() + timeframe_secs * startup_candles;
            self.starttype = Some("date".to_string());
        }
    }

    /// Parse timerange string
    /// Supported formats:
    /// - "-20230101" (stop date only)
    /// - "20230101-" (start date only)
    /// - "20230101-20231231" (date range)
    /// - "-1672531200" (stop timestamp)
    /// - "1672531200-" (start timestamp)
    /// - "1672531200-1704067200" (timestamp range)
    /// - "-1672531200000" (stop millisecond timestamp)
    /// - "1672531200000-" (start millisecond timestamp)
    /// - "1672531200000-1704067200000" (millisecond timestamp range)
    pub fn parse_timerange(text: Option<&str>) -> Result<Self> {
        if text.is_none() || text.unwrap().is_empty() {
            return Ok(Self::new(None, None, 0, 0));
        }

        let text = text.unwrap();

        // Define regex patterns and their corresponding type tuples
        let patterns: Vec<(Regex, (Option<&str>, Option<&str>))> = vec![
            (Regex::new(r"^(\d{8})-(\d{8})$").unwrap(), (Some("date"), Some("date"))),
            (Regex::new(r"^(\d{8})-$").unwrap(), (Some("date"), None)),
            (Regex::new(r"^-(\d{8})$").unwrap(), (None, Some("date"))),
            (Regex::new(r"^(\d{10})-(\d{10})$").unwrap(), (Some("date"), Some("date"))),
            (Regex::new(r"^(\d{10})-$").unwrap(), (Some("date"), None)),
            (Regex::new(r"^-(\d{10})$").unwrap(), (None, Some("date"))),
            (Regex::new(r"^(\d{13})-(\d{13})$").unwrap(), (Some("date"), Some("date"))),
            (Regex::new(r"^(\d{13})-$").unwrap(), (Some("date"), None)),
            (Regex::new(r"^-(\d{13})$").unwrap(), (None, Some("date"))),
        ];

        for (regex, (start_type, stop_type)) in patterns {
            if let Some(captures) = regex.captures(text) {
                let mut start: i64 = 0;
                let mut stop: i64 = 0;
                let mut index = 1;

                if let Some(stype) = start_type {
                    let starts = captures.get(index).map(|m| m.as_str()).unwrap_or("");
                    if stype == "date" {
                        if starts.len() == 8 {
                            // Parse YYYYMMDD format
                            let year: i32 = starts[0..4].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid year in timerange: {}", text))
                            })?;
                            let month: u32 = starts[4..6].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid month in timerange: {}", text))
                            })?;
                            let day: u32 = starts[6..8].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid day in timerange: {}", text))
                            })?;
                            let dt = Utc.with_ymd_and_hms(year, month, day, 0, 0, 0).unwrap();
                            start = dt.timestamp();
                        } else if starts.len() == 13 {
                            // Parse millisecond timestamp
                            start = starts.parse::<i64>().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid timestamp in timerange: {}", text))
                            })? / 1000;
                        } else {
                            // Parse second timestamp
                            start = starts.parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid timestamp in timerange: {}", text))
                            })?;
                        }
                    }
                    index += 1;
                }

                if let Some(stype) = stop_type {
                    let stops = captures.get(index).map(|m| m.as_str()).unwrap_or("");
                    if stype == "date" {
                        if stops.len() == 8 {
                            let year: i32 = stops[0..4].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid year in timerange: {}", text))
                            })?;
                            let month: u32 = stops[4..6].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid month in timerange: {}", text))
                            })?;
                            let day: u32 = stops[6..8].parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid day in timerange: {}", text))
                            })?;
                            let dt = Utc.with_ymd_and_hms(year, month, day, 0, 0, 0).unwrap();
                            stop = dt.timestamp();
                        } else if stops.len() == 13 {
                            stop = stops.parse::<i64>().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid timestamp in timerange: {}", text))
                            })? / 1000;
                        } else {
                            stop = stops.parse().map_err(|_| {
                                ZuoyouError::Configuration(format!("Invalid timestamp in timerange: {}", text))
                            })?;
                        }
                    }
                }

                if start > stop && stop > 0 {
                    return Err(ZuoyouError::Configuration(format!(
                        "Start date is after stop date for timerange '{}'",
                        text
                    )));
                }

                return Ok(Self::new(
                    start_type.map(|s| s.to_string()),
                    stop_type.map(|s| s.to_string()),
                    start,
                    stop,
                ));
            }
        }

        Err(ZuoyouError::Configuration(format!(
            "Incorrect syntax for timerange '{}'",
            text
        )))
    }
}

impl fmt::Display for TimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TimeRange({})", self.timerange_str())
    }
}

impl Default for TimeRange {
    fn default() -> Self {
        Self::new(None, None, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_timerange_empty() {
        let tr = TimeRange::parse_timerange(None).unwrap();
        assert_eq!(tr.startts, 0);
        assert_eq!(tr.stopts, 0);

        let tr = TimeRange::parse_timerange(Some("")).unwrap();
        assert_eq!(tr.startts, 0);
        assert_eq!(tr.stopts, 0);
    }

    #[test]
    fn test_parse_timerange_date_range() {
        let tr = TimeRange::parse_timerange(Some("20230101-20231231")).unwrap();
        assert!(tr.startts > 0);
        assert!(tr.stopts > 0);
        assert!(tr.startts < tr.stopts);
    }

    #[test]
    fn test_parse_timerange_start_only() {
        let tr = TimeRange::parse_timerange(Some("20230101-")).unwrap();
        assert!(tr.startts > 0);
        assert_eq!(tr.stopts, 0);
    }

    #[test]
    fn test_parse_timerange_stop_only() {
        let tr = TimeRange::parse_timerange(Some("-20231231")).unwrap();
        assert_eq!(tr.startts, 0);
        assert!(tr.stopts > 0);
    }

    #[test]
    fn test_timerange_str() {
        let tr = TimeRange::parse_timerange(Some("20230101-20231231")).unwrap();
        let s = tr.timerange_str();
        assert!(s.contains("20230101"));
        assert!(s.contains("20231231"));
    }

    #[test]
    fn test_invalid_timerange() {
        let result = TimeRange::parse_timerange(Some("invalid"));
        assert!(result.is_err());
    }

    #[test]
    fn test_start_after_stop() {
        let result = TimeRange::parse_timerange(Some("20231231-20230101"));
        assert!(result.is_err());
    }
}
