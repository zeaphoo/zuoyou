import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { RefreshCw } from 'lucide-react';
import { ScrollArea } from '@/components/ui/scroll-area';
import { useBotStore } from '@/stores/botStore';

const TABS = [
  { key: 'performance', label: 'Performance', col: 'pair' },
  { key: 'entry', label: 'Entries', col: 'enter_tag' },
  { key: 'exit', label: 'Exits', col: 'exit_reason' },
  { key: 'mixtag', label: 'Mix Tag', col: 'mix_tag' },
];

function truncate(str, n = 18) {
  if (!str) return '—';
  return str.length > n ? str.slice(0, n) + '…' : str;
}

export function BotPerformance({ botId }) {
  const { bots, fetchPerformance, fetchEntryStats, fetchExitStats, fetchMixTagStats } = useBotStore();
  const bot = bots[botId];
  const [tab, setTab] = useState('performance');

  const refresh = () => {
    if (!botId) return;
    if (tab === 'performance') fetchPerformance(botId);
    else if (tab === 'entry') fetchEntryStats(botId);
    else if (tab === 'exit') fetchExitStats(botId);
    else if (tab === 'mixtag') fetchMixTagStats(botId);
  };

  useEffect(() => {
    refresh();
  }, [botId, tab]);

  const tabDef = TABS.find((t) => t.key === tab);
  const data =
    tab === 'performance'
      ? bot?.performanceStats
      : tab === 'entry'
      ? bot?.entryStats
      : tab === 'exit'
      ? bot?.exitStats
      : bot?.mixTagStats;

  const stakeCurrency = bot?.botState?.stake_currency || '';

  return (
    <div className="flex flex-col h-full p-2">
      <div className="flex items-center justify-between mb-2">
        <div className="flex gap-1 flex-wrap">
          {TABS.map((t) => (
            <Button
              key={t.key}
              size="sm"
              variant={tab === t.key ? 'default' : 'outline'}
              className="h-6 text-xs px-2"
              onClick={() => setTab(t.key)}
            >
              {t.label}
            </Button>
          ))}
        </div>
        <Button size="icon" variant="ghost" className="h-7 w-7" onClick={refresh}>
          <RefreshCw className="h-4 w-4" />
        </Button>
      </div>

      <ScrollArea className="flex-1">
        <table className="w-full text-xs">
          <thead>
            <tr className="border-b text-muted-foreground">
              <th className="text-left py-1 px-1">{tabDef?.col?.replace('_', ' ')}</th>
              <th className="text-right py-1 px-1">Profit %</th>
              <th className="text-right py-1 px-1">Profit {stakeCurrency}</th>
              <th className="text-right py-1 px-1">Count</th>
            </tr>
          </thead>
          <tbody>
            {(data || []).map((row, i) => (
              <tr key={i} className="border-b border-border/30 hover:bg-accent/40">
                <td className="py-1 px-1" title={row[tabDef?.col]}>
                  {truncate(row[tabDef?.col])}
                </td>
                <td className={`py-1 px-1 text-right ${row.profit >= 0 ? 'text-green-500' : 'text-red-500'}`}>
                  {row.profit != null ? `${row.profit >= 0 ? '+' : ''}${(row.profit * 100).toFixed(2)}%` : '—'}
                </td>
                <td className="py-1 px-1 text-right">
                  {row.profit_abs != null ? Number(row.profit_abs).toFixed(4) : '—'}
                </td>
                <td className="py-1 px-1 text-right">{row.count}</td>
              </tr>
            ))}
            {(!data || data.length === 0) && (
              <tr>
                <td colSpan={4} className="text-center py-4 text-muted-foreground">
                  No data
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </ScrollArea>
    </div>
  );
}
