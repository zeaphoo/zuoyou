#!/usr/bin/env python3
"""
03 - 回测引擎功能对比
对比 Freqtrade 和 Zuoyou-Trade 的回测功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("🔬 回测引擎功能对比")

# =============================================================================
# 1. 回测核心引擎
# =============================================================================
print_section("1. 回测核心引擎")

features = {
    "回测引擎": {
        "Freqtrade": "✅ 已实现 (Backtesting 类)",
        "Zuoyou": "✅ 已实现 (BacktestEngine)",
    },
    "回测数据提供者": {
        "Freqtrade": "✅ 已实现 (DataProvider for backtest)",
        "Zuoyou": "✅ 已实现 (BacktestDataProvider)",
    },
    "回测执行器": {
        "Freqtrade": "✅ 已实现 (backtesting.py 执行循环)",
        "Zuoyou": "✅ 已实现 (BacktestExecutionHandler)",
    },
    "回测结果统计": {
        "Freqtrade": "✅ 已实现 (BacktestResult)",
        "Zuoyou": "✅ 已实现 (BacktestStats, BacktestResult)",
    },
    "回测交易记录": {
        "Freqtrade": "✅ 已实现 (Trade records)",
        "Zuoyou": "✅ 已实现 (TradeRecord)",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 高级回测功能
# =============================================================================
print_section("2. 高级回测功能")

advanced = {
    "多时间框架回测": {
        "Freqtrade": "✅ 已实现 (informative pairs)",
        "Zuoyou": "✅ 已实现 (MultiTimeframeConfig, MultiTimeframeData)",
    },
    "仓位叠加(Position Stacking)": {
        "Freqtrade": "✅ 已实现 (--eps 参数)",
        "Zuoyou": "✅ 已实现 (PositionStackingConfig, PositionStackTracker)",
    },
    "回测缓存": {
        "Freqtrade": "✅ 已实现 (backtest_caching.py)",
        "Zuoyou": "✅ 已实现 (BacktestCacheManager)",
    },
    "订单精度模拟": {
        "Freqtrade": "✅ 已实现 (订单精度处理)",
        "Zuoyou": "✅ 已实现 (PrecisionOrderSimulator)",
    },
    "回测进度报告": {
        "Freqtrade": "✅ 已实现 (bt_progress.py, Rich 进度条)",
        "Zuoyou": "✅ 已实现 (BacktestProgressReporter)",
    },
    "回测结果对比": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (BacktestResultComparator)",
    },
    "拒绝信号追踪": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (RejectedSignalTracker)",
    },
    "信号K线追踪": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (SignalCandleTracker)",
    },
    "时段分解(Day/Week/Month)": {
        "Freqtrade": "✅ 已实现 (optimize_reports)",
        "Zuoyou": "✅ 已实现 (DayBreakdown, WeekBreakdown, MonthBreakdown)",
    },
    "回测数据时间范围分析": {
        "Freqtrade": "✅ 已实现 (get_timerange)",
        "Zuoyou": "⚠️  部分实现",
    },
}

for name, val in advanced.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 回测报告与导出
# =============================================================================
print_section("3. 回测报告与导出")

reports = {
    "回测报告生成": {
        "Freqtrade": "✅ 已实现 (optimize_reports/)",
        "Zuoyou": "✅ 已实现 (optimize/reports.rs)",
    },
    "JSON 报告导出": {
        "Freqtrade": "✅ 已实现 (export 功能)",
        "Zuoyou": "✅ 已实现 (optimize/export.rs)",
    },
    "表格化输出": {
        "Freqtrade": "✅ 已实现 (Rich 表格)",
        "Zuoyou": "✅ 已实现",
    },
    "详细交易列表输出": {
        "Freqtrade": "✅ 已实现 (--export trades)",
        "Zuoyou": "⚠️  部分实现",
    },
}

for name, val in reports.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 4. 回测运行模式
# =============================================================================
print_section("4. 回测运行模式")

modes = {
    "单次回测": {
        "Freqtrade": "✅ 已实现 (freqtrade backtesting)",
        "Zuoyou": "✅ 已实现",
    },
    "多策略回测": {
        "Freqtrade": "✅ 已实现 (compare strategy results)",
        "Zuoyou": "✅ 已实现 (optimize/multi_strategy.rs)",
    },
    "回测 API 端点": {
        "Freqtrade": "✅ 已实现 (api_server/backtesting endpoint)",
        "Zuoyou": "✅ 已实现 (api_server/routes/backtest.rs)",
    },
    "Dry-Run 模式": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (dry_run.rs)",
    },
}

for name, val in modes.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, advanced, reports, modes]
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
print(f"  1. Zuoyou 在高级回测功能上表现出色: 回测结果对比、拒绝信号追踪等独有功能")
print(f"  2. Freqtrade 的回测生态系统更成熟(进度条、报告格式等)")
print(f"  3. Zuoyou 回测引擎功能覆盖率很高，核心功能均已实现")
print(f"  4. Zuoyou 使用 Rust 实现，回测执行速度可能更快")
