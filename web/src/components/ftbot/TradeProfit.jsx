import { ProfitPill } from '@/components/general/ProfitPill';
import { formatPercent, timestampms } from '@/utils/formatters';

export function TradeProfit({ trade, mode = 'default' }) {
  if (!trade) return null;

  const modeMap = {
    default: { ratio: trade.profit_ratio, abs: trade.profit_abs, label: 'Current profit' },
    total:   { ratio: trade.total_profit_ratio, abs: trade.total_profit_abs, label: 'Total profit' },
    realized:{ ratio: trade.realized_profit_ratio, abs: trade.realized_profit, label: 'Realized profit' },
  };

  const { ratio, abs, label } = modeMap[mode] ?? modeMap.default;

  const profitDesc = [
    `${label}: ${ratio != null ? formatPercent(ratio) : ''} (${abs ?? ''})`,
    `Open since: ${timestampms(trade.open_timestamp)}`,
  ].join('\n');

  return (
    <ProfitPill
      profitRatio={ratio}
      profitAbs={abs}
      profitDesc={profitDesc}
      stakeCurrency={trade.quote_currency || 'USDT'}
    />
  );
}
