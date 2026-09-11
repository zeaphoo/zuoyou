/// Type conversion utilities between ccxt-core types and our types

use ccxt_core::types::{
    Ticker as CcxtTicker,
    OrderBook as CcxtOrderBook,
    Ohlcv as CcxtOhlcv,
    Order as CcxtOrder,
    Trade as CcxtTrade,
    Fee as CcxtFee,
    BalanceEntry as CcxtBalanceEntry,
    Market as CcxtMarket,
    Timeframe as CcxtTimeframe,
    OrderType as CcxtOrderType,
    OrderSide as CcxtOrderSide,
    Position as CcxtPosition,
    OrderStatus as CcxtOrderStatus,
};
use ccxt_core::types::financial::{Amount, Price};
use rust_decimal::Decimal;
use std::str::FromStr;
use crate::exchange::types::*;
use crate::errors::{ZuoyouError, Result};

/// Helper to extract Decimal from Option<Price>
fn price_to_decimal(p: Option<Price>) -> Option<Decimal> {
    p.map(|price| price.0)
}

/// Helper to extract Decimal from Option<Amount>
fn amount_to_decimal(a: Option<Amount>) -> Option<Decimal> {
    a.map(|amt| amt.0)
}

/// Convert ccxt Ticker to our Ticker
pub fn convert_ticker_from_ccxt(ccxt: &CcxtTicker) -> Result<Ticker> {
    Ok(Ticker {
        symbol: ccxt.symbol.clone(),
        timestamp: ccxt.timestamp,
        datetime: ccxt.datetime.clone(),
        high: ccxt.high.map(|p| p.0),
        low: ccxt.low.map(|p| p.0),
        bid: ccxt.bid.map(|p| p.0),
        bid_volume: ccxt.bid_volume.map(|a| a.0),
        ask: ccxt.ask.map(|p| p.0),
        ask_volume: ccxt.ask_volume.map(|a| a.0),
        last: ccxt.last.map(|p| p.0),
        close: ccxt.close.map(|p| p.0),
        base_volume: ccxt.base_volume.map(|a| a.0),
        quote_volume: ccxt.quote_volume.map(|a| a.0),
        percentage: ccxt.percentage,
    })
}

/// Convert ccxt OrderBook to our OrderBook
pub fn convert_orderbook_from_ccxt(ccxt: &CcxtOrderBook) -> Result<OrderBook> {
    let bids = ccxt.bids.iter()
        .map(|entry| {
            let price = entry.price.0;
            let amount = entry.amount.0;
            Ok((price, amount))
        })
        .collect::<Result<Vec<_>>>()?;
    
    let asks = ccxt.asks.iter()
        .map(|entry| {
            let price = entry.price.0;
            let amount = entry.amount.0;
            Ok((price, amount))
        })
        .collect::<Result<Vec<_>>>()?;
    
    Ok(OrderBook {
        symbol: ccxt.symbol.clone(),
        bids,
        asks,
        timestamp: ccxt.timestamp,
        datetime: ccxt.datetime.clone(),
    })
}

/// Convert ccxt Ohlcv to our OHLCV
pub fn convert_ohlcv_from_ccxt(ccxt: CcxtOhlcv) -> OHLCV {
    OHLCV {
        timestamp: ccxt.timestamp,
        datetime: ccxt.datetime.unwrap_or_default(),
        open: ccxt.open.0,
        high: ccxt.high.0,
        low: ccxt.low.0,
        close: ccxt.close.0,
        volume: ccxt.volume.0,
        enter_signal: 0,
        exit_signal: 0,
        enter_tag: None,
        exit_tag: None,
    }
}

