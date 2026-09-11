#!/usr/bin/env python3
"""从 **freqtrade 自己的代码** 生成 timeframe 夹具（oracle）。

不是复述规则，而是直接调用 freqtrade 的实现：

- 解析层：`freqtrade.exchange.exchange_utils_timeframe.timeframe_to_msecs`
  （它内部调用 `ccxt.Exchange.parse_timeframe`，与 freqtrade 生产路径完全一致）
- 校验层：freqtrade `exchange/exchange.py:796-801` 的规则
  `timeframe_to_minutes(timeframe) < 1` → `ConfigurationError`。
  这里用 freqtrade 的 `timeframe_to_minutes` 计算，避免自己复述。

用法（仓库根目录）：

    .venv/bin/python scripts/oracle/gen_timeframe_fixture.py

产物：`crates/zuoyou-trade/tests/fixtures/timeframe_ccxt.json`
Rust 侧由 `crates/zuoyou-trade/tests/oracle_timeframe.rs` 读取并逐条比对。
**改动本脚本后必须重跑该测试。**
"""

import json
import pathlib
import sys

from freqtrade.exchange.exchange_utils_timeframe import (
    timeframe_to_msecs,
    timeframe_to_minutes,
    timeframe_to_seconds,
)

CASES = [
    # 合法（秒级：解析层合法，但 freqtrade 校验层会拒绝）
    "1s", "30s",
    # 合法（分钟级及以上）
    "1m", "3m", "5m", "15m", "30m",
    "1h", "2h", "4h", "6h", "8h", "12h",
    "1d", "3d", "1w", "1M", "1y",
    # 大小写变体（ccxt 不支持大写单位）
    "1H", "1D", "1W", "1Y",
    # 别名猜测（本项目曾误当作「分的别名」）
    "1t",
    # 非法 / 边界
    "", "m", "abc", "5", "5x", "0m", "-5m", "1.5m", " 5m", "5m ",
]

OUT = pathlib.Path("crates/zuoyou-trade/tests/fixtures/timeframe_ccxt.json")


def probe(tf: str) -> dict:
    row: dict = {"input": tf}

    try:
        row["ft_seconds"] = timeframe_to_seconds(tf)
        row["ft_msecs"] = timeframe_to_msecs(tf)
        row["ft_error"] = None
    except Exception as exc:  # noqa: BLE001
        row["ft_seconds"] = None
        row["ft_msecs"] = None
        row["ft_error"] = type(exc).__name__

    # freqtrade 校验规则：>= 1 分钟
    try:
        row["ft_min_duration_ok"] = timeframe_to_minutes(tf) >= 1
    except Exception:  # noqa: BLE001
        row["ft_min_duration_ok"] = False

    return row


def main() -> int:
    rows = [probe(tf) for tf in CASES]

    OUT.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "_source": (
            "freqtrade.exchange.exchange_utils_timeframe."
            "timeframe_to_msecs / timeframe_to_minutes"
        ),
        "_note": (
            "由 scripts/oracle/gen_timeframe_fixture.py 生成；"
            "请勿手工编辑，改动请改脚本后重跑"
        ),
        "cases": rows,
    }
    OUT.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"已写入 {OUT}（{len(rows)} 条）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
