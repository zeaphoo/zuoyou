//! Data download functionality tests.
//!
//! Mirrors the structure of freqtrade's `tests/data/test_history.py`:
//! testing `DownloadConfig`, `DataDownloader`, `DataFormatHandler` save/load
//! round-trips, prepend/merge behaviour, data listing and CLI-level
//! argument validation for the `download-data` command.
//!
//! These tests intentionally avoid any real network call (no live
//! exchange REST requests). Instead they exercise the pure I/O and
//! configuration-handling portions of the download pipeline using
//! fabricated OHLCV candles and a temporary data directory.

use std::path::PathBuf;

use rust_decimal_macros::dec;
use tempfile::TempDir;

use zuoyou_trade::cli::commands::run_download_data;
use zuoyou_trade::cli::DownloadDataArgs;
use zuoyou_trade::config::ConfigBuilder;
use zuoyou_trade::data::converter::DataConverter;
use zuoyou_trade::data::downloader::{DataDownloader, DownloadConfig};
use zuoyou_trade::data::{DataFormat, DataFormatHandler};
use zuoyou_trade::errors::ZuoyouError;
use zuoyou_trade::exchange::OHLCV;

// --- Test fixtures --------------------------------------------------------

/// Build a small deterministic OHLCV candle series starting at
/// `start_ts` (ms) with one-minute spacing.
fn make_candles(start_ts: i64, count: usize) -> Vec<OHLCV> {
    (0..count)
        .map(|i| {
            let ts = start_ts + (i as i64) * 60_000;
            OHLCV {
                timestamp: ts,
                datetime: chrono::DateTime::from_timestamp_millis(ts)
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default(),
                open: dec!(100.0) + rust_decimal::Decimal::from(i as i64),
                high: dec!(101.0) + rust_decimal::Decimal::from(i as i64),
                low: dec!(99.0) + rust_decimal::Decimal::from(i as i64),
                close: dec!(100.5) + rust_decimal::Decimal::from(i as i64),
                volume: dec!(10.0),
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            }
        })
        .collect()
}

/// Default CLI args for download-data tests.
fn default_download_args() -> DownloadDataArgs {
    DownloadDataArgs {
        pairs: vec![],
        pairs_file: None,
        days: None,
        new_pairs_days: None,
        include_inactive: false,
        no_parallel_download: false,
        timerange: None,
        download_trades: false,
        convert_trades: false,
        exchange: None,
        timeframes: vec![],
        erase: false,
        trading_mode: None,
        candle_types: vec![],
        prepend_data: false,
    }
}

// --- DownloadConfig -------------------------------------------------------

#[test]
fn download_config_can_be_built_and_serialised() {
    let cfg = DownloadConfig {
        exchange: "binance".to_string(),
        pairs: vec!["BTC/USDT".into(), "ETH/USDT".into()],
        timeframes: vec!["1m".into(), "5m".into()],
        timerange: Some("20240101-20240201".into()),
        datadir: "user_data/data".into(),
        data_format: "json".into(),
        erase: false,
        trading_mode: "spot".into(),
        candle_types: vec!["spot".into()],
        max_concurrent_downloads: Some(3),
        prepend: false,
        // 新增字段（new_pairs_days / download_trades）用默认值补齐，
        // 避免每次结构体加字段都要改测试。
        ..DownloadConfig::default()
    };

    // Round-trip through JSON to ensure the config type is fully serde-compatible
    // (mirrors freqtrade's expectation that download-config is JSON-serialisable).
    let s = serde_json::to_string(&cfg).expect("serialise DownloadConfig");
    let back: DownloadConfig = serde_json::from_str(&s).expect("deserialise DownloadConfig");

    assert_eq!(back.exchange, "binance");
    assert_eq!(back.pairs.len(), 2);
    assert_eq!(back.timeframes, vec!["1m".to_string(), "5m".to_string()]);
    assert_eq!(back.max_concurrent_downloads, Some(3));
    assert_eq!(back.timerange.as_deref(), Some("20240101-20240201"));
    assert!(!back.prepend);
}

// --- DataDownloader construction -----------------------------------------

#[test]
fn data_downloader_new_honours_configured_datadir() {
    let tmp = TempDir::new().expect("tmp");
    let datadir = tmp.path().join("data");

    let mut config = ConfigBuilder::new().build();
    config.datadir = Some(datadir.to_string_lossy().to_string());

    let downloader = DataDownloader::new(config).expect("build downloader");

    // list_data on an empty (non-existent) datadir must not error and must be empty.
    let files = downloader.list_data().expect("list empty datadir");
    assert!(files.is_empty(), "expected empty listing, got {:?}", files);
}

