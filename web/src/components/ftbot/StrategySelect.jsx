import { useEffect } from 'react';
import { Button } from '@/components/ui/button';
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from '@/components/ui/select';
import { RefreshCw } from 'lucide-react';
import { useBotStore } from '@/stores/botStore';

export function StrategySelect({ botId, value, onChange, showDetails = false }) {
  const { bots, fetchStrategyList, fetchStrategy } = useBotStore();
  const bot = bots[botId];
  const strategyList = bot?.strategyList || [];
  const strategyDetail = bot?.strategy || null;

  useEffect(() => {
    if (botId && strategyList.length === 0) {
      fetchStrategyList(botId);
    }
  }, [botId]);

  const handleChange = async (strat) => {
    onChange?.(strat);
    if (botId) await fetchStrategy(botId, strat);
  };

  const refresh = () => {
    if (botId) fetchStrategyList(botId);
  };

  return (
    <div className="space-y-1">
      <div className="flex gap-1">
        <Select value={value || ''} onValueChange={handleChange}>
          <SelectTrigger className="h-8 text-xs flex-1">
            <SelectValue placeholder="Select strategy…" />
          </SelectTrigger>
          <SelectContent>
            {strategyList.map((s) => (
              <SelectItem key={s} value={s} className="text-xs">{s}</SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button size="icon" variant="outline" className="h-8 w-8 shrink-0" onClick={refresh}>
          <RefreshCw className="h-3 w-3" />
        </Button>
      </div>

      {showDetails && strategyDetail?.code && (
        <textarea
          readOnly
          className="w-full h-48 text-xs font-mono bg-muted rounded p-2 border border-border resize-none"
          value={strategyDetail.code}
        />
      )}
    </div>
  );
}
