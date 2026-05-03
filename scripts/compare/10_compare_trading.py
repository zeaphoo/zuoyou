#!/usr/bin/env python3
"""
10 - 交易核心功能对比
对比 Freqtrade 和 Zuoyou-Trade 的实盘交易核心功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("🤖 交易核心功能对比")

# =============================================================================
# 1. 交易 Bot 核心
# =============================================================================
print_section("1. 交易 Bot 核心")

features = {
    "交易 Bot 主循环": {
        "Freqtrade": "✅ 已实现 (freqtradebot.py)",
        "Zuoyou": "✅ 已实现 (trade/core.rs, trade/trade_runner.rs)",
    },
    "状态管理": {
        "Freqtrade": "✅ 已实现 (FreqtradeBot state)",
        "Zuoyou": "✅ 已实现 (trade/state.rs)",
    },
    "启动流程": {
        "Freqtrade": "✅ 已实现 (startup sequence)",
        "Zuoyou": "✅ 已实现 (trade/startup.rs)",
    },
    "工作循环": {
        "Freqtrade": "✅ 已实现 (main loop)",
        "Zuoyou": "✅ 已实现 (trade/worker_loop.rs)",
    },
    "Bot 通知": {
        "Freqtrade": "✅ 已实现 (notification system)",
        "Zuoyou": "✅ 已实现 (trade/bot_notifications.rs)",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 入场管理
# =============================================================================
print_section("2. 入场管理")

entry = {
    "入场信号检测": {
        "Freqtrade": "✅ 已实现 (check entry signal)",
        "Zuoyou": "✅ 已实现",
    },
    "入场执行": {
        "Freqtrade": "✅ 已实现 (execute entry)",
        "Zuoyou": "✅ 已实现 (trading/executor.rs)",
    },
    "订单管理": {
        "Freqtrade": "✅ 已实现 (order management)",
        "Zuoyou": "✅ 已实现 (trading/order_manager.rs)",
    },
    "杠杆计算器": {
        "Freqtrade": "✅ 已实现 (leverage/)",
        "Zuoyou": "✅ 已实现 (trading/leverage_calculator.rs)",
    },
    "Dry-Run 模式": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (trading/dry_run.rs)",
    },
}

for name, val in entry.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 出场管理
# =============================================================================
print_section("3. 出场管理")

exit_mgmt = {
    "出场管理器": {
        "Freqtrade": "✅ 已实现 (exit logic in freqtradebot)",
        "Zuoyou": "✅ 已实现 (trade/exit_manager.rs)",
    },
    "止损出场": {
        "Freqtrade": "✅ 已实现 (stoploss)",
        "Zuoyou": "✅ 已实现",
    },
    "止盈出场": {
        "Freqtrade": "✅ 已实现 (take profit)",
        "Zuoyou": "✅ 已实现",
    },
    "追踪止损": {
        "Freqtrade": "✅ 已实现 (trailing stoploss)",
        "Zuoyou": "⚠️  部分实现",
    },
    "ROI 出场": {
        "Freqtrade": "✅ 已实现 (ROI table)",
        "Zuoyou": "⚠️  部分实现",
    },
}

for name, val in exit_mgmt.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 4. 交易分析
# =============================================================================
print_section("4. 交易分析")

analysis = {
    "交易分析器": {
        "Freqtrade": "✅ 已实现 (analysis tools)",
        "Zuoyou": "✅ 已实现 (trading/analyzer.rs)",
    },
    "性能分析": {
        "Freqtrade": "✅ 已实现 (util/performance)",
        "Zuoyou": "✅ 已实现 (util/performance.rs)",
    },
    "性能指标计算": {
        "Freqtrade": "✅ 已实现 (metrics)",
        "Zuoyou": "✅ 已实现 (data/metrics.rs)",
    },
}

for name, val in analysis.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 5. 钱包管理
# =============================================================================
print_section("5. 钱包管理")

wallet = {
    "钱包管理器": {
        "Freqtrade": "⚠️  部分实现 (内置在 bot 中)",
        "Zuoyou": "✅ 已实现 (wallet/manager.rs, wallet/mod.rs)",
    },
    "Dry-Run 钱包": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (util/dry_run_wallet.rs)",
    },
}

for name, val in wallet.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 6. 消息与通知
# =============================================================================
print_section("6. 消息与通知 (Zuoyou 独有)")

messaging = {
    "消息队列": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (messaging/queue.rs)",
    },
    "消息消费者": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (messaging/consumer.rs)",
    },
    "外部消息消费者": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (messaging/external_consumer.rs)",
    },
    "通知集成": {
        "Freqtrade": "✅ 已实现 (Telegram, Discord, etc.)",
        "Zuoyou": "✅ 已实现 (notifications/integrations.rs)",
    },
}

for name, val in messaging.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 7. 工具函数
# =============================================================================
print_section("7. 工具函数")

utils = {
    "日期时间工具": {
        "Freqtrade": "✅ 已实现 (util/datetime)",
        "Zuoyou": "✅ 已实现 (util/datetime.rs)",
    },
    "数学工具": {
        "Freqtrade": "✅ 已实现",
        "Zuoyou": "✅ 已实现 (util/math.rs)",
    },
    "高精度计算": {
        "Freqtrade": "✅ 已实现 (Decimal)",
        "Zuoyou": "✅ 已实现 (util/precise.rs)",
    },
    "高级工具": {
        "Freqtrade": "✅ 已实现 (util/)",
        "Zuoyou": "✅ 已实现 (util/advanced_utils.rs, util/utils.rs)",
    },
    "通用工具": {
        "Freqtrade": "✅ 已实现 (misc.py)",
        "Zuoyou": "✅ 已实现 (util.rs)",
    },
}

for name, val in utils.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, entry, exit_mgmt, analysis, wallet, messaging, utils]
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
print(f"  1. Zuoyou 独有: 消息队列系统、独立钱包管理模块、外部消息消费者")
print(f"  2. Freqtrade 追踪止损和 ROI 表更成熟完善")
print(f"  3. Freqtrade 通知系统集成更多渠道(Telegram/Discord/Slack/Email)")
print(f"  4. Zuoyou 交易核心模块化程度更高(分离了 runner/worker/exit/entry)")
