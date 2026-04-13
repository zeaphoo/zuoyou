import { useState, useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { RefreshCw } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import {
  ComposedChart, Bar, Line, XAxis, YAxis,
  CartesianGrid, Tooltip, ResponsiveContainer, ReferenceLine,
} from 'recharts';
import { useSettingsStore } from '@/stores/settingsStore';

const PERIODS = [
  { value: 'daily', label: 'Days' },
  { value: 'weekly', label: 'Weeks' },
  { value: 'monthly', label: 'Months' },
];
const PROFIT_MODES = [
  { value: 'abs', label: 'Abs $' },
  { value: 'rel', label: 'Rel %' },
];

function fmt(v, d = 4) {
  if (v == null) return '—';
  return Number(v).toFixed(d);
}
function fmtPct(v) {
  if (v == null) return '—';
  return `${(v * 100).toFixed(2)}%`;
}

export function PeriodBreakdown({ botId }) {
  const { bots, fetchDailyStats, fetchWeeklyStats, fetchMonthlyStats } = useBotStore();
  const { profitColor, lossColor } = useSettingsStore();
  const bot = bots[botId];

  const [period, setPeriod] = useState('daily');
  const [mode, setMode] = useState('abs');

  const refresh = async () => {
    if (!botId) return;
    if (period === 'daily') await fetchDailyStats(botId, 30);
    else if (period === 'weekly') await fetchWeeklyStats(botId, 8);
    else await fetchMonthlyStats(botId, 6);
  };

  useEffect(() => { refresh(); }, [botId, period]);

  const getRawData = () => {
    if (period === 'weekly') return bot?.weeklyStats || [];
    if (period === 'monthly') return bot?.monthlyStats || [];
    return bot?.dailyStats || [];
  };

  const raw = getRawData();
  // raw may be array of {date, abs_profit, rel_profit, trade_count, fiat_value} or wrapped object
  const data = Array.isArray(raw) ? raw : (raw?.data || []);

  const chartData = [...data].sort((a, b) => (a.date > b.date ? 1 : -1));

  const fmtY = (v) => mode === 'rel' ? `${(v * 100).toFixed(1)}%` : fmt(v, 2);
  const getProfit = (d) => mode === 'rel' ? (d.rel_profit ?? 0) : (d.abs_profit ?? 0);

  const CustomTooltip = ({ active, payload, label }) => {
    if (!active || !payload?.length) return null;
    const d = payload[0]?.payload;
    return (
      <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md space-y-0.5">
        <p className="font-medium">{label}</p>
        <p>Profit: {mode === 'rel' ? fmtPct(d?.rel_profit) : fmt(d?.abs_profit, 4)}</p>
        <p>Trades: {d?.trade_count ?? '—'}</p>
        {d?.fiat_value != null && <p>Fiat: {fmt(d.fiat_value, 2)}</p>}
      </div>
    );
  };

  return (
    <div className="flex flex-col h-full p-2 gap-2">
      <div className="flex items-center justify-between flex-wrap gap-1">
        <div className="flex gap-1">
          {PERIODS.map((p) => (
            <Button
              key={p.value}
              size="sm"
              variant={period === p.value ? 'default' : 'outline'}
              className="h-6 px-2 text-xs"
              onClick={() => setPeriod(p.value)}
            >
              {p.label}
            </Button>
          ))}
        </div>
        <div className="flex gap-1 items-center">
          {PROFIT_MODES.map((m) => (
            <Button
              key={m.value}
              size="sm"
              variant={mode === m.value ? 'default' : 'outline'}
              className="h-6 px-2 text-xs"
              onClick={() => setMode(m.value)}
            >
              {m.label}
            </Button>
          ))}
          <Button size="icon" variant="ghost" className="h-6 w-6" onClick={refresh}>
            <RefreshCw className="h-3 w-3" />
          </Button>
        </div>
      </div>

      {/* Chart */}
      {chartData.length > 0 && (
        <div className="h-36 shrink-0">
          <ResponsiveContainer width="100%" height="100%">
            <ComposedChart data={chartData} margin={{ top: 4, right: 8, bottom: 0, left: 0 }}>
              <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" />
              <XAxis dataKey="date" tick={{ fontSize: 9 }} tickLine={false} axisLine={false} />
              <YAxis
                yAxisId="profit"
                tickFormatter={fmtY}
                tick={{ fontSize: 9 }}
                tickLine={false}
                axisLine={false}
                width={44}
              />
              <YAxis yAxisId="count" orientation="right" tick={{ fontSize: 9 }} tickLine={false} axisLine={false} width={24} />
              <Tooltip content={<CustomTooltip />} />
              <ReferenceLine yAxisId="profit" y={0} stroke="hsl(var(--border))" />
              <Bar yAxisId="count" dataKey="trade_count" fill="rgba(150,150,150,0.25)" radius={[2,2,0,0]} />
              <Line
                yAxisId="profit"
                type="monotone"
                dataKey={(d) => getProfit(d)}
                stroke={profitColor}
                dot={false}
                strokeWidth={2}
              />
            </ComposedChart>
          </ResponsiveContainer>
        </div>
      )}

      {/* Table */}
      <ScrollArea className="flex-1">
        <table className="w-full text-xs">
          <thead>
            <tr className="border-b text-muted-foreground">
              <th className="text-left px-1 py-1">Date</th>
              <th className="text-right px-1 py-1">Profit</th>
              <th className="text-right px-1 py-1">Trades</th>
              {data[0]?.fiat_value != null && <th className="text-right px-1 py-1">Fiat</th>}
              {data[0]?.rel_profit != null && <th className="text-right px-1 py-1">Profit%</th>}
            </tr>
          </thead>
          <tbody>
            {[...data].reverse().map((row, i) => (
              <tr key={i} className="border-b border-border/30 hover:bg-accent/40">
                <td className="px-1 py-0.5 font-medium">{row.date}</td>
                <td className={cn('px-1 py-0.5 text-right', (row.abs_profit ?? 0) >= 0 ? 'text-green-500' : 'text-red-500')}>
                  {fmt(row.abs_profit, 4)}
                </td>
                <td className="px-1 py-0.5 text-right">{row.trade_count ?? '—'}</td>
                {row.fiat_value != null && <td className="px-1 py-0.5 text-right text-muted-foreground">{fmt(row.fiat_value, 2)}</td>}
                {row.rel_profit != null && <td className={cn('px-1 py-0.5 text-right', (row.rel_profit ?? 0) >= 0 ? 'text-green-500' : 'text-red-500')}>{fmtPct(row.rel_profit)}</td>}
              </tr>
            ))}
            {data.length === 0 && (
              <tr><td colSpan={5} className="text-center text-muted-foreground py-4">No data</td></tr>
            )}
          </tbody>
        </table>
      </ScrollArea>
    </div>
  );
}
