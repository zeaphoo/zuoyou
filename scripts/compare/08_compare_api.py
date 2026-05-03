#!/usr/bin/env python3
"""
08 - RPC/API 接口对比
对比 Freqtrade 和 Zuoyou-Trade 的 REST API 和 RPC 功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("🌐 RPC/API 接口对比")

# =============================================================================
# 1. API 核心
# =============================================================================
print_section("1. API 核心")

features = {
    "REST API 服务器": {
        "Freqtrade": "✅ 已实现 (api_server, Flask/FastAPI)",
        "Zuoyou": "✅ 已实现 (api_server/server.rs, Axum)",
    },
    "API 认证": {
        "Freqtrade": "✅ 已实现 (JWT / Basic Auth)",
        "Zuoyou": "✅ 已实现 (api_server/auth.rs)",
    },
    "WebSocket 支持": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (api_server/websocket.rs)",
    },
    "高级 API": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (api_server/advanced_api.rs)",
    },
    "API Schema 定义": {
        "Freqtrade": "✅ 已实现 (ft_types/)",
        "Zuoyou": "✅ 已实现 (api_server/schemas.rs)",
    },
    "RPC 管理器": {
        "Freqtrade": "✅ 已实现 (rpc/manager.py)",
        "Zuoyou": "✅ 已实现 (rpc/manager.rs)",
    },
    "RPC 类型定义": {
        "Freqtrade": "✅ 已实现 (rpc/types.py)",
        "Zuoyou": "✅ 已实现 (rpc/types.rs)",
    },
    "法币转换": {
        "Freqtrade": "✅ 已实现 (fiat_convert.py)",
        "Zuoyou": "❌ 未实现",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. API 路由
# =============================================================================
print_section("2. API 路由")

routes = {
    "交易相关 API": {
        "Freqtrade": "✅ 已实现 (/trades, /orders, /open_trades 等)",
        "Zuoyou": "✅ 已实现 (routes/trading.rs)",
    },
    "数据相关 API": {
        "Freqtrade": "✅ 已实现 (/pair_candles, /pair_history 等)",
        "Zuoyou": "✅ 已实现 (routes/data.rs)",
    },
    "回测相关 API": {
        "Freqtrade": "✅ 已实现 (/backtest 端点)",
        "Zuoyou": "✅ 已实现 (routes/backtest.rs)",
    },
    "Pairlist API": {
        "Freqtrade": "✅ 已实现 (/pairlists/available 等)",
        "Zuoyou": "✅ 已实现 (routes/pairlist.rs)",
    },
    "系统信息 API": {
        "Freqtrade": "✅ 已实现 (/status, /version, /show_config 等)",
        "Zuoyou": "✅ 已实现 (routes/system.rs)",
    },
    "V1 版本 API": {
        "Freqtrade": "✅ 已实现 (/api/v1/)",
        "Zuoyou": "✅ 已实现 (routes/v1.rs)",
    },
    "路由管理": {
        "Freqtrade": "✅ 已实现 (api_server/routes)",
        "Zuoyou": "✅ 已实现 (routes/mod.rs)",
    },
}

for name, val in routes.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, routes]
implemented = 0
partial = 0
not_impl = 0

for group in all_features:
    for _, val in group.items():
        zy = val['Zuoyou']
        if '✅' in zy and '部分' not in zy:
            implemented += 1
        elif '部分' in zy or '⚠' in zy:
            partial += 1
        else:
            not_impl += 1

total = implemented + partial + not_impl
print_summary(implemented, partial, not_impl, total)

print(f"\n{Colors.BOLD}{Colors.RED}📌 关键差距分析:{Colors.RESET}")
print(f"  1. Zuoyou 独有: WebSocket 支持、高级 API 端点")
print(f"  2. Freqtrade 独有: 法币转换 API")
print(f"  3. 核心 API 路由(交易/数据/回测/系统)两者均已实现")
print(f"  4. Zuoyou 使用 Axum (Rust 异步框架)，性能更优")
print(f"  5. Freqtrade 使用 Flask/FastAPI (Python)，生态更丰富")
