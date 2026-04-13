import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import { formatCurrency, formatNumber, formatDate, cn } from '@/lib/utils';

export function TradeList({ trades = [], active = false, multiBot = false }) {
  if (trades.length === 0) {
    return (
      <div className="text-center text-muted-foreground py-8">
        No {active ? 'open' : 'closed'} trades
      </div>
    );
  }

  return (
    <ScrollArea className="h-[300px]">
      <div className="space-y-2">
        {trades.map((trade) => (
          <div 
            key={trade.id || trade.trade_id} 
            className="flex items-center justify-between p-2 border rounded-lg hover:bg-accent cursor-pointer"
          >
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2">
                <span className="font-medium truncate">{trade.pair}</span>
                {multiBot && trade.botName && (
                  <Badge variant="secondary" className="text-xs shrink-0">
                    {trade.botName}
                  </Badge>
                )}
              </div>
              <p className="text-xs text-muted-foreground">
                {active ? 'Open' : 'Closed'}: {formatDate(trade.open_date || trade.openDate)}
              </p>
            </div>
            <div className="text-right shrink-0 ml-2">
              <p className={cn(
                'font-bold text-sm',
                (trade.profit || trade.profit_ratio) >= 0 ? 'text-green-500' : 'text-red-500'
              )}>
                {(trade.profit || 0) >= 0 ? '+' : ''}
                {formatCurrency(trade.profit || trade.amount * trade.open_rate * (trade.profit_ratio || 0))}
              </p>
              {trade.profit_ratio !== undefined && (
                <p className={cn(
                  'text-xs',
                  trade.profit_ratio >= 0 ? 'text-green-500' : 'text-red-500'
                )}>
                  {trade.profit_ratio >= 0 ? '+' : ''}{formatNumber(trade.profit_ratio * 100, 2)}%
                </p>
              )}
            </div>
          </div>
        ))}
      </div>
    </ScrollArea>
  );
}
