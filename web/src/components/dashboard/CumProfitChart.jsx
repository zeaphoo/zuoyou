import { useMemo } from 'react';
import { 
  LineChart, 
  Line, 
  XAxis, 
  YAxis, 
  CartesianGrid, 
  Tooltip, 
  ResponsiveContainer,
  Area,
  ComposedChart,
} from 'recharts';
import { formatCurrency, formatNumber } from '@/lib/utils';

export function CumProfitChart({ trades = [], openTrades = [], showTitle = true }) {
  const data = useMemo(() => {
    // Combine and sort trades by date
    const allTrades = [...trades, ...openTrades].sort((a, b) => {
      const dateA = new Date(a.close_date || a.open_date || a.openDate);
      const dateB = new Date(b.close_date || b.open_date || b.openDate);
      return dateA - dateB;
    });

    // Calculate cumulative profit
    let cumulative = 0;
    return allTrades.map((trade) => {
      const profit = trade.profit || trade.amount * trade.open_rate * (trade.profit_ratio || 0);
      cumulative += profit;
      return {
        date: trade.close_date || trade.open_date || trade.openDate,
        profit: cumulative,
      };
    });
  }, [trades, openTrades]);

  if (data.length === 0) {
    return (
      <div className="flex items-center justify-center h-[200px] text-muted-foreground">
        No trade data available
      </div>
    );
  }

  return (
    <ResponsiveContainer width="100%" height={250}>
      <ComposedChart data={data}>
        <defs>
          <linearGradient id="colorCumProfit" x1="0" y1="0" x2="0" y2="1">
            <stop offset="5%" stopColor="#22c55e" stopOpacity={0.8}/>
            <stop offset="95%" stopColor="#22c55e" stopOpacity={0.1}/>
          </linearGradient>
        </defs>
        <CartesianGrid strokeDasharray="3 3" stroke="#e5e7eb" />
        <XAxis 
          dataKey="date" 
          tickFormatter={(date) => new Date(date).toLocaleDateString()}
          tick={{ fontSize: 10 }}
        />
        <YAxis 
          tickFormatter={(value) => formatCurrency(value)}
          tick={{ fontSize: 10 }}
        />
        <Tooltip 
          formatter={(value) => [formatCurrency(value), 'Cumulative Profit']}
          labelFormatter={(label) => `Date: ${new Date(label).toLocaleDateString()}`}
        />
        <Area 
          type="monotone" 
          dataKey="profit" 
          stroke="#22c55e" 
          fill="url(#colorCumProfit)" 
          strokeWidth={2}
        />
        <Line 
          type="monotone" 
          dataKey="profit" 
          stroke="#22c55e" 
          strokeWidth={2}
          dot={false}
        />
      </ComposedChart>
    </ResponsiveContainer>
  );
}
