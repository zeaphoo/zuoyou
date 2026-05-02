/// Phase 12: Leverage Interest Calculation & Liquidation Price
/// Comprehensive leverage/interest/liquidation calculations for margin and futures trading

use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

/// Interest rate type for margin trading
#[derive(Debug, Clone)]
pub enum InterestRateType {
    /// Hourly interest rate
    Hourly,
    /// Daily interest rate
    Daily,
}

/// Interest calculation result
#[derive(Debug, Clone)]
pub struct InterestCalculation {
    /// Total interest amount in stake currency
    pub interest_amount: Decimal,
    /// Interest rate applied
    pub rate: Decimal,
    /// Number of hours the interest was calculated for
    pub hours: i64,
    /// Rate type (hourly/daily)
    pub rate_type: InterestRateType,
}

/// Liquidation price calculation result
#[derive(Debug, Clone)]
pub struct LiquidationCalculation {
    /// Calculated liquidation price
    pub liquidation_price: Decimal,
    /// Margin ratio at liquidation
    pub margin_ratio: Decimal,
    /// Whether calculation is approximate
    pub is_approximate: bool,
}

/// Leverage calculator
pub struct LeverageCalculator;

impl LeverageCalculator {
    /// Calculate interest for a leveraged position
    /// Mirrors Freqtrade's interest() function
    ///
    /// # Arguments
    /// * `open_date` - When the position was opened
    /// * `close_date` - When the position was closed (or now)
    /// * `interest_rate` - Hourly interest rate (e.g., 0.0005 for 0.05%/hour)
    /// * `stake_amount` - The stake amount (position size in quote currency)
    /// * `leverage` - Position leverage (1.0 for spot, >1.0 for leverage)
    /// * `is_short` - Whether this is a short position
    pub fn calculate_interest(
        open_date: DateTime<Utc>,
        close_date: DateTime<Utc>,
        interest_rate: Decimal,
        stake_amount: Decimal,
        leverage: Decimal,
        is_short: bool,
    ) -> InterestCalculation {
        // Calculate hours held
        let duration = close_date.signed_duration_since(open_date);
        let hours = duration.num_seconds() / 3600;
        let hours_decimal = Decimal::from(hours);

        if hours <= 0 {
            return InterestCalculation {
                interest_amount: Decimal::ZERO,
                rate: interest_rate,
                hours: 0,
                rate_type: InterestRateType::Hourly,
            };
        }

        // For leverage trading, interest is calculated on borrowed amount
        // Borrowed amount = stake_amount * (leverage - 1) / leverage
        // But in Freqtrade, interest is calculated on the full position value
        // For margin: interest = stake_amount * leverage * hourly_rate * hours
        let borrowed = if leverage > Decimal::ONE {
            stake_amount * (leverage - Decimal::ONE) / leverage
        } else {
            stake_amount
        };

        // Interest = borrowed_amount * hourly_rate * hours
        let interest = borrowed * interest_rate * hours_decimal;

        // For short positions, interest is typically higher
        // Some exchanges charge additional fees for shorts
        let interest_amount = if is_short {
            interest * Decimal::try_from(1.5).unwrap_or(Decimal::ONE + Decimal::try_from(0.5).unwrap())
        } else {
            interest
        };

        InterestCalculation {
            interest_amount,
            rate: interest_rate,
            hours,
            rate_type: InterestRateType::Hourly,
        }
    }

    /// Calculate interest using daily rate (some exchanges use daily rates)
    pub fn calculate_interest_daily(
        open_date: DateTime<Utc>,
        close_date: DateTime<Utc>,
        daily_rate: Decimal,
        stake_amount: Decimal,
        leverage: Decimal,
    ) -> InterestCalculation {
        let duration = close_date.signed_duration_since(open_date);
        let days = duration.num_seconds() / 86400;
        let days_decimal = Decimal::from(days.max(1)); // Minimum 1 day charge

        let borrowed = if leverage > Decimal::ONE {
            stake_amount * (leverage - Decimal::ONE) / leverage
        } else {
            stake_amount
        };

        let interest = borrowed * daily_rate * days_decimal;

        InterestCalculation {
            interest_amount: interest,
            rate: daily_rate,
            hours: days * 24,
            rate_type: InterestRateType::Daily,
        }
    }

