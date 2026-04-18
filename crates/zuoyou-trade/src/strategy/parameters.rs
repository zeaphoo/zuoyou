use rust_decimal::Decimal;

/// Hyperopt parameter types
pub trait HyperoptParameter: Send + Sync {
    fn name(&self) -> &str;
    fn space(&self) -> &str;
}

/// Integer parameter
pub struct IntParameter {
    pub name: String,
    pub low: i64,
    pub high: i64,
    pub default: i64,
}

impl HyperoptParameter for IntParameter {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn space(&self) -> &str {
        "buy"
    }
}

/// Float parameter
pub struct FloatParameter {
    pub name: String,
    pub low: Decimal,
    pub high: Decimal,
    pub default: Decimal,
}

impl HyperoptParameter for FloatParameter {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn space(&self) -> &str {
        "buy"
    }
}

/// Categorical parameter
pub struct CategoricalParameter {
    pub name: String,
    pub options: Vec<String>,
    pub default: String,
}

impl HyperoptParameter for CategoricalParameter {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn space(&self) -> &str {
        "buy"
    }
}
