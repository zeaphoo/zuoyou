import { useEffect } from 'react';
import { Outlet, useParams, Link, useLocation } from 'react-router-dom';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ArrowLeft } from 'lucide-react';
import { useBotStore } from '@/stores/botStore';

export default function BotDetailLayout() {
  const { botId } = useParams();
  const location = useLocation();
  const { setCurrentBot } = useBotStore();

  useEffect(() => {
    if (botId) {
      setCurrentBot(botId);
    }
  }, [botId, setCurrentBot]);

  const currentPath = location.pathname.split('/').pop();

  return (
    <div className="min-h-screen bg-background">
      {/* Header */}
      <div className="border-b bg-card">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between mb-4">
            <div className="flex items-center gap-4">
              <Link to="/agents">
                <Button variant="ghost" size="sm">
                  <ArrowLeft className="h-4 w-4 mr-2" />
                  Back to Agents
                </Button>
              </Link>
              <h1 className="text-2xl font-bold">Bot: {botId}</h1>
            </div>
          </div>

          {/* Navigation Tabs */}
          <Tabs value={currentPath} className="w-full">
            <TabsList className="w-full justify-start">
              <Link to={`/bot/${botId}/dashboard`}>
                <TabsTrigger value="dashboard">Dashboard</TabsTrigger>
              </Link>
              <Link to={`/bot/${botId}/trade`}>
                <TabsTrigger value="trade">Trading</TabsTrigger>
              </Link>
              <Link to={`/bot/${botId}/backtest`}>
                <TabsTrigger value="backtest">Backtesting</TabsTrigger>
              </Link>
              <Link to={`/bot/${botId}/charts`}>
                <TabsTrigger value="charts">Charts</TabsTrigger>
              </Link>
              <Link to={`/bot/${botId}/logs`}>
                <TabsTrigger value="logs">Logs</TabsTrigger>
              </Link>
              <Link to={`/bot/${botId}/settings`}>
                <TabsTrigger value="settings">Settings</TabsTrigger>
              </Link>
            </TabsList>
          </Tabs>
        </div>
      </div>

      {/* Content */}
      <main className="container mx-auto px-4 py-6">
        <Outlet />
      </main>
    </div>
  );
}
