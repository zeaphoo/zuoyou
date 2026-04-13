import {
  formatPercent, formatNumber, formatPrice,
  formatPriceCurrency, timestampms, humanizeDurationFromSeconds, isNotUndefined,
} from './formatters';

function getSortedTrades(trades) {
  return [...trades].sort((a, b) => (a.profit_ratio ?? 0) - (b.profit_ratio ?? 0));
}

function formatPriceStake(result) {
  return (price) =>
    `${formatPrice(price, result.stake_currency_decimals)} ${result.stake_currency ?? ''}`;
}

function formatTradingMode(result) {
  if (!result.trading_mode || !result.margin_mode) return {};
  const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1);
  const value =
    result.trading_mode === 'spot'
      ? cap(result.trading_mode)
      : `${cap(result.margin_mode)} ${cap(result.trading_mode)}`;
  return { 'Trading Mode': value };
}

export function generateBacktestMetricRows(result) {
  const sortedTrades = getSortedTrades(result.trades ?? []);
  const bestPair = sortedTrades.length
    ? `${sortedTrades[sortedTrades.length - 1].pair} ${formatPercent(sortedTrades[sortedTrades.length - 1].profit_ratio, 2)}`
    : 'N/A';
  const worstPair = sortedTrades.length
    ? `${sortedTrades[0].pair} ${formatPercent(sortedTrades[0].profit_ratio, 2)}`
    : 'N/A';
  const pairSummary = result.results_per_pair?.[result.results_per_pair.length - 1];
  const fmtStake = formatPriceStake(result);

  const shortMetrics =
    result.trade_count_short && result.trade_count_short > 0
      ? [
          { '___ ': '___' },
          { 'Long / Short': `${result.trade_count_long} / ${result.trade_count_short}` },
          { 'Total profit Long': `${formatPercent(result.profit_total_long || 0)} | ${fmtStake(result.profit_total_long_abs)}` },
          { 'Total profit Short': `${formatPercent(result.profit_total_short || 0)} | ${fmtStake(result.profit_total_short_abs)}` },
        ]
      : [];

  return [
    { 'Total Profit': `${formatPercent(result.profit_total)} | ${fmtStake(result.profit_total_abs)}` },
    { CAGR: result.cagr ? formatPercent(result.cagr) : 'N/A' },
    { Sortino: formatNumber(result.sortino, 2) },
    { Sharpe: formatNumber(result.sharpe, 2) },
    { Calmar: formatNumber(result.calmar, 2) },
    { [`Expectancy${result.expectancy_ratio ? ' (ratio)' : ''}`]: result.expectancy
        ? result.expectancy_ratio
          ? `${formatNumber(result.expectancy, 2)} (${formatNumber(result.expectancy_ratio, 2)})`
          : formatNumber(result.expectancy, 2)
        : 'N/A' },
    { 'Profit factor': formatNumber(result.profit_factor, 3) },
    { 'Total trades / Daily Avg': `${result.total_trades} / ${formatNumber(result.trades_per_day, 2)}` },
    { 'Best day': `${formatPercent(result.backtest_best_day, 2)} | ${fmtStake(result.backtest_best_day_abs)}` },
    { 'Worst day': `${formatPercent(result.backtest_worst_day, 2)} | ${fmtStake(result.backtest_worst_day_abs)}` },
    { 'Win/Draw/Loss': `${pairSummary?.wins} / ${pairSummary?.draws} / ${pairSummary?.losses}${isNotUndefined(pairSummary?.winrate) ? ` (WR: ${formatPercent(pairSummary.winrate, 2)})` : ''}` },
    { 'Days win/draw/loss': `${result.winning_days} / ${result.draw_days} / ${result.losing_days}` },
    { 'Min. Duration winners': humanizeDurationFromSeconds(result.winner_holding_min_s) },
    { 'Avg. Duration winners': humanizeDurationFromSeconds(result.winner_holding_avg_s) },
    { 'Max. Duration winners': humanizeDurationFromSeconds(result.winner_holding_max_s) },
    { 'Min. Duration Losers': humanizeDurationFromSeconds(result.loser_holding_min_s) },
    { 'Avg. Duration Losers': humanizeDurationFromSeconds(result.loser_holding_avg_s) },
    { 'Max. Duration Losers': humanizeDurationFromSeconds(result.loser_holding_max_s) },
    { 'Max Consecutive Wins / Loss': result.max_consecutive_wins === undefined
        ? 'N/A'
        : `${result.max_consecutive_wins} / ${result.max_consecutive_losses}` },
    { 'Rejected entry signals': result.rejected_signals ?? 'N/A' },
    { 'Entry/Exit timeouts': `${result.timedout_entry_orders ?? 'N/A'} / ${result.timedout_exit_orders ?? 'N/A'}` },
    { 'Canceled Trade Entries': result.canceled_trade_entries ?? 'N/A' },
    { 'Canceled Entry Orders': result.canceled_entry_orders ?? 'N/A' },
    { 'Replaced Entry Orders': result.replaced_entry_orders ?? 'N/A' },
    ...shortMetrics,
    { ___: '___' },
    { 'Min balance': fmtStake(result.csum_min) },
    { 'Max balance': fmtStake(result.csum_max) },
    { 'Market change': formatPercent(result.market_change) },
    { '___  ': '___' },
    { 'Max Drawdown (Account)': formatPercent(result.max_drawdown_account) },
    { 'Max Drawdown ABS': fmtStake(result.max_drawdown_abs) },
    { 'Drawdown duration': result.drawdown_duration ?? 'N/A' },
    { 'Profit at Drawdown start | end': `${fmtStake(result.max_drawdown_high)} | ${fmtStake(result.max_drawdown_low)}` },
    { 'Drawdown start': timestampms(result.drawdown_start_ts) },
    { 'Drawdown end': timestampms(result.drawdown_end_ts) },
    { '___   ': '___' },
    { 'Best Pair': `${result.best_pair?.key} ${formatPercent(result.best_pair?.profit_total)}` },
    { 'Worst Pair': `${result.worst_pair?.key} ${formatPercent(result.worst_pair?.profit_total)}` },
    { 'Best single Trade': bestPair },
    { 'Worst single Trade': worstPair },
  ];
}

