import {
  LineChart, Line, XAxis, YAxis,
  CartesianGrid, Tooltip, ResponsiveContainer, ReferenceLine,
} from 'recharts';

/**
 * marketChangeData: { columns: string[], data: any[][] }
 * columns contains '__date_ts' and 'rel_mean'
 */
export function MarketChangeChart({ marketChangeData }) {
  if (!marketChangeData?.data?.length) return null;

  const dateIdx = marketChangeData.columns.indexOf('__date_ts');
  const relIdx = marketChangeData.columns.indexOf('rel_mean');

  const chartData = marketChangeData.data.map((row) => ({
    date: row[dateIdx],
    rel_mean: row[relIdx] != null ? row[relIdx] * 100 : null,
  }));

  const fmtDate = (ts) => {
    if (!ts) return '';
    return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
  };

  const CustomTooltip = ({ active, payload, label }) => {
    if (!active || !payload?.length) return null;
    return (
      <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md">
        <p>{fmtDate(label)}</p>
        <p>Market change: {payload[0]?.value?.toFixed(2)}%</p>
      </div>
    );
  };

  return (
    <ResponsiveContainer width="100%" height="100%">
      <LineChart data={chartData} margin={{ top: 4, right: 12, bottom: 0, left: 0 }}>
        <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" />
        <XAxis
          dataKey="date"
          tickFormatter={fmtDate}
          tick={{ fontSize: 9 }}
          tickLine={false}
          axisLine={false}
        />
        <YAxis
          tickFormatter={(v) => `${v.toFixed(1)}%`}
          tick={{ fontSize: 9 }}
          tickLine={false}
          axisLine={false}
          width={44}
        />
        <Tooltip content={<CustomTooltip />} />
        <ReferenceLine y={0} stroke="hsl(var(--border))" />
        <Line
          type="monotone"
          dataKey="rel_mean"
          stroke="hsl(var(--muted-foreground))"
          dot={false}
          strokeWidth={1.5}
          name="Market change %"
        />
      </LineChart>
    </ResponsiveContainer>
  );
}
