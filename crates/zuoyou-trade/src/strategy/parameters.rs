/// Hyperopt-optimizable strategy parameters
/// 
/// Mirrors Freqtrade's IHyperStrategy parameters:
/// IntParameter, RealParameter, DecimalParameter, CategoricalParameter, BooleanParameter
/// 
/// Usage:
/// ```
/// // In a strategy implementation:
/// // buy_rsi = IntParameter::new("buy_rsi", 20, 80, 30, "buy")
/// // stoploss = DecimalParameter::new("stoploss", -0.35, -0.02, 3, -0.10, "stoploss")
/// ```

use rust_decimal::Decimal;
use crate::optimize::hyperopt::{HyperoptParam, HyperoptSpace, ParamType};

/// Base trait for hyperopt-optimizable parameters
/// Mirrors Freqtrade's BaseParameter
pub trait IStrategyParameter: Send + Sync {
    /// Parameter name
    fn name(&self) -> &str;

    /// Parameter space (buy, sell, roi, stoploss, trailing, trades, protection)
    fn space(&self) -> HyperoptSpace;

    /// Whether to include in hyperopt optimization
    fn optimize(&self) -> bool;

    /// Whether to load value from saved params
    fn load(&self) -> bool;

    /// Get the current value as a generic value
    fn value(&self) -> serde_json::Value;

    /// Set the current value
    fn set_value(&mut self, value: serde_json::Value);

    /// Convert to HyperoptParam for the optimizer
    fn to_hyperopt_param(&self) -> HyperoptParam;
}

/// Integer parameter - mirrors Freqtrade's IntParameter
/// 
/// Usage:
/// ```
/// use zuoyou_trade::strategy::parameters::IntParameter;
///
/// let param = IntParameter::new("buy_rsi", 20, 80, 30);
/// assert_eq!(param.default, 30);
/// let param = IntParameter::with_space("buy_rsi", 20, 80, 30, "buy");
/// assert_eq!(param.name, "buy_rsi");
/// ```
pub struct IntParameter {
    pub name: String,
    pub low: i64,
    pub high: i64,
    pub default: i64,
    pub current_value: i64,
    pub space: HyperoptSpace,
    pub optimize: bool,
    pub load: bool,
}

impl IntParameter {
    pub fn new(name: &str, low: i64, high: i64, default: i64) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            default,
            current_value: default,
            space: HyperoptSpace::Buy,
            optimize: true,
            load: true,
        }
    }

    pub fn with_space(name: &str, low: i64, high: i64, default: i64, space: &str) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            default,
            current_value: default,
            space: string_to_space(space),
            optimize: true,
            load: true,
        }
    }

    pub fn no_optimize(mut self) -> Self {
        self.optimize = false;
        self
    }

    pub fn no_load(mut self) -> Self {
        self.load = false;
        self
    }
}

impl IStrategyParameter for IntParameter {
    fn name(&self) -> &str {
        &self.name
    }

    fn space(&self) -> HyperoptSpace {
        self.space.clone()
    }

    fn optimize(&self) -> bool {
        self.optimize
    }

    fn load(&self) -> bool {
        self.load
    }

    fn value(&self) -> serde_json::Value {
        serde_json::Value::Number(self.current_value.into())
    }

    fn set_value(&mut self, value: serde_json::Value) {
        if let Some(v) = value.as_i64() {
            self.current_value = v.clamp(self.low, self.high);
        }
    }

    fn to_hyperopt_param(&self) -> HyperoptParam {
        HyperoptParam {
            name: self.name.clone(),
            space: self.space.clone(),
            param_type: ParamType::Int {
                min: self.low,
                max: self.high,
                default: Some(self.default),
            },
            optimize: self.optimize,
            load: self.load,
        }
    }
}

/// Decimal parameter - mirrors Freqtrade's DecimalParameter
/// 
/// Usage:
/// ```
/// use zuoyou_trade::strategy::parameters::DecimalParameter;
///
/// let param = DecimalParameter::new("stoploss", -0.35, -0.02, 3, -0.10);
/// assert_eq!(param.decimals, 3);
/// ```
pub struct DecimalParameter {
    pub name: String,
    pub low: f64,
    pub high: f64,
    pub decimals: u32,
    pub default: f64,
    pub current_value: f64,
    pub space: HyperoptSpace,
    pub optimize: bool,
    pub load: bool,
}

