use thiserror::Error;

/// OperationalException - Base class for operational exceptions
#[derive(Error, Debug)]
#[error("Operational error: {0}")]
pub struct OperationalError(pub String);

/// ConfigurationError - Error in configuration
#[derive(Error, Debug)]
#[error("Configuration error: {0}")]
pub struct ConfigurationError(pub String);

/// DependencyException - Dependency error (e.g., exchange not available)
#[derive(Error, Debug)]
#[error("Dependency error: {0}")]
pub struct DependencyException(pub String);

/// InvalidOrderException - Invalid order parameters
#[derive(Error, Debug)]
#[error("Invalid order: {0}")]
pub struct InvalidOrderException(pub String);

/// PricingError - Error in pricing
#[derive(Error, Debug)]
#[error("Pricing error: {0}")]
pub struct PricingError(pub String);

/// ExchangeError - Error from exchange
#[derive(Error, Debug)]
#[error("Exchange error: {0}")]
pub struct ExchangeError(pub String);

/// StrategyError - Error in strategy
#[derive(Error, Debug)]
#[error("Strategy error: {0}")]
pub struct StrategyError(pub String);

#[derive(Error, Debug)]
pub enum ZuoyouError {
    #[error("Exchange error: {0}")]
    Exchange(String),

    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("RPC error: {0}")]
    RPC(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Insufficient funds: {0}")]
    InsufficientFunds(String),

    #[error("Invalid order: {0}")]
    InvalidOrder(String),

    #[error("Pricing error: {0}")]
    PricingError(String),

    #[error("Dependency error: {0}")]
    Dependency(String),

    #[error("Strategy error: {0}")]
    Strategy(String),

    #[error("Backtest error: {0}")]
    Backtest(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Data parse error: {0}")]
    DataParse(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Timeout error: {0}")]
    Timeout(String),

    #[error("Duplicate error: {0}")]
    Duplicate(String),

    #[error("Argument error: {0}")]
    Argument(String),

    #[error("Hyperopt error: {0}")]
    Hyperopt(String),

    #[error("FreqAI error: {0}")]
    FreqAI(String),

    #[error("Trading bot error: {0}")]
    TradingBot(String),

    #[error("Data error: {0}")]
    Data(String),

    #[error("Notification error: {0}")]
    Notification(String),
}

pub type Result<T> = std::result::Result<T, ZuoyouError>;

impl From<&str> for ZuoyouError {
    fn from(s: &str) -> Self {
        ZuoyouError::Internal(s.to_string())
    }
}

impl From<String> for ZuoyouError {
    fn from(s: String) -> Self {
        ZuoyouError::Internal(s)
    }
}

impl From<Box<dyn std::error::Error>> for ZuoyouError {
    fn from(e: Box<dyn std::error::Error>) -> Self {
        ZuoyouError::Internal(e.to_string())
    }
}

impl From<tokio::task::JoinError> for ZuoyouError {
    fn from(e: tokio::task::JoinError) -> Self {
        ZuoyouError::Internal(e.to_string())
    }
}
