import { useState, useEffect } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import { CopyableTextfield } from '@/components/general/CopyableTextfield';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Plus, Trash2, ChevronUp, ChevronDown, RefreshCw, Play } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';

const KNOWN_HANDLERS = [
  { name: 'StaticPairList', params: ['number_assets'] },
  { name: 'VolumePairList', params: ['number_assets', 'sort_key', 'min_value'] },
  { name: 'AgeFilter', params: ['min_days_listed', 'max_days_listed'] },
  { name: 'PrecisionFilter', params: [] },
  { name: 'PriceFilter', params: ['low_price_ratio', 'min_price', 'max_price'] },
  { name: 'SpreadFilter', params: ['max_spread_ratio'] },
  { name: 'RangeStabilityFilter', params: ['lookback_days', 'min_rate_of_change', 'max_rate_of_change'] },
  { name: 'VolatilityFilter', params: ['lookback_days', 'min_volatility', 'max_volatility'] },
  { name: 'PerformanceFilter', params: ['minutes', 'min_profit'] },
  { name: 'OffsetFilter', params: ['offset', 'number_assets'] },
  { name: 'ShuffleFilter', params: ['seed'] },
];

function HandlerCard({ handler, index, total, onChange, onRemove, onMoveUp, onMoveDown }) {
  const meta = KNOWN_HANDLERS.find((h) => h.name === handler.method) || { params: [] };

  return (
    <div className="border rounded-lg p-3 space-y-2 bg-card">
      <div className="flex items-center gap-2">
        <div className="flex flex-col gap-0.5">
          <Button size="icon" variant="ghost" className="h-5 w-5" disabled={index === 0} onClick={onMoveUp}>
            <ChevronUp className="h-3 w-3" />
          </Button>
          <Button size="icon" variant="ghost" className="h-5 w-5" disabled={index === total - 1} onClick={onMoveDown}>
            <ChevronDown className="h-3 w-3" />
          </Button>
        </div>
        <Select value={handler.method} onValueChange={(v) => onChange({ ...handler, method: v })}>
          <SelectTrigger className="flex-1 h-8 text-sm">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {KNOWN_HANDLERS.map((h) => (
              <SelectItem key={h.name} value={h.name}>{h.name}</SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button size="icon" variant="ghost" className="h-7 w-7 text-destructive" onClick={onRemove}>
          <Trash2 className="h-3 w-3" />
        </Button>
      </div>

      <div className="grid grid-cols-2 gap-2 pl-6">
        {meta.params.map((param) => (
          <div key={param} className="space-y-0.5">
            <Label className="text-xs">{param}</Label>
            <Input
              className="h-7 text-xs"
              placeholder="optional"
              value={handler[param] ?? ''}
              onChange={(e) => {
                const val = e.target.value;
                onChange({
                  ...handler,
                  [param]: val === '' ? undefined : isNaN(val) ? val : Number(val),
                });
              }}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

export function PairlistConfigView() {
  const { bots, selectedBotId, fetchAvailablePairs, evaluatePairlist } = useBotStore();
  const bot = bots[selectedBotId];

  const [handlers, setHandlers] = useState([
    { method: 'VolumePairList', number_assets: 20, sort_key: 'quoteVolume' },
    { method: 'AgeFilter', min_days_listed: 10 },
    { method: 'PrecisionFilter' },
    { method: 'PriceFilter', low_price_ratio: 0.01 },
    { method: 'SpreadFilter', max_spread_ratio: 0.005 },
  ]);

  const [stakeCurrency, setStakeCurrency] = useState('');
  const [exchange, setExchange] = useState('');
  const [result, setResult] = useState(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    if (bot?.botState) {
      setStakeCurrency(bot.botState.stake_currency || 'USDT');
      setExchange(bot.botState.exchange || '');
    }
  }, [bot?.botState]);

  const addHandler = () => {
    setHandlers([...handlers, { method: 'VolumePairList', number_assets: 20 }]);
  };

  const removeHandler = (i) => {
    setHandlers(handlers.filter((_, idx) => idx !== i));
  };

  const updateHandler = (i, updated) => {
    setHandlers(handlers.map((h, idx) => (idx === i ? updated : h)));
  };

  const moveUp = (i) => {
    if (i === 0) return;
    const arr = [...handlers];
    [arr[i - 1], arr[i]] = [arr[i], arr[i - 1]];
    setHandlers(arr);
  };

  const moveDown = (i) => {
    if (i === handlers.length - 1) return;
    const arr = [...handlers];
    [arr[i], arr[i + 1]] = [arr[i + 1], arr[i]];
    setHandlers(arr);
  };

  const handleEvaluate = async () => {
    if (!selectedBotId) return;
    setError('');
    setResult(null);
    setLoading(true);
    try {
      const payload = {
        pairlists: handlers.map((h) => {
          const clean = {};
          Object.entries(h).forEach(([k, v]) => {
            if (v !== undefined && v !== '') clean[k] = v;
          });
          return clean;
        }),
        stake_currency: stakeCurrency,
        ...(exchange ? { exchange: { name: exchange } } : {}),
      };
      const res = await evaluatePairlist(selectedBotId, payload);
      setResult(res);
    } catch (e) {
      setError(e?.response?.data?.error || e?.message || 'Evaluation failed');
    } finally {
      setLoading(false);
    }
  };

  const configJson = JSON.stringify(
    {
      pairlists: handlers.map((h) => {
        const clean = {};
        Object.entries(h).forEach(([k, v]) => {
          if (v !== undefined && v !== '') clean[k] = v;
        });
        return clean;
      }),
    },
    null,
    2
  );

  if (!bot) {
    return (
      <div className="flex items-center justify-center h-40 text-muted-foreground">
        No bot selected
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-bold">Pairlist Configuration</h1>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Left: Handler builder */}
        <div className="space-y-3">
          <div className="flex items-center gap-2">
            <div className="flex gap-2 flex-1">
              <div className="space-y-1 flex-1">
                <Label className="text-xs">Stake Currency</Label>
                <Input
                  className="h-8 text-sm"
                  value={stakeCurrency}
                  onChange={(e) => setStakeCurrency(e.target.value)}
                  placeholder="USDT"
                />
              </div>
              <div className="space-y-1 flex-1">
                <Label className="text-xs">Exchange (optional)</Label>
                <Input
                  className="h-8 text-sm"
                  value={exchange}
                  onChange={(e) => setExchange(e.target.value)}
                  placeholder={bot?.botState?.exchange || 'binance'}
                />
              </div>
            </div>
          </div>

          <ScrollArea className="h-[calc(100vh-22rem)]">
            <div className="space-y-2 pr-1">
              {handlers.map((handler, i) => (
                <HandlerCard
                  key={i}
                  handler={handler}
                  index={i}
                  total={handlers.length}
                  onChange={(updated) => updateHandler(i, updated)}
                  onRemove={() => removeHandler(i)}
                  onMoveUp={() => moveUp(i)}
                  onMoveDown={() => moveDown(i)}
                />
              ))}
              <Button variant="outline" className="w-full" onClick={addHandler}>
                <Plus className="h-4 w-4 mr-2" />
                Add Handler
              </Button>
            </div>
          </ScrollArea>
        </div>

        {/* Right: Preview and result */}
        <div className="space-y-3">
          {/* Evaluate button */}
          <div className="flex gap-2">
            <Button className="flex-1" onClick={handleEvaluate} disabled={loading || handlers.length === 0}>
              <Play className="h-4 w-4 mr-2" />
              {loading ? 'Evaluating…' : 'Evaluate Pairlist'}
            </Button>
          </div>

          {error && (
            <p className="text-sm text-destructive">{error}</p>
          )}

          {/* Result */}
          {result && (
            <Card>
              <CardHeader className="py-2 px-3">
                <CardTitle className="text-sm flex items-center gap-2">
                  Result
                  <Badge variant="secondary">{result.length ?? result.pairs?.length ?? 0} pairs</Badge>
                </CardTitle>
              </CardHeader>
              <CardContent className="p-0">
                <ScrollArea className="h-48">
                  <div className="flex flex-wrap gap-1 p-3">
                    {(result.pairs || result || []).map((p) => (
                      <span
                        key={p}
                        className="text-xs px-1.5 py-0.5 rounded border bg-muted/50 border-border"
                      >
                        {p}
                      </span>
                    ))}
                  </div>
                </ScrollArea>
              </CardContent>
            </Card>
          )}

          {/* JSON Preview */}
          <Card>
            <CardHeader className="py-2 px-3">
              <CardTitle className="text-sm">Config Preview (copy to config.json)</CardTitle>
            </CardHeader>
            <CardContent className="p-2">
              <ScrollArea className="h-64">
                <CopyableTextfield content={configJson} />
              </ScrollArea>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
