/// Order Book data support
/// Manages and analyzes market depth data
use crate::exchange::OrderBook;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// Order Book entry (bid or ask)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookEntry {
    /// Price level
    pub price: Decimal,
    /// Amount at this price level
    pub amount: Decimal,
    /// Total cost (price * amount)
    pub cost: Decimal,
}

/// Order Book snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    /// Trading pair symbol
    pub symbol: String,
    /// Timestamp
    pub timestamp: i64,
    /// Bid entries (buy orders, highest first)
    pub bids: Vec<OrderBookEntry>,
    /// Ask entries (sell orders, lowest first)
    pub asks: Vec<OrderBookEntry>,
    /// Bid-ask spread
    pub spread: Decimal,
    /// Spread percentage
    pub spread_pct: Decimal,
    /// Mid price
    pub mid_price: Decimal,
}

/// Order Book analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookAnalysis {
    pub symbol: String,
    pub timestamp: i64,
    /// Best bid price
    pub best_bid: Decimal,
    /// Best ask price
    pub best_ask: Decimal,
    /// Spread
    pub spread: Decimal,
    /// Spread percentage
    pub spread_pct: Decimal,
    /// Mid price
    pub mid_price: Decimal,
    /// Total bid volume
    pub total_bid_volume: Decimal,
    /// Total ask volume
    pub total_ask_volume: Decimal,
    /// Bid-ask volume ratio
    pub volume_ratio: Decimal,
    /// Bid-ask imbalance (-1 to 1)
    pub imbalance: f64,
    /// Price impact for buying X amount
    pub buy_impact: HashMap<String, Decimal>,
    /// Price impact for selling X amount
    pub sell_impact: HashMap<String, Decimal>,
    /// Depth levels
    pub depth_levels: usize,
}

/// Order Book manager
pub struct OrderBookManager {
    /// Cached order books
    cached_books: HashMap<String, OrderBookSnapshot>,
    /// Cache timestamps
    last_updated: HashMap<String, i64>,
    /// Cache TTL in milliseconds
    cache_ttl_ms: i64,
}

impl OrderBookManager {
    /// Create new order book manager
    pub fn new(cache_ttl_secs: u64) -> Self {
        Self {
            cached_books: HashMap::new(),
            last_updated: HashMap::new(),
            cache_ttl_ms: cache_ttl_secs as i64 * 1000,
        }
    }

