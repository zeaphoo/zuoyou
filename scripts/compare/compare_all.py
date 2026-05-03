#!/usr/bin/env python3
"""
主入口 - 运行所有对比脚本
"""
import sys
import subprocess
from pathlib import Path

COMPARE_DIR = Path(__file__).parent

# 按顺序执行的对比脚本
SCRIPTS = [
    ("01_compare_data.py", "📊 数据下载与管理"),
    ("02_compare_exchange.py", "🔄 交易所接口"),
    ("03_compare_backtest.py", "🔬 回测引擎"),
    ("04_compare_optimize.py", "⚡ 参数优化"),
    ("05_compare_plugins.py", "🔌 插件系统"),
    ("06_compare_strategy.py", "📈 策略系统"),
    ("07_compare_persistence.py", "💾 持久化"),
    ("08_compare_api.py", "🌐 RPC/API"),
    ("09_compare_config.py", "⚙️ 配置系统"),
    ("10_compare_trading.py", "🤖 交易核心"),
]

class Colors:
    GREEN = "\033[92m"
    RED = "\033[91m"
    YELLOW = "\033[93m"
    BLUE = "\033[94m"
    CYAN = "\033[96m"
    BOLD = "\033[1m"
    DIM = "\033[2m"
    RESET = "\033[0m"

def main():
    print(f"{Colors.BOLD}{'=' * 80}")
    print(f"  Freqtrade vs Zuoyou-Trade 功能对比 - 全套扫描")
    print(f"{'=' * 80}{Colors.RESET}\n")

    results = {}
    for script, name in SCRIPTS:
        script_path = COMPARE_DIR / script
        if not script_path.exists():
            print(f"{Colors.RED}⚠  脚本不存在: {script}{Colors.RESET}")
            results[script] = False
            continue

        print(f"\n{Colors.BOLD}{Colors.YELLOW}▶ 执行: {name}{Colors.RESET}")
        print(f"{Colors.DIM}{'─' * 60}{Colors.RESET}")

        result = subprocess.run(
            [sys.executable, str(script_path)],
            cwd=str(COMPARE_DIR),
        )

        results[script] = (result.returncode == 0)

    # 汇总
    print(f"\n{Colors.BOLD}{'=' * 80}")
    print(f"  执行汇总")
    print(f"{'=' * 80}{Colors.RESET}\n")

    success = sum(1 for v in results.values() if v)
    total = len(results)

    for script, ok in results.items():
        icon = f"{Colors.GREEN}✅{Colors.RESET}" if ok else f"{Colors.RED}❌{Colors.RESET}"
        name = next((n for s, n in SCRIPTS if s == script), script)
        print(f"  {icon} {name}")

    print(f"\n  {Colors.BOLD}成功率: {success}/{total} ({success/total*100:.0f}%){Colors.RESET}")

if __name__ == "__main__":
    main()
