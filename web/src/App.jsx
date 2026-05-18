import { BrowserRouter, Routes, Route, Link, Navigate, useNavigate } from 'react-router-dom';
import { useState, useEffect } from 'react';
import Dashboard from './pages/Dashboard';
import AgentList from './pages/BotList';
import TradeList from './pages/TradeList';
import BotDetailLayout from './pages/BotDetail';
import { Button } from '@/components/ui/button';
import { Toaster } from '@/components/ui/toaster';
import { LoginView } from '@/views/AuthLoginView';
import { RequireAuth } from '@/components/RequireAuth';
import { logout } from '@/api/mgrApi';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';

// Bot detail views
import { DashboardView } from '@/views/DashboardView';
import { TradingView } from '@/views/TradingView';
import { BacktestingView } from '@/views/BacktestingView';
import { ChartsView } from '@/views/ChartsView';
import { LogsView } from '@/views/LogsView';
import { SettingsView } from '@/views/SettingsView';

function Topbar() {
  const navigate = useNavigate();
  const [user, setUser] = useState(null);

  useEffect(() => {
    const stored = localStorage.getItem('user');
    if (stored) {
      try {
        setUser(JSON.parse(stored));
      } catch {
        // ignore
      }
    }
  }, []);

  const handleLogout = async () => {
    try {
      await logout();
    } catch {
      // ignore server error, still logout locally
    }
    localStorage.removeItem('token');
    localStorage.removeItem('user');
    navigate('/login');
  };

  return (
    <nav className="border-b bg-primary text-primary-foreground">
      <div className="container mx-auto px-4 h-10 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <Link to="/" className="flex items-center gap-2">
            <img src="/zuoyou-logo.svg" alt="ZuoYou" className="h-6 w-auto" />
            <span className="text-base font-bold">ZuoYou</span>
          </Link>
          <div className="flex items-center gap-1">
            <Link to="/">
              <Button variant="ghost" size="sm" className="h-7 px-2 text-xs text-primary-foreground hover:bg-primary-foreground/20">Dashboard</Button>
            </Link>
            <Link to="/agents">
              <Button variant="ghost" size="sm" className="h-7 px-2 text-xs text-primary-foreground hover:bg-primary-foreground/20">Agents</Button>
            </Link>
            <Link to="/trades">
              <Button variant="ghost" size="sm" className="h-7 px-2 text-xs text-primary-foreground hover:bg-primary-foreground/20">Trades</Button>
            </Link>
          </div>
        </div>
        {user && (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" className="h-7 flex items-center gap-1.5 px-2 text-primary-foreground hover:bg-primary-foreground/20">
                <Avatar className="h-5 w-5">
                  <AvatarFallback className="text-[10px] font-medium bg-primary-foreground/20 text-primary-foreground">
                    {user.username?.charAt(0).toUpperCase()}
                  </AvatarFallback>
                </Avatar>
                <span className="text-xs">{user.username}</span>
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuLabel>
                {user.username} ({user.role})
              </DropdownMenuLabel>
              <DropdownMenuSeparator />
              <DropdownMenuItem onClick={handleLogout}>
                Logout
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
    </nav>
  );
}

function App() {
  return (
    <BrowserRouter>
      <Routes>
        {/* Public route */}
        <Route path="/login" element={<LoginView />} />

        {/* Protected routes */}
        <Route
          path="/*"
          element={
            <RequireAuth>
              <div className="min-h-screen bg-background">
                <Topbar />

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
            </RequireAuth>
          }
        />
      </Routes>
    </BrowserRouter>
  );
}

export default App;
