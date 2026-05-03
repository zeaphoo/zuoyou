#!/usr/bin/env python3
"""
02 - 交易所接口功能对比
对比 Freqtrade 和 Zuoyou-Trade 的交易所连接、订单管理等功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("🔄 交易所接口功能对比")

# =============================================================================
# 1. 基础交易所功能
# =============================================================================
print_section("1. 基础交易所功能")

features = {
    "统一交易所接口": {
        "Freqtrade": "✅ 已实现 (Exchange 基类 + 子类继承)",
        "Zuoyou": "✅ 已实现 (Exchange trait + CcxtAdapter)",
    },
    "交易所解析器/加载器": {
        "Freqtrade": "✅ 已实现 (ExchangeResolver)",
        "Zuoyou": "✅ 已实现 (ExchangeResolver)",
    },
    "CCXT 集成": {
        "Freqtrade": "✅ 已实现 (Python CCXT 库)",
        "Zuoyou": "✅ 已实现 (ccxt-rust 自研绑定)",
    },
    "市场数据获取(get_markets)": {
        "Freqtrade": "✅ 已实现 (get_markets, 支持过滤)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "交易对精度信息": {
        "Freqtrade": "✅ 已实现 (precision, limits)",
        "Zuoyou": "✅ 已实现 (ccxt_converter)",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. OHLCV/K线功能
# =============================================================================
print_section("2. OHLCV / K线功能")

ohlcv = {
    "获取K线数据": {
        "Freqtrade": "✅ 已实现 (fetch_ohlcv)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter::fetch_ohlcv)",
    },
    "历史K线批量获取": {
        "Freqtrade": "✅ 已实现 (get_historic_ohlcv, 自动分页)",
        "Zuoyou": "✅ 已实现 (自动循环分页)",
    },
    "K线数量限制查询": {
        "Freqtrade": "✅ 已实现 (ohlcv_candle_limit)",
        "Zuoyou": "❌ 未实现",
    },
    "时间周期验证": {
        "Freqtrade": "✅ 已实现 (validate_timeframes)",
        "Zuoyou": "❌ 未实现",
    },
    "最新K线刷新": {
        "Freqtrade": "✅ 已实现 (refresh_latest_ohlcv, 并行获取多pair)",
        "Zuoyou": "❌ 未实现",
    },
}

for name, val in ohlcv.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 订单功能
# =============================================================================
print_section("3. 订单功能")

order = {
    "创建订单": {
        "Freqtrade": "✅ 已实现 (create_order)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "查询订单状态": {
        "Freqtrade": "✅ 已实现 (get_order)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "取消订单": {
        "Freqtrade": "✅ 已实现 (cancel_order)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "查询开放订单": {
        "Freqtrade": "✅ 已实现 (fetch_open_orders)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "订单历史查询": {
        "Freqtrade": "✅ 已实现 (fetch_orders)",
        "Zuoyou": "✅ 已实现 (CcxtAdapter)",
    },
    "限价单/市价单": {
        "Freqtrade": "✅ 已实现 (limit/market order)",
        "Zuoyou": "✅ 已实现",
    },
    "止损/止盈单": {
        "Freqtrade": "✅ 已实现 (stoploss, takeprofit)",
        "Zuoyou": "⚠️  部分实现 (依赖交易所支持)",
    },
}

for name, val in order.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 4. 高级交易功能
# =============================================================================
print_section("4. 高级交易功能")

advanced = {
    "杠杆交易": {
        "Freqtrade": "✅ 已实现 (leverage/ 模块，支持倍数设置)",
        "Zuoyou": "✅ 已实现 (leverage_calculator.rs)",
    },
    "期货/合约模式": {
        "Freqtrade": "✅ 已实现 (TradingMode.FUTURES)",
        "Zuoyou": "✅ 已实现 (trading_mode 配置)",
    },
    "资金费率获取": {
        "Freqtrade": "✅ 已实现 (fetch_funding_rate)",
        "Zuoyou": "✅ 已实现 (funding_rate.rs)",
    },
    "订单簿(OrderBook)获取": {
        "Freqtrade": "✅ 已实现 (fetch_order_book)",
        "Zuoyou": "✅ 已实现 (orderbook.rs)",
    },
    "WebSocket 实时数据": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (websocket.rs, exchange/websocket.rs)",
    },
    "交易所特性检测": {
        "Freqtrade": "✅ 已实现 (get_option, exchange capabilities)",
        "Zuoyou": "✅ 已实现 (features.rs)",
    },
}

for name, val in advanced.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 5. 账户与余额
# =============================================================================
print_section("5. 账户与余额")

balance = {
    "余额查询": {
        "Freqtrade": "✅ 已实现 (get_balances)",
        "Zuoyou": "✅ 已实现 (WalletManager)",
    },
    "可用余额计算": {
        "Freqtrade": "✅ 已实现 (available balance)",
        "Zuoyou": "✅ 已实现 (wallet/manager.rs)",
    },
    "Dry-Run 模拟钱包": {
        "Freqtrade": "✅ 已实现 (dry_run_wallet)",
        "Zuoyou": "✅ 已实现 (dry_run_wallet.rs)",
    },
}

for name, val in balance.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 6. Trades 交易历史
# =============================================================================
print_section("6. Trades 交易历史")

trades = {
    "获取历史成交": {
        "Freqtrade": "✅ 已实现 (get_historic_trades)",
        "Zuoyou": "✅ 已实现 (trades.rs)",
    },
    "增量获取 Trades": {
        "Freqtrade": "✅ 已实现 (from_id 分页)",
        "Zuoyou": "⚠️  部分实现",
    },
}

for name, val in trades.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, ohlcv, order, advanced, balance, trades]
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
print(f"  1. Zuoyou 独有优势: 支持 WebSocket 实时数据推送 (Freqtrade 不支持)")
print(f"  2. Freqtrade 在 OHLCV 获取上更成熟(并行获取、自动分页、时间周期验证)")
print(f"  3. Freqtrade 有更完善的交易所特性检测机制")
print(f"  4. Zuoyou 使用 Rust + ccxt-rust 实现，性能更优但功能覆盖度略低")
