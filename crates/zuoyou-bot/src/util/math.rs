/// Math utilities
/// 
/// Mathematical utilities for trading calculations

/// Calculate percentage change
pub fn pct_change(current: f64, previous: f64) -> f64 {
    if previous == 0.0 {
        0.0
    } else {
        (current - previous) / previous
    }
}

/// Calculate average
pub fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

/// Calculate standard deviation
pub fn std_dev(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    
    let avg = average(values);
    let variance = values.iter()
        .map(|v| (v - avg).powi(2))
        .sum::<f64>() / values.len() as f64;
    
    variance.sqrt()
}

/// Calculate simple moving average
pub fn sma(values: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(values.len());
    
    for i in 0..values.len() {
        if i < period - 1 {
            result.push(0.0);
        } else {
            let sum: f64 = values[i + 1 - period..=i].iter().sum();
            result.push(sum / period as f64);
        }
    }
    
    result
}

/// Calculate exponential moving average
pub fn ema(values: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(values.len());
    let multiplier = 2.0 / (period as f64 + 1.0);
    
    for i in 0..values.len() {
        if i < period - 1 {
            result.push(0.0);
        } else if i == period - 1 {
            let sum: f64 = values[0..period].iter().sum();
            result.push(sum / period as f64);
        } else {
            let prev_ema = result[i - 1];
            result.push((values[i] - prev_ema) * multiplier + prev_ema);
        }
    }
    
    result
}

/// Calculate RSI
pub fn rsi(values: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(values.len());
    
    for i in 0..values.len() {
        if i < period {
            result.push(50.0);
            continue;
        }
        
        let mut gains = 0.0;
        let mut losses = 0.0;
        
        for j in (i - period + 1)..=i {
            let change = values[j] - values[j - 1];
            if change > 0.0 {
                gains += change;
            } else {
                losses += change.abs();
            }
        }
        
        let avg_gain = gains / period as f64;
        let avg_loss = losses / period as f64;
        
        if avg_loss == 0.0 {
            result.push(100.0);
        } else {
            let rs = avg_gain / avg_loss;
            result.push(100.0 - (100.0 / (1.0 + rs)));
        }
    }
    
    result
}

/// Calculate min and max
pub fn min_max(values: &[f64]) -> (f64, f64) {
    if values.is_empty() {
        return (0.0, 0.0);
    }
    
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    
    (min, max)
}

/// Normalize values to 0-1 range
pub fn normalize(values: &[f64]) -> Vec<f64> {
    let (min, max) = min_max(values);
    let range = max - min;
    
    if range == 0.0 {
        return values.iter().map(|_| 0.5).collect();
    }
    
    values.iter().map(|v| (v - min) / range).collect()
}

/// Round to decimal places
pub fn round_to(value: f64, decimals: u32) -> f64 {
    let multiplier = 10f64.powi(decimals as i32);
    (value * multiplier).round() / multiplier
}

/// Format number with commas
pub fn format_number(num: f64) -> String {
    let is_negative = num < 0.0;
    let num = num.abs();
    let int_part = num as u64;
    let dec_part = ((num - int_part as f64) * 100.0).round() as u64;
    
    let int_str = int_part.to_string();
    let mut result = String::new();
    
    for (i, c) in int_str.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    
    let formatted: String = result.chars().rev().collect();
    
    if is_negative {
        format!("-{}.{:02}", formatted, dec_part)
    } else {
        format!("{}.{:02}", formatted, dec_part)
    }
}

/// Calculate correlation coefficient
pub fn correlation(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.is_empty() {
        return 0.0;
    }
    
    let n = x.len() as f64;
    let sum_x: f64 = x.iter().sum();
    let sum_y: f64 = y.iter().sum();
    let sum_xy: f64 = x.iter().zip(y.iter()).map(|(xi, yi)| xi * yi).sum();
    let sum_x2: f64 = x.iter().map(|xi| xi * xi).sum();
    let sum_y2: f64 = y.iter().map(|yi| yi * yi).sum();
    
    let numerator = n * sum_xy - sum_x * sum_y;
    let denominator = ((n * sum_x2 - sum_x * sum_x) * (n * sum_y2 - sum_y * sum_y)).sqrt();
    
    if denominator == 0.0 {
        0.0
    } else {
        numerator / denominator
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pct_change() {
        assert_eq!(pct_change(110.0, 100.0), 0.1);
        assert_eq!(pct_change(90.0, 100.0), -0.1);
    }

    #[test]
    fn test_average() {
        assert_eq!(average(&[1.0, 2.0, 3.0]), 2.0);
        assert_eq!(average(&[]), 0.0);
    }

    #[test]
    fn test_sma() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let sma3 = sma(&values, 3);
        assert_eq!(sma3[2], 2.0);
        assert_eq!(sma3[4], 4.0);
    }

    #[test]
    fn test_round_to() {
        assert_eq!(round_to(3.14159, 2), 3.14);
        assert_eq!(round_to(3.14159, 4), 3.1416);
    }

    #[test]
    fn test_format_number() {
        assert!(format_number(1234567.89).contains(","));
    }
}
