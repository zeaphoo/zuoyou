#!/usr/bin/env python3
"""从 freqtrade 生成「数据文件」oracle 夹具。

回答的问题：
- 下载文件放在哪、叫什么名字（不同 pair / timeframe / candle_type / trading_mode）
- 文件内容与格式（json / jsongz / feather / parquet）长什么样

全部通过**调用 freqtrade 自己的代码**产生，不是复述规则：
- `IDataHandler._pair_data_filename` / `_pair_trades_filename` —— 路径与命名
- `IDataHandler.timeframe_to_file` —— `1M` → `1Mo`
- 各 datahandler 的 `ohlcv_store` —— 真实写出文件

用法（仓库根目录）：

    .venv/bin/python scripts/oracle/gen_data_files_fixture.py

产物：
- `crates/zuoyou-trade/tests/fixtures/data_files/<fmt>/...`   freqtrade 真实写出的文件
- `crates/zuoyou-trade/tests/fixtures/data_files/manifest.json` 命名矩阵与文件清单
"""

import json
import shutil
import sys
from pathlib import Path

import pandas as pd

# 让 oracle 解析到**参考 checkout**（.links/freqtrade，2026.4-dev），
# 而不是 site-packages 里已安装的 freqtrade —— 保证与参照源码一致。
ROOT = Path(__file__).resolve().parents[2]
CHECKOUT = ROOT / ".links" / "freqtrade"
if CHECKOUT.is_dir():
    sys.path.insert(0, str(CHECKOUT))

import freqtrade  # noqa: E402

from freqtrade.data.history.datahandlers.idatahandler import (  # noqa: E402
    get_datahandler,
    get_datahandlerclass,
)
from freqtrade.enums import CandleType, TradingMode  # noqa: E402
from freqtrade.misc import pair_to_filename  # noqa: E402

OUT = ROOT / "crates/zuoyou-trade/tests/fixtures/data_files"

# 与 Rust 侧 `tests/test_data_download.rs::make_candles(1_700_000_000_000, 5)` 完全一致
START_TS_MS = 1_700_000_000_000
COUNT = 5


def make_ohlcv() -> pd.DataFrame:
    ts = [START_TS_MS + i * 60_000 for i in range(COUNT)]
    return pd.DataFrame(
        {
            "date": pd.to_datetime(ts, unit="ms", utc=True),
            "open": [100.0 + i for i in range(COUNT)],
            "high": [101.0 + i for i in range(COUNT)],
            "low": [99.0 + i for i in range(COUNT)],
            "close": [100.5 + i for i in range(COUNT)],
            "volume": [10.0] * COUNT,
        }
    )


def naming_matrix() -> list[dict]:
    rows = []
    base = Path("user_data/data/binance")
    combos = [
        ("BTC/USDT", "1m", CandleType.SPOT),
        ("BTC/USDT", "5m", CandleType.SPOT),
        ("BTC/USDT", "1h", CandleType.SPOT),
        ("BTC/USDT", "1M", CandleType.SPOT),  # 月线 → 文件名应变成 1Mo
        ("BTC/USDT:USDT", "5m", CandleType.SPOT),
        ("BTC/USDT:USDT", "5m", CandleType.FUTURES),
        ("BTC/USDT:USDT", "5m", CandleType.MARK),
        ("BTC/USDT:USDT", "5m", CandleType.INDEX),
        ("BTC/USDT:USDT", "5m", CandleType.PREMIUMINDEX),
        ("BTC/USDT:USDT", "5m", CandleType.FUNDING_RATE),
    ]
    for pair, tf, ct in combos:
        p = get_datahandlerclass("json")._pair_data_filename(base, pair, tf, ct)
        rows.append(
            {
                "pair": pair,
                "timeframe": tf,
                "candle_type": str(ct),
                "candle_type_value": ct.value,
                "pair_to_filename": pair_to_filename(pair),
                "timeframe_to_file": get_datahandlerclass("json").timeframe_to_file(tf),
                "path": str(p).replace("\\", "/"),
            }
        )
    return rows


def trades_naming() -> list[dict]:
    base = Path("user_data/data/binance")
    cls = get_datahandlerclass("json")
    out = []
    for tm in (TradingMode.SPOT, TradingMode.FUTURES):
        p = cls._pair_trades_filename(base, "BTC/USDT:USDT", tm)
        out.append({"trading_mode": str(tm), "path": str(p).replace("\\", "/")})
    return out


def write_formats() -> list[dict]:
    df = make_ohlcv()
    written = []
    for fmt in ("json", "jsongz", "feather", "parquet"):
        datadir = OUT / fmt
        if datadir.exists():
            shutil.rmtree(datadir)
        datadir.mkdir(parents=True, exist_ok=True)

        handler = get_datahandler(datadir, fmt)
        handler.ohlcv_store("BTC/USDT", "5m", df, CandleType.SPOT)

        path = get_datahandlerclass(fmt)._pair_data_filename(
            datadir, "BTC/USDT", "5m", CandleType.SPOT
        )
        written.append(
            {
                "format": fmt,
                "path": str(path).replace("\\", "/"),
                "filename": path.name,
                "size": path.stat().st_size,
                "columns": list(pd.read_parquet(path).columns)
                if fmt == "parquet"
                else None,
            }
        )
    return written


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)

    manifest = {
        "_source": (
            "freqtrade IDataHandler(_pair_data_filename/_pair_trades_filename/"
            "timeframe_to_file) + 各 datahandler.ohlcv_store"
        ),
        "_note": "由 scripts/oracle/gen_data_files_fixture.py 生成；请勿手工编辑",
        "ohlcv": [
            {
                "ts_ms": START_TS_MS + i * 60_000,
                "open": 100.0 + i,
                "high": 101.0 + i,
                "low": 99.0 + i,
                "close": 100.5 + i,
                "volume": 10.0,
            }
            for i in range(COUNT)
        ],
        "naming_matrix": naming_matrix(),
        "trades_naming": trades_naming(),
        "written_files": write_formats(),
    }

    (OUT / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"已写入 {OUT}/manifest.json")
    print("\n=== 命名矩阵 ===")
    for row in manifest["naming_matrix"]:
        print(f"  {row['pair']:16} {row['timeframe']:4} {row['candle_type_value']:14} -> {row['path']}")
    print("\n=== trades 命名 ===")
    for row in manifest["trades_naming"]:
        print(f"  {row['trading_mode']:8} -> {row['path']}")
    print("\n=== 写出的文件 ===")
    for row in manifest["written_files"]:
        print(f"  {row['format']:8} {row['filename']:24} {row['size']:6} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
