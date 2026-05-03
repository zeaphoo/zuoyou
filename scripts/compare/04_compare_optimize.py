#!/usr/bin/env python3
"""
04 - 参数优化 (Hyperopt) 功能对比
对比 Freqtrade 和 Zuoyou-Trade 的参数优化功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("⚡ 参数优化 (Hyperopt) 功能对比")

# =============================================================================
# 1. Hyperopt 核心引擎
# =============================================================================
print_section("1. Hyperopt 核心引擎")

features = {
    "Hyperopt 优化框架": {
        "Freqtrade": "✅ 已实现 (hyperopt/hyperopt.py, Optuna)",
        "Zuoyou": "✅ 已实现 (optimize/hyperopt.rs)",
    },
    "搜索空间定义": {
        "Freqtrade": "✅ 已实现 (space/, Int/Real/Categorical)",
        "Zuoyou": "✅ 已实现 (hyperopt_params.rs)",
    },
    "优化参数传递": {
        "Freqtrade": "✅ 已实现 (ROI, Stoploss, Trailing, Protection)",
        "Zuoyou": "✅ 已实现",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 优化损失函数
# =============================================================================
print_section("2. 优化损失函数")

loss = {
    "Hyperopt 损失函数框架": {
        "Freqtrade": "✅ 已实现 (hyperopt_loss/, 多种预设)",
        "Zuoyou": "✅ 已实现 (hyperopt_loss.rs, hyperopt_loss_functions.rs)",
    },
    "预设损失函数": {
        "Freqtrade": "✅ 多个预设 (SharpeSortino, OnlyProfit, etc.)",
        "Zuoyou": "✅ 已实现 (hyperopt_loss_functions.rs)",
    },
    "自定义损失函数": {
        "Freqtrade": "✅ 支持 (用户自定义 hyperopt_loss.py)",
        "Zuoyou": "⚠️  部分实现 (需修改代码)",
    },
}

for name, val in loss.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 高级优化功能
# =============================================================================
print_section("3. 高级优化功能")

advanced = {
    "并行优化": {
        "Freqtrade": "✅ 已实现 (--job-workers)",
        "Zuoyou": "✅ 已实现 (hyperopt_parallel.rs)",
    },
    "优化缓存": {
        "Freqtrade": "✅ 已实现 (优化结果缓存)",
        "Zuoyou": "✅ 已实现 (optimize/cache.rs)",
    },
    "高级 Hyperopt": {
        "Freqtrade": "✅ 已实现 (Advanced Hyperopt)",
        "Zuoyou": "✅ 已实现 (advanced_hyperopt.rs)",
    },
    "多策略优化": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (multi_strategy.rs)",
    },
    "前瞻偏差分析": {
        "Freqtrade": "✅ 已实现 (lookahead_analysis.rs)",
        "Zuoyou": "✅ 已实现 (lookahead_analysis.rs)",
    },
    "递归分析": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (recursive_analysis.rs)",
    },
    "优化结果导出": {
        "Freqtrade": "✅ 已实现 (export 功能)",
        "Zuoyou": "✅ 已实现 (optimize/export.rs)",
    },
    "优化报告生成": {
        "Freqtrade": "✅ 已实现 (optimize_reports/)",
        "Zuoyou": "✅ 已实现 (optimize/reports.rs)",
    },
    "优化指标计算": {
        "Freqtrade": "✅ 已实现 (metrics)",
        "Zuoyou": "✅ 已实现 (optimize/metrics.rs)",
    },
}

for name, val in advanced.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, loss, advanced]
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
print(f"  1. Zuoyou 有独有功能: 多策略优化、递归分析")
print(f"  2. Freqtrade 使用 Optuna 作为底层优化引擎，生态更成熟")
print(f"  3. Freqtrade 支持用户自定义损失函数(插件式)，Zuoyou 需修改代码")
print(f"  4. Zuoyou 前瞻偏差分析独立实现，与 Freqtrade 功能对标")
