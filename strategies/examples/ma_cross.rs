// Example: Moving Average Crossover Strategy
//
// This is an example strategy file showing how to implement a strategy.
// To use this, you would compile it as part of your strategies crate.

use zuoyou_core::*;
use zuoyou_strategy::{Strategy, StrategyContext};

pub struct ExampleMaCrossStrategy {
    strategy_id: StrategyId,
    fast_period: usize,
    slow_period: usize,
    order_size: Quantity,
    prices: Vec<Price>,
}

impl ExampleMaCrossStrategy {
    pub fn new(
        strategy_id: StrategyId,
        fast_period: usize,
        slow_period: usize,
        order_size: Quantity,
    ) -> Self {
        Self {
            strategy_id,
            fast_period,
            slow_period,
            order_size,
            prices: Vec::new(),
        }
    }

    fn sma(&self, period: usize) -> Option<Price> {
        if self.prices.len() < period {
            return None;
        }
        let sum: rust_decimal::Decimal = self.prices[self.prices.len() - period..]
            .iter()
            .map(|p| p.as_decimal())
            .sum();
        Price::new(sum / rust_decimal::Decimal::from(period)).ok()
    }
}

impl Strategy for ExampleMaCrossStrategy {
    fn strategy_id(&self) -> StrategyId {
        self.strategy_id.clone()
    }

    fn name(&self) -> &str {
        "Example MA Cross"
    }

    fn on_start(&mut self, ctx: &mut StrategyContext) {
        ctx.info(&format!(
            "Starting MA Cross strategy: {}/{}",
            self.fast_period, self.slow_period
        ));
    }

    fn on_stop(&mut self, ctx: &mut StrategyContext) {
        ctx.info("Stopping MA Cross strategy");
    }

    fn on_bar(&mut self, bar: Bar, ctx: &mut StrategyContext) {
        self.prices.push(bar.close);

        if self.prices.len() < self.slow_period {
            return;
        }

        let fast = self.sma(self.fast_period);
        let slow = self.sma(self.slow_period);

        if let (Some(fast_ma), Some(slow_ma)) = (fast, slow) {
            let has_position = ctx.get_open_position(&bar.instrument_id).is_some();

            if fast_ma > slow_ma && !has_position {
                // Golden cross - buy
                let order = Order::new(
                    OrderId::generate(),
                    bar.instrument_id.clone(),
                    self.strategy_id.clone(),
                    OrderSide::Buy,
                    OrderType::Market,
                    self.order_size,
                    None,
                    None,
                    TimeInForce::GTC,
                );
                ctx.submit_order(order);
            } else if fast_ma < slow_ma && has_position {
                // Death cross - sell
                if let Some(pos) = ctx.get_open_position(&bar.instrument_id) {
                    let order = Order::new(
                        OrderId::generate(),
                        bar.instrument_id.clone(),
                        self.strategy_id.clone(),
                        OrderSide::Sell,
                        OrderType::Market,
                        pos.quantity,
                        None,
                        None,
                        TimeInForce::GTC,
                    );
                    ctx.submit_order(order);
                }
            }
        }
    }

    fn on_tick(&mut self, _tick: Tick, _ctx: &mut StrategyContext) {
        // Not used
    }

    fn on_order_filled(&mut self, fill: &Fill, ctx: &mut StrategyContext) {
        ctx.info(&format!(
            "Fill: {} {} @ {}",
            fill.side, fill.quantity, fill.price
        ));
    }
}