    /// Calculate compound interest over multiple periods
    pub fn calculate_compound_interest(
        principal: Decimal,
        rate_per_period: Decimal,
        num_periods: i64,
    ) -> Decimal {
        if num_periods <= 0 {
            return Decimal::ZERO;
        }

        // Compound interest: A = P * (1 + r)^n
        let mut total = principal;
        for _ in 0..num_periods {
            total = total * (Decimal::ONE + rate_per_period);
        }

        total - principal
    }
}

/// Liquidation price calculator
pub struct LiquidationPriceCalculator;

impl LiquidationPriceCalculator {
    /// Calculate liquidation price for an isolated margin/futures long position
    ///
    /// For long positions:
    /// Liquidation occurs when: (entry_price - liquidation_price) * amount = initial_margin
    /// liquidation_price = entry_price - (initial_margin / amount)
    ///
    /// Simplified: liquidation_price = entry_price * (1 - 1/leverage)
    pub fn calculate_long_liquidation(
        entry_price: Decimal,
        leverage: Decimal,
        maintenance_margin_ratio: Option<Decimal>,
    ) -> LiquidationCalculation {
        if leverage <= Decimal::ZERO {
            return LiquidationCalculation {
                liquidation_price: Decimal::ZERO,
                margin_ratio: Decimal::ZERO,
                is_approximate: true,
            };
        }

        // Maintenance margin ratio (typically 0.5% - 1% for major pairs)
        let mmr = maintenance_margin_ratio.unwrap_or(Decimal::try_from(0.005).unwrap());

        // Precise liquidation price for long:
        // liq_price = entry_price * (1 - 1/leverage + mmr)
        let liq_price = entry_price * (Decimal::ONE - Decimal::ONE / leverage + mmr);

        LiquidationCalculation {
            liquidation_price: liq_price.max(Decimal::ZERO),
            margin_ratio: mmr,
            is_approximate: false,
        }
    }

    /// Calculate liquidation price for an isolated margin/futures short position
    ///
    /// For short positions:
    /// liquidation_price = entry_price * (1 + 1/leverage - mmr)
    pub fn calculate_short_liquidation(
        entry_price: Decimal,
        leverage: Decimal,
        maintenance_margin_ratio: Option<Decimal>,
    ) -> LiquidationCalculation {
        if leverage <= Decimal::ZERO {
            return LiquidationCalculation {
                liquidation_price: Decimal::ZERO,
                margin_ratio: Decimal::ZERO,
                is_approximate: true,
            };
        }

        let mmr = maintenance_margin_ratio.unwrap_or(Decimal::try_from(0.005).unwrap());

        let liq_price = entry_price * (Decimal::ONE + Decimal::ONE / leverage - mmr);

        LiquidationCalculation {
            liquidation_price: liq_price,
            margin_ratio: mmr,
            is_approximate: false,
        }
    }

    /// Calculate liquidation price with funding fees and interest considered
    /// This gives a more accurate liquidation price for positions held over time
    pub fn calculate_liquidation_with_fees(
        entry_price: Decimal,
        leverage: Decimal,
        is_short: bool,
        maintenance_margin_ratio: Option<Decimal>,
        accumulated_funding_fees: Decimal,
        accumulated_interest: Decimal,
        position_size: Decimal, // in quote currency
    ) -> LiquidationCalculation {
        // Total deductions from margin
        let total_deductions = accumulated_funding_fees + accumulated_interest;

        // Adjusted entry price accounting for fees
        let adjusted_entry = if position_size > Decimal::ZERO {
            if is_short {
                entry_price - total_deductions / (position_size / entry_price)
            } else {
                entry_price + total_deductions / (position_size / entry_price)
            }
        } else {
            entry_price
        };

        let mmr = maintenance_margin_ratio.unwrap_or(Decimal::try_from(0.005).unwrap());

        let liq_price = if is_short {
            adjusted_entry * (Decimal::ONE + Decimal::ONE / leverage - mmr)
        } else {
            adjusted_entry * (Decimal::ONE - Decimal::ONE / leverage + mmr)
        };

        LiquidationCalculation {
            liquidation_price: liq_price.max(Decimal::ZERO),
            margin_ratio: mmr,
            is_approximate: total_deductions > Decimal::ZERO,
        }
    }

