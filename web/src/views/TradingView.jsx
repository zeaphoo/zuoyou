import { useEffect, useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { RefreshCw } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { BotControls } from '@/components/ftbot/BotControls';
import { TradeList } from '@/components/ftbot/TradeList';
import { TradeDetail } from '@/components/ftbot/TradeDetail';
import { BotStatus } from '@/components/ftbot/BotStatus';
import { BotBalance } from '@/components/ftbot/BotBalance';
import { BotPerformance } from '@/components/ftbot/BotPerformance';
import { PairListLive } from '@/components/ftbot/PairListLive';
import { PairLockList } from '@/components/ftbot/PairLockList';
import { PairSummary } from '@/components/ftbot/PairSummary';
import { BotProfit } from '@/components/ftbot/BotProfit';
import { PeriodBreakdown } from '@/components/ftbot/PeriodBreakdown';
import { CandleChartContainer } from '@/components/charts/CandleChartContainer';

export function TradingView() {
  const {
    bots, selectedBotId, refreshBot, setDetailTrade,
    fetchOpenTrades, fetchClosedTrades,
  } = useBotStore();
  const bot = bots[selectedBotId];
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [selectedTrade, setSelectedTrade] = useState(null);

  // Load data on mount / bot change
  useEffect(() => {
    if (!selectedBotId) return;
    fetchOpenTrades(selectedBotId);
    fetchClosedTrades(selectedBotId);
  }, [selectedBotId]);

  const handleRefresh = async () => {
    if (!selectedBotId) return;
    setIsRefreshing(true);
    await refreshBot(selectedBotId);
    setIsRefreshing(false);
  };

  const handleTradeClick = (trade) => {
    const next = selectedTrade?.trade_id === trade.trade_id ? null : trade;
    setSelectedTrade(next);
    setDetailTrade(selectedBotId, next);
  };

  const openTrades = bot?.openTrades || [];
  const closedTrades = bot?.closedTrades || [];
  const botState = bot?.botState;
  const stakeCurrency = botState?.stake_currency || '';
  const profit = bot?.profit;

  // Summary stats
  const stats = [
    {
      label: 'Balance',
      value: bot?.balance?.total != null
        ? `${Number(bot.balance.total).toFixed(2)} ${bot.balance?.stake || stakeCurrency}`
        : '—',
    },
    {
      label: 'Total Profit',
      value: profit?.profit_all_coin != null
        ? `${Number(profit.profit_all_coin).toFixed(4)} ${stakeCurrency}`
        : '—',
      color: profit?.profit_all_coin >= 0 ? 'text-green-500' : 'text-red-500',
    },
    {
      label: 'Win Rate',
      value: profit?.winning_trades != null && profit?.trade_count
        ? `${((profit.winning_trades / profit.trade_count) * 100).toFixed(1)}%`
        : '—',
    },
    {
      label: 'Open Trades',
      value: openTrades.length,
    },
  ];

  if (!bot) {
    return (
      <div className="flex items-center justify-center h-40 text-muted-foreground">
        No bot selected
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* Header */}
      <div className="flex items-center justify-between flex-wrap gap-2">
        <div>
          <h1 className="text-xl font-bold">Trading</h1>
          <p className="text-sm text-muted-foreground">
            {bot.name}
            {botState?.state && (
              <span className={cn('ml-2 font-medium', botState.state === 'running' ? 'text-green-500' : 'text-yellow-500')}>
                [{botState.state}]
              </span>
            )}
          </p>
        </div>
        <div className="flex items-center gap-2">
          <BotControls botId={selectedBotId} />
          <Button variant="outline" size="icon" onClick={handleRefresh} disabled={isRefreshing}>
            <RefreshCw className={cn('h-4 w-4', isRefreshing && 'animate-spin')} />
          </Button>
        </div>
      </div>

      {/* Stats row */}
      <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
        {stats.map((s) => (
          <Card key={s.label} className="py-2 px-3">
            <p className="text-xs text-muted-foreground">{s.label}</p>
            <p className={cn('text-lg font-bold', s.color)}>{s.value}</p>
          </Card>
        ))}
      </div>

      {/* Main content: trades + multi-pane side panel */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-3">
        {/* Left: Open & Closed trades */}
        <div className="xl:col-span-2 space-y-3">
          <Tabs defaultValue="open">
            <TabsList>
              <TabsTrigger value="open">
                Open Trades
                <Badge variant="secondary" className="ml-1.5">{openTrades.length}</Badge>
              </TabsTrigger>
              <TabsTrigger value="closed">
                Closed Trades
                <Badge variant="secondary" className="ml-1.5">{closedTrades.length}</Badge>
              </TabsTrigger>
            </TabsList>

            <TabsContent value="open">
              <Card>
                <CardContent className="p-0 h-72">
                  <TradeList
                    trades={openTrades}
                    activeTrades
                    botId={selectedBotId}
                    selectedTradeId={selectedTrade?.trade_id}
                    onTradeClick={handleTradeClick}
                    emptyText="No open trades."
                  />
                </CardContent>
              </Card>
            </TabsContent>

            <TabsContent value="closed">
              <Card>
                <CardContent className="p-0 h-72">
                  <TradeList
                    trades={closedTrades}
                    activeTrades={false}
                    botId={selectedBotId}
                    showFilter
                    selectedTradeId={selectedTrade?.trade_id}
                    onTradeClick={handleTradeClick}
                    emptyText="No closed trades."
                  />
                </CardContent>
              </Card>
            </TabsContent>
          </Tabs>

          {/* Trade Detail */}
          {selectedTrade && (
            <Card>
              <CardHeader className="py-2 px-3">
                <CardTitle className="text-sm flex items-center justify-between">
                  Trade Detail — #{selectedTrade.trade_id} {selectedTrade.pair}
                  <Button
                    variant="ghost"
                    size="sm"
                    className="h-6 text-xs"
                    onClick={() => { setSelectedTrade(null); setDetailTrade(selectedBotId, null); }}
                  >
                    ✕
                  </Button>
                </CardTitle>
              </CardHeader>
              <CardContent className="py-1 px-3 max-h-72 overflow-auto">
                <TradeDetail trade={selectedTrade} stakeCurrency={stakeCurrency} />
              </CardContent>
            </Card>
          )}
        </div>

        {/* Right: Multi-pane info panel */}
        <Card className="xl:col-span-1">
          <CardContent className="p-0">
            <Tabs defaultValue="pairsummary">
              <TabsList className="w-full grid grid-cols-9 h-8 text-xs">
                <TabsTrigger value="pairsummary" className="text-xs px-1">Pairs</TabsTrigger>
                <TabsTrigger value="general" className="text-xs px-1">Bot</TabsTrigger>
                <TabsTrigger value="profit" className="text-xs px-1">Profit</TabsTrigger>
                <TabsTrigger value="perf" className="text-xs px-1">Perf</TabsTrigger>
                <TabsTrigger value="balance" className="text-xs px-1">Balance</TabsTrigger>
                <TabsTrigger value="period" className="text-xs px-1">Period</TabsTrigger>
                <TabsTrigger value="pairslist" className="text-xs px-1">WL/BL</TabsTrigger>
                <TabsTrigger value="locks" className="text-xs px-1">Locks</TabsTrigger>
                <TabsTrigger value="chart" className="text-xs px-1">Chart</TabsTrigger>
              </TabsList>
              <div className="h-80 overflow-auto">
                <TabsContent value="pairsummary" className="mt-0 h-full p-1">
                  <PairSummary
                    pairlist={bot?.botState?.whitelist || []}
                    trades={openTrades}
                    currentLocks={bot?.currentLocks?.locks || []}
                    selectedPair={bot?.selectedPair || ''}
                    onSelectPair={(pair) => {}}
                  />
                </TabsContent>
                <TabsContent value="general" className="mt-0">
                  <BotStatus botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="profit" className="mt-0 p-2">
                  <BotProfit
                    profitAll={bot?.profit}
                    stakeCurrency={stakeCurrency}
                    stakeCurrencyDecimals={botState?.stake_currency_decimals ?? 8}
                  />
                </TabsContent>
                <TabsContent value="perf" className="mt-0 h-full">
                  <BotPerformance botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="balance" className="mt-0 h-full">
                  <BotBalance botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="period" className="mt-0 h-full">
                  <PeriodBreakdown botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="pairslist" className="mt-0">
                  <PairListLive botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="locks" className="mt-0">
                  <PairLockList botId={selectedBotId} />
                </TabsContent>
                <TabsContent value="chart" className="mt-0 h-80">
                  <CandleChartContainer
                    botId={selectedBotId}
                    availablePairs={bot?.whitelist ?? []}
                    timeframe={botState?.timeframe ?? '5m'}
                    trades={[...openTrades, ...(bot?.closedTrades ?? [])]}
                  />
                </TabsContent>
              </div>
            </Tabs>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
