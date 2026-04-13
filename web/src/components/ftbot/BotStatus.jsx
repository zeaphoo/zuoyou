import { useEffect } from 'react';
import { useBotStore } from '@/stores/botStore';

function fmt(n, d = 2) {
  if (n == null) return '—';
  return Number(n).toFixed(d);
}
function fmtPct(r) {
  if (r == null) return '—';
  return `${(r * 100).toFixed(2)}%`;
}
function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleString();
}

function Row({ label, children }) {
  return (
    <div className="flex justify-between py-0.5 text-sm border-b border-border/30">
      <span className="text-muted-foreground">{label}</span>
      <span className="font-medium text-right">{children}</span>
    </div>
  );
}

export function BotStatus({ botId }) {
  const { bots, fetchBotState, fetchProfit } = useBotStore();
  const bot = bots[botId];
  const botState = bot?.botState;
  const profit = bot?.profit;

  useEffect(() => {
    if (botId) {
      fetchBotState(botId);
      fetchProfit(botId);
    }
  }, [botId]);

  if (!botState) {
    return <p className="text-sm text-muted-foreground p-4">No bot state available.</p>;
  }

  return (
    <div className="p-3 space-y-1 overflow-auto">
      <Row label="Version">{bot?.version || botState?.version || '—'}</Row>
      <Row label="State">
        <span className={botState.state === 'running' ? 'text-green-500' : 'text-yellow-500'}>
          {botState.state}
        </span>
      </Row>
      <Row label="Mode">{botState.dry_run ? 'Dry Run' : 'Live'}</Row>
      <Row label="Run Mode">{botState.runmode}</Row>
      <Row label="Exchange">{botState.exchange}</Row>
      <Row label="Trading Mode">
        {botState.trading_mode || 'spot'}
        {botState.trading_mode !== 'spot' ? ` / ${botState.margin_mode || ''}` : ''}
      </Row>
      <Row label="Strategy">{botState.strategy}</Row>
      <Row label="Stake">
        {botState.max_open_trades}x {botState.stake_amount} {botState.stake_currency}
      </Row>
      <Row label="Force Entry">{botState.force_entry_enable ? 'Enabled' : 'Disabled'}</Row>
      {botState.stoploss_on_exchange != null && (
        <Row label="SL on Exchange">
          {botState.stoploss_on_exchange ? 'Enabled' : 'Disabled'}
        </Row>
      )}

      {profit && (
        <>
          <div className="pt-2 pb-1 text-xs font-semibold text-muted-foreground uppercase tracking-wide">
            Profit Summary
          </div>
          <Row label="Avg Profit">{fmtPct(profit.profit_all_ratio_mean)}</Row>
          <Row label="Total Profit">{fmtPct(profit.profit_all_ratio_sum)}</Row>
          <Row label="Trade Count">{profit.trade_count}</Row>
          <Row label="Avg Duration">{profit.avg_duration}</Row>
          <Row label="Best Pair">{profit.best_pair}</Row>
          {profit.profit_factor != null && (
            <Row label="Profit Factor">{fmt(profit.profit_factor)}</Row>
          )}
          {profit.first_trade_timestamp && (
            <Row label="First Trade">{fmtDate(profit.first_trade_timestamp)}</Row>
          )}
          {profit.latest_trade_timestamp && (
            <Row label="Last Trade">{fmtDate(profit.latest_trade_timestamp)}</Row>
          )}
          {profit.bot_start_timestamp && (
            <Row label="Bot Started">{fmtDate(profit.bot_start_timestamp)}</Row>
          )}
        </>
      )}
    </div>
  );
}
