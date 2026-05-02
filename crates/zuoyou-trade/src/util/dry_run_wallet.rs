/// Dry-run wallet utilities - mirrors Freqtrade's dry_run_wallet
use rust_decimal::Decimal;

/// Initial dry-run wallet balance
pub const DRY_RUN_WALLET: f64 = 1000.0;

/// Get default dry-run wallet balance
pub fn get_dry_run_wallet() -> Decimal {
    Decimal::try_from(DRY_RUN_WALLET).unwrap_or(Decimal::from(1000))
}

/// Get dry-run wallet balance from config or default
pub fn get_dry_run_wallet_config(config_balance: Option<f64>) -> Decimal {
    config_balance
        .and_then(|b| Decimal::try_from(b).ok())
        .unwrap_or_else(get_dry_run_wallet)
}
