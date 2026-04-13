import { useMemo } from 'react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { ProfitPill } from '@/components/general/ProfitPill';
import { formatPrice } from '@/utils/formatters';

function Badge({ children, className, title, onClick }) {
  return (
    <span
      className={cn('text-xs px-1.5 py-0.5 rounded font-medium cursor-pointer select-none', className)}
      title={title}
      onClick={onClick}
    >
      {children}
    </span>
  );
}

export function BotComparisonList() {
  const { bots, selectedBotIds = [], toggleBotSelected } = useBotStore();

  const botEntries = useMemo(() => {
    const rows = Object.entries(bots).map(([botId, bot]) => {
      const openTrades = bot?.openTrades ?? [];
      const profit = bot?.profit;
      const botState = bot?.botState;
      const balance = bot?.balance;

      const allStakes = openTrades.reduce((a, b) => a + (b.stake_amount ?? 0), 0);
      const profitOpenRatio = allStakes > 0
        ? openTrades.reduce((a, b) => a + ((b.total_profit_ratio ?? b.profit_ratio ?? 0) * (b.stake_amount ?? 0)), 0) / allStakes
        : null;
      const profitOpen = openTrades.reduce((a, b) => a + (b.total_profit_abs ?? b.profit_abs ?? 0), 0);

      return {
        botId,
        botName: bot.name || botId,
        isOnline: bot.isOnline,
        isDryRun: botState?.dry_run,
        trades: `${openTrades.length} / ${botState?.max_open_trades ?? 'N/A'}`,
        profitOpen,
        profitOpenRatio,
        profitClosed: profit?.profit_closed_coin ?? 0,
        profitClosedRatio: profit?.profit_closed_ratio ?? 0,
        stakeCurrency: botState?.stake_currency ?? '',
        stakeCurrencyDecimals: botState?.stake_currency_decimals ?? 3,
        wins: profit?.winning_trades ?? 0,
        losses: profit?.losing_trades ?? 0,
        balance: balance?.total_bot ?? balance?.total ?? 0,
        balanceAppendix: botState?.dry_run ? ' (dry)' : '',
      };
    });

    // Summary row
    const selected = rows.filter((r) => !selectedBotIds.length || selectedBotIds.includes(r.botId));
    const summary = {
      botId: null,
      botName: 'Summary',
      trades: '',
      profitClosed: selected.reduce((a, b) => a + b.profitClosed, 0),
      profitOpen: selected.reduce((a, b) => a + b.profitOpen, 0),
      profitOpenRatio: null,
      profitClosedRatio: null,
      stakeCurrency: selected[0]?.stakeCurrency ?? '',
      stakeCurrencyDecimals: selected[0]?.stakeCurrencyDecimals ?? 3,
      wins: selected.reduce((a, b) => a + b.wins, 0),
      losses: selected.reduce((a, b) => a + b.losses, 0),
      balance: selected.reduce((a, b) => a + b.balance, 0),
      balanceAppendix: '',
    };

    return [...rows, summary];
  }, [bots, selectedBotIds]);

  const thCls = 'px-2 py-1 text-left text-xs font-semibold text-muted-foreground border-b border-border';
  const tdCls = 'px-2 py-1 text-xs';

  return (
    <div className="overflow-auto">
      <table className="w-full text-sm">
        <thead>
          <tr>
            <th className={thCls}>
              <div className="flex items-center justify-between gap-2">
                Bot Name
                <Badge
                  className="bg-slate-700 text-slate-200"
                  title="Select all bots"
                  onClick={() => {/* toggle all */}}
                >
                  All
                </Badge>
              </div>
            </th>
            <th className={thCls}>Trades</th>
            <th className={thCls}>Open Profit</th>
            <th className={thCls}>Closed Profit</th>
            <th className={thCls}>Balance</th>
            <th className={thCls}>W/L</th>
          </tr>
        </thead>
        <tbody>
          {botEntries.map((row) => (
            <tr key={row.botId ?? 'summary'} className="border-b border-border/30 hover:bg-accent/30">
              <td className={tdCls}>
                <div className="flex items-center justify-between gap-1">
                  <span className={cn('font-medium', !row.botId && 'font-bold')}>{row.botName}</span>
                  {row.botId && (
                    <div className="flex gap-1">
                      {row.isOnline && row.isDryRun && (
                        <Badge className="bg-green-800 text-green-100" title="Dry run bot">Dry</Badge>
                      )}
                      {row.isOnline && !row.isDryRun && (
                        <Badge className="bg-yellow-700 text-yellow-100" title="Live bot">Live</Badge>
                      )}
                      {row.isOnline === false && (
                        <Badge className="bg-muted text-muted-foreground">Offline</Badge>
                      )}
                    </div>
                  )}
                </div>
              </td>
              <td className={tdCls}>{row.trades}</td>
              <td className={tdCls}>
                {row.profitOpen != null && row.botId && (
                  <ProfitPill
                    profitRatio={row.profitOpenRatio}
                    profitAbs={row.profitOpen}
                    stakeCurrency={row.stakeCurrency}
                  />
                )}
                {!row.botId && row.profitOpen != null && (
                  <span className={row.profitOpen >= 0 ? 'text-green-500' : 'text-red-500'}>
                    {formatPrice(row.profitOpen, row.stakeCurrencyDecimals)} {row.stakeCurrency}
                  </span>
                )}
              </td>
              <td className={tdCls}>
                {row.profitClosed != null && row.botId && (
                  <ProfitPill
                    profitRatio={row.profitClosedRatio}
                    profitAbs={row.profitClosed}
                    stakeCurrency={row.stakeCurrency}
                  />
                )}
                {!row.botId && row.profitClosed != null && (
                  <span className={row.profitClosed >= 0 ? 'text-green-500' : 'text-red-500'}>
                    {formatPrice(row.profitClosed, row.stakeCurrencyDecimals)} {row.stakeCurrency}
                  </span>
                )}
              </td>
              <td className={tdCls}>
                {row.balance != null && (
                  <span>
                    {formatPrice(row.balance, row.stakeCurrencyDecimals)} {row.stakeCurrency}{row.balanceAppendix}
                  </span>
                )}
              </td>
              <td className={tdCls}>
                <span className="text-green-500">{row.wins}</span>
                {' / '}
                <span className="text-red-500">{row.losses}</span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
