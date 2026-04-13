import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { RefreshCw, Eye, EyeOff } from 'lucide-react';
import { useBotStore } from '@/stores/botStore';
import { ScrollArea } from '@/components/ui/scroll-area';
import { BalanceChart } from '@/components/dashboard/BalanceChart';

function fmt(n, d = 4) {
  if (n == null) return '—';
  return Number(n).toFixed(d);
}
function fmtPct(r) {
  if (r == null) return '—';
  return `${(r * 100).toFixed(2)}%`;
}

export function BotBalance({ botId }) {
  const { bots, fetchBalance } = useBotStore();
  const bot = bots[botId];
  const balance = bot?.balance;
  const [hideSmall, setHideSmall] = useState(true);

  useEffect(() => {
    if (botId) fetchBalance(botId);
  }, [botId]);

  const stakeDec = bot?.botState?.stake_currency_decimals ?? 3;
  const smallThreshold = Math.pow(1.1, stakeDec);

  const currencies = (balance?.currencies || []).filter(
    (c) => !hideSmall || c.est_stake >= smallThreshold
  );

  return (
    <div className="flex flex-col h-full p-2">
      <div className="flex items-center justify-between mb-2">
        <span className="font-medium">Balance — {balance?.stake || ''}</span>
        <div className="flex gap-1">
          <Button
            size="icon"
            variant="ghost"
            className="h-7 w-7"
            title={hideSmall ? 'Show all balances' : 'Hide small balances'}
            onClick={() => setHideSmall(!hideSmall)}
          >
            {hideSmall ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
          </Button>
          <Button
            size="icon"
            variant="ghost"
            className="h-7 w-7"
            onClick={() => fetchBalance(botId)}
          >
            <RefreshCw className="h-4 w-4" />
          </Button>
        </div>
      </div>

      {balance?.note && (
        <p className="text-xs text-muted-foreground mb-2">{balance.note}</p>
      )}

      <ScrollArea className="flex-1">
        <table className="w-full text-xs">
          <thead>
            <tr className="border-b text-muted-foreground">
              <th className="text-left py-1 px-1">Currency</th>
              <th className="text-right py-1 px-1">Free</th>
              <th className="text-right py-1 px-1">In {balance?.stake || 'stake'}</th>
            </tr>
          </thead>
          <tbody>
            {currencies.map((c) => (
              <tr key={c.currency} className="border-b border-border/30 hover:bg-accent/40">
                <td className="py-1 px-1 font-medium">{c.currency}</td>
                <td className="py-1 px-1 text-right">{fmt(c.free, stakeDec)}</td>
                <td className="py-1 px-1 text-right">{fmt(c.est_stake, stakeDec)}</td>
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr className="font-bold border-t">
              <td className="py-1 px-1">Total</td>
              <td className="py-1 px-1 text-right text-muted-foreground text-xs">
                {fmtPct(balance?.starting_capital_ratio)}
              </td>
              <td className="py-1 px-1 text-right">
                {fmt(balance?.total, stakeDec)} {balance?.stake}
              </td>
            </tr>
          </tfoot>
        </table>
      </ScrollArea>

      {balance?.currencies?.length > 0 && (
        <div className="h-40 mt-2 shrink-0">
          <BalanceChart
            balances={balance.currencies}
            stakeCurrency={balance.stake}
          />
        </div>
      )}
    </div>
  );
}
