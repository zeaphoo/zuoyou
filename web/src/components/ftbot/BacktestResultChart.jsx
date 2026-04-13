import { useState, useEffect } from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { useBotStore } from '@/stores/botStore';
import { CandleChartContainer } from '@/components/charts/CandleChartContainer';
import { PairSummary } from '@/components/ftbot/PairSummary';
import { TradeListNav } from '@/components/ftbot/TradeListNav';
import { TradeList } from '@/components/ftbot/TradeList';

export function BacktestResultChart({
  timeframe,
  strategy,
  freqaiModel,
  timerange,
  backtestResult,
  botId,
}) {
  const { bots, selectedBotId, getPairHistory, setSelectedPair } = useBotStore();
  const resolvedBotId = botId ?? selectedBotId;
  const bot = bots[resolvedBotId];

  const [showLeft, setShowLeft] = useState(true);
  const [showRight, setShowRight] = useState(true);
  const [sliderPosition, setSliderPosition] = useState(undefined);

  const selectedPair = bot?.selectedPair ?? '';

  // Set first pair on mount if none selected
  useEffect(() => {
    if (!selectedPair && backtestResult?.pairlist?.length > 0) {
      setSelectedPair?.(resolvedBotId, backtestResult.pairlist[0]);
    }
  }, [backtestResult?.pairlist, resolvedBotId]);

  function navigateChartToTrade(trade) {
    setSliderPosition({
      startValue: trade.open_timestamp,
      endValue: trade.close_timestamp,
    });
  }

  function refreshOHLCV(pair, columns) {
    getPairHistory(resolvedBotId, {
      pair,
      timeframe,
      timerange,
      strategy,
      freqaimodel: freqaiModel,
      columns,
      margin_mode: backtestResult?.margin_mode,
      trading_mode: backtestResult?.trading_mode,
    });
  }

  const pairTrades = (backtestResult?.trades ?? []).filter(
    (t) => t.pair === selectedPair,
  );

  return (
    <div className="flex flex-col h-full">
      {/* Toolbar */}
      <div className="flex items-center justify-between px-2 py-1 border-b border-border/40 text-xs text-muted-foreground shrink-0">
        <Button size="icon" variant="outline" className="h-7 w-7" onClick={() => setShowLeft((v) => !v)} title="Toggle pair navigation">
          {showLeft ? <ChevronLeft className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
        </Button>
        <span className="flex-1 text-center">
          Graph shows latest values for selected strategy.
          {timerange && <> &nbsp;Timerange: <b>{timerange}</b></>}
          {strategy && <> — <b>{strategy}</b></>}
        </span>
        <Button size="icon" variant="outline" className="h-7 w-7" onClick={() => setShowRight((v) => !v)} title="Toggle trade navigation">
          {showRight ? <ChevronRight className="h-4 w-4" /> : <ChevronLeft className="h-4 w-4" />}
        </Button>
      </div>

      {/* Main chart row */}
      <div className="flex flex-1 min-h-0 overflow-hidden">
        {/* Left: Pair summary */}
        {showLeft && (
          <div className="w-44 shrink-0 overflow-y-auto border-r border-border/40">
            <PairSummary
              pairlist={backtestResult?.pairlist ?? []}
              trades={backtestResult?.trades ?? []}
              startingBalance={backtestResult?.starting_balance}
              sortMethod="profit"
              backtestMode={true}
              botId={resolvedBotId}
            />
          </div>
        )}

        {/* Center: K-line chart */}
        <div className="flex-1 min-w-0 h-full">
          <CandleChartContainer
            botId={resolvedBotId}
            availablePairs={backtestResult?.pairlist ?? []}
            timeframe={timeframe}
            historicView={true}
            strategy={strategy}
            trades={backtestResult?.trades ?? []}
            sliderPosition={sliderPosition}
          />
        </div>

        {/* Right: Trade nav */}
        {showRight && (
          <div className="w-56 shrink-0 overflow-y-auto border-l border-border/40">
            <TradeListNav
              trades={pairTrades}
              onTradeSelect={navigateChartToTrade}
            />
          </div>
        )}
      </div>

      {/* Bottom: full trade table */}
      <div className="border-t border-border/40 shrink-0 max-h-64 overflow-auto">
        <TradeList
          trades={backtestResult?.trades ?? []}
          showFilter={true}
          botId={resolvedBotId}
        />
      </div>
    </div>
  );
}
