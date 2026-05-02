/// Precise decimal calculations - mirrors Freqtrade's FtPrecise
use rust_decimal::Decimal;

/// Precise number utilities for financial calculations
pub struct FtPrecise;

impl FtPrecise {
    /// Multiply with precision
    pub fn mul(a: Decimal, b: Decimal) -> Decimal {
        a * b
    }

    /// Divide with precision
    pub fn div(a: Decimal, b: Decimal) -> Decimal {
        if b == Decimal::ZERO { Decimal::ZERO } else { a / b }
    }

    /// Add with precision
    pub fn add(a: Decimal, b: Decimal) -> Decimal {
        a + b
    }

    /// Subtract with precision
    pub fn sub(a: Decimal, b: Decimal) -> Decimal {
        a - b
    }

    /// Normalize to precision
    pub fn normalize(value: Decimal, precision: u32) -> Decimal {
        let factor = Decimal::from(10u64.pow(precision));
        (value * factor).round() / factor
    }
}
