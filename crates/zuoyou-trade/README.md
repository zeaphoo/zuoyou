# Zuoyou Trade

A complete Rust quantitative trading bot compatible with Freqtrade API.

## Overview

Zuoyou Trade is a high-performance cryptocurrency trading bot written in Rust, designed to be fully compatible with the Freqtrade API and ecosystem. It uses ccxt-rust for unified exchange access and provides all the features of Freqtrade with the performance and safety guarantees of Rust.

## Features

- **Exchange Support**: Binance, Bybit, OKX, Gate.io, Bitget (via ccxt-rust)
- **Trading Modes**: Spot, Margin, Futures
- **Dry Run Mode**: Test strategies without real money
- **Strategy System**: Pluggable strategy interface
- **Backtesting**: Historical strategy simulation
- **API Server**: Full Freqtrade-compatible REST API (v2.47)
- **CLI Tools**: Complete command-line interface
- **Database**: SQLite persistence with SQLx
- **Precision**: Decimal-based arithmetic for financial calculations
- **Async**: Fully asynchronous with Tokio

## Project Structure

```
zuoyou-trade/
├── Cargo.toml
├── src/
│   ├── lib.rs              # Library entry point
│   ├── main.rs             # CLI binary
│   ├── config/             # Configuration management
│   │   ├── mod.rs
│   │   ├── schema.rs       # Config structures
│   │   ├── builder.rs      # Config builder
│   │   └── validation.rs   # Config validation
│   ├── exchange/           # Exchange abstraction
│   │   ├── mod.rs
│   │   ├── interface.rs    # Exchange trait
│   │   ├── ccxt_adapter.rs # ccxt-rust adapter
│   │   └── types.rs        # Exchange types
│   ├── persistence/        # Database layer
│   │   ├── mod.rs
│   │   └── models.rs       # Database models
│   ├── enums.rs            # Global enums
│   ├── constants.rs        # Constants
│   └── errors.rs           # Error types
```

## Getting Started

### Prerequisites

- Rust 1.75+ (Edition 2024)
- SQLite 3.x
- **TA-Lib 0.6.x（C 库，必需）**

技术指标**直接绑定 TA-Lib 的 C 实现**（`src/strategy/talib.rs`），因为 freqtrade 的策略
底层就是它（官方模板策略：`import talib.abstract as ta`）。这样指标与 freqtrade 是
**逐位一致**的，而不是靠公式近似。因此 TA-Lib 与 SQLite 一样是构建前提。

安装（安装到用户前缀，无需 root）：

```bash
curl -sSL -o ta-lib-src.tar.gz \
  https://github.com/ta-lib/ta-lib/releases/download/v0.6.4/ta-lib-0.6.4-src.tar.gz
tar xzf ta-lib-src.tar.gz && cd ta-lib-0.6.4
./configure --prefix=$HOME/.local && make -j"$(nproc)" && make install
```

`build.rs` 按以下顺序查找：`$TA_LIB_PATH` → `$HOME/.local` → `/usr/local` → `/usr`
（若系统已 `apt install ta-lib` 则无需额外设置）。未找到时构建会给出安装提示并终止。
链接时会写入 rpath，因此非系统前缀（如 `~/.local/lib`）在运行时也能解析。

指标对齐由 `tests/oracle_indicators.rs` 强制保证（与 talib 逐点比对，容差 1e-6）。

### Installation

```bash
cd zuoyou
cargo build -p zuoyou-trade
```

### Quick Start

1. **Create a configuration file**:

```bash
cargo run -p zuoyou-trade -- new-config -o config.json
```

2. **Edit the configuration**:

```json
{
  "strategy": "SampleStrategy",
  "exchange": {
    "name": "binance",
    "key": "your-api-key",
    "secret": "your-api-secret"
  },
  "dry_run": true,
  "dry_run_wallet": 1000.0,
  "stake_amount": "unlimited",
  "max_open_trades": 3,
  "timeframe": "5m"
}
```

3. **Run the bot**:

```bash
# Dry run mode
cargo run -p zuoyou-trade -- trade --dry-run

# Live trading (use with caution!)
cargo run -p zuoyou-trade -- trade -c config.json
```

4. **Start API server**:

```bash
cargo run -p zuoyou-trade -- webserver
```

## CLI Commands

```bash
# Trading
zuoyou-trade trade [--dry-run]          # Run trading bot
zuoyou-trade webserver                   # Start API server

# Configuration
zuoyou-trade new-config [-o FILE]        # Create new config
zuoyou-trade show-config [--show-sensitive]

# Data
zuoyou-trade download-data [--exchange EX] [--pairs PAIRS] [--timeframes TFS]
zuoyou-trade list-exchanges              # List supported exchanges
zuoyou-trade list-timeframes [--exchange EX]
zuoyou-trade list-pairs [--exchange EX]
zuoyou-trade list-markets [--exchange EX]

# Backtesting
zuoyou-trade backtesting [--strategy STR] [--timerange TR]

# Utilities
zuoyou-trade create-userdir [-p PATH]    # Create user data directory
zuoyou-trade list-strategies             # List available strategies
```

