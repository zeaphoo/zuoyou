import { useState, useEffect, useRef } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ScrollArea } from '@/components/ui/scroll-area';
import { ChevronRight, ChevronLeft } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { BacktestHistoryLoad } from '@/components/ftbot/BacktestHistoryLoad';
import { BacktestResultAnalysis } from '@/components/ftbot/BacktestResultAnalysis';
import { BacktestResultComparison } from '@/components/ftbot/BacktestResultComparison';
import { BacktestGraphs } from '@/components/ftbot/BacktestGraphs';
import { BacktestResultSelect } from '@/components/ftbot/BacktestResultSelect';
import { BacktestResultChart } from '@/components/ftbot/BacktestResultChart';
import { BacktestRun } from '@/components/ftbot/BacktestRun';

function fmt(n, d = 2) {
  if (n == null) return '—';
  return Number(n).toFixed(d);
}
function fmtPct(r) {
  if (r == null) return '—';
  return `${(r * 100).toFixed(2)}%`;
}

function MetricRow({ label, children, className }) {
  return (
    <div className={cn('flex justify-between py-0.5 text-sm border-b border-border/30', className)}>
      <span className="text-muted-foreground">{label}</span>
      <span className="font-medium text-right">{children}</span>
    </div>
  );
}

function BacktestSummary({ result, stakeCurrency }) {
  if (!result) return null;
  const r = result;
  return (
    <div className="space-y-1 p-2">
      <MetricRow label="Strategy">{r.strategy_name}</MetricRow>
      <MetricRow label="Start">{r.backtest_start}</MetricRow>
      <MetricRow label="End">{r.backtest_end}</MetricRow>
      <MetricRow label="Total Trades">{r.total_trades}</MetricRow>
      <MetricRow label="Trades per day">{fmt(r.trades_per_day)}</MetricRow>
      <MetricRow label="Best Day">{fmtPct(r.best_day)}</MetricRow>
      <MetricRow label="Worst Day">{fmtPct(r.worst_day)}</MetricRow>
      <MetricRow label="Win Rate">{fmtPct(r.wins / (r.total_trades || 1))}</MetricRow>
      <MetricRow label="Draws">{r.draws}</MetricRow>
      <MetricRow label="Losses">{r.losses}</MetricRow>
      <MetricRow
        label="Profit %"
        className={r.profit_all_coin >= 0 ? 'text-green-500' : 'text-red-500'}
      >
        <span className={r.profit_mean >= 0 ? 'text-green-500' : 'text-red-500'}>
          {fmtPct(r.profit_all_ratio)} ({fmt(r.profit_all_coin, 4)} {stakeCurrency})
        </span>
      </MetricRow>
      <MetricRow label="Max Drawdown">{fmtPct(r.max_drawdown)}</MetricRow>
      <MetricRow label="Avg Profit">{fmtPct(r.profit_mean)}</MetricRow>
      <MetricRow label="Avg Duration">{r.holding_avg}</MetricRow>
      <MetricRow label="Best Pair">{r.best_pair?.key}</MetricRow>
      <MetricRow label="Worst Pair">{r.worst_pair?.key}</MetricRow>
      {r.profit_factor != null && (
        <MetricRow label="Profit Factor">{fmt(r.profit_factor)}</MetricRow>
      )}
      {r.max_consecutive_wins != null && (
        <MetricRow label="Max Consec. Wins">{r.max_consecutive_wins}</MetricRow>
      )}
      {r.max_consecutive_losses != null && (
        <MetricRow label="Max Consec. Losses">{r.max_consecutive_losses}</MetricRow>
      )}
    </div>
  );
}

function PairResult({ pair, detail }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="border-b border-border/30">
      <button
        className="w-full flex items-center gap-2 py-1 px-2 hover:bg-accent/40 text-xs"
        onClick={() => setOpen(!open)}
      >
        {open ? <ChevronDown className="h-3 w-3" /> : <ChevronRight className="h-3 w-3" />}
        <span className="font-medium flex-1 text-left">{pair}</span>
        <span className={cn('mr-2', detail.profit_ratio >= 0 ? 'text-green-500' : 'text-red-500')}>
          {fmtPct(detail.profit_ratio)}
        </span>
        <span className="text-muted-foreground">{detail.trades}t</span>
      </button>
      {open && (
        <div className="px-6 pb-1 space-y-0.5 text-xs">
          <div className="flex justify-between">
            <span className="text-muted-foreground">Wins/Draws/Losses</span>
            <span>{detail.wins}/{detail.draws}/{detail.losses}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Avg Profit</span>
            <span>{fmtPct(detail.profit_mean)}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Best</span>
            <span className="text-green-500">{fmtPct(detail.profit_max)}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Worst</span>
            <span className="text-red-500">{fmtPct(detail.profit_min)}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-muted-foreground">Avg Duration</span>
            <span>{detail.holding_avg}</span>
          </div>
        </div>
      )}
    </div>
  );
}

