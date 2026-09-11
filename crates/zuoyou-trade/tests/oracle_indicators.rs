//! 指标 **oracle 测试**：与 talib 逐点比对
//!
//! freqtrade 自身不实现技术指标，官方模板策略使用
//! `import talib.abstract as ta`（`freqtrade/templates/sample_strategy.py:35`），
//! 因此权威口径就是 **talib**。
//!
//! 夹具 `tests/fixtures/indicators_talib.json` 由
//! `scripts/oracle/gen_indicators_fixture.py` 生成（3106 根真实 BTC/USDT 5m 数据）。
//! 输入数据直接用 freqtrade 自带的 `.links/freqtrade/tests/testdata/BTC_USDT-5m.feather`，
//! 由 **zuoyou 自己的 feather 读取器**加载 —— 顺带验证读取互操作。
//!
//! 对齐标准：talib 非 NaN 的每一个点，相对误差 ≤ 1e-6。
//! 尚未对齐的指标登记在 `KNOWN_UNALIGNED` 中，并断言它们**确实仍未对齐**
//! （防止"已修好但忘记更新登记表"与"登记表腐烂"两种情况）。

use std::path::{Path, PathBuf};

use serde_json::Value;
use zuoyou_trade::data::{DataFormat, DataFormatHandler};
use zuoyou_trade::strategy::helper::{
    calculate_atr, calculate_bollinger_bands, calculate_ema, calculate_macd, calculate_rsi,
    calculate_sma,
};

const FIXTURE: &str = include_str!("fixtures/indicators_talib.json");

/// 对齐阈值：talib 非 NaN 点的相对误差上限
const REL_TOL: f64 = 1e-6;

/// 尚未与 talib 对齐的指标：(名称, 原因 + 实测偏差)
///
/// **当前为空** —— 全部 10 条指标序列（SMA / EMA / RSI / MACD×3 / BBANDS×3 / ATR）
/// 均已与 talib 逐位一致（最大绝对差 0）。
///
/// 之所以能做到，是因为 `strategy/helper.rs` 已改为**直接绑定 TA-Lib C 库**
/// （方案 A，见 `src/strategy/talib.rs` 与 `build.rs`）——
/// 与 freqtrade 策略底层用的是同一份实现，不再依赖公式近似。
///
/// 此表用于登记**已量化的已知差异**：修复后必须删除对应条目
/// （测试会断言每条登记项确实仍未对齐，防止清单腐烂）。
const KNOWN_UNALIGNED: &[(&str, &str)] = &[];

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("指标夹具解析失败")
}

/// 用 freqtrade 自带的 feather 作为两侧共同输入
fn load_candles() -> Vec<zuoyou_trade::exchange::OHLCV> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.links/freqtrade/tests/testdata/BTC_USDT-5m.feather");
    assert!(path.exists(), "缺少 freqtrade 测试数据：{}", path.display());
    DataFormatHandler::load_data(&path, &DataFormat::Feather).expect("读取 freqtrade feather 失败")
}

/// 取 fixture 中某个指标的序列（null → None）
fn series(f: &Value, group: &str, name: &str) -> Vec<Option<f64>> {
    f[group][name]
        .as_array()
        .unwrap_or_else(|| panic!("夹具缺少 {group}.{name}"))
        .iter()
        .map(|v| v.as_f64())
        .collect()
}

/// 逐点比对：返回 (比较点数, 最大绝对误差, 最大相对误差, 首个超差点)
fn compare(actual: &[f64], expected: &[Option<f64>]) -> (usize, f64, f64, Option<usize>) {
    assert_eq!(actual.len(), expected.len(), "长度不一致：{} vs {}", actual.len(), expected.len());

    let mut n = 0usize;
    let mut max_abs = 0.0f64;
    let mut max_rel = 0.0f64;
    let mut first_bad = None;

    for (i, exp) in expected.iter().enumerate() {
        let Some(exp) = exp else { continue }; // 跳过 talib 的预热期
        let got = actual[i];
        let abs = (got - exp).abs();
        let rel = if exp.abs() > f64::EPSILON { abs / exp.abs() } else { abs };

        n += 1;
        if abs > max_abs {
            max_abs = abs;
        }
        if rel > max_rel {
            max_rel = rel;
        }
        if rel > REL_TOL && first_bad.is_none() {
            first_bad = Some(i);
        }
    }

    (n, max_abs, max_rel, first_bad)
}

fn report(name: &str, n: usize, max_abs: f64, max_rel: f64, first_bad: Option<usize>) {
    let status = if first_bad.is_none() { "✅ 对齐" } else { "❌ 未对齐" };
    println!(
        "{status} {name:14} 比较 {n:5} 点  最大绝对差 {max_abs:.10}  最大相对差 {max_rel:.3e}{}",
        first_bad
            .map(|i| format!("  首个超差点 #{i}"))
            .unwrap_or_default()
    );
}