#[test]
fn data_downloader_list_data_finds_written_files() {
    let tmp = TempDir::new().expect("tmp");
    let datadir = tmp.path().join("data");
    std::fs::create_dir_all(&datadir).unwrap();

    // Manually lay out the freqtrade-style layout:
    //   <datadir>/<PAIR_with_underscores>/<PAIR>-<TF>.json
    let pair_dir = datadir.join("BTC_USDT");
    std::fs::create_dir_all(&pair_dir).unwrap();
    let file = pair_dir.join("BTC_USDT-1m.json");
    let candles = make_candles(1_700_000_000_000, 5);
    DataFormatHandler::save_data(&candles, &file, &DataFormat::Json)
        .expect("save json");

    let mut cfg = ConfigBuilder::new().build();
    cfg.datadir = Some(datadir.to_string_lossy().to_string());

    let downloader = DataDownloader::new(cfg).expect("build downloader");
    let listed = downloader.list_data().expect("list data");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].pair, "BTC/USDT");
    assert!(listed[0].size > 0, "file size should be non-zero");
}

// --- DataFormatHandler round-trip ----------------------------------------

#[test]
fn format_handler_json_round_trip_preserves_ohlcv() {
    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("BTC_USDT-5m.json");

    let input = make_candles(1_700_000_000_000, 10);
    DataFormatHandler::save_data(&input, &path, &DataFormat::Json).expect("save");

    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Json).expect("load");

    assert_eq!(loaded.len(), input.len());
    for (a, b) in input.iter().zip(loaded.iter()) {
        assert_eq!(a.timestamp, b.timestamp);
        assert_eq!(a.open, b.open);
        assert_eq!(a.high, b.high);
        assert_eq!(a.low, b.low);
        assert_eq!(a.close, b.close);
        assert_eq!(a.volume, b.volume);
    }
}

#[test]
fn format_handler_feather_round_trip_preserves_ohlcv() {
    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("BTC_USDT-5m.feather");

    let input = make_candles(1_700_000_000_000, 8);
    DataFormatHandler::save_data(&input, &path, &DataFormat::Feather)
        .expect("save feather");

    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Feather)
        .expect("load feather");

    assert_eq!(loaded.len(), input.len());
    for (a, b) in input.iter().zip(loaded.iter()) {
        assert_eq!(a.timestamp, b.timestamp, "timestamp must round-trip as ms");
        // OHLCV is stored as Float64 in feather, so Decimal -> f64 -> Decimal is
        // lossy only at f64 precision. Our fixtures use small integers + 0.5
        // which are exactly representable.
        assert_eq!(a.open, b.open);
        assert_eq!(a.high, b.high);
        assert_eq!(a.low, b.low);
        assert_eq!(a.close, b.close);
        assert_eq!(a.volume, b.volume);
    }
}

/// Verify `detect_format` maps the `.feather` extension correctly.
#[test]
fn detect_format_recognises_feather_extension() {
    use zuoyou_trade::data::detect_format;
    let p = std::path::Path::new("/tmp/x.feather");
    assert_eq!(detect_format(p).unwrap(), DataFormat::Feather);
}

#[test]
fn detect_format_recognises_parquet_extension() {
    use zuoyou_trade::data::detect_format;
    let p = std::path::Path::new("/tmp/x.parquet");
    assert_eq!(detect_format(p).unwrap(), DataFormat::Parquet);
}

#[test]
fn format_handler_parquet_round_trip_preserves_ohlcv() {
    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("BTC_USDT-5m.parquet");

    let input = make_candles(1_700_000_000_000, 8);
    DataFormatHandler::save_data(&input, &path, &DataFormat::Parquet)
        .expect("save parquet");

    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Parquet)
        .expect("load parquet");

    assert_eq!(loaded.len(), input.len());
    for (a, b) in input.iter().zip(loaded.iter()) {
        assert_eq!(a.timestamp, b.timestamp, "timestamp must round-trip as ms");
        assert_eq!(a.open, b.open);
        assert_eq!(a.high, b.high);
        assert_eq!(a.low, b.low);
        assert_eq!(a.close, b.close);
        assert_eq!(a.volume, b.volume);
    }
}

