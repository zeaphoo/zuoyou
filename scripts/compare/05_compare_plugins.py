#!/usr/bin/env python3
"""
05 - 插件系统 (Pairlist / Protection) 对比
对比 Freqtrade 和 Zuoyou-Trade 的插件系统
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("🔌 插件系统 (Pairlist / Protection) 对比")

# =============================================================================
# 1. Pairlist (交易对列表) 插件
# =============================================================================
print_section("1. Pairlist 交易对列表插件")

pairlist_plugins = {
    "StaticPairList (静态列表)": {
        "Freqtrade": "✅ 已实现 (StaticPairList.py)",
        "Zuoyou": "✅ 已实现 (static_list.rs)",
    },
    "VolumePairList (成交量排序)": {
        "Freqtrade": "✅ 已实现 (VolumePairList.py)",
        "Zuoyou": "✅ 已实现 (volume_list.rs)",
    },
    "PercentChangePairList (涨跌幅排序)": {
        "Freqtrade": "✅ 已实现 (PercentChangePairList.py)",
        "Zuoyou": "✅ 已实现 (percent_change.rs)",
    },
    "RemotePairList (远程列表)": {
        "Freqtrade": "✅ 已实现 (RemotePairList.py)",
        "Zuoyou": "✅ 已实现 (remote.rs)",
    },
    "ProducerPairList (生产者模式)": {
        "Freqtrade": "✅ 已实现 (ProducerPairList.py)",
        "Zuoyou": "✅ 已实现 (producer.rs)",
    },
    "RangeStabilityPairList (价格稳定度)": {
        "Freqtrade": "✅ 已实现 (rangestabilityfilter.py)",
        "Zuoyou": "✅ 已实现 (range_stability.rs)",
    },
    "MarketCapPairList (市值排序)": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (market_cap.rs)",
    },
    "CrossMarketPairList (跨市场)": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (cross_market.rs)",
    },
    "AdvancedPairList (高级列表)": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (advanced_pairlist.rs)",
    },
    "OffsetPairList (偏移列表)": {
        "Freqtrade": "✅ 已实现 (OffsetFilter.py)",
        "Zuoyou": "❌ 未实现",
    },
    "Pairlist 管理器": {
        "Freqtrade": "✅ 已实现 (PluginManager)",
        "Zuoyou": "✅ 已实现 (pairlist_impl/manager.rs)",
    },
    "Pairlist 接口定义": {
        "Freqtrade": "✅ 已实现 (IPairList.py)",
        "Zuoyou": "✅ 已实现 (ipairlist.rs, interface.rs)",
    },
    "Pairlist 生成器": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (pairlist/generator.rs)",
    },
    "Pairlist 解析器": {
        "Freqtrade": "✅ 已实现 (PairListResolver)",
        "Zuoyou": "✅ 已实现 (resolvers/pairlist_resolver.rs)",
    },
}

for name, val in pairlist_plugins.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. Pairlist 过滤器
# =============================================================================
print_section("2. Pairlist 过滤器")

filters = {
    "PrecisionFilter (精度过滤)": {
        "Freqtrade": "✅ 已实现 (PrecisionFilter.py)",
        "Zuoyou": "✅ 已实现 (filters.rs)",
    },
    "PriceFilter (价格过滤)": {
        "Freqtrade": "✅ 已实现 (PriceFilter.py)",
        "Zuoyou": "✅ 已实现 (filters.rs)",
    },
    "SpreadFilter (价差过滤)": {
        "Freqtrade": "✅ 已实现 (SpreadFilter.py)",
        "Zuoyou": "✅ 已实现 (filters.rs)",
    },
    "VolatilityFilter (波动率过滤)": {
        "Freqtrade": "✅ 已实现 (VolatilityFilter.py)",
        "Zuoyou": "✅ 已实现 (filters.rs)",
    },
    "AgeFilter (上市时间过滤)": {
        "Freqtrade": "✅ 已实现 (AgeFilter.py)",
        "Zuoyou": "❌ 未实现",
    },
    "DelistFilter (下架过滤)": {
        "Freqtrade": "✅ 已实现 (DelistFilter.py)",
        "Zuoyou": "❌ 未实现",
    },
    "ShuffleFilter (随机打乱)": {
        "Freqtrade": "✅ 已实现 (ShuffleFilter.py)",
        "Zuoyou": "⚠️  部分实现 (filters_extended.rs)",
    },
    "PerformanceFilter (性能过滤)": {
        "Freqtrade": "✅ 已实现 (PerformanceFilter.py)",
        "Zuoyou": "❌ 未实现",
    },
    "FullTradesFilter": {
        "Freqtrade": "✅ 已实现 (FullTradesFilter.py)",
        "Zuoyou": "❌ 未实现",
    },
    "高级过滤器": {
        "Freqtrade": "⚠️  部分实现",
        "Zuoyou": "✅ 已实现 (advanced_filters.rs, filters_extended.rs, additional_filters.rs)",
    },
}

for name, val in filters.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. Protection (保护) 插件
# =============================================================================
print_section("3. Protection 保护插件")

protections = {
    "CooldownPeriod (冷却期)": {
        "Freqtrade": "✅ 已实现 (CooldownPeriod.py)",
        "Zuoyou": "✅ 已实现 (cooldown.rs)",
    },
    "StoplossGuard (止损保护)": {
        "Freqtrade": "✅ 已实现 (StoplossGuard.py)",
        "Zuoyou": "✅ 已实现 (stoploss_guard.rs)",
    },
    "MaxDrawdown (最大回撤)": {
        "Freqtrade": "✅ 已实现 (MaxDrawdown.py)",
        "Zuoyou": "✅ 已实现 (max_drawdown.rs)",
    },
    "LowProfit (低利润保护)": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (low_profit.rs)",
    },
    "StopDuration (停止持续时间)": {
        "Freqtrade": "✅ 已实现 (StoplossGuard with stop_duration)",
        "Zuoyou": "✅ 已实现 (stop_duration.rs)",
    },
    "Protection 接口": {
        "Freqtrade": "✅ 已实现 (IProtection.py)",
        "Zuoyou": "✅ 已实现 (iprotection.rs, interface.rs)",
    },
    "Protection 管理器": {
        "Freqtrade": "✅ 已实现 (ProtectionManager)",
        "Zuoyou": "✅ 已实现 (protection_impl/manager.rs)",
    },
    "Protection 解析器": {
        "Freqtrade": "✅ 已实现 (ProtectionResolver)",
        "Zuoyou": "✅ 已实现 (resolvers/protection_resolver.rs)",
    },
    "高级保护": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (advanced_protections.rs)",
    },
}

for name, val in protections.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [pairlist_plugins, filters, protections]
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
print(f"  1. Zuoyou 独有 Pairlist: MarketCap, CrossMarket, AdvancedPairList, 生成器")
print(f"  2. Freqtrade 独有 Pairlist: OffsetPairList")
print(f"  3. Freqtrade 独有过滤器: AgeFilter, DelistFilter, PerformanceFilter, FullTradesFilter")
print(f"  4. Zuoyou 独有保护: LowProfit, StopDuration, AdvancedProtections")
print(f"  5. Zuoyou 在过滤器方面实现更丰富(advanced_filters, filters_extended, additional_filters)")
print(f"  6. 两者核心插件系统架构相似(接口+实现+管理器+解析器)")
