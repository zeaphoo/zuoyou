import { PieChart, Pie, Cell, Tooltip, ResponsiveContainer, Legend } from 'recharts';

const COLORS = [
  '#6366f1', '#22c55e', '#f59e0b', '#ef4444', '#3b82f6',
  '#8b5cf6', '#ec4899', '#14b8a6', '#f97316', '#84cc16',
];

const CustomTooltip = ({ active, payload }) => {
  if (!active || !payload?.length) return null;
  const d = payload[0];
  return (
    <div className="rounded border border-border bg-popover text-popover-foreground text-xs p-2 shadow-md space-y-0.5">
      <p className="font-medium">{d.name}</p>
      <p>Est. Stake: {Number(d.value).toFixed(4)}</p>
      <p>{(d.payload.percent * 100).toFixed(2)}%</p>
    </div>
  );
};

export function BalanceChart({ balances = [], stakeCurrency = '' }) {
  if (!balances.length) {
    return (
      <div className="flex items-center justify-center h-full text-sm text-muted-foreground">
        No balance data
      </div>
    );
  }

  const data = balances
    .filter((b) => b.est_stake > 0)
    .map((b) => ({ name: b.currency, value: b.est_stake }));

  if (!data.length) return null;

  const total = data.reduce((s, d) => s + d.value, 0);
  const dataWithPct = data.map((d) => ({ ...d, percent: d.value / total }));

  return (
    <ResponsiveContainer width="100%" height="100%">
      <PieChart>
        <Pie
          data={dataWithPct}
          cx="50%"
          cy="50%"
          innerRadius="40%"
          outerRadius="70%"
          dataKey="value"
          nameKey="name"
          label={({ name, percent }) => `${name} ${(percent * 100).toFixed(1)}%`}
          labelLine={false}
        >
          {dataWithPct.map((_, i) => (
            <Cell key={i} fill={COLORS[i % COLORS.length]} />
          ))}
        </Pie>
        <Tooltip content={<CustomTooltip />} />
      </PieChart>
    </ResponsiveContainer>
  );
}
