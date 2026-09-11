//! 策略指标助手。
//!
//! **实现已切换到 TA-Lib（方案 A）**：全部委托给 [`crate::strategy::talib`]，
//! 也就是 freqtrade 策略底层使用的同一个 C 库
//! （freqtrade 官方模板策略：`import talib.abstract as ta`）。
//!
//! 这样做的原因：早期的手写实现虽然"看起来对"，但与 talib 的**种子/平滑定义**
//! 不同，实测偏差为 EMA 1.96e-3、RSI 3.74e-2、ATR 1.62e-2、MACD 达 2.57，
//! 足以让均线交叉与超买超卖判定落在**不同的蜡烛**上。改用同一份 C 实现后，
//! 对齐是**逐位**的，不需要再靠公式近似。
//!
//! 每个函数都保留了原有签名，调用方无需改动。
//!
//! **预热期**：与 talib 一致，前若干个点无效（talib 用 NaN，这里用 `0.0`）。
//! 具体预热长度为 `period - 1`（RSI/ATR 为 `period`，MACD 为 `slow + signal - 2`）。
//! 需要精确判断预热期请直接用 [`crate::strategy::talib`]。
//!
//! 验收：`crates/zuoyou-trade/tests/oracle_indicators.rs`
//! （与 talib 输出逐点比对，容差 1e-6）。

use crate::strategy::talib;

/// 简单移动平均（TA-Lib `SMA`）
pub fn calculate_sma(data: &[f64], period: usize) -> Vec<f64> {
    talib::sma(data, period)
}

/// 指数移动平均（TA-Lib `EMA`）
///
/// 注意：talib 的 EMA 以**前 period 根的 SMA** 为种子，首个有效值在
/// `index = period - 1`；早期手写实现以 `data[0]` 为种子，因此不一致。
pub fn calculate_ema(data: &[f64], period: usize) -> Vec<f64> {
    talib::ema(data, period)
}

/// 相对强弱指标（TA-Lib `RSI`，Wilder 平滑）
pub fn calculate_rsi(data: &[f64], period: usize) -> Vec<f64> {
    talib::rsi(data, period)
}

/// MACD（TA-Lib `MACD`）→ (macd, signal, hist)
pub fn calculate_macd(
    data: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    talib::macd(data, fast, slow, signal)
}

/// 布林带（TA-Lib `BBANDS`，`matype = SMA`）→ (upper, middle, lower)
pub fn calculate_bollinger_bands(
    data: &[f64],
    period: usize,
    std_dev: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    talib::bollinger_bands(data, period, std_dev)
}

/// 平均真实波幅（TA-Lib `ATR`，Wilder 平滑）
///
/// 注意：talib 的 `TR[0]` 不可用（缺前收盘价），首个 ATR 出现在 `index = period`。
pub fn calculate_atr(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Vec<f64> {
    talib::atr(high, low, close, period)
}
