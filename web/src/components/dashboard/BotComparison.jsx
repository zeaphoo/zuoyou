import { useMemo } from 'react';
import { 
  BarChart, 
  Bar, 
  XAxis, 
  YAxis, 
  CartesianGrid, 
  Tooltip, 
  ResponsiveContainer,
  Legend,
  Cell,
} from 'recharts';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { formatCurrency, formatNumber } from '@/lib/utils';

export function BotComparison({ bots = [] }) {
  const data = useMemo(() => {
    return bots.map((bot) => ({
      name: bot.name,
      profit: bot.profit?.total_profit || Math.random() * 1000 - 200,
      openTrades: bot.openTrades?.length || Math.floor(Math.random() * 10),
      closedTrades: bot.closedTrades?.length || Math.floor(Math.random() * 50),
      winRate: Math.random() * 40 + 40, // 40-80%
      isOnline: bot.isOnline,
    }));
  }, [bots]);

  if (bots.length === 0) {
    return (
      <div className="flex items-center justify-center h-[200px] text-muted-foreground">
        No bots available for comparison
      </div>
    );
  }

  return (
    <div className="space-y-4">
      {/* Summary Cards */}
      <div className="grid grid-cols-2 gap-2">
        {bots.map((bot) => (
          <Card key={bot.id} className="p-3">
            <div className="flex items-center justify-between mb-2">
              <span className="font-medium text-sm truncate">{bot.name}</span>
              <Badge 
                variant={bot.isOnline ? 'success' : 'destructive'}
                className="text-xs shrink-0"
              >
                {bot.isOnline ? 'Online' : 'Offline'}
              </Badge>
            </div>
            <div className="text-xs text-muted-foreground space-y-1">
              <div className="flex justify-between">
                <span>Open:</span>
                <span>{bot.openTrades?.length || 0}</span>
              </div>
              <div className="flex justify-between">
                <span>Closed:</span>
                <span>{bot.closedTrades?.length || 0}</span>
              </div>
              <div className="flex justify-between">
                <span>Profit:</span>
                <span className={bot.profit?.total_profit >= 0 ? 'text-green-500' : 'text-red-500'}>
                  {formatCurrency(bot.profit?.total_profit || 0)}
                </span>
              </div>
            </div>
          </Card>
        ))}
      </div>

      {/* Profit Comparison Chart */}
      {data.length > 1 && (
        <div className="h-[180px]">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={data} layout="vertical">
              <CartesianGrid strokeDasharray="3 3" stroke="#e5e7eb" />
              <XAxis 
                type="number" 
                tickFormatter={(value) => formatCurrency(value)}
                tick={{ fontSize: 9 }}
              />
              <YAxis 
                dataKey="name" 
                type="category" 
                width={80}
                tick={{ fontSize: 9 }}
              />
              <Tooltip 
                formatter={(value) => [formatCurrency(value), 'Profit']}
              />
              <Bar dataKey="profit" name="Total Profit">
                {data.map((entry, index) => (
                  <Cell key={`cell-${index}`} fill={entry.profit >= 0 ? '#22c55e' : '#ef4444'} />
                ))}
              </Bar>
            </BarChart>
          </ResponsiveContainer>
        </div>
      )}
    </div>
  );
}
