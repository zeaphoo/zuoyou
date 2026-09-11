//! TA-Lib FFI 绑定（方案 A）。
//!
//! freqtrade 的策略用 `import talib.abstract as ta`，其底层就是这个 **C 库**。
//! 因此直接绑定它 —— 而不是用公式近似 —— 是唯一能保证「与 freqtrade 逐位一致」
//! 的做法。C 函数签名取自安装后的 `ta-lib/ta_func.h`，未凭记忆书写。
//!
//! 链接由 `build.rs` 负责（搜索 `$TA_LIB_PATH` / `$HOME/.local` / `/usr/local` / `/usr`）。
//!
//! **输出约定**：与 talib 一致，预热期为无效值。本绑定用 `0.0` 填充预热段
//! （talib 的 Python 绑定用 NaN）；`outBegIdx` 之前的位置即为预热期。
//! 需要区分预热期时，应改用带 `outBegIdx` 的底层接口。

use std::os::raw::{c_double, c_int};

/// `TA_MAType` 中的简单移动平均（`ta_defs.h`）
pub const TA_MATYPE_SMA: c_int = 0;
/// `TA_SUCCESS`（`ta_common.h`）
const TA_SUCCESS: c_int = 0;

// Rust 2024：extern 块必须声明为 unsafe
unsafe extern "C" {
    fn TA_SMA(
        startIdx: c_int,
        endIdx: c_int,
        inReal: *const c_double,
        optInTimePeriod: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outReal: *mut c_double,
    ) -> c_int;

    fn TA_EMA(
        startIdx: c_int,
        endIdx: c_int,
        inReal: *const c_double,
        optInTimePeriod: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outReal: *mut c_double,
    ) -> c_int;

    fn TA_RSI(
        startIdx: c_int,
        endIdx: c_int,
        inReal: *const c_double,
        optInTimePeriod: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outReal: *mut c_double,
    ) -> c_int;

    #[allow(clippy::too_many_arguments)]
    fn TA_MACD(
        startIdx: c_int,
        endIdx: c_int,
        inReal: *const c_double,
        optInFastPeriod: c_int,
        optInSlowPeriod: c_int,
        optInSignalPeriod: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outMACD: *mut c_double,
        outMACDSignal: *mut c_double,
        outMACDHist: *mut c_double,
    ) -> c_int;

    #[allow(clippy::too_many_arguments)]
    fn TA_BBANDS(
        startIdx: c_int,
        endIdx: c_int,
        inReal: *const c_double,
        optInTimePeriod: c_int,
        optInNbDevUp: c_double,
        optInNbDevDn: c_double,
        optInMAType: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outRealUpperBand: *mut c_double,
        outRealMiddleBand: *mut c_double,
        outRealLowerBand: *mut c_double,
    ) -> c_int;

    #[allow(clippy::too_many_arguments)]
    fn TA_ATR(
        startIdx: c_int,
        endIdx: c_int,
        inHigh: *const c_double,
        inLow: *const c_double,
        inClose: *const c_double,
        optInTimePeriod: c_int,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outReal: *mut c_double,
    ) -> c_int;

    fn TA_TRANGE(
        startIdx: c_int,
        endIdx: c_int,
        inHigh: *const c_double,
        inLow: *const c_double,
        inClose: *const c_double,
        outBegIdx: *mut c_int,
        outNBElement: *mut c_int,
        outReal: *mut c_double,
    ) -> c_int;
}

/// 调用单输出指标，并把结果按 `outBegIdx` 偏移写入等长序列（预热期填 0.0）。
fn one_series<F>(n: usize, call: F) -> Vec<f64>
where
    F: FnOnce(c_int, c_int, *mut c_int, *mut c_int, *mut c_double) -> c_int,
{
    let mut result = vec![0.0f64; n];
    if n == 0 {
        return result;
    }

    let mut raw = vec![0.0f64; n];
    let mut beg: c_int = 0;
    let mut cnt: c_int = 0;
    let rc = call(0, (n - 1) as c_int, &mut beg, &mut cnt, raw.as_mut_ptr());
    if rc != TA_SUCCESS || cnt <= 0 {
        return result; // 输入太短等情况：talib 也只会返回无效/空
    }

    let beg = beg.max(0) as usize;
    let cnt = (cnt.max(0) as usize).min(n.saturating_sub(beg));
    result[beg..beg + cnt].copy_from_slice(&raw[..cnt]);
    result
}

