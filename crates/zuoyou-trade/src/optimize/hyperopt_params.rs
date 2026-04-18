/// Advanced Hyperopt parameter system
/// Provides comprehensive parameter definition and sampling for strategy optimization
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tracing::debug;

/// Parameter distribution types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Distribution {
    /// Uniform distribution
    Uniform,
    /// Normal (Gaussian) distribution
    Normal {
        mean: f64,
        std_dev: f64,
    },
    /// Log-uniform distribution
    LogUniform,
}

impl Default for Distribution {
    fn default() -> Self {
        Distribution::Uniform
    }
}

/// Space type for parameter
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpaceType {
    /// Buy signal parameters
    Buy,
    /// Sell signal parameters
    Sell,
    /// Risk management parameters
    Risk,
    /// Protection parameters
    Protection,
    /// All spaces
    All,
}

impl Default for SpaceType {
    fn default() -> Self {
        SpaceType::All
    }
}

/// Hyperopt parameter definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperoptParameter {
    /// Parameter name
    pub name: String,
    /// Parameter type
    pub param_type: ParameterType,
    /// Search space
    pub space: SpaceType,
    /// Distribution type
    pub distribution: Distribution,
    /// Whether this parameter is loaded from strategy
    pub load_from_strategy: bool,
    /// Parameter description
    pub description: Option<String>,
}

/// Parameter type with range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParameterType {
    /// Integer parameter with range [min, max]
    Int {
        min: i64,
        max: i64,
        default: Option<i64>,
    },
    /// Float parameter with range [min, max]
    Float {
        min: f64,
        max: f64,
        default: Option<f64>,
    },
    /// Categorical parameter with discrete choices
    Categorical {
        choices: Vec<String>,
        default: Option<String>,
    },
    /// Boolean parameter
    Boolean {
        default: Option<bool>,
    },
}

/// Parameter space builder
pub struct HyperoptSpace {
    parameters: Vec<HyperoptParameter>,
}

impl Default for HyperoptSpace {
    fn default() -> Self {
        Self::new()
    }
}

impl HyperoptSpace {
    /// Create new parameter space
    pub fn new() -> Self {
        Self {
            parameters: Vec::new(),
        }
    }

