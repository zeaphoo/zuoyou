/// Trades (raw trade data) support
/// Fetches and stores individual trade executions from exchanges
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

/// Individual trade execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeExecution {
    /// Trade ID from exchange
    pub id: String,
    /// Trading pair
    pub symbol: String,
    /// Order ID
    pub order_id: Option<String>,
    /// Trade timestamp (milliseconds)
    pub timestamp: i64,
    /// Trade datetime
    pub datetime: String,
    /// Trade side (buy/sell)
    pub side: String,
    /// Trade price
    pub price: Decimal,
    /// Trade amount
    pub amount: Decimal,
    /// Trade cost (price * amount)
    pub cost: Decimal,
    /// Trading fee
    pub fee: Option<TradeFee>,
    /// Trade type (taker/maker)
    pub taker_or_maker: Option<String>,
}

/// Trade fee information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeFee {
    /// Fee currency
    pub currency: String,
    /// Fee amount
    pub cost: Decimal,
    /// Fee rate
    pub rate: Option<Decimal>,
}

/// Trades data manager
pub struct TradesManager {
    /// Cached trades data
    cached_trades: std::collections::HashMap<String, Vec<TradeExecution>>,
    /// Cache timestamp
    last_updated: std::collections::HashMap<String, i64>,
    /// Cache TTL in milliseconds
    cache_ttl_ms: i64,
}

impl TradesManager {
    /// Create new trades manager
    pub fn new(cache_ttl_secs: u64) -> Self {
        Self {
            cached_trades: std::collections::HashMap::new(),
            last_updated: std::collections::HashMap::new(),
            cache_ttl_ms: cache_ttl_secs as i64 * 1000,
        }
    }

    /// Add trades to cache
    pub fn cache_trades(&mut self, symbol: &str, trades: Vec<TradeExecution>) {
        let cache_key = symbol.to_string();
        let trade_count = trades.len();
        self.cached_trades.insert(cache_key.clone(), trades);
        self.last_updated.insert(
            cache_key.clone(),
            chrono::Utc::now().timestamp_millis(),
        );
        debug!("Cached {} trades for {}", trade_count, symbol);
    }

    /// Get cached trades
    pub fn get_cached_trades(&self, symbol: &str) -> Option<&Vec<TradeExecution>> {
        // Check if cache is valid
        if let Some(&last_update) = self.last_updated.get(symbol) {
            let now = chrono::Utc::now().timestamp_millis();
            if (now - last_update) < self.cache_ttl_ms {
                return self.cached_trades.get(symbol);
            } else {
                warn!("Cache expired for {}", symbol);
            }
        }
        None
    }

    /// Analyze trade data
    pub fn analyze_trades(trades: &[TradeExecution]) -> TradeAnalysis {
        if trades.is_empty() {
            return TradeAnalysis::default();
        }

        let total_trades = trades.len();
        
        // Calculate statistics
        let mut buy_count = 0;
        let mut sell_count = 0;
        let mut total_volume = Decimal::ZERO;
        let mut total_cost = Decimal::ZERO;
        let mut total_fees = Decimal::ZERO;
        let mut price_sum = Decimal::ZERO;
        let mut min_price = trades[0].price;
        let mut max_price = trades[0].price;

        for trade in trades {
            if trade.side == "buy" {
                buy_count += 1;
            } else if trade.side == "sell" {
                sell_count += 1;
            }

            total_volume += trade.amount;
            total_cost += trade.cost;
            price_sum += trade.price;

            if trade.price < min_price {
                min_price = trade.price;
            }
            if trade.price > max_price {
                max_price = trade.price;
            }

            if let Some(ref fee) = trade.fee {
                total_fees += fee.cost;
            }
        }

        let avg_price = if total_trades > 0 {
            price_sum / Decimal::from(total_trades as i64)
        } else {
            Decimal::ZERO
        };

        let vwap = if total_volume > Decimal::ZERO {
            total_cost / total_volume
        } else {
            Decimal::ZERO
        };

        TradeAnalysis {
            symbol: trades[0].symbol.clone(),
            total_trades,
            buy_count,
            sell_count,
            total_volume,
            total_cost,
            avg_price,
            vwap,
            min_price,
            max_price,
            total_fees,
            time_range: trades.last().map(|t| t.timestamp).unwrap_or(0) 
                - trades.first().map(|t| t.timestamp).unwrap_or(0),
        }
    }

    /// Filter trades by time range
    pub fn filter_by_time(
        trades: &[TradeExecution],
        since: Option<i64>,
        until: Option<i64>,
    ) -> Vec<TradeExecution> {
        trades
            .iter()
            .filter(|t| {
                let after_since = since.map(|s| t.timestamp >= s).unwrap_or(true);
                let before_until = until.map(|u| t.timestamp <= u).unwrap_or(true);
                after_since && before_until
            })
            .cloned()
            .collect()
    }

    /// Filter trades by side
    pub fn filter_by_side(trades: &[TradeExecution], side: &str) -> Vec<TradeExecution> {
        trades
            .iter()
            .filter(|t| t.side == side)
            .cloned()
            .collect()
    }

    /// Get trades summary
    pub fn summary(trades: &[TradeExecution]) -> TradeSummary {
        let analysis = Self::analyze_trades(trades);
        
        TradeSummary {
            symbol: analysis.symbol,
            total_trades: analysis.total_trades,
            time_range_ms: analysis.time_range,
            total_volume: analysis.total_volume,
            total_cost: analysis.total_cost,
            vwap: analysis.vwap,
        }
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cached_trades.clear();
        self.last_updated.clear();
        debug!("Cleared trades cache");
    }
}

/// Trade analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeAnalysis {
    pub symbol: String,
    pub total_trades: usize,
    pub buy_count: usize,
    pub sell_count: usize,
    pub total_volume: Decimal,
    pub total_cost: Decimal,
    pub avg_price: Decimal,
    pub vwap: Decimal,  // Volume Weighted Average Price
    pub min_price: Decimal,
    pub max_price: Decimal,
    pub total_fees: Decimal,
    pub time_range: i64,  // milliseconds
}

impl Default for TradeAnalysis {
    fn default() -> Self {
        Self {
            symbol: String::new(),
            total_trades: 0,
            buy_count: 0,
            sell_count: 0,
            total_volume: Decimal::ZERO,
            total_cost: Decimal::ZERO,
            avg_price: Decimal::ZERO,
            vwap: Decimal::ZERO,
            min_price: Decimal::ZERO,
            max_price: Decimal::ZERO,
            total_fees: Decimal::ZERO,
            time_range: 0,
        }
    }
}

/// Trade summary (simplified)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeSummary {
    pub symbol: String,
    pub total_trades: usize,
    pub time_range_ms: i64,
    pub total_volume: Decimal,
    pub total_cost: Decimal,
    pub vwap: Decimal,
}
