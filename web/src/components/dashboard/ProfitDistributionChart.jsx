import { useMemo } from 'react';
import { 
  BarChart, 
  Bar, 
  XAxis, 
  YAxis, 
  CartesianGrid, 
  Tooltip, 
  ResponsiveContainer,
  ReferenceLine,
  Cell,
} from 'recharts';
import { formatNumber } from '@/lib/utils';

export function ProfitDistributionChart({ trades = [], showTitle = true }) {
  const data = useMemo(() => {
    // Group trades by profit percentage ranges
    const ranges = [
      { range: '-10%+', min: -Infinity, max: -10, count: 0 },
      { range: '-5% to -10%', min: -10, max: -5, count: 0 },
      { range: '0% to -5%', min: -5, max: 0, count: 0 },
      { range: '0% to 5%', min: 0, max: 5, count: 0 },
      { range: '5% to 10%', min: 5, max: 10, count: 0 },
      { range: '10%+', min: 10, max: Infinity, count: 0 },
    ];

    trades.forEach((trade) => {
      const profitPct = (trade.profit_ratio || 0) * 100;
      const range = ranges.find((r) => profitPct >= r.min && profitPct < r.max);
      if (range) {
        range.count++;
      }
    });

    return ranges;
  }, [trades]);

  const totalTrades = trades.length;

  if (totalTrades === 0) {
    return (
      <div className="flex items-center justify-center h-[200px] text-muted-foreground">
        No trade data available
      </div>
    );
  }

  return (
    <ResponsiveContainer width="100%" height={250}>
      <BarChart data={data}>
        <CartesianGrid strokeDasharray="3 3" stroke="#e5e7eb" />
        <XAxis 
          dataKey="range" 
          tick={{ fontSize: 9 }}
          interval={0}
          angle={-30}
          textAnchor="end"
          height={60}
        />
        <YAxis tick={{ fontSize: 10 }} />
        <Tooltip 
          formatter={(value) => [`${value} trades`, 'Count']}
          labelFormatter={(label) => `Range: ${label}`}
        />
        <ReferenceLine y={0} stroke="#000" />
        <Bar dataKey="count" name="Trades">
          {data.map((entry, index) => (
            <Cell 
              key={`cell-${index}`} 
              fill={index < 3 ? '#ef4444' : '#22c55e'} 
            />
          ))}
        </Bar>
      </BarChart>
    </ResponsiveContainer>
  );
}
