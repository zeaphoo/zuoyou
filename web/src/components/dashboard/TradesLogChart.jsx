import {
  ScatterChart,
  Scatter,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  ReferenceLine,
} from 'recharts';
import { useSettingsStore } from '@/stores/settingsStore';

function fmtDate(ts) {
  if (!ts) return '';
  return new Date(ts).toLocaleDateString();
}

function fmtPct(v) {
  if (v == null) return '';
  return `${(v * 100).toFixed(2)}%`;
}

const CustomTooltip = ({ active, payload }) => {
  if (!active || !payload?.length) return null;
  const d = payload[0]?.payload;
  if (!d) return null;
  return (
    <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md space-y-0.5">
      <p className="font-medium">{d.pair}</p>
      <p>Open: {fmtDate(d.open_timestamp)}</p>
      <p>Profit: <span className={d.profit_ratio >= 0 ? 'text-green-500' : 'text-red-500'}>{fmtPct(d.profit_ratio)}</span></p>
      {d.exit_reason && <p>Exit: {d.exit_reason}</p>}
      {d.botName && <p className="text-muted-foreground">{d.botName}</p>}
    </div>
  );
};

export function TradesLogChart({ trades = [] }) {
  const { profitColor, lossColor } = useSettingsStore();

  // Build scatter data: x = close timestamp, y = profit %
  const wins = [];
  const losses = [];

  trades.forEach((t) => {
    if (!t.close_timestamp && !t.open_timestamp) return;
    const x = t.close_timestamp ?? t.open_timestamp;
    const y = t.profit_ratio != null ? t.profit_ratio * 100 : null;
    if (y == null) return;
    const point = { x, y, pair: t.pair, profit_ratio: t.profit_ratio, exit_reason: t.exit_reason, open_timestamp: t.open_timestamp, botName: t.botName };
    if (y >= 0) wins.push(point);
    else losses.push(point);
  });

  if (trades.length === 0) {
    return (
      <div className="flex items-center justify-center h-full text-sm text-muted-foreground">
        No closed trades
      </div>
    );
  }

  const formatXAxis = (ts) => {
    if (!ts) return '';
    return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
  };

  return (
    <ResponsiveContainer width="100%" height="100%">
      <ScatterChart margin={{ top: 8, right: 8, bottom: 4, left: 0 }}>
        <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" />
        <XAxis
          dataKey="x"
          type="number"
          domain={['auto', 'auto']}
          tickFormatter={formatXAxis}
          tick={{ fontSize: 10 }}
          tickLine={false}
          axisLine={false}
        />
        <YAxis
          dataKey="y"
          tickFormatter={(v) => `${v.toFixed(1)}%`}
          tick={{ fontSize: 10 }}
          tickLine={false}
          axisLine={false}
          width={44}
        />
        <Tooltip content={<CustomTooltip />} />
        <ReferenceLine y={0} stroke="hsl(var(--border))" strokeWidth={1} />
        <Scatter
          name="Wins"
          data={wins}
          fill={profitColor}
          opacity={0.75}
          r={3}
        />
        <Scatter
          name="Losses"
          data={losses}
          fill={lossColor}
          opacity={0.75}
          r={3}
        />
      </ScatterChart>
    </ResponsiveContainer>
  );
}