export function BacktestingView() {
  const { bots, selectedBotId, startBacktest, pollBacktest, cancelBacktest, fetchStrategies } =
    useBotStore();
  const bot = bots[selectedBotId];

  const pollRef = useRef(null);

  const [mainTab, setMainTab] = useState('run');
  const [showLeftBar, setShowLeftBar] = useState(false);
  const backtestRunning = bot?.backtestRunning || false;
  const backtestProgress = bot?.backtestProgress || 0;
  const backtestStep = bot?.backtestStep || '';
  const backtestResult = bot?.backtestResult;

  const stakeCurrency = bot?.botState?.stake_currency || 'USDT';

  // Selected backtest result from history
  const backtestHistory = bot?.backtestHistory ?? {};
  const selectedBtKey = bot?.selectedBacktestResultKey ?? '';
  const selectedBtResult = selectedBtKey ? backtestHistory[selectedBtKey]?.results ?? {} : null;
  const selectedBtTimeframe = selectedBtResult?.timeframe ?? '';
  const selectedBtStrategy = selectedBtResult?.strategy_name ?? '';
  const selectedBtTimerange = selectedBtResult?.timerange ?? '';

  // Poll while running
  useEffect(() => {
    if (backtestRunning && selectedBotId) {
      pollRef.current = setInterval(() => pollBacktest(selectedBotId), 2000);
    } else {
      clearInterval(pollRef.current);
    }
    return () => clearInterval(pollRef.current);
  }, [backtestRunning, selectedBotId]);

  // Flatten all strategy results
  const stratResults = backtestResult
    ? Object.entries(backtestResult).filter(([k]) => k !== 'metadata')
    : [];

  // Flatten all loaded history results too
  const historyResults = Object.entries(bot?.backtestHistory || {});

  const hasBacktestResult = historyResults.length > 0 || !!backtestResult;
  const hasMultiResult = historyResults.length > 1;

  if (!bot) {
    return (
      <div className="flex items-center justify-center h-40 text-muted-foreground">
        No bot selected
      </div>
    );
  }

  return (
    <div className="flex flex-row h-[calc(100vh-60px)] relative">
      {/* Left sidebar: result selector (hidden in visualize mode) */}
      {mainTab !== 'visualize' && (
        <div className={cn(
          'flex flex-col shrink-0 border-r border-border transition-all duration-200 overflow-hidden',
          showLeftBar ? 'w-72' : 'w-10',
        )}>
          <Button
            size="icon" variant="ghost" className="h-8 w-8 m-1 shrink-0"
            onClick={() => setShowLeftBar((v) => !v)}
          >
            {showLeftBar ? <ChevronLeft className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
          </Button>
          {showLeftBar && (
            <div className="overflow-y-auto flex-1 px-1 pb-2">
              <BacktestResultSelect
                backtestHistory={backtestHistory}
                selectedBacktestResultKey={selectedBtKey}
                canUseModify={false}
                onSelectionChange={(key) => useBotStore.getState().setBacktestResultKey?.(selectedBotId, key)}
                onRemoveResult={(key) => useBotStore.getState().removeBacktestResultFromMemory?.(selectedBotId, key)}
              />
            </div>
          )}
        </div>
      )}

      {/* Main content */}
      <div className="flex flex-col flex-1 min-w-0 overflow-hidden">
        <div className="flex items-center justify-between px-3 pt-2 pb-1 shrink-0">
          <h2 className="text-2xl font-bold">Backtesting</h2>
          {backtestRunning && (
            <span className="text-xs text-muted-foreground">
              {backtestStep} {(backtestProgress * 100).toFixed(0)}%
            </span>
          )}
        </div>

        <Tabs value={mainTab} onValueChange={setMainTab} className="flex flex-col flex-1 min-h-0">
          <TabsList className="mx-3 shrink-0 flex-wrap h-auto">
            <TabsTrigger value="history">Load Results</TabsTrigger>
            <TabsTrigger value="run">Run Backtest</TabsTrigger>
            <TabsTrigger value="analysis" disabled={!hasBacktestResult}>Analyze Result</TabsTrigger>
            {hasMultiResult && <TabsTrigger value="compare">Compare Results</TabsTrigger>}
            <TabsTrigger value="graphs" disabled={!hasBacktestResult}>Visualize Summary</TabsTrigger>
            <TabsTrigger value="visualize" disabled={!hasBacktestResult}>Visualize Result</TabsTrigger>
          </TabsList>

          <div className="flex-1 min-h-0 overflow-auto px-3 pb-3 pt-2">
            <TabsContent value="history" className="mt-0">
              <Card><CardContent className="pt-4"><BacktestHistoryLoad botId={selectedBotId} /></CardContent></Card>
            </TabsContent>

            <TabsContent value="analysis" className="mt-0 space-y-3">
              {selectedBtResult && (
                <BacktestResultAnalysis backtestResult={selectedBtResult} stakeCurrency={stakeCurrency} />
              )}
              {backtestResult && stratResults.map(([strat, result]) => (
                <BacktestResultAnalysis key={strat} backtestResult={result} stakeCurrency={stakeCurrency} />
              ))}
            </TabsContent>

            <TabsContent value="compare" className="mt-0">
              {hasMultiResult && (() => {
                const flatResults = {};
                historyResults.forEach(([runId, histData]) => {
                  const entries = Object.entries(histData?.results || histData || {}).filter(([k]) => k !== 'metadata');
                  entries.forEach(([strat, result]) => { flatResults[`${runId}_${strat}`] = result; });
                });
                return <Card><CardContent className="pt-4"><BacktestResultComparison backtestResults={flatResults} /></CardContent></Card>;
              })()}
            </TabsContent>

            <TabsContent value="graphs" className="mt-0">
              {(() => {
                const allTrades = [
                  ...(selectedBtResult ? (selectedBtResult.trades || []) : []),
                  ...stratResults.flatMap(([, r]) => r.trades || []),
                ];
                return allTrades.length > 0
                  ? <Card><CardContent className="pt-4"><BacktestGraphs trades={allTrades} /></CardContent></Card>
                  : <p className="text-muted-foreground text-sm">No trades to visualize.</p>;
              })()}
            </TabsContent>

            <TabsContent value="visualize" className="mt-0 h-[calc(100vh-160px)]">
              {selectedBtResult ? (
                <BacktestResultChart
                  botId={selectedBotId}
                  timeframe={selectedBtTimeframe}
                  strategy={selectedBtStrategy}
                  timerange={selectedBtTimerange}
                  backtestResult={selectedBtResult}
                />
              ) : backtestResult && stratResults[0] ? (
                <BacktestResultChart
                  botId={selectedBotId}
                  timeframe={stratResults[0][1]?.timeframe ?? ''}
                  strategy={stratResults[0][0]}
                  timerange={stratResults[0][1]?.timerange ?? ''}
                  backtestResult={stratResults[0][1]}
                />
              ) : (
                <p className="text-muted-foreground text-sm">No backtest result selected.</p>
              )}
            </TabsContent>

            <TabsContent value="run" className="mt-0">
            <div className="grid grid-cols-1 lg:grid-cols-4 gap-4">
        {/* Config panel */}
        <Card className="lg:col-span-1">
          <CardHeader className="py-3">
            <CardTitle className="text-base">Configuration</CardTitle>
          </CardHeader>
          <CardContent className="space-y-3 pb-4">
            <BacktestRun botId={selectedBotId} />
          </CardContent>
        </Card>

        {/* Results panel */}
        <div className="lg:col-span-3">
          {!backtestResult && !backtestRunning && (
            <Card className="flex items-center justify-center h-48">
              <p className="text-muted-foreground text-sm">
                Configure and start a backtest to see results.
              </p>
            </Card>
          )}

          {backtestRunning && !backtestResult && (
            <Card className="flex items-center justify-center h-48 gap-3">
              <RefreshCw className="h-5 w-5 animate-spin text-muted-foreground" />
              <p className="text-muted-foreground text-sm">
                Backtesting in progress… {(backtestProgress * 100).toFixed(0)}%
              </p>
            </Card>
          )}

          {backtestResult && stratResults.length > 0 && (
            <Tabs defaultValue={stratResults[0]?.[0]} className="space-y-3">
              {stratResults.length > 1 && (
                <TabsList>
                  {stratResults.map(([strat]) => (
                    <TabsTrigger key={strat} value={strat}>
                      {strat}
                    </TabsTrigger>
                  ))}
                </TabsList>
              )}

              {stratResults.map(([strat, result]) => (
                <TabsContent key={strat} value={strat} className="space-y-3">
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    {/* Summary */}
                    <Card>
                      <CardHeader className="py-2 px-3">
                        <CardTitle className="text-sm">Summary</CardTitle>
                      </CardHeader>
                      <CardContent className="px-3 pb-3">
                        <ScrollArea className="h-64">
                          <BacktestSummary result={result} stakeCurrency={stakeCurrency} />
                        </ScrollArea>
                      </CardContent>
                    </Card>

                    {/* Pair breakdown */}
                    <Card>
                      <CardHeader className="py-2 px-3">
                        <CardTitle className="text-sm">
                          Per-pair Results ({Object.keys(result?.results_per_pair || {}).length})
                        </CardTitle>
                      </CardHeader>
                      <CardContent className="p-0">
                        <ScrollArea className="h-72">
                          {Object.entries(result?.results_per_pair || {}).map(([pair, detail]) => (
                            <PairResult key={pair} pair={pair} detail={detail} />
                          ))}
                          {!result?.results_per_pair && (
                            <p className="text-xs text-muted-foreground text-center py-4">No pair data</p>
                          )}
                        </ScrollArea>
                      </CardContent>
                    </Card>
                  </div>

                  {/* Trade list */}
                  {result?.trades?.length > 0 && (
                    <Card>
                      <CardHeader className="py-2 px-3">
                        <CardTitle className="text-sm">
                          Trades ({result.trades.length})
                        </CardTitle>
                      </CardHeader>
                      <CardContent className="p-0">
                        <ScrollArea className="h-64">
                          <table className="w-full text-xs">
                            <thead>
                              <tr className="border-b text-muted-foreground">
                                <th className="text-left px-2 py-1">Pair</th>
                                <th className="text-left px-2 py-1">Entry</th>
                                <th className="text-right px-2 py-1">Open Rate</th>
                                <th className="text-right px-2 py-1">Close Rate</th>
                                <th className="text-right px-2 py-1">Profit %</th>
                                <th className="text-left px-2 py-1">Exit Reason</th>
                                <th className="text-right px-2 py-1">Duration</th>
                              </tr>
                            </thead>
                            <tbody>
                              {result.trades.map((t, i) => (
                                <tr key={i} className="border-b border-border/30 hover:bg-accent/40">
                                  <td className="px-2 py-0.5 font-medium">{t.pair}</td>
                                  <td className="px-2 py-0.5 text-muted-foreground">
                                    {t.open_date?.substring(0, 10)}
                                  </td>
                                  <td className="px-2 py-0.5 text-right">{fmt(t.open_rate, 6)}</td>
                                  <td className="px-2 py-0.5 text-right">{fmt(t.close_rate, 6)}</td>
                                  <td className={cn(
                                    'px-2 py-0.5 text-right font-medium',
                                    t.profit_ratio >= 0 ? 'text-green-500' : 'text-red-500'
                                  )}>
                                    {fmtPct(t.profit_ratio)}
                                  </td>
                                  <td className="px-2 py-0.5 text-muted-foreground">{t.exit_reason}</td>
                                  <td className="px-2 py-0.5 text-right">{t.trade_duration_s != null ? `${Math.round(t.trade_duration_s / 60)}m` : '—'}</td>
                                </tr>
                              ))}
                            </tbody>
                          </table>
                        </ScrollArea>
                      </CardContent>
                    </Card>
                  )}
                </TabsContent>
              ))}
            </Tabs>
          )}
        </div>
      </div>
            </TabsContent>
          </div>
        </Tabs>
      </div>
    </div>
  );
}