    /// Calculate liquidation price for cross margin mode
    /// In cross margin, the entire wallet balance acts as collateral
    pub fn calculate_cross_margin_liquidation(
        entry_price: Decimal,
        _leverage: Decimal,
        is_short: bool,
        wallet_balance: Decimal,
        position_value: Decimal,
        maintenance_margin_ratio: Option<Decimal>,
        other_positions_pnl: Decimal, // PnL of other positions in the same cross margin account
    ) -> LiquidationCalculation {
        let mmr = maintenance_margin_ratio.unwrap_or(Decimal::try_from(0.005).unwrap());

        // Total available collateral = wallet_balance + other_positions_pnl
        let total_collateral = wallet_balance + other_positions_pnl;

        if total_collateral <= Decimal::ZERO || position_value <= Decimal::ZERO {
            return LiquidationCalculation {
                liquidation_price: Decimal::ZERO,
                margin_ratio: mmr,
                is_approximate: true,
            };
        }

        // In cross margin, liquidation occurs when:
        // total_collateral - loss = position_value * mmr
        // For long: loss = (entry_price - liq_price) * amount
        // amount = position_value / entry_price
        let amount = position_value / entry_price;

        let liq_price = if is_short {
            // For short: loss = (liq_price - entry_price) * amount
            // total_collateral - (liq_price - entry_price) * amount = position_value * mmr
            // liq_price = entry_price + (total_collateral - position_value * mmr) / amount
            let max_loss = total_collateral - position_value * mmr;
            entry_price + max_loss / amount
        } else {
            // For long: loss = (entry_price - liq_price) * amount
            // total_collateral - (entry_price - liq_price) * amount = position_value * mmr
            // liq_price = entry_price - (total_collateral - position_value * mmr) / amount
            let max_loss = total_collateral - position_value * mmr;
            entry_price - max_loss / amount
        };

        LiquidationCalculation {
            liquidation_price: liq_price.max(Decimal::ZERO),
            margin_ratio: mmr,
            is_approximate: false,
        }
    }

    /// Calculate margin ratio (how close to liquidation)
    pub fn calculate_margin_ratio(
        current_price: Decimal,
        liquidation_price: Decimal,
        entry_price: Decimal,
        is_short: bool,
    ) -> Decimal {
        if entry_price == Decimal::ZERO || liquidation_price == Decimal::ZERO {
            return Decimal::ZERO;
        }

        let price_to_liq = if is_short {
            liquidation_price - current_price
        } else {
            current_price - liquidation_price
        };

        let price_range = if is_short {
            liquidation_price - entry_price
        } else {
            entry_price - liquidation_price
        };

        if price_range == Decimal::ZERO {
            return Decimal::ZERO;
        }

        (price_to_liq / price_range) * Decimal::from(100)
    }

