pub mod types;
pub mod builder;
pub mod validation;
pub mod env;
pub mod schema;
pub mod timerange;
pub mod advanced_config;
pub mod types_extended;

pub use types::{
    Config, ExchangeConfig, ApiServerConfig, InternalsConfig, PairListConfig,
    ProtectionConfig, TelegramConfig, PricingConfig, OrderTypesConfig, TimeInForceConfig,
    EdgeConfig, OrderflowConfig, FreqAIConfig, ExternalMessageConsumerConfig,
};
pub use builder::ConfigBuilder;
pub use validation::{validate_config, validate_config_consistency};
pub use env::EnvLoader;
pub use schema::{ConfigValidator, ConfigResolver, StrategyResolver, ExchangeResolver};
pub use timerange::TimeRange;
pub use advanced_config::{
    ConfigMigration,
    SecretsManager,
    SanitizedConfig,
    RunMode,
    ConfigDiff,
    ConfigDiffResult,
    ConfigChange,
    AdvancedExchangeConfig,
    sanitize_config_json,
};
pub use types_extended::{
    validate_config_consistency as validate_config_consistency_extended,
    apply_config_defaults,
    is_dry_run,
    get_effective_stake,
    get_entry_order_type,
    get_exit_order_type,
    get_emergency_exit_order_type,
    get_entry_time_in_force,
    get_exit_time_in_force,
};
