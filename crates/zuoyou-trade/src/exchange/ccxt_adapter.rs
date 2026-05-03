use async_trait::async_trait;
use ccxt_rust::Exchange as CcxtExchange;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use chrono::{DateTime, Utc};

use crate::exchange::interface::Exchange;
use crate::exchange::types::{Market, Ticker, OrderBook, OHLCV, Order, Trade, Balance, Position, MarketPrecision, MarketLimits};
use crate::exchange::features::{ExchangeFeatures, ExchangeValidator};
use crate::errors::{ZuoyouError, Result};
use crate::config::types::ExchangeConfig;

/// CCXT Adapter - bridges ccxt-rust Exchange trait to our Exchange trait
pub struct CcxtAdapter {
    pub exchange_id: String,
    pub config: ExchangeConfig,
    exchange: Arc<Box<dyn CcxtExchange>>,
    markets_cache: Arc<tokio::sync::RwLock<HashMap<String, Market>>>,
}

impl Clone for CcxtAdapter {
    fn clone(&self) -> Self {
        Self {
            exchange_id: self.exchange_id.clone(),
            config: self.config.clone(),
            exchange: self.exchange.clone(),
            markets_cache: self.markets_cache.clone(),
        }
    }
}

impl CcxtAdapter {
    pub fn from_name(config: ExchangeConfig) -> Result<Self> {
        let exchange_name = config.name.clone();
        let exchange = create_exchange_from_config(&exchange_name, &config)?;
        
        Ok(Self {
            exchange_id: exchange_name,
            config,
            exchange: Arc::new(exchange),
            markets_cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        })
    }
    
    pub async fn initialize(&mut self) -> Result<()> {
        tracing::info!("Initializing CCXT adapter for exchange: {}", self.exchange_id);
        
        // Load markets
        self.exchange.load_markets(false).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to load markets: {}", e)))?;
        
        tracing::info!("Markets loaded successfully");
        Ok(())
    }
    
    pub fn exchange(&self) -> &Arc<Box<dyn CcxtExchange>> {
        &self.exchange
    }
}

/// Create exchange instance from config
fn create_exchange_from_config(name: &str, config: &ExchangeConfig) -> Result<Box<dyn CcxtExchange>> {
    let api_key = config.key.as_deref().unwrap_or("");
    let secret = config.secret.as_deref().unwrap_or("");
    let sandbox = config.sandbox;
    
    let exchange: Box<dyn CcxtExchange> = match name.to_lowercase().as_str() {
        "binance" => {
            let mut b = ccxt_rust::Binance::builder().sandbox(sandbox);
            if !api_key.is_empty() { b = b.api_key(api_key); }
            if !secret.is_empty() { b = b.secret(secret); }
            let binance = b.build()
                .map_err(|e| ZuoyouError::Exchange(format!("Failed to create Binance: {}", e)))?;
            Box::new(binance)
        }
        "bitget" => {
            let mut b = ccxt_rust::Bitget::builder().sandbox(sandbox);
            if !api_key.is_empty() { b = b.api_key(api_key); }
            if !secret.is_empty() { b = b.secret(secret); }
            let bitget = b.build()
                .map_err(|e| ZuoyouError::Exchange(format!("Failed to create Bitget: {}", e)))?;
            Box::new(bitget)
        }
        // HyperLiquid and OKX require builder pattern initialization - see ccxt-rust docs
        /*
        "hyperliquid" => {
            // HyperLiquid uses builder pattern
            return Err(ZuoyouError::Exchange("HyperLiquid not yet supported".to_string()));
        }
        "okx" => {
            let okx = ccxt_rust::Okx::new(ccxt_config)
                .map_err(|e| ZuoyouError::Exchange(format!("Failed to create OKX: {}", e)))?;
            Box::new(okx)
        }
        */
        _ => {
            return Err(ZuoyouError::Exchange(
                format!("Unsupported exchange: {}. Supported: binance, bitget", name)
            ));
        }
    };
    
    // Log whether exchange is in authenticated mode
    if config.key.is_some() && config.secret.is_some() {
        tracing::info!("Exchange {} initialized with API credentials (authenticated mode)", name);
    } else {
        tracing::info!("Exchange {} initialized without API credentials (public-only mode)", name);
    }
    
    Ok(exchange)
}

