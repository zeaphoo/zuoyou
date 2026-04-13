import { useState, useEffect } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Download, RefreshCw, Plus, X } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { BackgroundJobTracking } from '@/components/ftbot/BackgroundJobTracking';
import { useBackgroundJob, startBackgroundJob } from '@/hooks/useBackgroundJob';

const TIMEFRAMES = ['1m','3m','5m','15m','30m','1h','2h','4h','6h','8h','12h','1d','3d','1w'];

export function DownloadDataView() {
  const { bots, selectedBotId, fetchAvailablePairs, downloadData, fetchExchanges, fetchBackgroundJob } = useBotStore();
  const { startJob } = useBackgroundJob();
  const bot = bots[selectedBotId];

  const [exchanges, setExchanges] = useState([]);
  const [exchange, setExchange] = useState('');
  const [timeframes, setTimeframes] = useState(['5m', '1h']);
  const [pairs, setPairs] = useState([]);
  const [pairInput, setPairInput] = useState('');
  const [timerange, setTimerange] = useState('');
  const [availablePairs, setAvailablePairs] = useState([]);
  const [pairFilter, setPairFilter] = useState('');
  const [loading, setLoading] = useState(false);
  const [downloadStatus, setDownloadStatus] = useState(null);
  const [error, setError] = useState('');

  const botState = bot?.botState;

  useEffect(() => {
    if (!selectedBotId) return;
    setExchange(botState?.exchange || '');
    fetchExchanges(selectedBotId).then(setExchanges);
  }, [selectedBotId]);

  const loadAvailablePairs = async () => {
    if (!selectedBotId) return;
    setLoading(true);
    try {
      const data = await fetchAvailablePairs(selectedBotId, {
        timeframe: timeframes[0] || '1h',
        ...(exchange && exchange !== botState?.exchange ? { exchange } : {}),
      });
      setAvailablePairs(data?.pairs || []);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadAvailablePairs();
  }, [selectedBotId]);

  const addPair = () => {
    if (pairInput.trim() && !pairs.includes(pairInput.trim())) {
      setPairs([...pairs, pairInput.trim()]);
      setPairInput('');
    }
  };

  const removePair = (p) => setPairs(pairs.filter((x) => x !== p));

  const toggleTimeframe = (tf) => {
    setTimeframes((prev) =>
      prev.includes(tf) ? prev.filter((x) => x !== tf) : [...prev, tf]
    );
  };

  const addFromAvailable = (pair) => {
    if (!pairs.includes(pair)) setPairs([...pairs, pair]);
  };

  const handleDownload = async () => {
    if (!selectedBotId) return;
    if (pairs.length === 0) { setError('Add at least one pair.'); return; }
    if (timeframes.length === 0) { setError('Select at least one timeframe.'); return; }
    setError('');
    setLoading(true);
    setDownloadStatus('Downloading…');
    try {
      const payload = { pairs, timeframes };
      if (timerange) payload.timerange = timerange;
      if (exchange && exchange !== botState?.exchange) payload.exchange = exchange;
      const res = await downloadData(selectedBotId, payload);
      if (res?.job_id) {
        startBackgroundJob(fetchBackgroundJob, selectedBotId, res.job_id, 'download_data');
      }
      setDownloadStatus(res?.status || 'Download started successfully.');
    } catch (e) {
      setError(e?.response?.data?.error || e?.message || 'Download failed');
      setDownloadStatus(null);
    } finally {
      setLoading(false);
    }
  };

  const filteredAvailable = availablePairs.filter((p) =>
    !pairFilter || p.toLowerCase().includes(pairFilter.toLowerCase())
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
      <h1 className="text-2xl font-bold">Download Data</h1>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {/* Config */}
        <Card className="lg:col-span-1">
          <CardHeader className="py-3">
            <CardTitle className="text-base">Settings</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 pb-4">
            <div className="space-y-1">
              <Label>Exchange</Label>
              <Input
                value={exchange}
                onChange={(e) => setExchange(e.target.value)}
                placeholder={botState?.exchange || 'binance'}
              />
            </div>

            <div className="space-y-1">
              <Label>Timeframes</Label>
              <div className="flex flex-wrap gap-1">
                {TIMEFRAMES.map((tf) => (
                  <button
                    key={tf}
                    className={cn(
                      'text-xs px-2 py-0.5 rounded border transition-colors',
                      timeframes.includes(tf)
                        ? 'bg-primary text-primary-foreground border-primary'
                        : 'bg-muted border-border hover:bg-accent'
                    )}
                    onClick={() => toggleTimeframe(tf)}
                  >
                    {tf}
                  </button>
                ))}
              </div>
            </div>

            <div className="space-y-1">
              <Label htmlFor="dd-timerange">Timerange (optional)</Label>
              <Input
                id="dd-timerange"
                placeholder="20220101-20231231"
                value={timerange}
                onChange={(e) => setTimerange(e.target.value)}
              />
            </div>

            <div className="space-y-1">
              <Label>Pairs to download ({pairs.length})</Label>
              <div className="flex gap-1">
                <Input
                  className="h-8 text-xs"
                  placeholder="BTC/USDT"
                  value={pairInput}
                  onChange={(e) => setPairInput(e.target.value)}
                  onKeyDown={(e) => e.key === 'Enter' && addPair()}
                />
                <Button size="icon" variant="outline" className="h-8 w-8 shrink-0" onClick={addPair}>
                  <Plus className="h-3 w-3" />
                </Button>
              </div>
              <div className="flex flex-wrap gap-1 mt-1">
                {pairs.map((p) => (
                  <span
                    key={p}
                    className="flex items-center gap-1 text-xs px-1.5 py-0.5 rounded bg-muted border"
                  >
                    {p}
                    <button onClick={() => removePair(p)} className="text-muted-foreground hover:text-destructive">
                      <X className="h-3 w-3" />
                    </button>
                  </span>
                ))}
              </div>
            </div>

            {error && <p className="text-sm text-destructive">{error}</p>}
            {downloadStatus && <p className="text-sm text-green-500">{downloadStatus}</p>}

            <Button className="w-full" onClick={handleDownload} disabled={loading}>
              <Download className="h-4 w-4 mr-2" />
              {loading ? 'Starting…' : 'Download'}
            </Button>

            <BackgroundJobTracking />
          </CardContent>
        </Card>

        {/* Available pairs */}
        <Card className="lg:col-span-2">
          <CardHeader className="py-3">
            <CardTitle className="text-base flex items-center justify-between">
              Available Pairs ({filteredAvailable.length})
              <Button size="sm" variant="outline" className="h-7 text-xs" onClick={loadAvailablePairs} disabled={loading}>
                <RefreshCw className={cn('h-3 w-3 mr-1', loading && 'animate-spin')} />
                Refresh
              </Button>
            </CardTitle>
          </CardHeader>
          <CardContent className="p-0">
            <div className="px-3 pt-2 pb-1">
              <Input
                className="h-7 text-xs"
                placeholder="Filter pairs…"
                value={pairFilter}
                onChange={(e) => setPairFilter(e.target.value)}
              />
            </div>
            <ScrollArea className="h-[calc(100vh-22rem)]">
              <div className="flex flex-wrap gap-1 p-3 pt-1">
                {filteredAvailable.map((p) => (
                  <button
                    key={p}
                    className={cn(
                      'text-xs px-1.5 py-0.5 rounded border transition-colors',
                      pairs.includes(p)
                        ? 'bg-primary text-primary-foreground border-primary'
                        : 'bg-muted border-border hover:bg-accent'
                    )}
                    onClick={() => addFromAvailable(p)}
                    title={`Add ${p}`}
                  >
                    {p}
                  </button>
                ))}
                {filteredAvailable.length === 0 && (
                  <p className="text-xs text-muted-foreground py-4 w-full text-center">
                    {loading ? 'Loading…' : 'No pairs available.'}
                  </p>
                )}
              </div>
            </ScrollArea>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