    /// Convert raw OrderBook to snapshot
    pub fn create_snapshot(book: &OrderBook, symbol: &str) -> OrderBookSnapshot {
        // Convert bids
        let bids: Vec<OrderBookEntry> = book
            .bids
            .iter()
            .map(|(price, amount)| {
                let cost = *price * *amount;
                OrderBookEntry {
                    price: *price,
                    amount: *amount,
                    cost,
                }
            })
            .collect();

        // Convert asks
        let asks: Vec<OrderBookEntry> = book
            .asks
            .iter()
            .map(|(price, amount)| {
                let cost = *price * *amount;
                OrderBookEntry {
                    price: *price,
                    amount: *amount,
                    cost,
                }
            })
            .collect();

        // Calculate spread
        let best_bid = bids.first().map(|e| e.price).unwrap_or(Decimal::ZERO);
        let best_ask = asks.first().map(|e| e.price).unwrap_or(Decimal::ZERO);
        let spread = if best_ask > Decimal::ZERO && best_bid > Decimal::ZERO {
            best_ask - best_bid
        } else {
            Decimal::ZERO
        };

        let spread_pct = if best_ask > Decimal::ZERO {
            (spread / best_ask) * Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        let mid_price = if best_ask > Decimal::ZERO && best_bid > Decimal::ZERO {
            (best_bid + best_ask) / Decimal::from(2)
        } else {
            Decimal::ZERO
        };

        OrderBookSnapshot {
            symbol: symbol.to_string(),
            timestamp: book.timestamp.unwrap_or_else(|| chrono::Utc::now().timestamp_millis()),
            bids,
            asks,
            spread,
            spread_pct,
            mid_price,
        }
    }

    /// Cache order book snapshot
    pub fn cache_book(&mut self, symbol: &str, snapshot: OrderBookSnapshot) {
        self.cached_books.insert(symbol.to_string(), snapshot);
        self.last_updated.insert(
            symbol.to_string(),
            chrono::Utc::now().timestamp_millis(),
        );
        debug!("Cached order book for {}", symbol);
    }

    /// Get cached order book
    pub fn get_cached_book(&self, symbol: &str) -> Option<&OrderBookSnapshot> {
        if let Some(&last_update) = self.last_updated.get(symbol) {
            let now = chrono::Utc::now().timestamp_millis();
            if (now - last_update) < self.cache_ttl_ms {
                return self.cached_books.get(symbol);
            } else {
                warn!("Order book cache expired for {}", symbol);
            }
        }
        None
    }

    /// Analyze order book
    pub fn analyze_book(snapshot: &OrderBookSnapshot, impact_amounts: &[Decimal]) -> OrderBookAnalysis {
        let best_bid = snapshot.bids.first().map(|e| e.price).unwrap_or(Decimal::ZERO);
        let best_ask = snapshot.asks.first().map(|e| e.price).unwrap_or(Decimal::ZERO);
        
        // Calculate volumes
        let total_bid_volume: Decimal = snapshot.bids.iter().map(|e| e.amount).sum();
        let total_ask_volume: Decimal = snapshot.asks.iter().map(|e| e.amount).sum();

        // Volume ratio
        let volume_ratio = if total_ask_volume > Decimal::ZERO {
            total_bid_volume / total_ask_volume
        } else {
            Decimal::ZERO
        };

        // Imbalance (-1 to 1)
        let total_volume = total_bid_volume + total_ask_volume;
        let imbalance = if total_volume > Decimal::ZERO {
            let bid_f: f64 = total_bid_volume.try_into().unwrap_or(0.0);
            let ask_f: f64 = total_ask_volume.try_into().unwrap_or(0.0);
            (bid_f - ask_f) / (bid_f + ask_f)
        } else {
            0.0
        };

        // Price impact analysis
        let mut buy_impact = HashMap::new();
        let mut sell_impact = HashMap::new();

        for &amount in impact_amounts {
            // Buy impact: how much price increases when buying this amount
            if let Some(impact) = Self::calculate_buy_impact(&snapshot.asks, amount) {
                buy_impact.insert(format!("{}", amount), impact);
            }

            // Sell impact: how much price decreases when selling this amount
            if let Some(impact) = Self::calculate_sell_impact(&snapshot.bids, amount) {
                sell_impact.insert(format!("{}", amount), impact);
            }
        }

        OrderBookAnalysis {
            symbol: snapshot.symbol.clone(),
            timestamp: snapshot.timestamp,
            best_bid,
            best_ask,
            spread: snapshot.spread,
            spread_pct: snapshot.spread_pct,
            mid_price: snapshot.mid_price,
            total_bid_volume,
            total_ask_volume,
            volume_ratio,
            imbalance,
            buy_impact,
            sell_impact,
            depth_levels: snapshot.bids.len() + snapshot.asks.len(),
        }
    }

    /// Calculate price impact for buying
    fn calculate_buy_impact(asks: &[OrderBookEntry], amount: Decimal) -> Option<Decimal> {
        let mut remaining = amount;
        let mut total_cost = Decimal::ZERO;
        let mut filled_amount = Decimal::ZERO;

        for ask in asks {
            if remaining <= Decimal::ZERO {
                break;
            }

            let fill_amount = remaining.min(ask.amount);
            total_cost += fill_amount * ask.price;
            filled_amount += fill_amount;
            remaining -= fill_amount;
        }

        if filled_amount > Decimal::ZERO {
            let avg_price = total_cost / filled_amount;
            let best_ask = asks.first()?.price;
            Some(avg_price - best_ask)
        } else {
            None
        }
    }

    /// Calculate price impact for selling
    fn calculate_sell_impact(bids: &[OrderBookEntry], amount: Decimal) -> Option<Decimal> {
        let mut remaining = amount;
        let mut total_revenue = Decimal::ZERO;
        let mut filled_amount = Decimal::ZERO;

        for bid in bids {
            if remaining <= Decimal::ZERO {
                break;
            }

            let fill_amount = remaining.min(bid.amount);
            total_revenue += fill_amount * bid.price;
            filled_amount += fill_amount;
            remaining -= fill_amount;
        }

        if filled_amount > Decimal::ZERO {
            let avg_price = total_revenue / filled_amount;
            let best_bid = bids.first()?.price;
            Some(best_bid - avg_price)
        } else {
            None
        }
    }

    /// Get order book depth at specific levels
    pub fn get_depth(
        snapshot: &OrderBookSnapshot,
        levels: usize,
    ) -> (Vec<OrderBookEntry>, Vec<OrderBookEntry>) {
        let bids: Vec<OrderBookEntry> = snapshot.bids.iter().take(levels).cloned().collect();
        let asks: Vec<OrderBookEntry> = snapshot.asks.iter().take(levels).cloned().collect();
        (bids, asks)
    }

    /// Calculate cumulative volume at each price level
    pub fn cumulative_volume(entries: &[OrderBookEntry]) -> Vec<(Decimal, Decimal)> {
        let mut result = Vec::new();
        let mut cumulative = Decimal::ZERO;

        for entry in entries {
            cumulative += entry.amount;
            result.push((entry.price, cumulative));
        }

        result
    }

    /// Find price level with highest volume
    pub fn find_high_volume_level(entries: &[OrderBookEntry]) -> Option<&OrderBookEntry> {
        entries.iter().max_by_key(|e| e.amount)
    }

    /// Calculate support/resistance levels
    pub fn find_support_resistance(
        snapshot: &OrderBookSnapshot,
        threshold: Decimal,
    ) -> (Vec<Decimal>, Vec<Decimal>) {
        // Support levels (bids with high volume)
        let supports: Vec<Decimal> = snapshot
            .bids
            .iter()
            .filter(|e| e.amount >= threshold)
            .map(|e| e.price)
            .collect();

        // Resistance levels (asks with high volume)
        let resistances: Vec<Decimal> = snapshot
            .asks
            .iter()
            .filter(|e| e.amount >= threshold)
            .map(|e| e.price)
            .collect();

        (supports, resistances)
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cached_books.clear();
        self.last_updated.clear();
        debug!("Cleared order book cache");
    }

    /// Get cache stats
    pub fn cache_stats(&self) -> (usize, usize) {
        (self.cached_books.len(), self.last_updated.len())
    }
}