/// 调用三输出指标（MACD / BBANDS）
fn three_series<F>(n: usize, call: F) -> (Vec<f64>, Vec<f64>, Vec<f64>)
where
    F: FnOnce(
        c_int,
        c_int,
        *mut c_int,
        *mut c_int,
        *mut c_double,
        *mut c_double,
        *mut c_double,
    ) -> c_int,
{
    let mut a = vec![0.0f64; n];
    let mut b = vec![0.0f64; n];
    let mut c = vec![0.0f64; n];
    if n == 0 {
        return (a, b, c);
    }

    let mut ra = vec![0.0f64; n];
    let mut rb = vec![0.0f64; n];
    let mut rc_buf = vec![0.0f64; n];
    let mut beg: c_int = 0;
    let mut cnt: c_int = 0;
    let rc = call(
        0,
        (n - 1) as c_int,
        &mut beg,
        &mut cnt,
        ra.as_mut_ptr(),
        rb.as_mut_ptr(),
        rc_buf.as_mut_ptr(),
    );
    if rc != TA_SUCCESS || cnt <= 0 {
        return (a, b, c);
    }

    let beg = beg.max(0) as usize;
    let cnt = (cnt.max(0) as usize).min(n.saturating_sub(beg));
    a[beg..beg + cnt].copy_from_slice(&ra[..cnt]);
    b[beg..beg + cnt].copy_from_slice(&rb[..cnt]);
    c[beg..beg + cnt].copy_from_slice(&rc_buf[..cnt]);
    (a, b, c)
}

/// `TA_SMA`
pub fn sma(data: &[f64], period: usize) -> Vec<f64> {
    let n = data.len();
    one_series(n, |s, e, beg, cnt, out| unsafe {
        TA_SMA(s, e, data.as_ptr(), period as c_int, beg, cnt, out)
    })
}

/// `TA_EMA`
pub fn ema(data: &[f64], period: usize) -> Vec<f64> {
    let n = data.len();
    one_series(n, |s, e, beg, cnt, out| unsafe {
        TA_EMA(s, e, data.as_ptr(), period as c_int, beg, cnt, out)
    })
}

/// `TA_RSI`
pub fn rsi(data: &[f64], period: usize) -> Vec<f64> {
    let n = data.len();
    one_series(n, |s, e, beg, cnt, out| unsafe {
        TA_RSI(s, e, data.as_ptr(), period as c_int, beg, cnt, out)
    })
}

/// `TA_MACD` → (macd, signal, hist)
pub fn macd(data: &[f64], fast: usize, slow: usize, signal: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = data.len();
    three_series(n, |s, e, beg, cnt, a, b, c| unsafe {
        TA_MACD(
            s,
            e,
            data.as_ptr(),
            fast as c_int,
            slow as c_int,
            signal as c_int,
            beg,
            cnt,
            a,
            b,
            c,
        )
    })
}

/// `TA_BBANDS`（`matype = SMA`）→ (upper, middle, lower)
pub fn bollinger_bands(
    data: &[f64],
    period: usize,
    std_dev: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = data.len();
    three_series(n, |s, e, beg, cnt, up, mid, low| unsafe {
        TA_BBANDS(
            s,
            e,
            data.as_ptr(),
            period as c_int,
            std_dev,
            std_dev,
            TA_MATYPE_SMA,
            beg,
            cnt,
            up,
            mid,
            low,
        )
    })
}

/// `TA_ATR`
pub fn atr(high: &[f64], low: &[f64], close: &[f64], period: usize) -> Vec<f64> {
    assert_eq!(high.len(), low.len(), "high/low 长度不一致");
    assert_eq!(high.len(), close.len(), "high/close 长度不一致");
    let n = high.len();
    one_series(n, |s, e, beg, cnt, out| unsafe {
        TA_ATR(
            s,
            e,
            high.as_ptr(),
            low.as_ptr(),
            close.as_ptr(),
            period as c_int,
            beg,
            cnt,
            out,
        )
    })
}

/// `TA_TRANGE`（供需要逐根 TR 的场景使用）
pub fn true_range(high: &[f64], low: &[f64], close: &[f64]) -> Vec<f64> {
    assert_eq!(high.len(), low.len(), "high/low 长度不一致");
    assert_eq!(high.len(), close.len(), "high/close 长度不一致");
    let n = high.len();
    one_series(n, |s, e, beg, cnt, out| unsafe {
        TA_TRANGE(s, e, high.as_ptr(), low.as_ptr(), close.as_ptr(), beg, cnt, out)
    })
}
