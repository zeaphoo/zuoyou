/// Strategy helper functions

/// Calculate SMA (Simple Moving Average)
pub fn calculate_sma(data: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(data.len());
    
    for i in 0..data.len() {
        if i < period - 1 {
            result.push(0.0);
        } else {
            let sum: f64 = data[i - period + 1..=i].iter().sum();
            result.push(sum / period as f64);
        }
    }
    
    result
}

/// Calculate EMA (Exponential Moving Average)
pub fn calculate_ema(data: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(data.len());
    let multiplier = 2.0 / (period as f64 + 1.0);
    
    for (i, &value) in data.iter().enumerate() {
        if i == 0 {
            result.push(value);
        } else {
            let ema = (value - result[i - 1]) * multiplier + result[i - 1];
            result.push(ema);
        }
    }
    
    result
}

/// Calculate RSI (Relative Strength Index)
pub fn calculate_rsi(data: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(data.len());
    let mut avg_gain = 0.0;
    let mut avg_loss = 0.0;
    
    for i in 0..data.len() {
        if i == 0 {
            result.push(50.0);
            continue;
        }
        
        let change = data[i] - data[i - 1];
        let gain = if change > 0.0 { change } else { 0.0 };
        let loss = if change < 0.0 { -change } else { 0.0 };
        
        if i < period {
            avg_gain += gain;
            avg_loss += loss;
            result.push(50.0);
        } else if i == period {
            avg_gain /= period as f64;
            avg_loss /= period as f64;
            let rs = if avg_loss == 0.0 { 100.0 } else { avg_gain / avg_loss };
            result.push(100.0 - (100.0 / (1.0 + rs)));
        } else {
            avg_gain = (avg_gain * (period as f64 - 1.0) + gain) / period as f64;
            avg_loss = (avg_loss * (period as f64 - 1.0) + loss) / period as f64;
            let rs = if avg_loss == 0.0 { 100.0 } else { avg_gain / avg_loss };
            result.push(100.0 - (100.0 / (1.0 + rs)));
        }
    }
    
    result
}

/// Calculate MACD (Moving Average Convergence Divergence)
pub fn calculate_macd(data: &[f64], fast: usize, slow: usize, signal: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let ema_fast = calculate_ema(data, fast);
    let ema_slow = calculate_ema(data, slow);
    
    let mut macd_line = Vec::with_capacity(data.len());
    for i in 0..data.len() {
        macd_line.push(ema_fast[i] - ema_slow[i]);
    }
    
    // Calculate signal line (EMA of MACD)
    let signal_line = calculate_ema(&macd_line, signal);
    
    // Calculate histogram
    let mut histogram = Vec::with_capacity(data.len());
    for i in 0..data.len() {
        histogram.push(macd_line[i] - signal_line[i]);
    }
    
    (macd_line, signal_line, histogram)
}

/// Calculate Bollinger Bands
pub fn calculate_bollinger_bands(data: &[f64], period: usize, std_dev: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let sma = calculate_sma(data, period);
    
    let mut upper_band = Vec::with_capacity(data.len());
    let mut lower_band = Vec::with_capacity(data.len());
    
    for i in 0..data.len() {
        if i < period - 1 {
            upper_band.push(0.0);
            lower_band.push(0.0);
        } else {
            let slice = &data[i - period + 1..=i];
            let mean = sma[i];
            let variance: f64 = slice.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / period as f64;
            let std = variance.sqrt();
            
            upper_band.push(mean + std_dev * std);
            lower_band.push(mean - std_dev * std);
        }
    }
    
    (upper_band, sma, lower_band)
}

/// Calculate ATR (Average True Range)
pub fn calculate_atr(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::with_capacity(high.len());
    let mut atr = 0.0;
    
    for i in 0..high.len() {
        let tr = if i == 0 {
            high[i] - low[i]
        } else {
            let tr1 = high[i] - low[i];
            let tr2 = (high[i] - close[i - 1]).abs();
            let tr3 = (low[i] - close[i - 1]).abs();
            tr1.max(tr2).max(tr3)
        };
        
        if i < period {
            atr += tr;
            result.push(tr);
        } else if i == period - 1 {
            atr /= period as f64;
            result.push(atr);
        } else {
            atr = (atr * (period as f64 - 1.0) + tr) / period as f64;
            result.push(atr);
        }
    }
    
    result
}