impl DecimalParameter {
    pub fn new(name: &str, low: f64, high: f64, decimals: u32, default: f64) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            decimals,
            default,
            current_value: round_to_decimals(default, decimals),
            space: HyperoptSpace::Buy,
            optimize: true,
            load: true,
        }
    }

    pub fn with_space(name: &str, low: f64, high: f64, decimals: u32, default: f64, space: &str) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            decimals,
            default,
            current_value: round_to_decimals(default, decimals),
            space: string_to_space(space),
            optimize: true,
            load: true,
        }
    }

    pub fn no_optimize(mut self) -> Self {
        self.optimize = false;
        self
    }
}

impl IStrategyParameter for DecimalParameter {
    fn name(&self) -> &str {
        &self.name
    }

    fn space(&self) -> HyperoptSpace {
        self.space.clone()
    }

    fn optimize(&self) -> bool {
        self.optimize
    }

    fn load(&self) -> bool {
        self.load
    }

    fn value(&self) -> serde_json::Value {
        serde_json::Number::from_f64(self.current_value)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null)
    }

    fn set_value(&mut self, value: serde_json::Value) {
        if let Some(v) = value.as_f64() {
            self.current_value = round_to_decimals(v.clamp(self.low, self.high), self.decimals);
        }
    }

    fn to_hyperopt_param(&self) -> HyperoptParam {
        HyperoptParam {
            name: self.name.clone(),
            space: self.space.clone(),
            param_type: ParamType::Decimal {
                min: self.low,
                max: self.high,
                decimals: self.decimals,
                default: Some(self.default),
            },
            optimize: self.optimize,
            load: self.load,
        }
    }
}

/// Real (float) parameter - mirrors Freqtrade's RealParameter
pub struct RealParameter {
    pub name: String,
    pub low: f64,
    pub high: f64,
    pub default: f64,
    pub current_value: f64,
    pub space: HyperoptSpace,
    pub optimize: bool,
    pub load: bool,
}

impl RealParameter {
    pub fn new(name: &str, low: f64, high: f64, default: f64) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            default,
            current_value: default,
            space: HyperoptSpace::Buy,
            optimize: true,
            load: true,
        }
    }

    pub fn with_space(name: &str, low: f64, high: f64, default: f64, space: &str) -> Self {
        Self {
            name: name.to_string(),
            low,
            high,
            default,
            current_value: default,
            space: string_to_space(space),
            optimize: true,
            load: true,
        }
    }
}

impl IStrategyParameter for RealParameter {
    fn name(&self) -> &str {
        &self.name
    }

    fn space(&self) -> HyperoptSpace {
        self.space.clone()
    }

    fn optimize(&self) -> bool {
        self.optimize
    }

    fn load(&self) -> bool {
        self.load
    }

    fn value(&self) -> serde_json::Value {
        serde_json::Number::from_f64(self.current_value)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null)
    }

    fn set_value(&mut self, value: serde_json::Value) {
        if let Some(v) = value.as_f64() {
            self.current_value = v.clamp(self.low, self.high);
        }
    }

    fn to_hyperopt_param(&self) -> HyperoptParam {
        HyperoptParam {
            name: self.name.clone(),
            space: self.space.clone(),
            param_type: ParamType::Float {
                min: self.low,
                max: self.high,
                default: Some(self.default),
            },
            optimize: self.optimize,
            load: self.load,
        }
    }
}

/// Categorical parameter - mirrors Freqtrade's CategoricalParameter
/// 
/// Usage:
/// ```
/// use zuoyou_trade::strategy::parameters::CategoricalParameter;
///
/// let param = CategoricalParameter::new("buy_strategy", vec!["ema", "sma", "rsi"], "ema");
/// assert_eq!(param.categories.len(), 3);
/// ```
pub struct CategoricalParameter {
    pub name: String,
    pub categories: Vec<String>,
    pub default: String,
    pub current_value: String,
    pub space: HyperoptSpace,
    pub optimize: bool,
    pub load: bool,
}

impl CategoricalParameter {
    pub fn new(name: &str, categories: Vec<&str>, default: &str) -> Self {
        Self {
            name: name.to_string(),
            categories: categories.iter().map(|s| s.to_string()).collect(),
            default: default.to_string(),
            current_value: default.to_string(),
            space: HyperoptSpace::Buy,
            optimize: true,
            load: true,
        }
    }

    pub fn with_space(name: &str, categories: Vec<&str>, default: &str, space: &str) -> Self {
        Self {
            name: name.to_string(),
            categories: categories.iter().map(|s| s.to_string()).collect(),
            default: default.to_string(),
            current_value: default.to_string(),
            space: string_to_space(space),
            optimize: true,
            load: true,
        }
    }
}