#[async_trait]
impl Exchange for CcxtAdapter {
    fn id(&self) -> &str {
        &self.exchange_id
    }
    
    fn has_private_api(&self) -> bool {
        self.config.key.is_some() && self.config.secret.is_some()
    }
    
    async fn fetch_ticker(&self, symbol: &str) -> Result<Ticker> {
        let ccxt_ticker = self.exchange.fetch_ticker(symbol).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch ticker: {}", e)))?;
        
        Ok(Ticker {
            symbol: ccxt_ticker.symbol.clone(),
            timestamp: Some(ccxt_ticker.timestamp),
            datetime: ccxt_ticker.datetime.clone(),
            high: ccxt_ticker.high.map(|p| p.0),
            low: ccxt_ticker.low.map(|p| p.0),
            bid: ccxt_ticker.bid.map(|p| p.0),
            bid_volume: ccxt_ticker.bid_volume.map(|a| a.0),
            ask: ccxt_ticker.ask.map(|p| p.0),
            ask_volume: ccxt_ticker.ask_volume.map(|a| a.0),
            last: ccxt_ticker.last.map(|p| p.0),
            close: ccxt_ticker.close.map(|p| p.0),
            base_volume: ccxt_ticker.base_volume.map(|a| a.0),
            quote_volume: ccxt_ticker.quote_volume.map(|a| a.0),
            percentage: ccxt_ticker.percentage,
        })
    }
    
    async fn fetch_tickers(&self, symbols: Option<&[String]>) -> Result<HashMap<String, Ticker>> {
        // fetch_tickers doesn't exist in ccxt-rust, fetch individually
        let mut tickers = HashMap::new();
        
        if let Some(sym_list) = symbols {
            for symbol in sym_list {
                if let Ok(ticker) = self.fetch_ticker(symbol).await {
                    tickers.insert(symbol.clone(), ticker);
                }
            }
        }
        
        Ok(tickers)
    }
    
    async fn fetch_order_book(&self, symbol: &str, limit: Option<usize>) -> Result<OrderBook> {
        let ccxt_limit = limit.map(|l| l as u32);
        let ccxt_ob = self.exchange.fetch_order_book(symbol, ccxt_limit).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch order book: {}", e)))?;
        
        let bids = ccxt_ob.bids.iter()
            .map(|e| (e.price.0, e.amount.0))
            .collect();
        
        let asks = ccxt_ob.asks.iter()
            .map(|e| (e.price.0, e.amount.0))
            .collect();
        
        Ok(OrderBook {
            symbol: ccxt_ob.symbol.clone(),
            bids,
            asks,
            timestamp: Some(ccxt_ob.timestamp),
            datetime: ccxt_ob.datetime.clone(),
        })
    }
    
