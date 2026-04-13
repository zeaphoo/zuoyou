import { useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { RefreshCw, Trash2 } from 'lucide-react';
import { ScrollArea } from '@/components/ui/scroll-area';
import { useBotStore } from '@/stores/botStore';

function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleString();
}

export function PairLockList({ botId }) {
  const { bots, fetchLocks, deleteLock } = useBotStore();
  const bot = bots[botId];
  const locks = bot?.activeLocks || [];

  useEffect(() => {
    if (botId) fetchLocks(botId);
  }, [botId]);

  return (
    <div className="p-2">
      <div className="flex items-center justify-between mb-2">
        <h4 className="text-sm font-semibold">
          Pair Locks <span className="text-muted-foreground font-normal">({locks.length})</span>
        </h4>
        <Button size="icon" variant="ghost" className="h-6 w-6" onClick={() => fetchLocks(botId)}>
          <RefreshCw className="h-3 w-3" />
        </Button>
      </div>

      <ScrollArea className="max-h-64">
        {locks.length === 0 ? (
          <p className="text-xs text-muted-foreground py-2">No active locks</p>
        ) : (
          <table className="w-full text-xs">
            <thead>
              <tr className="border-b text-muted-foreground">
                <th className="text-left py-1 px-1">Pair</th>
                <th className="text-left py-1 px-1">Until</th>
                <th className="text-left py-1 px-1">Reason</th>
                <th className="py-1 px-1"></th>
              </tr>
            </thead>
            <tbody>
              {locks.map((lock) => (
                <tr key={lock.id ?? lock.pair} className="border-b border-border/30">
                  <td className="py-1 px-1 font-medium">{lock.pair}</td>
                  <td className="py-1 px-1">{fmtDate(lock.lock_end_timestamp)}</td>
                  <td className="py-1 px-1 text-muted-foreground truncate max-w-[100px]" title={lock.reason}>
                    {lock.reason}
                  </td>
                  <td className="py-1 px-1">
                    <Button
                      size="icon"
                      variant="ghost"
                      className="h-5 w-5"
                      title="Delete lock"
                      onClick={() => lock.id != null && deleteLock(botId, lock.id)}
                      disabled={lock.id == null}
                    >
                      <Trash2 className="h-3 w-3" />
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </ScrollArea>
    </div>
  );
}
