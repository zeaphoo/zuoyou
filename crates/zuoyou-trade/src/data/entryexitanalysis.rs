/// Entry/Exit analysis - mirrors Freqtrade's entryexitanalysis
use crate::errors::Result;
use crate::persistence::models::Trade;
use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::debug;

/// Analysis result for entry/exit signals
#[derive(Debug, Clone)]
pub struct EntryExitAnalysis {
    pub total_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub win_rate: f64,
    pub avg_profit: Decimal,
    pub avg_loss: Decimal,
    pub profit_factor: Decimal,
    pub max_drawdown: Decimal,
    pub entry_reasons: HashMap<String, usize>,
    pub exit_reasons: HashMap<String, usize>,
}

/// Analyze entry and exit performance
pub fn analyze_entries_exits(trades: &[Trade]) -> EntryExitAnalysis {
    let mut entry_reasons: HashMap<String, usize> = HashMap::new();
    let mut exit_reasons: HashMap<String, usize> = HashMap::new();
    let mut total_profit = Decimal::ZERO;
    let mut winning = 0usize;
    let mut losing = 0usize;

    for trade in trades.iter().filter(|t| !t.is_open) {
        if let Some(ref entry_tag) = trade.entry_tag {
            *entry_reasons.entry(entry_tag.clone()).or_insert(0) += 1;
        }
        if let Some(ref exit_reason) = trade.exit_reason {
            *exit_reasons.entry(exit_reason.clone()).or_insert(0) += 1;
        }

        if let Some(close_rate) = trade.close_rate {
            let profit = trade.calc_profit(close_rate);
            total_profit += profit;
            if profit >= Decimal::ZERO {
                winning += 1;
            } else {
                losing += 1;
            }
        }
    }

    let total = winning + losing;
    let win_rate = if total > 0 { winning as f64 / total as f64 } else { 0.0 };
    let avg_profit = if winning > 0 { total_profit / Decimal::from(winning.max(1)) } else { Decimal::ZERO };
    let avg_loss = if losing > 0 { (-total_profit) / Decimal::from(losing.max(1)) } else { Decimal::ZERO };
    let profit_factor = if avg_loss > Decimal::ZERO { avg_profit / avg_loss } else { Decimal::ZERO };

    debug!("Entry/Exit analysis: {} trades, {:.1}% win rate", total, win_rate * 100.0);

    EntryExitAnalysis {
        total_trades: total,
        winning_trades: winning,
        losing_trades: losing,
        win_rate,
        avg_profit,
        avg_loss,
        profit_factor,
        max_drawdown: Decimal::ZERO,
        entry_reasons,
        exit_reasons,
    }
}
