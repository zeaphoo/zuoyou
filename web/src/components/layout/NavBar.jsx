import { useState, useEffect } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import { 
  LayoutDashboard, 
  TrendingUp, 
  BarChart3, 
  FileText, 
  Settings, 
  LogIn,
  LogOut,
  ChevronDown,
  Menu,
  X,
  Bot,
  RefreshCw,
  Lock,
  Unlock,
  FlaskConical,
  HardDriveDownload,
  ListFilter
} from 'lucide-react';
import { useBotStore } from '@/stores/botStore';
import { useLayoutStore } from '@/stores/layoutStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { cn } from '@/lib/utils';

const navItems = [
  { path: '/dashboard', label: 'Dashboard', icon: LayoutDashboard },
  { path: '/trade', label: 'Trading', icon: TrendingUp },
  { path: '/charts', label: 'Charts', icon: BarChart3 },
  { path: '/backtest', label: 'Backtest', icon: FlaskConical },
  { path: '/download_data', label: 'Download', icon: HardDriveDownload },
  { path: '/pairlist_config', label: 'Pairlist', icon: ListFilter },
  { path: '/logs', label: 'Logs', icon: FileText },
  { path: '/settings', label: 'Settings', icon: Settings },
];

export function NavBar() {
  const location = useLocation();
  const navigate = useNavigate();
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  
  const { bots, selectedBotId, selectBot, hasBots, removeBot, activeBot, refreshAll, pingAll } = useBotStore();
  const { layoutLocked, toggleLayoutLock, isLayoutEditable } = useLayoutStore();
  const { theme, setTheme } = useSettingsStore();

  // Update document title based on active bot
  useEffect(() => {
    if (activeBot) {
      document.title = `Zuoyou UI${activeBot.name ? ` - ${activeBot.name}` : ''} (${activeBot.openTrades?.length || 0})`;
    } else {
      document.title = 'Zuoyou UI';
    }
  }, [activeBot]);

  const handleLogout = async () => {
    if (selectedBotId) {
      removeBot(selectedBotId);
      navigate('/login');
    }
  };

  const handleRefresh = async () => {
    await refreshAll();
  };

  const botList = Object.values(bots);

  return (
    <TooltipProvider>
      <nav className="border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
        <div className="flex h-14 items-center px-4 gap-4">
          {/* Logo */}
          <Link to="/" className="flex items-center gap-2 font-semibold text-lg mr-4">
            <Bot className="h-6 w-6" />
            <span className="hidden sm:inline">Zuoyou UI</span>
          </Link>

          {/* Desktop Navigation */}
          <div className="hidden md:flex items-center gap-1">
            {navItems.map((item) => (
              <Link
                key={item.path}
                to={item.path}
                className={cn(
                  'flex items-center gap-2 px-3 py-2 rounded-md text-sm font-medium transition-colors',
                  location.pathname === item.path
                    ? 'bg-primary/10 text-primary'
                    : 'text-muted-foreground hover:text-foreground hover:bg-accent'
                )}
              >
                <item.icon className="h-4 w-4" />
                {item.label}
              </Link>
            ))}
          </div>

          {/* Spacer */}
          <div className="flex-1" />

          {/* Actions */}
          <div className="flex items-center gap-2">
            {/* Refresh Button */}
            {hasBots && (
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button variant="ghost" size="icon" onClick={handleRefresh}>
                    <RefreshCw className="h-4 w-4" />
                  </Button>
                </TooltipTrigger>
                <TooltipContent>Refresh All</TooltipContent>
              </Tooltip>
            )}

            {/* Layout Lock Toggle */}
            {isLayoutEditable && (
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button variant="ghost" size="icon" onClick={toggleLayoutLock}>
                    {layoutLocked ? <Lock className="h-4 w-4" /> : <Unlock className="h-4 w-4" />}
                  </Button>
                </TooltipTrigger>
                <TooltipContent>{layoutLocked ? 'Unlock Layout' : 'Lock Layout'}</TooltipContent>
              </Tooltip>
            )}

            {/* Bot Selector */}
            {hasBots ? (
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button variant="outline" className="gap-2">
                    <Bot className="h-4 w-4" />
                    <span className="hidden sm:inline max-w-[100px] truncate">
                      {activeBot?.name || 'Select Bot'}
                    </span>
                    <Badge variant={activeBot?.isOnline ? 'success' : 'destructive'} className="h-2 w-2 rounded-full p-0" />
                    <ChevronDown className="h-4 w-4" />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="w-56">
                  {botList.map((bot) => (
                    <DropdownMenuItem
                      key={bot.id}
                      onClick={() => selectBot(bot.id)}
                      className="flex items-center justify-between"
                    >
                      <span className="truncate">{bot.name}</span>
                      <Badge 
                        variant={bot.isOnline ? 'success' : 'destructive'} 
                        className="text-xs"
                      >
                        {bot.isOnline ? 'Online' : 'Offline'}
                      </Badge>
                    </DropdownMenuItem>
                  ))}
                  <DropdownMenuSeparator />
                  <DropdownMenuItem onClick={() => navigate('/login')}>
                    <LogIn className="mr-2 h-4 w-4" />
                    Add Bot
                  </DropdownMenuItem>
                  <DropdownMenuItem onClick={handleLogout} className="text-destructive">
                    <LogOut className="mr-2 h-4 w-4" />
                    Logout
                  </DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            ) : (
              <Button variant="outline" onClick={() => navigate('/login')}>
                <LogIn className="mr-2 h-4 w-4" />
                Login
              </Button>
            )}

            {/* Theme Toggle */}
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon">
                  {theme === 'dark' ? (
                    <span className="h-4 w-4">🌙</span>
                  ) : theme === 'light' ? (
                    <span className="h-4 w-4">☀️</span>
                  ) : (
                    <span className="h-4 w-4">🖥️</span>
                  )}
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem onClick={() => setTheme('light')}>☀️ Light</DropdownMenuItem>
                <DropdownMenuItem onClick={() => setTheme('dark')}>🌙 Dark</DropdownMenuItem>
                <DropdownMenuItem onClick={() => setTheme('system')}>🖥️ System</DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>

            {/* Mobile Menu Button */}
            <Button
              variant="ghost"
              size="icon"
              className="md:hidden"
              onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            >
              {mobileMenuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
            </Button>
          </div>
        </div>

        {/* Mobile Navigation */}
        {mobileMenuOpen && (
          <div className="md:hidden border-t p-4 space-y-2">
            {navItems.map((item) => (
              <Link
                key={item.path}
                to={item.path}
                onClick={() => setMobileMenuOpen(false)}
                className={cn(
                  'flex items-center gap-2 px-3 py-2 rounded-md text-sm font-medium',
                  location.pathname === item.path
                    ? 'bg-primary/10 text-primary'
                    : 'text-muted-foreground hover:text-foreground hover:bg-accent'
                )}
              >
                <item.icon className="h-4 w-4" />
                {item.label}
              </Link>
            ))}
          </div>
        )}
      </nav>
    </TooltipProvider>
  );
}
