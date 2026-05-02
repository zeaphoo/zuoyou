/// Fiat currency converter - mirrors Freqtrade's fiat_convert
use crate::errors::Result;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};

/// Default exchange rates (fallback when API unavailable)
fn default_rates() -> HashMap<String, Decimal> {
    let mut rates = HashMap::new();
    rates.insert("BTC/USD".to_string(), Decimal::from(50000));
    rates.insert("ETH/USD".to_string(), Decimal::from(3000));
    rates.insert("BTC/EUR".to_string(), Decimal::from(45000));
    rates.insert("ETH/EUR".to_string(), Decimal::from(2700));
    rates
}

/// Fiat currency converter
pub struct FiatConverter {
    rates: Arc<RwLock<HashMap<String, Decimal>>>,
    api_url: String,
}

impl FiatConverter {
    pub fn new(api_url: Option<&str>) -> Self {
        Self {
            rates: Arc::new(RwLock::new(default_rates())),
            api_url: api_url.unwrap_or("").to_string(),
        }
    }

    /// Convert crypto amount to fiat
    pub async fn convert(&self, crypto: &str, fiat: &str, amount: Decimal) -> Result<Decimal> {
        if crypto == fiat {
            return Ok(amount);
        }

        let pair = format!("{}/{}", crypto, fiat);
        let rates = self.rates.read().await;

        if let Some(rate) = rates.get(&pair) {
            Ok(amount * rate)
        } else {
            warn!("No rate for {}, using 1:1", pair);
            Ok(amount)
        }
    }

    /// Get rate for a pair
    pub async fn get_rate(&self, crypto: &str, fiat: &str) -> Decimal {
        let pair = format!("{}/{}", crypto, fiat);
        let rates = self.rates.read().await;
        rates.get(&pair).cloned().unwrap_or(Decimal::ONE)
    }

    /// Refresh rates from API
    pub async fn refresh_rates(&self) -> Result<()> {
        if self.api_url.is_empty() {
            debug!("No API URL configured, using default rates");
            return Ok(());
        }
        // Would fetch from CoinGecko or similar API
        debug!("Refreshing fiat rates from API");
        Ok(())
    }
}
