import { useState, useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Badge } from '@/components/ui/badge';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogFooter,
} from '@/components/ui/dialog';
import { RefreshCw, Trash2, ArrowRight } from 'lucide-react';
import { useBotStore } from '@/stores/botStore';

export function BacktestHistoryLoad({ botId }) {
  const {
    bots,
    fetchBacktestHistory,
    loadBacktestHistoryResult,
    deleteBacktestHistoryResult,
  } = useBotStore();

  const bot = bots[botId];
  const historyList = bot?.backtestHistoryList || [];
  const loadedHistory = bot?.backtestHistory || {};

  const [filter, setFilter] = useState('');
  const [loading, setLoading] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(null);
  const [deleting, setDeleting] = useState(false);

  useEffect(() => {
    if (botId) {
      fetchBacktestHistory(botId);
    }
  }, [botId]);

  const filtered = historyList.filter((r) => {
    if (!filter) return true;
    return (
      r.filename?.toLowerCase().includes(filter.toLowerCase()) ||
      r.strategy?.toLowerCase().includes(filter.toLowerCase())
    );
  });

  const handleLoad = async (entry) => {
    setLoading(true);
    try {
      await loadBacktestHistoryResult(botId, entry);
    } finally {
      setLoading(false);
    }
  };

  const handleDelete = async () => {
    if (!confirmDelete) return;
    setDeleting(true);
    try {
      await deleteBacktestHistoryResult(botId, confirmDelete);
      setConfirmDelete(null);
    } finally {
      setDeleting(false);
    }
  };

  const fmtDate = (ts) => {
    if (!ts) return '—';
    return new Date(ts * 1000).toLocaleString();
  };

  const fmtRange = (entry) => {
    if (!entry.backtest_start_ts || !entry.backtest_end_ts) return '';
    const start = new Date(entry.backtest_start_ts * 1000).toLocaleDateString();
    const end = new Date(entry.backtest_end_ts * 1000).toLocaleDateString();
    return `${start} — ${end}`;
  };

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <p className="text-sm text-muted-foreground">
          Load historic backtest results from disk. Click a result to load it.
        </p>
        <Button
          size="sm"
          variant="outline"
          className="h-7"
          onClick={() => fetchBacktestHistory(botId)}
        >
          <RefreshCw className="h-3 w-3 mr-1" />
          Refresh
        </Button>
      </div>

      {historyList.length > 0 && (
        <Input
          className="h-7 text-xs"
          placeholder="Filter by strategy or filename…"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
      )}

      {historyList.length === 0 && (
        <p className="text-sm text-muted-foreground text-center py-4">
          No backtest history found.
        </p>
      )}

      <ScrollArea className="max-h-96">
        <table className="w-full text-xs">
          {filtered.length > 0 && (
            <thead>
              <tr className="border-b text-muted-foreground">
                <th className="text-left px-2 py-1">Strategy</th>
                <th className="text-left px-2 py-1">Timeframe / Range</th>
                <th className="text-left px-2 py-1">Run At</th>
                <th className="text-left px-2 py-1 max-w-[120px]">Filename</th>
                <th className="px-2 py-1">Actions</th>
              </tr>
            </thead>
          )}
          <tbody>
            {filtered.map((entry) => {
              const isLoaded = entry.run_id in loadedHistory;
              return (
                <tr
                  key={entry.run_id}
                  className="border-b border-border/30 hover:bg-accent/40 cursor-pointer"
                  onClick={() => !isLoaded && handleLoad(entry)}
                >
                  <td className="px-2 py-1 font-medium">
                    {entry.strategy}
                    {isLoaded && (
                      <Badge variant="secondary" className="ml-1 text-[10px] px-1 py-0">loaded</Badge>
                    )}
                  </td>
                  <td className="px-2 py-1 text-muted-foreground">
                    <div><strong>{entry.timeframe}</strong></div>
                    <div>{fmtRange(entry)}</div>
                  </td>
                  <td className="px-2 py-1 text-muted-foreground">{fmtDate(entry.backtest_start_time)}</td>
                  <td className="px-2 py-1 text-muted-foreground truncate max-w-[120px]" title={entry.filename}>
                    {entry.filename}
                  </td>
                  <td className="px-2 py-1">
                    <div className="flex items-center gap-1" onClick={(e) => e.stopPropagation()}>
                      <Button
                        size="icon"
                        variant="ghost"
                        className="h-6 w-6"
                        disabled={isLoaded || loading}
                        title="Load result"
                        onClick={() => handleLoad(entry)}
                      >
                        <ArrowRight className="h-3 w-3" />
                      </Button>
                      <Button
                        size="icon"
                        variant="ghost"
                        className="h-6 w-6 text-destructive"
                        title="Delete result"
                        onClick={() => setConfirmDelete(entry)}
                      >
                        <Trash2 className="h-3 w-3" />
                      </Button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </ScrollArea>

      {/* Delete confirm dialog */}
      <Dialog open={!!confirmDelete} onOpenChange={(o) => !o && setConfirmDelete(null)}>
        <DialogContent className="max-w-sm">
          <DialogHeader>
            <DialogTitle>Delete Result</DialogTitle>
          </DialogHeader>
          <p className="text-sm text-muted-foreground">
            Delete <strong>{confirmDelete?.filename}</strong> from disk?
          </p>
          <DialogFooter>
            <Button variant="outline" onClick={() => setConfirmDelete(null)} disabled={deleting}>
              Cancel
            </Button>
            <Button variant="destructive" onClick={handleDelete} disabled={deleting}>
              {deleting ? 'Deleting…' : 'Delete'}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
