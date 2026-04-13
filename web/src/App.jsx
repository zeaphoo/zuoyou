import { BrowserRouter, Routes, Route, Link, Navigate } from 'react-router-dom';
import Dashboard from './pages/Dashboard';
import AgentList from './pages/BotList';
import TradeList from './pages/TradeList';
import BotDetailLayout from './pages/BotDetail';
import { Button } from '@/components/ui/button';
import { Toaster } from '@/components/ui/toaster';

// Bot detail views
import { DashboardView } from '@/views/DashboardView';
import { TradingView } from '@/views/TradingView';
import { BacktestingView } from '@/views/BacktestingView';
import { ChartsView } from '@/views/ChartsView';
import { LogsView } from '@/views/LogsView';
import { SettingsView } from '@/views/SettingsView';

function App() {
  return (
    <BrowserRouter>
      <div className="min-h-screen bg-background">
        {/* Navbar */}
        <nav className="border-b bg-card">
          <div className="container mx-auto px-4 h-16 flex items-center justify-between">
            <Link to="/" className="flex items-center gap-2">
              <span className="text-xl font-bold text-primary">Zuoyou</span>
              <span className="text-xl font-semibold">Manager</span>
            </Link>
            <div className="flex items-center gap-2">
              <Link to="/">
                <Button variant="ghost">Dashboard</Button>
              </Link>
              <Link to="/agents">
                <Button variant="ghost">Agents</Button>
              </Link>
              <Link to="/trades">
                <Button variant="ghost">Trades</Button>
              </Link>
            </div>
          </div>
        </nav>

        {/* Page Content */}
        <main className="container mx-auto px-4 py-8">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/agents" element={<AgentList />} />
            <Route path="/trades" element={<TradeList />} />
            
            {/* Bot Detail Routes */}
            <Route path="/bot/:botId" element={<BotDetailLayout />}>
              <Route index element={<Navigate to="dashboard" replace />} />
              <Route path="dashboard" element={<DashboardView />} />
              <Route path="trade" element={<TradingView />} />
              <Route path="backtest" element={<BacktestingView />} />
              <Route path="charts" element={<ChartsView />} />
              <Route path="logs" element={<LogsView />} />
              <Route path="settings" element={<SettingsView />} />
            </Route>
          </Routes>
        </main>
      </div>
      <Toaster />
    </BrowserRouter>
  );
}

export default App;
