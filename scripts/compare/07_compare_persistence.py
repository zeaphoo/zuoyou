#!/usr/bin/env python3
"""
07 - 持久化/数据库对比
对比 Freqtrade 和 Zuoyou-Trade 的数据持久化功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("💾 持久化/数据库对比")

# =============================================================================
# 1. 数据库核心
# =============================================================================
print_section("1. 数据库核心")

features = {
    "SQLite 支持": {
        "Freqtrade": "✅ 已实现 (SQLAlchemy + SQLite)",
        "Zuoyou": "✅ 已实现 (SQLite via rusqlite)",
    },
    "数据库迁移": {
        "Freqtrade": "✅ 已实现 (Alembic migrations)",
        "Zuoyou": "✅ 已实现 (migrations.rs)",
    },
    "高级持久化": {
        "Freqtrade": "⚠️  部分实现",
        "Zuoyou": "✅ 已实现 (advanced_persistence.rs)",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 数据模型
# =============================================================================
print_section("2. 数据模型")

models = {
    "Trade (交易记录)": {
        "Freqtrade": "✅ 已实现 (Trade model)",
        "Zuoyou": "✅ 已实现 (trade.rs)",
    },
    "Order (订单记录)": {
        "Freqtrade": "✅ 已实现 (Order model)",
        "Zuoyou": "✅ 已实现 (order.rs)",
    },
    "PairLock (交易对锁定)": {
        "Freqtrade": "✅ 已实现 (PairLock model)",
        "Zuoyou": "✅ 已实现 (pairlock.rs)",
    },
    "PairLock 中间件": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (pairlock_middleware.rs)",
    },
    "自定义数据存储": {
        "Freqtrade": "⚠️  部分实现",
        "Zuoyou": "✅ 已实现 (custom_data.rs)",
    },
}

for name, val in models.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 键值存储
# =============================================================================
print_section("3. 键值存储")

kv = {
    "键值存储": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (kvstore.rs)",
    },
    "存储模块": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (storage/mod.rs)",
    },
}

for name, val in kv.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, models, kv]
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
print(f"  1. Zuoyou 独有: 键值存储(KVStore)、PairLock中间件、自定义数据存储、高级持久化")
print(f"  2. Freqtrade 使用 SQLAlchemy ORM 抽象层，支持多种数据库后端")
print(f"  3. 两者都支持数据库迁移机制")
print(f"  4. 核心数据模型(Trade/Order/PairLock)两者均已实现")
