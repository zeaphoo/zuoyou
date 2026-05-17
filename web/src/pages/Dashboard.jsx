import { useEffect, useState, useCallback } from 'react';
import { useMgrStore } from '@/stores/mgrStore';
import { Link } from 'react-router-dom';
import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Loader2 } from 'lucide-react';

function Dashboard() {
  const dashboard = useMgrStore((s) => s.dashboard);
  const fetchDashboard = useMgrStore((s) => s.fetchDashboard);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  const load = useCallback(async () => {
    try {
      setError(null);
      await fetchDashboard();
    } catch (e) {
      setError(e.message);
    } finally {
      setLoading(false);
    }
  }, [fetchDashboard]);

  useEffect(() => {
    load();
    const interval = setInterval(load, 30000);
    return () => clearInterval(interval);
  }, [load]);

  if (loading || !dashboard || !dashboard.agents || !dashboard.trading) {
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
      <h1 className="text-3xl font-bold">Dashboard</h1>

      {/* Agent Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground">Total Agents</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold">{dashboard.agents.total_agents}</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-green-600">Running</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold text-green-600">{dashboard.agents.running_agents}</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-yellow-600">Stopped</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold text-yellow-600">{dashboard.agents.stopped_agents}</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-red-600">Errors</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold text-red-600">{dashboard.agents.error_agents}</p>
          </CardContent>
        </Card>
      </div>

      {/* Trading Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground">Total Trades</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold">{dashboard.trading.total_trades}</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground">Total Volume</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold">{dashboard.trading.total_volume.toFixed(2)}</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground">Total PnL</CardTitle>
          </CardHeader>
          <CardContent>
            <p className={`text-4xl font-bold ${dashboard.trading.total_pnl >= 0 ? 'text-green-600' : 'text-red-600'}`}>
              {dashboard.trading.total_pnl.toFixed(2)}
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm text-muted-foreground">Win Rate</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-4xl font-bold">{(dashboard.trading.win_rate * 100).toFixed(1)}%</p>
          </CardContent>
        </Card>
      </div>

      {/* Agent States Table */}
      <Card>
        <CardHeader>
          <CardTitle>Agent States</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b">
                  <th className="text-left py-2">Name</th>
                  <th className="text-left py-2">Symbol</th>
                  <th className="text-left py-2">Strategy</th>
                  <th className="text-left py-2">Status</th>
                  <th className="text-left py-2">Actions</th>
                </tr>
              </thead>
              <tbody>
                {dashboard.agent_states.map((agent) => (
                  <tr key={agent.id} className="border-b last:border-0">
                    <td className="py-2">{agent.name}</td>
                    <td className="py-2">{agent.symbol}</td>
                    <td className="py-2">{agent.strategy}</td>
                    <td className="py-2">
                      <Badge variant={
                        agent.status === 'running' ? 'default' :
                        agent.status === 'error' ? 'destructive' : 'secondary'
                      }>
                        {agent.status}
                      </Badge>
                    </td>
                    <td className="py-2">
                      <Link to="/agents">
                        <Button variant="ghost" size="sm">View</Button>
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </CardContent>
      </Card>

      {/* Recent Trades */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between">
          <CardTitle>Recent Trades</CardTitle>
          <Link to="/trades">
            <Button variant="ghost" size="sm">View All</Button>
          </Link>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b">
                  <th className="text-left py-2">Symbol</th>
                  <th className="text-left py-2">Side</th>
                  <th className="text-left py-2">Price</th>
                  <th className="text-left py-2">Quantity</th>
                  <th className="text-left py-2">PnL</th>
                  <th className="text-left py-2">Time</th>
                </tr>
              </thead>
              <tbody>
                {dashboard.recent_trades.slice(0, 10).map((trade) => (
                  <tr key={trade.id} className="border-b last:border-0">
                    <td className="py-2">{trade.symbol}</td>
                    <td className="py-2">
                      <Badge variant={trade.side === 'buy' ? 'default' : 'destructive'}>
                        {trade.side}
                      </Badge>
                    </td>
                    <td className="py-2">{trade.price.toFixed(2)}</td>
                    <td className="py-2">{trade.quantity.toFixed(4)}</td>
                    <td className={`py-2 ${trade.pnl >= 0 ? 'text-green-600' : 'text-red-600'}`}>
                      {trade.pnl.toFixed(2)}
                    </td>
                    <td className="py-2">{new Date(trade.executed_at).toLocaleString()}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

export default Dashboard;
