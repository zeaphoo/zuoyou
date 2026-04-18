/// Backtest result export functionality
/// Supports JSON and CSV export formats
use crate::errors::{ZuoyouError, Result};
use crate::optimize::backtest::{BacktestResult, BacktestTrade, DailyProfit};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tracing::info;

/// Export format for backtest results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExportFormat {
    Json,
    Csv,
}

impl ExportFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ExportFormat::Json),
            "csv" => Ok(ExportFormat::Csv),
            _ => Err(ZuoyouError::Configuration(
                format!("Unsupported export format: {}. Supported: json, csv", s)
            )),
        }
    }
}

/// Backtest result exporter
pub struct BacktestExporter;

impl BacktestExporter {
    /// Export backtest results to file
    pub fn export_result(
        result: &BacktestResult,
        filepath: &Path,
        format: &ExportFormat,
    ) -> Result<()> {
        info!("Exporting backtest result to {:?} in {:?} format", filepath, format);

        match format {
            ExportFormat::Json => Self::export_json(result, filepath),
            ExportFormat::Csv => Self::export_csv(result, filepath),
        }
    }

    /// Export as JSON
    fn export_json(result: &BacktestResult, filepath: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(result)
            .map_err(|e| ZuoyouError::Configuration(format!("JSON export error: {}", e)))?;
        
        std::fs::write(filepath, json)
            .map_err(|e| ZuoyouError::Configuration(format!("File write error: {}", e)))?;
        
        info!("Exported backtest result to JSON: {:?}", filepath);
        Ok(())
    }

    /// Export as CSV (multiple files: summary, trades, daily)
    fn export_csv(result: &BacktestResult, filepath: &Path) -> Result<()> {
        // Export summary
        let summary_path = filepath.with_file_name(format!(
            "{}_summary.csv",
            filepath.file_stem().and_then(|s| s.to_str()).unwrap_or("backtest")
        ));
        Self::export_summary_csv(result, &summary_path)?;

        // Export trades
        let trades_path = filepath.with_file_name(format!(
            "{}_trades.csv",
            filepath.file_stem().and_then(|s| s.to_str()).unwrap_or("backtest")
        ));
        Self::export_trades_csv(&result.trades, &trades_path)?;

        // Export daily profit
        let daily_path = filepath.with_file_name(format!(
            "{}_daily.csv",
            filepath.file_stem().and_then(|s| s.to_str()).unwrap_or("backtest")
        ));
        Self::export_daily_csv(&result.daily_profit, &daily_path)?;

        info!("Exported backtest result to CSV (3 files): {:?}", filepath);
        Ok(())
    }

    /// Export summary statistics as CSV
    fn export_summary_csv(result: &BacktestResult, filepath: &Path) -> Result<()> {
        let mut file = File::create(filepath)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to create file: {}", e)))?;

        writeln!(file, "metric,value")
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "strategy,{}", result.strategy)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "timeframe,{}", result.timeframe)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "timerange,{}", result.timerange)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "total_trades,{}", result.total_trades)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "profitable_trades,{}", result.profitable_trades)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "losing_trades,{}", result.losing_trades)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "win_rate,{}", result.win_rate)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "total_profit,{}", result.total_profit)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "total_profit_pct,{}", result.total_profit_pct)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "max_drawdown,{}", result.max_drawdown)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "max_drawdown_pct,{}", result.max_drawdown_pct)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        
        if let Some(sharpe) = result.sharpe_ratio {
            writeln!(file, "sharpe_ratio,{}", sharpe)
                .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }
        if let Some(sortino) = result.sortino_ratio {
            writeln!(file, "sortino_ratio,{}", sortino)
                .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }
        if let Some(calmar) = result.calmar_ratio {
            writeln!(file, "calmar_ratio,{}", calmar)
                .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }
        
        writeln!(file, "expectancy,{}", result.expectancy)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "expectancy_ratio,{}", result.expectancy_ratio)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "profit_factor,{}", result.profit_factor)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "avg_profit,{}", result.avg_profit)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "avg_loss,{}", result.avg_loss)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "best_trade,{}", result.best_trade)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "worst_trade,{}", result.worst_trade)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        writeln!(file, "avg_duration,{}", result.avg_duration)
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;

        Ok(())
    }

    /// Export trades as CSV
    fn export_trades_csv(trades: &[BacktestTrade], filepath: &Path) -> Result<()> {
        let mut file = File::create(filepath)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to create file: {}", e)))?;

        // Header
        writeln!(file, "pair,open_date,close_date,open_rate,close_rate,amount,profit,profit_pct,exit_reason,duration")
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;

        // Data
        for trade in trades {
            writeln!(file, "{},{},{},{},{},{},{},{},{},{}",
                trade.pair,
                trade.open_date.format("%Y-%m-%d %H:%M:%S"),
                trade.close_date.format("%Y-%m-%d %H:%M:%S"),
                trade.open_rate,
                trade.close_rate,
                trade.amount,
                trade.profit,
                trade.profit_pct,
                trade.exit_reason,
                trade.duration
            ).map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }

        Ok(())
    }

    /// Export daily profit as CSV
    fn export_daily_csv(daily: &[DailyProfit], filepath: &Path) -> Result<()> {
        let mut file = File::create(filepath)
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to create file: {}", e)))?;

        // Header
        writeln!(file, "date,profit,profit_pct,trades")
            .map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;

        // Data
        for day in daily {
            writeln!(file, "{},{},{},{}",
                day.date,
                day.profit,
                day.profit_pct,
                day.trades
            ).map_err(|e| ZuoyouError::Configuration(format!("CSV write error: {}", e)))?;
        }

        Ok(())
    }
}
