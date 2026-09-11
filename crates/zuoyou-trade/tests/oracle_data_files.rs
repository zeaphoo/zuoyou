//! 数据文件 **oracle 测试**：命名/布局 + 内容/格式
//!
//! 夹具由 `scripts/oracle/gen_data_files_fixture.py` **执行 freqtrade 自己的代码**生成：
//! - 命名：`IDataHandler._pair_data_filename` / `_pair_trades_filename` / `timeframe_to_file`
//! - 内容：各 datahandler 的 `ohlcv_store` 真实写出的文件
//!
//! 本测试回答两个问题：
//! ① 下载文件的**路径与命名**是否与 freqtrade 一致
//! ② 文件的**内容与格式**是否与 freqtrade 一致（双向可读）

use std::path::{Path, PathBuf};

use rust_decimal::Decimal;
use serde_json::Value;
use zuoyou_trade::data::downloader::DataDownloader;
use zuoyou_trade::data::{DataFormat, DataFormatHandler};
use zuoyou_trade::exchange::OHLCV;

const MANIFEST: &str = include_str!("fixtures/data_files/manifest.json");

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/data_files")
}

fn manifest() -> Value {
    serde_json::from_str(MANIFEST).expect("manifest 解析失败")
}

/// 由 manifest 的 `ohlcv` 数组构造期望蜡烛（与 oracle 写入的数据完全相同）
fn expected_candles() -> Vec<OHLCV> {
    manifest()["ohlcv"]
        .as_array()
        .expect("manifest.ohlcv")
        .iter()
        .map(|c| {
            let ts = c["ts_ms"].as_i64().unwrap();
            OHLCV {
                timestamp: ts,
                datetime: chrono::DateTime::from_timestamp_millis(ts)
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default(),
                open: Decimal::try_from(c["open"].as_f64().unwrap()).unwrap(),
                high: Decimal::try_from(c["high"].as_f64().unwrap()).unwrap(),
                low: Decimal::try_from(c["low"].as_f64().unwrap()).unwrap(),
                close: Decimal::try_from(c["close"].as_f64().unwrap()).unwrap(),
                volume: Decimal::try_from(c["volume"].as_f64().unwrap()).unwrap(),
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            }
        })
        .collect()
}

// ===========================================================================
// ① 命名与布局
// ===========================================================================

/// 先钉死 **freqtrade 侧**的命名规则（防止夹具被静默改动）
#[test]
fn freqtrade_naming_rules_are_pinned() {
    let m = manifest();
    let rows = m["naming_matrix"].as_array().unwrap();
    let find = |pair: &str, tf: &str, ct: &str| -> String {
        rows.iter()
            .find(|r| {
                r["pair"] == pair && r["timeframe"] == tf && r["candle_type_value"] == ct
            })
            .unwrap_or_else(|| panic!("夹具缺少 {pair}/{tf}/{ct}"))["path"]
            .as_str()
            .unwrap()
            .to_string()
    };

    // 现货：**扁平**布局，没有 per-pair 子目录
    assert_eq!(
        find("BTC/USDT", "5m", "spot"),
        "user_data/data/binance/BTC_USDT-5m.json"
    );
    // 月线：`1M` → 文件名 `1Mo`
    assert_eq!(
        find("BTC/USDT", "1M", "spot"),
        "user_data/data/binance/BTC_USDT-1Mo.json"
    );
    // 非现货 candle_type：`futures/` 子目录 + `-{candle_type}` 后缀
    assert_eq!(
        find("BTC/USDT:USDT", "5m", "mark"),
        "user_data/data/binance/futures/BTC_USDT_USDT-5m-mark.json"
    );
    assert_eq!(
        find("BTC/USDT:USDT", "5m", "premiumIndex"),
        "user_data/data/binance/futures/BTC_USDT_USDT-5m-premiumIndex.json"
    );
    // 交易对里的 `:` 也要替换成 `_`
    assert_eq!(
        find("BTC/USDT:USDT", "5m", "spot"),
        "user_data/data/binance/BTC_USDT_USDT-5m.json"
    );
    // trades 文件名**不带 timeframe**；futures 进 `futures/` 子目录
    let t = m["trades_naming"].as_array().unwrap();
    assert_eq!(
        t[0]["path"].as_str().unwrap(),
        "user_data/data/binance/BTC_USDT_USDT-trades.json"
    );
    assert_eq!(
        t[1]["path"].as_str().unwrap(),
        "user_data/data/binance/futures/BTC_USDT_USDT-trades.json"
    );
}

