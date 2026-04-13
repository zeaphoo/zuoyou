import { useMemo, useState } from 'react';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Card, CardContent } from '@/components/ui/card';
import { useBotStore } from '@/stores/botStore';
import { useChartConfigStore } from '@/stores/chartConfigStore';
import { CandleChartContainer } from '@/components/charts/CandleChartContainer';
import { CumProfitChart } from '@/components/dashboard/CumProfitChart';
import { DailyChart } from '@/components/dashboard/DailyChart';
import { StrategySelect } from '@/components/ftbot/StrategySelect';
import { TimeframeSelect } from '@/components/ftbot/TimeframeSelect';
import { TimeRangeSelect } from '@/components/ftbot/TimeRangeSelect';
import { ExchangeSelect } from '@/components/ftbot/ExchangeSelect';
import { BaseCheckbox } from '@/components/general/BaseCheckbox';

export function ChartsView() {
  const { bots, selectedBotId } = useBotStore();
  const bot = bots[selectedBotId];
  const botState = bot?.botState;
  const isWebserverMode = botState?.runmode === 'webserver';

  const {
    strategy, setStrategy,
    selectedTimeframe, setSelectedTimeframe,
    timerange, setTimerange,
    useLiveData, setUseLiveData,
  } = useChartConfigStore();

  const [customExchange, setCustomExchange] = useState(false);
  const [exchangeSelection, setExchangeSelection] = useState(null);

  const [settingsOpen, setSettingsOpen] = useState(true);

  const finalTimeframe = isWebserverMode
    ? (selectedTimeframe || botState?.timeframe || '')
    : (botState?.timeframe ?? '5m');

  const finalStrategy = isWebserverMode ? strategy : (botState?.strategy ?? '');

  const availablePairs = useMemo(() => {
    const pairs = new Set();
    if (isWebserverMode) {
      (bot?.pairlist ?? []).forEach((p) => pairs.add(p));
    } else {
      (bot?.openTrades ?? []).forEach((t) => pairs.add(t.pair));
      (bot?.whitelist ?? []).forEach((p) => pairs.add(p));
    }
    return [...pairs].sort();
  }, [bot?.openTrades, bot?.whitelist, bot?.pairlist, isWebserverMode]);

  function handleRefreshData(pair, columns) {
    if (!selectedBotId) return;
    if (isWebserverMode && finalTimeframe) {
      const payload = {
        pair,
        timeframe: finalTimeframe,
        timerange,
        strategy: finalStrategy,
        columns,
        live_mode: useLiveData,
      };
      if (customExchange && exchangeSelection?.exchange) {
        payload.exchange = exchangeSelection.exchange;
        payload.trading_mode = exchangeSelection.trade_mode?.trading_mode;
        payload.margin_mode = exchangeSelection.trade_mode?.margin_mode;
      }
      useBotStore.getState().fetchPairHistory?.(selectedBotId, payload);
    } else {
      useBotStore.getState().fetchPairCandles?.(selectedBotId, { pair, timeframe: finalTimeframe, columns });
    }
  }

  return (
    <div className="flex flex-col h-[calc(100vh-6rem)] gap-2">
      {/* Webserver-mode settings panel */}
      {isWebserverMode && (
        <div className="md:mx-3 mt-1 shrink-0">
          <Card>
            <CardContent className="pt-3 pb-2 px-3">
              <button
                className="text-xs font-semibold text-muted-foreground mb-2 flex items-center gap-1"
                onClick={() => setSettingsOpen((v) => !v)}
              >
                Settings {settingsOpen ? '▲' : '▼'}
              </button>
              {settingsOpen && (
                <div className="space-y-2">
                  <div className="flex items-center gap-2">
                    <BaseCheckbox
                      checked={customExchange}
                      onCheckedChange={setCustomExchange}
                      hint={!customExchange ? `Current: ${botState?.exchange ?? ''} ${botState?.trading_mode ?? ''}` : undefined}
                    >
                      Custom Exchange
                    </BaseCheckbox>
                  </div>
                  {customExchange && (
                    <ExchangeSelect
                      botId={selectedBotId}
                      value={exchangeSelection}
                      onChange={setExchangeSelection}
                    />
                  )}
                  <div className="grid grid-cols-2 md:grid-cols-4 gap-2">
                    <div>
                      <p className="text-xs text-muted-foreground mb-1">Strategy</p>
                      <StrategySelect botId={selectedBotId} value={strategy} onChange={setStrategy} />
                    </div>
                    <div>
                      <p className="text-xs text-muted-foreground mb-1">Timeframe</p>
                      <TimeframeSelect botId={selectedBotId} value={selectedTimeframe} onChange={setSelectedTimeframe} />
                    </div>
                    <div className="col-span-2">
                      <p className="text-xs text-muted-foreground mb-1">Time Range</p>
                      <TimeRangeSelect value={timerange} onChange={setTimerange} />
                    </div>
                  </div>
                  <BaseCheckbox
                    checked={useLiveData}
                    onCheckedChange={setUseLiveData}
                    hint="Use live data from the exchange. Only use if you don't have data downloaded locally."
                  >
                    Use Live Data
                  </BaseCheckbox>
                </div>
              )}
            </CardContent>
          </Card>
        </div>
      )}

      <Tabs defaultValue="candles" className="flex flex-col flex-1 min-h-0">
        <TabsList className="shrink-0 mx-3">
          <TabsTrigger value="candles">Candle Chart</TabsTrigger>
          <TabsTrigger value="profit">Profit</TabsTrigger>
          <TabsTrigger value="daily">Daily</TabsTrigger>
        </TabsList>

        <TabsContent value="candles" className="flex-1 min-h-0 mt-0 mx-3">
          <CandleChartContainer
            availablePairs={availablePairs}
            timeframe={finalTimeframe}
            strategy={finalStrategy}
            timerange={isWebserverMode ? timerange : undefined}
            historicView={isWebserverMode}
            trades={bot?.openTrades ?? []}
            onRefreshData={handleRefreshData}
          />
        </TabsContent>

        <TabsContent value="profit" className="mt-2 overflow-auto mx-3">
          <CumProfitChart
            trades={[...(bot?.openTrades ?? []), ...(bot?.closedTrades ?? [])]}
            stakeCurrency={bot?.botState?.stake_currency ?? 'USDT'}
          />
        </TabsContent>

        <TabsContent value="daily" className="mt-2 overflow-auto mx-3">
          <DailyChart
            dailyStats={bot?.dailyStats ?? []}
            stakeCurrency={bot?.botState?.stake_currency ?? 'USDT'}
          />
        </TabsContent>
      </Tabs>
    </div>
  );
}