/// Convert ccxt Order to our Order
pub fn convert_order_from_ccxt(ccxt: &CcxtOrder) -> Result<Order> {
    Ok(Order {
        id: ccxt.id.clone().unwrap_or_default(),
        client_order_id: ccxt.client_order_id.clone(),
        symbol: ccxt.symbol.clone(),
        order_type: format!("{:?}", ccxt.r#type),
        side: format!("{:?}", ccxt.side),
        amount: ccxt.amount.0,
        price: ccxt.price.map(|p| p.0),
        average: ccxt.average.map(|p| p.0),
        cost: ccxt.cost.map(|p| p.0),
        filled: ccxt.filled.map(|a| a.0),
        remaining: ccxt.remaining.map(|a| a.0),
        status: format!("{:?}", ccxt.status),
        timestamp: ccxt.timestamp,
        datetime: ccxt.datetime.clone(),
        fee: ccxt.fee.as_ref().map(convert_fee_from_ccxt).transpose()?,
        trades: ccxt.trades.as_ref().map(|t| t.iter().filter_map(|tt| convert_trade_from_ccxt(tt).ok()).collect()),
    })
}

/// Convert ccxt Trade to our Trade
pub fn convert_trade_from_ccxt(ccxt: &CcxtTrade) -> Result<Trade> {
    Ok(Trade {
        id: ccxt.id.clone().unwrap_or_default(),
        symbol: ccxt.symbol.clone(),
        order_id: ccxt.order_id.clone(),
        timestamp: ccxt.timestamp,
        datetime: ccxt.datetime.clone(),
        side: format!("{:?}", ccxt.side),
        price: ccxt.price.0,
        amount: ccxt.amount.0,
        cost: ccxt.cost.0,
        fee: ccxt.fee.as_ref().map(convert_fee_from_ccxt).transpose()?,
    })
}

/// Convert ccxt Fee to our Fee
pub fn convert_fee_from_ccxt(ccxt: &CcxtFee) -> Result<Fee> {
    Ok(Fee {
        cost: ccxt.cost,
        currency: ccxt.currency.clone(),
        rate: ccxt.rate,
    })
}

/// Convert ccxt BalanceEntry to our Balance
pub fn convert_balance_from_ccxt(ccxt: &CcxtBalanceEntry) -> Result<Balance> {
    Ok(Balance {
        free: ccxt.free,
        used: ccxt.used,
        total: ccxt.total,
    })
}

/// Convert ccxt Market to our Market
pub fn convert_market_from_ccxt(ccxt: &CcxtMarket) -> Result<Market> {
    Ok(Market {
        symbol: ccxt.symbol.clone(),
        base: ccxt.base.clone(),
        quote: ccxt.quote.clone(),
        r#type: format!("{:?}", ccxt.r#type),
        active: ccxt.active,
        precision: MarketPrecision {
            amount: ccxt.precision.amount.map(|a| a.0),
            price: ccxt.precision.price.map(|p| p.0),
            cost: ccxt.precision.cost.map(|p| p.0),
        },
        limits: MarketLimits {
            amount: ccxt.limits.amount.min.map(|minmax| PriceLimits {
                min: minmax.min.map(|a| a.0),
                max: minmax.max.map(|a| a.0),
            }),
            price: ccxt.limits.price.min.map(|minmax| PriceLimits {
                min: minmax.min.map(|p| p.0),
                max: minmax.max.map(|p| p.0),
            }),
            cost: ccxt.limits.cost.min.map(|minmax| PriceLimits {
                min: minmax.min.map(|p| p.0),
                max: minmax.max.map(|p| p.0),
            }),
            leverage: ccxt.limits.leverage.min.map(|minmax| PriceLimits {
                min: minmax.min.map(|a| a.0),
                max: minmax.max.map(|a| a.0),
            }),
        },
        contract_size: ccxt.contract_size.map(|a| a.0),
        linear: Some(ccxt.linear),
        inverse: Some(ccxt.inverse),
    })
}

/// Convert ccxt Position to our Position
pub fn convert_position_from_ccxt(ccxt: &CcxtPosition) -> Result<Position> {
    Ok(Position {
        symbol: ccxt.symbol.clone(),
        side: format!("{:?}", ccxt.side),
        contracts: ccxt.contracts.0,
        contract_size: ccxt.contract_size.map(|a| a.0),
        entry_price: ccxt.entry_price.map(|p| p.0),
        mark_price: ccxt.mark_price.map(|p| p.0),
        liquidation_price: ccxt.liquidation_price.map(|p| p.0),
        leverage: ccxt.leverage.map(|l| Decimal::from(l)),
        percentage: ccxt.percentage,
        unrealized_pnl: ccxt.unrealized_pnl.map(|p| p.0),
        realized_pnl: ccxt.realized_pnl.map(|p| p.0),
    })
}

/// Convert timeframe string to ccxt Timeframe
pub fn timeframe_to_ccxt_timeframe(tf: &str) -> Result<CcxtTimeframe> {
    match tf {
        "1m" => Ok(CcxtTimeframe::M1),
        "3m" => Ok(CcxtTimeframe::M3),
        "5m" => Ok(CcxtTimeframe::M5),
        "15m" => Ok(CcxtTimeframe::M15),
        "30m" => Ok(CcxtTimeframe::M30),
        "1h" => Ok(CcxtTimeframe::H1),
        "2h" => Ok(CcxtTimeframe::H2),
        "4h" => Ok(CcxtTimeframe::H4),
        "6h" => Ok(CcxtTimeframe::H6),
        "8h" => Ok(CcxtTimeframe::H8),
        "12h" => Ok(CcxtTimeframe::H12),
        "1d" => Ok(CcxtTimeframe::D1),
        "3d" => Ok(CcxtTimeframe::D3),
        "1w" => Ok(CcxtTimeframe::W1),
        "1M" => Ok(CcxtTimeframe::M1M),
        _ => Err(ZuoyouError::Exchange(format!("Unsupported timeframe: {}", tf))),
    }
}

/// Convert our order type string to ccxt OrderType
pub fn order_type_to_ccxt(order_type: &str) -> Result<CcxtOrderType> {
    match order_type.to_lowercase().as_str() {
        "market" => Ok(CcxtOrderType::Market),
        "limit" => Ok(CcxtOrderType::Limit),
        "stop_loss" => Ok(CcxtOrderType::StopLoss),
        "stop_loss_limit" => Ok(CcxtOrderType::StopLossLimit),
        "take_profit" => Ok(CcxtOrderType::TakeProfit),
        "take_profit_limit" => Ok(CcxtOrderType::TakeProfitLimit),
        _ => Err(ZuoyouError::Exchange(format!("Unsupported order type: {}", order_type))),
    }
}

/// Convert our side string to ccxt OrderSide
pub fn order_side_to_ccxt(side: &str) -> Result<CcxtOrderSide> {
    match side.to_lowercase().as_str() {
        "buy" | "long" => Ok(CcxtOrderSide::Buy),
        "sell" | "short" => Ok(CcxtOrderSide::Sell),
        _ => Err(ZuoyouError::Exchange(format!("Invalid order side: {}", side))),
    }
}

/// Convert Decimal to Amount
pub fn decimal_to_amount(value: Decimal) -> Amount {
    Amount(value)
}

/// Convert Decimal to Price  
pub fn decimal_to_price(value: Decimal) -> Price {
    Price(value)
}

/// Convert f64 to Decimal
pub fn decimal_from_f64(value: f64) -> Result<Decimal> {
    Decimal::from_str(&value.to_string())
        .map_err(|e| ZuoyouError::Exchange(format!("Failed to convert f64 to Decimal: {}", e)))
}