## API Server

The API server is fully compatible with Freqtrade API v2.47:

### Endpoints

- **Info**: `/ping`, `/version`, `/show_config`, `/logs`, `/sysinfo`, `/health`
- **Trading**: `/balance`, `/status`, `/trades`, `/profit`, `/performance`, `/daily`, `/whitelist`, `/blacklist`
- **Data**: `/pair_candles`, `/pair_history`, `/markets`
- **Strategy**: `/strategy/{name}`, `/strategylist`
- **Backtest**: `/backtest`, `/backtest/history`
- **Exchange**: `/exchanges`, `/timeframes`

### Authentication

```bash
# With JWT token
curl -H "Authorization: Bearer <token>" http://localhost:8080/api/v1/status
```

## Architecture

### Core Components

1. **Exchange Layer**: Unified interface via ccxt-rust adapter
2. **Strategy System**: Trait-based strategy definition
3. **Trading Engine**: Core bot logic with state machine
4. **RPC Layer**: Internal communication
5. **API Server**: REST API with JWT authentication
6. **Persistence**: SQLite database for trades and orders
7. **Data Management**: OHLCV data loading and caching
8. **Plugins**: Pairlist and protection mechanisms

### Key Design Decisions

- **Async-First**: All I/O operations are asynchronous
- **Type Safety**: Strong typing throughout, using Rust's type system
- **Precision**: `rust_decimal` for all financial calculations
- **Error Handling**: `thiserror` for structured error types
- **Configuration**: Builder pattern with validation

## Development

### Building

```bash
# Debug build
cargo build -p zuoyou-trade

# Release build
cargo build --release -p zuoyou-trade

# Check without building
cargo check -p zuoyou-trade
```

### Testing

```bash
# Run tests
cargo test -p zuoyou-trade

# Run with output
cargo test -p zuoyou-trade -- --nocapture
```

### Linting

```bash
# Clippy
cargo clippy -p zuoyou-trade -- -D warnings

# Format
cargo fmt -p zuoyou-trade
```

## Configuration Reference

### Full Configuration Example

```json
{
  "strategy": "MyStrategy",
  "strategy_path": "/path/to/strategies",
  "exchange": {
    "name": "binance",
    "key": "api-key",
    "secret": "api-secret",
    "ccxt_rate_limit": true
  },
  "trading_mode": "spot",
  "dry_run": true,
  "dry_run_wallet": 1000.0,
  "db_url": "sqlite:///tradesv3.sqlite",
  "stake_amount": "unlimited",
  "max_open_trades": 3,
  "timeframe": "5m",
  "stoploss": -0.10,
  "trailing_stop": true,
  "trailing_stop_positive": 0.01,
  "trailing_stop_positive_offset": 0.02,
  "minimal_roi": {
    "0": 0.10,
    "30": 0.05,
    "60": 0.02
  },
  "api_server": {
    "listen_ip_address": "127.0.0.1",
    "listen_port": 8080,
    "username": "admin",
    "password": "secret",
    "enable_openapi_cors": true
  },
  "whitelist": ["BTC/USDT", "ETH/USDT"],
  "blacklist": ["DOGE/USDT"],
  "internals": {
    "process_throttle_secs": 5,
    "heartbeat_interval": 60
  }
}
```

## Status

### Completed ✅

- Project structure and build system
- Configuration management (schema, builder, validation)
- Exchange abstraction layer
- CCXT adapter interface
- Database models
- CLI framework with all commands
- Error handling system
- Type definitions and enums

### In Progress 🚧

- CCXT-rust full integration
- Strategy system implementation
- Trading engine (FreqtradeBot)
- Backtesting engine
- API server routes
- RPC layer
- Data management
- Wallet management
- Plugin system

### Planned 📋

- Hyperopt optimization
- FreqAI integration
- WebSocket support
- Telegram bot integration
- Plotting utilities
- Performance optimizations
- Comprehensive test suite

## Compatibility

- **Freqtrade API**: v2.47
- **Supported Exchanges**: Binance, Bybit, OKX, Gate.io, Bitget
- **Rust Version**: 1.75+ (Edition 2024)
- **Database**: SQLite 3.x

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

MIT License

## Disclaimer

This software is for educational purposes only. Do not risk money which you are afraid to lose. USE THE SOFTWARE AT YOUR OWN RISK. THE AUTHORS AND ALL AFFILIATES ASSUME NO RESPONSIBILITY FOR YOUR TRADING RESULTS.

Always start by running a trading bot in Dry-Run mode and do not engage money before you understand how it works and what profit/loss you should expect.