    /// Add integer parameter
    pub fn add_int(
        &mut self,
        name: &str,
        min: i64,
        max: i64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Int {
                min,
                max,
                default: None,
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add integer parameter with default
    pub fn add_int_with_default(
        &mut self,
        name: &str,
        min: i64,
        max: i64,
        default: i64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Int {
                min,
                max,
                default: Some(default),
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add float parameter
    pub fn add_float(
        &mut self,
        name: &str,
        min: f64,
        max: f64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Float {
                min,
                max,
                default: None,
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add float parameter with default
    pub fn add_float_with_default(
        &mut self,
        name: &str,
        min: f64,
        max: f64,
        default: f64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Float {
                min,
                max,
                default: Some(default),
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add categorical parameter
    pub fn add_categorical(
        &mut self,
        name: &str,
        choices: Vec<&str>,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Categorical {
                choices: choices.into_iter().map(|s| s.to_string()).collect(),
                default: None,
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add boolean parameter
    pub fn add_boolean(
        &mut self,
        name: &str,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Boolean {
                default: None,
            },
            space,
            distribution: Distribution::Uniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add parameter with normal distribution
    pub fn add_float_normal(
        &mut self,
        name: &str,
        min: f64,
        max: f64,
        mean: f64,
        std_dev: f64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Float {
                min,
                max,
                default: None,
            },
            space,
            distribution: Distribution::Normal { mean, std_dev },
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Add parameter with log-uniform distribution
    pub fn add_float_loguniform(
        &mut self,
        name: &str,
        min: f64,
        max: f64,
        space: SpaceType,
    ) -> &mut Self {
        self.parameters.push(HyperoptParameter {
            name: name.to_string(),
            param_type: ParameterType::Float {
                min,
                max,
                default: None,
            },
            space,
            distribution: Distribution::LogUniform,
            load_from_strategy: false,
            description: None,
        });
        self
    }

    /// Get all parameters
    pub fn get_parameters(&self) -> &[HyperoptParameter] {
        &self.parameters
    }

    /// Get parameters by space
    pub fn get_parameters_by_space(&self, space: &SpaceType) -> Vec<&HyperoptParameter> {
        self.parameters
            .iter()
            .filter(|p| match space {
                SpaceType::All => true,
                _ => &p.space == space,
            })
            .collect()
    }

    /// Get parameter count
    pub fn len(&self) -> usize {
        self.parameters.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty()
    }

    /// Build parameter space
    pub fn build(self) -> Vec<HyperoptParameter> {
        self.parameters
    }
}

/// Sampled parameter values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampledParameters {
    pub values: HashMap<String, serde_json::Value>,
    pub epoch: usize,
    pub is_random: bool,
}

impl SampledParameters {
    /// Get integer value
    pub fn get_int(&self, name: &str) -> Option<i64> {
        self.values.get(name).and_then(|v| v.as_i64())
    }

    /// Get float value
    pub fn get_float(&self, name: &str) -> Option<f64> {
        self.values.get(name).and_then(|v| v.as_f64())
    }

    /// Get string value
    pub fn get_string(&self, name: &str) -> Option<String> {
        self.values.get(name).and_then(|v| v.as_str()).map(|s| s.to_string())
    }

    /// Get boolean value
    pub fn get_bool(&self, name: &str) -> Option<bool> {
        self.values.get(name).and_then(|v| v.as_bool())
    }
}

/// Parameter sampler
pub struct ParameterSampler {
    parameters: Vec<HyperoptParameter>,
    seed: u64,
}

impl ParameterSampler {
    /// Create new sampler
    pub fn new(parameters: Vec<HyperoptParameter>, seed: Option<u64>) -> Self {
        Self {
            parameters,
            seed: seed.unwrap_or(42),
        }
    }

    /// Sample parameters for given epoch
    pub fn sample(&self, epoch: usize) -> SampledParameters {
        let mut values = HashMap::new();

        for param in &self.parameters {
            let value = self.sample_parameter(param, epoch);
            values.insert(param.name.clone(), value);
        }

        SampledParameters {
            values,
            epoch,
            is_random: true,
        }
    }

    /// Sample single parameter
    fn sample_parameter(&self, param: &HyperoptParameter, epoch: usize) -> serde_json::Value {
        let seed = self.generate_seed(epoch, &param.name);

        match &param.param_type {
            ParameterType::Int { min, max, default: _ } => {
                let range_size = (max - min + 1) as u64;
                let offset = seed % range_size;
                let value = min + offset as i64;
                serde_json::Value::Number(value.into())
            }
            ParameterType::Float { min, max, default: _ } => {
                let normalized = self.normalize_seed(seed);
                let value = match &param.distribution {
                    Distribution::Uniform => min + normalized * (max - min),
                    Distribution::Normal { mean, std_dev } => {
                        // Box-Muller transform for normal distribution
                        let u1 = normalized;
                        let u2 = self.normalize_seed(seed.wrapping_mul(6364136223846793005).wrapping_add(1));
                        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
                        let value = mean + z * std_dev;
                        value.clamp(*min, *max)
                    }
                    Distribution::LogUniform => {
                        let log_min = min.ln();
                        let log_max = max.ln();
                        let log_value = log_min + normalized * (log_max - log_min);
                        log_value.exp()
                    }
                };
                serde_json::Number::from_f64(value).map(serde_json::Value::Number).unwrap()
            }
            ParameterType::Categorical { choices, default: _ } => {
                let idx = (seed % choices.len() as u64) as usize;
                serde_json::Value::String(choices[idx].clone())
            }
            ParameterType::Boolean { default: _ } => {
                let value = seed % 2 == 0;
                serde_json::Value::Bool(value)
            }
        }
    }

    /// Generate seed for parameter
    fn generate_seed(&self, epoch: usize, param_name: &str) -> u64 {
        // Simple hash of epoch and parameter name
        let mut seed = self.seed.wrapping_add(epoch as u64);
        for byte in param_name.bytes() {
            seed = seed.wrapping_mul(31).wrapping_add(byte as u64);
        }
        seed.wrapping_mul(6364136223846793005).wrapping_add(1)
    }

    /// Normalize seed to [0, 1]
    fn normalize_seed(&self, seed: u64) -> f64 {
        (seed % 100000) as f64 / 100000.0
    }

    /// Get parameter count
    pub fn len(&self) -> usize {
        self.parameters.len()
    }
}

/// Parameter constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterConstraint {
    /// Constraint name
    pub name: String,
    /// Constraint expression (simple format)
    pub expression: String,
    /// Whether constraint is mandatory
    pub mandatory: bool,
}

impl ParameterConstraint {
    /// Create new constraint
    pub fn new(name: &str, expression: &str, mandatory: bool) -> Self {
        Self {
            name: name.to_string(),
            expression: expression.to_string(),
            mandatory,
        }
    }

    /// Validate parameters against constraint
    pub fn validate(&self, _params: &SampledParameters) -> bool {
        // Simple constraint validation
        // In production, this would parse and evaluate the expression
        debug!("Validating constraint: {} = {}", self.name, self.expression);
        true
    }
}

/// Parameter validation result
#[derive(Debug, Clone)]
pub struct ParameterValidation {
    pub is_valid: bool,
    pub violations: Vec<String>,
}

impl ParameterValidation {
    pub fn new() -> Self {
        Self {
            is_valid: true,
            violations: Vec::new(),
        }
    }

    pub fn add_violation(&mut self, violation: String) {
        self.is_valid = false;
        self.violations.push(violation);
    }
}
