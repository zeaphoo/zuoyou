import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { ChevronDown, ChevronRight, ArrowDownUp } from 'lucide-react';
import { cn } from '@/lib/utils';

function fmtTs(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleString();
}
function fmtPct(v) {
  if (v == null) return '';
  const n = Number(v) * 100;
  return `${n >= 0 ? '+' : ''}${n.toFixed(2)}%`;
}

const SORT_OPTIONS = [
  { value: 'openDate', label: 'Open date' },
  { value: 'profit', label: 'Profit %' },
];

export function TradeListNav({ trades = [], backtestMode = false, onTradeSelect }) {
  const [selected, setSelected] = useState(null);
  const [sortMethod, setSortMethod] = useState('openDate');
  const [sortDesc, setSortDesc] = useState(true);
  const [expanded, setExpanded] = useState({});

  const sorted = [...trades].sort((a, b) => {
    const field = sortMethod === 'profit' ? 'profit_ratio' : 'open_timestamp';
    const va = a[field] ?? 0;
    const vb = b[field] ?? 0;
    return sortDesc ? vb - va : va - vb;
  });

  const handleSelect = (trade) => {
    setSelected(trade.open_timestamp);
    onTradeSelect?.(trade);
  };

  const toggleExpand = (e, ts) => {
    e.stopPropagation();
    setExpanded((prev) => ({ ...prev, [ts]: !prev[ts] }));
  };

  return (
    <div className="flex flex-col h-full">
      {/* Sort controls */}
      <div className="flex items-center gap-1 flex-wrap px-1 pb-1 shrink-0">
        <span className="text-xs text-muted-foreground">Sort:</span>
        {SORT_OPTIONS.map((opt) => (
          <Button
            key={opt.value}
            size="sm"
            variant={sortMethod === opt.value ? 'default' : 'outline'}
            className="h-5 px-1.5 text-[10px]"
            onClick={() => setSortMethod(opt.value)}
          >
            {opt.label}
          </Button>
        ))}
        <Button
          size="icon"
          variant="ghost"
          className="h-5 w-5 ml-auto"
          title={sortDesc ? 'Descending' : 'Ascending'}
          onClick={() => setSortDesc((v) => !v)}
        >
          <ArrowDownUp className="h-3 w-3" />
        </Button>
      </div>

      <ScrollArea className="flex-1">
        <ul className="divide-y divide-border border rounded text-xs">
          {sorted.map((trade) => {
            const isSelected = selected === trade.open_timestamp;
            const isExpanded = expanded[trade.open_timestamp];
            const profit = trade.profit_ratio ?? trade.profit_percent;
            const filledOrders = (trade.orders || []).filter((o) => o.order_filled_timestamp);

            return (
              <li
                key={trade.open_timestamp}
                className={cn(
                  'px-2 py-1.5 cursor-pointer hover:bg-accent/40',
                  isSelected && 'bg-primary text-primary-foreground'
                )}
                onClick={() => handleSelect(trade)}
              >
                <div className="flex items-start gap-1">
                  <div className="flex-1 min-w-0">
                    {/* Direction + date */}
                    <div className="flex items-center gap-1">
                      {trade.is_short != null && (
                        <span className="font-mono text-[10px]">{trade.is_short ? 'S' : 'L'}</span>
                      )}
                      <span className="text-muted-foreground truncate">{fmtTs(trade.open_timestamp)}</span>
                    </div>
                    {/* Profit */}
                    {profit != null && (
                      <span className={cn(
                        'font-medium',
                        !isSelected && (profit >= 0 ? 'text-green-500' : 'text-red-500')
                      )}>
                        {fmtPct(profit)}
                      </span>
                    )}
                    {backtestMode && profit != null && (
                      <span className={cn(
                        'ml-1 px-1 rounded text-[10px]',
                        profit >= 0 ? 'bg-green-500/20 text-green-500' : 'bg-red-500/20 text-red-500'
                      )}>
                        {fmtPct(profit)}
                      </span>
                    )}
                  </div>

                  {filledOrders.length > 0 && (
                    <Button
                      size="icon"
                      variant="ghost"
                      className="h-5 w-5 shrink-0 mt-0.5"
                      onClick={(e) => toggleExpand(e, trade.open_timestamp)}
                    >
                      {isExpanded
                        ? <ChevronDown className="h-3 w-3" />
                        : <ChevronRight className="h-3 w-3" />
                      }
                    </Button>
                  )}
                </div>

                {/* Orders */}
                {isExpanded && filledOrders.length > 0 && (
                  <ul className="mt-1 ml-2 space-y-0.5 list-disc list-inside">
                    {filledOrders.map((o, i) => (
                      <li key={i} className="text-muted-foreground text-[10px]">
                        {o.ft_order_side} {o.amount} @ {o.safe_price ?? o.price}
                      </li>
                    ))}
                  </ul>
                )}
              </li>
            );
          })}
          {sorted.length === 0 && (
            <li className="text-muted-foreground text-center py-4">No trades</li>
          )}
        </ul>
      </ScrollArea>
    </div>
  );
}