    async fn fetch_ohlcv(
        &self,
        symbol: &str,
        timeframe: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<OHLCV>> {
        // Parse timeframe from string using serde
        let tf: ccxt_rust::Timeframe = serde_json::from_value(serde_json::json!(timeframe))
            .map_err(|e| ZuoyouError::Exchange(format!("Invalid timeframe '{}': {}", timeframe, e)))?;
        
        let ccxt_ohlcv = self.exchange.fetch_ohlcv(symbol, tf, since, limit.map(|l| l as u32)).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch OHLCV: {}", e)))?;
        
        Ok(ccxt_ohlcv.into_iter().map(|c| OHLCV {
            timestamp: c.timestamp,
            datetime: String::new(),
            open: c.open.0,
            high: c.high.0,
            low: c.low.0,
            close: c.close.0,
            volume: c.volume.0,
            enter_signal: 0,
            exit_signal: 0,
            enter_tag: None,
            exit_tag: None,
        }).collect())
    }
    
    async fn fetch_markets(&self) -> Result<Vec<Market>> {
        let markets = self.exchange.fetch_markets().await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch markets: {}", e)))?;
        
        let markets = markets.iter().map(|m| Market {
            symbol: m.symbol.clone(),
            base: m.base.clone(),
            quote: m.quote.clone(),
            r#type: format!("{:?}", m.market_type),
            active: m.active,
            precision: MarketPrecision {
                amount: m.precision.amount,
                price: m.precision.price,
                cost: None,
            },
            limits: MarketLimits {
                amount: None,
                price: None,
                cost: None,
                leverage: None,
            },
            contract_size: m.contract_size,
            linear: m.linear,
            inverse: m.inverse,
        }).collect();
        
        Ok(markets)
    }
    
    async fn market(&self, symbol: &str) -> Result<Market> {
        let markets = self.exchange.fetch_markets().await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch markets: {}", e)))?;
        
        markets.iter()
            .find(|m| m.symbol == symbol)
            .map(|m| Market {
                symbol: m.symbol.clone(),
                base: m.base.clone(),
                quote: m.quote.clone(),
                r#type: format!("{:?}", m.market_type),
                active: m.active,
                precision: MarketPrecision {
                    amount: m.precision.amount,
                    price: m.precision.price,
                    cost: None,
                },
                limits: MarketLimits {
                    amount: None,
                    price: None,
                    cost: None,
                    leverage: None,
                },
                contract_size: m.contract_size,
                linear: m.linear,
                inverse: m.inverse,
            })
            .ok_or_else(|| ZuoyouError::Exchange(format!("Market not found: {}", symbol)))
    }
    
    async fn create_order(
        &self,
        symbol: &str,
        order_type: &str,
        side: &str,
        amount: Decimal,
        price: Option<Decimal>,
        _params: Option<HashMap<String, serde_json::Value>>,
        _leverage: Option<Decimal>,
        _initial_order: bool,
    ) -> Result<Order> {
        use ccxt_rust::{Amount, OrderSide, OrderType};
        
        tracing::info!("Creating order: {} {} {} amount={} price={:?}", side, order_type, symbol, amount, price);
        
        // Parse order side
        let order_side = match side.to_lowercase().as_str() {
            "buy" => OrderSide::Buy,
            "sell" => OrderSide::Sell,
            _ => return Err(ZuoyouError::Exchange(format!("Invalid order side: {}", side))),
        };
        
        // Parse order type
        let ccxt_order_type = match order_type.to_lowercase().as_str() {
            "limit" => OrderType::Limit,
            "market" => OrderType::Market,
            _ => return Err(ZuoyouError::Exchange(format!("Invalid order type: {}", order_type))),
        };
        
        // Convert amount to Amount wrapper
        let ccxt_amount = Amount(amount);
        
        // Convert price to Option<Price>
        let ccxt_price = price.map(|p| ccxt_rust::Price(p));
        
        let ccxt_order = self.exchange.create_order(symbol, ccxt_order_type, order_side, ccxt_amount, ccxt_price).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to create order: {}", e)))?;
        
        Ok(Order {
            id: ccxt_order.id.clone(),
            client_order_id: ccxt_order.client_order_id,
            symbol: ccxt_order.symbol.clone(),
            order_type: format!("{:?}", ccxt_order.order_type),
            side: format!("{:?}", ccxt_order.side),
            amount: ccxt_order.amount,
            price: ccxt_order.price,
            average: ccxt_order.average,
            cost: ccxt_order.cost,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            status: format!("{:?}", ccxt_order.status),
            timestamp: ccxt_order.timestamp,
            datetime: None,
            fee: None,
            trades: None,
        })
    }
    
    async fn cancel_order(&self, id: &str, symbol: Option<&str>) -> Result<Order> {
        let ccxt_order = self.exchange.cancel_order(id, symbol).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to cancel order: {}", e)))?;
        
        Ok(Order {
            id: ccxt_order.id.clone(),
            client_order_id: ccxt_order.client_order_id,
            symbol: ccxt_order.symbol.clone(),
            order_type: format!("{:?}", ccxt_order.order_type),
            side: format!("{:?}", ccxt_order.side),
            amount: ccxt_order.amount,
            price: ccxt_order.price,
            average: ccxt_order.average,
            cost: ccxt_order.cost,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            status: format!("{:?}", ccxt_order.status),
            timestamp: ccxt_order.timestamp,
            datetime: None,
            fee: None,
            trades: None,
        })
    }
    
    async fn fetch_order(&self, id: &str, symbol: Option<&str>) -> Result<Order> {
        let ccxt_order = self.exchange.fetch_order(id, symbol).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch order: {}", e)))?;
        
        Ok(Order {
            id: ccxt_order.id.clone(),
            client_order_id: ccxt_order.client_order_id,
            symbol: ccxt_order.symbol.clone(),
            order_type: format!("{:?}", ccxt_order.order_type),
            side: format!("{:?}", ccxt_order.side),
            amount: ccxt_order.amount,
            price: ccxt_order.price,
            average: ccxt_order.average,
            cost: ccxt_order.cost,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            status: format!("{:?}", ccxt_order.status),
            timestamp: ccxt_order.timestamp,
            datetime: None,
            fee: None,
            trades: None,
        })
    }
    
    async fn fetch_open_orders(&self, symbol: Option<&str>) -> Result<Vec<Order>> {
        let ccxt_orders = self.exchange.fetch_open_orders(symbol, None, None).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch open orders: {}", e)))?;
        
        Ok(ccxt_orders.iter().map(|ccxt_order| Order {
            id: ccxt_order.id.clone(),
            client_order_id: ccxt_order.client_order_id.clone(),
            symbol: ccxt_order.symbol.clone(),
            order_type: format!("{:?}", ccxt_order.order_type),
            side: format!("{:?}", ccxt_order.side),
            amount: ccxt_order.amount,
            price: ccxt_order.price,
            average: ccxt_order.average,
            cost: ccxt_order.cost,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            status: format!("{:?}", ccxt_order.status),
            timestamp: ccxt_order.timestamp,
            datetime: None,
            fee: None,
            trades: None,
        }).collect())
    }
    
    async fn fetch_closed_orders(&self, symbol: Option<&str>) -> Result<Vec<Order>> {
        let ccxt_orders = self.exchange.fetch_closed_orders(symbol, None, None).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch closed orders: {}", e)))?;
        
        Ok(ccxt_orders.iter().map(|ccxt_order| Order {
            id: ccxt_order.id.clone(),
            client_order_id: ccxt_order.client_order_id.clone(),
            symbol: ccxt_order.symbol.clone(),
            order_type: format!("{:?}", ccxt_order.order_type),
            side: format!("{:?}", ccxt_order.side),
            amount: ccxt_order.amount,
            price: ccxt_order.price,
            average: ccxt_order.average,
            cost: ccxt_order.cost,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            status: format!("{:?}", ccxt_order.status),
            timestamp: ccxt_order.timestamp,
            datetime: None,
            fee: None,
            trades: None,
        }).collect())
    }
    
    async fn fetch_balance(&self) -> Result<HashMap<String, Balance>> {
        let ccxt_balance = self.exchange.fetch_balance().await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch balance: {}", e)))?;
        
        let mut balances = HashMap::new();
        for (currency, entry) in ccxt_balance.balances.iter() {
            if entry.total > Decimal::ZERO {
                balances.insert(
                    currency.clone(),
                    Balance {
                        free: entry.free,
                        used: entry.used,
                        total: entry.total,
                    },
                );
            }
        }
        
        Ok(balances)
    }
    
    async fn fetch_positions(&self, _symbols: Option<&[String]>) -> Result<Vec<Position>> {
        // fetch_positions requires ccxt-rust position API support
        Ok(vec![])
    }
    
    async fn set_leverage(&self, leverage: Decimal, symbol: &str) -> Result<()> {
        // ccxt-rust uses Margin trait for set_leverage
        // For now, return Ok - can be implemented later with proper trait bounds
        log::warn!("set_leverage not yet implemented for ccxt-rust (symbol: {}, leverage: {})", symbol, leverage);
        Ok(())
    }
    
    async fn fetch_my_trades(
        &self,
        symbol: Option<&str>,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<Trade>> {
        let ccxt_trades = self.exchange.fetch_my_trades(symbol, since, limit.map(|l| l as u32)).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch my trades: {}", e)))?;
        
        Ok(ccxt_trades.iter().map(|ccxt_trade| Trade {
            id: ccxt_trade.id.clone().unwrap_or_default(),
            symbol: ccxt_trade.symbol.clone(),
            order_id: None,
            timestamp: ccxt_trade.timestamp,
            datetime: String::new(),
            side: format!("{:?}", ccxt_trade.side),
            price: ccxt_trade.price.0,
            amount: ccxt_trade.amount.0,
            cost: ccxt_trade.cost.map(|c| c.0).unwrap_or(Decimal::ZERO),
            fee: None,
        }).collect())
    }
    
    async fn fetch_trades(
        &self,
        symbol: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<Trade>> {
        // ccxt-rust's fetch_trades takes (symbol, limit) only; no since param
        // We fetch all available trades and filter client-side
        let ccxt_limit = limit.map(|l| l as u32).or(Some(1000));
        let ccxt_trades = self.exchange.fetch_trades(symbol, ccxt_limit).await
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to fetch public trades: {}", e)))?;
        
        // Filter by since client-side if provided
        let filtered: Vec<Trade> = ccxt_trades.iter().filter(|t| {
            since.map_or(true, |s| t.timestamp >= s)
        }).map(|ccxt_trade| Trade {
            id: ccxt_trade.id.clone().unwrap_or_default(),
            symbol: ccxt_trade.symbol.clone(),
            order_id: ccxt_trade.order.clone(),
            timestamp: ccxt_trade.timestamp,
            datetime: ccxt_trade.datetime.clone().unwrap_or_default(),
            side: format!("{:?}", ccxt_trade.side),
            price: ccxt_trade.price.0,
            amount: ccxt_trade.amount.0,
            cost: ccxt_trade.cost.map(|c| c.0).unwrap_or(Decimal::ZERO),
            fee: None,
        }).collect();
        
        Ok(filtered)
    }
    
    fn timeframe_to_millis(&self, timeframe: &str) -> u64 {
        match timeframe {
            "1m" => 60_000,
            "3m" => 180_000,
            "5m" => 300_000,
            "15m" => 900_000,
            "30m" => 1_800_000,
            "1h" => 3_600_000,
            "2h" => 7_200_000,
            "4h" => 14_400_000,
            "6h" => 21_600_000,
            "8h" => 28_800_000,
            "12h" => 43_200_000,
            "1d" => 86_400_000,
            "3d" => 259_200_000,
            "1w" => 604_800_000,
            "1M" => 2_592_000_000,
            _ => 300_000,
        }
    }
    
    async fn get_rate(&self, pair: &str, side: &str, _is_short: bool, _refresh: bool) -> Result<Decimal> {
        let ticker = self.fetch_ticker(pair).await?;
        if side == "entry" {
            Ok(ticker.bid.unwrap_or(ticker.last.unwrap_or(Decimal::ZERO)))
        } else {
            Ok(ticker.ask.unwrap_or(ticker.last.unwrap_or(Decimal::ZERO)))
        }
    }
    
    async fn get_fee(&self, _symbol: &str, _taker_or_maker: &str) -> Result<Decimal> {
        Ok(Decimal::try_from(0.001).unwrap_or(Decimal::ZERO))
    }
    
    async fn get_pair_base_currency(&self, pair: &str) -> Result<String> {
        let market = self.market(pair).await?;
        Ok(market.base.clone())
    }
    
    async fn get_funding_fees(&self, _pair: &str, _amount: Decimal, _is_short: bool, _open_date: chrono::DateTime<chrono::Utc>) -> Result<Decimal> {
        Ok(Decimal::ZERO)
    }

    async fn fetch_funding_rate(&self, _pair: &str) -> Result<Decimal> {
        // CCXT doesn't have a direct fetch_funding_rate method in ccxt-rust
        // Return 0 as fallback; subclasses can override
        Ok(Decimal::ZERO)
    }
    
    async fn get_max_leverage(&self, _pair: &str, _stake_amount: Decimal) -> Result<Decimal> {
        Ok(Decimal::try_from(10).unwrap_or(Decimal::from(10)))
    }
    
    async fn get_min_pair_stake_amount(&self, _pair: &str, _price: Decimal, _stoploss: f64, _leverage: Decimal) -> Result<Decimal> {
        Ok(Decimal::try_from(10.0).unwrap_or(Decimal::ZERO))
    }
    
    async fn get_max_pair_stake_amount(&self, _pair: &str, _price: Decimal, _leverage: Decimal) -> Result<Decimal> {
        Ok(Decimal::try_from(100000.0).unwrap_or(Decimal::ZERO))
    }
    
    fn get_precision_amount(&self, _pair: &str) -> Option<Decimal> {
        None
    }
    
    fn get_precision_price(&self, _pair: &str) -> Option<Decimal> {
        None
    }
    
    fn get_contract_size(&self, _pair: &str) -> Decimal {
        // Default contract size is 1 for spot, varies for futures
        Decimal::ONE
    }
    
    async fn fetch_liquidation_price(&self, _pair: &str, _is_short: bool) -> Result<Decimal> {
        // CCXT doesn't have a direct method for this
        // Need to calculate based on position and leverage
        Err(ZuoyouError::Exchange("Liquidation price calculation not implemented".to_string()))
    }
    
    async fn get_rates(&self, pair: &str, refresh: bool, is_short: bool) -> Result<(Decimal, Decimal)> {
        // Get both entry and exit rates
        let entry_rate = self.get_rate(pair, "entry", is_short, refresh).await?;
        let exit_rate = self.get_rate(pair, "exit", is_short, refresh).await?;
        Ok((entry_rate, exit_rate))
    }
    
    async fn fetch_l2_order_book(&self, symbol: &str, limit: Option<usize>) -> Result<OrderBook> {
        // This is the same as fetch_order_book
        self.fetch_order_book(symbol, limit).await
    }
    
    fn amount_to_contract_precision(&self, pair: &str, amount: Decimal) -> Decimal {
        // If we have precision info, use it
        if let Some(precision) = self.get_precision_amount(pair) {
            // Round to precision
            let precision_f64 = f64::try_from(precision).unwrap_or(0.0001);
            let amount_f64 = f64::try_from(amount).unwrap_or(0.0);
            let rounded = (amount_f64 / precision_f64).round() * precision_f64;
            Decimal::try_from(rounded).unwrap_or(amount)
        } else {
            // Default: round to 8 decimal places
            amount.round_dp(8)
        }
    }
    
    fn price_to_precision(&self, pair: &str, price: Decimal) -> Decimal {
        // If we have precision info, use it
        if let Some(precision) = self.get_precision_price(pair) {
            // Round to precision
            let precision_f64 = f64::try_from(precision).unwrap_or(0.01);
            let price_f64 = f64::try_from(price).unwrap_or(0.0);
            let rounded = (price_f64 / precision_f64).round() * precision_f64;
            Decimal::try_from(rounded).unwrap_or(price)
        } else {
            // Default: round to 8 decimal places
            price.round_dp(8)
        }
    }
    
    async fn fetch_leverage_tiers(&self, _symbols: Option<&[String]>) -> Result<HashMap<String, Vec<crate::exchange::interface::LeverageTierInfo>>> {
        
        
        
        // Capability checking requires ccxt-rust has() method exposure
        
        // fetch_leverage_tiers requires ccxt-rust leverage tiers API
        // For now, return empty map
        // In production, this would call: self.exchange.fetch_leverage_tiers().await
        tracing::warn!("fetch_leverage_tiers not yet implemented for ccxt-rust");
        Ok(HashMap::new())
    }
    
    async fn fetch_funding_rate_history(
        &self,
        _symbol: &str,
        _since: Option<i64>,
        _limit: Option<usize>,
    ) -> Result<Vec<crate::exchange::interface::FundingRateHistory>> {
        // TODO: ccxt-rust's funding rate API is in a separate `Funding` trait,
        // not the main `Exchange` trait. CcxtAdapter holds `Arc<Box<dyn CcxtExchange>>`
        // which only exposes main Exchange methods.
        //
        // To implement this, we need one of:
        // 1. Downcast `dyn CcxtExchange` to `dyn Funding` trait
        // 2. Store a separate `Arc<Box<dyn Funding>>` reference in CcxtAdapter
        // 3. Add funding rate methods to ccxt-rust's main Exchange trait
        //
        // ccxt-rust does support this at the concrete exchange level
        // (e.g. Binance implements Funding trait with fetch_funding_rate_history),
        // but the trait object erasure prevents access through the generic adapter.
        //
        // Workaround: Use exchange-specific implementations (BinanceExchange, etc.)
        // that hold concrete types and can call Funding trait methods directly.
        tracing::warn!(
            "fetch_funding_rate_history: ccxt-rust funding API is in separate trait. \
            Use exchange-specific wrapper or add method to main Exchange trait."
        );
        Ok(Vec::new())
    }
    
    fn get_market_type(&self, pair: &str) -> crate::exchange::interface::MarketType {
        use crate::exchange::interface::MarketType;
        
        // Check markets cache
        if let Ok(cache) = self.markets_cache.try_read() {
            if let Some(market) = cache.get(pair) {
                // Determine market type from contract size and type
                if let Some(contract_size) = &market.contract_size {
                    if *contract_size != rust_decimal::Decimal::ONE {
                        return MarketType::Futures;
                    }
                }
                
                // Check if it's a swap/perpetual contract
                if market.r#type == "swap" || market.r#type == "future" {
                    return MarketType::Futures;
                }
                
                if market.r#type == "margin" {
                    return MarketType::Margin;
                }
            }
        }
        
        // Default to spot
        MarketType::Spot
    }
    
    fn timeframe_to_minutes(&self, timeframe: &str) -> u64 {
        // Parse timeframe string
        let tf = timeframe.to_lowercase();
        
        if tf.ends_with('m') {
            tf.trim_end_matches('m').parse::<u64>().unwrap_or(1)
        } else if tf.ends_with('h') {
            tf.trim_end_matches('h').parse::<u64>().unwrap_or(1) * 60
        } else if tf.ends_with('d') {
            tf.trim_end_matches('d').parse::<u64>().unwrap_or(1) * 1440
        } else if tf.ends_with('w') {
            tf.trim_end_matches('w').parse::<u64>().unwrap_or(1) * 10080
        } else {
            // Assume minutes if no suffix
            timeframe.parse::<u64>().unwrap_or(1)
        }
    }
    
    fn timeframe_to_next_date(&self, timeframe: &str, date: Option<DateTime<Utc>>) -> DateTime<Utc> {
        use chrono::Duration;
        
        let now = date.unwrap_or_else(Utc::now);
        let minutes = self.timeframe_to_minutes(timeframe);
        
        // Calculate next candle boundary
        let _minutes_in_day = 1440u64;
        let ms_in_minute = 60_000i64;
        
        let now_ms = now.timestamp_millis();
        let timeframe_ms = (minutes as i64) * ms_in_minute;
        
        // Round up to next timeframe boundary
        let next_ms = ((now_ms / timeframe_ms) + 1) * timeframe_ms;
        
        DateTime::from_timestamp_millis(next_ms).unwrap_or(now + Duration::minutes(minutes as i64))
    }
    
    fn timeframe_to_prev_date(&self, timeframe: &str, date: Option<DateTime<Utc>>) -> DateTime<Utc> {
        use chrono::Duration;
        
        let now = date.unwrap_or_else(Utc::now);
        let minutes = self.timeframe_to_minutes(timeframe);
        
        let now_ms = now.timestamp_millis();
        let timeframe_ms = (minutes as i64) * 60_000;
        
        // Round down to previous timeframe boundary
        let prev_ms = (now_ms / timeframe_ms) * timeframe_ms;
        
        DateTime::from_timestamp_millis(prev_ms).unwrap_or(now - Duration::minutes(minutes as i64))
    }
    
    fn exchange_has(&self, feature: &str) -> bool {
        // Check ccxt-rust exchange capabilities
        // Capability checking depends on ccxt-rust exchange feature detection
        match feature {
            "fetchLeverageTiers" | "fetchMarketLeverageTiers" => {
                // Only futures exchanges support this
                matches!(self.exchange_id.as_str(), "binance" | "bybit" | "okx" | "bitget")
            }
            "fetchFundingRateHistory" => {
                matches!(self.exchange_id.as_str(), "binance" | "bybit" | "okx" | "bitget")
            }
            "fetchTickers" => true,
            "fetchOHLCV" => true,
            "createOrder" => true,
            "fetchOrder" => true,
            "fetchOpenOrders" => true,
            "fetchClosedOrders" => true,
            "fetchBalance" => true,
            "fetchPositions" => {
                matches!(self.exchange_id.as_str(), "binance" | "bybit" | "okx" | "bitget")
            }
            _ => false,
        }
    }
    
    fn get_exchange_options(&self) -> HashMap<String, serde_json::Value> {
        let mut options = HashMap::new();
        
        // Add exchange-specific options
        options.insert(
            "exchange_id".to_string(),
            serde_json::json!(self.exchange_id)
        );
        
        // Add supported features
        let mut features = Vec::new();
        if self.exchange_has("fetchLeverageTiers") {
            features.push("leverage_tiers");
        }
        if self.exchange_has("fetchFundingRateHistory") {
            features.push("funding_rate_history");
        }
        
        options.insert(
            "features".to_string(),
            serde_json::json!(features)
        );
        
        options
    }
    
    fn get_features(&self) -> ExchangeFeatures {
        ExchangeFeatures::for_exchange(&self.exchange_id)
    }
    
    fn get_validator(&self) -> ExchangeValidator {
        ExchangeValidator::new(&self.exchange_id)
    }
    
    fn validate_timeframe(&self, timeframe: &str) -> Result<()> {
        let validator = self.get_validator();
        validator.validate_timeframe(timeframe)
    }
    
    fn validate_ordertypes(&self, order_types: &HashMap<String, String>) -> Result<()> {
        let validator = self.get_validator();
        validator.validate_ordertypes(order_types)
    }
    
    fn validate_order_time_in_force(&self, time_in_force: &HashMap<String, String>) -> Result<()> {
        let validator = self.get_validator();
        validator.validate_order_time_in_force(time_in_force)
    }
}

/// Rate Limiter for exchange API calls
pub struct RateLimiter {
    /// Request timestamps (for sliding window)
    requests: Vec<i64>,
    /// Max requests per window
    max_requests: usize,
    /// Window size in milliseconds
    window_ms: i64,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_ms: i64) -> Self {
        Self {
            requests: Vec::new(),
            max_requests,
            window_ms,
        }
    }
    
    /// Check if we can make a request
    pub fn can_request(&mut self, now_ms: i64) -> bool {
        // Remove old requests outside window
        let cutoff = now_ms - self.window_ms;
        self.requests.retain(|&t| t > cutoff);
        
        // Check if under limit
        if self.requests.len() < self.max_requests {
            self.requests.push(now_ms);
            true
        } else {
            false
        }
    }
    
    /// Get wait time until next request allowed (ms)
    pub fn wait_time_ms(&self, now_ms: i64) -> i64 {
        if self.requests.is_empty() {
            return 0;
        }
        
        let oldest = self.requests[0];
        let wait = (oldest + self.window_ms) - now_ms;
        wait.max(0)
    }
}
