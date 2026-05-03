#!/usr/bin/env python3
"""
通用对比工具函数
"""
import os
import json
from pathlib import Path
from typing import Any

# 项目根路径
ZUOYOU_ROOT = Path(__file__).resolve().parent.parent.parent
FREQTRADE_ROOT = ZUOYOU_ROOT / ".links" / "freqtrade" / "freqtrade"
ZUOYOU_TRADE_SRC = ZUOYOU_ROOT / "crates" / "zuoyou-trade" / "src"

# 颜色输出
class Colors:
    GREEN = "\033[92m"
    RED = "\033[91m"
    YELLOW = "\033[93m"
    BLUE = "\033[94m"
    CYAN = "\033[96m"
    BOLD = "\033[1m"
    RESET = "\033[0m"
    DIM = "\033[2m"

def print_header(title: str):
    print(f"\n{Colors.BOLD}{Colors.CYAN}{'=' * 80}{Colors.RESET}")
    print(f"{Colors.BOLD}{Colors.CYAN} {title}{Colors.RESET}")
    print(f"{Colors.BOLD}{Colors.CYAN}{'=' * 80}{Colors.RESET}\n")

def print_section(title: str):
    print(f"\n{Colors.BOLD}{Colors.BLUE}--- {title} ---{Colors.RESET}")

def print_feature(name: str, freqtrade: Any, zuoyou: Any):
    """打印单个功能对比"""
    ft_status = _check_status(freqtrade)
    zy_status = _check_status(zuoyou)
    
    ft_icon = _status_icon(ft_status)
    zy_icon = _status_icon(zy_status)
    
    print(f"  {ft_icon} {Colors.DIM}Freqtrade:{Colors.RESET} {ft_status:<50s}")
    print(f"  {zy_icon} {Colors.DIM}Zuoyou:  {Colors.RESET} {zy_status:<50s}")

def _check_status(val) -> str:
    if val is True:
        return "✅ 已实现"
    elif val is False:
        return "❌ 未实现"
    elif val is None:
        return "⚪ 不适用"
    elif isinstance(val, str):
        return val
    elif isinstance(val, (list, tuple)):
        if len(val) == 0:
            return "❌ 空"
        return ", ".join(str(v) for v in val)
    elif isinstance(val, dict):
        return _dict_to_status(val)
    return str(val)

def _dict_to_status(d: dict) -> str:
    parts = []
    for k, v in d.items():
        if v is True:
            parts.append(f"{k}✅")
        elif v is False:
            parts.append(f"{k}❌")
        elif isinstance(v, str):
            parts.append(f"{k}:{v}")
        else:
            parts.append(f"{k}:{v}")
    return ", ".join(parts)

def _status_icon(status: str) -> str:
    if "✅" in str(status):
        return f"{Colors.GREEN}●{Colors.RESET}"
    elif "❌" in str(status):
        return f"{Colors.RED}●{Colors.RESET}"
    elif "⚠" in str(status) or "部分" in str(status):
        return f"{Colors.YELLOW}●{Colors.RESET}"
    else:
        return f"{Colors.DIM}●{Colors.RESET}"

def get_rust_modules(base_path: Path = ZUOYOU_TRADE_SRC) -> list[str]:
    """获取 zuoyou-trade 的所有 Rust 模块文件名"""
    modules = []
    for root, dirs, files in os.walk(base_path):
        for f in files:
            if f.endswith('.rs') and f != 'mod.rs' and f != 'lib.rs' and f != 'main.rs':
                modules.append(f)
    return sorted(set(modules))

def get_python_modules(base_path: Path = FREQTRADE_ROOT) -> list[str]:
    """获取 freqtrade 的所有 Python 模块文件名"""
    modules = []
    for root, dirs, files in os.walk(base_path):
        for f in files:
            if f.endswith('.py') and f != '__init__.py':
                modules.append(f)
    return sorted(set(modules))

def scan_rust_features(rust_dir: Path) -> dict:
    """扫描 Rust 目录下实现的功能模块"""
    features = {}
    if not rust_dir.exists():
        return features
    
    for root, dirs, files in os.walk(rust_dir):
        rel_dir = os.path.relpath(root, rust_dir)
        for f in files:
            if f.endswith('.rs') and f not in ('mod.rs', 'lib.rs', 'main.rs'):
                key = os.path.join(rel_dir, f.replace('.rs', ''))
                filepath = os.path.join(root, f)
                features[key] = {
                    'file': filepath,
                    'size': os.path.getsize(filepath),
                }
    return features

def scan_python_features(python_dir: Path) -> dict:
    """扫描 Python 目录下实现的功能模块"""
    features = {}
    if not python_dir.exists():
        return features
    
    for root, dirs, files in os.walk(python_dir):
        rel_dir = os.path.relpath(root, python_dir)
        for f in files:
            if f.endswith('.py') and f != '__init__.py':
                key = os.path.join(rel_dir, f.replace('.py', ''))
                filepath = os.path.join(root, f)
                features[key] = {
                    'file': filepath,
                    'size': os.path.getsize(filepath),
                }
    return features

def save_report(report_data: dict, filename: str = "comparison_report.json"):
    """保存对比报告为 JSON"""
    output_path = Path(__file__).parent / filename
    with open(output_path, 'w', encoding='utf-8') as f:
        json.dump(report_data, f, indent=2, ensure_ascii=False)
    print(f"\n{Colors.GREEN}报告已保存到: {output_path}{Colors.RESET}")

def print_summary(implemented: int, partial: int, not_implemented: int, total: int):
    """打印汇总统计"""
    print(f"\n{Colors.BOLD}{'─' * 60}{Colors.RESET}")
    print(f"  {Colors.BOLD}汇总统计{Colors.RESET}")
    print(f"  {Colors.BOLD}{'─' * 60}{Colors.RESET}")
    print(f"  {Colors.GREEN}✅ 已实现:    {implemented:>4d} ({implemented/total*100:.1f}%){Colors.RESET}")
    print(f"  {Colors.YELLOW}⚠  部分实现:  {partial:>4d} ({partial/total*100:.1f}%){Colors.RESET}")
    print(f"  {Colors.RED}❌ 未实现:    {not_implemented:>4d} ({not_implemented/total*100:.1f}%){Colors.RESET}")
    print(f"  {Colors.BOLD}总计:        {total:>4d}{Colors.RESET}")
    print(f"  {Colors.BOLD}{'─' * 60}{Colors.RESET}")
