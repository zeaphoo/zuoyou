#!/usr/bin/env python3
"""
06 - 策略系统对比
对比 Freqtrade 和 Zuoyou-Trade 的策略系统
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("📈 策略系统对比")

# =============================================================================
# 1. 策略核心
# =============================================================================
print_section("1. 策略核心接口")

features = {
    "策略接口/基类": {
        "Freqtrade": "✅ 已实现 (IStrategy 抽象类)",
        "Zuoyou": "✅ 已实现 (strategy/interface.rs)",
    },
    "策略解析器": {
        "Freqtrade": "✅ 已实现 (StrategyResolver)",
        "Zuoyou": "✅ 已实现 (strategy/resolver.rs)",
    },
    "策略参数定义": {
        "Freqtrade": "✅ 已实现 (strategy parameters)",
        "Zuoyou": "✅ 已实现 (strategy/parameters.rs)",
    },
    "策略包装器": {
        "Freqtrade": "✅ 已实现 (strategy wrapper)",
        "Zuoyou": "✅ 已实现 (strategy/wrapper.rs)",
    },
    "策略辅助函数": {
        "Freqtrade": "✅ 已实现 (helper methods)",
        "Zuoyou": "✅ 已实现 (strategy/helper.rs)",
    },
    "示例策略": {
        "Freqtrade": "✅ 已实现 (templates/)",
        "Zuoyou": "✅ 已实现 (sample_strategy.rs)",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 策略功能
# =============================================================================
print_section("2. 策略功能")

strategy_funcs = {
    "populate_indicators (指标计算)": {
        "Freqtrade": "✅ 已实现 (Pandas DataFrame)",
        "Zuoyou": "✅ 已实现",
    },
    "populate_entry_trend (入场信号)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现",
    },
    "populate_exit_trend (出场信号)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现",
    },
    "custom_entry_price (自定义入场价)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "⚠️  部分实现",
    },
    "custom_exit_price (自定义出场价)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "⚠️  部分实现",
    },
    "custom_stoploss (动态止损)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现",
    },
    "custom_exit (自定义出场逻辑)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "⚠️  部分实现",
    },
    "confirm_trade_entry (入场确认)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "⚠️  部分实现",
    },
    "confirm_trade_exit (出场确认)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "⚠️  部分实现",
    },
    "informative_pairs (信息性交易对)": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (informative.rs)",
    },
    "策略验证": {
        "Freqtrade": "✅ 已实现 (strategy validation)",
        "Zuoyou": "✅ 已实现 (strategy/validation.rs)",
    },
    "策略更新": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (strategy/updater.rs)",
    },
}

for name, val in strategy_funcs.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, strategy_funcs]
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
print(f"  1. Freqtrade 使用 Python + Pandas，策略编写更灵活直观")
print(f"  2. Zuoyou 使用 Rust，策略执行性能更高但编写门槛更高")
print(f"  3. Freqtrade 策略自定义钩子函数更丰富(custom_entry/exit_price, confirm_trade)")
print(f"  4. 两者策略核心架构相似(接口+解析器+包装器+辅助函数)")
