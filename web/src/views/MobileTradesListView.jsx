import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { ArrowLeft } from 'lucide-react';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { TradeDetail } from '@/components/ftbot/TradeDetail';

function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleString();
}
function fmtPct(v) {
  if (v == null) return '';
  const n = Number(v) * 100;
  return `${n >= 0 ? '+' : ''}${n.toFixed(2)}%`;
}
function fmt(v, d = 4) {
  if (v == null) return '—';
  return Number(v).toFixed(d);
}

function TradeCard({ trade, onClick, stakeCurrencyDecimals = 4 }) {
  const profit = trade.profit_ratio ?? trade.profit_percent;
  const isProfit = (profit ?? 0) >= 0;

  return (
    <div
      className="border border-border rounded-md px-3 py-2 my-1 cursor-pointer hover:bg-accent/40 active:bg-accent"
      onClick={() => onClick?.(trade)}
    >
      <div className="flex items-center justify-between">
        <span className="font-medium text-sm">{trade.pair}</span>
        {profit != null && (
          <span className={cn('text-sm font-semibold', isProfit ? 'text-green-500' : 'text-red-500')}>
            {fmtPct(profit)}
          </span>
        )}
      </div>
      <div className="flex items-center justify-between text-xs text-muted-foreground mt-0.5">
        <span>#{trade.trade_id}</span>
        <span>{fmtDate(trade.open_timestamp)}</span>
      </div>
      {trade.profit_abs != null && (
        <div className="text-xs text-right mt-0.5">
          <span className={cn(isProfit ? 'text-green-500' : 'text-red-500')}>
            {fmt(trade.profit_abs, stakeCurrencyDecimals)}
          </span>
        </div>
      )}
    </div>
  );
}

export function MobileTradesListView({ history = false }) {
  const { bots, selectedBotId, setDetailTrade } = useBotStore();
  const bot = bots[selectedBotId];

  const openTrades = bot?.openTrades || [];
  const closedTrades = bot?.closedTrades || [];
  const stakeCurrency = bot?.botState?.stake_currency || '';
  const stakeCurrencyDecimals = bot?.botState?.stake_currency_decimals ?? 4;
  const detailTradeId = bot?.detailTradeId;
  const tradeDetail = detailTradeId
    ? [...openTrades, ...closedTrades].find((t) => t.trade_id === detailTradeId) || null
    : null;

  const trades = history ? closedTrades : openTrades;
  const emptyText = history ? 'No closed trades so far.' : 'No open trades.';

  if (detailTradeId && tradeDetail) {
    return (
      <div className="flex flex-col p-2">
        <Button
          size="sm"
          variant="ghost"
          className="self-start mb-2"
          onClick={() => setDetailTrade(selectedBotId, null)}
        >
          <ArrowLeft className="h-4 w-4 mr-1" /> Back
        </Button>
        <TradeDetail trade={tradeDetail} stakeCurrency={stakeCurrency} />
      </div>
    );
  }

  return (
    <div className="p-2">
      {trades.length === 0 ? (
        <p className="text-sm text-muted-foreground text-center py-8">{emptyText}</p>
      ) : (
        trades.map((trade) => (
          <TradeCard
            key={trade.trade_id}
            trade={trade}
            stakeCurrencyDecimals={stakeCurrencyDecimals}
            onClick={(t) => setDetailTrade(selectedBotId, t.trade_id)}
          />
        ))
      )}
    </div>
  );
}
