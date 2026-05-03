# Freqtrade vs Zuoyou-Trade 功能对比脚本集合

## 概述

本脚本集合用于系统性地对比 **freqtrade**（Python）和 **zuoyou-trade**（Rust）的功能实现。

## 项目结构对比

| 功能模块 | Freqtrade (Python) | Zuoyou-Trade (Rust) |
|---------|-------------------|---------------------|
| 数据管理 | `freqtrade/data/` | `crates/zuoyou-trade/src/data/` |
| 交易所接口 | `freqtrade/exchange/` | `crates/zuoyou-trade/src/exchange/` |
| 交易核心 | `freqtrade/freqtradebot.py` | `crates/zuoyou-trade/src/trade/` |
| 回测引擎 | `freqtrade/optimize/backtesting.py` | `crates/zuoyou-trade/src/backtest/` |
| 参数优化 | `freqtrade/optimize/hyperopt/` | `crates/zuoyou-trade/src/optimize/` |
| 插件系统 | `freqtrade/plugins/` | `crates/zuoyou-trade/src/plugins/` |
| 策略系统 | `freqtrade/strategy/` | `crates/zuoyou-trade/src/strategy/` |
| 持久化 | `freqtrade/persistence/` | `crates/zuoyou-trade/src/persistence/` |
| RPC/API | `freqtrade/rpc/` | `crates/zuoyou-trade/src/api_server/` + `src/rpc/` |
| 配置系统 | `freqtrade/configuration/` | `crates/zuoyou-trade/src/config/` |
| CLI命令 | `freqtrade/commands/` | `crates/zuoyou-trade/src/cli/` |
| 钱包管理 | - | `crates/zuoyou-trade/src/wallet/` |
| 消息系统 | - | `crates/zuoyou-trade/src/messaging/` |
| 通知系统 | - | `crates/zuoyou-trade/src/notifications/` |

## 脚本说明

| 脚本 | 功能 |
|------|------|
| `compare_all.py` | 主入口，运行所有对比 |
| `01_compare_data.py` | 数据下载与管理功能对比 |
| `02_compare_exchange.py` | 交易所接口功能对比 |
| `03_compare_backtest.py` | 回测引擎功能对比 |
| `04_compare_optimize.py` | 参数优化(Hyperopt)功能对比 |
| `05_compare_plugins.py` | 插件系统(Pairlist/Protection)对比 |
| `06_compare_strategy.py` | 策略系统对比 |
| `07_compare_persistence.py` | 持久化/数据库对比 |
| `08_compare_api.py` | RPC/API 接口对比 |
| `09_compare_config.py` | 配置系统对比 |
| `10_compare_trading.py` | 交易核心功能对比 |
| `generate_report.py` | 生成综合对比报告 |

## 使用方法

```bash
# 运行单个对比
cd scripts/compare/
python 01_compare_data.py

# 运行所有对比
python compare_all.py

# 生成综合报告
python generate_report.py
```
