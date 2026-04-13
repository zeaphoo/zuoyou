import { Button } from '@/components/ui/button';
import {
  XSquare, XCircle, Minus, Ban, RotateCcw, Trash2, PlusSquare,
} from 'lucide-react';

/**
 * Inline action buttons for a single trade.
 *
 * Props:
 *  trade        – trade object
 *  botFeatures  – { forceExitParams, forceEntryTag, cancelOpenOrders, reloadTrade }
 *  enableForceEntry – boolean
 *  onForceExit(trade, ordertype?)
 *  onForceExitPartial(trade)
 *  onCancelOpenOrder(trade)
 *  onReloadTrade(trade)
 *  onDeleteTrade(trade)
 *  onForceEntry(trade)
 */
export function TradeActions({
  trade,
  botFeatures = {},
  enableForceEntry = false,
  onForceExit,
  onForceExitPartial,
  onCancelOpenOrder,
  onReloadTrade,
  onDeleteTrade,
  onForceEntry,
}) {
  const btnCls = 'justify-start w-full text-xs h-7';

  return (
    <div className="flex flex-col gap-0.5 min-w-[140px]">
      {!botFeatures.forceExitParams && (
        <Button size="sm" variant="ghost" className={btnCls} onClick={() => onForceExit?.(trade)}>
          <XSquare className="h-3.5 w-3.5 mr-1.5" /> Force Exit
        </Button>
      )}
      {botFeatures.forceExitParams && (
        <>
          <Button size="sm" variant="ghost" className={btnCls} onClick={() => onForceExit?.(trade, 'limit')}>
            <XSquare className="h-3.5 w-3.5 mr-1.5" /> Force Exit (limit)
          </Button>
          <Button size="sm" variant="ghost" className={btnCls} onClick={() => onForceExit?.(trade, 'market')}>
            <XCircle className="h-3.5 w-3.5 mr-1.5" /> Force Exit (market)
          </Button>
        </>
      )}
      {botFeatures.forceEntryTag && (
        <Button size="sm" variant="ghost" className={btnCls} onClick={() => onForceExitPartial?.(trade)}>
          <Minus className="h-3.5 w-3.5 mr-1.5" /> Force Exit (partial)
        </Button>
      )}
      {botFeatures.cancelOpenOrders && (trade.open_order_id || trade.has_open_orders) && (
        <Button size="sm" variant="ghost" className={btnCls} onClick={() => onCancelOpenOrder?.(trade)}>
          <Ban className="h-3.5 w-3.5 mr-1.5" /> Cancel open orders
        </Button>
      )}
      {enableForceEntry && (
        <Button size="sm" variant="ghost" className={btnCls} onClick={() => onForceEntry?.(trade)}>
          <PlusSquare className="h-3.5 w-3.5 mr-1.5" /> Increase position
        </Button>
      )}
      {botFeatures.reloadTrade && (
        <Button size="sm" variant="ghost" className={btnCls} onClick={() => onReloadTrade?.(trade)}>
          <RotateCcw className="h-3.5 w-3.5 mr-1.5" /> Reload
        </Button>
      )}
      <Button size="sm" variant="ghost" className={`${btnCls} text-destructive hover:text-destructive`} onClick={() => onDeleteTrade?.(trade)}>
        <Trash2 className="h-3.5 w-3.5 mr-1.5" /> Delete trade
      </Button>
    </div>
  );
}
