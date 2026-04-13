import { useEffect } from 'react';
import { RefreshCw } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from '@/components/ui/select';
import { useBotStore } from '@/stores/botStore';

export function ExchangeSelect({ value, onChange, botId }) {
  const { bots, selectedBotId, fetchExchanges } = useBotStore();
  const resolvedBotId = botId ?? selectedBotId;
  const bot = bots[resolvedBotId];
  const exchangeList = bot?.exchangeList ?? [];

  useEffect(() => {
    if (resolvedBotId && (!exchangeList || exchangeList.length === 0)) {
      fetchExchanges(resolvedBotId);
    }
  }, [resolvedBotId]);

  const supported = exchangeList.filter((e) => e.valid && e.supported).sort((a, b) => a.name.localeCompare(b.name));
  const unsupported = exchangeList.filter((e) => e.valid && !e.supported).sort((a, b) => a.name.localeCompare(b.name));

  const selectedExchange = value?.exchange ?? '';
  const selectedTradeMode = value?.trade_mode ?? null;

  const tradeModes = exchangeList
    .find((e) => e.name === selectedExchange || e.classname === selectedExchange)
    ?.trade_modes ?? [];

  function handleExchange(ex) {
    const firstMode = tradeModes[0] ?? null;
    onChange?.({ exchange: ex, trade_mode: firstMode });
  }

  function handleTradeMode(idx) {
    onChange?.({ ...value, trade_mode: tradeModes[Number(idx)] });
  }

  return (
    <div className="flex flex-wrap items-center gap-2">
      <Select value={selectedExchange} onValueChange={handleExchange}>
        <SelectTrigger className="h-7 text-xs min-w-40">
          <SelectValue placeholder="Select exchange" />
        </SelectTrigger>
        <SelectContent>
          {supported.length > 0 && (
            <>
              <div className="px-2 py-1 text-xs font-semibold text-muted-foreground">Supported</div>
              {supported.map((e) => (
                <SelectItem key={e.classname ?? e.name} value={e.classname ?? e.name} className="text-xs">
                  {e.name}
                </SelectItem>
              ))}
            </>
          )}
          {unsupported.length > 0 && (
            <>
              <div className="px-2 py-1 text-xs font-semibold text-muted-foreground">Unsupported</div>
              {unsupported.map((e) => (
                <SelectItem key={e.classname ?? e.name} value={e.classname ?? e.name} className="text-xs">
                  {e.name}
                </SelectItem>
              ))}
            </>
          )}
        </SelectContent>
      </Select>

      {tradeModes.length > 1 && (
        <Select
          value={String(tradeModes.findIndex((tm) => JSON.stringify(tm) === JSON.stringify(selectedTradeMode)))}
          onValueChange={handleTradeMode}
        >
          <SelectTrigger className="h-7 text-xs min-w-32">
            <SelectValue placeholder="Trade mode" />
          </SelectTrigger>
          <SelectContent>
            {tradeModes.map((tm, i) => (
              <SelectItem key={i} value={String(i)} className="text-xs">
                {tm.margin_mode} {tm.trading_mode}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}

      <Button
        size="icon" variant="outline" className="h-7 w-7"
        title="Refresh exchange list"
        onClick={() => fetchExchanges(resolvedBotId)}
      >
        <RefreshCw className="h-3 w-3" />
      </Button>
    </div>
  );
}
