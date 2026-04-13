import {
  ComposedChart,
  Bar,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
  ReferenceLine,
} from 'recharts';
import { useSettingsStore } from '@/stores/settingsStore';

function buildHourly(trades) {
  const res = Array.from({ length: 24 }, (_, i) => ({ hour: `${i}h`, profit: 0, count: 0 }));
  for (const t of trades) {
    if (!t.close_timestamp) continue;
    const h = new Date(t.close_timestamp).getUTCHours();
    res[h].profit += t.profit_ratio ?? 0;
    res[h].count += 1;
  }
  return res;
}

const CustomTooltip = ({ active, payload, label }) => {
  if (!active || !payload?.length) return null;
  return (
    <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md space-y-0.5">
      <p className="font-medium">{label}</p>
      {payload.map((p) => (
        <p key={p.name} style={{ color: p.color }}>
          {p.name}: {p.name === 'profit' ? `${(p.value * 100).toFixed(2)}%` : p.value}
        </p>
      ))}
    </div>
  );
};

export function HourlyChart({ trades = [], showTitle = true }) {
  const { profitColor, lossColor } = useSettingsStore();
  const data = buildHourly(trades);

  if (trades.length === 0) {
    return (
      <div className="flex items-center justify-center h-full text-sm text-muted-foreground">
        No closed trades
      </div>
    );
  }

  return (
    <div className="h-full w-full">
      {showTitle && <p className="text-xs text-center text-muted-foreground mb-1">Hourly Profit</p>}
      <ResponsiveContainer width="100%" height="100%">
        <ComposedChart data={data} margin={{ top: 8, right: 8, bottom: 4, left: 0 }}>
          <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" />
          <XAxis dataKey="hour" tick={{ fontSize: 10 }} tickLine={false} axisLine={false} />
          <YAxis
            yAxisId="profit"
            tickFormatter={(v) => `${(v * 100).toFixed(1)}%`}
            tick={{ fontSize: 10 }}
            tickLine={false}
            axisLine={false}
            width={44}
          />
          <YAxis
            yAxisId="count"
            orientation="right"
            tick={{ fontSize: 10 }}
            tickLine={false}
            axisLine={false}
            width={28}
          />
          <Tooltip content={<CustomTooltip />} />
          <Legend wrapperStyle={{ fontSize: 10 }} />
          <ReferenceLine yAxisId="profit" y={0} stroke="hsl(var(--border))" />
          <Bar
            yAxisId="count"
            dataKey="count"
            name="count"
            fill="rgba(150,150,150,0.3)"
            radius={[2, 2, 0, 0]}
          />
          <Line
            yAxisId="profit"
            type="monotone"
            dataKey="profit"
            name="profit"
            stroke={profitColor}
            dot={false}
            strokeWidth={2}
          />
        </ComposedChart>
      </ResponsiveContainer>
    </div>
  );
}
