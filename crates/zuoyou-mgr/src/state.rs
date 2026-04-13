use std::sync::Arc;

use sqlx::SqlitePool;

use crate::freqtrade::FreqtradeLauncher;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub freqtrade: Arc<FreqtradeLauncher>,
}
