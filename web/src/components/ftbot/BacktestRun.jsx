import { useState } from 'react';
import { Play, Square, RefreshCw, RotateCcw } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { useBtStore } from '@/stores/btStore';
import { StrategySelect } from './StrategySelect';
import { TimeframeSelect } from './TimeframeSelect';
import { TimeRangeSelect } from './TimeRangeSelect';
import { InfoBox } from '@/components/general/InfoBox';

export function BacktestRun({ botId }) {
  const {
    bots, selectedBotId,
    startBacktest, pollBacktest, cancelBacktest,
    fetchStrategies,
  } = useBotStore();
  const resolvedBotId = botId ?? selectedBotId;
  const bot = bots[resolvedBotId];

  const {
    strategy, setStrategy,
    selectedTimeframe, setSelectedTimeframe,
    selectedDetailTimeframe, setSelectedDetailTimeframe,
    timerange, setTimerange,
    maxOpenTrades, setMaxOpenTrades,
    stakeAmount, setStakeAmount,
    startingCapital, setStartingCapital,
    allowCache, setAllowCache,
    enableProtections, setEnableProtections,
    stakeAmountUnlimited, setStakeAmountUnlimited,
    freqAI, setFreqAI,
  } = useBtStore();

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const backtestRunning = bot?.backtestRunning ?? false;
  const backtestProgress = bot?.backtestProgress ?? 0;
  const backtestStep = bot?.backtestStep ?? '';
  const canRun = !!strategy && !backtestRunning;

  async function clickBacktest() {
    if (!strategy) { setError('Please select a strategy.'); return; }
    setError('');
    setLoading(true);
    try {
      const payload = { strategy, timerange, enable_protections: enableProtections };
      if (maxOpenTrades) payload.max_open_trades = Number(maxOpenTrades);
      if (stakeAmountUnlimited) payload.stake_amount = 'unlimited';
      else if (stakeAmount) payload.stake_amount = String(stakeAmount);
      if (startingCapital) payload.dry_run_wallet = Number(startingCapital);
      if (selectedTimeframe) payload.timeframe = selectedTimeframe;
      if (selectedDetailTimeframe) payload.timeframe_detail = selectedDetailTimeframe;
      if (!allowCache) payload.backtest_cache = 'none';
      if (freqAI.enabled) {
        payload.freqaimodel = freqAI.model;
        if (freqAI.identifier) payload.freqai = { identifier: freqAI.identifier };
      }
      await startBacktest(resolvedBotId, payload);
    } catch (e) {
      setError(e?.response?.data?.error || e?.message || 'Failed to start');
    } finally {
      setLoading(false);
    }
  }

  const fieldRow = 'grid grid-cols-2 items-center gap-x-3 gap-y-1';
  const labelCls = 'text-right text-sm';

  return (
    <div className="space-y-3">
      {/* Strategy */}
      <div>
        <Label className="text-sm mb-1 block">Strategy</Label>
        <StrategySelect botId={resolvedBotId} value={strategy} onChange={setStrategy} />
      </div>

      {/* Parameters grid */}
      <div className={cn('border border-border rounded p-3 gap-2', fieldRow)}>
        <h3 className="col-span-2 text-center font-bold text-base mb-1">Backtesting parameters</h3>

        <Label className={labelCls}>Timeframe</Label>
        <TimeframeSelect botId={resolvedBotId} value={selectedTimeframe} onChange={setSelectedTimeframe} />

        <Label className={cn(labelCls, 'flex items-center justify-end gap-1')}>
          Detail Timeframe
          <InfoBox hint="Detail timeframe, to simulate intra-candle results." />
        </Label>
        <TimeframeSelect botId={resolvedBotId} value={selectedDetailTimeframe} onChange={setSelectedDetailTimeframe} />

        <Label className={labelCls}>Max open trades</Label>
        <Input
          type="number"
          placeholder="Use strategy default"
          value={maxOpenTrades ?? ''}
          onChange={(e) => setMaxOpenTrades(e.target.value ? Number(e.target.value) : null)}
          className="h-7 text-xs"
        />

        <Label className={labelCls}>Starting capital</Label>
        <Input
          type="number"
          step="0.001"
          placeholder="Use config default"
          value={startingCapital ?? ''}
          onChange={(e) => setStartingCapital(e.target.value ? Number(e.target.value) : null)}
          className="h-7 text-xs"
        />

        <Label className={labelCls}>Stake amount</Label>
        <div className="flex items-center gap-2">
          <label className="flex items-center gap-1 text-xs cursor-pointer">
            <Switch
              checked={stakeAmountUnlimited}
              onCheckedChange={setStakeAmountUnlimited}
              className="scale-75"
            />
            Unlimited
          </label>
          <Input
            type="number"
            step="0.01"
            placeholder="Use config"
            value={stakeAmount ?? ''}
            disabled={stakeAmountUnlimited}
            onChange={(e) => setStakeAmount(e.target.value ? Number(e.target.value) : null)}
            className="h-7 text-xs flex-1"
          />
        </div>

        <Label className={labelCls}>Enable Protections</Label>
        <Switch checked={enableProtections} onCheckedChange={setEnableProtections} className="scale-75 justify-self-start" />

        <Label className={labelCls}>Cache results</Label>
        <Switch checked={allowCache} onCheckedChange={setAllowCache} className="scale-75 justify-self-start" />

        {/* FreqAI section */}
        <Label className={cn(labelCls, 'flex items-center justify-end gap-1')}>
          Enable FreqAI
          <InfoBox hint="Assumes FreqAI config is setup in config and strategy is a FreqAI strategy." />
        </Label>
        <Switch
          checked={freqAI.enabled}
          onCheckedChange={(v) => setFreqAI({ enabled: v })}
          className="scale-75 justify-self-start"
        />

        {freqAI.enabled && (
          <>
            <Label className={labelCls}>FreqAI identifier</Label>
            <Input
              placeholder="Use config default"
              value={freqAI.identifier}
              onChange={(e) => setFreqAI({ identifier: e.target.value })}
              className="h-7 text-xs"
            />
            <Label className={labelCls}>FreqAI Model</Label>
            <Input
              placeholder="Model name"
              value={freqAI.model}
              onChange={(e) => setFreqAI({ model: e.target.value })}
              className="h-7 text-xs"
            />
          </>
        )}

        <div className="col-span-2 pt-1">
          <TimeRangeSelect value={timerange} onChange={setTimerange} />
        </div>
      </div>

      {error && <p className="text-xs text-destructive">{error}</p>}

      {/* Progress */}
      {backtestRunning && (
        <div className="space-y-1">
          <div className="flex justify-between text-xs text-muted-foreground">
            <span>{backtestStep}</span>
            <span>{(backtestProgress * 100).toFixed(0)}%</span>
          </div>
          <div className="w-full bg-muted rounded h-1.5">
            <div className="bg-primary rounded h-1.5 transition-all" style={{ width: `${backtestProgress * 100}%` }} />
          </div>
        </div>
      )}

      {/* Action buttons */}
      <div className="flex flex-wrap gap-2">
        <Button onClick={clickBacktest} disabled={!canRun || loading} className="flex-1">
          <Play className="h-3.5 w-3.5 mr-1" />
          {loading ? 'Starting…' : 'Start backtest'}
        </Button>
        <Button variant="secondary" onClick={() => pollBacktest(resolvedBotId)} disabled={backtestRunning}>
          <RefreshCw className="h-3.5 w-3.5 mr-1" />
          Load result
        </Button>
        <Button variant="destructive" onClick={() => cancelBacktest(resolvedBotId)} disabled={!backtestRunning}>
          <Square className="h-3.5 w-3.5 mr-1" />
          Stop
        </Button>
      </div>
    </div>
  );
}
