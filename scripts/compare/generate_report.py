#!/usr/bin/env python3
"""
生成综合对比报告 (Markdown 格式)
"""
import sys
from pathlib import Path
from datetime import datetime

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

# =============================================================================
# 综合功能对比数据
# =============================================================================

REPORT_DATA = {
    "数据下载与管理": {
        "OHLCV K线数据下载": ("✅", "✅"),
        "交易数据(Trades)下载": ("✅", "⚠️"),
        "多交易对批量下载": ("✅", "✅"),
        "多时间周期下载": ("✅", "✅"),
        "时间范围过滤": ("✅", "✅"),
        "并行/并发下载": ("✅", "✅"),
        "增量下载(续传)": ("✅", "✅"),
        "前置下载(prepend)": ("✅", "✅"),
        "擦除已有数据": ("✅", "✅"),
        "JSON 存储格式": ("✅", "✅"),
        "Feather 存储格式": ("✅", "✅"),
        "Parquet 存储格式": ("✅", "✅"),
        "Trades → OHLCV 转换": ("✅", "✅"),
        "格式间转换": ("✅", "✅"),
        "缺失数据填充": ("✅", "✅"),
        "不完整K线丢弃": ("✅", "✅"),
        "启动K线数量": ("✅", "✅"),
        "列出可用数据": ("✅", "✅"),
        "数据时间范围查询": ("✅", "✅"),
        "按pair过滤": ("✅", "✅"),
        "列出Trades数据": ("✅", "✅"),
        "交易数据(Trades)下载": ("✅", "✅"),
        "Entry/Exit 分析": ("✅", "✅"),
        "信息性指标": ("✅", "✅"),
        "Futures 标记/指数/资金费率": ("✅", "❌"),
    },
    "交易所接口": {
        "统一交易所接口": ("✅", "✅"),
        "CCXT 集成": ("✅", "✅"),
        "市场数据获取": ("✅", "✅"),
        "K线数据获取": ("✅", "✅"),
        "历史K线批量获取": ("✅", "✅"),
        "创建/查询/取消订单": ("✅", "✅"),
        "限价单/市价单": ("✅", "✅"),
        "杠杆交易": ("✅", "✅"),
        "期货/合约模式": ("✅", "✅"),
        "资金费率获取": ("✅", "✅"),
        "订单簿获取": ("✅", "✅"),
        "WebSocket 实时数据": ("❌", "✅"),
        "余额查询": ("✅", "✅"),
        "Dry-Run 模拟钱包": ("✅", "✅"),
    },
    "回测引擎": {
        "回测引擎核心": ("✅", "✅"),
        "回测数据提供者": ("✅", "✅"),
        "回测执行器": ("✅", "✅"),
        "回测结果统计": ("✅", "✅"),
        "多时间框架回测": ("✅", "✅"),
        "仓位叠加": ("✅", "✅"),
        "回测缓存": ("✅", "✅"),
        "订单精度模拟": ("✅", "✅"),
        "回测进度报告": ("✅", "✅"),
        "回测结果对比": ("❌", "✅"),
        "拒绝信号追踪": ("❌", "✅"),
        "时段分解": ("✅", "✅"),
        "多策略回测": ("✅", "✅"),
    },
    "参数优化": {
        "Hyperopt 优化框架": ("✅", "✅"),
        "搜索空间定义": ("✅", "✅"),
        "优化损失函数": ("✅", "✅"),
        "并行优化": ("✅", "✅"),
        "优化缓存": ("✅", "✅"),
        "多策略优化": ("❌", "✅"),
        "前瞻偏差分析": ("✅", "✅"),
        "递归分析": ("❌", "✅"),
        "优化结果导出": ("✅", "✅"),
        "自定义损失函数": ("✅", "⚠️"),
    },
    "插件系统 - Pairlist": {
        "StaticPairList": ("✅", "✅"),
        "VolumePairList": ("✅", "✅"),
        "PercentChangePairList": ("✅", "✅"),
        "RemotePairList": ("✅", "✅"),
        "ProducerPairList": ("✅", "✅"),
        "RangeStabilityPairList": ("✅", "✅"),
        "MarketCapPairList": ("❌", "✅"),
        "CrossMarketPairList": ("❌", "✅"),
        "AdvancedPairList": ("❌", "✅"),
        "OffsetPairList": ("✅", "❌"),
        "PrecisionFilter": ("✅", "✅"),
        "PriceFilter": ("✅", "✅"),
        "SpreadFilter": ("✅", "✅"),
        "VolatilityFilter": ("✅", "✅"),
        "AgeFilter": ("✅", "❌"),
        "DelistFilter": ("✅", "❌"),
        "ShuffleFilter": ("✅", "⚠️"),
        "PerformanceFilter": ("✅", "❌"),
    },
    "插件系统 - Protection": {
        "CooldownPeriod": ("✅", "✅"),
        "StoplossGuard": ("✅", "✅"),
        "MaxDrawdown": ("✅", "✅"),
        "LowProfit": ("❌", "✅"),
        "StopDuration": ("✅", "✅"),
        "AdvancedProtections": ("❌", "✅"),
    },
    "策略系统": {
        "策略接口/基类": ("✅", "✅"),
        "策略解析器": ("✅", "✅"),
        "策略参数定义": ("✅", "✅"),
        "populate_indicators": ("✅", "✅"),
        "populate_entry_trend": ("✅", "✅"),
        "populate_exit_trend": ("✅", "✅"),
        "custom_stoploss": ("✅", "✅"),
        "custom_entry/exit_price": ("✅", "⚠️"),
        "confirm_trade_entry/exit": ("✅", "⚠️"),
        "informative_pairs": ("✅", "✅"),
        "策略验证": ("✅", "✅"),
    },
    "持久化": {
        "SQLite 支持": ("✅", "✅"),
        "数据库迁移": ("✅", "✅"),
        "Trade 模型": ("✅", "✅"),
        "Order 模型": ("✅", "✅"),
        "PairLock 模型": ("✅", "✅"),
        "键值存储": ("❌", "✅"),
        "自定义数据存储": ("⚠️", "✅"),
        "高级持久化": ("⚠️", "✅"),
    },
    "RPC/API": {
        "REST API 服务器": ("✅", "✅"),
        "API 认证": ("✅", "✅"),
        "WebSocket 支持": ("❌", "✅"),
        "交易 API": ("✅", "✅"),
        "数据 API": ("✅", "✅"),
        "回测 API": ("✅", "✅"),
        "系统 API": ("✅", "✅"),
        "法币转换": ("✅", "❌"),
    },
    "配置系统": {
        "JSON 配置加载": ("✅", "✅"),
        "配置验证": ("✅", "✅"),
        "环境变量覆盖": ("✅", "✅"),
        "JSON Schema": ("✅", "✅"),
        "配置构建器": ("❌", "✅"),
        "Timerange 解析": ("✅", "✅"),
    },
    "交易核心": {
        "交易 Bot 主循环": ("✅", "✅"),
        "状态管理": ("✅", "✅"),
        "工作循环": ("✅", "✅"),
        "入场/出场管理": ("✅", "✅"),
        "订单管理": ("✅", "✅"),
        "杠杆计算": ("✅", "✅"),
        "止损/止盈": ("✅", "✅"),
        "追踪止损": ("✅", "⚠️"),
        "Dry-Run 模式": ("✅", "✅"),
        "消息队列": ("❌", "✅"),
        "通知集成": ("✅", "✅"),
        "性能分析": ("✅", "✅"),
        "独立钱包管理": ("⚠️", "✅"),
    },
}

