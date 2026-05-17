import { useEffect, useState, useCallback } from 'react';
import { useMgrStore } from '@/stores/mgrStore';
import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Loader2 } from 'lucide-react';

function TradeList() {
  const trades = useMgrStore((s) => s.trades);
  const fetchTrades = useMgrStore((s) => s.fetchTrades);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  const load = useCallback(async () => {
    try {
      setError(null);
      await fetchTrades();
    } catch (e) {
      setError(e.message);
    } finally {
      setLoading(false);
    }
  }, [fetchTrades]);

  useEffect(() => {
    load();
    const interval = setInterval(load, 10000);
    return () => clearInterval(interval);
  }, [load]);

  if (loading) {
    return (
      <div className="flex justify-center items-center h-64">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex justify-center items-center h-64">
        <p className="text-destructive">{error}</p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Trade History</h1>

      <Card>
        <CardHeader>
          <CardTitle>All Trades</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b">
                  <th className="text-left py-2">Bot ID</th>
                  <th className="text-left py-2">Symbol</th>
                  <th className="text-left py-2">Side</th>
                  <th className="text-left py-2">Price</th>
                  <th className="text-left py-2">Quantity</th>
                  <th className="text-left py-2">Fee</th>
                  <th className="text-left py-2">PnL</th>
                  <th className="text-left py-2">Status</th>
                  <th className="text-left py-2">Time</th>
                </tr>
              </thead>
              <tbody>
                {trades.map((trade) => (
                  <tr key={trade.id} className="border-b last:border-0">
                    <td className="py-2 font-mono text-xs">{trade.bot_id.substring(0, 8)}...</td>
                    <td className="py-2">{trade.symbol}</td>
                    <td className="py-2">
                      <Badge variant={trade.side === 'buy' ? 'default' : 'destructive'}>
                        {trade.side}
                      </Badge>
                    </td>
                    <td className="py-2">{trade.price.toFixed(2)}</td>
                    <td className="py-2">{trade.quantity.toFixed(4)}</td>
                    <td className="py-2">{trade.fee.toFixed(4)}</td>
                    <td className={`py-2 font-bold ${trade.pnl >= 0 ? 'text-green-600' : 'text-red-600'}`}>
                      {trade.pnl.toFixed(2)}
                    </td>
                    <td className="py-2">
                      <Badge variant="outline">{trade.status}</Badge>
                    </td>
                    <td className="py-2">{new Date(trade.executed_at).toLocaleString()}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {trades.length === 0 && (
            <div className="text-center py-8 text-muted-foreground">
              No trades found
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}

export default TradeList;
