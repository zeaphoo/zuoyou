# WIP — 未接入构建的实现（待并入）

本目录存放**不参与编译**的代码。它们此前散落在正常源码目录里，因为 `plugins/mod.rs` 使用内联模块声明
（`pub mod pairlist_impl { … }`）遮蔽了同路径的 `mod.rs`，导致这些文件**从未被 rustc 读取**，也从未被验证过。

移到这里的目的：**保留代码，同时消除"目录里两套实现、不知道哪套生效"的歧义**。
本目录不在任何 `mod` 声明中，rustc 会完全忽略它。

## 并入前的必读事项

### 1. pairlist 存在三套互不兼容的 trait

| trait | 位置 | 签名 | 状态 |
|---|---|---|---|
| **权威版（编译内）** | `plugins/pairlist_impl/interface.rs` | `async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>>`、`gen_pairlist`、`SupportsBacktesting` | ✅ 被 `PairlistManager` 使用 |
| 第二套 | `plugins/pairlist/ipairlist.rs` | 同步 `filter_pairlist(&[String])`、`refresh_pairlist`、`get_config`，并带 `CompletePairListManager` | 编译内但**无调用方**，可删或改造 |
| 第三套 | `plugins/pairlist/generator.rs` | 同步 `generate(&[String])` / `filter(&[String])` | 编译内但**无调用方** |

**因此 `wip/pairlist/` 下的文件必须改写到权威版 trait 才能并入**：

- `advanced_filters.rs`（847 行，MarketCap/PercentChange/RangeStability/Delist/CrossMarket/Producer/Remote）→ 写的是**第三套** `PairListGenerator`，且它连旧的 `mod.rs` 都没声明过
- `remote.rs` → 写的是**第二套** `IPairList`（同步），与 `PairlistManager` 不兼容
- `filters_extended.rs` / `additional_filters.rs` / `advanced_pairlist.rs` → 使用 `PairData`/`FilterResult` 结构体风格，且与编译内的 `filters.rs` **重名**（PriceFilter / SpreadFilter / ShuffleFilter / PrecisionFilter / AgeFilter / PerformanceFilter / FullTradesFilter / OffsetFilter）

### 2. 重名冲突必须先解决

编译内 `filters.rs` 已提供：`PriceFilter`、`SpreadFilter`、`VolatilityFilter`、`OffsetFilter`、`ShuffleFilter`、`PerformanceFilter`、`PrecisionFilter`。

**每个 filter 最终只应有一份实现**。并入时应逐个比对，保留语义正确的那一份，删掉另一份；不要用 `as XxxAlias` 共存（旧 `mod.rs` 就是这么做的，是维护陷阱）。

### 3. protection 重名

`wip/protection/advanced_protections.rs` 里的 `StoplossGuard` / `LowProfitPairs` 与编译内文件同名；
`MaxDrawdownProtection` / `AdvancedCooldown` 在编译内对应 `MaxDrawdown` / `CooldownPeriod`（命名不同）。
并入时同样遵循"一个保护只有一份实现"。

### 4. 并入流程（每个文件独立提交）

1. 移到目标目录，在对应 `mod.rs` 中声明
2. 改写为权威 trait（async + `Tickers`），解决重名
3. `cargo check -p zuoyou-trade`
4. **验证确实进入编译**：检查 dep-info 是否列出了该文件

```bash
d=$(ls target/debug/.fingerprint/zuoyou-trade-*/dep-lib-zuoyou_trade | head -1)
strings -a "$d" | tr ' ' '\n' | grep '\.rs$' | grep 'advanced_filters'   # 有输出=已编译
```

## 各文件用途与目标里程碑

| 文件 | 内容 | 目标 | 备注 |
|---|---|---|---|
| `pairlist/advanced_filters.rs` | MarketCap / PercentChange / RangeStability / Delist / CrossMarket / Producer / Remote | M6 | 代码最完整，但基于第三套 trait |
| `pairlist/advanced_pairlist.rs` | Precision / Age / MarketCap / FullTrades / Performance | M6 | FullTrades、Performance 为 pass-through 占位 |
| `pairlist/additional_filters.rs` | Price / Spread / Shuffle | M6 | 与 `filters.rs` 重名 |
| `pairlist/filters_extended.rs` | 扩展版 filters + Offset / Delist / VolumeFilter | M6 | 与 `filters.rs` 重名 |
| `pairlist/range_stability.rs`、`market_cap.rs`、`percent_change.rs`、`cross_market.rs` | 单文件实现 | M6 | 与 `advanced_filters.rs` 内容重叠，需取舍 |
| `pairlist/producer.rs`、`remote.rs` | 从其它 bot / 远端 API 取白名单 | M6 | remote 依赖 HTTP，需接 `reqwest` |
| `protection/advanced_protections.rs` | StoplossGuard / MaxDrawdown / LowProfitPairs / AdvancedCooldown | M6 | 与编译内重名，择优保留 |
| `protection/stop_duration.rs` | StopDuration / GlobalStop / LookbackPeriod（freqtrade `*_candles` 与 `unlock_at` 支持） | M6 | 对应"锁时长按 K 线计算"的缺口 |
| `misc/ccxt_converter.rs`（266 行） | ccxt-core ↔ 本项目类型转换（Ticker/OrderBook/Ohlcv/Order/Trade/Fee/Balance/Market/Timeframe/Position） | M5 | 交易所层可复用 |
| `misc/pairlock_middleware.rs`（47 行） | pairlock 中间件 | M4 | 依赖 `PairLockRepository`，需确认其定义位置 |

> 注：本目录代码**从未编译过**，其中可能存在语法/类型错误，并入时不要假设它能直接通过。