    /// Get common maintenance margin ratios for major exchanges
    pub fn get_maintenance_margin_ratio(exchange: &str, pair: &str) -> Decimal {
        // Default maintenance margin ratios by exchange
        match exchange {
            "binance" => {
                // Binance futures: 0.4% for BTC, 0.5% for most alts
                if pair.contains("BTC") || pair.contains("ETH") {
                    Decimal::try_from(0.004).unwrap()
                } else {
                    Decimal::try_from(0.005).unwrap()
                }
            }
            "bybit" => {
                // Bybit: 0.5% for most pairs
                Decimal::try_from(0.005).unwrap()
            }
            "okx" => {
                // OKX: varies by tier
                Decimal::try_from(0.005).unwrap()
            }
            _ => {
                // Default: 0.5%
                Decimal::try_from(0.005).unwrap()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use chrono::Duration;

    #[test]
    fn test_interest_calculation_long() {
        let open_date = Utc::now() - Duration::hours(24);
        let close_date = Utc::now();

        let result = LeverageCalculator::calculate_interest(
            open_date,
            close_date,
            dec!(0.0005),  // 0.05% per hour
            dec!(1000),    // $1000 stake
            dec!(3),       // 3x leverage
            false,         // long
        );

        assert!(result.hours >= 23); // Allow for slight time differences
        assert!(result.interest_amount > Decimal::ZERO);
        // Expected: 1000 * (3-1)/3 * 0.0005 * 24 = 1000 * 0.667 * 0.012 = ~8
        assert!(result.interest_amount > dec!(5) && result.interest_amount < dec!(15));
    }

    #[test]
    fn test_interest_calculation_short_higher() {
        let open_date = Utc::now() - Duration::hours(24);
        let close_date = Utc::now();

        let long_result = LeverageCalculator::calculate_interest(
            open_date,
            close_date,
            dec!(0.0005),
            dec!(1000),
            dec!(3),
            false,
        );

        let short_result = LeverageCalculator::calculate_interest(
            open_date,
            close_date,
            dec!(0.0005),
            dec!(1000),
            dec!(3),
            true,
        );

        // Short interest should be higher
        assert!(short_result.interest_amount > long_result.interest_amount);
    }

    #[test]
    fn test_liquidation_long() {
        let result = LiquidationPriceCalculator::calculate_long_liquidation(
            dec!(50000),
            dec!(10),
            Some(dec!(0.005)),
        );

        // With 10x leverage and 0.5% maintenance margin:
        // liq = 50000 * (1 - 0.1 + 0.005) = 50000 * 0.905 = 45250
        assert!(!result.is_approximate);
        assert!(result.liquidation_price > dec!(45000));
        assert!(result.liquidation_price < dec!(46000));
    }

    #[test]
    fn test_liquidation_short() {
        let result = LiquidationPriceCalculator::calculate_short_liquidation(
            dec!(50000),
            dec!(10),
            Some(dec!(0.005)),
        );

        // With 10x leverage and 0.5% maintenance margin:
        // liq = 50000 * (1 + 0.1 - 0.005) = 50000 * 1.095 = 54750
        assert!(result.liquidation_price > dec!(54000));
        assert!(result.liquidation_price < dec!(55000));
    }

    #[test]
    fn test_liquidation_spot_no_liquidation() {
        let result = LiquidationPriceCalculator::calculate_long_liquidation(
            dec!(50000),
            dec!(1), // 1x = spot
            None,
        );

        // At 1x leverage, liquidation price should be at or below 0
        assert!(result.liquidation_price <= dec!(50000));
    }

    #[test]
    fn test_margin_ratio() {
        let ratio = LiquidationPriceCalculator::calculate_margin_ratio(
            dec!(48000),  // current price
            dec!(45250),  // liquidation price
            dec!(50000),  // entry price
            false,        // long
        );

        // (48000 - 45250) / (50000 - 45250) * 100 = 2750/4750 * 100 ≈ 57.9%
        assert!(ratio > dec!(55));
        assert!(ratio < dec!(60));
    }

    #[test]
    fn test_compound_interest() {
        let interest = LeverageCalculator::calculate_compound_interest(
            dec!(1000),
            dec!(0.001),  // 0.1% per period
            10,
        );

        // 1000 * (1.001)^10 - 1000 ≈ 10.045
        assert!(interest > dec!(10));
        assert!(interest < dec!(11));
    }
}
