import { useState } from 'react';
import { Button } from '@/components/ui/button';

function fmt(v, d = 2) {
  if (v == null || isNaN(v)) return 'N/A';
  return Number(v).toFixed(d);
}
function fmtPct(v, d = 2) {
  if (v == null || isNaN(v)) return 'N/A';
  return `${(v * 100).toFixed(d)}%`;
}
function fmtCcy(v, ccy, dec = 8) {
  if (v == null || isNaN(v)) return 'N/A';
  return `${Number(v).toFixed(Math.min(dec, 8))} ${ccy}`;
}
function fmtTs(ts) {
  if (!ts) return 'N/A';
  return new Date(ts).toLocaleString();
}

function MetricRow({ label, value, className = '' }) {
  return (
    <div className={`flex justify-between py-0.5 text-sm border-b border-border/30 ${className}`}>
      <span className="text-muted-foreground">{label}</span>
      <span className="font-medium text-right max-w-[60%] break-words">{value}</span>
    </div>
  );
}

function buildRows(profit, stakeCurrency, dec = 8) {
  if (!profit) return [];
  return [
    { label: 'ROI closed trades', value: profit.profit_closed_coin != null ? `${fmtCcy(profit.profit_closed_coin, stakeCurrency, dec)} (${fmtPct(profit.profit_closed_ratio_mean)})` : 'N/A' },
    { label: 'ROI all trades', value: profit.profit_all_coin != null ? `${fmtCcy(profit.profit_all_coin, stakeCurrency, dec)} (${fmtPct(profit.profit_all_ratio_mean)})` : 'N/A' },
    { label: 'Total Trade count', value: `${profit.trade_count ?? 0}` },
    { label: 'Bot started', value: fmtTs(profit.bot_start_timestamp) },
    { label: 'First Trade', value: fmtTs(profit.first_trade_timestamp) },
    { label: 'Latest Trade', value: fmtTs(profit.latest_trade_timestamp) },
    { label: 'Win / Loss', value: `${profit.winning_trades ?? 0} / ${profit.losing_trades ?? 0}` },
    { label: 'Win Rate', value: fmtPct(profit.winrate) },
    { label: 'Expectancy (ratio)', value: `${fmt(profit.expectancy)} (${fmt(profit.expectancy_ratio)})` },
    { label: 'CAGR', value: fmtPct(profit.cagr) },
    { label: 'Calmar', value: fmt(profit.calmar) },
    { label: 'Sharpe', value: fmt(profit.sharpe) },
    { label: 'Sortino', value: fmt(profit.sortino) },
    { label: 'SQN', value: fmt(profit.sqn) },
    { label: 'Avg. Duration', value: profit.avg_duration ?? 'N/A' },
    { label: 'Best Pair', value: profit.best_pair ? `${profit.best_pair}: ${fmtPct(profit.best_pair_profit_ratio)}` : 'N/A' },
    { label: 'Trading Volume', value: fmtCcy(profit.trading_volume, stakeCurrency, dec) },
    { label: 'Profit Factor', value: fmt(profit.profit_factor) },
    {
      label: 'Max Drawdown',
      value: profit.max_drawdown != null
        ? `${fmtPct(profit.max_drawdown)} (${fmtCcy(profit.max_drawdown_abs, stakeCurrency, dec)})${profit.max_drawdown_start_timestamp ? ` ${fmtTs(profit.max_drawdown_start_timestamp)} → ${fmtTs(profit.max_drawdown_end_timestamp)}` : ''}`
        : 'N/A',
    },
    {
      label: 'Current Drawdown',
      value: profit.current_drawdown != null
        ? `${fmtPct(profit.current_drawdown)} (${fmtCcy(profit.current_drawdown_abs, stakeCurrency, dec)})${profit.current_drawdown_start_timestamp ? ` since ${fmtTs(profit.current_drawdown_start_timestamp)}` : ''}`
        : 'N/A',
    },
  ];
}

export function BotProfit({ profitAll, stakeCurrency, stakeCurrencyDecimals = 8 }) {
  const hasLongShort = profitAll?.long && profitAll?.short;
  const [selected, setSelected] = useState('all');

  if (!profitAll) {
    return <div className="text-sm text-muted-foreground text-center py-4">No profit data</div>;
  }

  const profit = hasLongShort ? profitAll[selected] : profitAll.all ?? profitAll;
  const rows = buildRows(profit, stakeCurrency, stakeCurrencyDecimals);

  return (
    <div className="space-y-2">
      {hasLongShort && (
        <div className="flex items-center justify-between text-sm">
          <span className="text-muted-foreground">Profits for</span>
          <div className="flex gap-1">
            {['all', 'long', 'short'].map((opt) => (
              <Button
                key={opt}
                size="sm"
                variant={selected === opt ? 'default' : 'outline'}
                className="h-6 px-2 text-xs capitalize"
                onClick={() => setSelected(opt)}
              >
                {opt}
              </Button>
            ))}
          </div>
          <span className="text-muted-foreground">Trades</span>
        </div>
      )}
      <div className="space-y-0">
        {rows.map((r) => (
          <MetricRow key={r.label} label={r.label} value={r.value} />
        ))}
      </div>
    </div>
  );
}