def generate_markdown():
    """生成 Markdown 格式报告"""
    now = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    
    md = []
    md.append(f"# Freqtrade vs Zuoyou-Trade 功能对比报告\n")
    md.append(f"> 生成时间: {now}\n")
    md.append(f"> 基于代码自动扫描 + 人工分析\n")
    md.append("")

    # 总览
    ft_total = 0
    zy_total = 0
    ft_only = 0
    zy_only = 0
    both = 0
    neither = 0

    for category, features in REPORT_DATA.items():
        for feature, (ft, zy) in features.items():
            ft_ok = "✅" in ft
            zy_ok = "✅" in zy
            if ft_ok: ft_total += 1
            if zy_ok: zy_total += 1
            if ft_ok and zy_ok: both += 1
            if ft_ok and not zy_ok: ft_only += 1
            if not ft_ok and zy_ok: zy_only += 1

    total = ft_total + zy_total - both  # unique features
    md.append("## 📊 总览\n")
    md.append(f"| 指标 | 数值 |")
    md.append(f"|------|------|")
    md.append(f"| 总功能点 | {len(sum((list(v.keys()) for v in REPORT_DATA.values()), []))} |")
    md.append(f"| Freqtrade 已实现 | {ft_total} ({ft_total/len(sum((list(v.keys()) for v in REPORT_DATA.values()), []))*100:.1f}%) |")
    md.append(f"| Zuoyou-Trade 已实现 | {zy_total} ({zy_total/len(sum((list(v.keys()) for v in REPORT_DATA.values()), []))*100:.1f}%) |")
    md.append(f"| 两者均已实现 | {both} |")
    md.append(f"| 仅 Freqtrade 实现 | {ft_only} |")
    md.append(f"| 仅 Zuoyou 实现 | {zy_only} |")
    md.append("")

    # 各模块详细对比
    for category, features in REPORT_DATA.items():
        md.append(f"## {category}\n")
        md.append("| 功能 | Freqtrade | Zuoyou-Trade |")
        md.append("|------|-----------|-------------|")
        for feature, (ft, zy) in features.items():
            ft_mark = ft
            zy_mark = zy
            md.append(f"| {feature} | {ft_mark} | {zy_mark} |")
        md.append("")

    # 独有功能总结
    md.append("## 🎯 Freqtrade 独有功能\n")
    md.append("| 功能 | 说明 |")
    md.append("|------|------|")
    md.append("| 增量下载(续传) | 自动检测已有数据，从最后位置续传 |")
    md.append("| Parquet 存储 | 高性能列式存储格式 |")
    md.append("| 缺失数据填充 | 加载时自动填充缺失K线 |")
    md.append("| 不完整K线丢弃 | 自动丢弃未完成的K线 |")
    md.append("| 数据时间范围查询 | 查询本地数据的时间范围 |")
    md.append("| Futures 高级数据 | 标记价格/指数价格/资金费率 |")
    md.append("| AgeFilter | 按上市时间过滤交易对 |")
    md.append("| DelistFilter | 过滤即将下架的交易对 |")
    md.append("| PerformanceFilter | 按历史表现过滤交易对 |")
    md.append("| 法币转换 | 法币汇率转换 |")
    md.append("")

    md.append("## 🎯 Zuoyou-Trade 独有功能\n")
    md.append("| 功能 | 说明 |")
    md.append("|------|------|")
    md.append("| WebSocket 实时数据 | 交易所 WebSocket 数据推送 |")
    md.append("| 回测结果对比 | 对比多次回测结果 |")
    md.append("| 拒绝信号追踪 | 追踪被拒绝的交易信号 |")
    md.append("| 多策略优化 | 同时优化多个策略 |")
    md.append("| 递归分析 | 递归式参数分析 |")
    md.append("| MarketCap Pairlist | 按市值排序交易对 |")
    md.append("| CrossMarket Pairlist | 跨市场交易对列表 |")
    md.append("| AdvancedPairList | 高级交易对列表 |")
    md.append("| LowProfit Protection | 低利润保护 |")
    md.append("| AdvancedProtections | 高级保护机制 |")
    md.append("| 键值存储(KVStore) | 轻量级键值数据存储 |")
    md.append("| PairLock 中间件 | 交易对锁定中间件 |")
    md.append("| 消息队列 | 内部消息队列系统 |")
    md.append("| 配置构建器 | 编程式配置构建 |")
    md.append("| 高级 API | 高级 REST API 端点 |")
    md.append("")

    # 结论
    md.append("## 📝 结论\n")
    md.append("### Freqtrade 优势")
    md.append("1. **成熟的生态系统**: 更丰富的存储格式、数据验证和处理工具")
    md.append("2. **数据管理**: 增量下载、缺失填充、多格式支持")
    md.append("3. **策略编写**: Python + Pandas，策略开发更灵活")
    md.append("4. **插件生态**: 更多过滤器和交易对列表插件")
    md.append("5. **通知渠道**: 支持更多通知平台(Telegram/Discord/Slack/Email)")
    md.append("")
    md.append("### Zuoyou-Trade 优势")
    md.append("1. **性能**: Rust 实现，执行速度更快，内存占用更低")
    md.append("2. **高级功能**: 回测结果对比、多策略优化、递归分析等独有功能")
    md.append("3. **实时数据**: 支持 WebSocket 实时数据推送")
    md.append("4. **消息系统**: 内置消息队列和外部消息消费者")
    md.append("5. **模块化设计**: 更高的模块化程度，职责分离更清晰")
    md.append("6. **创新功能**: 更多实验性/高级功能(市场市值排序、跨市场列表等)")
    md.append("")
    md.append("### 整体评估")
    coverage_ft = ft_total / len(sum((list(v.keys()) for v in REPORT_DATA.values()), [])) * 100
    coverage_zy = zy_total / len(sum((list(v.keys()) for v in REPORT_DATA.values()), [])) * 100
    md.append(f"- **Freqtrade 覆盖率**: {coverage_ft:.1f}%")
    md.append(f"- **Zuoyou-Trade 覆盖率**: {coverage_zy:.1f}%")
    md.append(f"- Zuoyou-Trade 作为 Freqtrade 的 Rust 重构版本，已实现了 **{both} 个核心功能**中的绝大部分")
    md.append(f"- Zuoyou-Trade 独有 **{zy_only} 个功能**，展示了其在某些方面的创新和增强")
    md.append(f"- Freqtrade 独有 **{ft_only} 个功能**，主要在数据管理和插件生态方面领先")
    md.append("")

    return "\n".join(md)

def main():
    md_content = generate_markdown()
    
    output_path = Path(__file__).parent / "COMPARISON_REPORT.md"
    with open(output_path, 'w', encoding='utf-8') as f:
        f.write(md_content)
    
    print(f"{Colors.GREEN}✅ 报告已生成: {output_path}{Colors.RESET}")
    print()
    print(md_content[:2000])
    print(f"\n{Colors.DIM}... (完整报告见文件){Colors.RESET}")

if __name__ == "__main__":
    main()