impl IStrategyParameter for CategoricalParameter {
    fn name(&self) -> &str {
        &self.name
    }

    fn space(&self) -> HyperoptSpace {
        self.space.clone()
    }

    fn optimize(&self) -> bool {
        self.optimize
    }

    fn load(&self) -> bool {
        self.load
    }

    fn value(&self) -> serde_json::Value {
        serde_json::Value::String(self.current_value.clone())
    }

    fn set_value(&mut self, value: serde_json::Value) {
        if let Some(v) = value.as_str() {
            if self.categories.contains(&v.to_string()) {
                self.current_value = v.to_string();
            }
        }
    }

    fn to_hyperopt_param(&self) -> HyperoptParam {
        HyperoptParam {
            name: self.name.clone(),
            space: self.space.clone(),
            param_type: ParamType::Categorical {
                choices: self.categories.clone(),
                default: Some(self.default.clone()),
            },
            optimize: self.optimize,
            load: self.load,
        }
    }
}

/// Boolean parameter - mirrors Freqtrade's BooleanParameter
/// Shortcut for CategoricalParameter([True, False])
pub struct BooleanParameter {
    pub name: String,
    pub default: bool,
    pub current_value: bool,
    pub space: HyperoptSpace,
    pub optimize: bool,
    pub load: bool,
}

impl BooleanParameter {
    pub fn new(name: &str, default: bool) -> Self {
        Self {
            name: name.to_string(),
            default,
            current_value: default,
            space: HyperoptSpace::Buy,
            optimize: true,
            load: true,
        }
    }

    pub fn with_space(name: &str, default: bool, space: &str) -> Self {
        Self {
            name: name.to_string(),
            default,
            current_value: default,
            space: string_to_space(space),
            optimize: true,
            load: true,
        }
    }
}

impl IStrategyParameter for BooleanParameter {
    fn name(&self) -> &str {
        &self.name
    }

    fn space(&self) -> HyperoptSpace {
        self.space.clone()
    }

    fn optimize(&self) -> bool {
        self.optimize
    }

    fn load(&self) -> bool {
        self.load
    }

    fn value(&self) -> serde_json::Value {
        serde_json::Value::Bool(self.current_value)
    }

    fn set_value(&mut self, value: serde_json::Value) {
        if let Some(v) = value.as_bool() {
            self.current_value = v;
        }
    }

    fn to_hyperopt_param(&self) -> HyperoptParam {
        HyperoptParam {
            name: self.name.clone(),
            space: self.space.clone(),
            param_type: ParamType::Bool {
                default: Some(self.default),
            },
            optimize: self.optimize,
            load: self.load,
        }
    }
}

// ============================================================================
// Helper functions
// ============================================================================

/// Convert string to HyperoptSpace
fn string_to_space(space: &str) -> HyperoptSpace {
    match space.to_lowercase().as_str() {
        "buy" | "enter" => HyperoptSpace::Buy,
        "sell" | "exit" => HyperoptSpace::Sell,
        "roi" => HyperoptSpace::Roi,
        "stoploss" => HyperoptSpace::Stoploss,
        "trailing" => HyperoptSpace::Trailing,
        "trades" => HyperoptSpace::Trades,
        "protection" => HyperoptSpace::Protection,
        _ => HyperoptSpace::Buy,
    }
}

/// Round a value to specified decimal places
fn round_to_decimals(value: f64, decimals: u32) -> f64 {
    let multiplier = 10f64.powi(decimals as i32);
    (value * multiplier).round() / multiplier
}

/// Parameter collection for a strategy
/// Collects all hyperopt-optimizable parameters
pub struct StrategyParameters {
    params: Vec<Box<dyn IStrategyParameter>>,
}

impl Default for StrategyParameters {
    fn default() -> Self {
        Self::new()
    }
}

impl StrategyParameters {
    pub fn new() -> Self {
        Self { params: Vec::new() }
    }

