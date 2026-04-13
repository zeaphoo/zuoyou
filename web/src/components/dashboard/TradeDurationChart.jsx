import {
  ScatterChart,
  Scatter,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from 'recharts';
import { useSettingsStore } from '@/stores/settingsStore';

function durationMin(t) {
  if (!t.close_timestamp || !t.open_timestamp) return null;
  return (t.close_timestamp - t.open_timestamp) / 60000;
}

function fmtDur(min) {
  if (min == null) return '—';
  if (min >= 1440) return `${(min / 1440).toFixed(1)}d`;
  if (min >= 60) return `${(min / 60).toFixed(1)}h`;
  return `${Math.round(min)}m`;
}

const CustomTooltip = ({ active, payload }) => {
  if (!active || !payload?.length) return null;
  const d = payload[0]?.payload;
  return (
    <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md">
      <p>{d?.pair}</p>
      <p>Duration: {fmtDur(d?.duration)}</p>
      <p>Profit: {d?.profit != null ? `${(d.profit * 100).toFixed(2)}%` : '—'}</p>
    </div>
  );
};

export function TradeDurationChart({ trades = [], showTitle = true }) {
  const { profitColor, lossColor } = useSettingsStore();

  const wins = [];
  const losses = [];

  for (const t of trades) {
    const dur = durationMin(t);
    if (dur == null) continue;
    const profit = t.profit_ratio ?? 0;
    const point = { duration: dur, profit, pair: t.pair };
    if (profit >= 0) wins.push(point);
    else losses.push(point);
  }

  if (trades.length === 0) {
    return (
      <div className="flex items-center justify-center h-full text-sm text-muted-foreground">
        No closed trades
      </div>
    );
  }

  return (
    <div className="h-full w-full">
      {showTitle && (
        <p className="text-xs text-center text-muted-foreground mb-1">Trade Duration</p>
      )}
      <ResponsiveContainer width="100%" height="100%">
        <ScatterChart margin={{ top: 8, right: 8, bottom: 4, left: 0 }}>
          <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" />
          <XAxis
            dataKey="duration"
            type="number"
            name="Duration"
            tickFormatter={fmtDur}
            tick={{ fontSize: 10 }}
            tickLine={false}
            axisLine={false}
            label={{ value: 'Duration', position: 'insideBottom', offset: -4, fontSize: 10 }}
          />
          <YAxis
            dataKey="profit"
            type="number"
            name="Profit"
            tickFormatter={(v) => `${(v * 100).toFixed(1)}%`}
            tick={{ fontSize: 10 }}
            tickLine={false}
            axisLine={false}
            width={44}
          />
          <Tooltip content={<CustomTooltip />} />
          <Legend wrapperStyle={{ fontSize: 10 }} />
          <Scatter
            name="Wins"
            data={wins}
            fill={profitColor}
            opacity={0.7}
            r={3}
          />
          <Scatter
            name="Losses"
            data={losses}
            fill={lossColor}
            opacity={0.7}
            r={3}
          />
        </ScatterChart>
      </ResponsiveContainer>
    </div>
  );
}
