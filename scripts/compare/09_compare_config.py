#!/usr/bin/env python3
"""
09 - 配置系统对比
对比 Freqtrade 和 Zuoyou-Trade 的配置管理功能
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from compare_utils import *

print_header("⚙️ 配置系统对比")

# =============================================================================
# 1. 配置加载
# =============================================================================
print_section("1. 配置加载")

features = {
    "JSON 配置文件加载": {
        "Freqtrade": "✅ 已实现 (load_config.py)",
        "Zuoyou": "✅ 已实现 (config/mod.rs)",
    },
    "配置验证": {
        "Freqtrade": "✅ 已实现 (config_validation.py, JSON Schema)",
        "Zuoyou": "✅ 已实现 (config/validation.rs, schema.rs)",
    },
    "环境变量覆盖": {
        "Freqtrade": "✅ 已实现 (environment_vars.py)",
        "Zuoyou": "✅ 已实现 (config/env.rs)",
    },
    "配置构建器": {
        "Freqtrade": "❌ 未实现",
        "Zuoyou": "✅ 已实现 (config/builder.rs)",
    },
    "配置文件模板": {
        "Freqtrade": "✅ 已实现 (templates/)",
        "Zuoyou": "✅ 已实现 (config.example.json)",
    },
    "JSON Schema 定义": {
        "Freqtrade": "✅ 已实现 (config_schema/)",
        "Zuoyou": "✅ 已实现 (config/schema.rs)",
    },
    "配置设置": {
        "Freqtrade": "✅ 已实现 (config_setup.py)",
        "Zuoyou": "✅ 已实现",
    },
    "弃用设置处理": {
        "Freqtrade": "✅ 已实现 (deprecated_settings.py)",
        "Zuoyou": "❌ 未实现",
    },
    "配置密钥处理": {
        "Freqtrade": "✅ 已实现 (config_secrets.py)",
        "Zuoyou": "❌ 未实现",
    },
}

for name, val in features.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 2. 时间范围配置
# =============================================================================
print_section("2. 时间范围配置")

timerange = {
    "Timerange 解析": {
        "Freqtrade": "✅ 已实现 (timerange.py, 多种格式)",
        "Zuoyou": "✅ 已实现 (config/timerange.rs)",
    },
}

for name, val in timerange.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 3. 配置类型
# =============================================================================
print_section("3. 配置类型")

types = {
    "基本配置类型": {
        "Freqtrade": "✅ 已实现 (Config dict + TypedDict)",
        "Zuoyou": "✅ 已实现 (config/types.rs)",
    },
    "扩展配置类型": {
        "Freqtrade": "⚠️  部分实现",
        "Zuoyou": "✅ 已实现 (config/types_extended.rs)",
    },
    "高级配置": {
        "Freqtrade": "⚠️  部分实现",
        "Zuoyou": "✅ 已实现 (config/advanced_config.rs)",
    },
}

for name, val in types.items():
    print(f"\n  {Colors.BOLD}{name}{Colors.RESET}")
    print(f"    {Colors.DIM}Freqtrade:{Colors.RESET} {val['Freqtrade']}")
    print(f"    {Colors.DIM}Zuoyou:  {Colors.RESET} {val['Zuoyou']}")

# =============================================================================
# 汇总统计
# =============================================================================
all_features = [features, timerange, types]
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
print(f"  1. Zuoyou 独有: 配置构建器、扩展配置类型、高级配置")
print(f"  2. Freqtrade 独有: 弃用设置处理、配置密钥处理")
print(f"  3. Freqtrade 有完整的 JSON Schema 验证体系")
print(f"  4. 两者都支持 JSON 配置 + 环境变量覆盖")
print(f"  5. 核心配置加载/验证功能两者均已实现")
