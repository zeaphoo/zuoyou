import { formatNumber, formatPercent } from '@/lib/utils';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/utils';

function fmt(n, d = 8) {
  if (n == null) return '—';
  return Number(n).toFixed(d).replace(/\.?0+$/, '');
}

function fmtPct(r) {
  if (r == null) return '—';
  return `${(r * 100).toFixed(2)}%`;
}

function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleString();
}

function Row({ label, children, className }) {
  return (
    <div className={cn('flex justify-between py-0.5 text-sm border-b border-border/40', className)}>
      <span className="text-muted-foreground shrink-0 mr-2">{label}</span>
      <span className="text-right font-medium break-all">{children}</span>
    </div>
  );
}

function Section({ title }) {
  return (
    <p className="text-xs font-semibold text-muted-foreground uppercase tracking-wider pt-3 pb-1">
      {title}
    </p>
  );
}

export function TradeDetail({ trade, stakeCurrency = '' }) {
  if (!trade) return null;

  const profitColor =
    (trade.profit_ratio ?? trade.profit_abs ?? 0) >= 0 ? 'text-green-500' : 'text-red-500';

  return (
    <div className="text-sm px-1 overflow-auto max-h-full">
      <Section title="General" />
      <Row label="Trade ID">{trade.trade_id}</Row>
      <Row label="Pair">{trade.pair}</Row>
      {trade.enter_tag && <Row label="Entry Tag">{trade.enter_tag}</Row>}
      <Row label="Open Date">{fmtDate(trade.open_timestamp)}</Row>
      {trade.is_open && (
        <Row label="Stake">
          {fmt(trade.stake_amount, 3)} {stakeCurrency}
          {trade.trading_mode !== 'spot' && ` (${trade.leverage}x)`}
        </Row>
      )}
      {!trade.is_open && (
        <Row label="Total Stake">
          {fmt(trade.max_stake_amount ?? trade.stake_amount, 3)} {stakeCurrency}
          {trade.trading_mode !== 'spot' && ` (${trade.leverage}x)`}
        </Row>
      )}
      <Row label="Amount">{fmt(trade.amount)}</Row>
      <Row label="Open Rate">{fmt(trade.open_rate)}</Row>
      {trade.is_open && trade.current_rate && (
        <Row label="Current Rate">{fmt(trade.current_rate)}</Row>
      )}
      {!trade.is_open && trade.close_rate && (
        <Row label="Close Rate">{fmt(trade.close_rate)}</Row>
      )}
      {trade.close_timestamp && (
        <Row label="Close Date">{fmtDate(trade.close_timestamp)}</Row>
      )}
      {trade.exit_reason && <Row label="Exit Reason">{trade.exit_reason}</Row>}

      {(trade.profit_ratio != null || trade.profit_abs != null) && (
        <Row label={trade.is_open ? 'Current Profit' : 'Profit'}>
          <span className={profitColor}>
            {fmtPct(trade.profit_ratio)} / {fmt(trade.profit_abs, 4)} {stakeCurrency}
          </span>
        </Row>
      )}

      <Section title="Stoploss" />
      <Row label="Stoploss">
        {fmtPct(trade.stop_loss_ratio)} | {fmt(trade.stop_loss_abs)}
      </Row>
      {trade.initial_stop_loss_abs && (
        <Row label="Initial Stoploss">
          {fmtPct(trade.initial_stop_loss_pct != null ? trade.initial_stop_loss_pct / 100 : null)} | {fmt(trade.initial_stop_loss_abs)}
        </Row>
      )}
      {trade.is_open && trade.stoploss_current_dist_ratio != null && (
        <Row label="Stoploss Dist">
          {fmtPct(trade.stoploss_current_dist_ratio)} | {fmt(trade.stoploss_current_dist)}
        </Row>
      )}
      {trade.stoploss_last_update_timestamp && (
        <Row label="SL Last Updated">{fmtDate(trade.stoploss_last_update_timestamp)}</Row>
      )}

      {trade.trading_mode && trade.trading_mode !== 'spot' && (
        <>
          <Section title="Futures / Margin" />
          <Row label="Direction">
            {trade.is_short ? 'Short' : 'Long'} — {trade.leverage}x
          </Row>
          {trade.funding_fees != null && (
            <Row label="Funding Fees">{fmt(trade.funding_fees)}</Row>
          )}
          {trade.liquidation_price != null && (
            <Row label="Liquidation Price">{fmt(trade.liquidation_price)}</Row>
          )}
        </>
      )}

      <Section title="Fees" />
      <Row label="Open Fee">
        {fmt(trade.fee_open_cost, 6)} {trade.fee_open_currency || trade.quote_currency}
        {trade.fee_open != null && ` (${fmtPct(trade.fee_open)})`}
      </Row>
      {trade.fee_close_cost != null && (
        <Row label="Close Fee">
          {fmt(trade.fee_close_cost, 6)} {trade.fee_close_currency}
          {trade.fee_close != null && ` (${fmtPct(trade.fee_close)})`}
        </Row>
      )}

      {trade.orders?.length > 0 && (
        <>
          <Section title={`Orders (${trade.orders.length})`} />
          <div className="space-y-1 py-1">
            {trade.orders.map((order, i) => (
              <div
                key={i}
                className="text-xs flex items-center gap-1 py-0.5"
                title={`${order.ft_order_side} ${order.order_type} @ ${fmt(order.safe_price)}`}
              >
                <Badge
                  variant={order.ft_order_side === 'buy' ? 'default' : 'destructive'}
                  className="text-xs px-1 py-0"
                >
                  {order.ft_order_side}
                </Badge>
                <span>{fmt(order.safe_price)}</span>
                {order.filled != null && (
                  <span className="text-muted-foreground">filled: {fmt(order.filled, 6)}</span>
                )}
                {order.ft_order_tag && (
                  <span className="text-muted-foreground">| {order.ft_order_tag}</span>
                )}
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