    /// Add a parameter
    pub fn add<T: IStrategyParameter + 'static>(&mut self, param: T) {
        self.params.push(Box::new(param));
    }

    /// Get all parameters as HyperoptParams
    pub fn to_hyperopt_params(&self) -> Vec<HyperoptParam> {
        self.params.iter().map(|p| p.to_hyperopt_param()).collect()
    }

    /// Get parameters by space
    pub fn get_by_space(&self, space: &HyperoptSpace) -> Vec<&dyn IStrategyParameter> {
        self.params.iter()
            .filter(|p| &p.space() == space)
            .map(|p| p.as_ref())
            .collect()
    }

    /// Get parameter by name
    pub fn get_by_name(&self, name: &str) -> Option<&dyn IStrategyParameter> {
        self.params.iter()
            .find(|p| p.name() == name)
            .map(|p| p.as_ref())
    }


    /// Get all optimizable parameters
    pub fn get_optimizable(&self) -> Vec<&dyn IStrategyParameter> {
        self.params.iter()
            .filter(|p| p.optimize())
            .map(|p| p.as_ref())
            .collect()
    }

    /// Get parameter count
    pub fn len(&self) -> usize {
        self.params.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }

    /// Apply values from a params dict (from hyperopt sampler)
    pub fn apply_values(&mut self, values: &std::collections::HashMap<String, serde_json::Value>) {
        for param in self.params.iter_mut() {
            if let Some(value) = values.get(param.name()) {
                param.set_value(value.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int_parameter() {
        let mut param = IntParameter::new("buy_rsi", 20, 80, 30);
        assert_eq!(param.current_value, 30);
        assert_eq!(param.name(), "buy_rsi");
        assert_eq!(param.space(), HyperoptSpace::Buy);
        assert!(param.optimize());

        param.set_value(serde_json::json!(50));
        assert_eq!(param.current_value, 50);

        // Clamp to range
        param.set_value(serde_json::json!(100));
        assert_eq!(param.current_value, 80);
    }

    #[test]
    fn test_decimal_parameter() {
        let mut param = DecimalParameter::new("stoploss", -0.35, -0.02, 3, -0.10);
        assert_eq!(param.current_value, -0.10);
        assert_eq!(param.space(), HyperoptSpace::Buy);

        param.set_value(serde_json::json!(-0.25));
        assert_eq!(param.current_value, -0.25);

        // Clamp to range
        param.set_value(serde_json::json!(-0.50));
        assert_eq!(param.current_value, -0.35);
    }

    #[test]
    fn test_categorical_parameter() {
        let mut param = CategoricalParameter::new("strategy", vec!["ema", "sma", "rsi"], "ema");
        assert_eq!(param.current_value, "ema");

        param.set_value(serde_json::json!("sma"));
        assert_eq!(param.current_value, "sma");

        // Invalid value is ignored
        param.set_value(serde_json::json!("invalid"));
        assert_eq!(param.current_value, "sma");
    }

    #[test]
    fn test_boolean_parameter() {
        let mut param = BooleanParameter::new("use_trailing", true);
        assert_eq!(param.current_value, true);

        param.set_value(serde_json::json!(false));
        assert_eq!(param.current_value, false);
    }

    #[test]
    fn test_strategy_parameters() {
        let mut params = StrategyParameters::new();
        params.add(IntParameter::new("buy_rsi", 20, 80, 30));
        params.add(DecimalParameter::new("stoploss", -0.35, -0.02, 3, -0.10));

        assert_eq!(params.len(), 2);
        assert!(!params.is_empty());

        let hyperopt_params = params.to_hyperopt_params();
        assert_eq!(hyperopt_params.len(), 2);

        let mut values = std::collections::HashMap::new();
        values.insert("buy_rsi".to_string(), serde_json::json!(50));
        values.insert("stoploss".to_string(), serde_json::json!(-0.20));

        params.apply_values(&values);

        let buy_rsi = params.get_by_name("buy_rsi").unwrap();
        assert_eq!(buy_rsi.value(), serde_json::json!(50));
    }

    #[test]
    fn test_round_to_decimals() {
        assert_eq!(round_to_decimals(0.123456, 3), 0.123);
        assert_eq!(round_to_decimals(-0.3512, 3), -0.351);
        assert_eq!(round_to_decimals(1.0, 2), 1.0);
    }

    #[test]
    fn test_string_to_space() {
        assert_eq!(string_to_space("buy"), HyperoptSpace::Buy);
        assert_eq!(string_to_space("enter"), HyperoptSpace::Buy);
        assert_eq!(string_to_space("sell"), HyperoptSpace::Sell);
        assert_eq!(string_to_space("exit"), HyperoptSpace::Sell);
        assert_eq!(string_to_space("roi"), HyperoptSpace::Roi);
        assert_eq!(string_to_space("stoploss"), HyperoptSpace::Stoploss);
        assert_eq!(string_to_space("trailing"), HyperoptSpace::Trailing);
        assert_eq!(string_to_space("trades"), HyperoptSpace::Trades);
        assert_eq!(string_to_space("protection"), HyperoptSpace::Protection);
    }
}
