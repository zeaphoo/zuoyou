import { useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { ScrollArea } from '@/components/ui/scroll-area';
import { cn } from '@/lib/utils';

function fmtPct(v, d = 2) {
  if (v == null || isNaN(v)) return '—';
  return `${(v * 100).toFixed(d)}%`;
}
function fmt(v, d = 2) {
  if (v == null || isNaN(v)) return '—';
  return Number(v).toFixed(d);
}
function fmtCcy(v, ccy) {
  if (v == null || isNaN(v)) return '—';
  return `${Number(v).toFixed(4)} ${ccy}`;
}

export function BacktestResultTablePer({
  title,
  results = [],
  stakeCurrency = 'USDT',
  stakeCurrencyDecimals = 4,
  keyHeader = 'Key',
  keyHeaders,
}) {
  const [filter, setFilter] = useState('');

  if (!results || results.length === 0) return null;

  const keys = keyHeaders || [keyHeader];
  const isMultiKey = keys.length > 1;

  const filtered = results.filter((r) => {
    if (!filter) return true;
    const keyVal = isMultiKey
      ? keys.map((k) => r[k.toLowerCase().replace(' ', '_')] ?? '').join(' ')
      : String(r.key ?? r[keyHeader.toLowerCase()] ?? '');
    return keyVal.toLowerCase().includes(filter.toLowerCase());
  });

  const getKey = (r) => {
    if (isMultiKey) {
      return keys.map((k) => r[k.toLowerCase().replace(/ /g, '_')] ?? r.key ?? '').join(' / ');
    }
    return r.key ?? r[keyHeader.toLowerCase().replace(/ /g, '_')] ?? '';
  };

  return (
    <Card>
      <CardHeader className="py-2 px-3">
        <CardTitle className="text-sm flex items-center justify-between">
          {title}
          <span className="text-xs text-muted-foreground font-normal">{filtered.length} entries</span>
        </CardTitle>
      </CardHeader>
      <CardContent className="p-0">
        {results.length > 5 && (
          <div className="px-3 pt-1 pb-1">
            <Input
              className="h-6 text-xs"
              placeholder="Filter…"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
            />
          </div>
        )}
        <ScrollArea className="max-h-64">
          <table className="w-full text-xs">
            <thead>
              <tr className="border-b text-muted-foreground">
                <th className="text-left px-3 py-1">{keys.join(' / ')}</th>
                <th className="text-right px-2 py-1">Trades</th>
                <th className="text-right px-2 py-1">Wins</th>
                <th className="text-right px-2 py-1">Draws</th>
                <th className="text-right px-2 py-1">Losses</th>
                <th className="text-right px-2 py-1">Avg Profit</th>
                <th className="text-right px-2 py-1">Total Profit</th>
                <th className="text-right px-2 py-1">Profit {stakeCurrency}</th>
                <th className="text-right px-2 py-1">Avg Dur.</th>
              </tr>
            </thead>
            <tbody>
              {filtered.map((r, i) => (
                <tr
                  key={i}
                  className="border-b border-border/30 hover:bg-accent/40"
                >
                  <td className="px-3 py-0.5 font-medium">{getKey(r)}</td>
                  <td className="px-2 py-0.5 text-right">{r.trades ?? r.total_trades ?? '—'}</td>
                  <td className="px-2 py-0.5 text-right text-green-500">{r.wins ?? '—'}</td>
                  <td className="px-2 py-0.5 text-right text-muted-foreground">{r.draws ?? '—'}</td>
                  <td className="px-2 py-0.5 text-right text-red-500">{r.losses ?? '—'}</td>
                  <td className={cn('px-2 py-0.5 text-right', (r.profit_mean ?? 0) >= 0 ? 'text-green-500' : 'text-red-500')}>
                    {fmtPct(r.profit_mean)}
                  </td>
                  <td className={cn('px-2 py-0.5 text-right', (r.profit_total ?? r.profit_ratio ?? 0) >= 0 ? 'text-green-500' : 'text-red-500')}>
                    {fmtPct(r.profit_total ?? r.profit_ratio)}
                  </td>
                  <td className="px-2 py-0.5 text-right">
                    {r.profit_total_abs != null ? fmtCcy(r.profit_total_abs, stakeCurrency) : '—'}
                  </td>
                  <td className="px-2 py-0.5 text-right text-muted-foreground">{r.duration_avg ?? r.holding_avg ?? '—'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </ScrollArea>
      </CardContent>
    </Card>
  );
}
