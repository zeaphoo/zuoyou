import { useState } from 'react';
import { Button } from '@/components/ui/button';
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

/**
 * periodicBreakdown shape:
 * { day?: [...], week?: [...], month?: [...], year?: [...], weekday?: [...] }
 * Each entry: { date, trades, profit_abs, profit_factor, wins, draws, losses/loses }
 */
export function BacktestResultPeriodBreakdown({ periodicBreakdown }) {
  const available = [];
  if (periodicBreakdown?.month?.length) available.push({ value: 'month', label: 'Months' });
  if (periodicBreakdown?.week?.length) available.push({ value: 'week', label: 'Weeks' });
  if (periodicBreakdown?.day?.length) available.push({ value: 'day', label: 'Days' });
  if (periodicBreakdown?.year?.length) available.push({ value: 'year', label: 'Years' });
  if (periodicBreakdown?.weekday?.length) available.push({ value: 'weekday', label: 'Weekday' });

  const [selected, setSelected] = useState(available[0]?.value || 'month');

  if (!available.length) return null;

  const rows = periodicBreakdown[selected] || [];

  return (
    <div className="space-y-2">
      <div className="flex gap-1 flex-wrap">
        {available.map((opt) => (
          <Button
            key={opt.value}
            size="sm"
            variant={selected === opt.value ? 'default' : 'outline'}
            className="h-6 px-2 text-xs"
            onClick={() => setSelected(opt.value)}
          >
            {opt.label}
          </Button>
        ))}
      </div>

      <ScrollArea className="max-h-64">
        <table className="w-full text-xs">
          <thead>
            <tr className="border-b text-muted-foreground">
              <th className="text-left px-2 py-1">Date</th>
              <th className="text-right px-2 py-1">Trades</th>
              <th className="text-right px-2 py-1">Total Profit</th>
              <th className="text-right px-2 py-1">Profit Factor</th>
              <th className="text-right px-2 py-1">Wins</th>
              <th className="text-right px-2 py-1">Draws</th>
              <th className="text-right px-2 py-1">Losses</th>
              <th className="text-right px-2 py-1">Win Rate</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row, i) => {
              const losses = row.loses ?? row.losses ?? 0;
              const total = (row.wins ?? 0) + (row.draws ?? 0) + losses;
              const winRate = total > 0 ? (row.wins ?? 0) / total : null;
              return (
                <tr key={i} className="border-b border-border/30 hover:bg-accent/40">
                  <td className="px-2 py-0.5 font-medium">{row.date}</td>
                  <td className="px-2 py-0.5 text-right">{row.trades ?? '—'}</td>
                  <td className={cn('px-2 py-0.5 text-right', (row.profit_abs ?? 0) >= 0 ? 'text-green-500' : 'text-red-500')}>
                    {fmt(row.profit_abs)}
                  </td>
                  <td className="px-2 py-0.5 text-right">{fmt(row.profit_factor)}</td>
                  <td className="px-2 py-0.5 text-right text-green-500">{row.wins ?? '—'}</td>
                  <td className="px-2 py-0.5 text-right text-muted-foreground">{row.draws ?? '—'}</td>
                  <td className="px-2 py-0.5 text-right text-red-500">{losses || '—'}</td>
                  <td className="px-2 py-0.5 text-right">{fmtPct(winRate)}</td>
                </tr>
              );
            })}
            {rows.length === 0 && (
              <tr><td colSpan={8} className="text-center text-muted-foreground py-4">No data</td></tr>
            )}
          </tbody>
        </table>
      </ScrollArea>
    </div>
  );
}
