/// Exchange utilities
/// 
/// Provides helper functions for exchange operations

use rust_decimal::Decimal;
use crate::errors::{Result, ZuoyouError};

/// Convert timeframe to milliseconds
pub fn timeframe_to_millis(timeframe: &str) -> Result<u64> {
    let (value, unit) = timeframe.split_at(timeframe.len() - 1);
    let value: u64 = value.parse()
        .map_err(|_| ZuoyouError::Configuration(format!("Invalid timeframe: {}", timeframe)))?;
    
    let multiplier = match unit {
        "m" => 60_000,
        "h" => 3_600_000,
        "d" => 86_400_000,
        "w" => 604_800_000,
        "M" => 2_592_000_000, // Approximate
        _ => return Err(ZuoyouError::Configuration(format!("Invalid timeframe unit: {}", unit))),
    };
    
    Ok(value * multiplier)
}

/// Convert timeframe to minutes
pub fn timeframe_to_minutes(timeframe: &str) -> Result<u32> {
    let millis = timeframe_to_millis(timeframe)?;
    Ok((millis / 60_000) as u32)
}

/// Round price to exchange precision
pub fn price_to_precision(price: f64, precision: i32) -> f64 {
    let multiplier = 10f64.powi(precision);
    (price * multiplier).round() / multiplier
}

/// Round amount to exchange precision
pub fn amount_to_precision(amount: f64, precision: i32) -> f64 {
    let multiplier = 10f64.powi(precision);
    (amount * multiplier).round() / multiplier
}

/// Calculate cost from price and amount
pub fn calculate_cost(price: f64, amount: f64, precision: i32) -> f64 {
    let cost = price * amount;
    price_to_precision(cost, precision)
}

/// Validate symbol format (BASE/QUOTE)
pub fn validate_symbol(symbol: &str) -> Result<(String, String)> {
    let parts: Vec<&str> = symbol.split('/').collect();
    if parts.len() != 2 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid symbol format: {}. Expected BASE/QUOTE", symbol)
        ));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Convert symbol to exchange format
pub fn symbol_to_exchange_format(symbol: &str, exchange_style: &str) -> String {
    match exchange_style {
        "binance" => symbol.replace('/', "").to_lowercase(),
        "okx" => symbol.replace('/', "-"),
        "bybit" => symbol.replace('/', ""),
        _ => symbol.to_string(),
    }
}

/// Convert exchange symbol to standard format
pub fn symbol_from_exchange_format(symbol: &str, exchange_style: &str) -> String {
    match exchange_style {
        "binance" => {
            // BTCUSDT -> BTC/USDT
            // Try common quote currencies
            for quote in ["USDT", "BUSD", "BTC", "ETH", "USD"] {
                if symbol.ends_with(quote) {
                    let base = &symbol[..symbol.len() - quote.len()];
                    return format!("{}/{}", base, quote);
                }
            }
            symbol.to_string()
        }
        "okx" => symbol.replace('-', "/"),
        _ => symbol.to_string(),
    }
}

/// Calculate fee
pub fn calculate_fee(amount: Decimal, fee_rate: Decimal) -> Decimal {
    amount * fee_rate
}

/// Calculate slippage
pub fn calculate_slippage(expected_price: f64, actual_price: f64) -> f64 {
    if expected_price == 0.0 {
        return 0.0;
    }
    ((actual_price - expected_price) / expected_price).abs()
}

/// Get minimum order amount based on price
pub fn get_min_order_amount(price: f64, min_cost: f64) -> f64 {
    if price == 0.0 {
        return 0.0;
    }
    (min_cost / price).ceil()
}

/// Check if order amount is valid
pub fn is_valid_order_amount(amount: f64, min_amount: Option<f64>, max_amount: Option<f64>) -> bool {
    if let Some(min) = min_amount {
        if amount < min {
            return false;
        }
    }
    if let Some(max) = max_amount {
        if amount > max {
            return false;
        }
    }
    true
}

/// Check if order cost is valid
pub fn is_valid_order_cost(cost: f64, min_cost: Option<f64>, max_cost: Option<f64>) -> bool {
    if let Some(min) = min_cost {
        if cost < min {
            return false;
        }
    }
    if let Some(max) = max_cost {
        if cost > max {
            return false;
        }
    }
    true
}

/// Calculate average price from trades
pub fn calculate_average_price(trades: &[(f64, f64)]) -> f64 {
    if trades.is_empty() {
        return 0.0;
    }
    
    let total_cost: f64 = trades.iter().map(|(price, amount)| price * amount).sum();
    let total_amount: f64 = trades.iter().map(|(_, amount)| amount).sum();
    
    if total_amount == 0.0 {
        return 0.0;
    }
    
    total_cost / total_amount
}

/// Calculate spread from bid/ask
pub fn calculate_spread(bid: f64, ask: f64) -> f64 {
    if bid == 0.0 {
        return 0.0;
    }
    (ask - bid) / bid
}

/// Calculate spread percentage
pub fn calculate_spread_pct(bid: f64, ask: f64) -> f64 {
    calculate_spread(bid, ask) * 100.0
}

/// Check if market is liquid enough
pub fn is_liquid_enough(volume: f64, min_volume: f64) -> bool {
    volume >= min_volume
}

/// Get price step based on precision
pub fn get_price_step(precision: i32) -> f64 {
    10f64.powi(-precision)
}

/// Round down to precision
pub fn floor_to_precision(value: f64, precision: i32) -> f64 {
    let multiplier = 10f64.powi(precision);
    (value * multiplier).floor() / multiplier
}

/// Round up to precision
pub fn ceil_to_precision(value: f64, precision: i32) -> f64 {
    let multiplier = 10f64.powi(precision);
    (value * multiplier).ceil() / multiplier
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeframe_to_millis() {
        assert_eq!(timeframe_to_millis("1m").unwrap(), 60_000);
        assert_eq!(timeframe_to_millis("5m").unwrap(), 300_000);
        assert_eq!(timeframe_to_millis("1h").unwrap(), 3_600_000);
        assert_eq!(timeframe_to_millis("1d").unwrap(), 86_400_000);
    }

    #[test]
    fn test_price_to_precision() {
        assert_eq!(price_to_precision(123.456789, 2), 123.46);
        assert_eq!(price_to_precision(123.456789, 4), 123.4568);
        assert_eq!(price_to_precision(123.456789, 0), 123.0);
    }

    #[test]
    fn test_validate_symbol() {
        assert_eq!(validate_symbol("BTC/USDT").unwrap(), ("BTC".to_string(), "USDT".to_string()));
        assert!(validate_symbol("INVALID").is_err());
    }

    #[test]
    fn test_calculate_spread() {
        assert_eq!(calculate_spread(100.0, 101.0), 0.01);
        assert_eq!(calculate_spread_pct(100.0, 101.0), 1.0);
    }

    #[test]
    fn test_symbol_conversion() {
        assert_eq!(symbol_to_exchange_format("BTC/USDT", "binance"), "btcusdt");
        assert_eq!(symbol_to_exchange_format("BTC/USDT", "okx"), "BTC-USDT");
        assert_eq!(symbol_from_exchange_format("BTC-USDT", "okx"), "BTC/USDT");
    }
}
