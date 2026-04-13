import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Plus, Trash2, RefreshCw } from 'lucide-react';
import { ScrollArea } from '@/components/ui/scroll-area';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';

export function PairListLive({ botId }) {
  const { bots, fetchWhitelist, fetchBlacklist, addBlacklist, deleteBlacklist } = useBotStore();
  const bot = bots[botId];
  const whitelist = bot?.whitelist || [];
  const blacklist = bot?.blacklist || [];

  const [newPair, setNewPair] = useState('');
  const [selected, setSelected] = useState([]);
  const [adding, setAdding] = useState(false);
  const [showAddInput, setShowAddInput] = useState(false);

  useEffect(() => {
    if (botId) {
      fetchWhitelist(botId);
      fetchBlacklist(botId);
    }
  }, [botId]);

  const handleAddBlacklist = async () => {
    if (!newPair.trim()) return;
    setAdding(true);
    try {
      await addBlacklist(botId, [newPair.trim()]);
      setNewPair('');
      setShowAddInput(false);
    } finally {
      setAdding(false);
    }
  };

  const handleDeleteSelected = async () => {
    if (selected.length === 0) return;
    const pairs = blacklist.filter((_, i) => selected.includes(i));
    await deleteBlacklist(botId, pairs);
    setSelected([]);
  };

  const toggleSelect = (i) => {
    setSelected((prev) =>
      prev.includes(i) ? prev.filter((x) => x !== i) : [...prev, i]
    );
  };

  const refresh = () => {
    fetchWhitelist(botId);
    fetchBlacklist(botId);
  };

  return (
    <div className="p-2 space-y-3">
      {/* Whitelist */}
      <div>
        <div className="flex items-center justify-between mb-1">
          <h4 className="text-sm font-semibold">
            Whitelist <span className="text-muted-foreground font-normal">({whitelist.length})</span>
          </h4>
          <Button size="icon" variant="ghost" className="h-6 w-6" onClick={refresh}>
            <RefreshCw className="h-3 w-3" />
          </Button>
        </div>
        <ScrollArea className="max-h-32">
          <div className="flex flex-wrap gap-1">
            {whitelist.map((p) => (
              <span
                key={p}
                className="text-xs px-1.5 py-0.5 rounded border border-border bg-muted/50"
              >
                {p}
              </span>
            ))}
            {whitelist.length === 0 && (
              <p className="text-xs text-muted-foreground">No pairs</p>
            )}
          </div>
        </ScrollArea>
      </div>

      {/* Blacklist */}
      <div>
        <div className="flex items-center justify-between mb-1">
          <h4 className="text-sm font-semibold">
            Blacklist <span className="text-muted-foreground font-normal">({blacklist.length})</span>
          </h4>
          <div className="flex gap-1">
            <Button
              size="icon"
              variant="ghost"
              className="h-6 w-6"
              title="Add to blacklist"
              onClick={() => setShowAddInput(!showAddInput)}
            >
              <Plus className="h-3 w-3" />
            </Button>
            <Button
              size="icon"
              variant="ghost"
              className="h-6 w-6"
              title="Delete selected"
              disabled={selected.length === 0}
              onClick={handleDeleteSelected}
            >
              <Trash2 className="h-3 w-3" />
            </Button>
          </div>
        </div>

        {showAddInput && (
          <div className="flex gap-1 mb-2">
            <Input
              className="h-7 text-xs"
              placeholder="BTC/USDT"
              value={newPair}
              onChange={(e) => setNewPair(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleAddBlacklist()}
            />
            <Button size="sm" className="h-7 text-xs" onClick={handleAddBlacklist} disabled={adding}>
              Add
            </Button>
          </div>
        )}

        <ScrollArea className="max-h-32">
          <div className="flex flex-wrap gap-1">
            {blacklist.map((p, i) => (
              <span
                key={p}
                className={cn(
                  'text-xs px-1.5 py-0.5 rounded border cursor-pointer select-none transition-colors',
                  selected.includes(i)
                    ? 'bg-destructive text-destructive-foreground border-destructive'
                    : 'bg-zinc-900 text-white border-zinc-700 hover:bg-zinc-800'
                )}
                onClick={() => toggleSelect(i)}
              >
                {p}
              </span>
            ))}
            {blacklist.length === 0 && (
              <p className="text-xs text-muted-foreground">No blacklisted pairs</p>
            )}
          </div>
        </ScrollArea>
      </div>
    </div>
  );
}
