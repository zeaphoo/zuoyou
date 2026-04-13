import { useMemo } from 'react';
import { 
  BarChart, 
  Bar, 
  XAxis, 
  YAxis, 
  CartesianGrid, 
  Tooltip, 
  ResponsiveContainer,
  Cell,
} from 'recharts';
import { formatCurrency, formatNumber } from '@/lib/utils';

// Mock daily data for demonstration
const mockDailyData = [
  { date: '2024-01-01', profit: 125.50, count: 2 },
  { date: '2024-01-02', profit: -45.20, count: 1 },
  { date: '2024-01-03', profit: 230.80, count: 3 },
  { date: '2024-01-04', profit: 89.30, count: 1 },
  { date: '2024-01-05', profit: -12.40, count: 2 },
  { date: '2024-01-06', profit: 156.70, count: 2 },
  { date: '2024-01-07', profit: 78.90, count: 1 },
];

export function DailyChart({ dailyStats = [], multiBot = false }) {
  const data = useMemo(() => {
    // Use mock data if no real data available
    const stats = dailyStats.length > 0 ? dailyStats : mockDailyData;
    
    return stats.map((day) => ({
      date: day.date,
      profit: day.profit || day.abs_profit || 0,
      count: day.count || day.trade_count || 0,
    }));
  }, [dailyStats]);

  if (data.length === 0) {
    return (
      <div className="flex items-center justify-center h-[200px] text-muted-foreground">
        No daily data available
      </div>
    );
  }

  return (
    <ResponsiveContainer width="100%" height={250}>
      <BarChart data={data}>
        <defs>
          <linearGradient id="colorDailyProfit" x1="0" y1="0" x2="0" y2="1">
            <stop offset="5%" stopColor="#3b82f6" stopOpacity={0.8}/>
            <stop offset="95%" stopColor="#3b82f6" stopOpacity={0.3}/>
          </linearGradient>
        </defs>
        <CartesianGrid strokeDasharray="3 3" stroke="#e5e7eb" />
        <XAxis 
          dataKey="date" 
          tickFormatter={(date) => new Date(date).toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}
          tick={{ fontSize: 10 }}
        />
        <YAxis 
          tickFormatter={(value) => formatCurrency(value)}
          tick={{ fontSize: 10 }}
        />
        <Tooltip 
          formatter={(value, name) => {
            if (name === 'profit') return [formatCurrency(value), 'Profit'];
            return [value, 'Trades'];
          }}
          labelFormatter={(label) => `Date: ${new Date(label).toLocaleDateString()}`}
        />
        <Bar dataKey="profit" name="Daily Profit">
          {data.map((entry, index) => (
            <Cell key={`cell-${index}`} fill={entry.profit >= 0 ? '#22c55e' : '#ef4444'} />
          ))}
        </Bar>
      </BarChart>
    </ResponsiveContainer>
  );
}
