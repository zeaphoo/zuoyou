import { useState, useEffect, useRef } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useBotStore } from '@/stores/botStore';
import { RefreshCw, Download } from 'lucide-react';
import { cn } from '@/lib/utils';

const LOG_LEVELS = ['DEBUG', 'INFO', 'WARNING', 'ERROR', 'CRITICAL'];

const LEVEL_COLOR = {
  DEBUG: 'secondary',
  INFO: 'default',
  WARNING: 'outline',
  ERROR: 'destructive',
  CRITICAL: 'destructive',
};

const LEVEL_TEXT_COLOR = {
  DEBUG: 'text-muted-foreground',
  INFO: 'text-blue-400',
  WARNING: 'text-yellow-400',
  ERROR: 'text-red-500',
  CRITICAL: 'text-red-600 font-bold',
};

export function LogsView() {
  const { bots, selectedBotId, fetchLogs } = useBotStore();
  const bot = bots[selectedBotId];
  const [filterLevel, setFilterLevel] = useState('ALL');
  const [autoScroll, setAutoScroll] = useState(true);
  const [loading, setLoading] = useState(false);
  const scrollRef = useRef(null);

  // freqtrade log format: [timestamp, level_number, level_name, message]
  const rawLogs = bot?.logs || [];
  const logs = rawLogs.map((entry) => {
    if (Array.isArray(entry)) {
      return {
        timestamp: entry[0],
        level: entry[2] || 'INFO',
        message: entry[3] || '',
      };
    }
    return entry;
  });

  const filteredLogs = filterLevel === 'ALL'
    ? logs
    : logs.filter((log) => log.level === filterLevel);

  const handleRefresh = async () => {
    if (!selectedBotId) return;
    setLoading(true);
    await fetchLogs(selectedBotId, 1000);
    setLoading(false);
  };

  useEffect(() => {
    handleRefresh();
  }, [selectedBotId]);

  useEffect(() => {
    if (autoScroll && scrollRef.current) {
      const el = scrollRef.current.querySelector('[data-radix-scroll-area-viewport]');
      if (el) el.scrollTop = el.scrollHeight;
    }
  }, [filteredLogs.length, autoScroll]);

  const handleDownload = () => {
    const text = logs.map((l) => `[${l.timestamp}] ${l.level}: ${l.message}`).join('\n');
    const blob = new Blob([text], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `logs-${bot?.name || 'bot'}-${new Date().toISOString().split('T')[0]}.txt`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">Logs</h1>
        <div className="flex items-center gap-2">
          <Select value={filterLevel} onValueChange={setFilterLevel}>
            <SelectTrigger className="w-[140px]">
              <SelectValue placeholder="Filter level" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">All Levels</SelectItem>
              {LOG_LEVELS.map((level) => (
                <SelectItem key={level} value={level}>{level}</SelectItem>
              ))}
            </SelectContent>
          </Select>

          <Button variant="outline" size="icon" onClick={handleRefresh} disabled={loading}>
            <RefreshCw className={cn('h-4 w-4', loading && 'animate-spin')} />
          </Button>

          <Button variant="outline" size="icon" onClick={handleDownload} disabled={logs.length === 0}>
            <Download className="h-4 w-4" />
          </Button>
        </div>
      </div>

      <Card>
        <CardHeader className="pb-3">
          <CardTitle className="text-lg flex items-center justify-between">
            <span>
              Bot Logs
              <span className="text-sm text-muted-foreground font-normal ml-2">
                ({filteredLogs.length} entries)
              </span>
            </span>
            <label className="flex items-center gap-1 cursor-pointer text-sm font-normal">
              <input
                type="checkbox"
                checked={autoScroll}
                onChange={(e) => setAutoScroll(e.target.checked)}
                className="rounded"
              />
              Auto-scroll
            </label>
          </CardTitle>
        </CardHeader>
        <CardContent className="p-0">
          <ScrollArea className="h-[calc(100vh-16rem)]" ref={scrollRef}>
            <div className="space-y-0 font-mono text-xs px-3 pb-3">
              {filteredLogs.length === 0 && (
                <p className="text-muted-foreground text-center py-8">
                  {loading ? 'Loading logs…' : 'No log entries.'}
                </p>
              )}
              {filteredLogs.map((log, i) => (
                <div
                  key={i}
                  className="flex items-start gap-2 py-0.5 hover:bg-accent/40 rounded"
                >
                  <span className="text-muted-foreground whitespace-nowrap shrink-0 text-xs">
                    {log.timestamp
                      ? new Date(log.timestamp).toLocaleTimeString()
                      : '—'}
                  </span>
                  <span className={cn('shrink-0 w-16 font-semibold text-xs', LEVEL_TEXT_COLOR[log.level] || 'text-muted-foreground')}>
                    {log.level}
                  </span>
                  <span className="break-all text-foreground">{log.message}</span>
                </div>
              ))}
            </div>
          </ScrollArea>
        </CardContent>
      </Card>
    </div>
  );
}