fn is_known(name: &str) -> bool {
    KNOWN_UNALIGNED.iter().any(|(n, _)| *n == name)
}

/// 统一断言：对齐则误差必须达标；登记为未对齐则必须确实还没达标。
/// 不直接 panic，而是把问题收集起来，让一次运行能看到**全部**指标的差异。
fn check(failures: &mut Vec<String>, name: &str, n: usize, max_rel: f64, first_bad: Option<usize>) {
    let aligned = first_bad.is_none();
    if is_known(name) {
        if aligned {
            failures.push(format!(
                "{name} 已与 talib 对齐，请从 KNOWN_UNALIGNED 移除该登记项"
            ));
        }
    } else if !aligned {
        failures.push(format!(
            "{name} 与 talib 未对齐：最大相对误差 {max_rel:.3e}（阈值 {REL_TOL:.0e}），\
             首个超差点 {first_bad:?}"
        ));
    }
    if n == 0 {
        failures.push(format!("{name} 没有可比较的点"));
    }
}

#[test]
fn indicators_match_talib_oracle() {
    let f = fixture();
    let p = &f["params"];
    let candles = load_candles();

    // 两侧输入必须一致
    let f_candles = f["candles"].as_u64().unwrap() as usize;
    assert_eq!(candles.len(), f_candles, "输入根数与 oracle 不一致");

    // 抽样校验输入数据本身（末根蜡烛的 OHLC 必须一致）
    let tail = f["ohlcv_tail"].as_array().unwrap();
    let last_expected = tail.last().unwrap();
    let last_got = candles.last().unwrap();
    assert_eq!(
        last_got.timestamp,
        last_expected["ts_ms"].as_i64().unwrap(),
        "输入数据的时间戳与 oracle 不一致"
    );

    let close: Vec<f64> = candles.iter().map(|c| c.close.to_string().parse().unwrap()).collect();
    let high: Vec<f64> = candles.iter().map(|c| c.high.to_string().parse().unwrap()).collect();
    let low: Vec<f64> = candles.iter().map(|c| c.low.to_string().parse().unwrap()).collect();

    let sma_period = p["sma_period"].as_u64().unwrap() as usize;
    let ema_period = p["ema_period"].as_u64().unwrap() as usize;
    let rsi_period = p["rsi_period"].as_u64().unwrap() as usize;
    let bb_period = p["bb_period"].as_u64().unwrap() as usize;
    let bb_std = p["bb_std"].as_f64().unwrap();
    let atr_period = p["atr_period"].as_u64().unwrap() as usize;
    let (mf, ms, msig) = (
        p["macd_fast"].as_u64().unwrap() as usize,
        p["macd_slow"].as_u64().unwrap() as usize,
        p["macd_signal"].as_u64().unwrap() as usize,
    );

    println!("\n=== 指标对比（oracle = talib，输入 {} 根）===", candles.len());

    // 收集所有差异，最后统一断言 —— 一次运行即可看到全部指标的状态
    let mut failures: Vec<String> = Vec::new();

    // SMA
    let got = calculate_sma(&close, sma_period);
    let (n, a, r, bad) = compare(&got, &series(&f, "talib", "sma"));
    report("sma", n, a, r, bad);
    check(&mut failures, "sma", n, r, bad);

    // EMA
    let got = calculate_ema(&close, ema_period);
    let (n, a, r, bad) = compare(&got, &series(&f, "talib", "ema"));
    report("ema", n, a, r, bad);
    check(&mut failures, "ema", n, r, bad);

    // RSI
    let got = calculate_rsi(&close, rsi_period);
    let (n, a, r, bad) = compare(&got, &series(&f, "talib", "rsi"));
    report("rsi", n, a, r, bad);
    check(&mut failures, "rsi", n, r, bad);

    // MACD（三条线）
    let (macd, signal, hist) = calculate_macd(&close, mf, ms, msig);
    for (label, got) in [("macd", macd), ("macd_signal", signal), ("macd_hist", hist)] {
        let (n, a, r, bad) = compare(&got, &series(&f, "talib", label));
        report(label, n, a, r, bad);
        check(&mut failures, label, n, r, bad);
    }

    // 布林带（三条线）
    let (upper, middle, lower) = calculate_bollinger_bands(&close, bb_period, bb_std);
    for (label, got) in [("bb_upper", upper), ("bb_middle", middle), ("bb_lower", lower)] {
        let (n, a, r, bad) = compare(&got, &series(&f, "talib", label));
        report(label, n, a, r, bad);
        check(&mut failures, label, n, r, bad);
    }

    // ATR
    let got = calculate_atr(&high, &low, &close, atr_period);
    let (n, a, r, bad) = compare(&got, &series(&f, "talib", "atr"));
    report("atr", n, a, r, bad);
    check(&mut failures, "atr", n, r, bad);

    println!();

    assert!(
        failures.is_empty(),
        "\n指标与 talib 对齐失败 {} 项：\n  - {}\n",
        failures.len(),
        failures.join("\n  - ")
    );
}
