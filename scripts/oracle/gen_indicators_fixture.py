#!/usr/bin/env python3
"""从 freqtrade 生态的**权威指标实现**（talib）生成夹具。

freqtrade 自身不实现技术指标：官方模板策略使用
`import talib.abstract as ta`（见 `freqtrade/templates/sample_strategy.py:35`）。
因此指标对齐的目标就是 **talib 的输出**。

数据源用 freqtrade 自带的真实测试数据
`.links/freqtrade/tests/testdata/BTC_USDT-5m.feather`（3106 根），
保证两侧吃的是同一份输入。

用法（仓库根目录）：

    .venv/bin/python scripts/oracle/gen_indicators_fixture.py

产物：`crates/zuoyou-trade/tests/fixtures/indicators_talib.json`
Rust 侧 `crates/zuoyou-trade/tests/oracle_indicators.rs` 读取并逐点比对。
"""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[2]
CHECKOUT = ROOT / ".links" / "freqtrade"
if CHECKOUT.is_dir():
    sys.path.insert(0, str(CHECKOUT))

import talib.abstract as ta  # noqa: E402
import pandas_ta as pta  # noqa: E402

SRC = CHECKOUT / "tests/testdata/BTC_USDT-5m.feather"
OUT = ROOT / "crates/zuoyou-trade/tests/fixtures/indicators_talib.json"

# 与 zuoyou `src/strategy/helper.rs` 暴露的参数保持一致
PARAMS = {
    "sma_period": 30,
    "ema_period": 30,
    "rsi_period": 14,
    "macd_fast": 12,
    "macd_slow": 26,
    "macd_signal": 9,
    "bb_period": 20,
    "bb_std": 2.0,
    "atr_period": 14,
}


def clean(series) -> list:
    """NaN/Inf → null（talib 的预热期为 NaN）。接受 Series 或 ndarray。"""
    arr = np.asarray(series, dtype="float64")
    return [None if not np.isfinite(v) else round(float(v), 10) for v in arr]


def main() -> int:
    if not SRC.exists():
        print(f"缺少数据源：{SRC}", file=sys.stderr)
        return 1

    df = pd.read_feather(SRC)
    df["date"] = pd.to_datetime(df["date"], utc=True)

    # --- talib（权威） ---
    talib_out = {
        "sma": clean(ta.SMA(df["close"], timeperiod=PARAMS["sma_period"])),
        "ema": clean(ta.EMA(df["close"], timeperiod=PARAMS["ema_period"])),
        "rsi": clean(ta.RSI(df["close"], timeperiod=PARAMS["rsi_period"])),
    }
    macd, macd_signal, macd_hist = ta.MACD(
        df["close"],
        fastperiod=PARAMS["macd_fast"],
        slowperiod=PARAMS["macd_slow"],
        signalperiod=PARAMS["macd_signal"],
    )
    talib_out["macd"] = clean(macd)
    talib_out["macd_signal"] = clean(macd_signal)
    talib_out["macd_hist"] = clean(macd_hist)

    bb_upper, bb_middle, bb_lower = ta.BBANDS(
        df["close"],
        timeperiod=PARAMS["bb_period"],
        nbdevup=PARAMS["bb_std"],
        nbdevdn=PARAMS["bb_std"],
    )
    talib_out["bb_upper"] = clean(bb_upper)
    talib_out["bb_middle"] = clean(bb_middle)
    talib_out["bb_lower"] = clean(bb_lower)

    talib_out["atr"] = clean(
        ta.ATR(df["high"], df["low"], df["close"], timeperiod=PARAMS["atr_period"])
    )

    # --- pandas_ta（参考，用于判断"换库会不会不同"） ---
    pta_out = {
        "rsi": clean(pta.rsi(df["close"], length=PARAMS["rsi_period"])),
        "atr": clean(pta.atr(df["high"], df["low"], df["close"], length=PARAMS["atr_period"])),
    }

    payload = {
        "_source": (
            "talib（freqtrade 官方模板策略所用库，sample_strategy.py:35）；"
            "输入为 freqtrade tests/testdata/BTC_USDT-5m.feather"
        ),
        "_note": "由 scripts/oracle/gen_indicators_fixture.py 生成；请勿手工编辑",
        "params": PARAMS,
        "candles": df.shape[0],
        "ohlcv_tail": [
            {
                "ts_ms": int(pd.Timestamp(d).timestamp() * 1000),
                "open": float(o),
                "high": float(h),
                "low": float(l),
                "close": float(c),
                "volume": float(v),
            }
            for d, o, h, l, c, v in df.tail(3).itertuples(index=False, name=None)
        ],
        "talib": talib_out,
        "pandas_ta": pta_out,
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(payload, separators=(",", ":")), encoding="utf-8")

    size_kb = OUT.stat().st_size / 1024
    print(f"已写入 {OUT}（{df.shape[0]} 根，{size_kb:.0f} KB）")

    # 顺便报告 talib 预热期的 NaN 个数，供 Rust 侧跳过
    print("\n指标预热期（talib 返回 NaN 的点数）：")
    for name, vals in talib_out.items():
        n = sum(1 for v in vals if v is None)
        print(f"  {name:12} 前 {n} 点为 NaN")

    # talib vs pandas_ta 的差异（回答"换个库结果会不会不同"）
    print("\ntalib vs pandas_ta 的最大绝对差：")
    for name in ("rsi", "atr"):
        a = np.array([np.nan if v is None else v for v in talib_out[name]], dtype="float64")
        b = np.array([np.nan if v is None else v for v in pta_out[name]], dtype="float64")
        mask = np.isfinite(a) & np.isfinite(b)
        diff = np.abs(a[mask] - b[mask]).max() if mask.any() else float("nan")
        print(f"  {name:12} {diff:.10f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