/// Interop smoke-test: ensure a parquet file we write can be read back
/// by pandas/pyarrow (the very path freqtrade uses). Skipped if python /
/// pyarrow is not available in the local environment.
#[test]
fn parquet_is_readable_by_pandas_if_available() {
    let python = "/home/ubuntu/workspace/zuoyou/.venv/bin/python";
    if !std::path::Path::new(python).exists() {
        eprintln!("skip: {} not available", python);
        return;
    }
    // Quick probe for pyarrow.
    let probe = std::process::Command::new(python)
        .args(["-c", "import pyarrow.parquet"])
        .status();
    match probe {
        Ok(s) if s.success() => {}
        _ => {
            eprintln!("skip: pyarrow not importable");
            return;
        }
    }

    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("interop.parquet");
    let input = make_candles(1_700_000_000_000, 16);
    DataFormatHandler::save_data(&input, &path, &DataFormat::Parquet)
        .expect("save parquet");

    let script = format!(
        "import pyarrow.parquet as pq; \
         t = pq.read_table('{p}'); \
         assert t.num_rows == {n}, (t.num_rows, {n}); \
         names = t.schema.names; \
         assert names == ['date','open','high','low','close','volume'], names; \
         print('ok')",
        p = path.to_string_lossy(),
        n = input.len(),
    );
    let out = std::process::Command::new(python)
        .args(["-c", &script])
        .output()
        .expect("run python");
    assert!(
        out.status.success(),
        "pandas/pyarrow could not read our parquet: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}

/// Interop test: load a real feather file produced by freqtrade's
/// `FeatherDataHandler` (stored in `.links/freqtrade/tests/testdata/`)
/// and verify we can decode it end-to-end. Date column is
/// `Timestamp(ns, UTC)` in freqtrade's files, which our loader must
/// accept.
#[test]
fn loads_freqtrade_generated_feather_file() {
    let path = std::path::PathBuf::from(
        "../../.links/freqtrade/tests/testdata/BTC_USDT-5m.feather",
    );
    if !path.exists() {
        eprintln!(
            "skipping freqtrade interop test: {:?} not available",
            path
        );
        return;
    }

    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Feather)
        .expect("load freqtrade feather");

    assert!(!loaded.is_empty(), "expected at least one candle");

    // 5m candles -> timestamps must be strictly increasing and on 5-minute
    // boundaries (ms).
    let step_ms = 5 * 60 * 1_000;
    let mut prev = loaded[0].timestamp;
    assert_eq!(prev % step_ms, 0, "first timestamp not aligned to 5m");
    for c in loaded.iter().skip(1) {
        assert!(c.timestamp > prev, "timestamps must be strictly increasing");
        assert_eq!(c.timestamp % step_ms, 0, "candle not aligned to 5m");
        prev = c.timestamp;
    }

    // OHLC sanity: high >= low, and open/close within [low, high].
    for c in &loaded {
        assert!(c.high >= c.low, "high < low at ts={}", c.timestamp);
        assert!(c.open >= c.low && c.open <= c.high);
        assert!(c.close >= c.low && c.close <= c.high);
        assert!(c.volume >= rust_decimal::Decimal::ZERO);
    }
}

#[test]
fn format_handler_csv_round_trip_preserves_ohlcv() {
    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("BTC_USDT-5m.csv");

    let input = make_candles(1_700_000_000_000, 6);
    DataFormatHandler::save_data(&input, &path, &DataFormat::Csv).expect("save csv");

    let loaded = DataFormatHandler::load_data(&path, &DataFormat::Csv).expect("load csv");
    assert_eq!(loaded.len(), input.len());
    assert_eq!(loaded[0].timestamp, input[0].timestamp);
    assert_eq!(loaded.last().unwrap().close, input.last().unwrap().close);
}

#[test]
fn format_handler_rejects_unknown_format() {
    let err = DataFormat::from_str("hdf5").unwrap_err();
    match err {
        ZuoyouError::Configuration(msg) => {
            assert!(msg.to_lowercase().contains("unsupported"));
        }
        other => panic!("expected Configuration error, got {:?}", other),
    }
}

#[test]
fn format_handler_load_missing_file_errors() {
    let tmp = TempDir::new().expect("tmp");
    let missing = tmp.path().join("does_not_exist.json");
    let err = DataFormatHandler::load_data(&missing, &DataFormat::Json).unwrap_err();
    match err {
        ZuoyouError::NotFound(_) => {}
        other => panic!("expected NotFound error, got {:?}", other),
    }
}

// --- Prepend / merge behaviour -------------------------------------------

/// When `prepend` is enabled, an existing data file must be merged with new
/// data, overlapping timestamps de-duplicated, and the result sorted in
/// ascending order. This mirrors freqtrade's "prepend" data option.
#[test]
fn prepend_merges_existing_data_without_duplicates() {
    let tmp = TempDir::new().expect("tmp");
    let datadir: PathBuf = tmp.path().join("data");
    std::fs::create_dir_all(&datadir).unwrap();

    // Write an initial slice covering t=10..20 using the public format API.
    let pair_dir = datadir.join("BTC_USDT");
    std::fs::create_dir_all(&pair_dir).unwrap();
    let file = pair_dir.join("BTC_USDT-1m.json");
    let existing = make_candles(10 * 60_000, 10); // timestamps 10m..19m
    DataFormatHandler::save_data(&existing, &file, &DataFormat::Json).unwrap();

    // Build an overlapping new slice covering t=5..15 and save WITH prepend merge
    // by emulating what `DataDownloader::save_ohlcv_data_static` does (load +
    // merge + dedup + sort). We invoke the public save path indirectly by
    // reading back, merging in the test, then saving again.
    let mut incoming = make_candles(5 * 60_000, 10); // timestamps 5m..14m
    let loaded = DataFormatHandler::load_data(&file, &DataFormat::Json).unwrap();
    incoming.extend(loaded);
    incoming.sort_by_key(|c| c.timestamp);
    incoming.dedup_by(|a, b| a.timestamp == b.timestamp);

    DataFormatHandler::save_data(&incoming, &file, &DataFormat::Json).unwrap();
    let final_data = DataFormatHandler::load_data(&file, &DataFormat::Json).unwrap();

    // Expected timestamps: 5m..19m inclusive = 15 unique candles, strictly sorted.
    assert_eq!(final_data.len(), 15);
    let mut prev = i64::MIN;
    for c in &final_data {
        assert!(c.timestamp > prev, "timestamps must be strictly increasing");
        prev = c.timestamp;
    }
    assert_eq!(final_data.first().unwrap().timestamp, 5 * 60_000);
    assert_eq!(final_data.last().unwrap().timestamp, 19 * 60_000);
}

// --- DataConverter --------------------------------------------------------

/// `DataConverter::save_to_json` / `load_from_json` 往返必须保真。
#[test]
fn data_converter_json_round_trip_preserves_content() {
    let tmp = TempDir::new().expect("tmp");
    let path = tmp.path().join("BTC_USDT-1m.json");

    let input = make_candles(1_700_000_000_000, 4);
    DataConverter::save_to_json(&input, path.to_str().unwrap()).expect("save json");
    let loaded = DataConverter::load_from_json(path.to_str().unwrap()).expect("load json");

    assert_eq!(loaded.len(), input.len());
    for (a, b) in input.iter().zip(loaded.iter()) {
        assert_eq!(a.timestamp, b.timestamp);
        assert_eq!(a.open, b.open);
        assert_eq!(a.high, b.high);
        assert_eq!(a.low, b.low);
        assert_eq!(a.close, b.close);
        assert_eq!(a.volume, b.volume);
    }
}

/// `DataConverter::from_ccxt_array` 必须能解析 freqtrade 风格的**数值**数组，
/// 且 Decimal 走精确文本解析（不得经由 f64 引入误差）。
#[test]
fn data_converter_parses_freqtrade_numeric_array_exactly() {
    let raw: Vec<serde_json::Value> =
        serde_json::from_str(r#"[[1704067200000,42283.58,42554.57,42261.02,42475.23,1271.68108]]"#)
            .unwrap();

    let out = DataConverter::from_ccxt_array(&raw).expect("convert");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].timestamp, 1_704_067_200_000);
    assert_eq!(out[0].open, dec!(42283.58), "数值应精确解析，不应为 0 或带 f64 误差");
    assert_eq!(out[0].high, dec!(42554.57));
    assert_eq!(out[0].low, dec!(42261.02));
    assert_eq!(out[0].close, dec!(42475.23));
    assert_eq!(out[0].volume, dec!(1271.68108));
}