export function generateBacktestSettingRows(result) {
  const fmtStake = formatPriceStake(result);
  const tradingMode = formatTradingMode(result);
  const btExecTime = result.backtest_run_end_ts && result.backtest_run_start_ts
    ? humanizeDurationFromSeconds((result.backtest_run_end_ts - result.backtest_run_start_ts) / 1000)
    : 'N/A';

  return [
    { 'Backtesting from': timestampms(result.backtest_start_ts) },
    { 'Backtesting to': timestampms(result.backtest_end_ts) },
    ...(Object.keys(tradingMode).length ? [tradingMode] : []),
    { 'BT execution time': btExecTime },
    { 'Max open trades': result.max_open_trades },
    { Timeframe: result.timeframe },
    { 'Timeframe Detail': result.timeframe_detail || 'N/A' },
    { Timerange: result.timerange },
    { Stoploss: formatPercent(result.stoploss, 2) },
    { 'Trailing Stoploss': String(result.trailing_stop) },
    { 'Trail only when offset is reached': String(result.trailing_only_offset_is_reached) },
    { 'Trailing Stop positive': formatNumber(result.trailing_stop_positive) },
    { 'Trailing stop positive offset': formatNumber(result.trailing_stop_positive_offset) },
    { 'Custom Stoploss': String(result.use_custom_stoploss) },
    { ROI: JSON.stringify(result.minimal_roi) },
    { 'Use Exit Signal': String(result.use_exit_signal ?? result.use_sell_signal) },
    { 'Exit profit only': String(result.exit_profit_only ?? result.sell_profit_only) },
    { 'Exit profit offset': formatNumber(result.exit_profit_offset ?? result.sell_profit_offset) },
    { 'Enable protections': String(result.enable_protections) },
    { 'Starting balance': fmtStake(result.starting_balance) },
    { 'Final balance': fmtStake(result.final_balance) },
    { 'Avg. stake amount': fmtStake(result.avg_stake_amount) },
    { 'Total trade volume': fmtStake(result.total_volume) },
  ];
}

export const availableBacktestMetrics = [
  { field: 'sqn', header: 'SQN' },
  { field: 'cagr', header: 'CAGR' },
  { field: 'calmar', header: 'Calmar' },
  { field: 'expectancy', header: 'Expectancy' },
  { field: 'profit_factor', header: 'Profit Factor' },
  { field: 'sharpe', header: 'Sharpe' },
  { field: 'sortino', header: 'Sortino' },
  { field: 'max_drawdown_account', header: 'Max Drawdown', is_ratio: true },
];
