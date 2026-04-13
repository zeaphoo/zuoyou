import { useState, useMemo } from 'react';
import { Input } from '@/components/ui/input';
import { Lock } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useSettingsStore } from '@/stores/settingsStore';

function fmtPct(v) {
  if (v == null) return '';
  return `${(v * 100).toFixed(2)}%`;
}
function fmtTs(ts) {
  if (!ts) return '';
  return new Date(ts).toLocaleString();
}

export function PairSummary({
  pairlist = [],
  currentLocks = [],
  trades = [],
  sortMethod = 'normal',
  backtestMode = false,
  startingBalance = 0,
  selectedPair = '',
  onSelectPair,
}) {
  const { profitColor, lossColor } = useSettingsStore();
  const [filter, setFilter] = useState('');

  const combined = useMemo(() => {
    const comb = pairlist
      .map((pair) => {
        const pairTrades = trades.filter((t) => t.pair === pair);
        const allLocks = currentLocks
          .filter((l) => l.pair === pair)
          .sort((a, b) => b.lock_end_timestamp - a.lock_end_timestamp);

        const locks = allLocks[0] || null;
        const lockReason = locks
          ? `${fmtTs(locks.lock_end_timestamp)} - ${locks.side || ''} - ${locks.reason || ''}`
          : '';

        let profit = 0;
        let profitAbs = 0;
        pairTrades.forEach((t) => {
          profit += t.profit_ratio ?? 0;
          profitAbs += t.profit_abs ?? 0;
        });

        if (sortMethod === 'profit' && startingBalance) {
          profit = profitAbs / startingBalance;
        }

        const trade = pairTrades.length ? pairTrades[0] : null;
        const profitTitle = pairTrades.length
          ? `Current profit: ${fmtPct(profit)}${trade ? `\nOpen since: ${fmtTs(trade.open_timestamp)}` : ''}`
          : '';

        if (filter && !pair.toLowerCase().includes(filter.toLowerCase())) return null;

        return { pair, trade, locks, lockReason, profitTitle, profit, profitAbs, tradeCount: pairTrades.length };
      })
      .filter(Boolean);

    if (sortMethod === 'profit') {
      comb.sort((a, b) => b.profit - a.profit);
    } else {
      comb.sort((a, b) => {
        if (a.trade && !b.trade) return -1;
        if (!a.trade && b.trade) return 1;
        if (a.trade && b.trade) return a.trade.trade_id > b.trade.trade_id ? 1 : -1;
        if (!a.locks && b.locks) return -1;
        if (a.locks && !b.locks) return 1;
        if (a.locks && b.locks) return a.locks.lock_end_timestamp > b.locks.lock_end_timestamp ? 1 : -1;
        return 0;
      });
    }
    return comb;
  }, [pairlist, trades, currentLocks, sortMethod, startingBalance, filter]);

  return (
    <div className="flex flex-col h-full">
      <div className="px-1 pb-1">
        <Input
          className="h-7 text-xs"
          placeholder="Filter pairs…"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
      </div>
      <ul className="divide-y divide-border border rounded text-xs overflow-y-auto flex-1">
        {combined.map(({ pair, trade, locks, lockReason, profitTitle, profit, tradeCount }) => (
          <li
            key={pair}
            className={cn(
              'flex items-center justify-between px-2 py-1.5 cursor-pointer hover:bg-accent/40',
              selectedPair === pair && 'bg-primary text-primary-foreground'
            )}
            title={profitTitle || pair}
            onClick={() => onSelectPair?.(pair)}
          >
            <div className="flex items-center gap-1.5 font-medium min-w-0">
              <span className="truncate">{pair}</span>
              {locks && (
                <span title={lockReason}>
                  <Lock className="h-3 w-3 text-yellow-500 shrink-0" />
                </span>
              )}
            </div>

            {trade && !backtestMode && (
              <span
                style={{ color: profit >= 0 ? profitColor : lossColor }}
                className="font-medium tabular-nums ml-2 shrink-0"
              >
                {fmtPct(profit)}
              </span>
            )}

            {backtestMode && tradeCount > 0 && (
              <span
                style={{
                  color: profit >= 0 ? profitColor : lossColor,
                  background: (profit >= 0 ? profitColor : lossColor) + '22',
                }}
                className="rounded px-1 ml-2 shrink-0"
              >
                {fmtPct(profit)}
              </span>
            )}
          </li>
        ))}
        {combined.length === 0 && (
          <li className="text-muted-foreground text-center py-4">No pairs</li>
        )}
      </ul>
    </div>
  );
}