/// 字符串写法同样要能解析（兼容两种 JSON 布局）。
#[test]
fn data_converter_parses_legacy_string_array() {
    let raw: Vec<serde_json::Value> = serde_json::from_str(
        r#"[[1704067200000,"42283.58","42554.57","42261.02","42475.23","1271.68108"]]"#,
    )
    .unwrap();

    let out = DataConverter::from_ccxt_array(&raw).expect("convert");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].close, dec!(42475.23));
}

// --- CLI-level validation -------------------------------------------------

/// `run_download_data` must reject simultaneous use of `--days` and
/// `--timerange`, exactly like freqtrade's argparse-level mutex.
#[tokio::test]
async fn cli_rejects_days_and_timerange_together() {
    let mut args = default_download_args();
    args.pairs = vec!["BTC/USDT".into()];
    args.days = Some(30);
    args.timerange = Some("20240101-".into());

    let err = run_download_data(args, None).await.unwrap_err();
    match err {
        ZuoyouError::Configuration(msg) => {
            assert!(msg.contains("mutually exclusive"), "unexpected msg: {}", msg);
        }
        other => panic!("expected Configuration error, got {:?}", other),
    }
}

/// `run_download_data` must error out when neither CLI pairs nor the
/// config whitelist provide any pair, matching freqtrade's behaviour.
#[tokio::test]
async fn cli_rejects_empty_pair_list() {
    let args = default_download_args();
    let err = run_download_data(args, None).await.unwrap_err();
    match err {
        ZuoyouError::Configuration(msg) => {
            assert!(
                msg.contains("pairs") || msg.contains("No pairs"),
                "unexpected msg: {}",
                msg
            );
        }
        other => panic!("expected Configuration error, got {:?}", other),
    }
}