/// **zuoyou 当前命名行为**（与上面 freqtrade 规则逐条对照）。
///
/// 本测试把「当前已知的不一致」写死，作为 M1 的待办清单：修复后这里的期望值
/// 会失败，必须逐条核对并改成与 freqtrade 一致 —— 这是有意的强制对账。
/// 详见 `ROADMAP.md` M1 与 `PROGRESS.md`。
#[test]
fn zuoyou_naming_divergences_are_explicit() {
    let datadir = PathBuf::from("user_data/data/binance");
    let path_of = |pair: &str, tf: &str| -> String {
        DataDownloader::get_ohlcv_filepath(&datadir, pair, tf, &DataFormat::Json)
            .to_string_lossy()
            .replace('\\', "/")
    };

    // ❌ 差异 1：多了一层 per-pair 子目录（freqtrade 是扁平的）
    assert_eq!(path_of("BTC/USDT", "5m"), "user_data/data/binance/BTC_USDT/BTC_USDT-5m.json");
    // ❌ 差异 2：月线未做 `1M` → `1Mo` 转换
    assert_eq!(path_of("BTC/USDT", "1M"), "user_data/data/binance/BTC_USDT/BTC_USDT-1M.json");
    // ❌ 差异 3：交易对里的 `:` 未替换为 `_`（freqtrade 会替换 `:/ .@$+` 与空格）
    assert_eq!(
        path_of("BTC/USDT:USDT", "5m"),
        "user_data/data/binance/BTC_USDT:USDT/BTC_USDT:USDT-5m.json"
    );
    // ❌ 差异 4：`get_ohlcv_filepath` 没有 candle_type 参数 ——
    //    spot/futures/mark/index/premiumIndex/funding_rate 会写到**同一个文件**互相覆盖，
    //    而 freqtrade 会分别写进 `futures/` 子目录并加后缀。
}

// ===========================================================================
// ② 内容与格式
// ===========================================================================

/// 读 freqtrade 写出的 json，取值必须与 oracle 数据完全一致
#[test]
fn reads_freqtrade_json_exactly() {
    let path = fixture_dir().join("json/BTC_USDT-5m.json");
    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Json).expect("load json");

    let expected = expected_candles();
    assert_eq!(loaded.len(), expected.len());
    for (got, want) in loaded.iter().zip(expected.iter()) {
        assert_eq!(got.timestamp, want.timestamp, "时间戳不一致");
        assert_eq!(got.open, want.open);
        assert_eq!(got.high, want.high);
        assert_eq!(got.low, want.low);
        assert_eq!(got.close, want.close);
        assert_eq!(got.volume, want.volume);
    }
}

/// zuoyou 写出的 json 必须与 freqtrade 写出的**逐字节一致**
#[test]
fn json_output_is_byte_identical_to_freqtrade() {
    let dir = std::env::temp_dir().join("zuoyou_oracle_data_files");
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("zuoyou.json");

    DataFormatHandler::save_data(&expected_candles(), &out, &DataFormat::Json).expect("save");
    let ours = std::fs::read_to_string(&out).unwrap();
    let theirs = std::fs::read_to_string(fixture_dir().join("json/BTC_USDT-5m.json")).unwrap();

    assert_eq!(
        ours.trim_end(),
        theirs.trim_end(),
        "\nzuoyou   : {ours}\nfreqtrade: {theirs}"
    );
}

/// 读 freqtrade 写出的 feather / parquet，取值必须一致
#[test]
fn reads_freqtrade_feather_and_parquet() {
    let expected = expected_candles();

    for (sub, fmt) in [
        ("feather/BTC_USDT-5m.feather", DataFormat::Feather),
        ("parquet/BTC_USDT-5m.parquet", DataFormat::Parquet),
    ] {
        let path = fixture_dir().join(sub);
        let loaded = DataFormatHandler::load_data(&path, &fmt)
            .unwrap_or_else(|e| panic!("读取 freqtrade 的 {sub} 失败: {e}"));

        assert_eq!(loaded.len(), expected.len(), "{sub} 行数不一致");
        for (got, want) in loaded.iter().zip(expected.iter()) {
            assert_eq!(got.timestamp, want.timestamp, "{sub} 时间戳不一致（注意单位应为毫秒）");
            assert_eq!(got.open, want.open, "{sub} open 不一致");
            assert_eq!(got.close, want.close, "{sub} close 不一致");
            assert_eq!(got.volume, want.volume, "{sub} volume 不一致");
        }
    }
}

/// jsongz：freqtrade 支持 `.json.gz`，zuoyou 当前不支持（已登记的差异）
#[test]
fn jsongz_is_not_supported_yet() {
    let path = fixture_dir().join("jsongz/BTC_USDT-5m.json.gz");
    assert!(path.exists(), "夹具缺少 jsongz 样本");

    // `detect_format` 只认扩展名，`.gz` 不是已知格式
    let detected = zuoyou_trade::data::detect_format(&path);
    assert!(
        detected.is_err(),
        "zuoyou 目前不支持 jsongz（freqtrade 支持）；若已实现请更新本测试"
    );
}
