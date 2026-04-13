import { ScrollArea } from '@/components/ui/scroll-area';
import { cn } from '@/lib/utils';

function fmt(v, d = 2) {
  if (v == null || isNaN(v)) return '—';
  return Number(v).toFixed(d);
}
function fmtPct(v, d = 2) {
  if (v == null || isNaN(v)) return '—';
  return `${(v * 100).toFixed(d)}%`;
}
function fmtCcy(v, ccy) {
  if (v == null || isNaN(v)) return '—';
  return `${Number(v).toFixed(4)} ${ccy}`;
}

const METRICS = [
  { label: 'Total Trades',       get: (r) => r.total_trades },
  { label: 'Wins / Draws / Loss',get: (r) => `${r.wins}/${r.draws}/${r.losses}` },
  { label: 'Avg Profit',         get: (r) => fmtPct(r.profit_mean) },
  { label: 'Total Profit %',     get: (r) => fmtPct(r.profit_all_ratio) },
  { label: 'Total Profit',       get: (r) => fmtCcy(r.profit_all_coin, r.stake_currency) },
  { label: 'Avg Duration',       get: (r) => r.holding_avg ?? '—' },
  { label: 'Max Drawdown',       get: (r) => fmtPct(r.max_drawdown) },
  { label: 'Profit Factor',      get: (r) => fmt(r.profit_factor) },
  { label: 'Sharpe',             get: (r) => fmt(r.sharpe) },
  { label: 'Sortino',            get: (r) => fmt(r.sortino) },
  { label: 'Calmar',             get: (r) => fmt(r.calmar) },
  { label: 'Expectancy',         get: (r) => `${fmt(r.expectancy)} (${fmt(r.expectancy_ratio)})` },
  { label: 'SQN',                get: (r) => fmt(r.sqn) },
  { label: 'Best Pair',          get: (r) => r.best_pair?.key ?? '—' },
  { label: 'Worst Pair',         get: (r) => r.worst_pair?.key ?? '—' },
  { label: 'Trades/day',         get: (r) => fmt(r.trades_per_day) },
  { label: 'Start Balance',      get: (r) => fmtCcy(r.starting_balance, r.stake_currency) },
  { label: 'Timeframe',          get: (r) => r.timeframe ?? '—' },
  { label: 'Backtest Start',     get: (r) => r.backtest_start ?? '—' },
  { label: 'Backtest End',       get: (r) => r.backtest_end ?? '—' },
];

/**
 * backtestResults: Record<runId, strategyResultObject>
 * labels: Record<runId, string> — friendly names for each column
 */
export function BacktestResultComparison({ backtestResults = {}, labels = {} }) {
  const entries = Object.entries(backtestResults);

  if (entries.length < 2) {
    return (
      <p className="text-sm text-muted-foreground text-center py-4">
        Load at least 2 backtest results to compare.
      </p>
    );
  }

  return (
    <div className="space-y-2">
      <h3 className="text-xl font-bold text-center">Backtest Result Comparison</h3>
      <ScrollArea className="w-full" style={{ maxHeight: '70vh' }}>
        <div className="overflow-x-auto">
          <table className="w-full text-xs border-collapse">
            <thead>
              <tr className="border-b">
                <th className="text-left px-3 py-2 sticky left-0 bg-background z-10">Metric</th>
                {entries.map(([runId, result]) => (
                  <th key={runId} className="text-center px-3 py-2 min-w-[140px]">
                    <div className="font-semibold">{labels[runId] || result.strategy_name || runId.slice(0, 8)}</div>
                    <div className="text-muted-foreground font-normal text-[10px]">{result.timeframe} · {result.backtest_start?.slice(0, 10)} – {result.backtest_end?.slice(0, 10)}</div>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {METRICS.map(({ label, get }) => {
                const values = entries.map(([, r]) => get(r));
                return (
                  <tr key={label} className="border-b border-border/30 hover:bg-accent/40">
                    <td className="px-3 py-1 text-muted-foreground sticky left-0 bg-background z-10">{label}</td>
                    {values.map((v, i) => {
                      const isPct = typeof v === 'string' && v.includes('%');
                      const num = isPct ? parseFloat(v) : NaN;
                      const allNums = values.map((vv) => parseFloat(vv)).filter((n) => !isNaN(n));
                      const isBest = isPct && allNums.length > 1 && !isNaN(num) && num === Math.max(...allNums);
                      const isWorst = isPct && allNums.length > 1 && !isNaN(num) && num === Math.min(...allNums);
                      return (
                        <td
                          key={i}
                          className={cn(
                            'px-3 py-1 text-center',
                            isBest && 'text-green-500 font-medium',
                            isWorst && 'text-red-500 font-medium',
                          )}
                        >
                          {v}
                        </td>
                      );
                    })}
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </ScrollArea>
    </div>
  );
}
